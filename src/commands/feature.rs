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
    CommonFinishFlags, check_clean_working_tree_for_rebase, checkout_before_delete,
    clear_merge_base, create_squash_message, read_merge_base, rename_branch_flow,
    resolve_bool_pair, resolve_branch_name, write_merge_base,
};
use crate::config::GitFlowConfig;
use crate::error::AppError;
use crate::git::{self, RefComparison};
use clap::{ArgAction, Subcommand};
use tracing::info;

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

impl Execute for FeatureAction {
    fn execute(self) -> Result<(), AppError> {
        let ctx = git::RepoContext::discover()?;
        let config = GitFlowConfig::from_context(&ctx)?;

        match self {
            Self::Start {
                fetch,
                no_fetch,
                name,
                base,
            } => {
                let base = base.unwrap_or_else(|| config.develop_branch.clone());
                let branch_name = format!("{}{}", config.feature_prefix, name);
                let remote = ctx.remote_name();
                let do_fetch = resolve_bool_pair(
                    fetch,
                    no_fetch,
                    ctx.config_bool("gitflow.feature.start.fetch"),
                    false,
                );

                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-feature-start",
                    &[&name, &remote, &branch_name, &base],
                )?;

                if do_fetch {
                    git::run_git_silent(&["fetch", "-q", &remote, &base], false)?;
                }

                info!("Starting feature: {}", name);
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
                info!("Switched to a new branch '{}'", branch_name);

                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-feature-start",
                    &[&name, &remote, &branch_name, &base],
                );
            }
            Self::Finish {
                name,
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
            } => {
                let name = match name {
                    Some(n) => resolve_branch_name(&ctx, &config.feature_prefix, &n, "feature")?,
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.feature_prefix, "feature")?
                            .to_string()
                    }
                };
                let branch_name = format!("{}{}", config.feature_prefix, name);
                let saved_merge = read_merge_base(&ctx);
                let resuming = saved_merge.as_ref().is_some_and(|(_, b)| b == &branch_name);
                let base_branch = saved_merge
                    .as_ref()
                    .filter(|(_, b)| b == &branch_name)
                    .map(|(base, _)| base.clone())
                    .or_else(|| ctx.config_get(&format!("gitflow.branch.{}.base", branch_name)))
                    .unwrap_or_else(|| config.develop_branch.clone());

                if resuming {
                    if ctx.git_dir().join("MERGE_HEAD").exists() {
                        return Err(AppError::Config(
                            "Merge conflicts are still unresolved. Resolve conflicts, commit, and re-run `gitflow feature finish`."
                                .to_string(),
                        ));
                    }
                    let current = ctx.current_branch()?;
                    if current != base_branch {
                        return Err(AppError::Config(format!(
                            "Expected to resume merge on branch '{}', but currently on '{}'.",
                            base_branch, current
                        )));
                    }
                }

                let do_fetch = resolve_bool_pair(
                    common.fetch,
                    common.no_fetch,
                    ctx.config_bool("gitflow.feature.finish.fetch"),
                    false,
                );
                let do_rebase = resolve_bool_pair(
                    rebase,
                    no_rebase,
                    ctx.config_bool("gitflow.feature.finish.rebase"),
                    false,
                );
                let do_preserve = resolve_bool_pair(
                    preserve_merges,
                    no_preserve_merges,
                    ctx.config_bool("gitflow.feature.finish.preserve-merges"),
                    false,
                );
                let do_squash = resolve_bool_pair(
                    squash,
                    no_squash,
                    ctx.config_bool("gitflow.feature.finish.squash"),
                    false,
                );
                let do_squash_info = resolve_bool_pair(
                    squash_info,
                    no_squash_info,
                    ctx.config_bool("gitflow.feature.finish.squash-info"),
                    false,
                );
                let do_no_ff = resolve_bool_pair(
                    no_ff,
                    ff,
                    ctx.config_bool("gitflow.feature.finish.no-ff"),
                    false,
                );
                let do_keep = resolve_bool_pair(
                    common.keep,
                    common.no_keep,
                    ctx.config_bool("gitflow.feature.finish.keep"),
                    false,
                );
                let do_keep_remote = do_keep
                    || resolve_bool_pair(
                        keepremote,
                        no_keepremote,
                        ctx.config_bool("gitflow.feature.finish.keepremote"),
                        false,
                    );
                let do_keep_local = do_keep
                    || resolve_bool_pair(
                        keeplocal,
                        no_keeplocal,
                        ctx.config_bool("gitflow.feature.finish.keeplocal"),
                        false,
                    );
                let do_force_delete = resolve_bool_pair(
                    force_delete,
                    no_force_delete,
                    ctx.config_bool("gitflow.feature.finish.force-delete"),
                    false,
                );
                let do_push = resolve_bool_pair(
                    push,
                    no_push,
                    ctx.config_bool("gitflow.feature.finish.push"),
                    false,
                );

                // Workspace safety check
                if !ctx.is_working_tree_clean()? {
                    return Err(AppError::Config(
                        "Working tree is not clean. Commit or stash your changes first."
                            .to_string(),
                    ));
                }

                let remote = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-feature-finish",
                    &[&name, &remote, &branch_name],
                )?;

                if do_fetch {
                    git::run_git_silent(&["fetch", &remote], false)?;
                }

                let already_merged = resuming
                    && matches!(
                        ctx.compare_refs(&branch_name, &base_branch),
                        Ok(RefComparison::Equal | RefComparison::Behind)
                    );

                if !already_merged {
                    // Rebase feature branch onto base first if requested
                    if do_rebase {
                        git::run_git_silent(&["checkout", &branch_name], false)?;
                        let mut rebase_args = vec!["rebase"];
                        if do_preserve {
                            rebase_args.push("--rebase-merges");
                        }
                        rebase_args.push(&base_branch);
                        git::run_git_interactive(&rebase_args, false)?;
                    }

                    // Checkout base branch
                    git::run_git_silent(&["checkout", &base_branch], false)?;

                    // Merge/Squash
                    if do_squash {
                        let squash_msg_file = if do_squash_info {
                            create_squash_message(&ctx, &base_branch, &branch_name)?
                        } else {
                            None
                        };
                        if let Err(err) =
                            git::run_git_interactive(&["merge", "--squash", &branch_name], false)
                        {
                            let _ = write_merge_base(&ctx, &base_branch, &branch_name);
                            return Err(err);
                        }
                        if let Some(msg_file) = squash_msg_file {
                            let msg_path = msg_file.to_string_lossy().to_string();
                            git::run_git_interactive(&["commit", "-F", &msg_path], false)?;
                            let _ = std::fs::remove_file(&msg_file);
                        } else {
                            git::run_git_interactive(
                                &["commit", "-m", &format!("Finish feature {}", name)],
                                false,
                            )?;
                        }
                    } else {
                        let single_commit = !do_no_ff
                            && ctx
                                .commit_count_between(&base_branch, &branch_name, 2)
                                .unwrap_or(2)
                                == 1;
                        let merge_flag = if single_commit { "--ff" } else { "--no-ff" };
                        if let Err(err) =
                            git::run_git_interactive(&["merge", merge_flag, &branch_name], false)
                        {
                            let _ = write_merge_base(&ctx, &base_branch, &branch_name);
                            return Err(AppError::Config(format!(
                                "There were merge conflicts. Resolve them, commit the result, and re-run `gitflow feature finish {}`.\n{}",
                                name, err
                            )));
                        }
                    }
                }

                if resuming {
                    clear_merge_base(&ctx);
                }

                // Delete remote branch unless kept
                if !do_keep_remote && ctx.remote_branch_exists(&remote, &branch_name) {
                    git::run_git_silent(&["push", &remote, "--delete", &branch_name], false)?;
                }

                // Delete local branch unless kept
                if !do_keep_local {
                    let delete_flag = if do_force_delete || do_squash {
                        "-D"
                    } else {
                        "-d"
                    };
                    git::run_git_silent(&["branch", delete_flag, &branch_name], false)?;
                }

                if do_push {
                    git::run_git_silent(&["push", &remote, &base_branch], false)?;
                }

                info!(
                    "Feature '{}' finished and merged into '{}'",
                    name, base_branch
                );

                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-feature-finish",
                    &[&name, &remote, &branch_name],
                );
            }
            Self::Publish { name } => {
                let name = match name {
                    Some(n) => resolve_branch_name(&ctx, &config.feature_prefix, &n, "feature")?,
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.feature_prefix, "feature")?
                            .to_string()
                    }
                };
                let branch_name = format!("{}{}", config.feature_prefix, name);
                let remote = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-feature-publish",
                    &[&name, &remote, &branch_name],
                )?;

                git::run_git_silent(&["push", "-u", &remote, &branch_name], false)?;
                info!("Feature '{}' published to {}", name, remote);

                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-feature-publish",
                    &[&name, &remote, &branch_name],
                );
            }
            Self::Track { name } => {
                let branch_name = format!("{}{}", config.feature_prefix, name);
                let remote = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-feature-track",
                    &[&name, &remote, &branch_name],
                )?;
                git::run_git_silent(
                    &[
                        "checkout",
                        "-b",
                        &branch_name,
                        &format!("{}/{}", remote, branch_name),
                    ],
                    false,
                )?;
                info!("Now tracking feature '{}' from {}", name, remote);
                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-feature-track",
                    &[&name, &remote, &branch_name],
                );
            }
            Self::Pull { rebase, name } => {
                let branch_name = format!("{}{}", config.feature_prefix, name);
                if let Ok(current) = ctx.current_branch()
                    && current.starts_with(&config.feature_prefix)
                    && current != branch_name
                {
                    return Err(AppError::Config(format!(
                        "Cannot pull feature '{}' while on feature branch '{}'.",
                        name, current
                    )));
                }
                let remote = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-feature-pull",
                    &[&name, &remote, &branch_name],
                )?;
                git::run_git_silent(&["checkout", &branch_name], false)?;
                let mut args = vec!["pull"];
                if rebase {
                    args.push("--rebase");
                }
                args.push(&remote);
                args.push(&branch_name);
                git::run_git_interactive(&args, false)?;
                info!("Feature '{}' updated from {}", name, remote);
                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-feature-pull",
                    &[&name, &remote, &branch_name],
                );
            }
            Self::List { remote, verbose } => {
                let remote_name = ctx.remote_name();
                let (prefix, branches) = if remote {
                    let p = format!("{}/{}", remote_name, config.feature_prefix);
                    let list = ctx.list_remote_branches(&p)?;
                    (p, list)
                } else {
                    let p = config.feature_prefix.clone();
                    let list = ctx.list_local_branches(&p)?;
                    (p, list)
                };
                if branches.is_empty() {
                    info!("No feature branches found.");
                } else {
                    info!("Feature branches:");
                    for b in branches {
                        let short = b.trim_start_matches(&prefix);
                        if verbose && !remote {
                            let base = ctx
                                .config_get(&format!("gitflow.branch.{}.base", b))
                                .unwrap_or_else(|| config.develop_branch.clone());
                            let status = match ctx.compare_refs(&b, &base) {
                                Ok(RefComparison::Equal) => "(no commits yet)".to_string(),
                                Ok(RefComparison::Behind) => {
                                    format!("(is behind {}, may ff)", base)
                                }
                                Ok(RefComparison::Ahead) => {
                                    format!("(based on latest {})", base)
                                }
                                Ok(RefComparison::Diverged) => "(may be rebased)".to_string(),
                                Ok(RefComparison::Unrelated) | Err(_) => String::new(),
                            };
                            if status.is_empty() {
                                println!("  {}", short);
                            } else {
                                println!("  {} {}", short, status);
                            }
                        } else {
                            println!("  {}", short);
                        }
                    }
                }
            }
            Self::Delete {
                name,
                force,
                no_force,
                remote,
                no_remote,
            } => {
                let branch_name = format!("{}{}", config.feature_prefix, name);
                let do_force = resolve_bool_pair(
                    force,
                    no_force,
                    ctx.config_bool("gitflow.feature.delete.force"),
                    false,
                );
                let do_remote = resolve_bool_pair(
                    remote,
                    no_remote,
                    ctx.config_bool("gitflow.feature.delete.remote"),
                    false,
                );

                let remote_name = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-feature-delete",
                    &[&name, &remote_name, &branch_name],
                )?;
                checkout_before_delete(&ctx, &branch_name, &config.develop_branch)?;
                if !do_force {
                    let base = ctx
                        .config_get(&format!("gitflow.branch.{}.base", branch_name))
                        .unwrap_or_else(|| config.develop_branch.clone());
                    if !ctx.is_ancestor(&branch_name, &base).unwrap_or(false) {
                        return Err(AppError::Config(format!(
                            "Branch '{}' is not fully merged into '{}'. Use -f to force delete.",
                            branch_name, base
                        )));
                    }
                }
                if do_remote {
                    git::run_git_silent(&["push", &remote_name, "--delete", &branch_name], false)?;
                    info!("Remote branch '{}' deleted", branch_name);
                }

                let delete_flag = if do_force { "-D" } else { "-d" };
                git::run_git_silent(&["branch", delete_flag, &branch_name], false)?;
                info!("Local branch '{}' deleted", branch_name);
                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-feature-delete",
                    &[&name, &remote_name, &branch_name],
                );
            }
            Self::Diff { name } => {
                let feature_name = match name {
                    Some(n) => resolve_branch_name(&ctx, &config.feature_prefix, &n, "feature")?,
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.feature_prefix, "feature")?
                            .to_string()
                    }
                };
                let branch_name = format!("{}{}", config.feature_prefix, feature_name);
                let base = ctx
                    .config_get(&format!("gitflow.branch.{}.base", branch_name))
                    .unwrap_or_else(|| config.develop_branch.clone());

                git::run_git_interactive(&["diff", &format!("{}...{}", base, branch_name)], false)?;
            }
            Self::Rebase {
                interactive,
                no_interactive,
                preserve_merges,
                no_preserve_merges,
                name,
            } => {
                let feature_name = match name {
                    Some(n) => resolve_branch_name(&ctx, &config.feature_prefix, &n, "feature")?,
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.feature_prefix, "feature")?
                            .to_string()
                    }
                };
                check_clean_working_tree_for_rebase(&ctx)?;
                let branch_name = format!("{}{}", config.feature_prefix, feature_name);
                let base = ctx
                    .config_get(&format!("gitflow.branch.{}.base", branch_name))
                    .unwrap_or_else(|| config.develop_branch.clone());
                let do_interactive = resolve_bool_pair(
                    interactive,
                    no_interactive,
                    ctx.config_bool("gitflow.feature.rebase.interactive"),
                    false,
                );
                let do_preserve = resolve_bool_pair(
                    preserve_merges,
                    no_preserve_merges,
                    ctx.config_bool("gitflow.feature.rebase.preserve-merges"),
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
            Self::Checkout { name } => {
                if let Some(n) = name {
                    let resolved =
                        resolve_branch_name(&ctx, &config.feature_prefix, &n, "feature")?;
                    let branch_name = format!("{}{}", config.feature_prefix, resolved);
                    git::run_git_silent(&["checkout", &branch_name], false)?;
                } else {
                    return Err(AppError::Config("Branch name is required".to_string()));
                }
            }
            Self::Rename { new_name, old_name } => {
                rename_branch_flow(
                    &ctx,
                    &config,
                    "feature",
                    &config.feature_prefix,
                    &new_name,
                    old_name,
                )?;
            }
        }
        Ok(())
    }
}
