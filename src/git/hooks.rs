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
use crate::git::cmd::is_dry_run;
use crate::git::repo::git_config_get;
use git2::Repository;
use std::path::PathBuf;
use std::process::Command;

pub fn run_hook(name: &str, args: &[&str]) -> Result<(), AppError> {
    if is_dry_run() {
        tracing::info!("[dry-run] hook {} {}", name, args.join(" "));
        return Ok(());
    }

    let hooks_dir = if let Some(custom_path) = git_config_get("core.hooksPath") {
        let path = PathBuf::from(&custom_path);
        if path.is_absolute() {
            path
        } else {
            let repo = Repository::discover(".")
                .map_err(|e| AppError::Config(format!("Not a git repository: {}", e)))?;
            repo.workdir()
                .map(|w| w.join(path))
                .unwrap_or_else(|| repo.path().join("hooks"))
        }
    } else {
        let repo = Repository::discover(".")
            .map_err(|e| AppError::Config(format!("Not a git repository: {}", e)))?;
        repo.path().join("hooks")
    };

    let hook_path = hooks_dir.join(name);

    if hook_path.exists() {
        tracing::info!("Running hook: {}", name);
        let status = Command::new(&hook_path)
            .args(args)
            .status()
            .map_err(AppError::IoError)?;

        if !status.success() {
            return Err(AppError::Config(format!(
                "Hook '{}' failed with exit code {}",
                name,
                status.code().unwrap_or(-1)
            )));
        }
    }
    Ok(())
}
