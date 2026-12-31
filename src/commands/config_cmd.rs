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
use crate::commands::common::resolve_config_option;
use crate::error::AppError;
use crate::git;
use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum ConfigAction {
    /// Show the git-flow configurations
    List {
        /// Read from local repository config
        #[arg(long, conflicts_with_all = ["global", "system", "file"])]
        local: bool,
        /// Read from global user config
        #[arg(long, conflicts_with_all = ["local", "system", "file"])]
        global: bool,
        /// Read from system config
        #[arg(long, conflicts_with_all = ["local", "global", "file"])]
        system: bool,
        /// Read from the given config file
        #[arg(long, conflicts_with_all = ["local", "global", "system"])]
        file: Option<String>,
    },
    /// Set the git-flow configuration option to the given value
    Set {
        /// Write to local repository config
        #[arg(long, conflicts_with_all = ["global", "system", "file"])]
        local: bool,
        /// Write to global user config
        #[arg(long, conflicts_with_all = ["local", "system", "file"])]
        global: bool,
        /// Write to system config
        #[arg(long, conflicts_with_all = ["local", "global", "file"])]
        system: bool,
        /// Write to the given config file
        #[arg(long, conflicts_with_all = ["local", "global", "system"])]
        file: Option<String>,
        option: String,
        value: String,
    },
    /// Remove a git-flow configuration option
    Unset {
        /// Remove from local repository config
        #[arg(long, conflicts_with_all = ["global", "system", "file"])]
        local: bool,
        /// Remove from global user config
        #[arg(long, conflicts_with_all = ["local", "system", "file"])]
        global: bool,
        /// Remove from system config
        #[arg(long, conflicts_with_all = ["local", "global", "file"])]
        system: bool,
        /// Remove from the given config file
        #[arg(long, conflicts_with_all = ["local", "global", "system"])]
        file: Option<String>,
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

fn push_scope_args<'a>(
    args: &mut Vec<&'a str>,
    local: bool,
    global: bool,
    system: bool,
    file: &'a Option<String>,
) {
    if local {
        args.push("--local");
    } else if global {
        args.push("--global");
    } else if system {
        args.push("--system");
    } else if let Some(path) = file {
        args.push("--file");
        args.push(path);
    }
}

impl Execute for ConfigAction {
    fn execute(self) -> Result<(), AppError> {
        match self {
            Self::List {
                local,
                global,
                system,
                file,
            } => {
                let mut args = vec!["config"];
                push_scope_args(&mut args, local, global, system, &file);
                args.extend(["--get-regexp", "^gitflow"]);
                match git::run_git_readonly(&args) {
                    Ok(output) => {
                        println!("{}", output);
                    }
                    Err(_) => {
                        println!("No gitflow configuration found.");
                    }
                }
            }
            Self::Set {
                local,
                global,
                system,
                file,
                option,
                value,
            } => {
                let key = resolve_config_option(&option);
                let mut args = vec!["config"];
                push_scope_args(&mut args, local, global, system, &file);
                args.push(&key);
                args.push(&value);
                git::run_git_silent(&args, false)?;
            }
            Self::Unset {
                local,
                global,
                system,
                file,
                option,
            } => {
                let key = resolve_config_option(&option);
                let mut args = vec!["config"];
                push_scope_args(&mut args, local, global, system, &file);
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
                    if let Ok(val) = git::run_git_readonly(&["config", "--get", &key]) {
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
