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

use crate::error::AppError;
use git2::{BranchType, Repository, StatusOptions};
use std::path::{Path, PathBuf};

/// Comparison result between two git refs (mirrors `gitflow-avh`'s `git_compare_refs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefComparison {
    /// Both refs point to the same commit (code 0).
    Equal,
    /// First ref is behind the second and can be fast-forwarded (code 1).
    Behind,
    /// First ref is ahead of the second (code 2).
    Ahead,
    /// Refs have diverged; a merge is required (code 3).
    Diverged,
    /// No common ancestor exists (code 4).
    Unrelated,
}

/// Result of resolving a branch name or unique prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveResult {
    Exact(String),
    Unique(String),
    NotFound,
    Ambiguous(Vec<String>),
}

/// Shared repository handle and snapshotted git config opened once per command.
pub struct RepoContext {
    repo: Repository,
    config: git2::Config,
}

impl RepoContext {
    /// Discover the repository from the current directory and snapshot its config once.
    pub fn discover() -> Result<Self, AppError> {
        let repo = Repository::discover(".")
            .map_err(|e| AppError::Config(format!("Not a git repository: {}", e)))?;
        let config = repo
            .config()
            .and_then(|mut c| c.snapshot())
            .map_err(|e| AppError::Config(format!("Could not read git config: {}", e)))?;
        Ok(Self { repo, config })
    }

    #[allow(dead_code)]
    pub fn repo(&self) -> &Repository {
        &self.repo
    }

    #[allow(dead_code)]
    pub fn git_dir(&self) -> &Path {
        self.repo.path()
    }

    #[allow(dead_code)]
    pub fn workdir(&self) -> Option<&Path> {
        self.repo.workdir()
    }

    pub fn config_get(&self, key: &str) -> Option<String> {
        self.config.get_string(key).ok()
    }

    #[allow(dead_code)]
    pub fn config_bool(&self, key: &str) -> Option<bool> {
        self.config.get_bool(key).ok()
    }

    pub fn remote_name(&self) -> String {
        self.config_get("gitflow.origin")
            .unwrap_or_else(|| "origin".to_string())
    }

    pub fn current_branch(&self) -> Result<String, AppError> {
        let head = self
            .repo
            .head()
            .map_err(|e| AppError::Config(format!("Could not get HEAD: {}", e)))?;
        Ok(head.shorthand().unwrap_or_default().to_string())
    }

    /// Returns `true` when there are no staged, unstaged, or untracked changes (ignoring submodules).
    pub fn is_working_tree_clean(&self) -> Result<bool, AppError> {
        let mut opts = StatusOptions::new();
        opts.include_untracked(true).exclude_submodules(true);
        let statuses = self
            .repo
            .statuses(Some(&mut opts))
            .map_err(|e| AppError::Config(format!("Could not get status: {}", e)))?;
        Ok(statuses.is_empty())
    }

    #[allow(dead_code)]
    pub fn local_branch_exists(&self, name: &str) -> bool {
        self.repo.find_branch(name, BranchType::Local).is_ok()
    }

    #[allow(dead_code)]
    pub fn remote_branch_exists(&self, remote: &str, name: &str) -> bool {
        let full = format!("{}/{}", remote, name);
        self.repo.find_branch(&full, BranchType::Remote).is_ok()
    }

    #[allow(dead_code)]
    pub fn tag_exists(&self, name: &str) -> bool {
        let ref_name = format!("refs/tags/{}", name);
        self.repo.find_reference(&ref_name).is_ok()
    }

    pub fn list_local_branches(&self, prefix: &str) -> Result<Vec<String>, AppError> {
        self.list_branches_by_type(prefix, BranchType::Local)
    }

    pub fn list_remote_branches(&self, prefix: &str) -> Result<Vec<String>, AppError> {
        self.list_branches_by_type(prefix, BranchType::Remote)
    }

    fn list_branches_by_type(
        &self,
        prefix: &str,
        branch_type: BranchType,
    ) -> Result<Vec<String>, AppError> {
        let branches = self
            .repo
            .branches(Some(branch_type))
            .map_err(|e| AppError::Config(format!("Could not list branches: {}", e)))?;

        let mut result = Vec::new();
        for branch in branches {
            let (branch, _) =
                branch.map_err(|e| AppError::Config(format!("Branch error: {}", e)))?;
            if let Some(name) = branch
                .name()
                .map_err(|e| AppError::Config(format!("Name error: {}", e)))?
                && name.starts_with(prefix)
            {
                result.push(name.to_string());
            }
        }
        Ok(result)
    }

    pub fn branch_summary(&self, branch_name: &str) -> Option<String> {
        let reference = self.repo.find_branch(branch_name, BranchType::Local).ok()?;
        let commit = reference.get().peel_to_commit().ok()?;
        let short_id = commit.as_object().short_id().ok()?;
        let short_str = short_id.as_str().unwrap_or("");
        let summary = commit.summary().unwrap_or("");
        Some(format!("{} {}", short_str, summary))
    }

    #[allow(dead_code)]
    pub fn compare_refs(&self, first: &str, second: &str) -> Result<RefComparison, AppError> {
        let first_oid = self
            .repo
            .revparse_single(first)
            .and_then(|obj| obj.peel_to_commit())
            .map(|c| c.id())
            .map_err(|e| AppError::Config(format!("Could not resolve ref '{}': {}", first, e)))?;
        let second_oid = self
            .repo
            .revparse_single(second)
            .and_then(|obj| obj.peel_to_commit())
            .map(|c| c.id())
            .map_err(|e| AppError::Config(format!("Could not resolve ref '{}': {}", second, e)))?;

        if first_oid == second_oid {
            return Ok(RefComparison::Equal);
        }

        if self.repo.merge_base(first_oid, second_oid).is_err() {
            return Ok(RefComparison::Unrelated);
        }

        let (ahead, behind) = self
            .repo
            .graph_ahead_behind(first_oid, second_oid)
            .map_err(|e| AppError::Config(format!("Could not compare refs: {}", e)))?;

        Ok(match (ahead, behind) {
            (0, 0) => RefComparison::Equal,
            (0, _) => RefComparison::Behind,
            (_, 0) => RefComparison::Ahead,
            _ => RefComparison::Diverged,
        })
    }

    #[allow(dead_code)]
    pub fn is_ancestor(&self, ancestor: &str, descendant: &str) -> Result<bool, AppError> {
        Ok(matches!(
            self.compare_refs(ancestor, descendant)?,
            RefComparison::Equal | RefComparison::Behind
        ))
    }

    #[allow(dead_code)]
    pub fn commit_count_between(
        &self,
        base: &str,
        branch: &str,
        limit: usize,
    ) -> Result<usize, AppError> {
        let base_oid = self
            .repo
            .revparse_single(base)
            .and_then(|obj| obj.peel_to_commit())
            .map(|c| c.id())
            .map_err(|e| AppError::Config(format!("Could not resolve ref '{}': {}", base, e)))?;
        let branch_oid = self
            .repo
            .revparse_single(branch)
            .and_then(|obj| obj.peel_to_commit())
            .map(|c| c.id())
            .map_err(|e| AppError::Config(format!("Could not resolve ref '{}': {}", branch, e)))?;

        let mut revwalk = self
            .repo
            .revwalk()
            .map_err(|e| AppError::Config(format!("Could not start revwalk: {}", e)))?;
        revwalk
            .push(branch_oid)
            .map_err(|e| AppError::Config(format!("Could not walk '{}': {}", branch, e)))?;
        revwalk
            .hide(base_oid)
            .map_err(|e| AppError::Config(format!("Could not hide '{}': {}", base, e)))?;

        let mut count = 0;
        for oid in revwalk {
            oid.map_err(|e| AppError::Config(format!("Revwalk error: {}", e)))?;
            count += 1;
            if count >= limit {
                break;
            }
        }
        Ok(count)
    }

    #[allow(dead_code)]
    pub fn resolve_nameprefix(&self, prefix: &str, input: &str) -> Result<ResolveResult, AppError> {
        let branches = self.list_local_branches(prefix)?;
        Ok(resolve_name_from_list(&branches, prefix, input))
    }
}

/// Strip a configured branch prefix safely (never removing duplicate occurrences mid-name).
pub fn strip_branch_prefix<'a>(
    branch: &'a str,
    prefix: &str,
    kind: &str,
) -> Result<&'a str, AppError> {
    branch.strip_prefix(prefix).ok_or_else(|| {
        AppError::Config(format!(
            "Current branch '{}' is not a {} branch. Please specify a name.",
            branch, kind
        ))
    })
}

/// Pure prefix-resolution helper mirroring `gitflow-avh`'s `gitflow_resolve_nameprefix`.
pub fn resolve_name_from_list(branches: &[String], prefix: &str, input: &str) -> ResolveResult {
    let target = format!("{}{}", prefix, input);
    if branches.iter().any(|b| b == &target) {
        return ResolveResult::Exact(input.to_string());
    }

    let matches: Vec<String> = branches
        .iter()
        .filter_map(|b| b.strip_prefix(prefix))
        .filter(|short| short.starts_with(input))
        .map(ToOwned::to_owned)
        .collect();

    match matches.len() {
        0 => ResolveResult::NotFound,
        1 => ResolveResult::Unique(matches[0].clone()),
        _ => ResolveResult::Ambiguous(matches),
    }
}

pub fn get_repo_root() -> Result<PathBuf, AppError> {
    let repo = Repository::discover(".")
        .map_err(|e| AppError::Config(format!("Not a git repository: {}", e)))?;
    Ok(repo
        .workdir()
        .ok_or_else(|| AppError::Config("No working directory found".to_string()))?
        .to_path_buf())
}

pub fn current_branch() -> Result<String, AppError> {
    RepoContext::discover()?.current_branch()
}

#[allow(dead_code)]
pub fn is_working_tree_clean() -> Result<bool, AppError> {
    RepoContext::discover()?.is_working_tree_clean()
}

pub fn branch_exists(name: &str) -> bool {
    RepoContext::discover()
        .map(|ctx| ctx.local_branch_exists(name))
        .unwrap_or(false)
}

pub fn git_config_get(key: &str) -> Option<String> {
    if let Ok(ctx) = RepoContext::discover() {
        ctx.config_get(key)
    } else {
        // Fallback to global config if not in a repo
        crate::git::run_git_readonly(&["config", "--get", key])
            .ok()
            .filter(|s| !s.is_empty())
    }
}

pub fn git_config_bool(key: &str) -> Option<bool> {
    if let Ok(ctx) = RepoContext::discover() {
        ctx.config_bool(key)
    } else {
        git2::Config::open_default()
            .ok()
            .and_then(|c| c.get_bool(key).ok())
    }
}

#[allow(dead_code)]
pub fn list_branches(prefix: &str) -> Result<Vec<String>, AppError> {
    RepoContext::discover()?.list_local_branches(prefix)
}

#[allow(dead_code)]
pub fn list_remote_branches(prefix: &str) -> Result<Vec<String>, AppError> {
    RepoContext::discover()?.list_remote_branches(prefix)
}

#[allow(dead_code)]
pub fn get_branch_summary(branch_name: &str) -> Option<String> {
    RepoContext::discover().ok()?.branch_summary(branch_name)
}

#[allow(dead_code)]
pub fn get_remote_name() -> String {
    RepoContext::discover()
        .map(|ctx| ctx.remote_name())
        .unwrap_or_else(|_| "origin".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_branch_prefix_strips_once() {
        assert_eq!(
            strip_branch_prefix("feature/feature/nested", "feature/", "feature").unwrap(),
            "feature/nested"
        );
        assert!(strip_branch_prefix("develop", "feature/", "feature").is_err());
    }

    #[test]
    fn resolve_name_from_list_handles_exact_unique_missing_ambiguous() {
        let branches = vec![
            "feature/auth".to_string(),
            "feature/auth-oauth".to_string(),
            "feature/billing".to_string(),
        ];

        assert_eq!(
            resolve_name_from_list(&branches, "feature/", "auth"),
            ResolveResult::Exact("auth".to_string())
        );
        assert_eq!(
            resolve_name_from_list(&branches, "feature/", "bill"),
            ResolveResult::Unique("billing".to_string())
        );
        assert_eq!(
            resolve_name_from_list(&branches, "feature/", "missing"),
            ResolveResult::NotFound
        );
        assert_eq!(
            resolve_name_from_list(&branches, "feature/", "au"),
            ResolveResult::Ambiguous(vec!["auth".to_string(), "auth-oauth".to_string()])
        );
    }
}
