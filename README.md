# PORTYARD 3D - Port & Factory Warehouse Logistics Simulation

A real-time interactive 3D Port & Factory Warehouse logistics simulation built in **Rust** (**Bevy 0.20** -> **WebAssembly WebGL2**), bundled with **Trunk**, and paired with a bilingual (**EN / ID**) Clean White & Maritime Blue web HUD.

## Features

- **Integrated Port & Industrial Complex:**
  - **Harbor & Sea:** Ocean surface with mesh-displaced swell, breakwater pier, lighthouse, channel buoys, escort tugboat, and a 42m container ship (`SHIP-01`) with radar, lifeboats, and 5 container bays.
  - **Dual STS Port Cranes:** `STS-01` and `STS-02` land the vessel's manifest containers on the quay yard.
  - **Loading Bay & Warehouse:** Flatbed trucks (`TRK-01`, ...) devan a landed container, open hinged sideboards and tailgates, and 2 counterbalance forklifts (`FL-01`, `FL-02`) store the pallets in 24 indexed 3-tier rack slots (`A1-B1-L1` to `B2-B2-L3`).
  - **Intermodal Rail Station:** `RAIL-TRK-01` pulls stored pallets out of the racks and drops them at the rail platform, where `RMG-01` loads them onto `TRAIN-01` flatcars next to the oil tank car loading arm.
  - **Industrial Buildings:** Port Control Tower, Assembly Plant with 3 silos, Cold Storage, Customs & Logistics HQ, Fuel Depot & Solar Station, South Outbound Warehouse, and a weighbridge gatehouse.
  - **Yard Traffic:** `REEFER-01`, `TANKER-01`, and `RAIL-TRK-01` drive with kinematic braking and anti-collision yielding.
- **Traceable Cargo Flow:** every pallet's manifest entry names the container it came out of, and follows it through truck, forklift, rack, rail truck, and train. When the racks are full while a truck waits, a forklift dispatches one stored pallet outbound so unloading can continue.
- **Atmosphere & Lighting:** Day, Sunset, and Night modes that blend over about 1.5 seconds, HDR bloom that rises toward night, yard floodlights, horizon fog, and drifting clouds.
- **Bilingual Web HUD (EN / ID):** live telemetry, cargo flow KPIs (stored and dispatched per sim-hour, average rack dwell, rail platform queue, occupancy history), a clickable top-down yard map, fleet follow list, zone quick-jumps, 6 camera presets, pause and `0.5x` to `4x` speed, a live info card for clicked objects, CSV export, and keyboard shortcuts (`Space`, `1`-`6`, `I`, `?`, `Escape`).
- **Input:** mouse orbit / pan / zoom, and touch (one finger orbits, two fingers pinch-zoom and pan, tap selects).

## Prerequisites

- Rust (`stable`) with `wasm32-unknown-unknown` target:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```
- [Trunk](https://trunkrs.dev/) (`trunk 0.22+`)

## Running Locally

Development server with live reload:
```bash
trunk serve
```

Optimized production build (outputs static files to `dist/`):
```bash
trunk build --release
```

Serve the `dist/` folder with any static HTTP server:
```bash
python -m http.server 8080 --bind 127.0.0.1 --directory dist
```

## Tests & Lints

Unit tests and clippy run natively (CI runs both before the Pages build):
```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

The first native build compiles all of Bevy and takes a while; later runs only rebuild this crate. On Linux, Bevy needs `libasound2-dev` and `libudev-dev`.

## Project Structure

```text
├── Cargo.toml                  # Bevy 0.20.1 + WebGL2 + wasm-bindgen + release profile
├── Trunk.toml                  # Trunk build & serve configuration
├── index.html                  # Semantic HTML shell + WebGL2 canvas + HUD
├── web/
│   ├── styles.css              # Clean White & Maritime Blue WCAG AA stylesheet
│   └── ui.js                   # Bilingual (EN/ID) UI controller, minimap & WASM bridge
└── src/
    ├── main.rs                 # Bevy App entrypoint & WindowPlugin (#sim-canvas)
    ├── bridge.rs               # JS <-> Rust command queue, telemetry JSON, wasm_bindgen exports
    ├── camera.rs               # Orbit/pan/zoom (mouse + touch), presets, follow, HDR bloom
    ├── physics.rs              # Kinematic driving, anti-collision corridor, deadlock breaker
    ├── picking.rs              # Click/tap picking (oriented boxes) & live selection card
    ├── manifest.rs             # Cargo manifest ledger
    ├── simulation/mod.rs       # SimConfig, SimTelemetry, KPIs, command dispatcher
    ├── cargo/mod.rs            # Pallets & 4 payload types with shared meshes/materials
    ├── environment/
    │   ├── mod.rs              # Eased lighting modes & sky clouds
    │   ├── ground.rs           # Ocean swell, quay wall, roads, trees, container yard
    │   ├── warehouse.rs        # Main warehouse & weighbridge gatehouse
    │   ├── buildings.rs        # Control Tower, Factory+Silos, Cold Storage, HQ, Fuel/Solar, Lighthouse
    │   ├── rail_station.rs     # Rail station, RMG-01 crane, oil terminal
    │   ├── effects.rs          # Smoke and ship wake
    │   ├── textures.rs         # Procedural textures
    │   └── racks.rs            # 24-slot 3-tier pallet rack registry
    └── vehicles/
        ├── mod.rs              # Vehicle plugin & movement helpers
        ├── ship.rs             # Container ship, tugboat & buoys
        ├── crane.rs            # STS gantry cranes
        ├── truck.rs            # Flatbed truck & unloading state machine
        ├── forklift.rs         # Forklifts & rack stacking state machine
        ├── train.rs            # Freight train & loading cycle
        └── traffic.rs          # REEFER-01, TANKER-01 & RAIL-TRK-01
```
