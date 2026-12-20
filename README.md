<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="EuvCraft logo" height="140">

# EuvCraft

**Cross-platform 3D voxel sandbox built in pure Rust with Euv**

_Infinite streamed worlds · Procedural PBR materials · Desktop, mobile, and WebAssembly_

[![CI Status](https://img.shields.io/github/actions/workflow/status/vshengbro/euv-minecraft/pages.yml?style=flat-square&label=Pages)](https://github.com/vshengbro/euv-minecraft/actions)
[![Release](https://img.shields.io/github/v/release/vshengbro/euv-minecraft?style=flat-square)](https://github.com/vshengbro/euv-minecraft/releases)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](./LICENSE)

[Live Web Demo](https://vshengbro.github.io/euv-minecraft/) · [Releases](https://github.com/vshengbro/euv-minecraft/releases) · [Quick Start](#quick-start) · [Workspace Architecture](#workspace-architecture)

</div>

---

## Overview

EuvCraft is a native Rust voxel sandbox powered by the `euv` UI and rendering runtime. It streams infinite biome-driven chunks with procedural physically based materials, fluid and block physics, entity AI, spatial audio, adaptive touch controls, and responsive safe-area HUD layouts across desktop, mobile, and WebAssembly browsers.

```mermaid
flowchart LR
    App["src/app: native, mobile, web"] --> Scene["src/scene: game loop"]
    Scene --> World["src/world & src/physics"]
    Scene --> Input["src/input & src/ui"]
    World --> Mesh["src/mesh & src/render"]
    Mesh --> Euv["euv runtime"]
    Input --> Euv
```

---

## Quick Start

Ensure the `euv` workspace is checked out alongside this repository at `../euv`.

```sh
# Run desktop client
cargo run --release

# Run mobile layout preview
cargo run --release -- --mobile

# Run headless verification and tests
cargo run -- --headless
cargo test -- --test-threads=1
```

Prebuilt installers and packages for Windows, macOS, Linux, Android (`.apk`), iOS Simulator (`.app`), and WebAssembly are published on the [Releases](https://github.com/vshengbro/euv-minecraft/releases) page.

---

## Workspace Architecture

| Path                                  | Responsibility                                                             |
| :------------------------------------ | :------------------------------------------------------------------------- |
| `src/app/`                            | Native, mobile bridge, and WebAssembly entrypoints.                        |
| `src/world/`                          | Infinite chunk streaming, biomes, and world generation.                    |
| `src/block/`, `src/material/`         | Block definitions and procedural PBR material mappings.                    |
| `src/mesh/`, `src/render/`            | Chunk meshing, frustum culling, batching, and adaptive resolution budgets. |
| `src/physics/`, `src/player/`         | Fluid simulation, block physics, collision, and survival vitals.           |
| `src/mob/`, `src/avatar/`, `src/vfx/` | Entity AI, avatar rendering, and particle effects.                         |
| `src/input/`, `src/ui/`, `src/audio/` | Keyboard/mouse/touch controls, safe-area HUD, menus, and spatial audio.    |
| `src/scene/`, `src/atmosphere/`       | Scene orchestration, time of day, and weather transitions.                 |
| `scripts/ci/`                         | Signed Android APK and iOS Simulator `.app` bundle builders.               |
| `tests/`                              | Simulation, layout, input, and regression test suites.                     |

---

## Documentation

- [Live WebAssembly Build](https://vshengbro.github.io/euv-minecraft/)
- [Multi-Platform Releases](https://github.com/vshengbro/euv-minecraft/releases)
- [GitHub Actions Workflows](https://github.com/vshengbro/euv-minecraft/actions)

---

## Contributing

https://github.com/vshengbro/euv-minecraft/pulls

---

## License

MIT — see [LICENSE](./LICENSE).

---

## Contact

Maintained by [vshengbro](https://github.com/vshengbro).
