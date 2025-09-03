//! Configuration format for fab.
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactType {
    Executable,
    StaticLibrary,
}

#[derive(Debug, Deserialize)]
pub struct ArtifactConfig {
    #[serde(rename = "type")]
    pub typ: ArtifactType,
    pub src: Vec<String>,
    pub cflags: Option<String>,
    pub ldflags: Option<String>,
    pub depends_on: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct ModeConfig {
    pub cflags: Option<String>,
    pub ldflags: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TargetConfig {
    pub cflags: Option<String>,
    pub ldflags: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub cflags: Option<String>,
    pub ldflags: Option<String>,

    pub artifacts: HashMap<String, ArtifactConfig>,
    pub modes: HashMap<String, ModeConfig>,
    pub targets: Option<HashMap<String, TargetConfig>>,
}
