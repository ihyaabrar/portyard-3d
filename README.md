# PORTYARD 3D - Port & Factory Warehouse Logistics Simulation

A real-time interactive 3D Port & Factory Warehouse logistics simulation built in **Rust** (**Bevy 0.20** -> **WebAssembly WebGL2**), bundled with **Trunk**, and paired with a bilingual (**EN / ID**) Clean White & Maritime Blue web HUD.

## Features

- **Integrated 180m x 92m Port & Industrial Complex:**
  - **Harbor & Sea:** Animated maritime ocean surface, breakwater pier, lighthouse, harbor channel buoys, escort tugboat, and 42m container cargo ship (`SHIP-01`) with bulbous bow, rotating radar, lifeboats, and 5 container bays.
  - **Dual Active STS Port Cranes:** `STS-01` and `STS-02` operating in parallel to unload shipping containers from the ship deck to the quay yard.
  - **Automated Loading Bay & Warehouse:** Flatbed cargo trucks (`TRK-01`, ...) arrive, open hinged sideboards & tailgates 90 degrees, and 2 counterbalance forklifts (`FL-01`, `FL-02`) transfer pallets onto 24 indexed 3-tier storage rack slots (`A1-B1-L1` to `B2-B2-L3`) using Bevy ECS `ChildOf` re-parenting.
  - **Multi-Function Industrial Buildings:** Port Control Tower, Manufacturing Assembly Plant with 3 Silo Tanks, Cold Storage & Reefer Facility, 3-Story Customs & Logistics HQ Office, Fuel Depot & Solar Energy Station, South Outbound Dispatch Warehouse, and Dual-Lane Security Weighbridge Gatehouse.
  - **Multi-Zone Autonomous Traffic:** `REEFER-01` (Cold-Chain Box Truck), `TANKER-01` (Fuel Tanker), and `SHUTTLE-01` (Port Container Tractor) circulating on separated two-lane roads.
- **Atmosphere & Lighting:** Bright Daylight (default), Sunset, and Night modes with dynamic yard floodlights, horizon `DistanceFog`, and drifting sky clouds.
- **Bilingual Web HUD (EN primary / ID toggle):** Live ECS telemetry, interactive fleet follow list, 5 Industrial Zone quick-jump buttons, 6 camera presets, playback/speed controls (`0.5x` - `4x`), keyboard shortcuts (`Space`, `1`-`6`, `I`, `?`, `Escape`), and WCAG AA verified contrast.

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

## Project Structure

```text
├── Cargo.toml                  # Bevy 0.20.1 + WebGL2 + wasm-bindgen + release profile
├── Trunk.toml                  # Trunk build & serve configuration
├── index.html                  # Semantic HTML shell + WebGL2 canvas + HUD
├── web/
│   ├── styles.css              # Clean White & Maritime Blue WCAG AA stylesheet
│   └── ui.js                   # Bilingual (EN/ID) UI controller & WASM bridge
└── src/
    ├── main.rs                 # Bevy App entrypoint & WindowPlugin (#sim-canvas)
    ├── bridge.rs               # JS <-> Rust command queue & telemetry JSON exports
    ├── camera.rs               # Orbit/Pan/Zoom camera, DistanceFog, presets & follow mode
    ├── simulation/mod.rs       # SimConfig, SimTelemetry, command dispatcher
    ├── cargo/mod.rs            # Procedural wooden pallets & 4 cargo payload types
    ├── environment/
    │   ├── mod.rs              # Lighting modes & drifting sky clouds
    │   ├── ground.rs           # Ocean, quay wall, roads, trees, container yard
    │   ├── warehouse.rs        # Main semi-open warehouse & weighbridge gatehouse
    │   ├── buildings.rs        # Control Tower, Factory+Silos, Cold Storage, HQ, Fuel/Solar, Lighthouse
    │   └── racks.rs            # 24-slot 3-tier pallet rack registry
    └── vehicles/
        ├── mod.rs              # Vehicle plugin & movement helpers
        ├── ship.rs             # Container Cargo Ship, Tugboat & buoys
        ├── crane.rs            # Dual active STS Port Gantry Cranes
        ├── truck.rs            # Detailed Flatbed Truck & unloading state machine
        ├── forklift.rs         # Dual Counterbalance Forklifts & rack stacking FSM
        └── traffic.rs          # Autonomous REEFER-01, TANKER-01 & SHUTTLE-01
```
