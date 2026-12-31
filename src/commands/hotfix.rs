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
    CommonFinishFlags, TaggingFlags, check_clean_working_tree_for_rebase,
    check_clean_working_tree_for_start, checkout_before_delete, create_squash_message,
    rename_branch_flow, resolve_bool_pair, resolve_branch_name, unset_branch_base,
};
use crate::config::GitFlowConfig;
use crate::error::AppError;
use crate::git;
use clap::{ArgAction, Subcommand};
use std::path::PathBuf;
use tracing::info;

#[derive(Subcommand, Debug)]
pub enum HotfixAction {
    Start {
        /// Fetch from origin before starting
        #[arg(short = 'F', long, action = ArgAction::SetTrue, overrides_with = "no_fetch")]
        fetch: bool,

        /// Do not fetch from origin before starting
        #[arg(long = "no-fetch", action = ArgAction::SetTrue, overrides_with = "fetch")]
        no_fetch: bool,

        version: String,
        base: Option<String>,
    },
    Finish {
        #[command(flatten)]
        common: CommonFinishFlags,

        #[command(flatten)]
        tagging: TaggingFlags,

        /// Push to remote after finishing
        #[arg(short = 'p', long, action = ArgAction::SetTrue, overrides_with = "no_push")]
        push: bool,

        /// Do not push to remote after finishing
        #[arg(long = "no-push", action = ArgAction::SetTrue, overrides_with = "push")]
        no_push: bool,

        /// Merge hotfix branch directly into develop instead of main/tag
        #[arg(short = 'b', long, action = ArgAction::SetTrue, overrides_with = "no_nobackmerge")]
        nobackmerge: bool,

        /// Back-merge tag/main into develop
        #[arg(long = "no-nobackmerge", action = ArgAction::SetTrue, overrides_with = "nobackmerge")]
        no_nobackmerge: bool,

        /// Squash hotfix during merge into main
        #[arg(short = 'S', long, action = ArgAction::SetTrue, overrides_with = "no_squash")]
        squash: bool,

        /// Do not squash hotfix during merge
        #[arg(long = "no-squash", action = ArgAction::SetTrue, overrides_with = "squash")]
        no_squash: bool,

        /// Write list of squashed commits into SQUASH_MSG
        #[arg(long = "squash-info", action = ArgAction::SetTrue, overrides_with = "no_squash_info")]
        squash_info: bool,

        /// Do not write commit list into SQUASH_MSG
        #[arg(long = "no-squash-info", action = ArgAction::SetTrue, overrides_with = "squash_info")]
        no_squash_info: bool,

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

        /// Force delete hotfix branch after finish
        #[arg(short = 'D', long, action = ArgAction::SetTrue, overrides_with = "no_force_delete")]
        force_delete: bool,

        /// Do not force delete hotfix branch after finish
        #[arg(long = "no-force-delete", action = ArgAction::SetTrue, overrides_with = "force_delete")]
        no_force_delete: bool,

        /// Use the given tag name instead of the default
        #[arg(short = 'T', long)]
        tagname: Option<String>,

        /// Read the tag message from a file
        #[arg(short = 'f', long)]
        messagefile: Option<PathBuf>,

        version: Option<String>,
    },
    Publish {
        version: Option<String>,
    },
    Track {
        version: String,
    },
    /// Show diff deviating from base branch
    Diff {
        version: Option<String>,
    },
    /// Pull changes from remote hotfix branch
    Pull {
        #[arg(short = 'r', long)]
        rebase: bool,
        version: String,
    },
    /// Checkout a hotfix branch
    #[command(visible_alias = "co")]
    Checkout {
        version: String,
    },
    /// Rename a hotfix branch
    Rename {
        new_name: String,
        old_name: Option<String>,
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
        version: String,
    },
    List {
        /// List remote branches as well
        #[arg(short = 'r', long)]
        remote: bool,
        #[arg(short = 'v', long)]
        verbose: bool,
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
        version: Option<String>,
    },
}

impl Execute for HotfixAction {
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
                let base = base.unwrap_or_else(|| config.main_branch.clone());
                let version = git::run_filter_hook(
                    &ctx,
                    &config,
                    "filter-flow-hotfix-start-version",
                    &[&version],
                )?;
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                let tag_name = format!("{}{}", config.version_tag_prefix, version);
                let remote = ctx.remote_name();
                let do_fetch = resolve_bool_pair(
                    fetch,
                    no_fetch,
                    ctx.config_bool("gitflow.hotfix.start.fetch"),
                    false,
                );

                check_clean_working_tree_for_start(&ctx)?;
                if !ctx.config_bool("gitflow.multi-hotfix").unwrap_or(false) {
                    let existing = ctx.list_local_branches(&config.hotfix_prefix)?;
                    if !existing.is_empty() {
                        return Err(AppError::Config(format!(
                            "There is an existing hotfix branch ({}). Finish it first or set gitflow.multi-hotfix=true.",
                            existing.join(", ")
                        )));
                    }
                }
                if ctx.tag_exists(&tag_name) {
                    return Err(AppError::Config(format!(
                        "Tag '{}' already exists. Pick another version.",
                        tag_name
                    )));
                }

                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-hotfix-start",
                    &[&version, &remote, &branch_name, &base],
                )?;

                if do_fetch {
                    git::run_git_silent(&["fetch", "-q", &remote, &base], false)?;
                }

                info!("Starting hotfix: {}", version);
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
                    "post-flow-hotfix-start",
                    &[&version, &remote, &branch_name, &base],
                );
            }
            Self::Finish {
                version,
                common,
                tagging,
                push,
                no_push,
                nobackmerge,
                no_nobackmerge,
                squash,
                no_squash,
                squash_info,
                no_squash_info,
                keepremote,
                no_keepremote,
                keeplocal,
                no_keeplocal,
                force_delete,
                no_force_delete,
                tagname,
                messagefile,
            } => {
                let version = match version {
                    Some(v) => {
                        let filtered = git::run_filter_hook(
                            &ctx,
                            &config,
                            "filter-flow-hotfix-finish-version",
                            &[&v],
                        )?;
                        resolve_branch_name(&ctx, &config.hotfix_prefix, &filtered, "hotfix")?
                    }
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.hotfix_prefix, "hotfix")?
                            .to_string()
                    }
                };
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                let tag_name =
                    tagname.unwrap_or_else(|| format!("{}{}", config.version_tag_prefix, version));

                let do_fetch = resolve_bool_pair(
                    common.fetch,
                    common.no_fetch,
                    ctx.config_bool("gitflow.hotfix.finish.fetch"),
                    false,
                );
                let signingkey = tagging
                    .signingkey
                    .or_else(|| ctx.config_get("gitflow.hotfix.finish.signingkey"))
                    .filter(|s| !s.is_empty());
                let do_sign = signingkey.is_some()
                    || resolve_bool_pair(
                        tagging.sign,
                        tagging.no_sign,
                        ctx.config_bool("gitflow.hotfix.finish.sign"),
                        false,
                    );
                let do_notag = resolve_bool_pair(
                    tagging.notag,
                    tagging.tag,
                    ctx.config_bool("gitflow.hotfix.finish.notag"),
                    false,
                );
                let do_push = resolve_bool_pair(
                    push,
                    no_push,
                    ctx.config_bool("gitflow.hotfix.finish.push"),
                    false,
                );
                let do_nobackmerge = resolve_bool_pair(
                    nobackmerge,
                    no_nobackmerge,
                    ctx.config_bool("gitflow.hotfix.finish.nobackmerge"),
                    false,
                );
                let do_squash = resolve_bool_pair(
                    squash,
                    no_squash,
                    ctx.config_bool("gitflow.hotfix.finish.squash"),
                    false,
                );
                let do_squash_info = resolve_bool_pair(
                    squash_info,
                    no_squash_info,
                    ctx.config_bool("gitflow.hotfix.finish.squash-info"),
                    false,
                );
                let do_keep = resolve_bool_pair(
                    common.keep,
                    common.no_keep,
                    ctx.config_bool("gitflow.hotfix.finish.keep"),
                    false,
                );
                let do_keep_remote = do_keep
                    || resolve_bool_pair(
                        keepremote,
                        no_keepremote,
                        ctx.config_bool("gitflow.hotfix.finish.keepremote"),
                        false,
                    );
                let do_keep_local = do_keep
                    || resolve_bool_pair(
                        keeplocal,
                        no_keeplocal,
                        ctx.config_bool("gitflow.hotfix.finish.keeplocal"),
                        false,
                    );
                let do_force_delete = resolve_bool_pair(
                    force_delete,
                    no_force_delete,
                    ctx.config_bool("gitflow.hotfix.finish.force-delete"),
                    false,
                );
                let msg_file = messagefile
                    .map(|p| p.to_string_lossy().to_string())
                    .or_else(|| ctx.config_get("gitflow.hotfix.finish.messagefile"))
                    .filter(|s| !s.is_empty());
                let msg_opt = tagging
                    .message
                    .or_else(|| ctx.config_get("gitflow.hotfix.finish.message"))
                    .filter(|s| !s.is_empty());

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
                    "pre-flow-hotfix-finish",
                    &[&version, &remote, &branch_name],
                )?;

                if do_fetch {
                    git::run_git_silent(&["fetch", &remote], false)?;
                }

                let saved_base = ctx
                    .config_get(&format!("gitflow.branch.{}.base", branch_name))
                    .filter(|s| !s.is_empty());
                let is_custom_base = saved_base
                    .as_deref()
                    .is_some_and(|b| b != config.main_branch);
                let target_branch = if is_custom_base {
                    saved_base.as_deref().unwrap_or(&config.main_branch)
                } else {
                    config.main_branch.as_str()
                };

                // Merge into target branch (main, or custom base branch per AVH)
                git::run_git_silent(&["checkout", target_branch], false)?;
                let already_in_target = ctx
                    .is_ancestor(&branch_name, target_branch)
                    .unwrap_or(false);
                if !already_in_target {
                    if do_squash {
                        let squash_msg_file = if do_squash_info {
                            create_squash_message(&ctx, target_branch, &branch_name)?
                        } else {
                            None
                        };
                        git::run_git_interactive(&["merge", "--squash", &branch_name], false)?;
                        if let Some(sf) = squash_msg_file {
                            let sf_str = sf.to_string_lossy().to_string();
                            git::run_git_interactive(&["commit", "-F", &sf_str], false)?;
                            let _ = std::fs::remove_file(&sf);
                        } else {
                            git::run_git_interactive(
                                &["commit", "-m", &format!("Hotfix {}", version)],
                                false,
                            )?;
                        }
                    } else {
                        git::run_git_interactive(&["merge", "--no-ff", &branch_name], false)?;
                    }
                }

                // Tag (idempotent if tag already exists)
                if !do_notag && !ctx.tag_exists(&tag_name) {
                    let mut tag_args = vec!["tag".to_string()];
                    if let Some(key) = signingkey {
                        tag_args.push("-u".to_string());
                        tag_args.push(key);
                    } else if do_sign {
                        tag_args.push("-s".to_string());
                    }

                    if let Some(file) = msg_file {
                        tag_args.push("-F".to_string());
                        tag_args.push(file);
                    } else {
                        let msg = msg_opt.unwrap_or_else(|| format!("Hotfix {}", version));
                        let msg = git::run_filter_hook(
                            &ctx,
                            &config,
                            "filter-flow-hotfix-finish-tag-message",
                            &[&msg, &tag_name],
                        )?;
                        tag_args.push("-m".to_string());
                        tag_args.push(msg);
                    }
                    tag_args.push(tag_name.clone());

                    let tag_args_refs: Vec<&str> = tag_args.iter().map(|s| s.as_str()).collect();
                    git::run_git_interactive(&tag_args_refs, false)?;
                }

                // Merge into develop when finishing from main branch:
                // default merges the tag (or main branch if --notag); --nobackmerge merges the hotfix branch directly.
                if !is_custom_base {
                    let back_merge_target = if do_nobackmerge {
                        branch_name.as_str()
                    } else if !do_notag {
                        tag_name.as_str()
                    } else {
                        config.main_branch.as_str()
                    };
                    git::run_git_silent(&["checkout", &config.develop_branch], false)?;
                    let already_in_develop = ctx
                        .is_ancestor(back_merge_target, &config.develop_branch)
                        .unwrap_or(false);
                    if !already_in_develop {
                        git::run_git_interactive(&["merge", "--no-ff", back_merge_target], false)?;
                    }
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
                    unset_branch_base(&ctx, &branch_name);
                }

                if do_push {
                    git::run_git_silent(&["push", &remote, target_branch], false)?;
                    if !is_custom_base {
                        git::run_git_silent(&["push", &remote, &config.develop_branch], false)?;
                    }
                    if !do_notag {
                        git::run_git_silent(&["push", &remote, &tag_name], false)?;
                    }
                }

                info!(
                    "Hotfix '{}' finished. Merged into '{}'{}.",
                    version,
                    target_branch,
                    if is_custom_base {
                        String::new()
                    } else {
                        format!(" and '{}'", config.develop_branch)
                    }
                );

                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-hotfix-finish",
                    &[&version, &remote, &branch_name],
                );
            }
            Self::Publish { version } => {
                let version = match version {
                    Some(v) => resolve_branch_name(&ctx, &config.hotfix_prefix, &v, "hotfix")?,
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.hotfix_prefix, "hotfix")?
                            .to_string()
                    }
                };
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                let remote = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-hotfix-publish",
                    &[&version, &remote, &branch_name],
                )?;

                git::run_git_silent(&["push", "-u", &remote, &branch_name], false)?;
                info!("Hotfix '{}' published to {}", version, remote);

                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-hotfix-publish",
                    &[&version, &remote, &branch_name],
                );
            }
            Self::Diff { version } => {
                let hotfix_name = match version {
                    Some(v) => resolve_branch_name(&ctx, &config.hotfix_prefix, &v, "hotfix")?,
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.hotfix_prefix, "hotfix")?
                            .to_string()
                    }
                };
                let branch_name = format!("{}{}", config.hotfix_prefix, hotfix_name);
                let base = ctx
                    .config_get(&format!("gitflow.branch.{}.base", branch_name))
                    .unwrap_or_else(|| config.main_branch.clone());

                git::run_git_interactive(&["diff", &format!("{}...{}", base, branch_name)], false)?;
            }
            Self::Pull { rebase, version } => {
                let version = resolve_branch_name(&ctx, &config.hotfix_prefix, &version, "hotfix")?;
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                if let Ok(current) = ctx.current_branch()
                    && current.starts_with(&config.hotfix_prefix)
                    && current != branch_name
                {
                    return Err(AppError::Config(format!(
                        "Cannot pull hotfix '{}' while on hotfix branch '{}'.",
                        version, current
                    )));
                }
                let remote = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-hotfix-pull",
                    &[&version, &remote, &branch_name],
                )?;
                git::run_git_silent(&["checkout", &branch_name], false)?;
                let mut args = vec!["pull"];
                if rebase {
                    args.push("--rebase");
                }
                args.push(&remote);
                args.push(&branch_name);
                git::run_git_interactive(&args, false)?;
                info!("Hotfix '{}' updated from {}", version, remote);
                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-hotfix-pull",
                    &[&version, &remote, &branch_name],
                );
            }
            Self::Checkout { version } => {
                let version = resolve_branch_name(&ctx, &config.hotfix_prefix, &version, "hotfix")?;
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                git::run_git_silent(&["checkout", &branch_name], false)?;
            }
            Self::Track { version } => {
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                let remote = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-hotfix-track",
                    &[&version, &remote, &branch_name],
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
                info!("Now tracking hotfix '{}' from {}", version, remote);
                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-hotfix-track",
                    &[&version, &remote, &branch_name],
                );
            }
            Self::Rename { new_name, old_name } => {
                rename_branch_flow(
                    &ctx,
                    &config,
                    "hotfix",
                    &config.hotfix_prefix,
                    &new_name,
                    old_name,
                )?;
            }
            Self::Delete {
                version,
                force,
                no_force,
                remote,
                no_remote,
            } => {
                let version = resolve_branch_name(&ctx, &config.hotfix_prefix, &version, "hotfix")?;
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                let do_force = resolve_bool_pair(
                    force,
                    no_force,
                    ctx.config_bool("gitflow.hotfix.delete.force"),
                    false,
                );
                let do_remote = resolve_bool_pair(
                    remote,
                    no_remote,
                    ctx.config_bool("gitflow.hotfix.delete.remote"),
                    false,
                );
                let remote_name = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-hotfix-delete",
                    &[&version, &remote_name, &branch_name],
                )?;
                checkout_before_delete(&ctx, &branch_name, &config.main_branch)?;
                if !do_force {
                    let merged_main = ctx
                        .is_ancestor(&branch_name, &config.main_branch)
                        .unwrap_or(false);
                    let merged_dev = ctx
                        .is_ancestor(&branch_name, &config.develop_branch)
                        .unwrap_or(false);
                    if !merged_main || !merged_dev {
                        return Err(AppError::Config(format!(
                            "Branch '{}' is not fully merged into '{}' and '{}'. Use -f to force delete.",
                            branch_name, config.main_branch, config.develop_branch
                        )));
                    }
                }
                if do_remote {
                    git::run_git_silent(&["push", &remote_name, "--delete", &branch_name], false)?;
                    info!("Remote branch '{}' deleted", branch_name);
                }
                let delete_flag = if do_force { "-D" } else { "-d" };
                git::run_git_silent(&["branch", delete_flag, &branch_name], false)?;
                unset_branch_base(&ctx, &branch_name);
                info!("Hotfix branch '{}' deleted", branch_name);
                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-hotfix-delete",
                    &[&version, &remote_name, &branch_name],
                );
            }
            Self::List { remote, verbose } => {
                let remote_name = ctx.remote_name();
                let (prefix, branches) = if remote {
                    let p = format!("{}/{}", remote_name, config.hotfix_prefix);
                    let list = ctx.list_remote_branches(&p)?;
                    (p, list)
                } else {
                    let p = config.hotfix_prefix.clone();
                    let list = ctx.list_local_branches(&p)?;
                    (p, list)
                };
                if branches.is_empty() {
                    info!("No hotfix branches found.");
                } else {
                    info!("Hotfix branches:");
                    for b in branches {
                        let short = b.strip_prefix(&prefix).unwrap_or(&b);
                        if verbose
                            && !remote
                            && let Some(summary) = ctx.branch_summary(&b)
                        {
                            println!("  {} ({})", short, summary);
                        } else {
                            println!("  {}", short);
                        }
                    }
                }
            }
            Self::Rebase {
                interactive,
                no_interactive,
                preserve_merges,
                no_preserve_merges,
                version,
            } => {
                let hotfix_name = match version {
                    Some(v) => resolve_branch_name(&ctx, &config.hotfix_prefix, &v, "hotfix")?,
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.hotfix_prefix, "hotfix")?
                            .to_string()
                    }
                };
                check_clean_working_tree_for_rebase(&ctx)?;
                let branch_name = format!("{}{}", config.hotfix_prefix, hotfix_name);
                let base = ctx
                    .config_get(&format!("gitflow.branch.{}.base", branch_name))
                    .unwrap_or_else(|| config.main_branch.clone());
                let do_interactive = resolve_bool_pair(
                    interactive,
                    no_interactive,
                    ctx.config_bool("gitflow.hotfix.rebase.interactive"),
                    false,
                );
                let do_preserve = resolve_bool_pair(
                    preserve_merges,
                    no_preserve_merges,
                    ctx.config_bool("gitflow.hotfix.rebase.preserve-merges"),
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
        }
        Ok(())
    }
}
