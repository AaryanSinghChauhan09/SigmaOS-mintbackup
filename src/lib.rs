//! SigmaOS-mintbackup — manifest-based file backup for SigmaOS.
//!
//! A backup is a directory under a store root containing a `files/` tree
//! (relative paths preserved) and a `manifest.json` recording every file's
//! size and SHA-256. The component supports `create`, `list`, `verify`
//! (re-hash check), `restore`, and `prune` (keep-N retention). It is
//! file-level only — no filesystem snapshots or system imaging.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// One file recorded in a backup manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    /// Path relative to the backup's `files/` root, `/`-separated.
    pub path: String,
    /// File size in bytes.
    pub size: u64,
    /// Lowercase hex SHA-256 of contents.
    pub sha256: String,
}

/// Manifest written as `manifest.json` inside each backup directory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupManifest {
    /// Backup name (directory name under the store root).
    pub name: String,
    /// Number of files recorded.
    pub file_count: usize,
    /// Total bytes recorded.
    pub total_bytes: u64,
    /// File entries sorted by path for deterministic output.
    pub files: Vec<FileEntry>,
}

/// Errors raised by backup operations.
#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    /// Filesystem failure.
    #[error("io error on '{0}': {1}")]
    Io(String, String),
    /// Manifest missing or unparseable.
    #[error("manifest error in backup '{0}': {1}")]
    Manifest(String, String),
    /// Named backup does not exist.
    #[error("backup '{0}' not found")]
    NotFound(String),
    /// Backup name already exists.
    #[error("backup '{0}' already exists")]
    Exists(String),
    /// Verification found changed/missing files.
    #[error("verify failed for '{name}': {problems}")]
    VerifyFailed {
        /// Backup name.
        name: String,
        /// Human-readable problem summary.
        problems: String,
    },
    /// Invalid name or path argument.
    #[error("invalid argument: {0}")]
    Invalid(String),
}

fn io(path: &Path, e: std::io::Error) -> BackupError {
    BackupError::Io(path.display().to_string(), e.to_string())
}

/// Reject names that could escape the store root.
fn validate_name(name: &str) -> Result<(), BackupError> {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.contains('/')
        || name.contains('\\')
        || name.contains('\0')
    {
        return Err(BackupError::Invalid(format!("bad backup name '{name}'")));
    }
    Ok(())
}

/// SHA-256 of a file, streamed.
fn sha256_file(path: &Path) -> Result<String, BackupError> {
    let mut f = fs::File::open(path).map_err(|e| io(path, e))?;
    let mut h = Sha256::new();
    std::io::copy(&mut f, &mut h).map_err(|e| io(path, e))?;
    Ok(format!("{:x}", h.finalize()))
}

/// Recursively collect regular files under `root`, returning
/// `(absolute_path, relative_path)` pairs sorted by relative path.
fn collect_files(root: &Path) -> Result<Vec<(PathBuf, String)>, BackupError> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let rd = fs::read_dir(&dir).map_err(|e| io(&dir, e))?;
        for entry in rd {
            let entry = entry.map_err(|e| io(&dir, e))?;
            let p = entry.path();
            let ft = entry.file_type().map_err(|e| io(&p, e))?;
            if ft.is_dir() {
                stack.push(p);
            } else if ft.is_file() {
                let rel = p
                    .strip_prefix(root)
                    .map_err(|e| BackupError::Invalid(e.to_string()))?
                    .components()
                    .map(|c| match c {
                        Component::Normal(s) => s.to_string_lossy().into_owned(),
                        _ => String::new(),
                    })
                    .collect::<Vec<_>>()
                    .join("/");
                out.push((p, rel));
            }
            // Symlinks and specials are skipped — backups record regular
            // files only.
        }
    }
    out.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(out)
}

/// Backup store rooted at a directory; each subdirectory is one backup.
pub struct BackupStore {
    root: PathBuf,
}

impl BackupStore {
    /// Open a store at `root` (created on demand by `create`).
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Store root.
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn backup_dir(&self, name: &str) -> Result<PathBuf, BackupError> {
        validate_name(name)?;
        Ok(self.root.join(name))
    }

    fn manifest_path(dir: &Path) -> PathBuf {
        dir.join("manifest.json")
    }

    fn read_manifest(&self, name: &str) -> Result<BackupManifest, BackupError> {
        let dir = self.backup_dir(name)?;
        let path = Self::manifest_path(&dir);
        let text = fs::read_to_string(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                BackupError::NotFound(name.to_string())
            } else {
                io(&path, e)
            }
        })?;
        serde_json::from_str(&text)
            .map_err(|e| BackupError::Manifest(name.to_string(), e.to_string()))
    }

    /// Names of all backups, sorted ascending.
    pub fn list(&self) -> Result<Vec<String>, BackupError> {
        let rd = match fs::read_dir(&self.root) {
            Ok(r) => r,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(io(&self.root, e)),
        };
        let mut names = Vec::new();
        for entry in rd {
            let entry = entry.map_err(|e| io(&self.root, e))?;
            let p = entry.path();
            if p.is_dir() && Self::manifest_path(&p).exists() {
                if let Ok(n) = entry.file_name().into_string() {
                    names.push(n);
                }
            }
        }
        names.sort();
        Ok(names)
    }

    /// Create a backup named `name` from `includes`.
    ///
    /// Each include may be a file or directory. Files are stored under
    /// `files/<basename>`; directories are stored recursively under
    /// `files/<basename>/`. `excludes` are `glob`-style patterns matched
    /// against the path relative to each included root.
    pub fn create(
        &self,
        name: &str,
        includes: &[PathBuf],
        excludes: &[glob::Pattern],
    ) -> Result<BackupManifest, BackupError> {
        let dir = self.backup_dir(name)?;
        if dir.exists() {
            return Err(BackupError::Exists(name.to_string()));
        }
        if includes.is_empty() {
            return Err(BackupError::Invalid("no --include paths given".into()));
        }
        fs::create_dir_all(&dir).map_err(|e| io(&dir, e))?;
        let files_root = dir.join("files");
        fs::create_dir_all(&files_root).map_err(|e| io(&files_root, e))?;

        let mut entries: Vec<FileEntry> = Vec::new();
        for inc in includes {
            let inc = inc.canonicalize().map_err(|e| io(inc, e))?;
            let base = inc
                .file_name()
                .ok_or_else(|| {
                    BackupError::Invalid(format!("'{}' has no basename", inc.display()))
                })?
                .to_string_lossy()
                .into_owned();
            if inc.is_file() {
                let rel = base.clone();
                if excludes.iter().any(|p| p.matches(&rel)) {
                    continue;
                }
                let dest = files_root.join(&rel);
                if let Some(parent) = dest.parent() {
                    fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
                }
                fs::copy(&inc, &dest).map_err(|e| io(&inc, e))?;
                let meta = fs::metadata(&dest).map_err(|e| io(&dest, e))?;
                entries.push(FileEntry {
                    path: rel,
                    size: meta.len(),
                    sha256: sha256_file(&dest)?,
                });
            } else if inc.is_dir() {
                for (src, rel_in_dir) in collect_files(&inc)? {
                    let rel = format!("{base}/{rel_in_dir}");
                    if excludes
                        .iter()
                        .any(|p| p.matches(&rel) || p.matches(&rel_in_dir))
                    {
                        continue;
                    }
                    let dest = files_root.join(&rel);
                    if let Some(parent) = dest.parent() {
                        fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
                    }
                    fs::copy(&src, &dest).map_err(|e| io(&src, e))?;
                    let meta = fs::metadata(&dest).map_err(|e| io(&dest, e))?;
                    entries.push(FileEntry {
                        path: rel,
                        size: meta.len(),
                        sha256: sha256_file(&dest)?,
                    });
                }
            } else {
                return Err(BackupError::Invalid(format!(
                    "'{}' is not a file or directory",
                    inc.display()
                )));
            }
        }
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        let manifest = BackupManifest {
            name: name.to_string(),
            file_count: entries.len(),
            total_bytes: entries.iter().map(|e| e.size).sum(),
            files: entries,
        };
        let mpath = Self::manifest_path(&dir);
        let text = serde_json::to_string_pretty(&manifest)
            .map_err(|e| BackupError::Manifest(name.to_string(), e.to_string()))?;
        fs::write(&mpath, text).map_err(|e| io(&mpath, e))?;
        Ok(manifest)
    }

    /// Read a backup's manifest.
    pub fn manifest(&self, name: &str) -> Result<BackupManifest, BackupError> {
        self.read_manifest(name)
    }

    /// Verify every manifest entry against on-disk contents.
    ///
    /// Returns `Ok(())` when all files match; otherwise a
    /// [`BackupError::VerifyFailed`] listing missing/changed files.
    pub fn verify(&self, name: &str) -> Result<(), BackupError> {
        let m = self.read_manifest(name)?;
        let files_root = self.backup_dir(name)?.join("files");
        let mut problems = Vec::new();
        for e in &m.files {
            let p = files_root.join(&e.path);
            match fs::metadata(&p) {
                Ok(meta) if meta.is_file() => {
                    if meta.len() != e.size {
                        problems.push(format!("{}: size {} != {}", e.path, meta.len(), e.size));
                        continue;
                    }
                    match sha256_file(&p) {
                        Ok(h) if h == e.sha256 => {}
                        Ok(h) => problems.push(format!("{}: sha256 {h} != {}", e.path, e.sha256)),
                        Err(err) => problems.push(format!("{}: {err}", e.path)),
                    }
                }
                _ => problems.push(format!("{}: missing", e.path)),
            }
        }
        // Extra files not in the manifest are not an error (forward-compat).
        if problems.is_empty() {
            Ok(())
        } else {
            Err(BackupError::VerifyFailed {
                name: name.to_string(),
                problems: problems.join("; "),
            })
        }
    }

    /// Restore backup `name` into `dest` (files land under
    /// `dest/files/`). Fails if `dest` already exists and is non-empty.
    pub fn restore(&self, name: &str, dest: &Path) -> Result<usize, BackupError> {
        let m = self.read_manifest(name)?;
        if dest.exists() {
            let empty = fs::read_dir(dest)
                .map_err(|e| io(dest, e))?
                .next()
                .is_none();
            if !empty {
                return Err(BackupError::Invalid(format!(
                    "restore target '{}' is not empty",
                    dest.display()
                )));
            }
        }
        let src_root = self.backup_dir(name)?.join("files");
        let mut n = 0usize;
        for e in &m.files {
            let src = src_root.join(&e.path);
            let dst = dest.join("files").join(&e.path);
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
            }
            fs::copy(&src, &dst).map_err(|e| io(&src, e))?;
            n += 1;
        }
        Ok(n)
    }

    /// Delete all but the newest `keep` backups (names sort ascending;
    /// zero-padded names give chronological order). Returns deleted names.
    pub fn prune(&self, keep: usize) -> Result<Vec<String>, BackupError> {
        let names = self.list()?;
        if names.len() <= keep {
            return Ok(Vec::new());
        }
        let doomed = &names[..names.len() - keep];
        for name in doomed {
            let dir = self.backup_dir(name)?;
            fs::remove_dir_all(&dir).map_err(|e| io(&dir, e))?;
        }
        Ok(doomed.to_vec())
    }
}
