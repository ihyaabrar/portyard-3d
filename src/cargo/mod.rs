use bevy::prelude::*;
use std::sync::OnceLock;

/// Meshes and materials shared by every pallet so they batch instead of
/// allocating 5 materials + 8 meshes per spawn.
/// shortcut: process-wide cache assumes a single App; move to a Resource if tests spawn several Apps.
static CARGO_ASSETS: OnceLock<CargoAssets> = OnceLock::new();

struct CargoAssets {
    wood: Handle<StandardMaterial>,
    cardboard: Handle<StandardMaterial>,
    blue_case: Handle<StandardMaterial>,
    strap: Handle<StandardMaterial>,
    drum: Handle<StandardMaterial>,
    deck: Handle<Mesh>,
    runner: Handle<Mesh>,
    box_low: Handle<Mesh>,
    box_top: Handle<Mesh>,
    strap_band: Handle<Mesh>,
    crate_body: Handle<Mesh>,
    crate_band: Handle<Mesh>,
    case_body: Handle<Mesh>,
    case_band: Handle<Mesh>,
    drum_mesh: Handle<Mesh>,
}

impl CargoAssets {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            wood: materials.add(StandardMaterial {
                base_color: Color::srgb(0.76, 0.59, 0.37),
                perceptual_roughness: 0.85,
                ..default()
            }),
            cardboard: materials.add(StandardMaterial {
                base_color: Color::srgb(0.84, 0.67, 0.45),
                perceptual_roughness: 0.78,
                ..default()
            }),
            blue_case: materials.add(StandardMaterial {
                base_color: Color::srgb(0.06, 0.48, 0.76),
                perceptual_roughness: 0.38,
                metallic: 0.25,
                ..default()
            }),
            strap: materials.add(StandardMaterial {
                base_color: Color::srgb(0.95, 0.97, 1.0),
                perceptual_roughness: 0.45,
                ..default()
            }),
            drum: materials.add(StandardMaterial {
                base_color: Color::srgb(0.10, 0.54, 0.80),
                perceptual_roughness: 0.32,
                metallic: 0.65,
                ..default()
            }),
            deck: meshes.add(Cuboid::new(1.06, 0.06, 0.96)),
            runner: meshes.add(Cuboid::new(0.12, 0.09, 0.94)),
            box_low: meshes.add(Cuboid::new(0.94, 0.66, 0.84)),
            box_top: meshes.add(Cuboid::new(0.82, 0.32, 0.72)),
            strap_band: meshes.add(Cuboid::new(0.96, 0.04, 0.10)),
            crate_body: meshes.add(Cuboid::new(0.94, 0.88, 0.86)),
            crate_band: meshes.add(Cuboid::new(0.98, 0.14, 0.90)),
            case_body: meshes.add(Cuboid::new(0.96, 0.82, 0.86)),
            case_band: meshes.add(Cuboid::new(0.98, 0.14, 0.88)),
            drum_mesh: meshes.add(Cylinder::new(0.20, 0.78)),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CargoKind {
    LogisticsBoxes,
    WoodenCrate,
    IndustrialCase,
    SteelDrums,
}

impl CargoKind {
    pub fn from_index(idx: usize) -> Self {
        match idx % 4 {
            0 => Self::LogisticsBoxes,
            1 => Self::WoodenCrate,
            2 => Self::IndustrialCase,
            _ => Self::SteelDrums,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CargoState {
    OnTruck { slot_index: usize },
    ReservedByForklift,
    CarriedByForklift,
    StoredOnRack { rack_slot: usize },
}

#[derive(Component)]
pub struct CargoPallet {
    pub id: u32,
    pub manifest_code: String,
    pub state: CargoState,
}

/// Spawns a structured wooden pallet + cargo payload attached as a child of `parent`.
#[allow(clippy::too_many_arguments)]
pub fn spawn_pallet_on_parent(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    parent: Entity,
    local_pos: Vec3,
    pallet_id: u32,
    manifest_code: String,
    slot_index: usize,
    kind: CargoKind,
) -> Entity {
    let a = CARGO_ASSETS.get_or_init(|| CargoAssets::new(meshes, materials));
    let wood_mat = a.wood.clone();
    let box_mat = a.cardboard.clone();
    let blue_case_mat = a.blue_case.clone();
    let white_strap_mat = a.strap.clone();
    let drum_mat = a.drum.clone();

    let pallet_entity = commands
        .spawn((
            CargoPallet {
                id: pallet_id,
                manifest_code,
                state: CargoState::OnTruck { slot_index },
            },
            Transform::from_translation(local_pos),
            Visibility::default(),
            ChildOf(parent),
        ))
        .with_children(|p| {
            // Wooden pallet base (top deck + 3 bottom runners for forklift tine clearance)
            p.spawn((
                Mesh3d(a.deck.clone()),
                MeshMaterial3d(wood_mat.clone()),
                Transform::from_xyz(0.0, 0.12, 0.0),
            ));
            let runner = a.runner.clone();
            for rx in [-0.44_f32, 0.0, 0.44] {
                p.spawn((
                    Mesh3d(runner.clone()),
                    MeshMaterial3d(wood_mat.clone()),
                    Transform::from_xyz(rx, 0.045, 0.0),
                ));
            }

            // Cargo payload geometry by kind
            match kind {
                CargoKind::LogisticsBoxes => {
                    p.spawn((
                        Mesh3d(a.box_low.clone()),
                        MeshMaterial3d(box_mat.clone()),
                        Transform::from_xyz(0.0, 0.48, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(a.box_top.clone()),
                        MeshMaterial3d(box_mat),
                        Transform::from_xyz(0.0, 0.96, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(a.strap_band.clone()),
                        MeshMaterial3d(white_strap_mat),
                        Transform::from_xyz(0.0, 0.62, 0.0),
                    ));
                }
                CargoKind::WoodenCrate => {
                    p.spawn((
                        Mesh3d(a.crate_body.clone()),
                        MeshMaterial3d(wood_mat.clone()),
                        Transform::from_xyz(0.0, 0.59, 0.0),
                    ));
                    // Corner blue reinforcement band
                    p.spawn((
                        Mesh3d(a.crate_band.clone()),
                        MeshMaterial3d(blue_case_mat),
                        Transform::from_xyz(0.0, 0.95, 0.0),
                    ));
                }
                CargoKind::IndustrialCase => {
                    p.spawn((
                        Mesh3d(a.case_body.clone()),
                        MeshMaterial3d(blue_case_mat),
                        Transform::from_xyz(0.0, 0.56, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(a.case_band.clone()),
                        MeshMaterial3d(white_strap_mat),
                        Transform::from_xyz(0.0, 0.96, 0.0),
                    ));
                }
                CargoKind::SteelDrums => {
                    let drum_mesh = a.drum_mesh.clone();
                    for dx in [-0.23_f32, 0.23] {
                        for dz in [-0.21_f32, 0.21] {
                            p.spawn((
                                Mesh3d(drum_mesh.clone()),
                                MeshMaterial3d(drum_mat.clone()),
                                Transform::from_xyz(dx, 0.54, dz),
                            ));
                        }
                    }
                }
            }
        })
        .id();

    pallet_entity
}
