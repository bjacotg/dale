// Dale
// Copyright (C) 2026  bjacotg@gmail.com
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

use std::{
    fs,
    path::{Path, PathBuf},
};

use clap::Parser;
use serde::Deserialize;
use topcoat::context::{Cx, app_context};

use crate::db::DEFAULT_DATABASE_URL;

pub const DEFAULT_HOST: &str = "127.0.0.1";
pub const DEFAULT_PORT: u16 = 3000;
pub const DEFAULT_REMINDER_WINDOW_DAYS: i64 = 60;

#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(
    name = "dale",
    version,
    about = "Simple self-hosted Personal Relationship Manager"
)]
pub struct Cli {
    /// Path to a TOML configuration file
    #[arg(short, long, value_name = "PATH")]
    pub config: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub reminders: RemindersConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: DEFAULT_HOST.to_owned(),
            port: DEFAULT_PORT,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DatabaseConfig {
    pub url: String,
    pub seed: bool,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: DEFAULT_DATABASE_URL.to_owned(),
            seed: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RemindersConfig {
    pub window_days: i64,
}

impl Default for RemindersConfig {
    fn default() -> Self {
        Self {
            window_days: DEFAULT_REMINDER_WINDOW_DAYS,
        }
    }
}

impl Config {
    /// Defaults used when running without `--config` (e.g. under `topcoat dev`).
    pub fn dev_defaults() -> Self {
        Self {
            database: DatabaseConfig {
                url: DEFAULT_DATABASE_URL.to_owned(),
                seed: true,
            },
            ..Self::default()
        }
    }

    pub fn from_toml(input: &str) -> Result<Self, String> {
        let config: Self =
            toml::from_str(input).map_err(|err| format!("invalid TOML configuration: {err}"))?;
        config.validate()?;
        Ok(config)
    }

    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        let content = fs::read_to_string(path)
            .map_err(|err| format!("failed to read config file {}: {err}", path.display()))?;
        Self::from_toml(&content)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.server.host.trim().is_empty() {
            return Err("server.host cannot be empty".to_owned());
        }
        if self.database.url.trim().is_empty() {
            return Err("database.url cannot be empty".to_owned());
        }
        if self.reminders.window_days < 0 {
            return Err("reminders.window_days must be >= 0".to_owned());
        }
        Ok(())
    }
}

pub fn from_cx(cx: &Cx) -> Config {
    app_context::<Config>(cx).clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_config_flag_and_rejects_invalid_args() {
        assert_eq!(Cli::try_parse_from(["dale"]).unwrap().config, None);
        assert_eq!(
            Cli::try_parse_from(["dale", "--config", "/etc/dale.toml"])
                .unwrap()
                .config,
            Some(PathBuf::from("/etc/dale.toml"))
        );
        assert_eq!(
            Cli::try_parse_from(["dale", "-c", "dale.toml"])
                .unwrap()
                .config,
            Some(PathBuf::from("dale.toml"))
        );
        assert_eq!(
            Cli::try_parse_from(["dale", "--config=dale.toml"])
                .unwrap()
                .config,
            Some(PathBuf::from("dale.toml"))
        );

        assert!(Cli::try_parse_from(["dale", "--config"]).is_err());
        assert!(Cli::try_parse_from(["dale", "--config", "a.toml", "-c", "b.toml"]).is_err());
        assert!(Cli::try_parse_from(["dale", "--unknown"]).is_err());
    }

    #[test]
    fn from_toml_parses_defaults_and_overrides() {
        let minimal = Config::from_toml("").unwrap();
        assert_eq!(minimal, Config::default());
        assert!(!minimal.database.seed);

        let custom = Config::from_toml(
            r#"
            [server]
            host = "0.0.0.0"
            port = 8080

            [database]
            url = "sqlite:dale.db"
            seed = true

            [reminders]
            window_days = 30
            "#,
        )
        .unwrap();

        assert_eq!(custom.server.host, "0.0.0.0");
        assert_eq!(custom.server.port, 8080);
        assert_eq!(custom.database.url, "sqlite:dale.db");
        assert!(custom.database.seed);
        assert_eq!(custom.reminders.window_days, 30);
    }

    #[test]
    fn from_toml_rejects_unknown_fields_and_invalid_values() {
        assert!(Config::from_toml("unknown_key = 123").is_err());
        assert!(
            Config::from_toml(
                r#"
                [server]
                typo = true
                "#
            )
            .is_err()
        );
        assert!(
            Config::from_toml(
                r#"
                [reminders]
                window_days = -1
                "#
            )
            .is_err()
        );
        assert!(
            Config::from_toml(
                r#"
                [database]
                url = "   "
                "#
            )
            .is_err()
        );
    }
}
