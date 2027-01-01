# GTX 1070 – V5 diagnostic summary

Source: saved Tequila support bundle generated 2026-12-29 23:00:01 UTC. Restricted to its V5 session (session 1); other sessions in the original bundle were V3 or earlier. This is a privacy-minimized report derived from the actual bundle, not a new benchmark.

| Field | Verified value |
| --- | --- |
| Engine build | 0.8.3-rc2-pascal-v5 |
| Launcher build | e515ed9000f2-20261229131805 |
| Renderer | Classic |
| GPU | NVIDIA GeForce GTX 1070, 8067 MiB VRAM |
| Driver | 582.78 |
| CPU | Intel Core i5-11400F @ 2.60 GHz (12 threads) |
| RAM | 16220 MiB |
| OS | Windows 11, build 26100 |
| ReBAR | False |
| Resolution (bundle settings and startup log) | 1280 × 720 |
| Upscaler | FSR Balanced (startup confirmed FSR) |
| FG | xess configured; startup log says FG off at start. Actual multiplier later in this session not established. |
| Texture detail | 1 level down |
| Ray reconstruction | Off |
| Draw scale / crowds / traffic | 20% / 10% / 10% |
| Run duration (log timestamps) | ~12 min 46 sec |
| Session end | Game stopped, exit code 0x00000001 (cause unverified) |

Selected V5 log evidence, excluding local paths:

```
INFO tequila: tequila build version="0.8.3-rc2" build="TEQUILA-BUILD-ID:0.8.3-rc2-pascal-v5;"
INFO larp_gpu::host: Pascal test: MeshEmu device feature query support=Some(true)
WARN larp_gpu::draw: Pascal v5 diffuse resolve skipped
```

The V5 session also records numerous frame-interval threshold warnings; a frame-time summary or measured native FPS is not available here. Do not infer frame generation performance from the frame cap or the settings field.

Separate user-reported observations: the world/textures became visible with the modified build; WASD movement felt smooth at 1920×1080, but fast mouse turns still stuttered. This does not constitute a controlled 1080p V5 benchmark; the saved V5 session above used 720p. No other GTX model was tested or verified.

Remaining useful experiment, if the existing build is still installed: same location, camera movement, resolution and graphics settings with FG disabled versus enabled, logging actual/native and generated FPS plus stutter; record build ID and settings. Do not reinstall, reset or rebuild shaders just for this report. A current-bundle export is optional if a maintainer needs the full raw logs; review for personal identifiers before sharing. No raw user paths, hardware serials, save IDs or account details are included here.
