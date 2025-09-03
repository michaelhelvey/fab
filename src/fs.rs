//! File system utilities for fab.

use camino::{Utf8Path, Utf8PathBuf};
use log::trace;

use crate::{config::ArtifactType, env::expand_env_vars};

/// Context for file paths used in a build.
#[derive(Debug)]
pub struct FileContext {
    pub artifact_name: String,
    base_dir: Utf8PathBuf,
    pub artifact_dir: Utf8PathBuf,
    obj_dir: Utf8PathBuf,
    typ: ArtifactType,
}

impl FileContext {
    /// Creates a new file context, creating any directories and their intermediates.
    pub fn init(
        base_dir: &Utf8PathBuf,
        artifact_name: &str,
        artifact_type: ArtifactType,
        mode: &str,
    ) -> anyhow::Result<Self> {
        let artifact_dir = base_dir.join(format!("target/{}", mode));
        let obj_dir = base_dir.join(format!("target/.build/{}-{}", artifact_name, mode));

        std::fs::create_dir_all(&artifact_dir)?;
        std::fs::create_dir_all(&obj_dir)?;

        trace!(
            "FileContext::init: artifact_dir={}, obj_dir={}, artifact_type={:?}",
            artifact_dir, obj_dir, artifact_type
        );

        Ok(Self {
            base_dir: base_dir.to_owned(),
            artifact_dir,
            artifact_name: artifact_name.to_string(),
            obj_dir,
            typ: artifact_type,
        })
    }

    /// Returns a Vec of all the object files in the directory for this file context.
    pub fn object_files(&self) -> anyhow::Result<Vec<Utf8PathBuf>> {
        let result: Vec<Utf8PathBuf> = Utf8Path::read_dir_utf8(&self.obj_dir)?
            .filter_map(|entry| {
                let entry = entry.ok()?;
                let path = entry.path();
                if path.extension()? == "o" {
                    Some(path.to_path_buf())
                } else {
                    None
                }
            })
            .collect();

        Ok(result)
    }

    /// Returns the path to the output object file for a given input file.  `input`
    /// is assumed to be a full path.
    pub fn obj_file_for_input(&self, input: &Utf8PathBuf) -> Utf8PathBuf {
        self.obj_dir
            .join(format!("{}.o", input.file_stem().unwrap()))
    }

    /// Returns the path to the final output artifact given the artifact name.
    pub fn artifact_path(&self, typ: ArtifactType) -> Utf8PathBuf {
        match typ {
            ArtifactType::Executable => self.artifact_dir.join(&self.artifact_name),
            ArtifactType::StaticLibrary => self
                .artifact_dir
                .join(format!("lib{}.a", &self.artifact_name)),
        }
    }

    /// Determines if the given input file requires rebuilding, based on whether the
    /// associated object file exists and is up-to-date.
    pub fn input_file_requires_rebuilding(&self, input: &Utf8PathBuf) -> anyhow::Result<bool> {
        let obj_file = self.obj_file_for_input(input);
        if !obj_file.exists() {
            trace!(
                "input file {:?} requires rebuilding because object file {:?} does not exist",
                input, obj_file
            );
            return Ok(true);
        }

        let input_metadata = std::fs::metadata(input)?;
        let obj_metadata = std::fs::metadata(&obj_file)?;

        let input_modified = input_metadata.modified()?;
        let obj_modified = obj_metadata.modified()?;

        if input_modified > obj_modified {
            trace!(
                "input file {:?} requires rebuilding because it was modified at {:?}, after object file {:?} was modified at {:?}",
                input, input_modified, obj_file, obj_modified
            );
            return Ok(true);
        }

        Ok(false)
    }

    /// Resolves a list of input file patterns (which may include globs) into a
    /// list of actual input files. Expands environment variables before globbing.
    pub fn resolve_input_files(&self, inputs: &[String]) -> anyhow::Result<Vec<Utf8PathBuf>> {
        let mut result = Vec::new();

        for input in inputs {
            // First expand environment variables
            let expanded_input = expand_env_vars(input)?;

            let relative_path = Utf8PathBuf::from(expanded_input);
            let input = if relative_path.is_absolute() {
                relative_path
            } else {
                self.base_dir.join(relative_path)
            };
            for resolved_input in glob::glob(input.as_str())? {
                let resolved_input = resolved_input?;
                let resolved_input: Utf8PathBuf = resolved_input.try_into()?;
                result.push(resolved_input);
            }
        }

        trace!(
            "resolved input files: inputs = {:?}, result = {:?}",
            inputs, result
        );
        Ok(result)
    }
}
