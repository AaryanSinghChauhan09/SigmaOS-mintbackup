# SigmaOS-mintbackup — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** Storage, Filesystems & Snapshots · **Maturity:** `Beta`

## 1. Current State & Contract

- **Description:** Mint-inspired backup: manifest-based file backup sets, snapshot create/list/verify, and retention pruning
- **Language / Scope:** `Rust` (2 source files, 504 non-empty LOC, 1 test files)
- **Provides:** `sigmaos-mintbackup`
- **Depends On:** None declared
- **Test Evidence:** cargo test: 17 tests (manifest lifecycle, tamper/missing detection, restore, prune, CLI failure paths); clippy -D warnings and fmt clean

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-mintbackup` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** Btrfs/ZFS snapshots, Snapper/Timeshift, Nix store immutability, Linux VFS/io_uring.
- **Debian / Stable Baseline:** Debian `btrfs-progs` / `e2fsprogs` / `cryptsetup` LUKS2 FHS & initramfs integration
- **Cross-Distro Inspiration:** Linux Mint `timeshift` Btrfs/rsync pre-upgrade snapshot policy and `mintstick` safe USB flashing
- **Domain Engineering Rule:** Default destructive disk operations to `--dry-run`; use temp-file + fsync + rename for metadata.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- Compression, remote destinations, and scheduled snapshot policies

### Phase 2 — Open-Source OS Parity & Hardening
- Add AAA tests for snapshot metadata, rollback recovery, and corrupt-state handling.
- Verify integration with `90-sigmaos-snapshot.hook` and bootloader recovery entries.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)
