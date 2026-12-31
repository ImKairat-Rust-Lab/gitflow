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

use crate::cli::Cli;
use crate::error::AppError;
use crate::git;
use clap::CommandFactory;
use clap_complete::{Shell, generate};
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use tracing::warn;

fn resolve_home_dir() -> Result<PathBuf, AppError> {
    env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .ok_or_else(|| AppError::Config("Neither HOME nor USERPROFILE env var is set".into()))
}

pub fn run_install() -> Result<(), AppError> {
    println!("📦 Starting gitflow installation...");

    let home = resolve_home_dir()?;

    // 1. Install binary
    install_binary(&home)?;

    // 2. Setup completions
    let source_cmd = setup_completions(&home)?;

    println!("\n🚀 Installation complete! Please restart your terminal or run:");
    if let Some(cmd) = source_cmd {
        println!("   {}", cmd);
    } else {
        println!("   # (restart your shell or source your specific config)");
    }
    Ok(())
}

fn same_canonical_file(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => false,
    }
}

fn install_binary(home: &Path) -> Result<(), AppError> {
    let target_dir = home.join(".local").join("bin");
    let bin_filename = if cfg!(windows) {
        "gitflow.exe"
    } else {
        "gitflow"
    };
    let current_exe = env::current_exe().map_err(AppError::IoError)?;
    let target_path = target_dir.join(bin_filename);

    if git::is_dry_run() {
        eprintln!(
            "[dry-run] install {} -> {}",
            current_exe.display(),
            target_path.display()
        );
        return Ok(());
    }

    if !target_dir.exists() {
        println!("📁 Creating directory: {}", target_dir.display());
        fs::create_dir_all(&target_dir).map_err(AppError::IoError)?;
    }

    if same_canonical_file(&current_exe, &target_path) {
        println!(
            "ℹ️  Binary is already running from target location: {}",
            target_path.display()
        );
        return Ok(());
    }

    println!("📄 Copying binary to: {}", target_path.display());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let staging_path = target_dir.join(".gitflow.install.tmp");
        fs::copy(&current_exe, &staging_path).map_err(AppError::IoError)?;
        let mut perms = fs::metadata(&staging_path)
            .map_err(AppError::IoError)?
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&staging_path, perms).map_err(AppError::IoError)?;
        fs::rename(&staging_path, &target_path).map_err(AppError::IoError)?;
        println!("🔧 Set executable permissions on binary");
    }

    #[cfg(not(unix))]
    {
        fs::copy(&current_exe, &target_path).map_err(AppError::IoError)?;
    }

    println!("✅ Binary installed successfully");
    println!("💡 Make sure {} is in your PATH.", target_dir.display());

    Ok(())
}

fn detect_shell() -> Option<Shell> {
    let shell_path = env::var("SHELL").unwrap_or_default().to_ascii_lowercase();
    if shell_path.contains("zsh") {
        Some(Shell::Zsh)
    } else if shell_path.contains("fish") {
        Some(Shell::Fish)
    } else if shell_path.contains("bash") {
        Some(Shell::Bash)
    } else if shell_path.contains("pwsh")
        || shell_path.contains("powershell")
        || (cfg!(windows) && env::var_os("PSModulePath").is_some())
    {
        Some(Shell::PowerShell)
    } else {
        None
    }
}

fn setup_completions(home: &Path) -> Result<Option<String>, AppError> {
    let Some(shell) = detect_shell() else {
        let shell_path = env::var("SHELL").unwrap_or_default();
        warn!(
            "Unsupported shell for automatic completion setup: {}",
            shell_path
        );
        return Ok(None);
    };

    let mut cmd = Cli::command();
    let bin_name = "gitflow";

    match shell {
        Shell::Bash => {
            let bash_config = home.join(".bashrc");
            let completion_dir = home.join(".local").join("share").join("gitflow");
            let completion_file = completion_dir.join("completion.bash");

            if git::is_dry_run() {
                eprintln!(
                    "[dry-run] generate Bash completions -> {}",
                    completion_file.display()
                );
                return Ok(Some(format!("source \"{}\"", bash_config.display())));
            }

            if !completion_dir.exists() {
                println!(
                    "📁 Creating completions directory: {}",
                    completion_dir.display()
                );
                fs::create_dir_all(&completion_dir).map_err(AppError::IoError)?;
            }

            println!(
                "📄 Generating Bash completions to: {}",
                completion_file.display()
            );
            let mut file = fs::File::create(&completion_file).map_err(AppError::IoError)?;
            generate(Shell::Bash, &mut cmd, bin_name, &mut file);

            append_to_config(&bash_config, &completion_file)?;
            println!(
                "✅ Bash completions installed and added to {}",
                bash_config.display()
            );
            Ok(Some(format!("source \"{}\"", bash_config.display())))
        }
        Shell::Zsh => {
            let zsh_config = home.join(".zshrc");
            let completion_dir = home.join(".local").join("share").join("gitflow");
            let completion_file = completion_dir.join("completion.zsh");

            if git::is_dry_run() {
                eprintln!(
                    "[dry-run] generate Zsh completions -> {}",
                    completion_file.display()
                );
                return Ok(Some(format!("source \"{}\"", zsh_config.display())));
            }

            if !completion_dir.exists() {
                println!(
                    "📁 Creating completions directory: {}",
                    completion_dir.display()
                );
                fs::create_dir_all(&completion_dir).map_err(AppError::IoError)?;
            }

            println!(
                "📄 Generating Zsh completions to: {}",
                completion_file.display()
            );
            let mut file = fs::File::create(&completion_file).map_err(AppError::IoError)?;
            generate(Shell::Zsh, &mut cmd, bin_name, &mut file);

            append_to_config(&zsh_config, &completion_file)?;
            println!(
                "✅ Zsh completions installed and added to {}",
                zsh_config.display()
            );
            Ok(Some(format!("source \"{}\"", zsh_config.display())))
        }
        Shell::Fish => {
            let fish_config_dir = home.join(".config").join("fish").join("completions");
            let completion_file = fish_config_dir.join("gitflow.fish");

            if git::is_dry_run() {
                eprintln!(
                    "[dry-run] generate Fish completions -> {}",
                    completion_file.display()
                );
                return Ok(None);
            }

            if !fish_config_dir.exists() {
                println!(
                    "📁 Creating Fish completions directory: {}",
                    fish_config_dir.display()
                );
                fs::create_dir_all(&fish_config_dir).map_err(AppError::IoError)?;
            }

            println!(
                "📄 Generating Fish completions to: {}",
                completion_file.display()
            );
            let mut file = fs::File::create(&completion_file).map_err(AppError::IoError)?;
            generate(Shell::Fish, &mut cmd, bin_name, &mut file);
            println!("✅ Fish completions installed");
            Ok(None)
        }
        Shell::PowerShell => {
            let completion_dir = home.join(".local").join("share").join("gitflow");
            let completion_file = completion_dir.join("completion.ps1");

            if git::is_dry_run() {
                eprintln!(
                    "[dry-run] generate PowerShell completions -> {}",
                    completion_file.display()
                );
                return Ok(Some(format!(". \"{}\"", completion_file.display())));
            }

            if !completion_dir.exists() {
                println!(
                    "📁 Creating completions directory: {}",
                    completion_dir.display()
                );
                fs::create_dir_all(&completion_dir).map_err(AppError::IoError)?;
            }

            println!(
                "📄 Generating PowerShell completions to: {}",
                completion_file.display()
            );
            let mut file = fs::File::create(&completion_file).map_err(AppError::IoError)?;
            generate(Shell::PowerShell, &mut cmd, bin_name, &mut file);
            println!(
                "✅ PowerShell completions generated (add `. \"{}\"` to your $PROFILE)",
                completion_file.display()
            );
            Ok(Some(format!(". \"{}\"", completion_file.display())))
        }
        _ => Ok(None),
    }
}

fn append_to_config(config_path: &Path, completion_file: &Path) -> Result<(), AppError> {
    if !config_path.exists() {
        println!(
            "⚠️  Config file {} not found, skipping.",
            config_path.display()
        );
        return Ok(());
    }

    let quoted_line = format!("source \"{}\"", completion_file.display());
    let unquoted_line = format!("source {}", completion_file.display());
    let content = fs::read_to_string(config_path).map_err(AppError::IoError)?;
    if content.contains(&quoted_line) || content.contains(&unquoted_line) {
        println!(
            "ℹ️  Completions already configured in {}",
            config_path.display()
        );
        return Ok(());
    }

    println!(
        "✍️  Appending completion config to {}",
        config_path.display()
    );
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(config_path)
        .map_err(AppError::IoError)?;

    writeln!(
        file,
        "\n# gitflow auto-generated completion\n{}",
        quoted_line
    )
    .map_err(AppError::IoError)?;
    Ok(())
}
