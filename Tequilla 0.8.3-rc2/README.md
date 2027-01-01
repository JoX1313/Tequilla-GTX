# Tequila Classic / Pascal V5 – source review handoff

This is a historical, source-only reconstruction of the existing V5 archive, not a new build or a claim that the fix is suitable for every GTX card.

## Exact base and verification

- Upstream Tequila release-candidate commit: [e515ed9000f29352804044d8583a8ad1d75786b0](https://github.com/recompdev/tequila/commit/e515ed9000f29352804044d8583a8ad1d75786b0) (`chore(release): prepare v0.8.3-rc2`).
- The merge commit [fc524cf3ab1e425be12b69998a1c1b8ab6bfa533](https://github.com/recompdev/tequila/commit/fc524cf3ab1e425be12b69998a1c1b8ab6bfa533) has the identical tree (`2fd0047c949303bcdf69f2cb005be3dc5908d18f`). The saved V5 launcher diagnostics also identify the e515ed9000f2 build.
- All 3,395 unchanged recorded archive files match upstream Git blob hashes. Of the 14 modified files, four Windows command scripts differ only in newline encoding and are excluded. The six added source files are included, including three .v4 baseline files consumed by the shader source fingerprint implementation. No tracked files were removed.
- The resulting patch covers **16 files**. `git apply --check` and `git apply` succeeded against the exact upstream file contents, and the 16 resulting files matched the saved V5 source byte-for-byte. The rest of the archive was checked via Git hashes.
- No Windows runtime build, fresh hardware test, or current-v1.0.0 rebase was performed. No installation or shader cache was touched.

For review in a disposable checkout of that specific commit:
```sh
git checkout --detach e515ed9000f29352804044d8583a8ad1d75786b0
git apply --check /path/to/Tequila-V5-v0.8.3-rc2-source.diff
git apply /path/to/Tequila-V5-v0.8.3-rc2-source.diff
```

This patch is not a standalone runnable package. The external MeshEmu provider (application-private `pascal-provider/d3d12.dll` and `meshemu/` runtime) is an additional dependency referenced by V5's provider-loading code. No provider binaries, game files, caches, or compiled shaders are distributed here. Its source is in PascalVODKA's `third-party/meshemu/` at the revision listed in ATTRIBUTION.md. Exact provenance of the provider binary used in the test was not independently verified.

## What to compare

- Mesh translation/provider and indirect mesh corner path: `host.rs`, `pascal_corner.rs`, mesh-root budget and indirect draw changes. In code the default provider selection is specific to the GTX 1070 device ID; do not infer support for all GTX cards.
- Lighting and RT-independent translation: `ambient.rs`, draw-side calls, fallback pipeline/shader selection, and synthetic misses in `rayquery.rs`/ `sites.rs`. The logged V5 diffuse resolve was **skipped**, not proven active.
- Shader fingerprint bookkeeping: `lib.rs`, `sites.rs` and the three .v4 files; intended to isolate modified RT sources rather than invalidate all previous V4 translations. Cache compatibility was not tested; switching builds can still require shader recompilation.
- [Upstream PR #326](https://github.com/recompdev/tequila/pull/326) is separate. Its file list overlaps V5 in eight paths (GPU draw, host, lib, pipeline, pipeline/host, shader_replace; shader emit/rayquery and sites). It uses estimated lighting in a different module, `estimate.rs`, and reports tests on GTX 1660 SUPER, not this GTX 1070. PR author notes one-time shader rebuilding. Do not treat either implementation as equivalent or install them together without review.

See ATTRIBUTION.md for source lineage and GTX1070-report.md for the selected, privacy-minimized hardware report. The GPL licence is included. This package has not been posted or sent to anyone.
