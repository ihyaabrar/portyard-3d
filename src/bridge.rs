use bevy::prelude::*;
use serde::Serialize;
use std::sync::{Mutex, OnceLock};
use crate::manifest::{CargoManifestItem, ManifestRegistry};
use crate::picking::SelectedObjectInfo;
use crate::simulation::{
    CameraPreset, KpiSnapshot, LightingMode, LogEntry, OperationMode, SimCommand, SimConfig,
    SimTelemetry,
};

static COMMAND_QUEUE: OnceLock<Mutex<Vec<SimCommand>>> = OnceLock::new();

fn queue() -> &'static Mutex<Vec<SimCommand>> {
    COMMAND_QUEUE.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn push_command(cmd: SimCommand) {
    if let Ok(mut q) = queue().lock() {
        q.push(cmd);
    }
}

pub fn drain_commands() -> Vec<SimCommand> {
    if let Ok(mut q) = queue().lock() {
        std::mem::take(&mut *q)
    } else {
        Vec::new()
    }
}

#[derive(Serialize, Clone)]
pub struct UnitPosition {
    pub id: String,
    pub x: f32,
    pub z: f32,
}

#[derive(Serialize)]
pub struct TelemetrySnapshot {
    pub paused: bool,
    pub speed: f32,
    pub lighting: LightingMode,
    pub operation_mode: OperationMode,
    pub camera_preset: CameraPreset,
    pub follow_target: Option<String>,
    pub sim_seconds: u32,
    pub racks_occupied: usize,
    pub racks_capacity: usize,
    pub pallets_on_truck: usize,
    pub trucks_completed: u32,
    pub containers_moved: u32,
    pub ships_completed: u32,
    pub trains_dispatched: u32,
    pub outbound_dispatched: u32,
    pub selected_object: Option<SelectedObjectInfo>,
    pub ship_label: String,
    pub ship_status: String,
    pub train_label: String,
    pub train_status: String,
    pub rmg_status: String,
    pub crane_status: String,
    pub crane2_status: String,
    pub truck_label: String,
    pub truck_status: String,
    pub fl1_status: String,
    pub fl2_status: String,
    pub reefer_status: String,
    pub tanker_status: String,
    pub shuttle_status: String,
    pub van_status: String,
    pub manifest_items: Vec<CargoManifestItem>,
    pub logs: Vec<LogEntry>,
    pub kpi: KpiSnapshot,
    pub units: Vec<UnitPosition>,
}

impl TelemetrySnapshot {
    pub fn from_state(
        config: &SimConfig,
        tel: &SimTelemetry,
        manifest: &ManifestRegistry,
    ) -> Self {
        Self {
            paused: config.paused,
            speed: config.speed,
            lighting: config.lighting,
            operation_mode: config.operation_mode,
            camera_preset: config.camera_preset,
            follow_target: config.follow_target.clone(),
            sim_seconds: tel.sim_seconds as u32,
            racks_occupied: tel.racks_occupied,
            racks_capacity: tel.racks_capacity,
            pallets_on_truck: tel.pallets_on_truck,
            trucks_completed: tel.trucks_completed,
            containers_moved: tel.containers_moved,
            ships_completed: tel.ships_completed,
            trains_dispatched: tel.trains_dispatched,
            outbound_dispatched: tel.outbound_dispatched,
            selected_object: tel.selected_object.clone(),
            ship_label: tel.ship_label.clone(),
            ship_status: tel.ship_status.clone(),
            train_label: tel.train_label.clone(),
            train_status: tel.train_status.clone(),
            rmg_status: tel.rmg_status.clone(),
            crane_status: tel.crane_status.clone(),
            crane2_status: tel.crane2_status.clone(),
            truck_label: tel.truck_label.clone(),
            truck_status: tel.truck_status.clone(),
            fl1_status: tel.fl1_status.clone(),
            fl2_status: tel.fl2_status.clone(),
            reefer_status: tel.reefer_status.clone(),
            tanker_status: tel.tanker_status.clone(),
            shuttle_status: tel.shuttle_status.clone(),
            van_status: tel.van_status.clone(),
            manifest_items: manifest.recent_items(24),
            logs: tel.logs.clone(),
            kpi: tel.kpi(),
            units: Vec::new(),
        }
    }
}

pub struct BridgePlugin;

impl Plugin for BridgePlugin {
    fn build(&self, app: &mut App) {
        #[cfg(target_arch = "wasm32")]
        {
            app.init_resource::<BridgeTimer>()
                .add_systems(Startup, signal_wasm_ready)
                .add_systems(Update, publish_telemetry_to_dom);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = app;
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Resource)]
struct BridgeTimer(Timer);

#[cfg(target_arch = "wasm32")]
impl Default for BridgeTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(0.12, TimerMode::Repeating))
    }
}

#[cfg(target_arch = "wasm32")]
fn signal_wasm_ready() {
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Some(el) = doc.get_element_by_id("sim-bridge") {
                let _ = el.set_attribute("data-ready", "true");
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn publish_telemetry_to_dom(
    // Real time so telemetry keeps flowing while the simulation is paused
    time: Res<Time<Real>>,
    mut timer: ResMut<BridgeTimer>,
    config: Res<SimConfig>,
    telemetry: Res<SimTelemetry>,
    manifest: Res<ManifestRegistry>,
    units_q: Query<(&crate::vehicles::VehicleTag, &GlobalTransform)>,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    let mut snap = TelemetrySnapshot::from_state(&config, &telemetry, &manifest);
    snap.units = units_q
        .iter()
        .map(|(tag, gtf)| {
            let p = gtf.translation();
            // Round to decimetres: the minimap needs no more, and the JSON stays small
            UnitPosition {
                id: tag.id.clone(),
                x: (p.x * 10.0).round() / 10.0,
                z: (p.z * 10.0).round() / 10.0,
            }
        })
        .collect();
    if let Ok(json) = serde_json::to_string(&snap) {
        if let Some(win) = web_sys::window() {
            if let Some(doc) = win.document() {
                if let Some(el) = doc.get_element_by_id("sim-bridge") {
                    let _ = el.set_attribute("data-telemetry", &json);
                }
            }
        }
    }
}

// =========================================================================
// WASM-BINDGEN EXPORTS (Called by web/ui.js)
// =========================================================================

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn sim_set_paused(paused: bool) {
    push_command(SimCommand::SetPaused(paused));
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn sim_set_speed(speed: f32) {
    push_command(SimCommand::SetSpeed(speed));
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn sim_set_lighting(mode: String) {
    let parsed = match mode.as_str() {
        "sunset" => LightingMode::Sunset,
        "night" => LightingMode::Night,
        _ => LightingMode::Day,
    };
    push_command(SimCommand::SetLighting(parsed));
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn sim_set_camera(preset: String) {
    let parsed = match preset.as_str() {
        "port_ship" => CameraPreset::PortShip,
        "loading_bay" => CameraPreset::LoadingBay,
        "warehouse_racks" => CameraPreset::WarehouseRacks,
        "follow_forklift" => CameraPreset::FollowForklift,
        "follow_truck" => CameraPreset::FollowTruck,
        "control_tower" => CameraPreset::ControlTower,
        "assembly_plant" => CameraPreset::AssemblyPlant,
        "cold_storage" => CameraPreset::ColdStorage,
        "hq_office" => CameraPreset::HqOffice,
        "fuel_solar" => CameraPreset::FuelSolar,
        "rail_station" => CameraPreset::RailStation,
        "oil_terminal" => CameraPreset::OilTerminal,
        _ => CameraPreset::Overview,
    };
    push_command(SimCommand::SetCameraPreset(parsed));
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn sim_follow_vehicle(vehicle_id: String) {
    push_command(SimCommand::FollowVehicle(vehicle_id));
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn sim_focus_point(x: f32, z: f32) {
    push_command(SimCommand::FocusPoint(x, z));
}

/// Static building footprints as JSON, read once by the minimap.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn sim_layout_json() -> String {
    serde_json::to_string(&crate::picking::layout_boxes()).unwrap_or_else(|_| "[]".into())
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn sim_spawn_truck() {
    push_command(SimCommand::SpawnTruckNow);
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn sim_clear_racks() {
    push_command(SimCommand::ClearRacks);
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn sim_set_operation_mode(mode: String) {
    let parsed = match mode.as_str() {
        "outbound" => OperationMode::Outbound,
        _ => OperationMode::Inbound,
    };
    push_command(SimCommand::SetOperationMode(parsed));
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn sim_clear_selection() {
    push_command(SimCommand::ClearSelection);
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn sim_reset_yard() {
    push_command(SimCommand::ResetYard);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telemetry_snapshot_serializes_to_valid_json() {
        let cfg = SimConfig::default();
        let tel = SimTelemetry::default();
        let man = ManifestRegistry::default();
        let snap = TelemetrySnapshot::from_state(&cfg, &tel, &man);
        let json = serde_json::to_string(&snap).expect("should serialize");
        assert!(json.contains("\"racks_capacity\":24"));
        assert!(json.contains("\"lighting\":\"day\""));
    }
}
