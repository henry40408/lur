//! The user config file: `default_profile` plus standing
//! `[allow]` grants, which the CLI unions with per-run flags.

use std::path::{Path, PathBuf};

use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    /// Deny by default; the shipped default.
    Strict,
    /// Full access.
    Loose,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Config {
    pub default_profile: Option<Profile>,
    pub net: Vec<String>,
    /// Absolute, or under `~`.
    pub fs_read: Vec<PathBuf>,
    /// Absolute, or under `~`.
    pub fs_write: Vec<PathBuf>,
    pub env: Vec<String>,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("cannot read config {}: {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// Malformed TOML, or a value [`Config::parse`] rejects.
    #[error("invalid config {}: {message}", path.display())]
    Parse { path: PathBuf, message: String },
    #[error(
        "cannot expand `~` in config path {}: HOME is unset, empty or relative",
        path.display()
    )]
    NoHome { path: PathBuf },
}

impl Config {
    pub fn empty() -> Self {
        Self::default()
    }

    /// Errors on malformed TOML, a bad `default_profile`, an `[allow]` value of
    /// the wrong type, or a relative fs path. Unknown keys are ignored.
    pub fn parse(src: &str) -> Result<Self, String> {
        let table: toml::Table = toml::from_str(src).map_err(|e| e.message().to_string())?;

        let default_profile = match table.get("default_profile") {
            None => None,
            Some(v) => match v.as_str() {
                Some("strict") => Some(Profile::Strict),
                Some("loose") => Some(Profile::Loose),
                _ => {
                    return Err(format!(
                        "default_profile must be \"strict\" or \"loose\", got {v}"
                    ));
                }
            },
        };

        let allow = allow_table(&table)?;

        Ok(Self {
            default_profile,
            net: string_list(allow, "net")?,
            fs_read: path_list(allow, "fs_read")?,
            fs_write: path_list(allow, "fs_write")?,
            env: string_list(allow, "env")?,
        })
    }

    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let src = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(&src).map_err(|message| ConfigError::Parse {
            path: path.to_path_buf(),
            message,
        })
    }
}

fn allow_table(config: &toml::Table) -> Result<Option<&toml::Table>, String> {
    let Some(value) = config.get("allow") else {
        return Ok(None);
    };
    value
        .as_table()
        .map(Some)
        .ok_or_else(|| "allow must be a table".to_string())
}

/// The error leaves the value out: an `env` entry written by mistake may hold a
/// secret.
fn string_list(allow: Option<&toml::Table>, key: &str) -> Result<Vec<String>, String> {
    let Some(value) = allow.and_then(|a| a.get(key)) else {
        return Ok(Vec::new());
    };
    value
        .as_array()
        .and_then(|a| a.iter().map(|x| x.as_str().map(String::from)).collect())
        .ok_or_else(|| format!("allow.{key} must be an array of strings"))
}

/// A relative path would grant a different place in each working directory.
fn path_list(allow: Option<&toml::Table>, key: &str) -> Result<Vec<PathBuf>, String> {
    string_list(allow, key)?
        .into_iter()
        .map(|entry| {
            let path = PathBuf::from(entry);
            if path.is_absolute() || path.starts_with("~") {
                return Ok(path);
            }
            Err(format!(
                "allow.{key}: `{}` is a relative path; use an absolute path or `~/...`",
                path.display()
            ))
        })
        .collect()
}

/// Expand a leading `~` component; a path without one is returned unchanged.
pub fn expand_tilde(path: &Path, home: Option<&Path>) -> Result<PathBuf, ConfigError> {
    // Component-wise, so the remainder of `~//etc` is the relative `etc`, which
    // `join` keeps under `home`.
    let Ok(rest) = path.strip_prefix("~") else {
        return Ok(path.to_path_buf());
    };
    let home = home.ok_or_else(|| ConfigError::NoHome {
        path: path.to_path_buf(),
    })?;
    Ok(home.join(rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reads_profile_and_allow_table() {
        let cfg = Config::parse(
            "default_profile = \"loose\"\n\
             [allow]\n\
             net = [\"api.github.com\", \"10.0.0.5:6379\"]\n\
             fs_read = [\"~/data\"]\n\
             fs_write = [\"/srv/out\"]\n\
             env = [\"API_KEY\"]\n",
        )
        .expect("parses");
        assert_eq!(cfg.default_profile, Some(Profile::Loose));
        assert_eq!(cfg.net, vec!["api.github.com", "10.0.0.5:6379"]);
        assert_eq!(cfg.fs_read, vec![PathBuf::from("~/data")]);
        assert_eq!(cfg.fs_write, vec![PathBuf::from("/srv/out")]);
        assert_eq!(cfg.env, vec!["API_KEY"]);
    }

    #[test]
    fn parse_tolerates_missing_allow_table() {
        let cfg = Config::parse("default_profile = \"strict\"\n").expect("parses");
        assert_eq!(cfg.default_profile, Some(Profile::Strict));
        assert!(cfg.net.is_empty() && cfg.env.is_empty());
    }

    #[test]
    fn parse_rejects_a_bad_profile_value() {
        assert!(Config::parse("default_profile = \"yolo\"\n").is_err());
    }

    #[test]
    fn parse_rejects_malformed_toml() {
        assert!(Config::parse("default_profile = ").is_err());
    }

    #[test]
    fn parse_rejects_allow_values_of_the_wrong_type() {
        assert_eq!(
            Config::parse("allow = [\"x\"]\n"),
            Err("allow must be a table".to_string())
        );
        for key in ["net", "fs_read", "fs_write", "env"] {
            for value in ["\"/a\"", "1", "{}", "[1]", "[\"/a\", true]", "[[\"/a\"]]"] {
                let src = format!("[allow]\n{key} = {value}\n");
                assert_eq!(
                    Config::parse(&src),
                    Err(format!("allow.{key} must be an array of strings")),
                    "{src}"
                );
            }
        }
    }

    #[test]
    fn parse_rejects_a_relative_fs_path() {
        for key in ["fs_read", "fs_write"] {
            for path in [
                "",
                ".",
                "./out",
                "out",
                "../out",
                "~other/data",
                "$HOME/data",
            ] {
                let src = format!("[allow]\n{key} = [\"/ok\", \"{path}\"]\n");
                let message = Config::parse(&src).expect_err(&src);
                assert!(
                    message.starts_with(&format!("allow.{key}: `{path}` is a relative path")),
                    "{message}"
                );
            }
        }
    }

    #[test]
    fn parse_keeps_absolute_and_tilde_paths() {
        let cfg = Config::parse("[allow]\nfs_read = [\"/\", \"~\", \"~/data\"]\nfs_write = []\n")
            .expect("parses");
        assert_eq!(cfg.fs_read, ["/", "~", "~/data"].map(PathBuf::from));
        assert_eq!(cfg.fs_write, Vec::<PathBuf>::new());
    }

    #[test]
    fn expand_tilde_resolves_against_home() {
        let home = Path::new("/home/me");
        for (input, expected) in [
            ("~", "/home/me"),
            ("~/", "/home/me"),
            ("~/data", "/home/me/data"),
            ("~//etc", "/home/me/etc"),
            ("~///etc", "/home/me/etc"),
            ("~//", "/home/me"),
            // Only a whole `~` component is a tilde.
            ("~other/data", "~other/data"),
            ("./out", "./out"),
        ] {
            let expanded = expand_tilde(Path::new(input), Some(home)).expect(input);
            assert_eq!(expanded, Path::new(expected), "{input}");
        }
    }

    #[test]
    fn expand_tilde_needs_a_home_only_for_a_tilde() {
        assert!(expand_tilde(Path::new("~/data"), None).is_err());
        assert!(expand_tilde(Path::new("~"), None).is_err());
        assert_eq!(
            expand_tilde(Path::new("./out"), None).expect("no tilde"),
            Path::new("./out")
        );
    }
}
