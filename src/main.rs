// JS-facing commands and enum variants are only reached from wasm_bindgen exports.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
// Bevy systems take many params and filtered queries by design.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod bridge;
mod camera;
mod cargo;
mod environment;
mod labels;
mod manifest;
mod meshkit;
mod physics;
mod picking;
mod simulation;
mod vehicles;

use bevy::prelude::*;
use bridge::BridgePlugin;
use camera::CameraControlPlugin;
use environment::EnvironmentPlugin;
use manifest::ManifestRegistry;
use physics::PhysicsPlugin;
use picking::PickingPlugin;
use simulation::SimulationPlugin;
use vehicles::VehiclesPlugin;

fn main() {
    App::new()
        .init_resource::<ManifestRegistry>()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "PORTYARD 3D - Port, Rail & Warehouse Logistics Simulation".into(),
                canvas: Some("#sim-canvas".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: false,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            PhysicsPlugin,
            SimulationPlugin,
            EnvironmentPlugin,
            VehiclesPlugin,
            CameraControlPlugin,
            PickingPlugin,
            BridgePlugin,
        ))
        .run();
}
