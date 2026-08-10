#![allow(dead_code)]

use std::collections::{BTreeSet, HashSet};
use std::fs as stdfs;

use argh::FromArgs;
use camino::{Utf8Path, Utf8PathBuf};
use log::{debug, info, trace, warn};

use crate::{config::Config, env::expand_env_vars, fs::FileContext};

mod builder;
mod config;
mod env;
mod fs;

/// A simple build system for C
#[derive(Debug, FromArgs)]
struct Args {
    /// fab - a tiny C build tool
    #[argh(subcommand)]
    command: Command,
}

#[derive(Debug, FromArgs)]
#[argh(subcommand)]
enum Command {
    Build(BuildArgs),
    Init(InitArgs),
}

/// Build artifacts described by fab.toml
#[derive(Debug, FromArgs)]
#[argh(subcommand, name = "build")]
struct BuildArgs {
    /// the directory containing a fab.toml, and relative to which all
    /// configured paths will be resolved
    #[argh(positional)]
    context_dir: Utf8PathBuf,

    /// the mode (e.g. "build" or "release") to apply to the build
    #[argh(option)]
    mode: String,

    /// an optional target (e.g. "macos" or "linux") to apply to the build
    #[argh(option)]
    target: Option<String>,
}

/// Initialize a minimal C project in the given directory
#[derive(Debug, FromArgs)]
#[argh(subcommand, name = "init")]
struct InitArgs {
    /// directory to create (or use if it exists) for the new project
    #[argh(positional)]
    dir: Utf8PathBuf,
}

macro_rules! apply_flags {
    ($flags_set:expr, $flags_option:expr) => {{
        if let Some(flags) = &$flags_option {
            // Expand environment variables in the flags string
            let expanded_flags = expand_env_vars(flags).map_err(|e| {
                anyhow::anyhow!(
                    "Failed to expand environment variables in flags '{}': {}",
                    flags,
                    e
                )
            })?;

            for flag in expanded_flags.split_ascii_whitespace() {
                $flags_set.insert(flag.to_string());
            }
        }
        Ok::<(), anyhow::Error>(())
    }};
}

/// Builds a single artifact by name (including dependencies), using the given args and config.
fn build_artifact(
    artifact: &str,
    args: &BuildArgs,
    config: &Config,
    build_cache: &mut HashSet<String>,
) -> anyhow::Result<()> {
    if build_cache.contains(artifact) {
        trace!("skipping already-built artifact {}", artifact);
        return Ok(());
    }

    if !config.artifacts.contains_key(artifact) {
        anyhow::bail!("no artifact named {} in config", artifact);
    }

    let artifact_config = &config.artifacts[artifact];

    if let Some(dependencies) = &artifact_config.depends_on {
        for dependency in dependencies {
            build_artifact(dependency, args, config, build_cache)?;
        }
    }

    let file_ctx = FileContext::init(
        &args.context_dir,
        artifact,
        artifact_config.typ.clone(),
        &args.mode,
    )?;

    let mut cflags_set: BTreeSet<String> = BTreeSet::new();
    let mut ldflags_set: BTreeSet<String> = BTreeSet::new();

    // global config flags
    apply_flags!(cflags_set, config.cflags)?;
    apply_flags!(ldflags_set, config.ldflags)?;

    // target-specific flags
    if let Some(target) = &args.target {
        if let Some(target_config) = &config.targets {
            if let Some(target_specific) = target_config.get(target) {
                apply_flags!(cflags_set, target_specific.cflags)?;
                apply_flags!(ldflags_set, target_specific.ldflags)?;
            }
        }
    }

    // mode-specific flags
    if let Some(mode_config) = config.modes.get(&args.mode) {
        apply_flags!(cflags_set, mode_config.cflags)?;
        apply_flags!(ldflags_set, mode_config.ldflags)?;
    } else {
        warn!("no mode named {} in config", args.mode);
    }

    // artifact-specific flags
    apply_flags!(cflags_set, artifact_config.cflags)?;
    apply_flags!(ldflags_set, artifact_config.ldflags)?;

    let input_files = file_ctx.resolve_input_files(artifact_config.src.as_slice())?;

    for input in &input_files {
        if file_ctx.input_file_requires_rebuilding(input)? {
            builder::compile(
                input,
                &file_ctx,
                &cflags_set.iter().map(String::as_str).collect::<Vec<&str>>(),
            )?;
        } else {
            trace!("skipping up-to-date input file {}", input);
        }
    }

    // automatically add the artifact directory to the library search path
    ldflags_set.insert(format!("-L{}", file_ctx.artifact_dir));

    let obj_files = file_ctx.object_files()?;
    match artifact_config.typ {
        config::ArtifactType::Executable => {
            builder::link(
                &obj_files,
                &file_ctx,
                &ldflags_set
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<&str>>(),
            )?;
        }
        config::ArtifactType::StaticLibrary => {
            builder::archive(&obj_files, &file_ctx)?;
        }
    }

    build_cache.insert(artifact.to_string());

    Ok(())
}

fn build(args: &BuildArgs, config: &Config) -> anyhow::Result<()> {
    let mut build_cache: HashSet<String> = HashSet::new();
    for name in config.artifacts.keys() {
        build_artifact(name.as_str(), args, config, &mut build_cache)?;
    }

    Ok(())
}

fn init_project(dir: &Utf8Path) -> anyhow::Result<()> {
    // Create base directory and src subdirectory
    if !dir.exists() {
        stdfs::create_dir_all(dir)?;
        info!("created directory {}", dir);
    }

    let src_dir = dir.join("src");
    if !src_dir.exists() {
        stdfs::create_dir_all(&src_dir)?;
        info!("created directory {}", src_dir);
    }

    // Determine artifact name from directory basename
    let artifact_name = dir
        .file_name()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "app".to_string());

    // Write src/main.c if not exists
    let main_c_path = src_dir.join("main.c");
    if main_c_path.exists() {
        warn!("{} already exists; leaving it untouched", main_c_path);
    } else {
        let main_c = r#"#include <stdio.h>

int main(void) {
    printf("Hello, world!\n");
    return 0;
}
"#;
        stdfs::write(&main_c_path, main_c)?;
        info!("created {}", main_c_path);
    }

    // Write fab.toml if not exists
    let fab_toml_path = dir.join("fab.toml");
    if fab_toml_path.exists() {
        warn!("{} already exists; leaving it untouched", fab_toml_path);
    } else {
        let fab_toml = format!(
            r#"cflags = "-std=c99"

[artifacts.{artifact_name}]
type = "executable"
src = ["src/*.c"]

[modes.debug]
cflags = "-O0 -g"

[modes.release]
cflags = "-O3 -march=native"
"#,
            artifact_name = artifact_name
        );
        stdfs::write(&fab_toml_path, fab_toml)?;
        info!("created {}", fab_toml_path);
    }

    info!("Initialized fab project in {}", dir);
    Ok(())
}

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let args: Args = argh::from_env();
    match args.command {
        Command::Build(build_args) => {
            debug!("build options: {:?}", build_args);
            let config_file_path = build_args.context_dir.join("fab.toml");
            debug!("using config file at {}", config_file_path);

            let config: Config =
                toml::from_str(std::fs::read_to_string(config_file_path)?.as_str())?;
            debug!("parsed config file: {:?}", config);

            build(&build_args, &config)?;
            Ok(())
        }
        Command::Init(init_args) => {
            debug!("init options: {:?}", init_args);
            init_project(&init_args.dir)?;
            Ok(())
        }
    }
}
