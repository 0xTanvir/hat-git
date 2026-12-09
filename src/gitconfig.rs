//! Rendering and writing a git config file.

use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs, process};

use anyhow::{Context as _, Result, bail};

/// One `name = value` line and the section it belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub section: String,
    pub subsection: Option<String>,
    pub key: String,
    pub value: String,
}

impl Entry {
    pub fn new(
        section: &str,
        subsection: Option<&str>,
        key: &str,
        value: impl Into<String>,
    ) -> Self {
        Self {
            section: section.to_owned(),
            subsection: subsection.map(str::to_owned),
            key: key.to_owned(),
            value: value.into(),
        }
    }
}

/// Renders a config file: a comment, the user's own global config, then `entries`.
///
/// `GIT_CONFIG_GLOBAL` replaces the files git normally reads as global config, so this file
/// includes them first. Aliases and other settings keep working, and because git lets the last
/// value win, everything in `entries` overrides them. Git skips an include that does not exist.
pub fn render(comment: &str, entries: &[Entry]) -> Result<String> {
    let mut text = String::new();
    for line in comment.lines() {
        // Writing to a String cannot fail.
        let _ = writeln!(text, "# {line}");
    }

    // Git reads the XDG file first and `~/.gitconfig` second. It expands `~/` itself.
    let xdg = match env::var("XDG_CONFIG_HOME") {
        Ok(dir) if !dir.is_empty() => format!("{dir}/git/config"),
        _ => "~/.config/git/config".to_owned(),
    };
    let includes =
        [xdg.as_str(), "~/.gitconfig"].map(|path| Entry::new("include", None, "path", path));

    let mut current: Option<(&str, Option<&str>)> = None;
    for entry in includes.iter().chain(entries) {
        check_names(entry)?;

        let header = (entry.section.as_str(), entry.subsection.as_deref());
        if current != Some(header) {
            match header {
                (section, Some(subsection)) => {
                    let _ = writeln!(text, "[{section} {}]", quote(subsection));
                }
                (section, None) => {
                    let _ = writeln!(text, "[{section}]");
                }
            }
            current = Some(header);
        }
        let _ = writeln!(text, "\t{} = {}", entry.key, quote(&entry.value));
    }
    Ok(text)
}

/// Git's rules for names. Anything else would let a value break out of its line.
fn check_names(entry: &Entry) -> Result<()> {
    let Entry {
        section,
        subsection,
        key,
        value,
    } = entry;
    let is_name_byte = |b: u8| b.is_ascii_alphanumeric() || b == b'-';

    if section.is_empty() || !section.bytes().all(is_name_byte) {
        bail!("`{section}` is not a valid git config section name");
    }
    if !key.starts_with(|c: char| c.is_ascii_alphabetic()) || !key.bytes().all(is_name_byte) {
        bail!("`{key}` is not a valid git config key name");
    }
    if subsection
        .as_deref()
        .is_some_and(|name| name.contains(['\n', '\0']))
    {
        bail!("the subsection of `{section}` contains a newline");
    }
    if value.contains('\0') {
        bail!("the value of `{section}.{key}` contains a NUL byte");
    }
    Ok(())
}

/// Double-quotes a value or a subsection name. Quoted, a value keeps its leading and trailing
/// spaces and may contain `#` and `;`, which otherwise start a comment.
fn quote(value: &str) -> String {
    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('"');
    for c in value.chars() {
        match c {
            '\\' => quoted.push_str(r"\\"),
            '"' => quoted.push_str(r#"\""#),
            '\n' => quoted.push_str(r"\n"),
            '\t' => quoted.push_str(r"\t"),
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

/// Writes `text` to `path`, creating the directory if needed.
///
/// The text goes to a temporary file that is then renamed over `path`. A rename is atomic, so a
/// git process in another shell sees the old file or the new one and never half of either.
pub fn write(path: &Path, text: &str) -> Result<()> {
    let dir = path
        .parent()
        .context("the git config path has no parent directory")?;
    fs::create_dir_all(dir).with_context(|| format!("failed to create {}", dir.display()))?;

    let temp = path.with_extension(format!("tmp.{}", process::id()));
    fs::write(&temp, text).with_context(|| format!("failed to write {}", temp.display()))?;
    fs::rename(&temp, path).with_context(|| format!("failed to replace {}", path.display()))
}
