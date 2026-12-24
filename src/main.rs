//! CLI entrypoint for `sigmaos_mintbackup`.
//!
//! Commands:
//! - `create --dest DIR --name NAME --include PATH [--include PATH]... [--exclude GLOB]...`
//! - `list --dest DIR`
//! - `verify --dest DIR --name NAME`
//! - `restore --dest DIR --name NAME --to DIR`
//! - `prune --dest DIR --keep N`

#![forbid(unsafe_code)]

use sigmaos_mintbackup_lib::{BackupError, BackupStore};
use std::path::PathBuf;
use std::process::ExitCode;

fn print_help() {
    println!(
        "sigmaos_mintbackup 0.1.0 — manifest-based file backup\n\
         Usage:\n  \
           sigmaos_mintbackup create --dest DIR --name NAME --include PATH [--include PATH]... [--exclude GLOB]...\n  \
           sigmaos_mintbackup list --dest DIR\n  \
           sigmaos_mintbackup verify --dest DIR --name NAME\n  \
           sigmaos_mintbackup restore --dest DIR --name NAME --to DIR\n  \
           sigmaos_mintbackup prune --dest DIR --keep N"
    );
}

struct Args {
    command: String,
    dest: Option<PathBuf>,
    name: Option<String>,
    includes: Vec<PathBuf>,
    excludes: Vec<String>,
    to: Option<PathBuf>,
    keep: Option<usize>,
}

fn parse_args(argv: &[String]) -> Result<Args, BackupError> {
    let bad = |m: String| BackupError::Invalid(m);
    if argv.is_empty() {
        return Err(bad("missing command".into()));
    }
    let mut a = Args {
        command: argv[0].clone(),
        dest: None,
        name: None,
        includes: Vec::new(),
        excludes: Vec::new(),
        to: None,
        keep: None,
    };
    let mut i = 1;
    let take = |i: &mut usize| -> Result<String, BackupError> {
        *i += 1;
        argv.get(*i)
            .cloned()
            .ok_or_else(|| bad(format!("flag at position {} requires a value", *i - 1)))
    };
    while i < argv.len() {
        match argv[i].as_str() {
            "--dest" => a.dest = Some(PathBuf::from(take(&mut i)?)),
            "--name" => a.name = Some(take(&mut i)?),
            "--include" => a.includes.push(PathBuf::from(take(&mut i)?)),
            "--exclude" => a.excludes.push(take(&mut i)?),
            "--to" => a.to = Some(PathBuf::from(take(&mut i)?)),
            "--keep" => {
                let v = take(&mut i)?;
                a.keep = Some(
                    v.parse::<usize>()
                        .map_err(|_| bad(format!("--keep expects a number, got '{v}'")))?,
                );
            }
            other => return Err(bad(format!("unknown flag '{other}'"))),
        }
        i += 1;
    }
    if !matches!(
        a.command.as_str(),
        "create" | "list" | "verify" | "restore" | "prune"
    ) {
        return Err(bad(format!("unknown command '{}'", a.command)));
    }
    Ok(a)
}

fn run(argv: &[String]) -> Result<String, BackupError> {
    let a = parse_args(argv)?;
    let dest = a
        .dest
        .clone()
        .ok_or_else(|| BackupError::Invalid("--dest is required".into()))?;
    let store = BackupStore::new(&dest);
    match a.command.as_str() {
        "create" => {
            let name = a
                .name
                .clone()
                .ok_or_else(|| BackupError::Invalid("--name is required".into()))?;
            let excludes: Result<Vec<_>, _> = a
                .excludes
                .iter()
                .map(|p| glob::Pattern::new(p).map_err(|e| BackupError::Invalid(e.to_string())))
                .collect();
            let m = store.create(&name, &a.includes, &excludes?)?;
            Ok(format!(
                "created backup '{}' ({} files, {} bytes)\n",
                m.name, m.file_count, m.total_bytes
            ))
        }
        "list" => {
            let names = store.list()?;
            if names.is_empty() {
                Ok("(no backups)\n".into())
            } else {
                Ok(names.iter().map(|n| format!("{n}\n")).collect())
            }
        }
        "verify" => {
            let name = a
                .name
                .clone()
                .ok_or_else(|| BackupError::Invalid("--name is required".into()))?;
            store.verify(&name)?;
            Ok(format!("backup '{name}' verified OK\n"))
        }
        "restore" => {
            let name = a
                .name
                .clone()
                .ok_or_else(|| BackupError::Invalid("--name is required".into()))?;
            let to =
                a.to.clone()
                    .ok_or_else(|| BackupError::Invalid("--to is required".into()))?;
            let n = store.restore(&name, &to)?;
            Ok(format!("restored {n} files to {}\n", to.display()))
        }
        "prune" => {
            let keep = a
                .keep
                .ok_or_else(|| BackupError::Invalid("--keep is required".into()))?;
            let removed = store.prune(keep)?;
            if removed.is_empty() {
                Ok("nothing to prune\n".into())
            } else {
                Ok(format!("pruned: {}\n", removed.join(", ")))
            }
        }
        other => Err(BackupError::Invalid(format!("unknown command '{other}'"))),
    }
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() || argv.iter().any(|a| a == "-h" || a == "--help") {
        print_help();
        return ExitCode::SUCCESS;
    }
    match run(&argv) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("sigmaos_mintbackup: {e}");
            ExitCode::from(1)
        }
    }
}
