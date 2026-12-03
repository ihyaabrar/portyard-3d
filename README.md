<div align="center">

# PORTYARD 3D

**A real-time 3D port and warehouse logistics simulation, written in Rust and running in the browser.**

Ships berth, cranes unload containers, trucks devan them at the loading bay, forklifts stack pallets into racks, and a rail truck, an RMG crane and a freight train carry them on. Every pallet keeps a manifest entry you can trace from ship to train.

[![Rust](https://img.shields.io/badge/Rust-stable-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Bevy](https://img.shields.io/badge/Bevy-0.20.1-232326)](https://bevyengine.org/)
[![WebAssembly](https://img.shields.io/badge/WebAssembly-WebGL2-654ff0?logo=webassembly&logoColor=white)](https://webassembly.org/)
[![Deploy](https://github.com/ihyaabrar/portyard-3d/actions/workflows/deploy.yml/badge.svg)](https://github.com/ihyaabrar/portyard-3d/actions/workflows/deploy.yml)

**[Open the live demo](https://ihyaabrar.github.io/portyard-3d/)**

![Overview of the yard by day, with the telemetry panel and a selected reefer truck](docs/screenshots/overview-day.jpg)

</div>

---

## Contents

- [What you can do](#what-you-can-do)
- [Screenshots](#screenshots)
- [The yard](#the-yard)
- [Controls](#controls)
- [Getting started](#getting-started)
- [How it works](#how-it-works)
- [Performance](#performance)
- [Project structure](#project-structure)
- [Known limitations](#known-limitations)
- [Ringkasan (Bahasa Indonesia)](#ringkasan-bahasa-indonesia)

## What you can do

- **Watch the whole chain run on its own.** Nothing is scripted to a timeline: each vehicle is a small state machine that waits for the others, yields at crossings and picks the next job from the rack registry.
- **Follow any vehicle.** Click it in the 3D view, on the yard map or in the fleet list. The camera keeps it framed and, when it drives into the assembly plant, cold store or dispatch warehouse, cuts the building away so you still see it inside.
- **Trace cargo.** The manifest ledger shows where every container, pallet, oil drum and bulk load is, who holds it and where it is going. Export it, or the activity log, as CSV.
- **Run the yard.** Pause, change speed from `0.5x` to `4x`, switch between inbound unloading and outbound dispatch, call the next truck, clear the racks or reset everything.
- **Change the time of day.** Day, Sunset and Night blend over about 1.5 seconds; floodlights, beacons and lamps glow at night.
- **Use it in English or Indonesian.** The whole HUD, including status lines and log messages, switches language.

## Screenshots

| Port at sunset | Night shift |
| --- | --- |
| ![STS cranes unloading the container ship at sunset](docs/screenshots/port-sunset.jpg) | ![The yard at night with floodlights on](docs/screenshots/overview-night.jpg) |

| Loading bay | |
| --- | --- |
| ![A forklift unloading pallets from the flatbed truck](docs/screenshots/loading-bay.jpg) | The flatbed opens its sideboard and two counterbalance forklifts carry the pallets into a 24-slot, 3-tier rack. Rack slot codes (`A1-B1-L1` ... `B2-B2-L3`), container codes and number plates are lettered on the models. |

## The yard

| Unit | Role |
| --- | --- |
| `SHIP-01` | 42 m container ship that sails in with a harbour tug, berths, and leaves once unloaded |
| `STS-01`, `STS-02` | Ship-to-shore gantry cranes that land the ship's containers on the quay yard; they wait over the quay while no ship is alongside |
| `TRK-01` ... | Flatbed trucks that devan a landed container at the loading bay; a new one arrives after each delivery |
| `FL-01`, `FL-02` | Counterbalance forklifts storing pallets in the racks (inbound) or dispatching them (outbound) |
| `RAIL-TRK-01` | Shuttle truck moving stored pallets from the warehouse to the rail platform |
| `RMG-01` | Rail-mounted gantry crane loading the platform pallets onto the train |
| `TRAIN-01` | Freight train with flatcars and an oil tank car, filled by the oil terminal's loading arm |
| `TANKER-01` | Fuel tanker running between the fuel depot, the oil terminal and the factory |
| `REEFER-01` | Refrigerated truck that drives into the cold store and on to the dispatch warehouse |
| `VAN-01` | Parts van running from the assembly plant's shutter door to the dispatch warehouse |

Around them: the main warehouse, a weighbridge gatehouse, a port control tower with radar, an assembly plant with silos, cold storage, a customs HQ, a fuel depot with solar arrays, the dispatch warehouse, a lighthouse on the breakwater, roads with kerbs, signs and street lights, and an animated sea.

## Controls

| Input | Action |
| --- | --- |
| Left drag / one finger | Orbit |
| Right drag / two-finger drag | Pan (stops following) |
| Wheel / pinch | Zoom |
| Click / tap | Select an object and show its info card |
| `Space` | Pause or resume |
| `1` ... `6` | Camera presets: Overview, Port & Ship, Loading Bay, Warehouse, Forklift, Truck |
| `I` | Show or hide the telemetry panel |
| `?` | Keyboard help |
| `Esc` | Close dialogs |

## Getting started

You need stable Rust with the WebAssembly target and [Trunk](https://trunkrs.dev/) 0.22:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.22.2 --locked
```

Run a dev server with live reload on http://127.0.0.1:8080:

```bash
trunk serve
```

Or build the optimised release into `dist/` and serve it with any static server:

```bash
trunk build --release
python -m http.server 8080 --bind 127.0.0.1 --directory dist
```

> **First load is slow on integrated GPUs.** The browser compiles the GPU shaders on the first visit, which can take up to a minute or two on Intel graphics through ANGLE. The loading screen stays up until frames flow smoothly; later visits use the browser's shader cache and open in seconds.

### Tests and lints

Unit tests and clippy run natively. CI runs both before every deploy.

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

The first native build compiles all of Bevy and takes a while. On Linux, Bevy needs `libasound2-dev` and `libudev-dev`.

### Deployment

Every push to `main` runs [`.github/workflows/deploy.yml`](.github/workflows/deploy.yml): clippy and tests, a release build with Trunk 0.22.2, then a GitHub Pages deploy.

## How it works

**One Bevy app, one HTML page.** Bevy renders the 3D scene into a `<canvas>` through WebGL2. The HUD is plain HTML, CSS and JavaScript, so no Bevy UI, text or font code ships in the WebAssembly binary.

**A small bridge between them.** JavaScript calls exported functions (`sim_set_paused`, `sim_follow_vehicle`, `sim_reset_yard`, ...) that push commands into a queue the simulation drains each frame. Eight times a second the simulation writes a JSON telemetry snapshot to a hidden DOM node, and the HUD reads it, updating only the elements whose values changed. The snapshot also carries the engine's own state (paused, speed, camera, follow target), so the buttons always match what the simulation is doing.

**Procedural everything.** There are no model, texture or font files.
- Vehicles and building details are built from primitives merged into vertex-coloured meshes (`meshkit.rs`): chamfered boxes, hull bands for the ship and tug, wheels with lug nuts, ribbed containers.
- Lettering (container codes, plates, slot labels, building names) is drawn from a built-in 5x7 bitmap font into small textures (`labels.rs`).
- Road and concrete surfaces use procedurally generated textures.

**Vehicles that behave.** Each vehicle drives with kinematic acceleration and braking, looks ahead along its lane, yields to whatever is in front and breaks mutual waits. Wheels roll without slipping, garage doors coil up when a vehicle comes close, and the STS and RMG cranes, the truck sideboard and the forklift masts are animated parts of their state machines.

**A camera that stays useful.** The orbit camera eases between presets, follows vehicles, and never ends up inside a solid building. While it follows a vehicle into one, that building is cut away.

## Performance

The scene targets laptops with integrated graphics. Measured on Intel UHD Graphics (ANGLE / Direct3D 11) at 1482x837, daytime overview:

| Change | FPS | 95th-percentile frame |
| --- | --- | --- |
| Baseline | 19.6 | 67 ms |
| MSAA off, bloom skipped by day, thin meshes out of the shadow pass, lighter sea | 30.0 | 50 ms |
| Static batching: 336 scenery meshes merged into 59 draws | 33.0 | 34 ms |

Other choices that keep it light:
- **Faster first load.** Shader cold-compile time went from about 90 s to about 28 s on the same machine. To get there, the scene uses a single-tap hardware shadow filter, has no normal maps, uses blended rather than masked labels, and keeps few material variants.
- **Smaller download.** The size-first release profile (`opt-level = "z"`, LTO, `panic = "abort"`), `wasm-opt`, and a trimmed Bevy feature list bring the WebAssembly binary to about 15 MB raw, 5 MB gzip and 3.6 MB brotli.
- **Lean telemetry.** It is throttled to 8 Hz, and the HUD only touches DOM nodes whose content changed.

## Project structure

```text
├── Cargo.toml                 # Bevy 0.20.1 with a trimmed feature set, size-first release profile
├── Trunk.toml                 # Trunk build and dev server
├── index.html                 # HTML shell: canvas, HUD, overlays; Trunk asset links
├── web/
│   ├── styles.css             # HUD styles (light theme, responsive, reduced motion)
│   └── ui.js                  # EN/ID HUD controller, yard map, manifest, CSV export, bridge
├── docs/screenshots/          # Images used in this README
└── src/
    ├── main.rs                # App setup and window bound to #sim-canvas
    ├── bridge.rs              # JS <-> Rust command queue, telemetry JSON, wasm-bindgen exports
    ├── camera.rs              # Orbit / pan / zoom, presets, follow, keep-out-of-buildings
    ├── physics.rs             # Kinematic driving, look-ahead yielding, deadlock breaker
    ├── picking.rs             # Click / tap picking, building boxes, selection card
    ├── manifest.rs            # Cargo manifest ledger
    ├── meshkit.rs             # Procedural mesh kit: merged vertex-coloured parts, hulls, wheels
    ├── labels.rs              # 5x7 bitmap-font lettering on textured quads
    ├── simulation/mod.rs      # SimConfig, telemetry, KPIs, command handling
    ├── cargo/mod.rs           # Pallets and their four payload types
    ├── environment/
    │   ├── mod.rs             # Lighting modes, clouds, flat-mesh shadow skip
    │   ├── batching.rs        # One-shot static mesh batching per material and map cell
    │   ├── ground.rs          # Sea, quay, roads and road furniture, trees, container yard
    │   ├── warehouse.rs       # Main warehouse and gatehouse
    │   ├── buildings.rs       # Tower, plant, cold store, HQ, fuel depot, dispatch, lighthouse; garage doors, cutaway
    │   ├── building_details.rs# Facade detail, rooftop plant, parked cars, factory shutters
    │   ├── rail_station.rs    # Rail station, RMG-01, oil terminal
    │   ├── racks.rs           # 24-slot, 3-tier rack registry
    │   ├── effects.rs         # Smoke and ship wake
    │   └── textures.rs        # Procedural surface textures
    └── vehicles/
        ├── mod.rs             # Vehicle plugin, wheel spin, beacons, number plates
        ├── ship.rs            # Container ship, tug, buoys
        ├── crane.rs           # STS gantry cranes
        ├── truck.rs           # Flatbed truck and unloading cycle
        ├── forklift.rs        # Forklifts and rack stacking
        ├── train.rs           # Freight train and loading cycle
        └── traffic.rs         # REEFER-01, TANKER-01, RAIL-TRK-01, VAN-01
```

## Known limitations

- On a cold browser cache, the first visit spends most of its loading time compiling shaders, especially on integrated GPUs.
- The flatbed truck is not part of the collision system, and forklifts resolve a mutual wait by entity order rather than by right of way.
- The Warehouse camera preset can frame the warehouse wall instead of the racks.
- On phones around 375 px wide, the selection card can sit under the bottom control bar.
- Container code labels are still separate transparent draws (about 80 on the quay).

## Ringkasan (Bahasa Indonesia)

PORTYARD 3D adalah simulasi logistik pelabuhan dan gudang 3D yang ditulis dengan Rust (Bevy 0.20) dan berjalan di browser lewat WebAssembly. Kapal sandar, crane STS menurunkan kontainer, truk membongkarnya di loading bay, forklift menyusun palet ke rak, lalu truk shuttle, crane RMG dan kereta barang membawanya keluar. Setiap palet tercatat di manifest dan bisa dilacak dari kapal sampai kereta.

- **Demo:** <https://ihyaabrar.github.io/portyard-3d/>
- **Jalankan lokal:** `trunk serve`, lalu buka http://127.0.0.1:8080
- **Bahasa HUD:** tombol `EN` / `ID` di kanan atas mengganti seluruh teks, termasuk status dan log.
- **Kunjungan pertama:** di grafis Intel, kompilasi shader bisa makan satu sampai dua menit; kunjungan berikutnya hanya beberapa detik.
