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
use crate::commands::common::resolve_bool_pair;
use crate::error::AppError;
use crate::git;
use clap::{ArgAction, Args};
use dialoguer::Input;
use tracing::info;

#[derive(Args, Debug)]
pub struct InitArgs {
    /// Use default branch naming conventions
    #[arg(short = 'd', long = "default", alias = "defaults", action = ArgAction::SetTrue, overrides_with = "no_defaults")]
    pub default: bool,

    /// Do not use default branch naming conventions
    #[arg(long = "no-defaults", action = ArgAction::SetTrue, overrides_with = "default")]
    pub no_defaults: bool,

    /// Force setting of gitflow branches, even if already configured
    #[arg(short = 'f', long)]
    pub force: bool,

    /// Branch prefix for features
    #[arg(short = 'p', long = "feature")]
    pub feature_prefix: Option<String>,

    /// Branch prefix for bugfixes
    #[arg(short = 'b', long = "bugfix")]
    pub bugfix_prefix: Option<String>,

    /// Branch prefix for releases
    #[arg(short = 'r', long = "release")]
    pub release_prefix: Option<String>,

    /// Branch prefix for hotfixes
    #[arg(short = 'x', long = "hotfix")]
    pub hotfix_prefix: Option<String>,

    /// Branch prefix for support branches
    #[arg(short = 's', long = "support")]
    pub support_prefix: Option<String>,

    /// Prefix for version tags
    #[arg(short = 't', long = "tag")]
    pub version_tag_prefix: Option<String>,

    /// Write to local repository config
    #[arg(long, conflicts_with_all = ["global", "system", "file"])]
    pub local: bool,

    /// Write to global user config
    #[arg(long, conflicts_with_all = ["local", "system", "file"])]
    pub global: bool,

    /// Write to system config
    #[arg(long, conflicts_with_all = ["local", "global", "file"])]
    pub system: bool,

    /// Write to the given config file
    #[arg(long, conflicts_with_all = ["local", "global", "system"])]
    pub file: Option<String>,
}

impl Execute for InitArgs {
    /// Entry point for the `init` command.
    fn execute(self) -> Result<(), AppError> {
        // Check if already initialized when --force is not specified
        let already_initialized = (git::git_config_get("gitflow.branch.main").is_some()
            || git::git_config_get("gitflow.branch.master").is_some())
            && git::git_config_get("gitflow.branch.develop").is_some();

        if already_initialized && !self.force {
            info!(
                "Already initialized for gitflow. To force reinitialization use: gitflow init -f"
            );
            return Ok(());
        }

        // Respect git's user.useconfigonly setting (matches gitflow-avh)
        if git::git_config_bool("user.useconfigonly").unwrap_or(false) {
            let has_name = git::git_config_get("user.name").is_some_and(|v| !v.trim().is_empty());
            let has_email = git::git_config_get("user.email").is_some_and(|v| !v.trim().is_empty());
            if !has_name || !has_email {
                return Err(AppError::Config(
                    "user.useConfigOnly is set, but user.name or user.email is missing."
                        .to_string(),
                ));
            }
        }

        // Helper: reads from git config, falls back to default if key is missing.
        let get_or_default = |key: &str, default: &str| -> String {
            git::git_config_get(key).unwrap_or_else(|| default.to_string())
        };

        // Validator: rejects empty strings and whitespace.
        // Using `String` for errors avoids lifetime conflicts with `dialoguer`.
        let validator = |input: &String| -> Result<(), String> {
            if input.trim().is_empty() {
                Err("Value cannot be empty".into())
            } else if input.contains(char::is_whitespace) {
                Err("Value must not contain spaces".into())
            } else {
                Ok(())
            }
        };

        // Validator for version tag prefix: allows empty string (standard gitflow-avh default), rejects whitespace.
        let tag_validator = |input: &String| -> Result<(), String> {
            if input.contains(char::is_whitespace) {
                Err("Value must not contain spaces".into())
            } else {
                Ok(())
            }
        };

        let use_defaults = resolve_bool_pair(
            self.default,
            self.no_defaults,
            git::git_config_bool("gitflow.init.defaults"),
            false,
        );

        let (
            main_branch,
            develop_branch,
            feature_prefix,
            bugfix_prefix,
            release_prefix,
            hotfix_prefix,
            support_prefix,
            version_tag,
            hooks_path,
        ) = if use_defaults {
            (
                get_or_default("gitflow.branch.main", "main"),
                get_or_default("gitflow.branch.develop", "develop"),
                self.feature_prefix
                    .unwrap_or_else(|| get_or_default("gitflow.prefix.feature", "feature/")),
                self.bugfix_prefix
                    .unwrap_or_else(|| get_or_default("gitflow.prefix.bugfix", "bugfix/")),
                self.release_prefix
                    .unwrap_or_else(|| get_or_default("gitflow.prefix.release", "release/")),
                self.hotfix_prefix
                    .unwrap_or_else(|| get_or_default("gitflow.prefix.hotfix", "hotfix/")),
                self.support_prefix
                    .unwrap_or_else(|| get_or_default("gitflow.prefix.support", "support/")),
                self.version_tag_prefix
                    .unwrap_or_else(|| get_or_default("gitflow.prefix.versiontag", "")),
                None,
            )
        } else {
            // 1. Sequential interactive prompts (matches original git-flow avh behavior)
            let main = prompt(
                "Which branch should be used for bringing forth production releases?",
                &get_or_default("gitflow.branch.main", "main"),
                validator,
            )?;
            let develop = prompt(
                "Which branch should be used for integration of the next release?",
                &get_or_default("gitflow.branch.develop", "develop"),
                validator,
            )?;
            let feature = match self.feature_prefix {
                Some(v) => v,
                None => prompt(
                    "Branch prefix for features?",
                    &get_or_default("gitflow.prefix.feature", "feature/"),
                    validator,
                )?,
            };
            let bugfix = match self.bugfix_prefix {
                Some(v) => v,
                None => prompt(
                    "Branch prefix for bugfixes?",
                    &get_or_default("gitflow.prefix.bugfix", "bugfix/"),
                    validator,
                )?,
            };
            let release = match self.release_prefix {
                Some(v) => v,
                None => prompt(
                    "Branch prefix for releases?",
                    &get_or_default("gitflow.prefix.release", "release/"),
                    validator,
                )?,
            };
            let hotfix = match self.hotfix_prefix {
                Some(v) => v,
                None => prompt(
                    "Branch prefix for hotfixes?",
                    &get_or_default("gitflow.prefix.hotfix", "hotfix/"),
                    validator,
                )?,
            };
            let support = match self.support_prefix {
                Some(v) => v,
                None => prompt(
                    "Branch prefix for support branches?",
                    &get_or_default("gitflow.prefix.support", "support/"),
                    validator,
                )?,
            };
            let vtag = match self.version_tag_prefix {
                Some(v) => v,
                None => prompt(
                    "Version tag prefix?",
                    &get_or_default("gitflow.prefix.versiontag", ""),
                    tag_validator,
                )?,
            };
            let existing_gf_hooks =
                git::git_config_get("gitflow.path.hooks").filter(|s| !s.is_empty());
            let default_hooks = existing_gf_hooks
                .clone()
                .or_else(|| git::git_config_get("core.hooksPath").filter(|s| !s.is_empty()))
                .or_else(|| {
                    git::RepoContext::discover().ok().map(|ctx| {
                        let hooks_dir = ctx.git_dir().join("hooks");
                        if let Some(workdir) = ctx.workdir()
                            && let Ok(rel) = hooks_dir.strip_prefix(workdir)
                        {
                            return rel.to_string_lossy().to_string();
                        }
                        hooks_dir.to_string_lossy().to_string()
                    })
                })
                .unwrap_or_else(|| ".git/hooks".to_string());
            let hooks = prompt(
                "Hooks and filters directory?",
                &default_hooks,
                tag_validator,
            )?;
            let custom_hooks = if hooks != ".git/hooks"
                && (existing_gf_hooks.is_some() || hooks != default_hooks)
            {
                Some(hooks)
            } else {
                None
            };
            (
                main,
                develop,
                feature,
                bugfix,
                release,
                hotfix,
                support,
                vtag,
                custom_hooks,
            )
        };

        // Initialize git repository if it doesn't exist
        if git::get_repo_root().is_err() {
            tracing::info!("Initializing empty Git repository...");
            git::run_git_silent(&["init", "-b", &main_branch], false)?;
        } else {
            // Handle existing repository branch renaming for main/master
            if main_branch == "main" || main_branch == "master" {
                let alternative_branch = if main_branch == "main" {
                    "master"
                } else {
                    "main"
                };
                if !git::branch_exists(&main_branch) && git::branch_exists(alternative_branch) {
                    tracing::info!(
                        "Renaming branch '{}' to '{}'...",
                        alternative_branch,
                        main_branch
                    );
                    git::run_git_silent(
                        &["branch", "-m", alternative_branch, &main_branch],
                        false,
                    )?;
                }
            }
        }

        // If the repository is empty (no commits), create an initial commit
        if git::run_git_readonly(&["rev-parse", "HEAD"]).is_err() {
            tracing::info!("Creating initial commit...");
            // Ensure we are on the chosen main branch before committing
            git::run_git_silent(
                &[
                    "symbolic-ref",
                    "HEAD",
                    &format!("refs/heads/{}", main_branch),
                ],
                false,
            )?;
            git::run_git_silent(&["commit", "--allow-empty", "-m", "Initial commit"], false)?;
        }

        // 2. Persist all settings to .git/config using `git config --local`
        let mut config_entries = vec![
            ("gitflow.branch.main", main_branch.as_str()),
            ("gitflow.branch.develop", develop_branch.as_str()),
            ("gitflow.prefix.feature", feature_prefix.as_str()),
            ("gitflow.prefix.bugfix", bugfix_prefix.as_str()),
            ("gitflow.prefix.release", release_prefix.as_str()),
            ("gitflow.prefix.hotfix", hotfix_prefix.as_str()),
            ("gitflow.prefix.support", support_prefix.as_str()),
            ("gitflow.prefix.versiontag", version_tag.as_str()),
        ];
        if let Some(ref hooks) = hooks_path {
            config_entries.push(("gitflow.path.hooks", hooks.as_str()));
        }

        for (key, value) in config_entries {
            let mut args = vec!["config"];
            if self.global {
                args.push("--global");
            } else if self.system {
                args.push("--system");
            } else if let Some(ref file) = self.file {
                args.push("--file");
                args.push(file);
            } else {
                args.push("--local");
            }
            args.push(key);
            args.push(value);
            git::run_git_silent(&args, false)?;
        }

        // 3. Create the develop branch if it doesn't exist yet
        let current = git::current_branch().unwrap_or_default();
        if current != develop_branch && !git::branch_exists(&develop_branch) {
            git::run_git_silent(&["checkout", "-b", &develop_branch, &main_branch], false)?;
        }

        info!(
            "✅ Git Flow initialized. Current branch: '{}'.",
            develop_branch
        );
        Ok(())
    }
}

/// Generic wrapper around `dialoguer::Input` for consistent prompt behavior.
fn prompt<F>(msg: &str, default: &str, validator: F) -> Result<String, AppError>
where
    F: Fn(&String) -> Result<(), String>,
{
    Input::new()
        .with_prompt(msg)
        .default(default.to_string())
        .show_default(true)
        .validate_with(validator)
        .interact()
        .map_err(|e| AppError::Config(format!("Input error: {}", e)))
}
