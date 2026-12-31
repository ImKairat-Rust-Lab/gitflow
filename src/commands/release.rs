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
use crate::git::{self, RefComparison};
use clap::{ArgAction, Subcommand};
use std::path::PathBuf;
use tracing::info;

#[derive(Subcommand, Debug)]
pub enum ReleaseAction {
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

        /// Push production (main) branch after finishing
        #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_pushproduction")]
        pushproduction: bool,

        /// Do not push production (main) branch after finishing
        #[arg(long = "no-pushproduction", action = ArgAction::SetTrue, overrides_with = "pushproduction")]
        no_pushproduction: bool,

        /// Push develop branch after finishing
        #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_pushdevelop")]
        pushdevelop: bool,

        /// Do not push develop branch after finishing
        #[arg(long = "no-pushdevelop", action = ArgAction::SetTrue, overrides_with = "pushdevelop")]
        no_pushdevelop: bool,

        /// Push tags after finishing
        #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_pushtag")]
        pushtag: bool,

        /// Do not push tags after finishing
        #[arg(long = "no-pushtag", action = ArgAction::SetTrue, overrides_with = "pushtag")]
        no_pushtag: bool,

        /// Merge release branch directly into develop instead of main/tag
        #[arg(short = 'b', long, action = ArgAction::SetTrue, overrides_with = "no_nobackmerge")]
        nobackmerge: bool,

        /// Back-merge tag/main into develop
        #[arg(long = "no-nobackmerge", action = ArgAction::SetTrue, overrides_with = "nobackmerge")]
        no_nobackmerge: bool,

        /// Skip back-merging into develop completely
        #[arg(long, action = ArgAction::SetTrue, overrides_with = "no_nodevelopmerge")]
        nodevelopmerge: bool,

        /// Perform back-merge into develop
        #[arg(long = "no-nodevelopmerge", action = ArgAction::SetTrue, overrides_with = "nodevelopmerge")]
        no_nodevelopmerge: bool,

        /// Squash release during merge into main
        #[arg(short = 'S', long, action = ArgAction::SetTrue, overrides_with = "no_squash")]
        squash: bool,

        /// Do not squash release during merge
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

        /// Force delete release branch after finish
        #[arg(short = 'D', long, action = ArgAction::SetTrue, overrides_with = "no_force_delete")]
        force_delete: bool,

        /// Do not force delete release branch after finish
        #[arg(long = "no-force-delete", action = ArgAction::SetTrue, overrides_with = "force_delete")]
        no_force_delete: bool,

        /// Fast-forward local main branch to origin/main if behind
        #[arg(long = "ff-master", action = ArgAction::SetTrue, overrides_with = "no_ff_master")]
        ff_master: bool,

        /// Do not fast-forward local main branch automatically
        #[arg(long = "no-ff-master", action = ArgAction::SetTrue, overrides_with = "ff_master")]
        no_ff_master: bool,

        /// Open editor for merge commit messages
        #[arg(short = 'e', long, action = ArgAction::SetTrue, overrides_with = "no_edit")]
        edit: bool,

        /// Pass --no-edit to merge commands
        #[arg(long = "no-edit", action = ArgAction::SetTrue, overrides_with = "edit")]
        no_edit: bool,

        /// Use the given tag name instead of the default
        #[arg(short = 'T', long)]
        tagname: Option<String>,

        /// Read the tag message from a file
        #[arg(short = 'f', long)]
        messagefile: Option<PathBuf>,

        version: Option<String>,
    },
    /// Release an arbitrary branch directly into main with a tag
    Branch {
        /// Fetch from origin before releasing
        #[arg(short = 'F', long, action = ArgAction::SetTrue, overrides_with = "no_fetch")]
        fetch: bool,

        /// Do not fetch from origin before releasing
        #[arg(long = "no-fetch", action = ArgAction::SetTrue, overrides_with = "fetch")]
        no_fetch: bool,

        #[command(flatten)]
        tagging: TaggingFlags,

        /// Read the tag message from a file
        #[arg(short = 'f', long)]
        messagefile: Option<PathBuf>,

        /// Push to remote after releasing
        #[arg(short = 'p', long, action = ArgAction::SetTrue, overrides_with = "no_push")]
        push: bool,

        /// Do not push to remote after releasing
        #[arg(long = "no-push", action = ArgAction::SetTrue, overrides_with = "push")]
        no_push: bool,

        /// Squash branch during merge into main
        #[arg(short = 'S', long, action = ArgAction::SetTrue, overrides_with = "no_squash")]
        squash: bool,

        /// Do not squash branch during merge
        #[arg(long = "no-squash", action = ArgAction::SetTrue, overrides_with = "squash")]
        no_squash: bool,

        /// Write list of squashed commits into SQUASH_MSG
        #[arg(long = "squash-info", action = ArgAction::SetTrue, overrides_with = "no_squash_info")]
        squash_info: bool,

        /// Do not write commit list into SQUASH_MSG
        #[arg(long = "no-squash-info", action = ArgAction::SetTrue, overrides_with = "squash_info")]
        no_squash_info: bool,

        version: String,
        name: Option<String>,
    },
    Publish {
        version: Option<String>,
    },
    Track {
        name: String,
    },
    /// Show diff deviating from base branch
    Diff {
        version: Option<String>,
    },
    /// Pull changes from remote release branch
    Pull {
        #[arg(short = 'r', long)]
        rebase: bool,
        version: String,
    },
    /// Checkout a release branch
    #[command(visible_alias = "co")]
    Checkout {
        version: String,
    },
    /// Rename a release branch
    Rename {
        new_name: String,
        old_name: Option<String>,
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
        name: Option<String>,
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
}

impl Execute for ReleaseAction {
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
                let base = base.unwrap_or_else(|| config.develop_branch.clone());
                let version = git::run_filter_hook(
                    &ctx,
                    &config,
                    "filter-flow-release-start-version",
                    &[&version],
                )?;
                let branch_name = format!("{}{}", config.release_prefix, version);
                let tag_name = format!("{}{}", config.version_tag_prefix, version);
                let remote = ctx.remote_name();
                let do_fetch = resolve_bool_pair(
                    fetch,
                    no_fetch,
                    ctx.config_bool("gitflow.release.start.fetch"),
                    false,
                );

                check_clean_working_tree_for_start(&ctx)?;
                let existing = ctx.list_local_branches(&config.release_prefix)?;
                if !existing.is_empty() {
                    return Err(AppError::Config(format!(
                        "There is an existing release branch ({}). Finish that one first.",
                        existing.join(", ")
                    )));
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
                    "pre-flow-release-start",
                    &[&version, &remote, &branch_name, &base],
                )?;

                if do_fetch {
                    git::run_git_silent(&["fetch", "-q", &remote, &base], false)?;
                }

                info!("Starting release: {}", version);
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
                    "post-flow-release-start",
                    &[&version, &remote, &branch_name, &base],
                );
            }
            Self::Finish {
                version,
                common,
                tagging,
                push,
                no_push,
                pushproduction,
                no_pushproduction,
                pushdevelop,
                no_pushdevelop,
                pushtag,
                no_pushtag,
                nobackmerge,
                no_nobackmerge,
                nodevelopmerge,
                no_nodevelopmerge,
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
                ff_master,
                no_ff_master,
                edit,
                no_edit,
                tagname,
                messagefile,
            } => {
                let version = match version {
                    Some(v) => {
                        let filtered = git::run_filter_hook(
                            &ctx,
                            &config,
                            "filter-flow-release-finish-version",
                            &[&v],
                        )?;
                        resolve_branch_name(&ctx, &config.release_prefix, &filtered, "release")?
                    }
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.release_prefix, "release")?
                            .to_string()
                    }
                };
                let branch_name = format!("{}{}", config.release_prefix, version);
                let tag_name =
                    tagname.unwrap_or_else(|| format!("{}{}", config.version_tag_prefix, version));

                let do_fetch = resolve_bool_pair(
                    common.fetch,
                    common.no_fetch,
                    ctx.config_bool("gitflow.release.finish.fetch"),
                    false,
                );
                let signingkey = tagging
                    .signingkey
                    .or_else(|| ctx.config_get("gitflow.release.finish.signingkey"))
                    .filter(|s| !s.is_empty());
                let do_sign = signingkey.is_some()
                    || resolve_bool_pair(
                        tagging.sign,
                        tagging.no_sign,
                        ctx.config_bool("gitflow.release.finish.sign"),
                        false,
                    );
                let do_notag = resolve_bool_pair(
                    tagging.notag,
                    tagging.tag,
                    ctx.config_bool("gitflow.release.finish.notag"),
                    false,
                );
                let do_push = resolve_bool_pair(
                    push,
                    no_push,
                    ctx.config_bool("gitflow.release.finish.push"),
                    false,
                );
                let do_push_prod = do_push
                    || resolve_bool_pair(
                        pushproduction,
                        no_pushproduction,
                        ctx.config_bool("gitflow.release.finish.pushproduction"),
                        false,
                    );
                let do_push_dev = do_push
                    || resolve_bool_pair(
                        pushdevelop,
                        no_pushdevelop,
                        ctx.config_bool("gitflow.release.finish.pushdevelop"),
                        false,
                    );
                let do_push_tag = do_push
                    || resolve_bool_pair(
                        pushtag,
                        no_pushtag,
                        ctx.config_bool("gitflow.release.finish.pushtag"),
                        false,
                    );
                let do_nobackmerge = resolve_bool_pair(
                    nobackmerge,
                    no_nobackmerge,
                    ctx.config_bool("gitflow.release.finish.nobackmerge"),
                    false,
                );
                let do_nodevelopmerge = resolve_bool_pair(
                    nodevelopmerge,
                    no_nodevelopmerge,
                    ctx.config_bool("gitflow.release.finish.nodevelopmerge"),
                    false,
                );
                let do_squash = resolve_bool_pair(
                    squash,
                    no_squash,
                    ctx.config_bool("gitflow.release.finish.squash"),
                    false,
                );
                let do_squash_info = resolve_bool_pair(
                    squash_info,
                    no_squash_info,
                    ctx.config_bool("gitflow.release.finish.squash-info"),
                    false,
                );
                let do_keep = resolve_bool_pair(
                    common.keep,
                    common.no_keep,
                    ctx.config_bool("gitflow.release.finish.keep"),
                    false,
                );
                let do_keep_remote = do_keep
                    || resolve_bool_pair(
                        keepremote,
                        no_keepremote,
                        ctx.config_bool("gitflow.release.finish.keepremote"),
                        false,
                    );
                let do_keep_local = do_keep
                    || resolve_bool_pair(
                        keeplocal,
                        no_keeplocal,
                        ctx.config_bool("gitflow.release.finish.keeplocal"),
                        false,
                    );
                let do_force_delete = resolve_bool_pair(
                    force_delete,
                    no_force_delete,
                    ctx.config_bool("gitflow.release.finish.force-delete"),
                    false,
                );
                let do_ff_master = resolve_bool_pair(
                    ff_master,
                    no_ff_master,
                    ctx.config_bool("gitflow.release.finish.ff-master"),
                    false,
                );
                let do_edit = resolve_bool_pair(edit, no_edit, None, true);
                let msg_file = messagefile
                    .map(|p| p.to_string_lossy().to_string())
                    .or_else(|| ctx.config_get("gitflow.release.finish.messagefile"))
                    .filter(|s| !s.is_empty());
                let msg_opt = tagging
                    .message
                    .or_else(|| ctx.config_get("gitflow.release.finish.message"))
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
                    "pre-flow-release-finish",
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
                    .is_some_and(|b| b != config.develop_branch);
                let target_branch = if is_custom_base {
                    saved_base.as_deref().unwrap_or(&config.main_branch)
                } else {
                    config.main_branch.as_str()
                };

                // Merge into target branch (main, or custom base branch per AVH _finish_base)
                git::run_git_silent(&["checkout", target_branch], false)?;
                let remote_target = format!("{}/{}", remote, target_branch);
                if do_ff_master
                    && !is_custom_base
                    && ctx.remote_branch_exists(&remote, target_branch)
                    && matches!(
                        ctx.compare_refs(target_branch, &remote_target),
                        Ok(RefComparison::Behind)
                    )
                {
                    git::run_git_silent(&["merge", "--ff-only", &remote_target], false)?;
                }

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
                                &["commit", "-m", &format!("Release {}", version)],
                                false,
                            )?;
                        }
                    } else {
                        let mut merge_args = vec!["merge", "--no-ff"];
                        if !do_edit {
                            merge_args.push("--no-edit");
                        }
                        merge_args.push(&branch_name);
                        git::run_git_interactive(&merge_args, false)?;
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
                        let msg = msg_opt.unwrap_or_else(|| format!("Release {}", version));
                        let msg = git::run_filter_hook(
                            &ctx,
                            &config,
                            "filter-flow-release-finish-tag-message",
                            &[&msg, &tag_name],
                        )?;
                        tag_args.push("-m".to_string());
                        tag_args.push(msg);
                    }
                    tag_args.push(tag_name.clone());

                    let tag_args_refs: Vec<&str> = tag_args.iter().map(|s| s.as_str()).collect();
                    git::run_git_interactive(&tag_args_refs, false)?;
                }

                // Merge into develop unless --nodevelopmerge is set or finishing a custom-base release.
                // Default merges the tag (or main branch if --notag); --nobackmerge merges the release branch directly.
                let skip_develop_merge = do_nodevelopmerge || is_custom_base;
                if !skip_develop_merge {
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
                        let mut merge_args = vec!["merge", "--no-ff"];
                        if !do_edit {
                            merge_args.push("--no-edit");
                        }
                        merge_args.push(back_merge_target);
                        git::run_git_interactive(&merge_args, false)?;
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

                if do_push_prod {
                    git::run_git_silent(&["push", &remote, target_branch], false)?;
                }
                if do_push_dev && !skip_develop_merge {
                    git::run_git_silent(&["push", &remote, &config.develop_branch], false)?;
                }
                if do_push_tag && !do_notag {
                    git::run_git_silent(&["push", &remote, &tag_name], false)?;
                }

                info!(
                    "Release '{}' finished. Merged into '{}'{}.",
                    version,
                    target_branch,
                    if skip_develop_merge {
                        String::new()
                    } else {
                        format!(" and '{}'", config.develop_branch)
                    }
                );

                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-release-finish",
                    &[&version, &remote, &branch_name],
                );
            }
            Self::Branch {
                fetch,
                no_fetch,
                tagging,
                messagefile,
                push,
                no_push,
                squash,
                no_squash,
                squash_info,
                no_squash_info,
                version,
                name,
            } => {
                let source_branch = name.unwrap_or_else(|| config.develop_branch.clone());
                if source_branch == config.main_branch {
                    return Err(AppError::Config(format!(
                        "Cannot release production branch '{}' directly.",
                        source_branch
                    )));
                }
                let reserved_prefixes = [
                    &config.feature_prefix,
                    &config.bugfix_prefix,
                    &config.release_prefix,
                    &config.hotfix_prefix,
                    &config.support_prefix,
                ];
                if reserved_prefixes
                    .iter()
                    .any(|p| !p.is_empty() && source_branch.starts_with(p.as_str()))
                {
                    return Err(AppError::Config(format!(
                        "Cannot release git-flow branch '{}' directly with `release branch`.",
                        source_branch
                    )));
                }

                if !ctx.is_working_tree_clean()? {
                    return Err(AppError::Config(
                        "Working tree is not clean. Commit or stash your changes first."
                            .to_string(),
                    ));
                }

                let version = git::run_filter_hook(
                    &ctx,
                    &config,
                    "filter-flow-branch-finish-version",
                    &[&version],
                )?;
                let tag_name = format!("{}{}", config.version_tag_prefix, version);
                let remote = ctx.remote_name();

                let do_fetch = resolve_bool_pair(
                    fetch,
                    no_fetch,
                    ctx.config_bool("gitflow.release.branch.fetch"),
                    false,
                );
                let signingkey = tagging
                    .signingkey
                    .or_else(|| ctx.config_get("gitflow.release.branch.signingkey"))
                    .filter(|s| !s.is_empty());
                let do_sign = signingkey.is_some()
                    || resolve_bool_pair(
                        tagging.sign,
                        tagging.no_sign,
                        ctx.config_bool("gitflow.release.branch.sign"),
                        false,
                    );
                let do_notag = resolve_bool_pair(
                    tagging.notag,
                    tagging.tag,
                    ctx.config_bool("gitflow.release.branch.notag"),
                    false,
                );
                let do_push = resolve_bool_pair(
                    push,
                    no_push,
                    ctx.config_bool("gitflow.release.branch.push"),
                    false,
                );
                let do_squash = resolve_bool_pair(
                    squash,
                    no_squash,
                    ctx.config_bool("gitflow.release.branch.squash"),
                    false,
                );
                let do_squash_info = resolve_bool_pair(
                    squash_info,
                    no_squash_info,
                    ctx.config_bool("gitflow.release.branch.squash-info"),
                    false,
                );
                let msg_file = messagefile
                    .map(|p| p.to_string_lossy().to_string())
                    .or_else(|| ctx.config_get("gitflow.release.branch.messagefile"))
                    .filter(|s| !s.is_empty());
                let msg_opt = tagging
                    .message
                    .or_else(|| ctx.config_get("gitflow.release.branch.message"))
                    .filter(|s| !s.is_empty());

                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-release-branch",
                    &[&version, &remote, &source_branch],
                )?;

                if do_fetch {
                    git::run_git_silent(&["fetch", &remote], false)?;
                }

                git::run_git_silent(&["checkout", &config.main_branch], false)?;
                if do_squash {
                    let squash_msg_file = if do_squash_info {
                        create_squash_message(&ctx, &config.main_branch, &source_branch)?
                    } else {
                        None
                    };
                    git::run_git_interactive(&["merge", "--squash", &source_branch], false)?;
                    if let Some(sf) = squash_msg_file {
                        let sf_str = sf.to_string_lossy().to_string();
                        git::run_git_interactive(&["commit", "-F", &sf_str], false)?;
                        let _ = std::fs::remove_file(&sf);
                    } else {
                        git::run_git_interactive(
                            &["commit", "-m", &format!("Release {}", version)],
                            false,
                        )?;
                    }
                } else {
                    git::run_git_interactive(&["merge", "--no-ff", &source_branch], false)?;
                }

                if !do_notag {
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
                        let msg = msg_opt.unwrap_or_else(|| format!("Release {}", version));
                        let msg = git::run_filter_hook(
                            &ctx,
                            &config,
                            "filter-flow-release-branch-tag-message",
                            &[&msg, &tag_name],
                        )?;
                        tag_args.push("-m".to_string());
                        tag_args.push(msg);
                    }
                    tag_args.push(tag_name.clone());

                    let tag_args_refs: Vec<&str> = tag_args.iter().map(|s| s.as_str()).collect();
                    git::run_git_interactive(&tag_args_refs, false)?;
                }

                if do_push {
                    git::run_git_silent(&["push", &remote, &config.main_branch], false)?;
                    if !do_notag {
                        git::run_git_silent(&["push", &remote, &tag_name], false)?;
                    }
                }

                info!(
                    "Branch '{}' released as '{}' into '{}'.",
                    source_branch, version, config.main_branch
                );
                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-release-branch",
                    &[&version, &remote, &source_branch],
                );
            }
            Self::Publish { version } => {
                let version = match version {
                    Some(v) => resolve_branch_name(&ctx, &config.release_prefix, &v, "release")?,
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.release_prefix, "release")?
                            .to_string()
                    }
                };
                let branch_name = format!("{}{}", config.release_prefix, version);
                let remote = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-release-publish",
                    &[&version, &remote, &branch_name],
                )?;

                git::run_git_silent(&["push", "-u", &remote, &branch_name], false)?;
                info!("Release '{}' published to {}", version, remote);

                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-release-publish",
                    &[&version, &remote, &branch_name],
                );
            }
            Self::Diff { version } => {
                let release_name = match version {
                    Some(v) => resolve_branch_name(&ctx, &config.release_prefix, &v, "release")?,
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.release_prefix, "release")?
                            .to_string()
                    }
                };
                let branch_name = format!("{}{}", config.release_prefix, release_name);
                let base = ctx
                    .config_get(&format!("gitflow.branch.{}.base", branch_name))
                    .unwrap_or_else(|| config.develop_branch.clone());

                git::run_git_interactive(&["diff", &format!("{}...{}", base, branch_name)], false)?;
            }
            Self::Pull { rebase, version } => {
                let version =
                    resolve_branch_name(&ctx, &config.release_prefix, &version, "release")?;
                let branch_name = format!("{}{}", config.release_prefix, version);
                if let Ok(current) = ctx.current_branch()
                    && current.starts_with(&config.release_prefix)
                    && current != branch_name
                {
                    return Err(AppError::Config(format!(
                        "Cannot pull release '{}' while on release branch '{}'.",
                        version, current
                    )));
                }
                let remote = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-release-pull",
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
                info!("Release '{}' updated from {}", version, remote);
                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-release-pull",
                    &[&version, &remote, &branch_name],
                );
            }
            Self::Checkout { version } => {
                let version =
                    resolve_branch_name(&ctx, &config.release_prefix, &version, "release")?;
                let branch_name = format!("{}{}", config.release_prefix, version);
                git::run_git_silent(&["checkout", &branch_name], false)?;
            }
            Self::Rename { new_name, old_name } => {
                rename_branch_flow(
                    &ctx,
                    &config,
                    "release",
                    &config.release_prefix,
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
                let version =
                    resolve_branch_name(&ctx, &config.release_prefix, &version, "release")?;
                let branch_name = format!("{}{}", config.release_prefix, version);
                let do_force = resolve_bool_pair(
                    force,
                    no_force,
                    ctx.config_bool("gitflow.release.delete.force"),
                    false,
                );
                let do_remote = resolve_bool_pair(
                    remote,
                    no_remote,
                    ctx.config_bool("gitflow.release.delete.remote"),
                    false,
                );

                let remote_name = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-release-delete",
                    &[&version, &remote_name, &branch_name],
                )?;
                checkout_before_delete(&ctx, &branch_name, &config.develop_branch)?;
                if !do_force {
                    let base = ctx
                        .config_get(&format!("gitflow.branch.{}.base", branch_name))
                        .unwrap_or_else(|| config.develop_branch.clone());
                    let merged_main = ctx
                        .is_ancestor(&branch_name, &config.main_branch)
                        .unwrap_or(false);
                    let merged_base = ctx.is_ancestor(&branch_name, &base).unwrap_or(false);
                    if !merged_main || !merged_base {
                        return Err(AppError::Config(format!(
                            "Branch '{}' is not fully merged into '{}' and '{}'. Use -f to force delete.",
                            branch_name, config.main_branch, base
                        )));
                    }
                }
                if do_remote {
                    git::run_git_silent(&["push", &remote_name, "--delete", &branch_name], false)?;
                }

                let delete_flag = if do_force { "-D" } else { "-d" };
                git::run_git_silent(&["branch", delete_flag, &branch_name], false)?;
                unset_branch_base(&ctx, &branch_name);
                info!("Release branch '{}' deleted", branch_name);
                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-release-delete",
                    &[&version, &remote_name, &branch_name],
                );
            }
            Self::Track { name } => {
                let branch_name = format!("{}{}", config.release_prefix, name);
                let remote = ctx.remote_name();
                git::run_pre_hook(
                    &ctx,
                    &config,
                    "pre-flow-release-track",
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
                info!("Now tracking release '{}' from {}", name, remote);
                git::run_post_hook(
                    &ctx,
                    &config,
                    "post-flow-release-track",
                    &[&name, &remote, &branch_name],
                );
            }
            Self::List { remote, verbose } => {
                let remote_name = ctx.remote_name();
                let (prefix, branches) = if remote {
                    let p = format!("{}/{}", remote_name, config.release_prefix);
                    let list = ctx.list_remote_branches(&p)?;
                    (p, list)
                } else {
                    let p = config.release_prefix.clone();
                    let list = ctx.list_local_branches(&p)?;
                    (p, list)
                };
                if branches.is_empty() {
                    info!("No release branches found.");
                } else {
                    info!("Release branches:");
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
                name,
            } => {
                let release_name = match name {
                    Some(n) => resolve_branch_name(&ctx, &config.release_prefix, &n, "release")?,
                    None => {
                        let current = ctx.current_branch()?;
                        git::strip_branch_prefix(&current, &config.release_prefix, "release")?
                            .to_string()
                    }
                };
                check_clean_working_tree_for_rebase(&ctx)?;
                let branch_name = format!("{}{}", config.release_prefix, release_name);
                let base = ctx
                    .config_get(&format!("gitflow.branch.{}.base", branch_name))
                    .unwrap_or_else(|| config.develop_branch.clone());
                let do_interactive = resolve_bool_pair(
                    interactive,
                    no_interactive,
                    ctx.config_bool("gitflow.release.rebase.interactive"),
                    false,
                );
                let do_preserve = resolve_bool_pair(
                    preserve_merges,
                    no_preserve_merges,
                    ctx.config_bool("gitflow.release.rebase.preserve-merges"),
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
