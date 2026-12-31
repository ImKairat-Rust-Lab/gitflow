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
use crate::commands::common::CommonFinishFlags;
use crate::commands::topic::{TopicAction, TopicKind, execute_topic_action};
use crate::error::AppError;
use clap::{ArgAction, Subcommand};

#[derive(Subcommand, Debug)]
pub enum FeatureAction {
    /// Start a new feature branch
    Start {
        /// Fetch from origin before starting
        #[arg(short = 'F', long, action = ArgAction::SetTrue, overrides_with = "no_fetch")]
        fetch: bool,

        /// Do not fetch from origin before starting
        #[arg(long = "no-fetch", action = ArgAction::SetTrue, overrides_with = "fetch")]
        no_fetch: bool,

        name: String,
        base: Option<String>,
    },
    /// Finish a feature branch
    Finish {
        #[command(flatten)]
        common: CommonFinishFlags,

        /// Rebase instead of merge
        #[arg(short = 'r', long, action = ArgAction::SetTrue, overrides_with = "no_rebase", conflicts_with = "squash")]
        rebase: bool,

        /// Do not rebase before merging
        #[arg(long = "no-rebase", action = ArgAction::SetTrue, overrides_with = "rebase")]
        no_rebase: bool,

        /// Preserve merges while rebasing
        #[arg(long = "preserve-merges", action = ArgAction::SetTrue, overrides_with = "no_preserve_merges")]
        preserve_merges: bool,

        /// Do not preserve merges while rebasing
        #[arg(long = "no-preserve-merges", action = ArgAction::SetTrue, overrides_with = "preserve_merges")]
        no_preserve_merges: bool,

        /// Squash feature during merge
        #[arg(short = 'S', long, action = ArgAction::SetTrue, overrides_with = "no_squash", conflicts_with = "rebase")]
        squash: bool,

        /// Do not squash feature during merge
        #[arg(long = "no-squash", action = ArgAction::SetTrue, overrides_with = "squash")]
        no_squash: bool,

        /// Write list of squashed commits into SQUASH_MSG
        #[arg(long = "squash-info", action = ArgAction::SetTrue, overrides_with = "no_squash_info")]
        squash_info: bool,

        /// Do not write commit list into SQUASH_MSG
        #[arg(long = "no-squash-info", action = ArgAction::SetTrue, overrides_with = "squash_info")]
        no_squash_info: bool,

        /// Do not fast-forward even for a single commit
        #[arg(long = "no-ff", action = ArgAction::SetTrue, overrides_with = "ff")]
        no_ff: bool,

        /// Allow fast-forward for a single commit
        #[arg(long = "ff", action = ArgAction::SetTrue, overrides_with = "no_ff")]
        ff: bool,

        /// Keep remote branch after finishing
        #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_keepremote")]
        keepremote: bool,

        /// Delete remote branch after finishing
        #[arg(long = "no-keepremote", action = ArgAction::SetTrue, overrides_with = "keepremote")]
        no_keepremote: bool,

        /// Keep local branch after finishing
        #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_keeplocal")]
        keeplocal: bool,

        /// Delete local branch after finishing
        #[arg(long = "no-keeplocal", action = ArgAction::SetTrue, overrides_with = "keeplocal")]
        no_keeplocal: bool,

        /// Force delete feature branch after finish
        #[arg(short = 'D', long, action = ArgAction::SetTrue, overrides_with = "no_force_delete")]
        force_delete: bool,

        /// Do not force delete feature branch after finish
        #[arg(long = "no-force-delete", action = ArgAction::SetTrue, overrides_with = "force_delete")]
        no_force_delete: bool,

        /// Push to remote after finishing
        #[arg(short = 'p', long, action = ArgAction::SetTrue, overrides_with = "no_push")]
        push: bool,

        /// Do not push to remote after finishing
        #[arg(long = "no-push", action = ArgAction::SetTrue, overrides_with = "push")]
        no_push: bool,

        name: Option<String>,
    },
    Publish {
        name: Option<String>,
    },
    Track {
        name: String,
    },
    /// Pull changes from remote feature branch
    Pull {
        /// Rebase instead of merge
        #[arg(short = 'r', long)]
        rebase: bool,

        name: String,
    },
    Diff {
        name: Option<String>,
    },
    Rebase {
        #[arg(short = 'i', long, action = ArgAction::SetTrue, overrides_with = "no_interactive")]
        interactive: bool,
        #[arg(long = "no-interactive", action = ArgAction::SetTrue, overrides_with = "interactive")]
        no_interactive: bool,
        #[arg(short = 'p', long, action = ArgAction::SetTrue, overrides_with = "no_preserve_merges")]
        preserve_merges: bool,
        #[arg(long = "no-preserve-merges", action = ArgAction::SetTrue, overrides_with = "preserve_merges")]
        no_preserve_merges: bool,
        name: Option<String>,
    },
    #[command(visible_alias = "co")]
    Checkout {
        name: Option<String>,
    },
    /// Rename a feature branch
    Rename {
        new_name: String,
        old_name: Option<String>,
    },
    /// List all feature branches
    List {
        /// List remote branches as well
        #[arg(short = 'r', long)]
        remote: bool,
        /// Show more information (status relative to base branch)
        #[arg(short = 'v', long)]
        verbose: bool,
    },
    Delete {
        #[arg(short = 'f', long, action = ArgAction::SetTrue, overrides_with = "no_force")]
        force: bool,
        #[arg(long = "no-force", action = ArgAction::SetTrue, overrides_with = "force")]
        no_force: bool,
        #[arg(short = 'r', long, action = ArgAction::SetTrue, overrides_with = "no_remote")]
        remote: bool,
        #[arg(long = "no-remote", action = ArgAction::SetTrue, overrides_with = "remote")]
        no_remote: bool,
        name: String,
    },
}

impl From<FeatureAction> for TopicAction {
    fn from(action: FeatureAction) -> Self {
        match action {
            FeatureAction::Start {
                fetch,
                no_fetch,
                name,
                base,
            } => Self::Start {
                fetch,
                no_fetch,
                name,
                base,
            },
            FeatureAction::Finish {
                common,
                rebase,
                no_rebase,
                preserve_merges,
                no_preserve_merges,
                squash,
                no_squash,
                squash_info,
                no_squash_info,
                no_ff,
                ff,
                keepremote,
                no_keepremote,
                keeplocal,
                no_keeplocal,
                force_delete,
                no_force_delete,
                push,
                no_push,
                name,
            } => Self::Finish {
                common,
                rebase,
                no_rebase,
                preserve_merges,
                no_preserve_merges,
                squash,
                no_squash,
                squash_info,
                no_squash_info,
                no_ff,
                ff,
                keepremote,
                no_keepremote,
                keeplocal,
                no_keeplocal,
                force_delete,
                no_force_delete,
                push,
                no_push,
                name,
            },
            FeatureAction::Publish { name } => Self::Publish { name },
            FeatureAction::Track { name } => Self::Track { name },
            FeatureAction::Pull { rebase, name } => Self::Pull { rebase, name },
            FeatureAction::Diff { name } => Self::Diff { name },
            FeatureAction::Rebase {
                interactive,
                no_interactive,
                preserve_merges,
                no_preserve_merges,
                name,
            } => Self::Rebase {
                interactive,
                no_interactive,
                preserve_merges,
                no_preserve_merges,
                name,
            },
            FeatureAction::Checkout { name } => Self::Checkout { name },
            FeatureAction::Rename { new_name, old_name } => Self::Rename { new_name, old_name },
            FeatureAction::List { remote, verbose } => Self::List { remote, verbose },
            FeatureAction::Delete {
                force,
                no_force,
                remote,
                no_remote,
                name,
            } => Self::Delete {
                force,
                no_force,
                remote,
                no_remote,
                name,
            },
        }
    }
}

impl Execute for FeatureAction {
    fn execute(self) -> Result<(), AppError> {
        execute_topic_action(TopicKind::Feature, self.into())
    }
}
