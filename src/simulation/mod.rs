use bevy::prelude::*;
use serde::Serialize;
use crate::bridge::drain_commands;
use crate::cargo::{CargoPallet, CargoState};
use crate::environment::racks::RackRegistry;
use crate::manifest::ManifestRegistry;
use crate::picking::{SelectedObjectInfo, Selection};
use crate::vehicles::forklift::{Forklift, ForkliftPhase};
use crate::vehicles::truck::{
    load_truck_pallets, FlatbedTruck, TruckPhase, TRUCK_SPAWN_X,
};

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SimConfig>()
            .init_resource::<SimTelemetry>()
            .add_systems(Update, (tick_sim_clock, process_sim_commands, sync_rack_stats));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LightingMode {
    #[default]
    Day,
    Sunset,
    Night,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraPreset {
    #[default]
    Overview,
    PortShip,
    LoadingBay,
    WarehouseRacks,
    FollowForklift,
    FollowTruck,
    ControlTower,
    AssemblyPlant,
    ColdStorage,
    HqOffice,
    FuelSolar,
    RailStation,
    OilTerminal,
    Free,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OperationMode {
    #[default]
    Inbound,
    Outbound,
}

#[derive(Debug, Clone)]
pub enum SimCommand {
    SetPaused(bool),
    SetSpeed(f32),
    SetLighting(LightingMode),
    SetOperationMode(OperationMode),
    SetCameraPreset(CameraPreset),
    FollowVehicle(String),
    /// Free camera focus on a world XZ point (minimap click)
    FocusPoint(f32, f32),
    ClearSelection,
    SpawnTruckNow,
    ClearRacks,
    ResetYard,
}

#[derive(Resource)]
pub struct SimConfig {
    pub paused: bool,
    pub speed: f32,
    pub lighting: LightingMode,
    pub operation_mode: OperationMode,
    pub camera_preset: CameraPreset,
    pub follow_target: Option<String>,
    pub camera_snap_requested: bool,
    pub focus_request: Option<Vec2>,
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            paused: false,
            speed: 1.0,
            lighting: LightingMode::Day,
            operation_mode: OperationMode::Inbound,
            camera_preset: CameraPreset::Overview,
            follow_target: None,
            camera_snap_requested: true,
            focus_request: None,
        }
    }
}

/// Throughput and inventory health, derived from sim time so speed changes don't skew it.
#[derive(Clone, Debug, Default, Serialize)]
pub struct KpiSnapshot {
    pub pallets_stored_total: u32,
    pub pallets_to_rail: u32,
    pub inbound_per_hour: f32,
    pub outbound_per_hour: f32,
    pub avg_dwell_secs: f32,
    pub rail_platform_queue: usize,
    /// Rack occupancy in percent, one sample every UTIL_SAMPLE_SECS of sim time, oldest first
    pub util_history: Vec<u8>,
}

const UTIL_SAMPLE_SECS: f32 = 10.0;
const UTIL_HISTORY_LEN: usize = 60;

#[derive(Clone, Debug, Serialize)]
pub struct LogEntry {
    pub time: String,
    pub message: String,
}

#[derive(Resource)]
pub struct SimTelemetry {
    pub sim_seconds: f32,
    pub racks_occupied: usize,
    pub racks_capacity: usize,
    pub pallets_on_truck: usize,
    pub trucks_completed: u32,
    pub containers_moved: u32,
    pub ships_completed: u32,
    pub trains_dispatched: u32,
    pub outbound_dispatched: u32,
    pub next_pallet_id: u32,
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
    pub logs: Vec<LogEntry>,
    pub pallets_stored_total: u32,
    pub pallets_to_rail: u32,
    /// Manifest code -> sim second it entered the racks
    pub stored_at: std::collections::HashMap<String, f32>,
    pub dwell_sum_secs: f32,
    pub dwell_count: u32,
    /// Warehouse pallets dropped at the rail platform, waiting for RMG-01 to load a train
    pub rail_platform: Vec<String>,
    pub util_history: Vec<u8>,
    pub util_sample_timer: f32,
}

impl Default for SimTelemetry {
    fn default() -> Self {
        Self {
            sim_seconds: 0.0,
            racks_occupied: 0,
            racks_capacity: 24,
            pallets_on_truck: 6,
            trucks_completed: 0,
            containers_moved: 0,
            ships_completed: 0,
            trains_dispatched: 0,
            outbound_dispatched: 0,
            next_pallet_id: 0,
            selected_object: None,
            ship_label: "SHIP-01".into(),
            ship_status: "Sailing into Berth 1".into(),
            train_label: "TRAIN-01".into(),
            train_status: "Arriving at Rail Station".into(),
            rmg_status: "Trolley -> Truck Lane".into(),
            crane_status: "Trolley -> Ship".into(),
            crane2_status: "Trolley -> Quay Yard".into(),
            truck_label: "TRK-01".into(),
            truck_status: "Approaching BAY-01".into(),
            fl1_status: "Standby / Ready".into(),
            fl2_status: "Standby / Ready".into(),
            reefer_status: "Heading to Cold Storage".into(),
            tanker_status: "Heading to Fuel Depot".into(),
            shuttle_status: "Hauling Container East".into(),
            van_status: "Entering Assembly Plant".into(),
            logs: Vec::new(),
            pallets_stored_total: 0,
            pallets_to_rail: 0,
            stored_at: std::collections::HashMap::new(),
            dwell_sum_secs: 0.0,
            dwell_count: 0,
            rail_platform: Vec::new(),
            util_history: Vec::new(),
            util_sample_timer: 0.0,
        }
    }
}

impl SimTelemetry {
    pub fn record_stored(&mut self, code: &str) {
        self.pallets_stored_total += 1;
        self.stored_at.insert(code.to_string(), self.sim_seconds);
    }

    pub fn record_removed(&mut self, code: &str) {
        if let Some(t) = self.stored_at.remove(code) {
            self.dwell_sum_secs += (self.sim_seconds - t).max(0.0);
            self.dwell_count += 1;
        }
    }

    pub fn kpi(&self) -> KpiSnapshot {
        let hours = (self.sim_seconds / 3600.0).max(1.0 / 60.0);
        let outbound = self.outbound_dispatched + self.pallets_to_rail;
        KpiSnapshot {
            pallets_stored_total: self.pallets_stored_total,
            pallets_to_rail: self.pallets_to_rail,
            inbound_per_hour: self.pallets_stored_total as f32 / hours,
            outbound_per_hour: outbound as f32 / hours,
            avg_dwell_secs: if self.dwell_count > 0 {
                self.dwell_sum_secs / self.dwell_count as f32
            } else {
                0.0
            },
            rail_platform_queue: self.rail_platform.len(),
            util_history: self.util_history.clone(),
        }
    }

    fn reset_kpi(&mut self) {
        self.pallets_stored_total = 0;
        self.pallets_to_rail = 0;
        self.stored_at.clear();
        self.dwell_sum_secs = 0.0;
        self.dwell_count = 0;
        self.rail_platform.clear();
        self.util_history.clear();
        self.util_sample_timer = 0.0;
    }

    pub fn push_log(&mut self, message: String) {
        let secs = self.sim_seconds as u32;
        let mins = secs / 60;
        let rem = secs % 60;
        let time = format!("{:02}:{:02}", mins, rem);
        self.logs.insert(0, LogEntry { time, message });
        if self.logs.len() > 24 {
            self.logs.truncate(24);
        }
    }
}

fn tick_sim_clock(
    time: Res<Time>,
    config: Res<SimConfig>,
    mut telemetry: ResMut<SimTelemetry>,
) {
    // Virtual time already carries pause and speed (see apply_time_scale)
    if !config.paused {
        telemetry.sim_seconds += time.delta_secs();
    }
}

fn sync_rack_stats(
    time: Res<Time>,
    registry: Res<RackRegistry>,
    mut telemetry: ResMut<SimTelemetry>,
) {
    telemetry.racks_occupied = registry.occupied_count();
    telemetry.racks_capacity = registry.total_capacity().max(1);

    telemetry.util_sample_timer += time.delta_secs();
    if telemetry.util_sample_timer >= UTIL_SAMPLE_SECS {
        telemetry.util_sample_timer -= UTIL_SAMPLE_SECS;
        let pct = (telemetry.racks_occupied * 100 / telemetry.racks_capacity).min(100) as u8;
        telemetry.util_history.push(pct);
        if telemetry.util_history.len() > UTIL_HISTORY_LEN {
            telemetry.util_history.remove(0);
        }
    }
}

fn process_sim_commands(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut config: ResMut<SimConfig>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut selection: ResMut<Selection>,
    mut registry: ResMut<RackRegistry>,
    mut telemetry: ResMut<SimTelemetry>,
    mut manifest: ResMut<ManifestRegistry>,
    mut truck_q: Query<(Entity, &mut FlatbedTruck, &mut Transform)>,
    mut forklift_q: Query<(&mut Forklift, &mut Transform), Without<FlatbedTruck>>,
    pallet_q: Query<(Entity, &CargoPallet)>,
) {
    for cmd in drain_commands() {
        match cmd {
            SimCommand::SetPaused(p) => {
                config.paused = p;
                if p {
                    virtual_time.pause();
                } else {
                    virtual_time.unpause();
                }
            }
            SimCommand::SetSpeed(s) => {
                config.speed = s.clamp(0.25, 4.0);
                virtual_time.set_relative_speed(config.speed);
            }
            SimCommand::SetLighting(mode) => {
                config.lighting = mode;
            }
            SimCommand::SetOperationMode(mode) => {
                config.operation_mode = mode;
                let label = match mode {
                    OperationMode::Inbound => "Switched to Inbound Unload mode (Truck -> Racks)",
                    OperationMode::Outbound => "Switched to Outbound Dispatch mode (Racks -> Apron)",
                };
                telemetry.push_log(label.into());
            }
            SimCommand::ClearSelection => {
                selection.target = None;
                telemetry.selected_object = None;
            }
            SimCommand::SetCameraPreset(preset) => {
                config.camera_preset = preset;
                config.follow_target = match preset {
                    CameraPreset::FollowForklift => Some("FL-01".into()),
                    CameraPreset::FollowTruck => Some("TRK-ACTIVE".into()),
                    CameraPreset::PortShip => None,
                    _ => None,
                };
                config.camera_snap_requested = true;
            }
            SimCommand::FocusPoint(x, z) => {
                config.follow_target = None;
                config.camera_preset = CameraPreset::Free;
                config.focus_request = Some(Vec2::new(x, z));
            }
            SimCommand::FollowVehicle(id) => {
                config.follow_target = Some(id.clone());
                config.camera_preset = match id.as_str() {
                    "FL-01" | "FL-02" => CameraPreset::FollowForklift,
                    "TRK-ACTIVE" => CameraPreset::FollowTruck,
                    _ => CameraPreset::Free,
                };
                config.camera_snap_requested = true;
            }
            SimCommand::SpawnTruckNow => {
                if let Ok((truck_ent, mut truck, mut tf)) = truck_q.single_mut() {
                    // Despawn any leftover truck pallets
                    for (pent, pallet) in &pallet_q {
                        if matches!(
                            pallet.state,
                            CargoState::OnTruck { .. } | CargoState::ReservedByForklift
                        ) {
                            manifest.remove_item(&pallet.manifest_code);
                            commands.entity(pent).despawn();
                        }
                    }
                    // Reset any forklift currently approaching the old truck
                    for (mut fl, _) in &mut forklift_q {
                        if matches!(
                            fl.phase,
                            ForkliftPhase::ToTruckStaging
                                | ForkliftPhase::LiftToTruckBed
                                | ForkliftPhase::InsertIntoTruck
                        ) {
                            fl.target_pallet = None;
                            if let Some(slot_idx) = fl.target_rack_slot.take() {
                                if let Some(s) = registry.slots.get_mut(slot_idx) {
                                    s.status = crate::environment::racks::SlotStatus::Empty;
                                }
                            }
                            fl.phase = ForkliftPhase::ReturnHome;
                        }
                    }
                    truck.number += 1;
                    truck.phase = TruckPhase::Arriving;
                    truck.door_angle = 0.0;
                    tf.translation.x = TRUCK_SPAWN_X;
                    load_truck_pallets(
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        truck_ent,
                        truck.number,
                        &mut telemetry,
                        &mut manifest,
                    );
                    telemetry.push_log(format!(
                        "Manual dispatch: TRK-{:02} entering with 6 pallets",
                        truck.number
                    ));
                }
            }
            SimCommand::ClearRacks => {
                let stored = registry.clear_all();
                let count = stored.len();
                for ent in stored {
                    if let Ok((_, pallet)) = pallet_q.get(ent) {
                        telemetry.record_removed(&pallet.manifest_code);
                        manifest.update_item(
                            &pallet.manifest_code,
                            "OUTBOUND",
                            Some("OUTBOUND DISPATCH"),
                            "Dispatched Outbound",
                            telemetry.sim_seconds,
                        );
                    }
                    commands.entity(ent).despawn();
                }
                telemetry.push_log(format!(
                    "Outbound dispatch cleared {} pallets from warehouse racks",
                    count
                ));
            }
            SimCommand::ResetYard => {
                // Clear all pallets everywhere
                for (pent, _) in &pallet_q {
                    commands.entity(pent).despawn();
                }
                registry.reset();
                // Reset forklifts
                for (mut fl, mut tf) in &mut forklift_q {
                    fl.phase = ForkliftPhase::Idle;
                    fl.target_pallet = None;
                    fl.target_rack_slot = None;
                    fl.fork_height = 0.22;
                    tf.translation = fl.home_pos;
                    tf.rotation = Quat::from_rotation_y(std::f32::consts::PI);
                }
                telemetry.sim_seconds = 0.0;
                telemetry.trucks_completed = 0;
                telemetry.containers_moved = 0;
                telemetry.ships_completed = 0;
                telemetry.trains_dispatched = 0;
                telemetry.outbound_dispatched = 0;
                telemetry.reset_kpi();
                telemetry.selected_object = None;
                selection.target = None;
                telemetry.next_pallet_id = 0;
                telemetry.logs.clear();
                manifest.clear();
                // Reset truck
                if let Ok((truck_ent, mut truck, mut tf)) = truck_q.single_mut() {
                    truck.number = 1;
                    truck.phase = TruckPhase::Arriving;
                    truck.door_angle = 0.0;
                    tf.translation.x = TRUCK_SPAWN_X;
                    load_truck_pallets(
                        &mut commands,
                        &mut meshes,
                        &mut materials,
                        truck_ent,
                        1,
                        &mut telemetry,
                        &mut manifest,
                    );
                    telemetry.push_log("Yard reset: TRK-01 dispatched to BAY-01".into());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telemetry_log_caps_at_24_entries() {
        let mut tel = SimTelemetry::default();
        for i in 0..35 {
            tel.sim_seconds = i as f32;
            tel.push_log(format!("Event {}", i));
        }
        assert_eq!(tel.logs.len(), 24);
        assert_eq!(tel.logs[0].message, "Event 34");
    }

    #[test]
    fn kpi_tracks_dwell_and_throughput() {
        let mut tel = SimTelemetry {
            sim_seconds: 100.0,
            ..Default::default()
        };
        tel.record_stored("PLT-001");
        tel.sim_seconds = 160.0;
        tel.record_removed("PLT-001");
        tel.record_removed("PLT-404"); // never stored: ignored
        let k = tel.kpi();
        assert_eq!(k.pallets_stored_total, 1);
        assert!((k.avg_dwell_secs - 60.0).abs() < 1e-3);
        assert!(k.inbound_per_hour > 0.0);
    }
}
