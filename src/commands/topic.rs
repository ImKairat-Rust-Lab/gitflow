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

use crate::commands::common::{
    CommonFinishFlags, check_clean_working_tree_for_rebase, checkout_before_delete,
    clear_merge_base, create_squash_message, read_merge_base, rename_branch_flow,
    resolve_bool_pair, resolve_branch_name, unset_branch_base, write_merge_base,
};
use crate::config::GitFlowConfig;
use crate::error::AppError;
use crate::git::{self, RefComparison};
use tracing::info;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopicKind {
    Feature,
    Bugfix,
}

impl TopicKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Feature => "feature",
            Self::Bugfix => "bugfix",
        }
    }

    pub fn capitalized(self) -> &'static str {
        match self {
            Self::Feature => "Feature",
            Self::Bugfix => "Bugfix",
        }
    }

    pub fn prefix(self, config: &GitFlowConfig) -> &str {
        match self {
            Self::Feature => &config.feature_prefix,
            Self::Bugfix => &config.bugfix_prefix,
        }
    }
}

#[derive(Debug)]
pub enum TopicAction {
    Start {
        fetch: bool,
        no_fetch: bool,
        name: String,
        base: Option<String>,
    },
    Finish {
        common: CommonFinishFlags,
        rebase: bool,
        no_rebase: bool,
        preserve_merges: bool,
        no_preserve_merges: bool,
        squash: bool,
        no_squash: bool,
        squash_info: bool,
        no_squash_info: bool,
        no_ff: bool,
        ff: bool,
        keepremote: bool,
        no_keepremote: bool,
        keeplocal: bool,
        no_keeplocal: bool,
        force_delete: bool,
        no_force_delete: bool,
        push: bool,
        no_push: bool,
        name: Option<String>,
    },
    Publish {
        name: Option<String>,
    },
    Track {
        name: String,
    },
    Pull {
        rebase: bool,
        name: String,
    },
    Diff {
        name: Option<String>,
    },
    Rebase {
        interactive: bool,
        no_interactive: bool,
        preserve_merges: bool,
        no_preserve_merges: bool,
        name: Option<String>,
    },
    Checkout {
        name: Option<String>,
    },
    Rename {
        new_name: String,
        old_name: Option<String>,
    },
    List {
        remote: bool,
        verbose: bool,
    },
    Delete {
        force: bool,
        no_force: bool,
        remote: bool,
        no_remote: bool,
        name: String,
    },
}

pub fn execute_topic_action(kind: TopicKind, action: TopicAction) -> Result<(), AppError> {
    let ctx = git::RepoContext::discover()?;
    let config = GitFlowConfig::from_context(&ctx)?;
    let kind_str = kind.as_str();
    let cap_kind = kind.capitalized();
    let prefix = kind.prefix(&config);

    match action {
        TopicAction::Start {
            fetch,
            no_fetch,
            name,
            base,
        } => {
            let base = base.unwrap_or_else(|| config.develop_branch.clone());
            let branch_name = format!("{}{}", prefix, name);
            let remote = ctx.remote_name();
            let do_fetch = resolve_bool_pair(
                fetch,
                no_fetch,
                ctx.config_bool(&format!("gitflow.{}.start.fetch", kind_str)),
                false,
            );

            git::run_pre_hook(
                &ctx,
                &config,
                &format!("pre-flow-{}-start", kind_str),
                &[&name, &remote, &branch_name, &base],
            )?;

            if do_fetch {
                git::run_git_silent(&["fetch", "-q", &remote, &base], false)?;
            }

            info!("Starting {}: {}", kind_str, name);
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
                &format!("post-flow-{}-start", kind_str),
                &[&name, &remote, &branch_name, &base],
            );
        }
        TopicAction::Finish {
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
        } => {
            let name = match name {
                Some(n) => resolve_branch_name(&ctx, prefix, &n, kind_str)?,
                None => {
                    let current = ctx.current_branch()?;
                    git::strip_branch_prefix(&current, prefix, kind_str)?.to_string()
                }
            };
            let branch_name = format!("{}{}", prefix, name);
            let saved_merge = read_merge_base(&ctx);
            let has_saved_marker = saved_merge.as_ref().is_some_and(|(_, b)| b == &branch_name);
            let base_branch = saved_merge
                .as_ref()
                .filter(|(_, b)| b == &branch_name)
                .map(|(base, _)| base.clone())
                .or_else(|| ctx.config_get(&format!("gitflow.branch.{}.base", branch_name)))
                .unwrap_or_else(|| config.develop_branch.clone());

            let resuming = if has_saved_marker {
                if ctx.git_dir().join("MERGE_HEAD").exists() {
                    return Err(AppError::Config(format!(
                        "Merge conflicts are still unresolved. Resolve conflicts, commit, and re-run `gitflow {} finish`.",
                        kind_str
                    )));
                }
                let merged_into_base = matches!(
                    ctx.compare_refs(&branch_name, &base_branch),
                    Ok(RefComparison::Equal | RefComparison::Behind)
                );
                if merged_into_base {
                    true
                } else {
                    // Previous merge was aborted (`git merge --abort`); clear stale marker and run fresh.
                    clear_merge_base(&ctx);
                    false
                }
            } else {
                false
            };

            let do_fetch = resolve_bool_pair(
                common.fetch,
                common.no_fetch,
                ctx.config_bool(&format!("gitflow.{}.finish.fetch", kind_str)),
                false,
            );
            let do_rebase = resolve_bool_pair(
                rebase,
                no_rebase,
                ctx.config_bool(&format!("gitflow.{}.finish.rebase", kind_str)),
                false,
            );
            let do_preserve = resolve_bool_pair(
                preserve_merges,
                no_preserve_merges,
                ctx.config_bool(&format!("gitflow.{}.finish.preserve-merges", kind_str)),
                false,
            );
            let do_squash = resolve_bool_pair(
                squash,
                no_squash,
                ctx.config_bool(&format!("gitflow.{}.finish.squash", kind_str)),
                false,
            );
            if do_rebase && do_squash {
                return Err(AppError::Config(format!(
                    "Cannot use both rebase and squash when finishing a {} branch (check CLI flags and gitflow.{}.finish.{{rebase,squash}} config).",
                    kind_str, kind_str
                )));
            }
            let do_squash_info = resolve_bool_pair(
                squash_info,
                no_squash_info,
                ctx.config_bool(&format!("gitflow.{}.finish.squash-info", kind_str)),
                false,
            );
            let do_no_ff = resolve_bool_pair(
                no_ff,
                ff,
                ctx.config_bool(&format!("gitflow.{}.finish.no-ff", kind_str)),
                false,
            );
            let do_keep = resolve_bool_pair(
                common.keep,
                common.no_keep,
                ctx.config_bool(&format!("gitflow.{}.finish.keep", kind_str)),
                false,
            );
            let do_keep_remote = do_keep
                || resolve_bool_pair(
                    keepremote,
                    no_keepremote,
                    ctx.config_bool(&format!("gitflow.{}.finish.keepremote", kind_str)),
                    false,
                );
            let do_keep_local = do_keep
                || resolve_bool_pair(
                    keeplocal,
                    no_keeplocal,
                    ctx.config_bool(&format!("gitflow.{}.finish.keeplocal", kind_str)),
                    false,
                );
            let do_force_delete = resolve_bool_pair(
                force_delete,
                no_force_delete,
                ctx.config_bool(&format!("gitflow.{}.finish.force-delete", kind_str)),
                false,
            );
            let do_push = resolve_bool_pair(
                push,
                no_push,
                ctx.config_bool(&format!("gitflow.{}.finish.push", kind_str)),
                false,
            );

            if !ctx.is_working_tree_clean()? {
                return Err(AppError::Config(
                    "Working tree is not clean. Commit or stash your changes first.".to_string(),
                ));
            }

            let remote = ctx.remote_name();
            git::run_pre_hook(
                &ctx,
                &config,
                &format!("pre-flow-{}-finish", kind_str),
                &[&name, &remote, &branch_name],
            )?;

            if do_fetch {
                git::run_git_silent(&["fetch", &remote], false)?;
            }

            if resuming {
                let current = ctx.current_branch()?;
                if current != base_branch {
                    git::run_git_silent(&["checkout", &base_branch], false)?;
                }
                clear_merge_base(&ctx);
            } else {
                if do_rebase {
                    git::run_git_silent(&["checkout", &branch_name], false)?;
                    let mut rebase_args = vec!["rebase"];
                    if do_preserve {
                        rebase_args.push("--rebase-merges");
                    }
                    rebase_args.push(&base_branch);
                    git::run_git_interactive(&rebase_args, false)?;
                }

                git::run_git_silent(&["checkout", &base_branch], false)?;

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
                            &["commit", "-m", &format!("Finish {} {}", kind_str, name)],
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
                            "There were merge conflicts. Resolve them, commit the result, and re-run `gitflow {} finish {}`.\n{}",
                            kind_str, name, err
                        )));
                    }
                }
            }

            if !do_keep_remote && ctx.remote_branch_exists(&remote, &branch_name) {
                git::run_git_silent(&["push", &remote, "--delete", &branch_name], false)?;
            }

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
                git::run_git_silent(&["push", &remote, &base_branch], false)?;
            }

            info!(
                "{} '{}' finished and merged into '{}'",
                cap_kind, name, base_branch
            );

            git::run_post_hook(
                &ctx,
                &config,
                &format!("post-flow-{}-finish", kind_str),
                &[&name, &remote, &branch_name],
            );
        }
        TopicAction::Publish { name } => {
            let name = match name {
                Some(n) => resolve_branch_name(&ctx, prefix, &n, kind_str)?,
                None => {
                    let current = ctx.current_branch()?;
                    git::strip_branch_prefix(&current, prefix, kind_str)?.to_string()
                }
            };
            let branch_name = format!("{}{}", prefix, name);
            let remote = ctx.remote_name();
            git::run_pre_hook(
                &ctx,
                &config,
                &format!("pre-flow-{}-publish", kind_str),
                &[&name, &remote, &branch_name],
            )?;

            git::run_git_silent(&["push", "-u", &remote, &branch_name], false)?;
            info!("{} '{}' published to {}", cap_kind, name, remote);

            git::run_post_hook(
                &ctx,
                &config,
                &format!("post-flow-{}-publish", kind_str),
                &[&name, &remote, &branch_name],
            );
        }
        TopicAction::Track { name } => {
            let branch_name = format!("{}{}", prefix, name);
            let remote = ctx.remote_name();
            git::run_pre_hook(
                &ctx,
                &config,
                &format!("pre-flow-{}-track", kind_str),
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
            info!("Now tracking {} '{}' from {}", kind_str, name, remote);
            git::run_post_hook(
                &ctx,
                &config,
                &format!("post-flow-{}-track", kind_str),
                &[&name, &remote, &branch_name],
            );
        }
        TopicAction::Pull { rebase, name } => {
            let name = resolve_branch_name(&ctx, prefix, &name, kind_str)?;
            let branch_name = format!("{}{}", prefix, name);
            if let Ok(current) = ctx.current_branch()
                && current.starts_with(prefix)
                && current != branch_name
            {
                return Err(AppError::Config(format!(
                    "Cannot pull {} '{}' while on {} branch '{}'.",
                    kind_str, name, kind_str, current
                )));
            }
            let remote = ctx.remote_name();
            git::run_pre_hook(
                &ctx,
                &config,
                &format!("pre-flow-{}-pull", kind_str),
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
            info!("{} '{}' updated from {}", cap_kind, name, remote);
            git::run_post_hook(
                &ctx,
                &config,
                &format!("post-flow-{}-pull", kind_str),
                &[&name, &remote, &branch_name],
            );
        }
        TopicAction::Diff { name } => {
            let topic_name = match name {
                Some(n) => resolve_branch_name(&ctx, prefix, &n, kind_str)?,
                None => {
                    let current = ctx.current_branch()?;
                    git::strip_branch_prefix(&current, prefix, kind_str)?.to_string()
                }
            };
            let branch_name = format!("{}{}", prefix, topic_name);
            let base = ctx
                .config_get(&format!("gitflow.branch.{}.base", branch_name))
                .unwrap_or_else(|| config.develop_branch.clone());

            git::run_git_interactive(&["diff", &format!("{}...{}", base, branch_name)], false)?;
        }
        TopicAction::Rebase {
            interactive,
            no_interactive,
            preserve_merges,
            no_preserve_merges,
            name,
        } => {
            let topic_name = match name {
                Some(n) => resolve_branch_name(&ctx, prefix, &n, kind_str)?,
                None => {
                    let current = ctx.current_branch()?;
                    git::strip_branch_prefix(&current, prefix, kind_str)?.to_string()
                }
            };
            check_clean_working_tree_for_rebase(&ctx)?;
            let branch_name = format!("{}{}", prefix, topic_name);
            let base = ctx
                .config_get(&format!("gitflow.branch.{}.base", branch_name))
                .unwrap_or_else(|| config.develop_branch.clone());
            let do_interactive = resolve_bool_pair(
                interactive,
                no_interactive,
                ctx.config_bool(&format!("gitflow.{}.rebase.interactive", kind_str)),
                false,
            );
            let do_preserve = resolve_bool_pair(
                preserve_merges,
                no_preserve_merges,
                ctx.config_bool(&format!("gitflow.{}.rebase.preserve-merges", kind_str)),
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
        TopicAction::Checkout { name } => {
            if let Some(n) = name {
                let resolved = resolve_branch_name(&ctx, prefix, &n, kind_str)?;
                let branch_name = format!("{}{}", prefix, resolved);
                git::run_git_silent(&["checkout", &branch_name], false)?;
            } else {
                return Err(AppError::Config("Branch name is required".to_string()));
            }
        }
        TopicAction::Rename { new_name, old_name } => {
            rename_branch_flow(&ctx, &config, kind_str, prefix, &new_name, old_name)?;
        }
        TopicAction::List { remote, verbose } => {
            let remote_name = ctx.remote_name();
            let (list_prefix, branches) = if remote {
                let p = format!("{}/{}", remote_name, prefix);
                let list = ctx.list_remote_branches(&p)?;
                (p, list)
            } else {
                let p = prefix.to_string();
                let list = ctx.list_local_branches(&p)?;
                (p, list)
            };
            if branches.is_empty() {
                info!("No {} branches found.", kind_str);
            } else {
                info!("{} branches:", cap_kind);
                for b in branches {
                    let short = b.strip_prefix(&list_prefix).unwrap_or(&b);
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
        TopicAction::Delete {
            force,
            no_force,
            remote,
            no_remote,
            name,
        } => {
            let name = resolve_branch_name(&ctx, prefix, &name, kind_str)?;
            let branch_name = format!("{}{}", prefix, name);
            let do_force = resolve_bool_pair(
                force,
                no_force,
                ctx.config_bool(&format!("gitflow.{}.delete.force", kind_str)),
                false,
            );
            let do_remote = resolve_bool_pair(
                remote,
                no_remote,
                ctx.config_bool(&format!("gitflow.{}.delete.remote", kind_str)),
                false,
            );

            let remote_name = ctx.remote_name();
            git::run_pre_hook(
                &ctx,
                &config,
                &format!("pre-flow-{}-delete", kind_str),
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
            unset_branch_base(&ctx, &branch_name);
            if read_merge_base(&ctx).is_some_and(|(_, b)| b == branch_name) {
                clear_merge_base(&ctx);
            }
            info!("Local branch '{}' deleted", branch_name);
            git::run_post_hook(
                &ctx,
                &config,
                &format!("post-flow-{}-delete", kind_str),
                &[&name, &remote_name, &branch_name],
            );
        }
    }
    Ok(())
}
