# SigmaOS-mintbackup

Manifest-based file backup sets, snapshot create/list/verify, and retention pruning for SigmaOS.

- **Tests:** 17 passing tests (manifest lifecycle, tamper/missing detection, restore, prune, CLI failure paths); `cargo clippy -- -D warnings` & `cargo fmt --check` clean.
- **Safety:** `#![forbid(unsafe_code)]`, `GPL-3.0-or-later`.
- **Next Milestone:** Compression, remote destinations, and scheduled snapshot policies.
