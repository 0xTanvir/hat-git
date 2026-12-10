//! The `[tools.git]` section of a hat file.

use std::path::PathBuf;

use anyhow::{Context as _, Result, bail};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::contract::{self, Description, Kind, Setting};
use crate::gitconfig::Entry;

/// What a hat can say about git.
///
/// `deny_unknown_fields` makes a misspelled key fail the activation. A misspelled `user_email`
/// that was silently ignored would leave commits with the wrong identity.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// `user.name`.
    pub user_name: Option<String>,
    /// `user.email`.
    pub user_email: Option<String>,
    /// A private key. Git is told to use this key and no other.
    pub ssh_key: Option<PathBuf>,
    /// Any other git config, as nested tables: `commit.gpgsign = true` under
    /// `[tools.git.config]`. It is written last, so it wins over the keys above.
    #[serde(default)]
    pub config: Map<String, Value>,
}

/// Keep in step with [`Settings`].
pub fn description() -> Description {
    let setting = |key, kind, label, help| Setting {
        key,
        kind,
        label,
        help,
    };
    Description {
        version: contract::VERSION,
        summary: "Gives each hat its own git identity.",
        settings: vec![
            setting("user_name", Kind::String, "Name", "Git's user.name."),
            setting("user_email", Kind::String, "Email", "Git's user.email."),
            setting(
                "ssh_key",
                Kind::Path,
                "SSH key",
                "Git uses this key and no other.",
            ),
            setting(
                "config",
                Kind::Table,
                "Other git settings",
                "Git config keys, spelled the way git spells them.",
            ),
        ],
    }
}

impl Settings {
    /// Reads the `config` value of the input. A missing section is the same as an empty one.
    pub fn from_config(config: Value) -> Result<Self> {
        if config.is_null() {
            return Ok(Self::default());
        }
        serde_json::from_value(config).context("invalid [tools.git] section")
    }

    /// Turns the settings into git config entries, in the order they are written.
    pub fn entries(&self) -> Result<Vec<Entry>> {
        let mut entries = Vec::new();

        if let Some(name) = &self.user_name {
            entries.push(Entry::new("user", None, "name", name));
        }
        if let Some(email) = &self.user_email {
            entries.push(Entry::new("user", None, "email", email));
        }
        if let Some(key) = &self.ssh_key {
            entries.push(Entry::new(
                "core",
                None,
                "sshCommand",
                ssh_command(&key.to_string_lossy()),
            ));
        }

        // `config` mirrors how git spells a key. Two levels are `section.name`; three are
        // `section.subsection.name`, as in `url."ssh://git@github.com/".insteadOf`.
        for (section, body) in &self.config {
            let Value::Object(body) = body else {
                bail!(
                    "`config.{section}` must be a table; a git config key needs a section, as in `user.name`"
                );
            };
            for (name, value) in body {
                if let Value::Object(subsection) = value {
                    for (key, value) in subsection {
                        let path = format!("config.{section}.{name}.{key}");
                        push_values(&mut entries, section, Some(name), key, value, &path)?;
                    }
                } else {
                    let path = format!("config.{section}.{name}");
                    push_values(&mut entries, section, None, name, value, &path)?;
                }
            }
        }
        Ok(entries)
    }
}

/// Adds one entry for a scalar, or one per item for an array, which is how git stores a key with
/// several values.
fn push_values(
    entries: &mut Vec<Entry>,
    section: &str,
    subsection: Option<&str>,
    key: &str,
    value: &Value,
    path: &str,
) -> Result<()> {
    let items = match value {
        Value::Array(items) => items.as_slice(),
        single => std::slice::from_ref(single),
    };
    for item in items {
        let text = match item {
            Value::String(text) => text.clone(),
            Value::Bool(flag) => flag.to_string(),
            Value::Number(number) => number.to_string(),
            Value::Null | Value::Array(_) | Value::Object(_) => {
                bail!("`{path}` must be a string, a number, a boolean or a list of those")
            }
        };
        entries.push(Entry::new(section, subsection, key, text));
    }
    Ok(())
}

/// The `core.sshCommand` for a key. `IdentitiesOnly` stops ssh from offering the agent's other
/// keys first, which is what logs you in as the wrong account on a host with several.
///
/// Git runs the command through a shell, so the path is quoted for one.
fn ssh_command(key: &str) -> String {
    format!(
        "ssh -i '{}' -o IdentitiesOnly=yes",
        key.replace('\'', r"'\''")
    )
}
