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
use git2::Repository;
use std::path::PathBuf;

pub fn get_repo_root() -> Result<PathBuf, AppError> {
    let repo = Repository::discover(".")
        .map_err(|e| AppError::Config(format!("Not a git repository: {}", e)))?;
    Ok(repo
        .workdir()
        .ok_or_else(|| AppError::Config("No working directory found".to_string()))?
        .to_path_buf())
}

pub fn current_branch() -> Result<String, AppError> {
    let repo = Repository::discover(".")
        .map_err(|e| AppError::Config(format!("Not a git repository: {}", e)))?;
    let head = repo
        .head()
        .map_err(|e| AppError::Config(format!("Could not get HEAD: {}", e)))?;
    Ok(head.shorthand().unwrap_or_default().to_string())
}

pub fn is_working_tree_clean() -> Result<bool, AppError> {
    let repo = Repository::discover(".")
        .map_err(|e| AppError::Config(format!("Not a git repository: {}", e)))?;
    let mut opts = git2::StatusOptions::new();
    opts.include_untracked(true);
    let statuses = repo
        .statuses(Some(&mut opts))
        .map_err(|e| AppError::Config(format!("Could not get status: {}", e)))?;
    Ok(statuses.is_empty())
}

pub fn branch_exists(name: &str) -> bool {
    let repo = Repository::discover(".").ok();
    if let Some(repo) = repo {
        repo.find_branch(name, git2::BranchType::Local).is_ok()
    } else {
        false
    }
}

pub fn git_config_get(key: &str) -> Option<String> {
    let repo = Repository::discover(".").ok();
    if let Some(repo) = repo {
        let config = repo.config().ok()?;
        config.get_string(key).ok()
    } else {
        // Fallback to global config if not in a repo
        crate::git::run_git(&["config", "--get", key], false)
            .ok()
            .filter(|s| !s.is_empty())
    }
}

pub fn list_branches(prefix: &str) -> Result<Vec<String>, AppError> {
    list_branches_by_type(prefix, git2::BranchType::Local)
}

pub fn list_remote_branches(prefix: &str) -> Result<Vec<String>, AppError> {
    list_branches_by_type(prefix, git2::BranchType::Remote)
}

fn list_branches_by_type(
    prefix: &str,
    branch_type: git2::BranchType,
) -> Result<Vec<String>, AppError> {
    let repo = Repository::discover(".")
        .map_err(|e| AppError::Config(format!("Not a git repository: {}", e)))?;
    let branches = repo
        .branches(Some(branch_type))
        .map_err(|e| AppError::Config(format!("Could not list branches: {}", e)))?;

    let mut result = Vec::new();
    for branch in branches {
        let (branch, _) = branch.map_err(|e| AppError::Config(format!("Branch error: {}", e)))?;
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

pub fn get_branch_summary(branch_name: &str) -> Option<String> {
    let repo = Repository::discover(".").ok()?;
    let reference = repo
        .find_branch(branch_name, git2::BranchType::Local)
        .ok()?;
    let commit = reference.get().peel_to_commit().ok()?;
    let short_id = commit.as_object().short_id().ok()?;
    let short_str = short_id.as_str().unwrap_or("");
    let summary = commit.summary().unwrap_or("");
    Some(format!("{} {}", short_str, summary))
}

pub fn get_remote_name() -> String {
    git_config_get("gitflow.origin").unwrap_or_else(|| "origin".to_string())
}
