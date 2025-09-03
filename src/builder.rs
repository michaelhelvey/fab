//! Build system utilities for fab.

use std::process::Command;

use camino::Utf8PathBuf;
use log::info;

use crate::{config::ArtifactType, fs::FileContext};

/// Compiles a single input C source file into an object file within the given
/// file context.
pub fn compile(
    input_file: &Utf8PathBuf,
    file_ctx: &FileContext,
    cflags: &[&str],
) -> anyhow::Result<()> {
    let compiler = std::env::var("CC").unwrap_or("clang".to_string());

    let mut compile_cmd = Command::new(&compiler);
    compile_cmd.args(["-c", input_file.as_str()]);
    compile_cmd.args(["-o", file_ctx.obj_file_for_input(input_file).as_str()]);
    compile_cmd.args(cflags);

    info!("{:?}", compile_cmd);
    let output = compile_cmd.output()?;

    if output.stderr.len() > 0 {
        let stderr_str = String::from_utf8(output.stderr)?;
        info!("    stderr={}", stderr_str);
    }

    if !output.status.success() {
        anyhow::bail!("{:?} exited with code {}", compiler, output.status);
    }

    Ok(())
}

/// Links the given object files into a final artifact (executable).
pub fn link(
    obj_files: &Vec<Utf8PathBuf>,
    file_ctx: &FileContext,
    ldflags: &[&str],
) -> anyhow::Result<()> {
    if obj_files.len() == 0 {
        anyhow::bail!(
            "no object files to link for artifact {}",
            file_ctx.artifact_name
        );
    }

    let linker = std::env::var("CC").unwrap_or("clang".to_string());

    let mut link_cmd = Command::new(&linker);
    for obj_file in obj_files {
        link_cmd.arg(obj_file.as_str());
    }

    link_cmd.args([
        "-o",
        file_ctx.artifact_path(ArtifactType::Executable).as_str(),
    ]);
    link_cmd.args(ldflags);

    info!("{:?}", link_cmd);
    let output = link_cmd.output()?;

    if output.stderr.len() > 0 {
        let stderr_str = String::from_utf8(output.stderr)?;
        info!("    stderr={}", stderr_str);
    }

    if !output.status.success() {
        anyhow::bail!("{:?} exited with code {}", linker, output.status);
    }

    Ok(())
}

/// Archives the given object files into a static library artifact.
pub fn archive(obj_files: &Vec<Utf8PathBuf>, file_ctx: &FileContext) -> anyhow::Result<()> {
    if obj_files.len() == 0 {
        anyhow::bail!(
            "no object files to archive for artifact {}",
            file_ctx.artifact_name
        );
    }

    let archiver = std::env::var("AR").unwrap_or("ar".to_string());

    let mut archive_cmd = Command::new(&archiver);
    archive_cmd.arg("rcs");
    archive_cmd.arg(file_ctx.artifact_path(ArtifactType::StaticLibrary).as_str());
    for obj_file in obj_files {
        archive_cmd.arg(obj_file.as_str());
    }

    info!("{:?}", archive_cmd);
    let output = archive_cmd.output()?;

    if output.stderr.len() > 0 {
        let stderr_str = String::from_utf8(output.stderr)?;
        info!("    stderr={}", stderr_str);
    }

    if !output.status.success() {
        anyhow::bail!("{:?} exited with code {}", archiver, output.status);
    }

    Ok(())
}
