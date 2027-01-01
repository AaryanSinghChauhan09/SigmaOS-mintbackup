# Changelog

## Unreleased

### Added

- Add scripts/build-deb.sh overlay packaging (2026-12-24, `1e08b32`)
- Implement manifest-based file backup store (2026-12-24, `1b1b975`)

### Changed

- build-deb.sh: SIGMAOS_DEB_ARCH cross-arch support (arm64/armhf/riscv64) (2027-01-01, `f1b3db7`)
- sync skills/ mirror with .agents canonical (2027-01-01, `f866cb6`)
- normalize payload permissions for lintian (dirs 755, files 644, bin dirs 755) (2026-12-30, `e6b6315`)
- regen supplementary skills — overlay .deb packaging contract (2026-12-30, `288f9ca`)
- add Pop!_OS and Bodhi Linux parity benchmarks (2026-12-24, `76ff4f8`)
- Track Cargo.lock for reproducible --locked overlay builds (2026-12-24, `5f08594`)
