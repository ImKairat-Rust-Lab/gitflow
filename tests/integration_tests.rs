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
    assert!(tag_exists(dir.path(), "1.1.0"));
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
    assert!(tag_exists(dir.path(), "1.1.1"));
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
    assert!(!tag_exists(dir.path(), "2.0.0"));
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
            "--nodevelopmerge",
            "-T",
            "custom-3.0.0",
            "-f",
            external_msg_file.to_str().unwrap(),
            "3.0.0",
        ])
        .assert()
        .success();

    // With --nodevelopmerge, HEAD remains on main and develop does not have rel.txt
    assert_eq!(get_current_branch(dir.path()), "main");
    assert!(tag_exists(dir.path(), "custom-3.0.0"));
    assert!(!branch_exists(dir.path(), "release/3.0.0"));
    assert!(dir.path().join("rel.txt").exists());
    let dev_has_rel = StdCommand::new("git")
        .args(["cat-file", "-e", "develop:rel.txt"])
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert!(!dev_has_rel.success());
}

#[test]
fn test_release_backmerge_avh_semantics() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    // Default versiontag prefix should be empty string (gitflow-avh default)
    let vtag = StdCommand::new("git")
        .args(["config", "--get", "gitflow.prefix.versiontag"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&vtag.stdout).trim(), "");

    // Default release finish merges the tag (and thus main's merge commit) into develop
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "start", "1.0.0"])
        .assert()
        .success();
    commit_file(dir.path(), "r1.txt", "1.0.0", "release 1.0.0");
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "finish", "1.0.0"])
        .assert()
        .success();

    assert!(tag_exists(dir.path(), "1.0.0"));
    let tag_is_ancestor_of_dev = StdCommand::new("git")
        .args(["merge-base", "--is-ancestor", "1.0.0", "develop"])
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert!(tag_is_ancestor_of_dev.success());

    // --nobackmerge (-b) merges the release branch directly into develop instead of the tag/main
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "start", "1.1.0"])
        .assert()
        .success();
    commit_file(dir.path(), "r2.txt", "1.1.0", "release 1.1.0");
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "finish", "--nobackmerge", "1.1.0"])
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(dir.path().join("r2.txt").exists());
    let tag_is_ancestor_of_dev = StdCommand::new("git")
        .args(["merge-base", "--is-ancestor", "1.1.0", "develop"])
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert!(!tag_is_ancestor_of_dev.success());
}

#[test]
fn test_log_fallback_to_main() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    // Commit on develop (no gitflow.branch.develop.base set): log should compare against main
    commit_file(dir.path(), "dev_only.txt", "data", "develop only commit");

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["log"])
        .assert()
        .success()
        .stdout(predicate::str::contains("develop only commit"));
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

#[test]
fn test_showcommands_flag_and_config() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["--showcommands", "init", "-d"])
        .assert()
        .success()
        .stderr(predicate::str::contains(
            "git config --local gitflow.branch.main main",
        ));

    // Also works when enabled via gitflow.showcommands config
    StdCommand::new("git")
        .args(["config", "--local", "gitflow.showcommands", "true"])
        .current_dir(dir.path())
        .output()
        .unwrap();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "shown-feat"])
        .assert()
        .success()
        .stderr(predicate::str::contains(
            "git checkout -b feature/shown-feat develop",
        ));
}

#[test]
fn test_strip_prefix_duplicate_in_branch_name() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    // Branch name containing the prefix substring twice must still work for diff
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "feature/nested"])
        .assert()
        .success();
    commit_file(dir.path(), "nested.txt", "ok", "nested commit");

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "diff"])
        .assert()
        .success()
        .stdout(predicate::str::contains("nested.txt"));
}

#[cfg(unix)]
#[test]
fn test_hooks_precedence_env_non_exec_and_post_hook_ignored() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    let gitflow_hooks = dir.path().join("gf-hooks");
    let core_hooks = dir.path().join("core-hooks");
    fs::create_dir_all(&gitflow_hooks).unwrap();
    fs::create_dir_all(&core_hooks).unwrap();

    StdCommand::new("git")
        .args(["config", "--local", "core.hooksPath", "core-hooks"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    StdCommand::new("git")
        .args(["config", "--local", "gitflow.path.hooks", "gf-hooks"])
        .current_dir(dir.path())
        .output()
        .unwrap();

    // Non-executable pre-hook must be ignored
    let non_exec = gitflow_hooks.join("pre-flow-feature-start");
    fs::write(&non_exec, "#!/bin/sh\nexit 1\n").unwrap();

    // Executable post-hook verifies env vars and exits non-zero (must be ignored)
    let marker = dir.path().join("env_marker.txt");
    let post_hook = gitflow_hooks.join("post-flow-feature-start");
    fs::write(
        &post_hook,
        format!(
            "#!/bin/sh\necho \"$1|$2|$3|$4|$MASTER_BRANCH|$DEVELOP_BRANCH|$ORIGIN\" > \"{}\"\nexit 42\n",
            marker.display()
        ),
    )
    .unwrap();
    let mut perms = fs::metadata(&post_hook).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&post_hook, perms).unwrap();

    // In --dry-run, hooks must not execute
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["--dry-run", "feature", "start", "dry-hook"])
        .assert()
        .success();
    assert!(!marker.exists());

    // Real execution succeeds despite non-exec pre-hook and failing post-hook
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "env-feat"])
        .assert()
        .success();

    assert_eq!(
        fs::read_to_string(&marker).unwrap().trim(),
        "env-feat|origin|feature/env-feat|develop|main|develop|origin"
    );
}

#[cfg(unix)]
#[test]
fn test_filter_hooks_transform_and_abort() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    let hooks_tmp = tempdir().expect("Failed to create hooks temp dir");
    let hooks_dir = hooks_tmp.path().join("gf-hooks");
    fs::create_dir_all(&hooks_dir).unwrap();
    StdCommand::new("git")
        .args([
            "config",
            "--local",
            "gitflow.path.hooks",
            hooks_dir.to_str().unwrap(),
        ])
        .current_dir(dir.path())
        .output()
        .unwrap();

    let start_filter = hooks_dir.join("filter-flow-release-start-version");
    fs::write(
        &start_filter,
        "#!/bin/sh\nif [ \"$1\" = \"bad\" ]; then echo \"Version rejected\"; exit 127; fi\necho \"v$1\"\n",
    )
    .unwrap();
    let mut perms = fs::metadata(&start_filter).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&start_filter, perms).unwrap();

    let msg_filter = hooks_dir.join("filter-flow-release-finish-tag-message");
    fs::write(&msg_filter, "#!/bin/sh\necho \"[$2] $1\"\n").unwrap();
    let mut perms = fs::metadata(&msg_filter).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&msg_filter, perms).unwrap();

    // Exit code 127 aborts with stdout message
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "start", "bad"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Version rejected"));

    // Transforming filter rewrites release version
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "start", "4.0.0"])
        .assert()
        .success();
    assert_eq!(get_current_branch(dir.path()), "release/v4.0.0");

    // Finish transforms tag message via filter
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "finish", "-m", "ship it", "v4.0.0"])
        .assert()
        .success();

    let tag_msg = StdCommand::new("git")
        .args(["tag", "-l", "--format=%(contents)", "v4.0.0"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&tag_msg.stdout).trim(),
        "[v4.0.0] ship it"
    );
}

#[test]
fn test_config_override_and_no_flag_precedence() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    // Default keep=true via git config
    StdCommand::new("git")
        .args(["config", "--local", "gitflow.feature.finish.keep", "true"])
        .current_dir(dir.path())
        .output()
        .unwrap();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "keep-by-cfg"])
        .assert()
        .success();
    commit_file(dir.path(), "k1.txt", "1", "k1");

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "finish", "keep-by-cfg"])
        .assert()
        .success();
    assert!(branch_exists(dir.path(), "feature/keep-by-cfg"));

    // CLI --no-keep overrides git config keep=true
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "drop-by-cli"])
        .assert()
        .success();
    commit_file(dir.path(), "k2.txt", "2", "k2");

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "finish", "--no-keep", "drop-by-cli"])
        .assert()
        .success();
    assert!(!branch_exists(dir.path(), "feature/drop-by-cli"));
}

#[test]
fn test_feature_rename_co_squash_info_and_ff() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    // Rename + co alias
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "old-name"])
        .assert()
        .success();
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "rename", "new-name"])
        .assert()
        .success();
    assert!(branch_exists(dir.path(), "feature/new-name"));
    assert!(!branch_exists(dir.path(), "feature/old-name"));

    // Base config migrated
    let base_out = StdCommand::new("git")
        .args(["config", "--get", "gitflow.branch.feature/new-name.base"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&base_out.stdout).trim(), "develop");

    StdCommand::new("git")
        .args(["checkout", "develop"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "co", "new-name"])
        .assert()
        .success();
    assert_eq!(get_current_branch(dir.path()), "feature/new-name");

    // Squash with --squash-info records commit subjects
    commit_file(dir.path(), "s1.txt", "a", "alpha change");
    commit_file(dir.path(), "s2.txt", "b", "beta change");
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "finish", "--squash", "--squash-info"])
        .assert()
        .success();

    let log_msg = StdCommand::new("git")
        .args(["log", "-1", "--format=%B"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    let msg_text = String::from_utf8_lossy(&log_msg.stdout);
    assert!(msg_text.contains("alpha change"));
    assert!(msg_text.contains("beta change"));
}

#[test]
fn test_release_branch_and_guards() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    // Reject releasing main directly
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "branch", "1.0.0", "main"])
        .assert()
        .failure();

    // Release arbitrary branch into main with tag
    StdCommand::new("git")
        .args(["checkout", "-b", "custom-rel"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    commit_file(dir.path(), "direct.txt", "ok", "direct release commit");

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "branch", "1.0.0", "custom-rel"])
        .assert()
        .success();

    assert_eq!(get_current_branch(dir.path()), "main");
    assert!(tag_exists(dir.path(), "1.0.0"));
    assert!(dir.path().join("direct.txt").exists());
}

#[test]
fn test_shorthand_publish_rebase_delete_and_log_args() {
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
        .args(["init", "-d", "-p", "feat/", "-t", "rel-"])
        .assert()
        .success();

    // Verify init flags took effect
    let p_out = StdCommand::new("git")
        .args(["config", "--get", "gitflow.prefix.feature"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&p_out.stdout).trim(), "feat/");
    let t_out = StdCommand::new("git")
        .args(["config", "--get", "gitflow.prefix.versiontag"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&t_out.stdout).trim(), "rel-");

    // config alias mapping
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["config", "set", "--local", "allowmultihotfix", "true"])
        .assert()
        .success();
    let mh_out = StdCommand::new("git")
        .args(["config", "--get", "gitflow.multi-hotfix"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&mh_out.stdout).trim(), "true");

    // Shorthand publish, log passthrough args, rebase, delete
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "short-feat"])
        .assert()
        .success();
    commit_file(dir.path(), "sh.txt", "1", "shorthand commit");

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["publish"])
        .assert()
        .success();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["log", "--oneline", "-n", "1"])
        .assert()
        .success()
        .stdout(predicate::str::contains("shorthand commit"));

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["rebase"])
        .assert()
        .success();

    // Delete current branch with -f switches to develop and deletes it cleanly
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["delete", "-f"])
        .assert()
        .success();
    assert_eq!(get_current_branch(dir.path()), "develop");
    assert!(!branch_exists(dir.path(), "feat/short-feat"));
}

#[test]
fn test_feature_conflict_resume_merge_base() {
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
        .args(["feature", "start", "conflict-feat"])
        .assert()
        .success();
    commit_file(dir.path(), "shared.txt", "feature line\n", "feature edit");
    commit_file(dir.path(), "extra.txt", "extra", "second feature commit");

    StdCommand::new("git")
        .args(["checkout", "develop"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    commit_file(dir.path(), "shared.txt", "develop line\n", "develop edit");

    // First finish hits conflict and writes .git/.gitflow/MERGE_BASE
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "finish", "conflict-feat"])
        .assert()
        .failure();
    let merge_base_path = dir.path().join(".git/.gitflow/MERGE_BASE");
    assert!(merge_base_path.exists());

    // Resolve conflict and commit
    fs::write(dir.path().join("shared.txt"), "resolved line\n").unwrap();
    StdCommand::new("git")
        .args(["add", "shared.txt"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    StdCommand::new("git")
        .args(["commit", "--no-edit"])
        .current_dir(dir.path())
        .output()
        .unwrap();

    // Re-running finish resumes cleanly, deletes branch, and clears MERGE_BASE
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "finish", "conflict-feat"])
        .assert()
        .success();
    assert!(!merge_base_path.exists());
    assert!(!branch_exists(dir.path(), "feature/conflict-feat"));
    assert_eq!(get_current_branch(dir.path()), "develop");
}

#[test]
fn test_phase4_guards_and_prefix_resolution() {
    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    // Unique prefix resolution for checkout
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "unique-prefix-branch"])
        .assert()
        .success();
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "other-branch"])
        .assert()
        .success();
    // Cross-branch pull guard
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "pull", "unique-prefix-branch"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Cannot pull feature"));

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "co", "uniq"])
        .assert()
        .success();
    assert_eq!(
        get_current_branch(dir.path()),
        "feature/unique-prefix-branch"
    );

    // Release single-branch guard & allowdirty
    fs::write(dir.path().join("dirty.txt"), "tmp").unwrap();
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "start", "1.0.0"])
        .assert()
        .failure();
    StdCommand::new("git")
        .args(["config", "--local", "gitflow.allowdirty", "true"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "start", "1.0.0"])
        .assert()
        .success();
    // Second active release rejected
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "start", "2.0.0"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("existing release branch"));
    fs::remove_file(dir.path().join("dirty.txt")).unwrap();

    // Hotfix single-branch guard vs multi-hotfix
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["hotfix", "start", "1.0.1"])
        .assert()
        .success();
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["hotfix", "start", "1.0.2"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("multi-hotfix"));
    StdCommand::new("git")
        .args(["config", "--local", "gitflow.multi-hotfix", "true"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["hotfix", "start", "1.0.2"])
        .assert()
        .success();

    // Support start rejects base that is not an ancestor of main
    StdCommand::new("git")
        .args(["checkout", "develop"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    commit_file(
        dir.path(),
        "unreleased.txt",
        "x",
        "unreleased develop commit",
    );
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["support", "start", "old", "develop"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("not an ancestor"));
}

#[test]
fn test_avh_verbose_list_optional_publish_and_custom_base_finish() {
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

    // feature list -v reports status relative to base
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "start", "empty-feat"])
        .assert()
        .success();
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "list", "-v"])
        .assert()
        .success()
        .stdout(predicate::str::contains("empty-feat (no commits yet)"));

    // feature publish without branch name publishes current branch
    commit_file(dir.path(), "pub.txt", "1", "publish current feature");
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "publish"])
        .assert()
        .success();
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "list", "-v"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "empty-feat (based on latest develop)",
        ));

    // release finish with custom base merges only into custom base and tags it
    StdCommand::new("git")
        .args(["checkout", "-b", "custom-rel-base", "main"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    commit_file(dir.path(), "base_r.txt", "1", "custom base commit");
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "start", "9.0.0", "custom-rel-base"])
        .assert()
        .success();
    commit_file(dir.path(), "rel9.txt", "9", "release 9 commit");
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "finish", "-m", "v9.0.0", "9.0.0"])
        .assert()
        .success();

    let rel_in_base = StdCommand::new("git")
        .args(["merge-base", "--is-ancestor", "9.0.0", "custom-rel-base"])
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert!(rel_in_base.success());
    let rel_in_main = StdCommand::new("git")
        .args(["merge-base", "--is-ancestor", "9.0.0", "main"])
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert!(!rel_in_main.success());

    // hotfix finish with custom base merges only into custom base and tags it
    StdCommand::new("git")
        .args(["checkout", "-b", "custom-hf-base", "main"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    commit_file(dir.path(), "base_h.txt", "1", "custom hf base commit");
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["hotfix", "start", "9.0.1", "custom-hf-base"])
        .assert()
        .success();
    commit_file(dir.path(), "hf9.txt", "9", "hotfix 9 commit");
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["hotfix", "finish", "-m", "v9.0.1", "9.0.1"])
        .assert()
        .success();

    let hf_in_base = StdCommand::new("git")
        .args(["merge-base", "--is-ancestor", "9.0.1", "custom-hf-base"])
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert!(hf_in_base.success());
    let hf_in_dev = StdCommand::new("git")
        .args(["merge-base", "--is-ancestor", "9.0.1", "develop"])
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert!(!hf_in_dev.success());
}

#[test]
fn test_init_useconfigonly_check() {
    let dir = tempdir().expect("Failed to create temp dir");
    StdCommand::new("git")
        .args(["init"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    StdCommand::new("git")
        .args(["config", "--local", "user.useconfigonly", "true"])
        .current_dir(dir.path())
        .output()
        .unwrap();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .env("XDG_CONFIG_HOME", dir.path())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("GIT_AUTHOR_NAME")
        .env_remove("GIT_AUTHOR_EMAIL")
        .env_remove("GIT_COMMITTER_NAME")
        .env_remove("GIT_COMMITTER_EMAIL")
        .args(["init", "-d"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("user.useConfigOnly"));
}

#[cfg(unix)]
#[test]
fn test_hotfix_finish_version_filter_and_optional_release_hotfix_version() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    let hooks_tmp = tempdir().expect("Failed to create hooks temp dir");
    let hooks_dir = hooks_tmp.path().join("gf-hooks");
    fs::create_dir_all(&hooks_dir).unwrap();
    StdCommand::new("git")
        .args([
            "config",
            "--local",
            "gitflow.path.hooks",
            hooks_dir.to_str().unwrap(),
        ])
        .current_dir(dir.path())
        .output()
        .unwrap();

    for hook_name in [
        "filter-flow-hotfix-start-version",
        "filter-flow-hotfix-finish-version",
    ] {
        let script = hooks_dir.join(hook_name);
        fs::write(&script, "#!/bin/sh\necho \"v$1\"\n").unwrap();
        let mut perms = fs::metadata(&script).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&script, perms).unwrap();
    }

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["hotfix", "start", "1.0.1"])
        .assert()
        .success();
    assert_eq!(get_current_branch(dir.path()), "hotfix/v1.0.1");
    commit_file(dir.path(), "hf_filter.txt", "fix", "filtered hotfix");

    // Passing unfiltered `1.0.1` to `hotfix finish` transforms to `v1.0.1`
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["hotfix", "finish", "-m", "Hotfix v1.0.1", "1.0.1"])
        .assert()
        .success();
    assert!(tag_exists(dir.path(), "v1.0.1"));
    assert!(!branch_exists(dir.path(), "hotfix/v1.0.1"));

    // Verify `.base` config entry was cleaned up after finish
    let base_cfg = StdCommand::new("git")
        .args(["config", "--get", "gitflow.branch.hotfix/v1.0.1.base"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(!base_cfg.status.success());

    // `release finish` without explicit version auto-detects current release branch
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "start", "2.1.0"])
        .assert()
        .success();
    commit_file(dir.path(), "rel_auto.txt", "2.1.0", "auto release");
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["release", "finish", "-m", "Release 2.1.0"])
        .assert()
        .success();
    assert!(tag_exists(dir.path(), "2.1.0"));
    assert!(!branch_exists(dir.path(), "release/2.1.0"));
}

#[test]
fn test_rebase_squash_config_conflict_and_aborted_merge_base_recovery() {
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
        .args(["feature", "start", "cfg-conflict"])
        .assert()
        .success();
    commit_file(dir.path(), "c.txt", "feature\n", "feature change");

    // rebase=true in git config + --squash on CLI must be rejected
    StdCommand::new("git")
        .args(["config", "--local", "gitflow.feature.finish.rebase", "true"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "finish", "--squash", "cfg-conflict"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "Cannot use both rebase and squash",
        ));
    StdCommand::new("git")
        .args([
            "config",
            "--local",
            "--unset",
            "gitflow.feature.finish.rebase",
        ])
        .current_dir(dir.path())
        .output()
        .unwrap();

    // Trigger conflict to create MERGE_BASE, then `git merge --abort` and switch back to feature
    StdCommand::new("git")
        .args(["checkout", "develop"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    commit_file(dir.path(), "c.txt", "develop\n", "develop conflicting edit");

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "finish", "cfg-conflict"])
        .assert()
        .failure();
    assert!(dir.path().join(".git/.gitflow/MERGE_BASE").exists());

    StdCommand::new("git")
        .args(["merge", "--abort"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    StdCommand::new("git")
        .args(["checkout", "feature/cfg-conflict"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    // Merge develop into feature branch so subsequent finish merges cleanly
    let _ = StdCommand::new("git")
        .args(["merge", "develop"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    fs::write(dir.path().join("c.txt"), "merged\n").unwrap();
    StdCommand::new("git")
        .args(["add", "c.txt"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    StdCommand::new("git")
        .args(["commit", "-m", "sync develop"])
        .current_dir(dir.path())
        .output()
        .unwrap();

    // Stale MERGE_BASE must not block finishing from the feature branch
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "finish"])
        .assert()
        .success();
    assert!(!branch_exists(dir.path(), "feature/cfg-conflict"));
}

#[test]
fn test_clean_list_stdout_nested_prefix_and_base_cleanup() {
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
        .args(["feature", "start", "feature/nested"])
        .assert()
        .success();

    let output = Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "list"])
        .output()
        .unwrap();
    assert!(output.status.success());
    // stdout must contain only the branch line (no INFO/timestamp logs) and strip prefix once
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "  feature/nested\n"
    );

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["feature", "delete", "-f", "feature/nested"])
        .assert()
        .success();

    let base_cfg = StdCommand::new("git")
        .args([
            "config",
            "--get",
            "gitflow.branch.feature/feature/nested.base",
        ])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(!base_cfg.status.success());
}

#[cfg(unix)]
#[test]
fn test_hooks_cwd_from_subdirectory_and_dry_run_config_list() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempdir().expect("Failed to create temp dir");
    setup_repo(dir.path());

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(dir.path())
        .args(["init", "-d"])
        .assert()
        .success();

    let hooks_tmp = tempdir().expect("Failed to create hooks temp dir");
    let hooks_dir = hooks_tmp.path().join("hooks");
    fs::create_dir_all(&hooks_dir).unwrap();
    StdCommand::new("git")
        .args([
            "config",
            "--local",
            "gitflow.path.hooks",
            hooks_dir.to_str().unwrap(),
        ])
        .current_dir(dir.path())
        .output()
        .unwrap();

    // Hook writes to relative `./hook_ran_at_root.txt` (expects CWD == repo root)
    let post_hook = hooks_dir.join("post-flow-feature-start");
    fs::write(
        &post_hook,
        "#!/bin/sh\necho \"ok\" > hook_ran_at_root.txt\n",
    )
    .unwrap();
    let mut perms = fs::metadata(&post_hook).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&post_hook, perms).unwrap();

    let subdir = dir.path().join("nested").join("subdir");
    fs::create_dir_all(&subdir).unwrap();

    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(&subdir)
        .args(["feature", "start", "sub-feat"])
        .assert()
        .success();
    assert!(dir.path().join("hook_ran_at_root.txt").exists());
    assert!(!subdir.join("hook_ran_at_root.txt").exists());

    // `--dry-run config list` still reads configuration properly
    Command::cargo_bin("gitflow")
        .unwrap()
        .current_dir(&subdir)
        .args(["--dry-run", "config", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("gitflow.branch.main"));
}

#[cfg(unix)]
#[test]
fn test_install_dry_run_and_self_copy_safety() {
    let fake_home = tempdir().expect("Failed to create fake home");
    let bashrc = fake_home.path().join(".bashrc");
    fs::write(&bashrc, "# existing bashrc\n").unwrap();

    // Dry-run install must not create binary
    Command::cargo_bin("gitflow")
        .unwrap()
        .env("HOME", fake_home.path())
        .env("SHELL", "/bin/bash")
        .args(["--dry-run", "install"])
        .assert()
        .success();
    let installed_bin = fake_home.path().join(".local/bin/gitflow");
    assert!(!installed_bin.exists());

    // Real install copies binary and quotes completion path
    Command::cargo_bin("gitflow")
        .unwrap()
        .env("HOME", fake_home.path())
        .env("SHELL", "/bin/bash")
        .args(["install"])
        .assert()
        .success();
    assert!(installed_bin.exists());
    let bashrc_content = fs::read_to_string(&bashrc).unwrap();
    assert!(bashrc_content.contains("source \""));

    // Running `install` from the installed binary itself must succeed without ETXTBSY
    StdCommand::new(&installed_bin)
        .env("HOME", fake_home.path())
        .env("SHELL", "/bin/bash")
        .arg("install")
        .status()
        .map(|s| assert!(s.success()))
        .unwrap();
}
