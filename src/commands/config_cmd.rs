// Copyright (C) 2026 Kairat Kubanychbek uulu <https://github.com/ImKairat>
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
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use crate::cli::Execute;
use crate::error::AppError;
use crate::git;
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum ConfigAction {
    /// Show the git-flow configurations
    List,
    /// Set the git-flow configuration option to the given value
    Set {
        /// Write to local repository config
        #[arg(long, conflicts_with = "global")]
        local: bool,
        /// Write to global user config
        #[arg(long, conflicts_with = "local")]
        global: bool,
        option: String,
        value: String,
    },
    /// Remove a git-flow configuration option
    Unset {
        /// Remove from local repository config
        #[arg(long, conflicts_with = "global")]
        local: bool,
        /// Remove from global user config
        #[arg(long, conflicts_with = "local")]
        global: bool,
        option: String,
    },
    /// Set the given base for the given branch
    Base {
        #[arg(long)]
        get: bool,
        #[arg(long)]
        set: bool,
        branch: String,
        base: Option<String>,
    },
}

impl Execute for ConfigAction {
    fn execute(self) -> Result<(), AppError> {
        match self {
            Self::List => match git::run_git(&["config", "--get-regexp", "^gitflow"], false) {
                Ok(output) => {
                    println!("{}", output);
                }
                Err(_) => {
                    println!("No gitflow configuration found.");
                }
            },
            Self::Set {
                local,
                global,
                option,
                value,
            } => {
                let key = if option.starts_with("gitflow.") {
                    option
                } else {
                    format!("gitflow.{}", option)
                };
                let mut args = vec!["config"];
                if local {
                    args.push("--local");
                } else if global {
                    args.push("--global");
                }
                args.push(&key);
                args.push(&value);
                git::run_git_silent(&args, false)?;
            }
            Self::Unset {
                local,
                global,
                option,
            } => {
                let key = if option.starts_with("gitflow.") {
                    option
                } else {
                    format!("gitflow.{}", option)
                };
                let mut args = vec!["config"];
                if local {
                    args.push("--local");
                } else if global {
                    args.push("--global");
                }
                args.push("--unset");
                args.push(&key);
                git::run_git_silent(&args, false)?;
            }
            Self::Base {
                get,
                set,
                branch,
                base,
            } => {
                let key = format!("gitflow.branch.{}.base", branch);
                if get || (!set && base.is_none()) {
                    if let Ok(val) = git::run_git(&["config", "--get", &key], false) {
                        println!("{}", val);
                    }
                } else if set || base.is_some() {
                    if let Some(b) = base {
                        git::run_git_silent(&["config", &key, &b], false)?;
                    } else {
                        return Err(AppError::Config(
                            "Must provide a base value when setting".to_string(),
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}
