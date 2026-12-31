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
use clap::{ArgAction, Args};
use std::path::PathBuf;
use tracing::info;

#[derive(Args, Debug, Clone)]
pub struct FinishArgs {
    #[command(flatten)]
    pub common: CommonFinishFlags,

    #[command(flatten)]
    pub tagging: TaggingFlags,

    /// Rebase instead of merge (feature/bugfix)
    #[arg(short = 'r', long, action = ArgAction::SetTrue, overrides_with = "no_rebase", conflicts_with = "squash")]
    pub rebase: bool,

    /// Do not rebase before merging (feature/bugfix)
    #[arg(long = "no-rebase", action = ArgAction::SetTrue, overrides_with = "rebase")]
    pub no_rebase: bool,

    /// Preserve merges while rebasing (feature/bugfix)
    #[arg(long = "preserve-merges", action = ArgAction::SetTrue, overrides_with = "no_preserve_merges")]
    pub preserve_merges: bool,

    /// Do not preserve merges while rebasing (feature/bugfix)
    #[arg(long = "no-preserve-merges", action = ArgAction::SetTrue, overrides_with = "preserve_merges")]
    pub no_preserve_merges: bool,

    /// Squash during merge
    #[arg(short = 'S', long, action = ArgAction::SetTrue, overrides_with = "no_squash", conflicts_with = "rebase")]
    pub squash: bool,

    /// Do not squash during merge
    #[arg(long = "no-squash", action = ArgAction::SetTrue, overrides_with = "squash")]
    pub no_squash: bool,

    /// Write list of squashed commits into SQUASH_MSG
    #[arg(long = "squash-info", action = ArgAction::SetTrue, overrides_with = "no_squash_info")]
    pub squash_info: bool,

    /// Do not write commit list into SQUASH_MSG
    #[arg(long = "no-squash-info", action = ArgAction::SetTrue, overrides_with = "squash_info")]
    pub no_squash_info: bool,

    /// Do not fast-forward even for a single commit (feature/bugfix)
    #[arg(long = "no-ff", action = ArgAction::SetTrue, overrides_with = "ff")]
    pub no_ff: bool,

    /// Allow fast-forward for a single commit (feature/bugfix)
    #[arg(long = "ff", action = ArgAction::SetTrue, overrides_with = "no_ff")]
    pub ff: bool,

    /// Keep remote branch after finishing
    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_keepremote")]
    pub keepremote: bool,

    /// Delete remote branch after finishing
    #[arg(long = "no-keepremote", action = ArgAction::SetTrue, overrides_with = "keepremote")]
    pub no_keepremote: bool,

    /// Keep local branch after finishing
    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_keeplocal")]
    pub keeplocal: bool,

    /// Delete local branch after finishing
    #[arg(long = "no-keeplocal", action = ArgAction::SetTrue, overrides_with = "keeplocal")]
    pub no_keeplocal: bool,

    /// Force delete branch after finish
    #[arg(short = 'D', long, action = ArgAction::SetTrue, overrides_with = "no_force_delete")]
    pub force_delete: bool,

    /// Do not force delete branch after finish
    #[arg(long = "no-force-delete", action = ArgAction::SetTrue, overrides_with = "force_delete")]
    pub no_force_delete: bool,

    /// Push to remote after finishing
    #[arg(short = 'p', long, action = ArgAction::SetTrue, overrides_with = "no_push")]
    pub push: bool,

    /// Do not push to remote after finishing
    #[arg(long = "no-push", action = ArgAction::SetTrue, overrides_with = "push")]
    pub no_push: bool,

    /// Merge branch directly into develop instead of main/tag (release/hotfix)
    #[arg(short = 'b', long, action = ArgAction::SetTrue, overrides_with = "no_nobackmerge")]
    pub nobackmerge: bool,

    /// Back-merge tag/main into develop (release/hotfix)
    #[arg(long = "no-nobackmerge", action = ArgAction::SetTrue, overrides_with = "nobackmerge")]
    pub no_nobackmerge: bool,

    /// Skip back-merging into develop completely (release)
    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_nodevelopmerge")]
    pub nodevelopmerge: bool,

    /// Perform back-merge into develop (release)
    #[arg(long = "no-nodevelopmerge", action = ArgAction::SetTrue, overrides_with = "nodevelopmerge")]
    pub no_nodevelopmerge: bool,

    /// Push production (main) branch after finishing (release)
    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_pushproduction")]
    pub pushproduction: bool,

    /// Do not push production (main) branch after finishing (release)
    #[arg(long = "no-pushproduction", action = ArgAction::SetTrue, overrides_with = "pushproduction")]
    pub no_pushproduction: bool,

    /// Push develop branch after finishing (release)
    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_pushdevelop")]
    pub pushdevelop: bool,

    /// Do not push develop branch after finishing (release)
    #[arg(long = "no-pushdevelop", action = ArgAction::SetTrue, overrides_with = "pushdevelop")]
    pub no_pushdevelop: bool,

    /// Push tags after finishing (release)
    #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_pushtag")]
    pub pushtag: bool,

    /// Do not push tags after finishing (release)
    #[arg(long = "no-pushtag", action = ArgAction::SetTrue, overrides_with = "pushtag")]
    pub no_pushtag: bool,

    /// Fast-forward local main branch to origin/main if behind (release)
    #[arg(long = "ff-master", action = ArgAction::SetTrue, overrides_with = "no_ff_master")]
    pub ff_master: bool,

    /// Do not fast-forward local main branch automatically (release)
    #[arg(long = "no-ff-master", action = ArgAction::SetTrue, overrides_with = "ff_master")]
    pub no_ff_master: bool,

    /// Open editor for merge commit messages (release)
    #[arg(short = 'e', long, action = ArgAction::SetTrue, overrides_with = "no_edit")]
    pub edit: bool,

    /// Pass --no-edit to merge commands (release)
    #[arg(long = "no-edit", action = ArgAction::SetTrue, overrides_with = "edit")]
    pub no_edit: bool,

    /// Use the given tag name instead of the default (release/hotfix)
    #[arg(short = 'T', long)]
    pub tagname: Option<String>,

    /// Read the tag message from a file (release/hotfix)
    #[arg(short = 'f', long)]
    pub messagefile: Option<PathBuf>,
}

#[derive(Args, Debug, Clone)]
pub struct PublishArgs {}

#[derive(Args, Debug, Clone)]
pub struct DeleteArgs {
    /// Force delete the branch
    #[arg(short = 'f', long, action = ArgAction::SetTrue, overrides_with = "no_force")]
    pub force: bool,

    /// Do not force delete the branch
    #[arg(long = "no-force", action = ArgAction::SetTrue, overrides_with = "force")]
    pub no_force: bool,

    /// Delete remote branch as well
    #[arg(short = 'r', long, action = ArgAction::SetTrue, overrides_with = "no_remote")]
    pub remote: bool,

    /// Do not delete remote branch
    #[arg(long = "no-remote", action = ArgAction::SetTrue, overrides_with = "remote")]
    pub no_remote: bool,
}

#[derive(Args, Debug, Clone)]
pub struct RebaseArgs {
    /// Interactive rebase
    #[arg(short = 'i', long, action = ArgAction::SetTrue, overrides_with = "no_interactive")]
    pub interactive: bool,

    /// Non-interactive rebase
    #[arg(long = "no-interactive", action = ArgAction::SetTrue, overrides_with = "interactive")]
    pub no_interactive: bool,

    /// Preserve merges while rebasing
    #[arg(short = 'p', long, action = ArgAction::SetTrue, overrides_with = "no_preserve_merges")]
    pub preserve_merges: bool,

    /// Do not preserve merges while rebasing
    #[arg(long = "no-preserve-merges", action = ArgAction::SetTrue, overrides_with = "preserve_merges")]
    pub no_preserve_merges: bool,
}

enum BranchKind {
    Feature(String),
    Release(String),
    Hotfix(String),
    Bugfix(String),
}

fn detect_shorthand_branch(
    current: &str,
    config: &GitFlowConfig,
    command_name: &str,
) -> Result<BranchKind, AppError> {
    if let Some(name) = current.strip_prefix(&config.feature_prefix) {
        Ok(BranchKind::Feature(name.to_string()))
    } else if let Some(version) = current.strip_prefix(&config.release_prefix) {
        Ok(BranchKind::Release(version.to_string()))
    } else if let Some(version) = current.strip_prefix(&config.hotfix_prefix) {
        Ok(BranchKind::Hotfix(version.to_string()))
    } else if let Some(name) = current.strip_prefix(&config.bugfix_prefix) {
        Ok(BranchKind::Bugfix(name.to_string()))
    } else {
        Err(AppError::Config(format!(
            "Branch '{}' does not match any Gitflow prefixes. Please use specific {} commands (e.g., 'gitflow feature {}').",
            current, command_name, command_name
        )))
    }
}

impl Execute for FinishArgs {
    fn execute(self) -> Result<(), AppError> {
        let ctx = git::RepoContext::discover()?;
        let config = GitFlowConfig::from_context(&ctx)?;
        let current = ctx.current_branch()?;

        match detect_shorthand_branch(&current, &config, "finish")? {
            BranchKind::Feature(name) => {
                info!("Auto-detected feature branch: {}", name);
                FeatureAction::Finish {
                    name: Some(name),
                    common: self.common,
                    rebase: self.rebase,
                    no_rebase: self.no_rebase,
                    preserve_merges: self.preserve_merges,
                    no_preserve_merges: self.no_preserve_merges,
                    squash: self.squash,
                    no_squash: self.no_squash,
                    squash_info: self.squash_info,
                    no_squash_info: self.no_squash_info,
                    no_ff: self.no_ff,
                    ff: self.ff,
                    keepremote: self.keepremote,
                    no_keepremote: self.no_keepremote,
                    keeplocal: self.keeplocal,
                    no_keeplocal: self.no_keeplocal,
                    force_delete: self.force_delete,
                    no_force_delete: self.no_force_delete,
                    push: self.push,
                    no_push: self.no_push,
                }
                .execute()
            }
            BranchKind::Release(version) => {
                info!("Auto-detected release branch: {}", version);
                ReleaseAction::Finish {
                    version: None,
                    common: self.common,
                    tagging: self.tagging,
                    push: self.push,
                    no_push: self.no_push,
                    pushproduction: self.pushproduction,
                    no_pushproduction: self.no_pushproduction,
                    pushdevelop: self.pushdevelop,
                    no_pushdevelop: self.no_pushdevelop,
                    pushtag: self.pushtag,
                    no_pushtag: self.no_pushtag,
                    nobackmerge: self.nobackmerge,
                    no_nobackmerge: self.no_nobackmerge,
                    nodevelopmerge: self.nodevelopmerge,
                    no_nodevelopmerge: self.no_nodevelopmerge,
                    squash: self.squash,
                    no_squash: self.no_squash,
                    squash_info: self.squash_info,
                    no_squash_info: self.no_squash_info,
                    keepremote: self.keepremote,
                    no_keepremote: self.no_keepremote,
                    keeplocal: self.keeplocal,
                    no_keeplocal: self.no_keeplocal,
                    force_delete: self.force_delete,
                    no_force_delete: self.no_force_delete,
                    ff_master: self.ff_master,
                    no_ff_master: self.no_ff_master,
                    edit: self.edit,
                    no_edit: self.no_edit,
                    tagname: self.tagname,
                    messagefile: self.messagefile,
                }
                .execute()
            }
            BranchKind::Hotfix(version) => {
                info!("Auto-detected hotfix branch: {}", version);
                HotfixAction::Finish {
                    version: None,
                    common: self.common,
                    tagging: self.tagging,
                    push: self.push,
                    no_push: self.no_push,
                    nobackmerge: self.nobackmerge,
                    no_nobackmerge: self.no_nobackmerge,
                    squash: self.squash,
                    no_squash: self.no_squash,
                    squash_info: self.squash_info,
                    no_squash_info: self.no_squash_info,
                    keepremote: self.keepremote,
                    no_keepremote: self.no_keepremote,
                    keeplocal: self.keeplocal,
                    no_keeplocal: self.no_keeplocal,
                    force_delete: self.force_delete,
                    no_force_delete: self.no_force_delete,
                    tagname: self.tagname,
                    messagefile: self.messagefile,
                }
                .execute()
            }
            BranchKind::Bugfix(name) => {
                info!("Auto-detected bugfix branch: {}", name);
                BugfixAction::Finish {
                    name: Some(name),
                    common: self.common,
                    rebase: self.rebase,
                    no_rebase: self.no_rebase,
                    preserve_merges: self.preserve_merges,
                    no_preserve_merges: self.no_preserve_merges,
                    squash: self.squash,
                    no_squash: self.no_squash,
                    squash_info: self.squash_info,
                    no_squash_info: self.no_squash_info,
                    no_ff: self.no_ff,
                    ff: self.ff,
                    keepremote: self.keepremote,
                    no_keepremote: self.no_keepremote,
                    keeplocal: self.keeplocal,
                    no_keeplocal: self.no_keeplocal,
                    force_delete: self.force_delete,
                    no_force_delete: self.no_force_delete,
                    push: self.push,
                    no_push: self.no_push,
                }
                .execute()
            }
        }
    }
}

impl Execute for PublishArgs {
    fn execute(self) -> Result<(), AppError> {
        let ctx = git::RepoContext::discover()?;
        let config = GitFlowConfig::from_context(&ctx)?;
        let current = ctx.current_branch()?;

        match detect_shorthand_branch(&current, &config, "publish")? {
            BranchKind::Feature(name) => FeatureAction::Publish { name: Some(name) }.execute(),
            BranchKind::Release(version) => ReleaseAction::Publish {
                version: Some(version),
            }
            .execute(),
            BranchKind::Hotfix(version) => HotfixAction::Publish {
                version: Some(version),
            }
            .execute(),
            BranchKind::Bugfix(name) => BugfixAction::Publish { name: Some(name) }.execute(),
        }
    }
}

impl Execute for DeleteArgs {
    fn execute(self) -> Result<(), AppError> {
        let ctx = git::RepoContext::discover()?;
        let config = GitFlowConfig::from_context(&ctx)?;
        let current = ctx.current_branch()?;

        match detect_shorthand_branch(&current, &config, "delete")? {
            BranchKind::Feature(name) => FeatureAction::Delete {
                force: self.force,
                no_force: self.no_force,
                remote: self.remote,
                no_remote: self.no_remote,
                name,
            }
            .execute(),
            BranchKind::Release(version) => ReleaseAction::Delete {
                force: self.force,
                no_force: self.no_force,
                remote: self.remote,
                no_remote: self.no_remote,
                version,
            }
            .execute(),
            BranchKind::Hotfix(version) => HotfixAction::Delete {
                force: self.force,
                no_force: self.no_force,
                remote: self.remote,
                no_remote: self.no_remote,
                version,
            }
            .execute(),
            BranchKind::Bugfix(name) => BugfixAction::Delete {
                force: self.force,
                no_force: self.no_force,
                remote: self.remote,
                no_remote: self.no_remote,
                name,
            }
            .execute(),
        }
    }
}

impl Execute for RebaseArgs {
    fn execute(self) -> Result<(), AppError> {
        let ctx = git::RepoContext::discover()?;
        let config = GitFlowConfig::from_context(&ctx)?;
        let current = ctx.current_branch()?;

        match detect_shorthand_branch(&current, &config, "rebase")? {
            BranchKind::Feature(name) => FeatureAction::Rebase {
                interactive: self.interactive,
                no_interactive: self.no_interactive,
                preserve_merges: self.preserve_merges,
                no_preserve_merges: self.no_preserve_merges,
                name: Some(name),
            }
            .execute(),
            BranchKind::Release(version) => ReleaseAction::Rebase {
                interactive: self.interactive,
                no_interactive: self.no_interactive,
                preserve_merges: self.preserve_merges,
                no_preserve_merges: self.no_preserve_merges,
                name: Some(version),
            }
            .execute(),
            BranchKind::Hotfix(version) => HotfixAction::Rebase {
                interactive: self.interactive,
                no_interactive: self.no_interactive,
                preserve_merges: self.preserve_merges,
                no_preserve_merges: self.no_preserve_merges,
                version: Some(version),
            }
            .execute(),
            BranchKind::Bugfix(name) => BugfixAction::Rebase {
                interactive: self.interactive,
                no_interactive: self.no_interactive,
                preserve_merges: self.preserve_merges,
                no_preserve_merges: self.no_preserve_merges,
                name: Some(name),
            }
            .execute(),
        }
    }
}
