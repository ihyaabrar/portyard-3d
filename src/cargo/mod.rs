use bevy::prelude::*;
use std::sync::OnceLock;
use crate::meshkit::Kit;

/// Meshes and materials shared by every pallet so they batch instead of
/// allocating materials and meshes per spawn.
/// shortcut: process-wide cache assumes a single App; move to a Resource if tests spawn several Apps.
static CARGO_ASSETS: OnceLock<CargoAssets> = OnceLock::new();

struct CargoAssets {
    matte: Handle<StandardMaterial>,
    glossy: Handle<StandardMaterial>,
    wrap: Handle<StandardMaterial>,
    boxes: Handle<Mesh>,
    wrap_film: Handle<Mesh>,
    crate_load: Handle<Mesh>,
    case_load: Handle<Mesh>,
    drums: Handle<Mesh>,
}

const WOOD: Color = Color::srgb(0.76, 0.59, 0.37);
const WOOD_DARK: Color = Color::srgb(0.58, 0.43, 0.26);

/// Two-way entry pallet: bottom boards, nine blocks, stringer boards and a slatted top deck.
fn pallet(k: &mut Kit) {
    for z in [-0.43_f32, 0.0, 0.43] {
        k.cube(Vec3::new(1.06, 0.022, 0.10), Vec3::new(0.0, 0.011, z), WOOD_DARK);
    }
    for x in [-0.47_f32, 0.0, 0.47] {
        for z in [-0.42_f32, 0.0, 0.42] {
            k.cube(Vec3::new(0.12, 0.068, 0.12), Vec3::new(x, 0.056, z), WOOD_DARK);
        }
    }
    for z in [-0.42_f32, 0.0, 0.42] {
        k.cube(Vec3::new(1.06, 0.022, 0.12), Vec3::new(0.0, 0.101, z), WOOD);
    }
    for i in 0..7 {
        let x = -0.465 + i as f32 * 0.155;
        let tone = if i % 3 == 1 { WOOD_DARK } else { WOOD };
        k.cube(Vec3::new(0.12, 0.026, 0.96), Vec3::new(x, 0.125, 0.0), tone);
    }
}

impl CargoAssets {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let carton = Color::srgb(0.84, 0.67, 0.45);
        let carton_alt = Color::srgb(0.79, 0.62, 0.41);
        let tape = Color::srgb(0.66, 0.50, 0.30);
        let label = Color::srgb(0.96, 0.97, 0.98);
        let blue = Color::srgb(0.06, 0.48, 0.76);
        let white = Color::srgb(0.95, 0.97, 1.0);
        let dark = Color::srgb(0.16, 0.19, 0.23);

        // Cartons stacked in two layers of six plus a short top layer, taped and labelled
        let mut boxes = Kit::new();
        pallet(&mut boxes);
        for (layer, (y, h)) in [(0.355_f32, 0.41_f32), (0.665, 0.21)].into_iter().enumerate() {
            for (ix, x) in [-0.31_f32, 0.0, 0.31].into_iter().enumerate() {
                for (iz, z) in [-0.21_f32, 0.21].into_iter().enumerate() {
                    let tone = if (ix + iz + layer) % 2 == 0 { carton } else { carton_alt };
                    boxes.bevel(Vec3::new(0.30, h, 0.41), 0.012, Transform::from_xyz(x, y, z), tone);
                    boxes.cube(Vec3::new(0.30, 0.005, 0.07), Vec3::new(x, y + h * 0.5, z), tape);
                    if layer == 0 {
                        boxes.cube(Vec3::new(0.14, 0.09, 0.004), Vec3::new(x, y + 0.04, z + 0.207 * z.signum()), label);
                    }
                }
            }
        }
        for x in [-0.2_f32, 0.2] {
            boxes.bevel(Vec3::new(0.38, 0.30, 0.70), 0.012, Transform::from_xyz(x, 0.93, 0.0), carton);
            boxes.cube(Vec3::new(0.38, 0.005, 0.08), Vec3::new(x, 1.081, 0.0), tape);
        }
        boxes.cube(Vec3::new(0.97, 0.03, 0.88), Vec3::new(0.0, 0.62, 0.0), white);

        // Slatted timber crate with corner battens and blue steel banding
        let mut crate_load = Kit::new();
        pallet(&mut crate_load);
        crate_load.cube(Vec3::new(0.90, 0.86, 0.82), Vec3::new(0.0, 0.58, 0.0), WOOD);
        for i in 0..5 {
            let y = 0.21 + i as f32 * 0.19;
            crate_load.cube(Vec3::new(0.93, 0.13, 0.85), Vec3::new(0.0, y, 0.0), WOOD_DARK);
        }
        for x in [-0.455_f32, 0.455] {
            for z in [-0.415_f32, 0.415] {
                crate_load.cube(Vec3::new(0.06, 0.88, 0.06), Vec3::new(x, 0.59, z), WOOD_DARK);
            }
        }
        for x in [-0.25_f32, 0.25] {
            crate_load.cube(Vec3::new(0.05, 0.90, 0.87), Vec3::new(x, 0.59, 0.0), blue);
        }
        crate_load.cube(Vec3::new(0.94, 0.04, 0.86), Vec3::new(0.0, 1.04, 0.0), WOOD_DARK);

        // Ribbed industrial case with latches, handles and a white lid band
        let mut case_load = Kit::new();
        pallet(&mut case_load);
        case_load.bevel(Vec3::new(0.96, 0.82, 0.86), 0.05, Transform::from_xyz(0.0, 0.56, 0.0), blue);
        case_load.bevel(Vec3::new(0.98, 0.14, 0.88), 0.03, Transform::from_xyz(0.0, 0.96, 0.0), white);
        for x in [-0.3_f32, 0.0, 0.3] {
            for side in [-1.0_f32, 1.0] {
                case_load.cube(Vec3::new(0.05, 0.60, 0.03), Vec3::new(x, 0.52, side * 0.44), blue);
            }
        }
        for side in [-1.0_f32, 1.0] {
            for x in [-0.32_f32, 0.32] {
                case_load.cube(Vec3::new(0.08, 0.10, 0.03), Vec3::new(x, 0.86, side * 0.445), dark);
            }
            case_load.cube(Vec3::new(0.04, 0.05, 0.22), Vec3::new(side * 0.50, 0.70, 0.0), dark);
        }

        // Four 200 L drums with rolling hoops, chime rims and bungs
        let mut drums = Kit::new();
        pallet(&mut drums);
        for dx in [-0.23_f32, 0.23] {
            for dz in [-0.21_f32, 0.21] {
                drums.rod_y(0.20, 0.78, Vec3::new(dx, 0.54, dz), Color::srgb(0.10, 0.54, 0.80));
                for y in [0.16_f32, 0.92] {
                    drums.rod_y(0.205, 0.03, Vec3::new(dx, y, dz), Color::srgb(0.08, 0.42, 0.64));
                }
                for y in [0.41_f32, 0.67] {
                    drums.part(
                        Torus::new(0.195, 0.215).mesh().minor_resolution(6).major_resolution(18),
                        Transform::from_xyz(dx, y, dz),
                        Color::srgb(0.08, 0.42, 0.64),
                    );
                }
                drums.rod_y(0.03, 0.02, Vec3::new(dx + 0.1, 0.94, dz), Color::srgb(0.85, 0.87, 0.9));
            }
        }

        let vertex_painted = |roughness: f32, metallic: f32| StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: roughness,
            metallic,
            ..default()
        };
        Self {
            matte: materials.add(vertex_painted(0.8, 0.0)),
            glossy: materials.add(vertex_painted(0.34, 0.45)),
            wrap: materials.add(StandardMaterial {
                base_color: Color::srgba(0.92, 0.96, 1.0, 0.22),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.12,
                ..default()
            }),
            boxes: meshes.add(boxes.build()),
            wrap_film: meshes.add(crate::meshkit::chamfer_box(Vec3::new(0.97, 0.96, 0.87), 0.04)),
            crate_load: meshes.add(crate_load.build()),
            case_load: meshes.add(case_load.build()),
            drums: meshes.add(drums.build()),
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
        .with_children(|p| match kind {
            CargoKind::LogisticsBoxes => {
                p.spawn((Mesh3d(a.boxes.clone()), MeshMaterial3d(a.matte.clone())));
                // Stretch wrap film around the carton stack
                p.spawn((
                    Mesh3d(a.wrap_film.clone()),
                    MeshMaterial3d(a.wrap.clone()),
                    Transform::from_xyz(0.0, 0.62, 0.0),
                ));
            }
            CargoKind::WoodenCrate => {
                p.spawn((Mesh3d(a.crate_load.clone()), MeshMaterial3d(a.matte.clone())));
            }
            CargoKind::IndustrialCase => {
                p.spawn((Mesh3d(a.case_load.clone()), MeshMaterial3d(a.glossy.clone())));
            }
            CargoKind::SteelDrums => {
                p.spawn((Mesh3d(a.drums.clone()), MeshMaterial3d(a.glossy.clone())));
            }
        })
        .id();

    pallet_entity
}
