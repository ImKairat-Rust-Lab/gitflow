# Gitflow Rust

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![CI](https://github.com/ImKairat-Rust-Lab/gitflow/actions/workflows/ci.yml/badge.svg)](https://github.com/ImKairat-Rust-Lab/gitflow/actions/workflows/ci.yml)
[![Version](https://img.shields.io/github/v/tag/ImKairat-Rust-Lab/gitflow?color=blue&label=version)](https://github.com/ImKairat-Rust-Lab/gitflow/releases)


**Gitflow Rust** is a high-performance, type-safe implementation of the Gitflow AVH branching model, rewritten from the ground up in Rust. It provides a robust CLI interface to manage your development workflow with speed and reliability.

> **Note:** This project is heavily inspired by and aims to provide full feature parity with [petervanderdoes/gitflow-avh](https://github.com/petervanderdoes/gitflow-avh).

## Key Features

- **Zero-Cost Abstractions:** Leverages Rust's performance to provide a near-instant CLI experience.
- **Type-Safe CLI:** Built with `clap` for rigorous argument validation and clear error messaging.
- **Native Shell Completions:** Built-in generation for Bash, Zsh, Fish, and PowerShell to speed up your daily workflow.
- **Safety First:** Prevents logical errors (like simultaneous rebase and squash) at the parsing stage.

---

## Installation

Ensure you have the [Rust toolchain](https://www.rust-lang.org/tools/install) installed.

### Building from Source

```bash
git clone https://github.com/ImKairat-Rust-Lab/gitflow.git
cd gitflow
cargo build --release
```

The compiled binary will be located at `target/release/gitflow`.

### Making it Global

**Option 1: Using Cargo (Recommended)**

Automatically builds and moves the binary to your Cargo bin path:

```bash
cargo install --path .
```

**Option 2: Arch Linux (using `makepkg`)**

If you are on Arch Linux, you can build and install it natively using the provided `PKGBUILD`:

```bash
makepkg -si
```

**Option 3: Manual Move (Linux/macOS)**

```bash
sudo cp target/release/gitflow /usr/local/bin/
```

---

## Usage

### Initialization

Set up your repository with the Gitflow structure:

```bash
gitflow init
```

### Feature & Bugfix Management

```bash
# Start a new feature branch from develop
gitflow feature start my-awesome-feature

# Finish the feature (merge into develop and delete the branch; name is optional on current branch)
gitflow feature finish my-awesome-feature

# Rebase or squash on finish, or preview with --dry-run
gitflow --dry-run feature finish --rebase
gitflow bugfix start login-crash
gitflow bugfix finish --squash
```

### Release, Hotfix & Support Management

```bash
# Start and finish a release (merges into main and develop, creates tag)
gitflow release start 1.0.0
gitflow release finish 1.0.0

# Start and finish a hotfix
gitflow hotfix start 1.0.1
gitflow hotfix finish 1.0.1 --push

# Start a support branch from a specific tag or commit
gitflow support start 1.x v1.0.0

# Auto-detect and finish the current branch
gitflow finish
```

### Configuration, Logs & Utilities

```bash
# View, set, or unset gitflow settings stored in .git/config
gitflow config list
gitflow config set origin upstream
gitflow config unset origin

# View commits deviating from the branch's base
gitflow log

# Install binary to ~/.local/bin and configure shell completions (Linux/macOS/Windows)
gitflow install
```

### Shell Completions

**Bash (`~/.bashrc`):**
```bash
source <(gitflow completions bash)
```

**Zsh (`~/.zshrc`):**
```bash
source <(gitflow completions zsh)
```

**Fish:**
```bash
gitflow completions fish > ~/.config/fish/completions/gitflow.fish
```

---

## Architecture

- `src/cli.rs` — All `clap` structures, enums, and top-level command routing.
- `src/commands/*.rs` — Implements the `Execute` trait, housing the logic for each subcommand (`feature`, `release`, etc.).
- `src/git/` — Core wrappers around native Git commands and hooks execution.
- `src/main.rs` — Entry point that orchestrates parsing and execution.

---

## Roadmap

- [x] Full CLI argument parsing and validation.
- [x] Shell completion generation (`gitflow completions` and `gitflow install`).
- [x] Integration with `git2-rs` for native Git operations.
- [x] Git configuration management (`gitflow config`, stored in `.git/config`).
- [x] GPG signing for release/hotfix tags and `--dry-run` mode.

---

## Contributing

1. Fork the repository.
2. Create your feature branch (`git checkout -b feature/amazing-feature`).
3. Commit your changes (`git commit -m 'feat: add some amazing feature'`).
4. Push to the branch (`git push origin feature/amazing-feature`).
5. Open a Pull Request.

---

## License

Distributed under the GPLv3 License. See [LICENSE](LICENSE) for more information.
