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
use crate::commands::common::{
    check_clean_working_tree_for_rebase, check_clean_working_tree_for_start, resolve_bool_pair,
    resolve_branch_name,
};
use crate::config::GitFlowConfig;
use crate::error::AppError;
use crate::git;
use clap::{ArgAction, Subcommand};
use tracing::info;

#[derive(Subcommand, Debug)]
pub enum SupportAction {
    /// Start a new support branch
    Start {
        /// Fetch from origin before starting
        #[arg(short = 'F', long, action = ArgAction::SetTrue, overrides_with = "no_fetch")]
        fetch: bool,

        /// Do not fetch from origin before starting
        #[arg(long = "no-fetch", action = ArgAction::SetTrue, overrides_with = "fetch")]
        no_fetch: bool,

        version: String,
        base: String,
    },
    /// Rebase a support branch onto its base branch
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
    List {
        #[arg(short = 'v', long)]
        verbose: bool,
    },
}

impl Execute for SupportAction {
    fn execute(self) -> Result<(), AppError> {
        let ctx = git::RepoContext::discover()?;
        let config = GitFlowConfig::from_context(&ctx)?;

        match self {
            Self::Start {
                fetch,
                no_fetch,
                version,
                base,
            } => {
                let branch_name = format!("{}{}", config.support_prefix, version);
                let remote = ctx.remote_name();
                let do_fetch = resolve_bool_pair(
                    fetch,
                    no_fetch,
                    ctx.config_bool("gitflow.support.start.fetch"),
                    false,
                );

                check_clean_working_tree_for_start(&ctx)?;
                if !ctx.is_ancestor(&base, &config.main_branch)? {
                    return Err(AppError::Config(format!(
                        "Base '{}' is not an ancestor of '{}'. Support branches must start from production history.",
                        base, config.main_branch
                    )));
                }

                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-support-start",
                    &[&version, &remote, &branch_name, &base],
                )?;

                if do_fetch {
                    git::run_git_silent(&["fetch", "-q", &remote, &base], false)?;
                }

                info!("Starting support branch: {}", version);
                git::run_git_silent(&["checkout", "-b", &branch_name, &base], false)?;
                git::run_git_silent(
                    &[
                        "config",
                        "--local",
                        &format!("gitflow.branch.{}.base", branch_name),
                        &base,
                    ],
                    false,
                )?;

                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-support-start",
                    &[&version, &remote, &branch_name, &base],
                );
            }
            Self::Rebase {
                interactive,
                no_interactive,
                preserve_merges,
                no_preserve_merges,
                name,
            } => {
                let support_name = match name {
                    Some(n) => resolve_branch_name(&ctx, &config.support_prefix, &n, "support")?,
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.support_prefix, "support")?
                            .to_string()
                    }
                };
                check_clean_working_tree_for_rebase(&ctx)?;
                let branch_name = format!("{}{}", config.support_prefix, support_name);
                let base = ctx
                    .config_get(&format!("gitflow.branch.{}.base", branch_name))
                    .unwrap_or_else(|| config.main_branch.clone());
                let do_interactive = resolve_bool_pair(
                    interactive,
                    no_interactive,
                    ctx.config_bool("gitflow.support.rebase.interactive"),
                    false,
                );
                let do_preserve = resolve_bool_pair(
                    preserve_merges,
                    no_preserve_merges,
                    ctx.config_bool("gitflow.support.rebase.preserve-merges"),
                    false,
                );

                git::run_git_silent(&["checkout", &branch_name], false)?;

                let mut args = vec!["rebase"];
                if do_interactive {
                    args.push("-i");
                }
                if do_preserve {
                    args.push("--rebase-merges");
                }
                args.push(&base);

                git::run_git_interactive(&args, false)?;
            }
            Self::List { verbose } => {
                let prefix = config.support_prefix.clone();
                let branches = ctx.list_local_branches(&prefix)?;
                if branches.is_empty() {
                    info!("No support branches found.");
                } else {
                    info!("Support branches:");
                    for b in branches {
                        let short = b.strip_prefix(&prefix).unwrap_or(&b);
                        if verbose && let Some(summary) = ctx.branch_summary(&b) {
                            println!("  {} ({})", short, summary);
                        } else {
                            println!("  {}", short);
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
