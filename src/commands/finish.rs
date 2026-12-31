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
use crate::commands::common::{CommonFinishFlags, TaggingFlags};
use crate::commands::{BugfixAction, FeatureAction, HotfixAction, ReleaseAction};
use crate::config::GitFlowConfig;
use crate::error::AppError;
use crate::git;
use clap::Args;
use std::path::PathBuf;
use tracing::info;

#[derive(Args, Debug, Clone)]
pub struct FinishArgs {
    #[command(flatten)]
    pub common: CommonFinishFlags,

    #[command(flatten)]
    pub tagging: TaggingFlags,

    /// Rebase instead of merge (feature/bugfix)
    #[arg(short = 'r', long, conflicts_with = "squash")]
    pub rebase: bool,

    /// Squash during merge (feature/bugfix)
    #[arg(short = 'S', long, conflicts_with = "rebase")]
    pub squash: bool,

    /// Force delete branch after finish
    #[arg(short = 'D', long)]
    pub force_delete: bool,

    /// Push to remote after finishing
    #[arg(short = 'p', long)]
    pub push: bool,

    /// Skip back-merging into develop (release/hotfix)
    #[arg(short = 'b', long)]
    pub nobackmerge: bool,

    /// Use the given tag name instead of the default (release/hotfix)
    #[arg(short = 'T', long)]
    pub tagname: Option<String>,

    /// Read the tag message from a file (release/hotfix)
    #[arg(short = 'f', long)]
    pub messagefile: Option<PathBuf>,
}

impl Execute for FinishArgs {
    fn execute(self) -> Result<(), AppError> {
        let config = GitFlowConfig::load()?;
        let current = git::current_branch()?;

        if current.starts_with(&config.feature_prefix) {
            let name = current
                .trim_start_matches(&config.feature_prefix)
                .to_string();
            info!("Auto-detected feature branch: {}", name);
            FeatureAction::Finish {
                name: Some(name),
                common: self.common,
                rebase: self.rebase,
                squash: self.squash,
                force_delete: self.force_delete,
                push: self.push,
            }
            .execute()
        } else if current.starts_with(&config.release_prefix) {
            let version = current
                .trim_start_matches(&config.release_prefix)
                .to_string();
            info!("Auto-detected release branch: {}", version);
            ReleaseAction::Finish {
                version,
                common: self.common,
                tagging: self.tagging,
                push: self.push,
                nobackmerge: self.nobackmerge,
                force_delete: self.force_delete,
                tagname: self.tagname,
                messagefile: self.messagefile,
            }
            .execute()
        } else if current.starts_with(&config.hotfix_prefix) {
            let version = current
                .trim_start_matches(&config.hotfix_prefix)
                .to_string();
            info!("Auto-detected hotfix branch: {}", version);
            HotfixAction::Finish {
                version,
                common: self.common,
                tagging: self.tagging,
                push: self.push,
                nobackmerge: self.nobackmerge,
                force_delete: self.force_delete,
                tagname: self.tagname,
                messagefile: self.messagefile,
            }
            .execute()
        } else if current.starts_with(&config.bugfix_prefix) {
            let name = current
                .trim_start_matches(&config.bugfix_prefix)
                .to_string();
            info!("Auto-detected bugfix branch: {}", name);
            BugfixAction::Finish {
                name: Some(name),
                common: self.common,
                rebase: self.rebase,
                squash: self.squash,
                force_delete: self.force_delete,
                push: self.push,
            }
            .execute()
        } else {
            Err(AppError::Config(format!(
                "Branch '{}' does not match any Gitflow prefixes. Please use specific finish commands (e.g., 'gitflow feature finish').",
                current
            )))
        }
    }
}
