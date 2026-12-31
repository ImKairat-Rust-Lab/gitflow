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
use crate::git::RepoContext;

/// Holds all gitflow branch and prefix settings read from `git config`.
#[derive(Debug, Clone)]
pub struct GitFlowConfig {
    pub main_branch: String,
    pub develop_branch: String,
    pub feature_prefix: String,
    pub release_prefix: String,
    pub hotfix_prefix: String,
    pub bugfix_prefix: String,
    pub support_prefix: String,
    pub version_tag_prefix: String,
}

impl GitFlowConfig {
    /// Load the gitflow configuration using an already-opened repository context snapshot.
    /// Returns an error if the repository hasn't been initialized with `gitflow init`.
    pub fn from_context(ctx: &RepoContext) -> Result<Self, AppError> {
        let main_branch = ctx
            .config_get("gitflow.branch.main")
            .or_else(|| ctx.config_get("gitflow.branch.master"))
            .ok_or_else(|| {
                AppError::Config(
                    "Could not find gitflow.branch.main or .master. Run `gitflow init` first."
                        .into(),
                )
            })?;

        let develop_branch = ctx
            .config_get("gitflow.branch.develop")
            .ok_or_else(|| AppError::Config("Key 'gitflow.branch.develop' not found.".into()))?;

        Ok(Self {
            main_branch,
            develop_branch,
            feature_prefix: ctx
                .config_get("gitflow.prefix.feature")
                .unwrap_or_else(|| "feature/".into()),
            release_prefix: ctx
                .config_get("gitflow.prefix.release")
                .unwrap_or_else(|| "release/".into()),
            hotfix_prefix: ctx
                .config_get("gitflow.prefix.hotfix")
                .unwrap_or_else(|| "hotfix/".into()),
            bugfix_prefix: ctx
                .config_get("gitflow.prefix.bugfix")
                .unwrap_or_else(|| "bugfix/".into()),
            support_prefix: ctx
                .config_get("gitflow.prefix.support")
                .unwrap_or_else(|| "support/".into()),
            version_tag_prefix: ctx
                .config_get("gitflow.prefix.versiontag")
                .unwrap_or_default(),
        })
    }

    /// Load the gitflow configuration from the local git config.
    /// Returns an error if the repository hasn't been initialized with `gitflow init`.
    #[allow(dead_code)]
    pub fn load() -> Result<Self, AppError> {
        let ctx = RepoContext::discover()?;
        Self::from_context(&ctx)
    }
}
