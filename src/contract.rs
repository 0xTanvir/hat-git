//! The JSON `hat` sends on stdin and expects on stdout.
//!
//! These types repeat the ones in hatrack's `tools.rs`. The hatrack spec keeps a shared
//! `hat_protocol` crate for the day a second Rust tool needs them.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// The contract version this tool understands.
pub const VERSION: u32 = 1;

/// What `hat` sends. serde ignores fields that are not listed here, such as `cwd`, which is what
/// the contract asks for.
#[derive(Debug, Deserialize)]
pub struct Input {
    pub version: u32,
    pub hat: HatRef,
    /// The `[tools.git]` section. `hat` has already expanded `~` and `{state_dir}` in it.
    #[serde(default)]
    pub config: serde_json::Value,
    pub state_dir: PathBuf,
}

#[derive(Debug, Deserialize)]
pub struct HatRef {
    pub id: String,
    pub name: String,
}

/// What `activate` prints.
#[derive(Debug, Default, Serialize)]
pub struct Output {
    pub env: EnvDelta,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

/// What `describe` prints.
#[derive(Debug, Serialize)]
pub struct Description {
    pub version: u32,
    pub summary: &'static str,
    pub settings: Vec<Setting>,
}

#[derive(Debug, Serialize)]
pub struct Setting {
    pub key: &'static str,
    #[serde(rename = "type")]
    pub kind: Kind,
    pub label: &'static str,
    pub help: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    String,
    Path,
    Table,
}

/// Environment changes for `hat` to apply. This tool never changes the shell itself.
#[derive(Debug, Default, Serialize)]
pub struct EnvDelta {
    pub set: BTreeMap<String, String>,
    pub unset: Vec<String>,
}
