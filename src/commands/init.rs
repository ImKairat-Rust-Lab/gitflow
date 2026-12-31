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
use crate::error::AppError;
use crate::git;
use clap::Args;
use dialoguer::Input;
use tracing::info;

#[derive(Args, Debug)]
pub struct InitArgs {
    /// Use default branch naming conventions
    #[arg(short = 'd', long)]
    pub default: bool,

    /// Force setting of gitflow branches, even if already configured
    #[arg(short = 'f', long)]
    pub force: bool,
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

        let (
            main_branch,
            develop_branch,
            feature_prefix,
            bugfix_prefix,
            release_prefix,
            hotfix_prefix,
            support_prefix,
            version_tag,
        ) = if self.default {
            (
                get_or_default("gitflow.branch.main", "main"),
                get_or_default("gitflow.branch.develop", "develop"),
                get_or_default("gitflow.prefix.feature", "feature/"),
                get_or_default("gitflow.prefix.bugfix", "bugfix/"),
                get_or_default("gitflow.prefix.release", "release/"),
                get_or_default("gitflow.prefix.hotfix", "hotfix/"),
                get_or_default("gitflow.prefix.support", "support/"),
                get_or_default("gitflow.prefix.versiontag", "v"),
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
            let feature = prompt(
                "Branch prefix for features?",
                &get_or_default("gitflow.prefix.feature", "feature/"),
                validator,
            )?;
            let bugfix = prompt(
                "Branch prefix for bugfixes?",
                &get_or_default("gitflow.prefix.bugfix", "bugfix/"),
                validator,
            )?;
            let release = prompt(
                "Branch prefix for releases?",
                &get_or_default("gitflow.prefix.release", "release/"),
                validator,
            )?;
            let hotfix = prompt(
                "Branch prefix for hotfixes?",
                &get_or_default("gitflow.prefix.hotfix", "hotfix/"),
                validator,
            )?;
            let support = prompt(
                "Branch prefix for support branches?",
                &get_or_default("gitflow.prefix.support", "support/"),
                validator,
            )?;
            let vtag = prompt(
                "Version tag prefix?",
                &get_or_default("gitflow.prefix.versiontag", "v"),
                tag_validator,
            )?;
            (
                main, develop, feature, bugfix, release, hotfix, support, vtag,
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
        if git::run_git(&["rev-parse", "HEAD"], false).is_err() {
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
        let config_entries = [
            ("gitflow.branch.main", &main_branch),
            ("gitflow.branch.develop", &develop_branch),
            ("gitflow.prefix.feature", &feature_prefix),
            ("gitflow.prefix.bugfix", &bugfix_prefix),
            ("gitflow.prefix.release", &release_prefix),
            ("gitflow.prefix.hotfix", &hotfix_prefix),
            ("gitflow.prefix.support", &support_prefix),
            ("gitflow.prefix.versiontag", &version_tag),
        ];

        for (key, value) in config_entries {
            git::run_git_silent(&["config", "--local", key, value], false)?;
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
