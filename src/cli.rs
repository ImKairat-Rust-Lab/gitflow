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

use crate::commands::{
    BugfixAction, ConfigAction, DeleteArgs, FeatureAction, FinishArgs, HotfixAction, InitArgs,
    LogArgs, PublishArgs, RebaseArgs, ReleaseAction, SupportAction, VersionArgs,
};
use crate::error::AppError;
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{Shell, generate};

#[derive(Parser, Debug)]
#[command(
    name = "gitflow",
    about = "Oxidized Gitflow: A high-performance Gitflow AVH implementation in Rust",
    version,
    arg_required_else_help = true,
    styles = clap::builder::Styles::styled()
)]
pub struct Cli {
    /// Show what commands would be executed without making any changes
    #[arg(long, global = true)]
    pub dry_run: bool,

    /// Print each git command as it is executed
    #[arg(long, global = true)]
    pub showcommands: bool,

    #[command(subcommand)]
    pub command: GitFlowCommands,
}

#[derive(Subcommand, Debug)]
pub enum GitFlowCommands {
    /// Install the binary to ~/.local/bin and setup shell completions
    Install,

    /// Initialize a new git repo with support for the branching model.
    Init(InitArgs),

    /// Manage your feature branches.
    Feature {
        #[command(subcommand)]
        action: FeatureAction,
    },

    /// Manage your release branches.
    Release {
        #[command(subcommand)]
        action: ReleaseAction,
    },

    /// Manage your hotfix branches.
    Hotfix {
        #[command(subcommand)]
        action: HotfixAction,
    },

    /// Manage your support branches.
    Support {
        #[command(subcommand)]
        action: SupportAction,
    },

    /// Manage your bugfix branches.
    Bugfix {
        #[command(subcommand)]
        action: BugfixAction,
    },

    /// Automatically finish the current branch (feature, release, hotfix, or bugfix)
    Finish(FinishArgs),

    /// Automatically publish the current branch (feature, release, hotfix, or bugfix)
    Publish(PublishArgs),

    /// Automatically delete the current branch (feature, release, hotfix, or bugfix)
    Delete(DeleteArgs),

    /// Automatically rebase the current branch (feature, release, hotfix, or bugfix)
    Rebase(RebaseArgs),

    /// Shows version information
    Version(VersionArgs),

    /// Show log deviating from base branch
    Log(LogArgs),

    /// Manage your git-flow configuration
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },

    /// Generate shell completions (bash, zsh, fish, powershell, elvish)
    Completions {
        /// Shell to generate completions for
        shell: Shell,
    },
}

pub trait Execute {
    fn execute(self) -> Result<(), AppError>;
}

impl Execute for GitFlowCommands {
    fn execute(self) -> Result<(), AppError> {
        match self {
            Self::Init(args) => args.execute(),
            Self::Feature { action } => action.execute(),
            Self::Release { action } => action.execute(),
            Self::Hotfix { action } => action.execute(),
            Self::Support { action } => action.execute(),
            Self::Bugfix { action } => action.execute(),
            Self::Finish(args) => args.execute(),
            Self::Publish(args) => args.execute(),
            Self::Delete(args) => args.execute(),
            Self::Rebase(args) => args.execute(),
            Self::Install => crate::commands::run_install(),
            Self::Version(args) => args.execute(),
            Self::Log(args) => args.execute(),
            Self::Config { action } => action.execute(),
            Self::Completions { shell } => {
                let mut cmd = Cli::command();
                generate(shell, &mut cmd, "gitflow", &mut std::io::stdout());
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_command_debug_assert() {
        Cli::command().debug_assert();
    }
}
