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

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::process::Command as StdCommand;
use tempfile::tempdir;

fn setup_repo(dir: &std::path::Path) {
    StdCommand::new("git")
        .arg("init")
        .arg("-b")
        .arg("main")
        .current_dir(dir)
        .output()
        .expect("Failed to init repo");

    StdCommand::new("git")
        .args(&["config", "user.email", "test@example.com"])
        .current_dir(dir)
        .output()
        .expect("Failed to set email");

    StdCommand::new("git")
        .args(&["config", "user.name", "Test User"])
        .current_dir(dir)
        .output()
        .expect("Failed to set name");

    // Create an initial commit on main
    fs::write(dir.join("README.md"), "test").expect("Failed to write file");
    StdCommand::new("git")
        .args(&["add", "."])
        .current_dir(dir)
        .output()
        .expect("Failed to add");
    StdCommand::new("git")
        .args(&["commit", "-m", "Initial commit"])
        .current_dir(dir)
        .output()
        .expect("Failed to commit");
}

fn get_current_branch(dir: &std::path::Path) -> String {
    let output = StdCommand::new("git")
        .args(&["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(dir)
        .output()
        .expect("Failed to get branch");
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn branch_exists(dir: &std::path::Path, branch: &str) -> bool {
    let output = StdCommand::new("git")
        .args(&["branch", "--list", branch])
        .current_dir(dir)
        .output()
        .expect("Failed to list branches");
    !String::from_utf8_lossy(&output.stdout).trim().is_empty()
}

fn tag_exists(dir: &std::path::Path, tag: &str) -> bool {
    let output = StdCommand::new("git")
        .args(&["tag", "-l", tag])
        .current_dir(dir)
        .output()
        .expect("Failed to list tags");
    !String::from_utf8_lossy(&output.stdout).trim().is_empty()
}

#[test]
fn test_init_default() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    let mut cmd = Command::cargo_bin("gitflow").unwrap();
    cmd.current_dir(dir.path())
        .arg("init")
        .arg("-d")
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(branch_exists(dir.path(), "main"));
    assert!(branch_exists(dir.path(), "develop"));
}

#[test]
fn test_feature_workflow() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    // Init
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["init", "-d"])
        .assert()
        .success();

    // Feature Start
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["feature", "start", "my-feature"])
        .assert()
        .success();
    assert_eq!(get_current_branch(dir.path()), "feature/my-feature");

    // Add some changes
    fs::write(dir.path().join("feature.txt"), "feat").unwrap();
    StdCommand::new("git")
        .args(&["add", "."])
        .current_dir(dir.path())
        .output()
        .unwrap();
    StdCommand::new("git")
        .args(&["commit", "-m", "feat commit"])
        .current_dir(dir.path())
        .output()
        .unwrap();

    // Feature Finish
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["feature", "finish", "my-feature"])
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(!branch_exists(dir.path(), "feature/my-feature"));
}

#[test]
fn test_release_workflow() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["init", "-d"])
        .assert()
        .success();

    // Release Start
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["release", "start", "1.1.0"])
        .assert()
        .success();
    assert_eq!(get_current_branch(dir.path()), "release/1.1.0");

    // Release Finish
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["release", "finish", "1.1.0"])
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(tag_exists(dir.path(), "v1.1.0"));
    assert!(!branch_exists(dir.path(), "release/1.1.0"));
}

#[test]
fn test_hotfix_workflow() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["init", "-d"])
        .assert()
        .success();

    // Go back to main for a moment to simulate being on develop
    StdCommand::new("git")
        .args(&["checkout", "develop"])
        .current_dir(dir.path())
        .output()
        .unwrap();

    // Hotfix Start
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["hotfix", "start", "1.1.1"])
        .assert()
        .success();
    assert_eq!(get_current_branch(dir.path()), "hotfix/1.1.1");

    // Hotfix Finish
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["hotfix", "finish", "1.1.1"])
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(tag_exists(dir.path(), "v1.1.1"));
}

#[test]
fn test_bugfix_workflow() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["init", "-d"])
        .assert()
        .success();

    // Bugfix Start
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["bugfix", "start", "fix-me"])
        .assert()
        .success();
    assert_eq!(get_current_branch(dir.path()), "bugfix/fix-me");

    // Bugfix Finish
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["bugfix", "finish", "fix-me"])
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
}

#[test]
fn test_support_workflow() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["init", "-d"])
        .assert()
        .success();

    // Support Start (requires base)
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["support", "start", "old-version", "main"])
        .assert()
        .success();
    assert_eq!(get_current_branch(dir.path()), "support/old-version");
}

#[test]
fn test_init_no_git_repo() {
    let dir = tempdir().expect("Failed to create temp dir");
    // Don't setup_repo here

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .env("GIT_AUTHOR_NAME", "Gitflow")
        .env("GIT_AUTHOR_EMAIL", "gitflow@localhost")
        .env("GIT_COMMITTER_NAME", "Gitflow")
        .env("GIT_COMMITTER_EMAIL", "gitflow@localhost")
        .arg("init")
        .arg("-d")
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(branch_exists(dir.path(), "main"));
    assert!(branch_exists(dir.path(), "develop"));
}

#[test]
fn test_version_command() {
    let mut cmd = Command::cargo_bin("gitflow").unwrap();
    cmd.arg("version")
        .assert()
        .success()
        .stdout(predicate::str::contains("Oxidized AVH Edition"));
}

#[test]
fn test_config_command() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["init", "-d"])
        .assert()
        .success();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["config", "list"])
        .assert()
        .success()
        .stdout(
            predicate::str::contains("gitflow.branch.master")
                .or(predicate::str::contains("gitflow.branch.main")),
        );
}

#[test]
fn test_feature_extended_actions() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    // Init
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["init", "-d"])
        .assert()
        .success();

    // Feature Start
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["feature", "start", "extended-feat"])
        .assert()
        .success();

    // Checkout develop
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["feature", "checkout", "extended-feat"])
        .assert()
        .success();
}

#[test]
fn test_init_rename_master_to_main() {
    let dir = tempdir().expect("Failed to create temp dir");

    // Setup repo manually with 'master' branch
    StdCommand::new("git")
        .args(&["init", "-b", "master"])
        .current_dir(dir.path())
        .output()
        .expect("Failed to init repo");

    StdCommand::new("git")
        .args(&["config", "user.email", "test@example.com"])
        .current_dir(dir.path())
        .output()
        .expect("Failed to set email");

    StdCommand::new("git")
        .args(&["config", "user.name", "Test User"])
        .current_dir(dir.path())
        .output()
        .expect("Failed to set name");

    std::fs::write(dir.path().join("README.md"), "test").unwrap();
    StdCommand::new("git")
        .args(&["add", "."])
        .current_dir(dir.path())
        .output()
        .unwrap();
    StdCommand::new("git")
        .args(&["commit", "-m", "Initial commit"])
        .current_dir(dir.path())
        .output()
        .unwrap();

    // Now initialize gitflow with '-d' (default uses 'main')
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .arg("init")
        .arg("-d")
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(branch_exists(dir.path(), "main"));
    assert!(!branch_exists(dir.path(), "master"));
    assert!(branch_exists(dir.path(), "develop"));
}
#[test]
fn test_custom_remote_name() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    // Init
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["init", "-d"])
        .assert()
        .success();

    // Set custom remote
    StdCommand::new("git")
        .args(&["config", "gitflow.origin", "upstream"])
        .current_dir(dir.path())
        .output()
        .unwrap();

    // Start feature
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["feature", "start", "remote-feat"])
        .assert()
        .success();

    // Publish feature (it should try to push to 'upstream' and fail because upstream is not a real remote, but the output should mention 'upstream')
    let output = Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(&["feature", "publish", "remote-feat"])
        .output()
        .expect("Failed to execute command");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("upstream"),
        "Should use custom remote 'upstream'"
    );
}

fn commit_file(dir: &std::path::Path, filename: &str, content: &str, msg: &str) {
    fs::write(dir.join(filename), content).expect("Failed to write file");
    StdCommand::new("git")
        .args(["add", filename])
        .current_dir(dir)
        .output()
        .expect("Failed to add file");
    StdCommand::new("git")
        .args(["commit", "-m", msg])
        .current_dir(dir)
        .output()
        .expect("Failed to commit file");
}

#[test]
fn test_dry_run_makes_no_changes() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    // Dry-run feature start should not create branch or switch HEAD
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["--dry-run", "feature", "start", "ghost-feat"])
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(!branch_exists(dir.path(), "feature/ghost-feat"));

    // Create a real feature and test dry-run finish
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "real-feat"])
        .assert()
        .success();
    commit_file(dir.path(), "a.txt", "hello", "add a");

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["--dry-run", "feature", "finish", "real-feat"])
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "feature/real-feat");
    assert!(branch_exists(dir.path(), "feature/real-feat"));
}

#[test]
fn test_completions_command() {
    Command::cargo_bin("gitflow")
        .unwrap()
        .args(["completions", "bash"])
        .assert()
        .success()
        .stdout(predicate::str::contains("gitflow"));

    Command::cargo_bin("gitflow")
        .unwrap()
        .args(["completions", "zsh"])
        .assert()
        .success()
        .stdout(predicate::str::contains("#compdef gitflow"));
}

#[test]
fn test_auto_finish_with_flags() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    // Feature + auto finish with --keep
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "auto-feat"])
        .assert()
        .success();
    commit_file(dir.path(), "auto.txt", "data", "auto commit");

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["finish", "-k"])
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(branch_exists(dir.path(), "feature/auto-feat"));

    // Release + auto finish with --notag
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "start", "2.0.0"])
        .assert()
        .success();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["finish", "-n"])
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(!tag_exists(dir.path(), "v2.0.0"));
    assert!(!branch_exists(dir.path(), "release/2.0.0"));
}

#[test]
fn test_feature_finish_rebase_squash_and_optional_name() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    // Test --rebase with optional name (auto-detect current branch)
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "rebase-feat"])
        .assert()
        .success();
    commit_file(dir.path(), "feat_rebase.txt", "1", "rebase feat commit");

    // Advance develop so rebase actually replays commits
    StdCommand::new("git")
        .args(["checkout", "develop"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    commit_file(dir.path(), "dev_file.txt", "2", "develop commit");

    StdCommand::new("git")
        .args(["checkout", "feature/rebase-feat"])
        .current_dir(dir.path())
        .output()
        .unwrap();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "finish", "--rebase"])
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(!branch_exists(dir.path(), "feature/rebase-feat"));
    assert!(dir.path().join("feat_rebase.txt").exists());
    assert!(dir.path().join("dev_file.txt").exists());

    // Test --squash on bugfix with optional name
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["bugfix", "start", "squash-fix"])
        .assert()
        .success();
    commit_file(dir.path(), "fix1.txt", "a", "fix part 1");
    commit_file(dir.path(), "fix2.txt", "b", "fix part 2");

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["bugfix", "finish", "--squash", "-D"])
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(!branch_exists(dir.path(), "bugfix/squash-fix"));
    assert!(dir.path().join("fix1.txt").exists());
    assert!(dir.path().join("fix2.txt").exists());
}

#[test]
fn test_release_finish_options() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "start", "3.0.0"])
        .assert()
        .success();
    commit_file(dir.path(), "rel.txt", "3.0.0", "prepare 3.0.0");

    let msg_file = dir.path().join("tag_msg.txt");
    fs::write(&msg_file, "Custom release message from file\n").unwrap();
    // Keep working tree clean by placing message file in a separate temp dir
    let msg_dir = tempdir().expect("Failed to create temp dir");
    let external_msg_file = msg_dir.path().join("tag_msg.txt");
    fs::write(&external_msg_file, "Custom release message from file\n").unwrap();
    fs::remove_file(&msg_file).unwrap();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args([
            "release",
            "finish",
            "--nobackmerge",
            "-T",
            "custom-3.0.0",
            "-f",
            external_msg_file.to_str().unwrap(),
            "3.0.0",
        ])
        .assert()
        .success();

    // With --nobackmerge, HEAD remains on main and develop does not have rel.txt
    assert_eq!(get_current_branch(dir.path()), "main");
    assert!(tag_exists(dir.path(), "custom-3.0.0"));
    assert!(!branch_exists(dir.path(), "release/3.0.0"));
}

#[test]
fn test_init_already_initialized_and_force() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    // Customize feature prefix
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["config", "set", "--local", "prefix.feature", "feat/"])
        .assert()
        .success();

    // Running init -d without -f should exit cleanly without overwriting
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    let output = StdCommand::new("git")
        .args(["config", "--get", "gitflow.prefix.feature"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "feat/");

    // Running init -d -f should reinitialize
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d", "-f"])
        .assert()
        .success();
}

#[test]
fn test_config_set_unset_and_base_recorded() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    // Start feature and check gitflow.branch.<name>.base is recorded
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "base-check"])
        .assert()
        .success();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["config", "base", "--get", "feature/base-check"])
        .assert()
        .success()
        .stdout(predicate::str::contains("develop"));

    // Test config set and unset
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["config", "set", "--local", "origin", "upstream"])
        .assert()
        .success();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["config", "unset", "--local", "origin"])
        .assert()
        .success();

    let output = StdCommand::new("git")
        .args(["config", "--get", "gitflow.origin"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(!output.status.success());
}

#[test]
fn test_list_remote_and_verbose() {
    let bare_dir = tempdir().expect("Failed to create bare temp dir");
    StdCommand::new("git")
        .args(["init", "--bare"])
        .current_dir(bare_dir.path())
        .output()
        .unwrap();

    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());
    StdCommand::new("git")
        .args(["remote", "add", "origin", bare_dir.path().to_str().unwrap()])
        .current_dir(dir.path())
        .output()
        .unwrap();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "remote-visible"])
        .assert()
        .success();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "publish", "remote-visible"])
        .assert()
        .success();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "list", "-r"])
        .assert()
        .success()
        .stdout(predicate::str::contains("remote-visible"));

    // Test release list -v shows commit summary
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "start", "1.5.0"])
        .assert()
        .success();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "list", "-v"])
        .assert()
        .success()
        .stdout(predicate::str::contains("1.5.0").and(predicate::str::contains("Initial commit")));
}

#[cfg(unix)]
#[test]
fn test_hooks_execution_and_custom_hooks_path() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    let custom_hooks = dir.path().join("my-hooks");
    fs::create_dir_all(&custom_hooks).unwrap();
    let marker = dir.path().join("hook_ran.txt");
    let hook_script = custom_hooks.join("post-flow-feature-start");
    fs::write(
        &hook_script,
        format!("#!/bin/sh\necho \"$1\" > \"{}\"\n", marker.display()),
    )
    .unwrap();
    let mut perms = fs::metadata(&hook_script).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&hook_script, perms).unwrap();

    StdCommand::new("git")
        .args(["config", "--local", "core.hooksPath", "my-hooks"])
        .current_dir(dir.path())
        .output()
        .unwrap();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "hooked-feat"])
        .assert()
        .success();

    assert!(marker.exists());
    assert_eq!(fs::read_to_string(&marker).unwrap().trim(), "hooked-feat");
}

#[test]
fn test_dirty_working_tree_and_uninitialized_errors() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    // Uninitialized repo should fail cleanly
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "fail-feat"])
        .assert()
        .failure();

    // Initialize and create dirty working tree
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "dirty-feat"])
        .assert()
        .success();

    fs::write(dir.path().join("untracked.txt"), "dirty").unwrap();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "finish", "dirty-feat"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Working tree is not clean"));
}
