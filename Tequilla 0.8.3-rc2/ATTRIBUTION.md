# Additional V5 attribution

The underlying Tequila project is GPL-3.0-or-later by recompdev and its contributors; see its existing ATTRIBUTION.md, which remains in force. The direct donor source snapshot is [PascalVODKA](https://git.chea.to/cheato/pascalvodka), maintained by CheatoOfficial and contributors, ZIP Git commit `afd16edf841c1ed83dcba2f63bfc9c0b1880e996` (GPL-3.0-or-later per Cargo.toml, GPLv3 licence included). This revision was identified from the archived source ZIP's Git archive comment. Its complete credits are included as PASCALVODKA-CREDITS.md. Please preserve those credits and the existing file headers; the following is a file-level map rather than a claim of authorship.

| V5 path | Donor / change |
| --- | --- |
| crates/larp-gpu/src/ambient.rs | Direct adaptation of PascalVODKA's same path, 3,098 matching lines out of 3,113 V5 lines. Local changes include defaults and disabling unsupported hooks, not authorship of the lighting estimate. PascalVODKA credits ToLIMan's VIctory-Hydra (60d36c72), beloooo's VIctory-Belobug-AMD (06031237, 4f45ab88, cd9f78ce) and avatarmanz/VIctory-7900XTX (77137b9, 126acb3); retain these credits. |
| crates/larp-gpu/src/draw.rs | Adapted ambient/miss-layer/sky-miss/resolve logic from PascalVODKA draw.rs (including miss_layer, sky_miss_left_out, miss_replaced_here and ambient_in); new call-site wiring and local corner integration into Tequila. |
| crates/larp-gpu/src/pascal_corner.rs | Explicitly adapted from PascalVODKA meshemu.rs. PascalVODKA credits cicicitroen/pascal-gtx10 and 3amriiato/AMRIATO for corner meshes and indirect dispatch work. |
| crates/larp-gpu/src/pipeline/host.rs | MeshEmu reserved root DWORDs and layout adjustments; references donor meshemu::STEP_DWORDS. |
| crates/larp-gpu/src/pipeline.rs | Two Pascal-specific compute-program skips explicitly credited in the V5 code to PascalVODKA meshemu.rs; ambient role identification is local integration. |
| crates/larp-gpu/src/shader_replace.rs | Software miss path preservation based on PascalVODKA, adapted locally to Tequila's replacement selector. |
| crates/larp-shader/src/emit/rayquery.rs | Explicit adaptation of PascalVODKA synthetic_missed; related site lookup/cache identity in emit/sites.rs is integration into Tequila. |
| crates/larp-gpu/src/host.rs; crates/larp-gpu/src/lib.rs | Tequila-specific provider loading and module wiring; calls the separate MeshEmu ABI and does not implement its proxy in this patch. |
| apps/larp/build.rs; apps/larp/agility.def | Local Windows GNU linker export wiring. |
| crates/larp-shader/src/lib.rs; lib.v4; emit/rayquery.v4; emit/sites.v4 | V5 shader-source identity integration and retained earlier source versions used as fingerprint inputs; include these files when reviewing or applying. Exact earlier intermediate V4 history is not separately authenticated. |

The donor's source credits trace the external MeshEmu D3D12 proxy/converter back to JamieTheAnything's FF7:Rebirth Mesh-Shaderless patch, extended by cicicitroen and contributors, with overflow handling following lonewolf0622's DirectMesh. PascalVODKA's third-party/meshemu/README.md states that its MeshEmu source is based on cicicitroen/pascal-gtx10 commit 00422be9. The source-only diff does not contain or redistribute the external proxy binary.

Please also consult the donor's full credits and source headers for inherited attribution and licences. This map was verified against the source files and their comments, not a forensic authorship audit of every inherited commit.
