# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0-beta.6] - 2026-12-31

### Added
- Shared `topic` module consolidating `feature` and `bugfix` command logic.
- Optional version auto-detection in `release finish` and `hotfix finish`.
- `release rename`, `co` alias in `release`/`hotfix`, `list -r` in `release`/`hotfix`, and `pull`/`track` hooks in `release`/`hotfix`.
- Windows support in `hooks.rs`, `install.rs` (PowerShell completions, `USERPROFILE`, `.exe`), CI matrix (`ubuntu`, `macos`, `windows`), and release workflow (`x86_64-pc-windows-msvc`).
- `rust-version = "1.85"` in `Cargo.toml` and `git` runtime dependency in `PKGBUILD`/`.SRCINFO`.

### Changed
- Routed `tracing` logs to `stderr` without timestamps/targets so `stdout` remains clean for scripts and pipes.
- Removed unused `vendored-openssl` feature from `git2` dependency.
- Added `run_git_readonly` so `--dry-run` no longer breaks read-only `config list` or `init` checks.

### Fixed
- `hotfix finish` now applies `filter-flow-hotfix-finish-version`.
- `feature`/`bugfix finish` now rejects conflicting `rebase` + `squash` combinations coming from `git config`.
- Stale `.git/.gitflow/MERGE_BASE` markers are automatically cleared if a previous merge was aborted (`git merge --abort`).
- `gitflow.branch.<name>.base` entries are cleaned up when branches are deleted in `finish` and `delete`.
- Hooks now always execute with the repository root as working directory; interactive `init` uses relative `.git/hooks` by default.
- `list` commands use `strip_prefix` instead of `trim_start_matches`; `support rebase` falls back to `main` instead of `develop`.
- `gitflow install` now supports `--dry-run`, quotes completion paths, and avoids copying the running binary over itself.

## [1.0.0-beta.5] - 2026-12-31

### Added
- Global `--showcommands` flag to print each executed git command.
- Top-level `gitflow publish`, `gitflow delete`, and `gitflow rebase` with automatic branch type detection.
- `rename` subcommand and `co` alias for `checkout` in `feature` and `bugfix`.
- `--no-*` counterparts for all boolean flags, with defaults read from `gitflow.<type>.<command>.<flag>` git config (CLI > config > default).
- `--squash-info`, `--ff`/`--no-ff`, `--keepremote`, `--keeplocal`, and `--preserve-merges` in `finish` commands.
- `release finish`: `--pushproduction`, `--pushdevelop`, `--pushtag`, `--nodevelopmerge`, `--ff-master`, `-e`/`--edit`.
- `release branch` to release an arbitrary branch directly into main with a tag.
- `--local`/`--global`/`--system`/`--file` scope flags in `init` and `config`.
- Support for `gitflow.allowdirty`, `gitflow.multi-hotfix`, and `rebase.autostash`.
- Resuming `feature`/`bugfix finish` after resolving merge conflicts.
- Additional `pre-flow-*`/`post-flow-*` hooks (`track`, `pull`, `delete`, `release branch`).

## [1.0.0-beta.4] - 2026-12-31

### Added
- Global `--dry-run` flag to preview git commands and hooks without modifying the repository.
- `gitflow completions <shell>` subcommand for Bash, Zsh, Fish, PowerShell, and Elvish.
- Flag forwarding in `gitflow finish` (`-F`, `-k`, `-r`, `-S`, `-D`, `-p`, `-b`, `-s`, `-m`, `-n`, `-T`, `-f`).
- Optional branch name auto-detection in `feature finish` and `bugfix finish`.
- `-p`/`--push` in `feature finish` and `bugfix finish`, `-S`/`--squash` and `-D`/`--force-delete` in `bugfix finish`, `-r`/`--rebase` in `pull`.
- `diff`, `pull`, `checkout` subcommands and `-b`/`--nobackmerge`, `-D`/`--force-delete`, `-T`/`--tagname`, `-f`/`--messagefile` flags in `release` and `hotfix`.
- `gitflow config unset` and `--local`/`--global` scope flags for `config set`/`unset`.
- Automatic recording of `gitflow.branch.<name>.base` on `start` for all branch types.
- Verbose commit summary output for `release list -v`, `hotfix list -v`, and `support list -v`.
- `pre-flow-*-publish` / `post-flow-*-publish` hooks for `bugfix`, `release`, and `hotfix`.
- GitHub Actions release workflow (`.github/workflows/release.yml`).

### Fixed
- `feature finish --rebase` and `bugfix finish --rebase` now rebase the feature/bugfix branch onto `develop` before merging.
- `feature list -r` and `bugfix list -r` now list remote branches properly.
- `init` now respects `-f`/`--force` when already initialized and allows an empty `versiontag` interactively.
- Hook discovery now respects `core.hooksPath` and works in Git worktrees and submodules.
- Removed unused dependencies from `Cargo.toml` and moved `[profile.release]` into `Cargo.toml`.

## [1.0.0-beta.3] - 2026-06-10

### Fixed
- Fixed critical bug where `git rebase -p` was used instead of `--rebase-merges` (which breaks on Git >= 2.34).
- Fixed issue where `merge` and `tag` messages could not be edited interactively.
- Made remote names dynamic by reading `gitflow.origin` instead of hardcoding `origin`.

## [1.0.0-beta.2] - 2026-06-10

### Added
- **Full Parity with gitflow-avh**: 
  - `gitflow version`: Outputs the current version.
  - `gitflow log`: Displays logs matching AVH functionality.
  - `gitflow config`: View, set, and list gitflow configurations natively.
- **Feature Branches**: Added `track`, `publish`, `diff`, `rebase`, `checkout` commands.
- **Bugfix Branches**: Added `publish`, `track`, `diff`, `rebase`, `checkout`, `pull`, `delete`, and `list` commands.
- **Hotfix Branches**: Added `publish`, `track`, `delete`, `list`, and `rebase` commands.
- **Release Branches**: Added `track`, `list`, and `rebase` commands.
- **Support Branches**: Added `list` command.
- Native Git command passthrough to execute pagers and interactive rebases smoothly.
- Comprehensive GitHub Actions CI/CD Pipeline.

### Changed
- Refactored `run_git` usages for long-running processes (like `diff` and `log`) to bind directly to terminal output streams.

### Fixed
- Addressed multiple linter warnings from `cargo clippy`.
