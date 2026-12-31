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
use crate::config::GitFlowConfig;
use crate::error::AppError;
use crate::git;
use clap::Subcommand;
use tracing::info;

#[derive(Subcommand, Debug)]
pub enum HotfixAction {
    Start {
        version: String,
        base: Option<String>,
    },
    Finish {
        #[command(flatten)]
        common: CommonFinishFlags,

        #[command(flatten)]
        tagging: TaggingFlags,

        /// Push to remote after finishing
        #[arg(short = 'p', long)]
        push: bool,

        /// Skip back-merging into develop
        #[arg(short = 'b', long)]
        nobackmerge: bool,

        /// Force delete hotfix branch after finish
        #[arg(short = 'D', long)]
        force_delete: bool,

        /// Use the given tag name instead of the default
        #[arg(short = 'T', long)]
        tagname: Option<String>,

        /// Read the tag message from a file
        #[arg(short = 'f', long)]
        messagefile: Option<std::path::PathBuf>,

        version: String,
    },
    Publish {
        version: String,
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
    Checkout {
        version: String,
    },
    Delete {
        #[arg(short = 'f', long)]
        force: bool,
        #[arg(short = 'r', long)]
        remote: bool,
        version: String,
    },
    List {
        #[arg(short = 'v', long)]
        verbose: bool,
    },
    Rebase {
        #[arg(short = 'i', long)]
        interactive: bool,
        #[arg(short = 'p', long)]
        preserve_merges: bool,
        version: Option<String>,
    },
}

impl Execute for HotfixAction {
    fn execute(self) -> Result<(), AppError> {
        let config = GitFlowConfig::load()?;

        match self {
            Self::Start { version, base } => {
                let base = base.unwrap_or_else(|| config.main_branch.clone());
                let branch_name = format!("{}{}", config.hotfix_prefix, version);

                git::run_hook("pre-flow-hotfix-start", &[&version, &base])?;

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

                git::run_hook("post-flow-hotfix-start", &[&version, &base])?;
            }
            Self::Finish {
                version,
                common,
                tagging,
                push,
                nobackmerge,
                force_delete,
                tagname,
                messagefile,
            } => {
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                let tag_name =
                    tagname.unwrap_or_else(|| format!("{}{}", config.version_tag_prefix, version));

                // Workspace safety check
                if !git::is_working_tree_clean()? {
                    return Err(AppError::Config(
                        "Working tree is not clean. Commit or stash your changes first."
                            .to_string(),
                    ));
                }

                git::run_hook("pre-flow-hotfix-finish", &[&version])?;

                let remote = git::get_remote_name();
                if common.fetch {
                    git::run_git_silent(&["fetch", &remote], false)?;
                }

                // Merge into main
                git::run_git_silent(&["checkout", &config.main_branch], false)?;
                git::run_git_interactive(&["merge", "--no-ff", &branch_name], false)?;

                // Tag
                if !tagging.notag {
                    let mut tag_args = vec!["tag".to_string()];
                    if tagging.sign {
                        tag_args.push("-s".to_string());
                    }

                    if let Some(file) = messagefile {
                        tag_args.push("-F".to_string());
                        tag_args.push(file.to_string_lossy().to_string());
                    } else {
                        let msg = tagging
                            .message
                            .unwrap_or_else(|| format!("Hotfix {}", version));
                        tag_args.push("-m".to_string());
                        tag_args.push(msg);
                    }
                    tag_args.push(tag_name.clone());

                    let tag_args_refs: Vec<&str> = tag_args.iter().map(|s| s.as_str()).collect();
                    git::run_git_interactive(&tag_args_refs, false)?;
                }

                // Merge into develop unless --nobackmerge is set
                if !nobackmerge {
                    git::run_git_silent(&["checkout", &config.develop_branch], false)?;
                    git::run_git_interactive(&["merge", "--no-ff", &branch_name], false)?;
                }

                // Delete branch
                if !common.keep {
                    let delete_flag = if force_delete { "-D" } else { "-d" };
                    git::run_git_silent(&["branch", delete_flag, &branch_name], false)?;
                }

                if push {
                    let remote = git::get_remote_name();
                    git::run_git_silent(&["push", &remote, &config.main_branch], false)?;
                    if !nobackmerge {
                        git::run_git_silent(&["push", &remote, &config.develop_branch], false)?;
                    }
                    if !tagging.notag {
                        git::run_git_silent(&["push", &remote, &tag_name], false)?;
                    }
                }

                info!(
                    "Hotfix '{}' finished. Merged into '{}'{}.",
                    version,
                    config.main_branch,
                    if nobackmerge {
                        String::new()
                    } else {
                        format!(" and '{}'", config.develop_branch)
                    }
                );

                git::run_hook("post-flow-hotfix-finish", &[&version])?;
            }
            Self::Publish { version } => {
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                git::run_hook("pre-flow-hotfix-publish", &[&version])?;

                let remote = git::get_remote_name();
                git::run_git_silent(&["push", "-u", &remote, &branch_name], false)?;
                info!("Hotfix '{}' published to {}", version, remote);

                git::run_hook("post-flow-hotfix-publish", &[&version])?;
            }
            Self::Diff { version } => {
                let current = git::current_branch()?;
                let hotfix_name =
                    version.unwrap_or_else(|| current.replace(&config.hotfix_prefix, ""));
                let branch_name = format!("{}{}", config.hotfix_prefix, hotfix_name);
                let base = git::git_config_get(&format!("gitflow.branch.{}.base", branch_name))
                    .unwrap_or_else(|| config.main_branch.clone());

                git::run_git_interactive(&["diff", &format!("{}..{}", base, branch_name)], false)?;
            }
            Self::Pull { rebase, version } => {
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                let remote = git::get_remote_name();
                git::run_git_silent(&["checkout", &branch_name], false)?;
                let mut args = vec!["pull"];
                if rebase {
                    args.push("--rebase");
                }
                args.push(&remote);
                args.push(&branch_name);
                git::run_git_interactive(&args, false)?;
                info!("Hotfix '{}' updated from {}", version, remote);
            }
            Self::Checkout { version } => {
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                git::run_git_silent(&["checkout", &branch_name], false)?;
            }
            Self::Track { version } => {
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                let remote = git::get_remote_name();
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
            }
            Self::Delete {
                version,
                force,
                remote,
            } => {
                let branch_name = format!("{}{}", config.hotfix_prefix, version);
                let remote_name = git::get_remote_name();
                if remote {
                    git::run_git_silent(&["push", &remote_name, "--delete", &branch_name], false)?;
                    info!("Remote branch '{}' deleted", branch_name);
                }
                let delete_flag = if force { "-D" } else { "-d" };
                git::run_git_silent(&["branch", delete_flag, &branch_name], false)?;
                info!("Hotfix branch '{}' deleted", branch_name);
            }
            Self::List { verbose } => {
                let prefix = config.hotfix_prefix.clone();
                let branches = git::list_branches(&prefix)?;
                if branches.is_empty() {
                    info!("No hotfix branches found.");
                } else {
                    info!("Hotfix branches:");
                    for b in branches {
                        let short = b.trim_start_matches(&prefix);
                        if verbose && let Some(summary) = git::get_branch_summary(&b) {
                            println!("  {} ({})", short, summary);
                        } else {
                            println!("  {}", short);
                        }
                    }
                }
            }
            Self::Rebase {
                interactive,
                preserve_merges,
                version,
            } => {
                let current = git::current_branch()?;
                let hotfix_name =
                    version.unwrap_or_else(|| current.replace(&config.hotfix_prefix, ""));
                let branch_name = format!("{}{}", config.hotfix_prefix, hotfix_name);
                let base = git::run_git(
                    &[
                        "config",
                        "--get",
                        &format!("gitflow.branch.{}.base", branch_name),
                    ],
                    false,
                )
                .unwrap_or_else(|_| config.main_branch.clone());

                git::run_git_silent(&["checkout", &branch_name], false)?;

                let mut args = vec!["rebase"];
                if interactive {
                    args.push("-i");
                }
                if preserve_merges {
                    args.push("--rebase-merges");
                }
                args.push(&base);

                git::run_git_interactive(&args, false)?;
            }
        }
        Ok(())
    }
}
