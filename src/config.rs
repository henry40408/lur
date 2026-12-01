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
    /// May contain `~`.
    pub fs_read: Vec<PathBuf>,
    /// May contain `~`.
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
    /// Malformed TOML or a bad `default_profile`.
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

    /// Only malformed TOML or a bad `default_profile` errors; unknown keys and
    /// non-string `[allow]` entries are silently ignored.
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

        let allow = table.get("allow").and_then(|v| v.as_table());
        let strings = |key: &str| -> Vec<String> {
            allow
                .and_then(|a| a.get(key))
                .and_then(|v| v.as_array())
                .map_or_default(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
        };

        Ok(Self {
            default_profile,
            net: strings("net"),
            fs_read: strings("fs_read").into_iter().map(PathBuf::from).collect(),
            fs_write: strings("fs_write").into_iter().map(PathBuf::from).collect(),
            env: strings("env"),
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
             fs_write = [\"./out\"]\n\
             env = [\"API_KEY\"]\n",
        )
        .expect("parses");
        assert_eq!(cfg.default_profile, Some(Profile::Loose));
        assert_eq!(cfg.net, vec!["api.github.com", "10.0.0.5:6379"]);
        assert_eq!(cfg.fs_read, vec![PathBuf::from("~/data")]);
        assert_eq!(cfg.fs_write, vec![PathBuf::from("./out")]);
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
