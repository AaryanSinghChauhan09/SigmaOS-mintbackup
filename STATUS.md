# SigmaOS-mintbackup — Status

Manifest-based file backup for SigmaOS. A backup is `<dest>/<name>/`
with a `files/` payload tree and `manifest.json` recording every file's
size + SHA-256. File-level only — no filesystem snapshots.

## Implemented

- `BackupStore`: `create` (multi-include, glob excludes, name
  traversal-safe), `list`, `manifest`, `verify` (re-hash, reports
  missing/changed), `restore` (refuses non-empty targets), `prune`
  (keep-N, name-sorted).
- CLI `sigmaos_mintbackup`: `create`, `list`, `verify`, `restore`,
  `prune --keep N`.
- Verified end-to-end: create → verify → restore produces a
  byte-identical tree (`diff -r` clean).

## Verification

- `cargo test` — 17 tests pass (lifecycle, excludes, tamper + missing
  detection, traversal rejection, CLI failure paths).
- `cargo clippy --all-targets --all-features -- -D warnings` clean.
- `cargo fmt --all -- --check` clean.

## Semantics

- Names must be a single path component; backups sort by name so
  zero-padded names (`snap-001`) give chronological `prune` order.
- Symlinks and special files are skipped; only regular files are
  recorded.
- `restore` writes under `<to>/files/`, mirroring the store layout.

## Next milestone

Compression, remote/encrypted destinations, and scheduled snapshot
policies (ties into SigmaOS-mintupdate's lifecycle model).

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Beta`
- **Next milestone:** Compression, remote destinations, and scheduled snapshot policies
- **Test evidence:** cargo test: 17 tests (manifest lifecycle, tamper/missing detection, restore, prune, CLI failure paths); clippy -D warnings and fmt clean
- Declared next milestone: Compression, remote destinations, and scheduled snapshot policies
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
