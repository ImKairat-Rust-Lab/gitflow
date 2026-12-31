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

use crate::config::GitFlowConfig;
use crate::error::AppError;
use crate::git::{self, RepoContext, ResolveResult};
use clap::{ArgAction, Args};
use std::path::PathBuf;

#[derive(Args, Debug, Clone, Default)]
pub struct CommonFinishFlags {
    /// Fetch from origin before performing finish
    #[arg(short = 'F', long, action = ArgAction::SetTrue, overrides_with = "no_fetch")]
    pub fetch: bool,

    /// Do not fetch from origin before performing finish
    #[arg(long = "no-fetch", action = ArgAction::SetTrue, overrides_with = "fetch")]
    pub no_fetch: bool,

    /// Keep branch after performing finish
    #[arg(short = 'k', long, action = ArgAction::SetTrue, overrides_with = "no_keep")]
    pub keep: bool,

    /// Do not keep branch after performing finish
    #[arg(long = "no-keep", action = ArgAction::SetTrue, overrides_with = "keep")]
    pub no_keep: bool,
}

#[derive(Args, Debug, Clone, Default)]
pub struct TaggingFlags {
    /// Sign the tag cryptographically (GPG)
    #[arg(short = 's', long, action = ArgAction::SetTrue, overrides_with = "no_sign")]
    pub sign: bool,

    /// Do not sign the tag cryptographically
    #[arg(long = "no-sign", action = ArgAction::SetTrue, overrides_with = "sign")]
    pub no_sign: bool,

    /// Use the given GPG key for signing (implies --sign)
    #[arg(short = 'u', long)]
    pub signingkey: Option<String>,

    /// Use the given tag message
    #[arg(short = 'm', long)]
    pub message: Option<String>,

    /// Don't tag this release
    #[arg(short = 'n', long, action = ArgAction::SetTrue, overrides_with = "tag")]
    pub notag: bool,

    /// Create a tag for this release
    #[arg(long = "tag", action = ArgAction::SetTrue, overrides_with = "notag")]
    pub tag: bool,
}

/// Resolve a boolean flag with precedence: CLI (--no-* / --*) > git config > default.
pub fn resolve_bool_pair(yes: bool, no: bool, cfg: Option<bool>, default: bool) -> bool {
    if no {
        false
    } else if yes {
        true
    } else {
        cfg.unwrap_or(default)
    }
}

/// Write a `SQUASH_MSG` file listing non-merge commits between `base` and `branch`.
/// Matches `gitflow-avh`'s `gitflow_create_squash_message`.
pub fn create_squash_message(
    ctx: &RepoContext,
    base: &str,
    branch: &str,
) -> Result<Option<std::path::PathBuf>, AppError> {
    if git::is_dry_run() {
        return Ok(None);
    }

    let log_output = git::run_git_readonly(&[
        "log",
        "--no-merges",
        "--format=%h %s",
        &format!("{}..{}", base, branch),
    ])?;

    if log_output.is_empty() {
        return Ok(None);
    }

    let squash_msg_path = ctx.git_dir().join("SQUASH_MSG");
    let content = format!(
        "Squashed commit of the following from {}:\n\n{}\n",
        branch, log_output
    );
    std::fs::write(&squash_msg_path, content).map_err(AppError::IoError)?;
    Ok(Some(squash_msg_path))
}

/// Rename a local git-flow branch, migrate its `.base` config key, and invoke pre/post hooks.
pub fn rename_branch_flow(
    ctx: &RepoContext,
    config: &GitFlowConfig,
    kind: &str,
    prefix: &str,
    new_name: &str,
    old_name: Option<String>,
) -> Result<(), AppError> {
    let old_short = match old_name {
        Some(n) => resolve_branch_name(ctx, prefix, &n, kind)?,
        None => {
            let current = ctx.current_branch()?;
            git::strip_branch_prefix(&current, prefix, kind)?.to_string()
        }
    };
    let old_branch = format!("{}{}", prefix, old_short);
    let new_branch = format!("{}{}", prefix, new_name);
    let remote = ctx.remote_name();

    let pre_hook = format!("pre-flow-{}-rename", kind);
    let post_hook = format!("post-flow-{}-rename", kind);
    git::run_pre_hook(
        ctx,
        config,
        &pre_hook,
        &[&old_short, &remote, &old_branch, &new_branch],
    )?;

    git::run_git_silent(&["branch", "-m", &old_branch, &new_branch], false)?;

    let old_key = format!("gitflow.branch.{}.base", old_branch);
    let new_key = format!("gitflow.branch.{}.base", new_branch);
    if let Some(base) = ctx.config_get(&old_key) {
        git::run_git_silent(&["config", "--local", &new_key, &base], false)?;
        let _ = git::run_git_silent(&["config", "--local", "--unset", &old_key], false);
    }

    git::run_post_hook(
        ctx,
        config,
        &post_hook,
        &[new_name, &remote, &new_branch, &old_branch],
    );
    Ok(())
}

/// Shared git-flow `config set` alias mapping (case-insensitive, matches `gitflow-avh`).
pub fn resolve_config_option(option: &str) -> String {
    match option.to_ascii_lowercase().as_str() {
        "master" => "gitflow.branch.master".to_string(),
        "main" => "gitflow.branch.main".to_string(),
        "develop" => "gitflow.branch.develop".to_string(),
        "feature" => "gitflow.prefix.feature".to_string(),
        "bugfix" => "gitflow.prefix.bugfix".to_string(),
        "hotfix" => "gitflow.prefix.hotfix".to_string(),
        "release" => "gitflow.prefix.release".to_string(),
        "support" => "gitflow.prefix.support".to_string(),
        "versiontagprefix" => "gitflow.prefix.versiontag".to_string(),
        "allowmultihotfix" => "gitflow.multi-hotfix".to_string(),
        _ if option.starts_with("gitflow.") => option.to_string(),
        _ => format!("gitflow.{}", option),
    }
}

/// Resolve an exact branch name or unique prefix among local branches matching `prefix`.
pub fn resolve_branch_name(
    ctx: &RepoContext,
    prefix: &str,
    input: &str,
    kind: &str,
) -> Result<String, AppError> {
    match ctx.resolve_nameprefix(prefix, input)? {
        ResolveResult::Exact(name) | ResolveResult::Unique(name) => Ok(name),
        ResolveResult::NotFound => Err(AppError::Config(format!(
            "No {} branch matches '{}'.",
            kind, input
        ))),
        ResolveResult::Ambiguous(matches) => Err(AppError::Config(format!(
            "Multiple {} branches match '{}': {}",
            kind,
            input,
            matches.join(", ")
        ))),
    }
}

/// Enforce clean working tree on `start` unless `gitflow.allowdirty` is true.
pub fn check_clean_working_tree_for_start(ctx: &RepoContext) -> Result<(), AppError> {
    if ctx.config_bool("gitflow.allowdirty").unwrap_or(false) {
        return Ok(());
    }
    if !ctx.is_working_tree_clean()? {
        return Err(AppError::Config(
            "Working tree is not clean. Commit or stash your changes first (or set gitflow.allowdirty=true)."
                .to_string(),
        ));
    }
    Ok(())
}

/// Enforce clean working tree on `rebase` unless `rebase.autostash` is true.
pub fn check_clean_working_tree_for_rebase(ctx: &RepoContext) -> Result<(), AppError> {
    if ctx.config_bool("rebase.autostash").unwrap_or(false) {
        return Ok(());
    }
    if !ctx.is_working_tree_clean()? {
        return Err(AppError::Config(
            "Working tree is not clean. Commit or stash your changes first (or enable rebase.autostash)."
                .to_string(),
        ));
    }
    Ok(())
}

/// Switch away from `branch_name` to its saved base (or `fallback_base`) before deleting it.
pub fn checkout_before_delete(
    ctx: &RepoContext,
    branch_name: &str,
    fallback_base: &str,
) -> Result<(), AppError> {
    if let Ok(current) = ctx.current_branch()
        && current == branch_name
    {
        let target = ctx
            .config_get(&format!("gitflow.branch.{}.base", branch_name))
            .unwrap_or_else(|| fallback_base.to_string());
        git::run_git_silent(&["checkout", &target], false)?;
    }
    Ok(())
}

fn merge_base_marker_path(ctx: &RepoContext) -> PathBuf {
    ctx.git_dir().join(".gitflow").join("MERGE_BASE")
}

/// Record the in-progress merge base/branch marker so `finish` can resume after conflict resolution.
pub fn write_merge_base(
    ctx: &RepoContext,
    base_branch: &str,
    branch_name: &str,
) -> Result<(), AppError> {
    if git::is_dry_run() {
        return Ok(());
    }
    let path = merge_base_marker_path(ctx);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(AppError::IoError)?;
    }
    let content = format!("{}\n{}\n", base_branch, branch_name);
    std::fs::write(&path, content).map_err(AppError::IoError)?;
    Ok(())
}

/// Read the saved `(base_branch, branch_name)` from `.git/.gitflow/MERGE_BASE`, if present.
pub fn read_merge_base(ctx: &RepoContext) -> Option<(String, String)> {
    let content = std::fs::read_to_string(merge_base_marker_path(ctx)).ok()?;
    let mut lines = content.lines();
    let base = lines.next()?.trim().to_string();
    let branch = lines.next()?.trim().to_string();
    if base.is_empty() || branch.is_empty() {
        None
    } else {
        Some((base, branch))
    }
}

/// Remove `.git/.gitflow/MERGE_BASE` after merge completion.
pub fn clear_merge_base(ctx: &RepoContext) {
    if git::is_dry_run() {
        return;
    }
    let _ = std::fs::remove_file(merge_base_marker_path(ctx));
}

/// Remove `gitflow.branch.<branch_name>.base` from local git config when a branch is deleted.
pub fn unset_branch_base(ctx: &RepoContext, branch_name: &str) {
    let key = format!("gitflow.branch.{}.base", branch_name);
    if ctx.config_get(&key).is_some() {
        let _ = git::run_git_silent(&["config", "--local", "--unset", &key], false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_bool_pair_precedence() {
        assert!(!resolve_bool_pair(false, true, Some(true), true));
        assert!(resolve_bool_pair(true, false, Some(false), false));
        assert!(resolve_bool_pair(false, false, Some(true), false));
        assert!(!resolve_bool_pair(false, false, Some(false), true));
        assert!(resolve_bool_pair(false, false, None, true));
        assert!(!resolve_bool_pair(false, false, None, false));
    }

    #[test]
    fn resolve_config_option_maps_aliases() {
        assert_eq!(
            resolve_config_option("versionTagPrefix"),
            "gitflow.prefix.versiontag"
        );
        assert_eq!(
            resolve_config_option("AllowMultiHotfix"),
            "gitflow.multi-hotfix"
        );
        assert_eq!(resolve_config_option("master"), "gitflow.branch.master");
        assert_eq!(resolve_config_option("origin"), "gitflow.origin");
        assert_eq!(resolve_config_option("gitflow.origin"), "gitflow.origin");
    }
}
