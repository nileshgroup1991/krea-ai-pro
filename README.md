<h1 align="center">Krea AI Pro - Generative Image and Video Studio for Windows 10/11</h1>

<p align="center"><i>Krea AI Pro runs text-to-image, text-to-video, upscaling, and real-time style editing on the local GPU. This page documents the render modes, config paths, CLI flags, shortcuts, and Windows-specific fixes that studio operators and technical artists actually look up.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2b8a3e?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Krea AI Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://nileshgroup1991.github.io/krea-ai-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Krea AI Pro is a desktop generation suite for Windows that combines diffusion-based image and video synthesis with a real-time canvas for iterative style work. It installs as a single application with an optional headless helper binary for batch jobs.

### What It Does

Generates images from text prompts, extends prompts into short video clips, upscales existing artwork to 4K, and applies live style transfers that update as the canvas is edited. Outputs are written to per-project folders with embedded prompt metadata for round-tripping.

### Who It Is For

Concept artists, marketing designers, and pipeline engineers who need reproducible generation runs on their own hardware rather than a browser tab. The CLI path is aimed at teams that schedule batch jobs or integrate generation into a build step.

### What Ships in the Build

The installer deploys the main GUI executable, the `krea-cli.exe` helper, a bundled CoreML/ONNX runtime, and default model manifests. Model weights are downloaded on first launch unless a shared `%PROGRAMDATA%` cache is present.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 6-core x64, AVX2 | 12-core x64, AVX-512 |
| RAM | 16 GB | 32 GB or more |
| GPU / Display | DirectX 12 GPU, 4 GB VRAM | NVIDIA RTX 30-series, 12 GB VRAM |
| Storage | 40 GB free SSD | 150 GB NVMe for model cache |
| Model Cache | 8 GB download quota | 60 GB for full SDXL + video pack |

## Key Features

* **Text-to-Image Generation** , renders 1024x1024 stills from a prompt with adjustable sampler steps and seed pinning.
* **Text-to-Video Clips** , produces 2 to 8 second MP4 clips with per-frame seed control and frame interpolation.
* **Upscale and Enhance** , scales inputs up to 4x with a tiled upscaler that reports VRAM headroom per tile.
* **Real-Time Style Canvas** , applies a reference style to a live canvas and updates on each brush stroke.
* **Batch Queue** , processes prompt lists from a CSV file and writes outputs to a numbered sequence folder.
* **Prompt Lock and Seed Control** , duplicates a generation run exactly by pinning seed, sampler, and model hash.
* **Inpainting and Outpainting** , masks regions for redraw and extends canvas beyond original bounds.
* **CLI Helper Binary** , runs headless generation on a schedule or from scripts without launching the GUI.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\KreaAIPro\config.json` | Active user settings, sampler defaults, and UI state |
| `%LOCALAPPDATA%\KreaAIPro\logs\` | Rolling app logs, one file per session |
| `%APPDATA%\KreaAIPro\presets\` | Saved style presets and prompt templates |
| `%LOCALAPPDATA%\KreaAIPro\cache\models\` | Per-user model weight cache |
| `%PROGRAMDATA%\KreaAIPro\models\` | Shared machine-wide model cache, read by all users |
| `%LOCALAPPDATA%\KreaAIPro\projects\` | Default output folder for generated images and clips |

| Setting | Default | Notes |
|---------|---------|-------|
| Output resolution | 1024x1024 | Snapped to nearest multiple of 64 |
| Sampler steps | 28 | Range 8 to 80, higher = slower and more detail |
| VAE tiling | Auto | Override for low-VRAM GPUs to force 512px tiles |
| Update channel | Stable | Switch to Beta to receive early model packs |
| Telemetry | Off | Local-only by default; must be enabled explicitly |
| Log level | Info | Set to Debug for sampler and VRAM tracing |
| Start with Windows | Disabled | Toggle in Settings > General > Startup |
| GPU device | Auto | Pin an adapter when running multi-GPU rigs |

## Mode Comparison

| Mode | Primary Use | Peak VRAM | Throughput (approx) | When to Pick |
|------|-------------|-----------|---------------------|--------------|
| Image (SDXL) | Stills, key art | 8 GB | 4.2 images/min on RTX 4070 | Default for print and web assets |
| Video (SVD) | Short clips | 12 GB | 0.04 clips/min, 4s clip | When motion is required |
| Upscale 4x | Existing artwork | 6 GB | 1.8 tiles/min at 1024px | Enlarging client-supplied files |
| Realtime Canvas | Style exploration | 10 GB | 18 fps preview | Concept iteration before final render |
| Batch CLI | Scheduled runs | Configurable | 3.6 images/min headless | Overnight or pipeline jobs |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Generate with current prompt | `Ctrl+Enter` |
| Cancel running job | `Esc` |
| Open batch queue panel | `Ctrl+Q` |
| Duplicate seed to clipboard | `Ctrl+Shift+C` |
| Toggle realtime preview | `Ctrl+R` |
| Cycle sampler preset | `Ctrl+Tab` |
| Insert prompt template | `Ctrl+Shift+T` |
| Export selection as PNG | `Ctrl+Shift+E` |
| Zoom canvas to fit | `Ctrl+0` |
| Show VRAM meter overlay | `` Ctrl+` `` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--prompt` | `"text"` | Inline prompt string for a single generation |
| `--model` | `<name>` | Select model pack, e.g. `sdxl-base`, `svd-xt` |
| `--steps` | `<int>` | Override sampler step count |
| `--seed` | `<int>` | Pin seed for reproducible output |
| `--mode` | `image` \| `video` \| `upscale` | Choose render mode |
| `--out` | `<path>` | Output directory, defaults to project path |
| `--batch` | `<csv>` | Run a prompt list from CSV |
| `--log-level` | `info` \| `debug` \| `warn` | Set log verbosity for the run |
| `--gpu` | `<index>` | Pin the CLI to a specific GPU adapter |

```
krea-cli.exe --mode image --prompt "concept art of a harbor at dusk" --model sdxl-base --steps 32 --seed 1042 --out "D:\renders\project-07"
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Generation completed successfully |
| 2 | Invalid arguments or missing required flag |
| 4 | Model pack not found or corrupted |
| 8 | VRAM allocation failed during render |
| 16 | Output path not writable |

## Troubleshooting

### Generation stalls at "Loading model"

First launch appears frozen while the model pack downloads or verifies.

1. Check `%LOCALAPPDATA%\KreaAIPro\logs\` for the last cache line.
2. Confirm the model manifest hash matches by running `krea-cli.exe --mode image --model <name> --verify-only`.
3. If the shared `%PROGRAMDATA%` cache exists but is stale, delete the failing pack folder and re-download.
4. Temporarily switch to a smaller model pack to confirm network or disk is issuing.

### Render aborts with exit code 8

VRAM allocation fails mid-render, usually on high resolutions or video mode.

1. Open Settings > Performance and enable VAE tiling.
2. Drop output resolution by one step (e.g., 1024 to 896).
3. Close other GPU consumers (browser hardware acceleration, game overlays).
4. If the rig has integrated plus discrete GPUs, pin the discrete adapter under GPU device.

### Realtime canvas preview lags or desyncs

Style preview falls behind brush strokes on lower-end GPUs.

1. Reduce canvas preview resolution under Settings > Realtime.
2. Disable the VRAM meter overlay shortcut if unused.
3. Switch sampler preset to a lighter option via `Ctrl+Tab`.
4. Confirm the GPU driver is a Game Ready / Studio driver from the last 6 months.

### CLI generates but GUI export fails

Terminal runs succeed while export from the GUI returns an empty file.

1. Confirm the project folder is not read-only or synced by OneDrive with active locks.
2. Re-run `Ctrl+Shift+E` export to a plain `D:\` directory to isolate sync issues.
3. Check log level is set to Debug and inspect the export line in the current session log.

## FAQ

### Can Krea AI Pro run fully offline after models are downloaded?

Yes. The model cache lives under `%LOCALAPPDATA%\KreaAIPro\cache\models\` or the shared `%PROGRAMDATA%` location. Once packs are present, generation, upscaling, and the CLI run without network access.

### Does the realtime canvas count against the same VRAM budget as a final render?

Yes, but realtime preview uses a lower internal resolution and streams tiles to the GPU. If preview works but final renders fail with code 8, lower the final output resolution or enable VAE tiling.

### Can two users on the same Windows machine share one model cache?

Yes, if the shared cache is populated under `%PROGRAMDATA%\KreaAIPro\models\`. Each user still keeps an isolated config, presets, and project folder, so seeds and settings do not leak between accounts.

## Notes

Krea AI Pro is a commercial product of Krea AI. Windows, DirectX, NVIDIA, and ONNX are trademarks of their respective owners. Model packs and availability of specific modes are governed by your Krea AI Pro license tier.