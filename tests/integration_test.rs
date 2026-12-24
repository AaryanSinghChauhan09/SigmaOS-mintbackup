//! Integration tests for `sigmaos-mintbackup`: create/list/verify/
//! restore/prune lifecycle, manifest integrity, excludes, and CLI
//! failure paths.

use sigmaos_mintbackup_lib::{BackupError, BackupStore};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

// ---------- helpers ----------

fn bin() -> PathBuf {
    std::env::var_os("CARGO_BIN_EXE_sigmaos_mintbackup")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/debug/sigmaos_mintbackup")
        })
}

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).output().unwrap()
}

fn out_str(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn err_str(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// Build a source tree: dir/{a.txt, sub/b.txt, sub/c.log}.
fn make_src(dir: &Path) {
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join("a.txt"), "alpha").unwrap();
    fs::write(dir.join("sub/b.txt"), "beta").unwrap();
    fs::write(dir.join("sub/c.log"), "gamma").unwrap();
}

// ---------- store lifecycle ----------

#[test]
fn create_list_verify_roundtrip() {
    // Arrange
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    let dest = tmp.path().join("backups");
    make_src(&src);
    let store = BackupStore::new(&dest);

    // Act
    let m = store.create("b1", std::slice::from_ref(&src), &[]).unwrap();

    // Assert — manifest records all 3 files under src/ prefix.
    assert_eq!(m.file_count, 3);
    assert_eq!(store.list().unwrap(), vec!["b1".to_string()]);
    store.verify("b1").unwrap();

    // Payload exists on disk.
    assert!(dest.join("b1/files/src/a.txt").exists());
    assert!(dest.join("b1/files/src/sub/b.txt").exists());
    assert!(dest.join("b1/manifest.json").exists());
}

#[test]
fn create_with_excludes_skips_matches() {
    // Arrange
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    let dest = tmp.path().join("backups");
    make_src(&src);
    let store = BackupStore::new(&dest);
    let excludes = vec![glob::Pattern::new("*.log").unwrap()];

    // Act
    let m = store.create("b1", &[src], &excludes).unwrap();

    // Assert — c.log excluded; a.txt and b.txt kept.
    assert_eq!(m.file_count, 2);
    let paths: Vec<&str> = m.files.iter().map(|f| f.path.as_str()).collect();
    assert!(paths.contains(&"src/a.txt"));
    assert!(paths.contains(&"src/sub/b.txt"));
    assert!(!paths.iter().any(|p| p.ends_with(".log")));
}

#[test]
fn verify_detects_tampering() {
    // Arrange
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    let dest = tmp.path().join("backups");
    make_src(&src);
    let store = BackupStore::new(&dest);
    store.create("b1", &[src], &[]).unwrap();
    fs::write(dest.join("b1/files/src/a.txt"), "tampered").unwrap();

    // Act
    let err = store.verify("b1").unwrap_err();

    // Assert
    match err {
        BackupError::VerifyFailed { problems, .. } => {
            assert!(problems.contains("src/a.txt"));
        }
        other => panic!("expected VerifyFailed, got {other}"),
    }
}

#[test]
fn verify_detects_missing_file() {
    // Arrange
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    let dest = tmp.path().join("backups");
    make_src(&src);
    let store = BackupStore::new(&dest);
    store.create("b1", &[src], &[]).unwrap();
    fs::remove_file(dest.join("b1/files/src/sub/b.txt")).unwrap();

    // Act / Assert
    assert!(matches!(
        store.verify("b1"),
        Err(BackupError::VerifyFailed { .. })
    ));
}

#[test]
fn restore_copies_files_back() {
    // Arrange
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    let dest = tmp.path().join("backups");
    let out = tmp.path().join("restored");
    make_src(&src);
    let store = BackupStore::new(&dest);
    store.create("b1", &[src], &[]).unwrap();

    // Act
    let n = store.restore("b1", &out).unwrap();

    // Assert
    assert_eq!(n, 3);
    assert_eq!(
        fs::read_to_string(out.join("files/src/a.txt")).unwrap(),
        "alpha"
    );
}

#[test]
fn restore_refuses_nonempty_target() {
    // Arrange
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    let dest = tmp.path().join("backups");
    let out = tmp.path().join("restored");
    make_src(&src);
    fs::create_dir_all(&out).unwrap();
    fs::write(out.join("occupied"), "x").unwrap();
    let store = BackupStore::new(&dest);
    store.create("b1", &[src], &[]).unwrap();

    // Act / Assert
    assert!(store.restore("b1", &out).is_err());
}

#[test]
fn prune_keeps_newest_n() {
    // Arrange — zero-padded names sort chronologically.
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    let dest = tmp.path().join("backups");
    make_src(&src);
    let store = BackupStore::new(&dest);
    for name in ["b-001", "b-002", "b-003", "b-004"] {
        store.create(name, std::slice::from_ref(&src), &[]).unwrap();
    }

    // Act
    let removed = store.prune(2).unwrap();

    // Assert
    assert_eq!(removed, vec!["b-001", "b-002"]);
    assert_eq!(store.list().unwrap(), vec!["b-003", "b-004"]);
}

#[test]
fn duplicate_name_rejected() {
    // Arrange
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    let dest = tmp.path().join("backups");
    make_src(&src);
    let store = BackupStore::new(&dest);
    store.create("b1", std::slice::from_ref(&src), &[]).unwrap();

    // Act / Assert
    assert!(matches!(
        store.create("b1", &[src], &[]),
        Err(BackupError::Exists(_))
    ));
}

#[test]
fn path_traversal_name_rejected() {
    // Arrange
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    let dest = tmp.path().join("backups");
    make_src(&src);
    let store = BackupStore::new(&dest);

    // Act / Assert
    for bad in ["../evil", "a/b", "..", ""] {
        assert!(store.create(bad, std::slice::from_ref(&src), &[]).is_err());
    }
}

#[test]
fn missing_include_fails() {
    // Arrange
    let tmp = tempfile::tempdir().unwrap();
    let dest = tmp.path().join("backups");
    let store = BackupStore::new(&dest);

    // Act / Assert
    assert!(store.create("b1", &[tmp.path().join("nope")], &[]).is_err());
}

#[test]
fn empty_store_lists_nothing_and_verify_404s() {
    // Arrange
    let tmp = tempfile::tempdir().unwrap();
    let store = BackupStore::new(tmp.path().join("backups"));

    // Act / Assert
    assert!(store.list().unwrap().is_empty());
    assert!(matches!(
        store.verify("ghost"),
        Err(BackupError::NotFound(_))
    ));
}

// ---------- CLI ----------

#[test]
fn cli_full_lifecycle() {
    // Arrange
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    let dest = tmp.path().join("backups");
    let out = tmp.path().join("restored");
    make_src(&src);
    let d = dest.to_str().unwrap();

    // create
    let c = run(&[
        "create",
        "--dest",
        d,
        "--name",
        "snap1",
        "--include",
        src.to_str().unwrap(),
        "--exclude",
        "*.log",
    ]);
    assert!(c.status.success(), "{}", err_str(&c));
    assert!(out_str(&c).contains("2 files"));

    // list
    let l = run(&["list", "--dest", d]);
    assert!(out_str(&l).contains("snap1"));

    // verify
    let v = run(&["verify", "--dest", d, "--name", "snap1"]);
    assert!(v.status.success(), "{}", err_str(&v));
    assert!(out_str(&v).contains("verified OK"));

    // restore
    let r = run(&[
        "restore",
        "--dest",
        d,
        "--name",
        "snap1",
        "--to",
        out.to_str().unwrap(),
    ]);
    assert!(r.status.success());
    assert!(out.join("files/src/sub/b.txt").exists());
    assert!(!out.join("files/src/sub/c.log").exists());

    // prune keep=0 removes it
    let p = run(&["prune", "--dest", d, "--keep", "0"]);
    assert!(p.status.success());
    assert!(out_str(&p).contains("snap1"));
}

#[test]
fn cli_verify_tampered_fails() {
    // Arrange
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    let dest = tmp.path().join("backups");
    make_src(&src);
    let d = dest.to_str().unwrap();
    run(&[
        "create",
        "--dest",
        d,
        "--name",
        "snap1",
        "--include",
        src.to_str().unwrap(),
    ]);
    fs::write(dest.join("snap1/files/src/a.txt"), "evil").unwrap();

    // Act
    let v = run(&["verify", "--dest", d, "--name", "snap1"]);

    // Assert
    assert!(!v.status.success());
    assert!(err_str(&v).contains("verify failed"));
}

#[test]
fn cli_missing_args_fail() {
    // Arrange / Act — create without --name.
    let out = run(&["create", "--dest", "/tmp/x"]);

    // Assert
    assert!(!out.status.success());
    assert!(err_str(&out).contains("--name is required"));
}

#[test]
fn cli_unknown_command_fails() {
    // Arrange / Act
    let out = run(&["explode"]);

    // Assert
    assert!(!out.status.success());
    assert!(err_str(&out).contains("unknown command"));
}

#[test]
fn cli_bad_keep_value_fails() {
    // Arrange / Act
    let out = run(&["prune", "--dest", "/tmp", "--keep", "abc"]);

    // Assert
    assert!(!out.status.success());
    assert!(err_str(&out).contains("--keep expects a number"));
}

#[test]
fn help_lists_commands() {
    // Arrange / Act
    let out = run(&["--help"]);

    // Assert
    assert!(out.status.success());
    let s = out_str(&out);
    for cmd in ["create", "list", "verify", "restore", "prune"] {
        assert!(s.contains(cmd));
    }
}
