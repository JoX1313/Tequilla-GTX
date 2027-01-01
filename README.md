# GTX 1070 • Tequila Classic • source review

Two independent patches for recompdev/tequila. Choose one in a clean checkout of its base. Do not stack them. No game files, compiled shaders, EXE, DLL, personal settings or cache are included.

| Patch | Exact upstream base |
| --- | --- |
| V6/Tequila-V6-v1.0.0.diff | e5ae11a553eb8b06925acf306d99958245f9bce5 (1.0.0) |
| V5/Tequila-V5-v0.8.3-rc2-source.diff | e515ed9000f29352804044d8583a8ad1d75786b0 (0.8.3-rc2) |

Both patches passed git apply --check on their respective bases. Applying V6 reproduced the archived V6 Tequila source tree byte for byte (17 changed or new files). In a clean 1.0.0 checkout run

    git apply --check /path/to/V6/Tequila-V6-v1.0.0.diff
    git apply /path/to/V6/Tequila-V6-v1.0.0.diff

V6/BUILD.txt assumes the patched checkout is placed at V6/Tequila alongside the supporting sources. MeshEmu requires a separate build. See MeshEmu/README.md. The shadow build scripts need the original replacement directory produced by the engine build. Run them in a dedicated output folder. Do not use a live cache as the output directory.

## Provenance and comparison with PR #326

V6 ports the V5 Pascal changes onto Classic 1.0.0. See V5/ATTRIBUTION.md for the donor revision, file-level map and contributors, and V5/PASCALVODKA-CREDITS.md for the inherited credits. V6/ATTRIBUTION.md is upstream Tequila's attribution.

- PascalVODKA (CheatoOfficial and contributors) supplied the adapted ambient lighting, draw and miss handling, synthetic ray misses, corner mesh path, compute skips and replacement selection logic. V6/PascalShadows contains the five adapted shadow programs and shared trace include from PascalVODKA shaders/replace plus packaging scripts. V6/MeshEmu includes the external provider sources and third-party notices. Preserve the upstream credits and headers.
- Local integration includes provider selection for desktop GTX 1070 (10de:1b81), root budget and draw wiring, GNU exports, packaging and shader fingerprints. Some rendering changes are global. Do not enable this patch wholesale for other GPUs. The .v4 files in V6 are pristine 1.0.0 source inputs kept for the common fingerprint. Changed RT entries hash their own sources. Startup pipeline work can still recur.
- The V6-only mouselook.rs smoothing experiment is separate from rendering. Exclude that file for graphics-only review or create V6-RAW.txt beside the executable before launch. check.rs tests the split function only.
- For comparison with https://github.com/recompdev/tequila/pull/326 look at geometry visibility, indirect lighting and reflections separately. Synthetic misses and estimated lighting do not demonstrate correct reflections. No controlled PR comparison has been performed.

## Hardware evidence

V5/GTX1070-report.md and V5/session-1-excerpts.log are from the 0.8.3-rc2 Pascal V5 run. MeshEmu reported support. The diffuse resolve was logged as skipped. The user observed restored world visibility with V5. The log does not isolate which change restored it.

Before installing V6, the user's 1.0.0 screenshot showed a blank world with the HUD still visible, 1280x720 to 1920x1080, 31 real FPS and 92 displayed with FG 3x. After installing V6 the user reported shader preparation starting again. No V6 runtime report or confirmed rendering outcome is available in this package. No claim of support across all GTX 10 cards.
