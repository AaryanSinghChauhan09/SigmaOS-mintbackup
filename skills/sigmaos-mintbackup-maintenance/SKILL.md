---
name: sigmaos-mintbackup-maintenance
description: Maintenance rules, current status, competitor gap analysis, and verification gates for SigmaOS-mintbackup.
---

# SigmaOS-mintbackup — Component Maintenance Skill

Use this skill whenever modifying `SigmaOS-mintbackup` code, tests, manifests, or documentation.

## 1. Component Identity

| Field | Value |
|-------|-------|
| **Name** | `SigmaOS-mintbackup` |
| **Kebab** | `mintbackup` |
| **Description** | Manifest-based file backup sets, snapshot create/list/verify, retention pruning |
| **Version** | 0.1.0 |
| **Kind** | component |
| **Category** | System |
| **Language** | rust |
| **License** | GPL-3.0-or-later |
| **Tier** | Tier 2 |
| **Provides** | sigmaos-mintbackup |
| **Depends on** | None declared |

## 2. Current Status

- **Working State:** Implemented — see `src/lib.rs` + `src/main.rs`; domain logic is real, not scaffold.
- **Maturity:** Beta
- **Test Evidence:** 17 tests (manifest lifecycle, tamper/missing detection, restore, prune, CLI failure paths); fmt/clippy clean.
- **Next Milestone:** Compression, remote destinations, and scheduled snapshot policies
- **CI Workflows:** see `.github/workflows/`
- **Git State:** `main`, pushed to origin.

## 3. Rules & Guidelines

### 3.1 Non-Negotiable Directives (all SigmaOS repos)

- **SigmaOS Identity Only:** No upstream distro names, trademarks, or project references in shipped code, CLI output, comments, or UI strings. Internal skills and gap matrices may name competitors for benchmarking only.
- **No Demo, No Stub:** Every scaffold, `todo!()`, `unimplemented!()`, or dummy output must be real, tested, production-ready code before the work is considered done.
- **No Unsafe Code:** Rust crates enforce `#![forbid(unsafe_code)]` at the crate root. Exceptions only for kernel/driver/FFI crates with explicit, justified, reviewed `unsafe` blocks.
- **GPL-3.0-or-later:** All SigmaOS components carry `GPL-3.0-or-later`. Never introduce an incompatible license or strip license headers.
- **Zero Hardcoded Secrets:** No API keys, tokens, passwords, or private keys in source, configuration files, or logs.

### 3.2 Component-Specific Rules

- **Manifest integrity:** every snapshot carries a manifest; verify must detect tampering and missing files, never silently skip.
- **Retention safety:** prune only removes snapshots older than the retention policy; dry-run is the default for destructive ops.
- **Path safety:** reject `..` traversal and absolute-path escapes in manifest entries.

### 3.3 Build & Test Commands

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

Gates are offline-safe. AAA pattern mandatory for new tests; failure/malformed-input paths must be covered.

### 3.4 Competitor Gap Analysis

| Capability | Reference (Timeshift, Snapper, restic, borg, Deja Dup) | SigmaOS-mintbackup |
|---|---|---|
| Snapshot create/list/verify | timeshift/borg | implemented | 17 tests |
| Retention pruning | snapper/timeshift | implemented | prune covered |
| Compression | borg/restic | missing | next milestone |
| Remote destinations | restic/borg | missing | next milestone |

### 3.5 Security & Documentation Notes

- Fail-fast errors; no silent fallback to insecure defaults.
- Destructive operations default to dry-run where applicable.
- Docs live in `README.md` + GitHub Wiki; keep `docs/` minimal.

## 4. Verification Checklist Before Commit

- [ ] `cargo fmt --all -- --check` clean
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` clean
- [ ] `cargo test` green (AAA tests for every new path)
- [ ] `COMPONENT.toml` maturity/test_evidence updated
- [ ] `STATUS.md` / `AI-AGENT-STATUS.md` regenerated
- [ ] Commit on `main`, push `origin main`
