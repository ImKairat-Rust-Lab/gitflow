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
use crate::git::cmd::is_dry_run;
use crate::git::repo::RepoContext;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.is_file()
        && std::fs::metadata(path)
            .map(|m| m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

#[cfg(not(windows))]
fn build_hook_command(hook_path: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(hook_path);
    cmd.args(args);
    cmd
}

#[cfg(windows)]
fn build_hook_command(hook_path: &Path, args: &[&str]) -> Command {
    let ext = hook_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase());

    match ext.as_deref() {
        Some("exe" | "com") => {
            let mut cmd = Command::new(hook_path);
            cmd.args(args);
            cmd
        }
        Some("bat" | "cmd") => {
            let mut cmd = Command::new("cmd");
            cmd.arg("/C").arg(hook_path).args(args);
            cmd
        }
        Some("ps1") => {
            let mut cmd = Command::new("powershell");
            cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
                .arg(hook_path)
                .args(args);
            cmd
        }
        _ => {
            let mut cmd = Command::new("sh");
            cmd.arg(hook_path).args(args);
            cmd
        }
    }
}

fn hook_working_dir(ctx: &RepoContext) -> &Path {
    ctx.workdir().unwrap_or_else(|| ctx.git_dir())
}

/// Resolve the hooks directory with precedence:
/// `gitflow.path.hooks` -> `core.hooksPath` -> `<git_dir>/hooks`.
pub fn resolve_hooks_dir(ctx: &RepoContext) -> PathBuf {
    let custom = ctx
        .config_get("gitflow.path.hooks")
        .filter(|s| !s.is_empty())
        .or_else(|| ctx.config_get("core.hooksPath").filter(|s| !s.is_empty()));

    if let Some(custom_path) = custom {
        let path = PathBuf::from(&custom_path);
        if path.is_absolute() {
            path
        } else {
            ctx.workdir()
                .map(|w| w.join(path))
                .unwrap_or_else(|| ctx.git_dir().join("hooks"))
        }
    } else {
        ctx.git_dir().join("hooks")
    }
}

fn build_hook_env(
    ctx: &RepoContext,
    config: &GitFlowConfig,
    hooks_dir: &Path,
) -> Vec<(&'static str, String)> {
    let gitflow_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_string_lossy().to_string()))
        .unwrap_or_default();
    let repo_dir = ctx
        .workdir()
        .unwrap_or_else(|| ctx.git_dir())
        .to_string_lossy()
        .to_string();

    vec![
        ("GITFLOW_DIR", gitflow_dir),
        ("GIT_CURRENT_REPO_DIR", repo_dir),
        ("DOT_GIT_DIR", ctx.git_dir().to_string_lossy().to_string()),
        ("HOOKS_DIR", hooks_dir.to_string_lossy().to_string()),
        ("MASTER_BRANCH", config.main_branch.clone()),
        ("DEVELOP_BRANCH", config.develop_branch.clone()),
        ("ORIGIN", ctx.remote_name()),
    ]
}

/// Execute a `pre-flow-*` hook; non-zero exit status aborts the operation.
pub fn run_pre_hook(
    ctx: &RepoContext,
    config: &GitFlowConfig,
    name: &str,
    args: &[&str],
) -> Result<(), AppError> {
    if is_dry_run() {
        eprintln!("[dry-run] hook {} {}", name, args.join(" "));
        return Ok(());
    }

    let hooks_dir = resolve_hooks_dir(ctx);
    let hook_path = hooks_dir.join(name);

    if !is_executable(&hook_path) {
        return Ok(());
    }

    tracing::info!("Running hook: {}", name);
    let envs = build_hook_env(ctx, config, &hooks_dir);
    let status = build_hook_command(&hook_path, args)
        .current_dir(hook_working_dir(ctx))
        .envs(envs)
        .status()
        .map_err(AppError::IoError)?;

    if !status.success() {
        return Err(AppError::Config(format!(
            "Hook '{}' failed with exit code {}",
            name,
            status.code().unwrap_or(-1)
        )));
    }
    Ok(())
}

/// Execute a `post-flow-*` hook; exit status is logged but ignored (matches `gitflow-avh`).
pub fn run_post_hook(ctx: &RepoContext, config: &GitFlowConfig, name: &str, args: &[&str]) {
    if is_dry_run() {
        eprintln!("[dry-run] hook {} {}", name, args.join(" "));
        return;
    }

    let hooks_dir = resolve_hooks_dir(ctx);
    let hook_path = hooks_dir.join(name);

    if !is_executable(&hook_path) {
        return;
    }

    tracing::info!("Running hook: {}", name);
    let envs = build_hook_env(ctx, config, &hooks_dir);
    match build_hook_command(&hook_path, args)
        .current_dir(hook_working_dir(ctx))
        .envs(envs)
        .status()
    {
        Ok(status) if !status.success() => {
            tracing::warn!(
                "Post-hook '{}' exited with code {} (ignored)",
                name,
                status.code().unwrap_or(-1)
            );
        }
        Err(err) => {
            tracing::warn!("Failed to run post-hook '{}': {} (ignored)", name, err);
        }
        Ok(_) => {}
    }
}

/// Execute a `filter-flow-*` hook that transforms `args[0]` via stdout.
/// Returns `args[0]` unchanged if missing, non-executable, or in `--dry-run` mode.
/// Exit code `127` aborts with the filter's stdout message (matches `gitflow-avh`).
pub fn run_filter_hook(
    ctx: &RepoContext,
    config: &GitFlowConfig,
    name: &str,
    args: &[&str],
) -> Result<String, AppError> {
    let default_val = args.first().copied().unwrap_or_default().to_string();

    if is_dry_run() {
        eprintln!("[dry-run] filter {} {}", name, args.join(" "));
        return Ok(default_val);
    }

    let hooks_dir = resolve_hooks_dir(ctx);
    let hook_path = hooks_dir.join(name);

    if !is_executable(&hook_path) {
        return Ok(default_val);
    }

    tracing::info!("Running filter: {}", name);
    let envs = build_hook_env(ctx, config, &hooks_dir);
    let output = build_hook_command(&hook_path, args)
        .current_dir(hook_working_dir(ctx))
        .envs(envs)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .output()
        .map_err(AppError::IoError)?;

    let stdout = String::from_utf8_lossy(&output.stdout)
        .trim_end_matches(['\r', '\n'])
        .to_string();

    if !output.status.success() {
        let code = output.status.code().unwrap_or(-1);
        if code == 127 && !stdout.is_empty() {
            return Err(AppError::Config(stdout));
        }
        return Err(AppError::Config(format!(
            "Filter '{}' failed with exit code {}",
            name, code
        )));
    }

    Ok(stdout)
}
