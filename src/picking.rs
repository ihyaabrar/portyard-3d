use bevy::prelude::*;
use serde::Serialize;
use crate::camera::OrbitCamera;
use crate::cargo::CargoPallet;
use crate::manifest::{CargoManifestItem, ManifestRegistry};
use crate::physics::VehiclePhysics;
use crate::simulation::SimTelemetry;
use crate::vehicles::VehicleTag;

pub struct PickingPlugin;

impl Plugin for PickingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PointerPressState>()
            .init_resource::<Selection>()
            .add_systems(Update, (handle_3d_click_picking, refresh_selection).chain());
    }
}

/// What the user clicked. Kept as a handle so the info card is rebuilt live
/// (speed, physics state, onboard cargo) instead of freezing at click time.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SelectionTarget {
    Pallet(Entity),
    Vehicle(Entity),
    Building(usize),
}

#[derive(Resource, Default)]
pub struct Selection {
    pub target: Option<SelectionTarget>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SelectedObjectInfo {
    pub id: String,
    pub category: String,
    pub name_en: String,
    pub name_id: String,
    pub desc_en: String,
    pub desc_id: String,
    pub speed_kmh: Option<f32>,
    pub physics_state: Option<String>,
    pub cargo_items: Vec<CargoManifestItem>,
    pub camera_preset: Option<String>,
    pub follow_id: Option<String>,
}

#[derive(Resource, Default)]
struct PointerPressState {
    press_pos: Option<Vec2>,
}

struct StaticPickBox {
    id: &'static str,
    center: Vec3,
    half_extents: Vec3,
    name_en: &'static str,
    name_id: &'static str,
    desc_en: &'static str,
    desc_id: &'static str,
    preset: &'static str,
}

const BUILDING_BOXES: &[StaticPickBox] = &[
    StaticPickBox {
        id: "BLDG-WAREHOUSE",
        center: Vec3::new(0.0, 3.8, 15.0),
        half_extents: Vec3::new(15.8, 4.2, 7.8),
        name_en: "Main Automated Warehouse",
        name_id: "Gudang Utama Inventory",
        desc_en: "Semi-open steel logistics hall with 24 indexed 3-tier pallet rack slots served by FL-01 & FL-02.",
        desc_id: "Gudang rangka baja semi-terbuka dengan 24 slot rak palet 3 tingkat yang dilayani FL-01 & FL-02.",
        preset: "warehouse_racks",
    },
    StaticPickBox {
        id: "BLDG-RAIL",
        center: Vec3::new(0.0, 3.8, 76.0),
        half_extents: Vec3::new(36.0, 4.5, 6.0),
        name_en: "Intermodal Rail Cargo Station",
        name_id: "Stasiun Kereta Barang Intermodal",
        desc_en: "Dual-track freight rail terminal with RMG-01 gantry crane and liquid oil tank-car loading arm.",
        desc_id: "Stasiun kereta barang rel ganda dengan crane RMG-01 dan lengan pengisian gerbong tangki minyak.",
        preset: "rail_station",
    },
    StaticPickBox {
        id: "BLDG-OIL",
        center: Vec3::new(-36.5, 2.2, 58.6),
        half_extents: Vec3::new(8.5, 3.2, 5.2),
        name_en: "Oil Drum & Liquid Bulk Terminal",
        name_id: "Terminal Tong Minyak & Curah Cair",
        desc_en: "Dedicated hazmat containment yard for 200L steel oil drums and overhead fuel pipeline to rail station.",
        desc_id: "Zona penampungan khusus tong minyak baja 200L dan pipa curah cair langsung ke stasiun kereta.",
        preset: "oil_terminal",
    },
    StaticPickBox {
        id: "BLDG-TOWER",
        center: Vec3::new(62.0, 11.0, -5.0),
        half_extents: Vec3::new(5.2, 12.5, 5.2),
        name_en: "Port Control Tower",
        name_id: "Menara Kontrol Pelabuhan",
        desc_en: "360-degree marine traffic observation deck, harbor radar, and berth scheduling command center.",
        desc_id: "Menara pengawas lalu lintas kapal 360 derajat, radar pelabuhan, dan pusat komando dermaga.",
        preset: "control_tower",
    },
    StaticPickBox {
        id: "BLDG-FACTORY",
        center: Vec3::new(-46.0, 5.5, 17.5),
        half_extents: Vec3::new(16.0, 6.5, 9.5),
        name_en: "Manufacturing Assembly Plant & Silos",
        name_id: "Pabrik Produksi & 3 Tangki Silo",
        desc_en: "Sawtooth-roof production plant with twin exhaust stacks and 3 raw-material storage silos.",
        desc_id: "Pabrik produksi beratap sawtooth dengan cerobong ganda dan 3 tangki silo bahan baku.",
        preset: "assembly_plant",
    },
    StaticPickBox {
        id: "BLDG-COLD",
        center: Vec3::new(42.0, 3.8, 17.5),
        half_extents: Vec3::new(13.0, 4.2, 8.2),
        name_en: "Cold Storage & Reefer Facility",
        name_id: "Gudang Pendingin (Cold Storage)",
        desc_en: "Temperature-controlled insulated warehouse with external chiller condensers served by REEFER-01.",
        desc_id: "Gudang berpendingin terisolasi dengan unit chiller eksternal yang dilayani truk REEFER-01.",
        preset: "cold_storage",
    },
    StaticPickBox {
        id: "BLDG-HQ",
        center: Vec3::new(42.0, 6.0, 46.0),
        half_extents: Vec3::new(12.5, 6.5, 7.5),
        name_en: "Customs & Logistics HQ Office",
        name_id: "Kantor Bea Cukai & Manajemen HQ",
        desc_en: "3-story maritime administration headquarters handling port clearance and fleet operations.",
        desc_id: "Gedung kantor 3 lantai pusat administrasi pelabuhan, bea cukai, dan manajemen armada.",
        preset: "hq_office",
    },
    StaticPickBox {
        id: "BLDG-FUEL",
        center: Vec3::new(-42.0, 3.0, 46.0),
        half_extents: Vec3::new(13.5, 3.5, 8.5),
        name_en: "Fuel Depot & Solar Energy Station",
        name_id: "Depot BBM & Stasiun Panel Surya",
        desc_en: "Industrial fuel tank farm, truck refueling canopy (served by TANKER-01), and photovoltaic arrays.",
        desc_id: "Tangki penyimpanan BBM, kanopi pengisian truk (dilayani TANKER-01), dan deretan panel surya.",
        preset: "fuel_solar",
    },
    StaticPickBox {
        id: "BLDG-SOUTH",
        center: Vec3::new(0.0, 3.8, 47.0),
        half_extents: Vec3::new(15.2, 4.2, 7.8),
        name_en: "South Outbound Dispatch Warehouse",
        name_id: "Gudang Pengiriman Selatan",
        desc_en: "Solar-roofed regional outbound distribution center with 4 roll-up truck loading docks.",
        desc_id: "Pusat distribusi pengiriman regional beratap panel surya dengan 4 pintu bongkar muat.",
        preset: "overview",
    },
];

#[derive(Serialize)]
pub struct LayoutBox {
    pub id: &'static str,
    pub name_en: &'static str,
    pub name_id: &'static str,
    pub x: f32,
    pub z: f32,
    pub half_x: f32,
    pub half_z: f32,
    pub preset: &'static str,
}

/// Enclosed buildings the camera must stay out of, as (id, center, half extents); the
/// open-roof warehouse, platforms and the oil bund are left out so their presets can
/// still look inside.
pub fn solid_building_boxes() -> impl Iterator<Item = (&'static str, Vec3, Vec3)> {
    BUILDING_BOXES
        .iter()
        .filter(|b| matches!(b.id, "BLDG-FACTORY" | "BLDG-COLD" | "BLDG-HQ" | "BLDG-SOUTH" | "BLDG-TOWER"))
        .map(|b| (b.id, b.center, b.half_extents))
}

/// The enclosed building whose footprint holds `p`, if any.
pub fn solid_building_at(p: Vec3) -> Option<&'static str> {
    solid_building_boxes()
        .find(|(_, c, h)| (p - *c).abs().cmple(*h).all())
        .map(|(id, ..)| id)
}

/// Building footprints for the HUD minimap; same source as click picking.
pub fn layout_boxes() -> Vec<LayoutBox> {
    BUILDING_BOXES
        .iter()
        .map(|b| LayoutBox {
            id: b.id,
            name_en: b.name_en,
            name_id: b.name_id,
            x: b.center.x,
            z: b.center.z,
            half_x: b.half_extents.x,
            half_z: b.half_extents.z,
            preset: b.preset,
        })
        .collect()
}

fn ray_aabb_distance(origin: Vec3, dir: Vec3, center: Vec3, half: Vec3) -> Option<f32> {
    let min = center - half;
    let max = center + half;
    let mut tmin = 0.0_f32;
    let mut tmax = f32::INFINITY;

    for i in 0..3 {
        let o = origin[i];
        let d = dir[i];
        if d.abs() < 1e-6 {
            if o < min[i] || o > max[i] {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (min[i] - o) * inv;
            let mut t2 = (max[i] - o) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    Some(tmin)
}

fn describe_vehicle(id: &str) -> (&'static str, &'static str, &'static str, &'static str, Vec3) {
    match id {
        "SHIP-01" => (
            "Container Cargo Ship",
            "Kapal Kargo Peti Kemas",
            "42m maritime vessel sailing into Berth 1 with tracked container manifests.",
            "Kapal kargo 42m berlayar masuk & keluar Dermaga 1 membawa manifest peti kemas.",
            Vec3::new(20.0, 6.5, 5.0),
        ),
        "TRAIN-01" => (
            "Intermodal Freight Train",
            "Kereta Api Barang Intermodal",
            "Diesel locomotive + 3 container flatcars + 1 liquid oil tank car arriving & departing South Rail Station.",
            "Lokomotif + 3 gerbong datar kontainer + 1 gerbong tangki minyak datang & berangkat di Stasiun Selatan.",
            Vec3::new(26.0, 2.8, 2.4),
        ),
        "RMG-01" => (
            "Rail-Mounted Gantry Crane (RMG-01)",
            "Crane Gantry Stasiun (RMG-01)",
            "Intermodal rail crane transferring containers between RAIL-TRK-01 and Freight Train flatcars.",
            "Crane gantry rel yang memindahkan kontainer antara truk stasiun dan gerbong kereta barang.",
            Vec3::new(3.8, 6.5, 9.0),
        ),
        "STS-01" => (
            "Port STS Gantry Crane 01",
            "Crane Pelabuhan STS-01",
            "Primary ship-to-shore gantry crane transferring containers from cargo ship to quay yard.",
            "Crane gantry utama yang membongkar kontainer dari geladak kapal ke yard dermaga.",
            Vec3::new(3.8, 10.0, 11.5),
        ),
        "STS-02" => (
            "Port STS Gantry Crane 02",
            "Crane Pelabuhan STS-02",
            "Secondary ship-to-shore crane operating in parallel on the forward ship bays.",
            "Crane gantry kedua yang beroperasi paralel di bay depan kapal kargo.",
            Vec3::new(3.8, 10.0, 11.5),
        ),
        "TRK-ACTIVE" => (
            "Port Flatbed Cargo Truck",
            "Truk Bak Pelabuhan (BAY-01)",
            "6-wheel flatbed truck delivering 6 manifest pallets from Quay Berth 1 to Main Warehouse Inventory.",
            "Truk bak 6 roda mengangkut 6 palet manifest dari Dermaga 1 ke Inventory Gudang Utama.",
            Vec3::new(4.2, 2.2, 1.8),
        ),
        "FL-01" => (
            "Counterbalance Forklift 01",
            "Forklift Pengangkat 01",
            "Warehouse forklift moving tracked pallets between BAY-01 flatbed trucks and 3-tier racks.",
            "Forklift gudang memindahkan palet manifest antara truk bak BAY-01 dan rak 3 tingkat.",
            Vec3::new(1.5, 2.2, 1.8),
        ),
        "FL-02" => (
            "Counterbalance Forklift 02",
            "Forklift Pengangkat 02",
            "Parallel warehouse forklift with anti-collision spacing and non-conflicting rack reservations.",
            "Forklift gudang paralel dengan sensor anti-tabrakan dan reservasi slot rak bebas bentrok.",
            Vec3::new(1.5, 2.2, 1.8),
        ),
        "REEFER-01" => (
            "Cold-Chain Reefer Truck",
            "Truk Pendingin (REEFER-01)",
            "Refrigerated box truck with anti-collision physics serving Cold Storage and South Dispatch.",
            "Truk boks berpendingin berfisika anti-tabrakan melayani Gudang Pendingin & Gudang Selatan.",
            Vec3::new(2.2, 2.2, 4.0),
        ),
        "TANKER-01" => (
            "Industrial Oil Tanker Truck",
            "Truk Tangki Minyak (TANKER-01)",
            "Liquid bulk & oil drum tanker delivering fuel from Oil Depot to Rail Tank Car Loading Arm.",
            "Truk tangki minyak menyalurkan BBM dari Depot Minyak ke lengan pengisian Gerbong Tangki Kereta.",
            Vec3::new(2.2, 2.2, 4.0),
        ),
        "VAN-01" => (
            "Parts Delivery Van",
            "Van Pengiriman Komponen (VAN-01)",
            "Box van carrying parts from the Assembly Plant through its roller shutter to the South Dispatch dock.",
            "Van boks membawa komponen dari Pabrik lewat pintu gulung ke dok Gudang Dispatch Selatan.",
            Vec3::new(2.0, 2.2, 3.0),
        ),
        "RAIL-TRK-01" => (
            "Inventory-to-Rail Cargo Truck",
            "Truk Distribusi Stasiun (RAIL-TRK-01)",
            "Intermodal transfer truck hauling cargo from Warehouse Inventory down to Rail Station RMG-01.",
            "Truk distribusi mengangkut muatan dari Inventory Gudang ke Stasiun Kereta RMG-01.",
            Vec3::new(2.2, 2.2, 4.0),
        ),
        _ => (
            "Port Yard Unit",
            "Unit Operasional Pelabuhan",
            "Port yard unit tracked by the simulation.",
            "Unit operasional pelabuhan yang dipantau simulasi.",
            Vec3::new(2.0, 2.0, 2.0),
        ),
    }
}

/// Ray vs box in the object's local frame, so rotated vehicles pick correctly.
fn ray_obb_distance(
    origin: Vec3,
    dir: Vec3,
    gtf: &GlobalTransform,
    local_center: Vec3,
    half: Vec3,
) -> Option<f32> {
    let inv = gtf.affine().inverse();
    let o = inv.transform_point3(origin);
    let d = inv.transform_vector3(dir);
    let len = d.length();
    if len < 1e-6 {
        return None;
    }
    // Local distance rescaled so it compares with world-space hits
    ray_aabb_distance(o, d / len, local_center, half).map(|t| t / len)
}

fn handle_3d_click_picking(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window>,
    cam_q: Query<(&Camera, &GlobalTransform), With<OrbitCamera>>,
    pallet_q: Query<(Entity, &GlobalTransform), With<CargoPallet>>,
    vehicle_q: Query<(Entity, &VehicleTag, &GlobalTransform)>,
    mut press_state: ResMut<PointerPressState>,
    mut selection: ResMut<Selection>,
) {
    // A short tap selects like a click; a moved finger was an orbit
    let tap = touches
        .iter_just_released()
        .find(|t| t.start_position().distance(t.position()) <= 10.0)
        .map(|t| t.position());

    let cursor = if let Some(pos) = tap {
        press_state.press_pos = None;
        pos
    } else {
        let Ok(window) = windows.single() else {
            return;
        };
        let Some(cursor) = window.cursor_position() else {
            return;
        };
        cursor
    };

    if tap.is_none() {
        // Press and release can land in the same frame on a fast click, so don't return after a press
        if mouse_buttons.just_pressed(MouseButton::Left) {
            press_state.press_pos = Some(cursor);
        }
        if !mouse_buttons.just_released(MouseButton::Left) {
            return;
        }
        let Some(start) = press_state.press_pos.take() else {
            return;
        };
        // A drag is an orbit, not a click
        if start.distance(cursor) > 6.0 {
            return;
        }
    }

    let Ok((camera, cam_gtf)) = cam_q.single() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(cam_gtf, cursor) else {
        return;
    };
    selection.target = pick_target(ray.origin, *ray.direction, &pallet_q, &vehicle_q);
}

fn pick_target(
    origin: Vec3,
    dir: Vec3,
    pallet_q: &Query<(Entity, &GlobalTransform), With<CargoPallet>>,
    vehicle_q: &Query<(Entity, &VehicleTag, &GlobalTransform)>,
) -> Option<SelectionTarget> {
    let mut best_dist = f32::INFINITY;
    let mut best: Option<SelectionTarget> = None;

    // Pallets first: finest granularity
    for (ent, gtf) in pallet_q {
        let hit = ray_obb_distance(origin, dir, gtf, Vec3::new(0.0, 0.55, 0.0), Vec3::splat(0.68));
        if let Some(d) = hit.filter(|d| *d < best_dist) {
            best_dist = d;
            best = Some(SelectionTarget::Pallet(ent));
        }
    }

    for (ent, tag, gtf) in vehicle_q {
        let half = describe_vehicle(&tag.id).4;
        let hit = ray_obb_distance(origin, dir, gtf, Vec3::new(0.0, half.y * 0.65, 0.0), half);
        if let Some(d) = hit.filter(|d| *d < best_dist) {
            best_dist = d;
            best = Some(SelectionTarget::Vehicle(ent));
        }
    }

    for (idx, b) in BUILDING_BOXES.iter().enumerate() {
        let hit = ray_aabb_distance(origin, dir, b.center, b.half_extents);
        if let Some(d) = hit.filter(|d| *d < best_dist) {
            best_dist = d;
            best = Some(SelectionTarget::Building(idx));
        }
    }

    best
}

/// Rebuilds the info card for the current selection every frame so live values stay fresh.
fn refresh_selection(
    mut selection: ResMut<Selection>,
    pallet_q: Query<&CargoPallet>,
    vehicle_q: Query<(&VehicleTag, Option<&VehiclePhysics>)>,
    manifest: Res<ManifestRegistry>,
    mut telemetry: ResMut<SimTelemetry>,
) {
    let Some(target) = selection.target else {
        if telemetry.selected_object.is_some() {
            telemetry.selected_object = None;
        }
        return;
    };

    let info = match target {
        SelectionTarget::Pallet(ent) => pallet_q.get(ent).ok().map(|pallet| {
            let item = manifest.find_by_code(&pallet.manifest_code);
            let title = item
                .as_ref()
                .map(|i| format!("{} ({})", i.cargo_name, i.code))
                .unwrap_or_else(|| format!("Pallet #{}", pallet.id));
            SelectedObjectInfo {
                id: pallet.manifest_code.clone(),
                category: "cargo".into(),
                name_en: title.clone(),
                name_id: title,
                desc_en: "Tracked cargo unit in the PORTYARD intermodal supply chain.".into(),
                desc_id: "Unit muatan tercatat di rantai pasok intermodal PORTYARD.".into(),
                speed_kmh: None,
                physics_state: None,
                cargo_items: item.into_iter().collect(),
                camera_preset: None,
                follow_id: None,
            }
        }),
        SelectionTarget::Vehicle(ent) => vehicle_q.get(ent).ok().map(|(tag, phys_opt)| {
            let (name_en, name_id, desc_en, desc_id, _) = describe_vehicle(&tag.id);
            let holder_key = match tag.id.as_str() {
                "TRK-ACTIVE" => telemetry.truck_label.clone(),
                "SHIP-01" => telemetry.ship_label.clone(),
                "TRAIN-01" => telemetry.train_label.clone(),
                other => other.to_string(),
            };
            let (speed_kmh, physics_state) = match phys_opt {
                Some(p) => {
                    let st = if let Some(ref b) = p.yield_reason {
                        format!("Anti-Collision Yield -> {}", b)
                    } else if p.speed > 0.2 {
                        "Cruising (Clear)".into()
                    } else {
                        "Stationary / Docked".into()
                    };
                    (Some((p.speed_kmh() * 10.0).round() / 10.0), Some(st))
                }
                None => (None, None),
            };
            SelectedObjectInfo {
                cargo_items: manifest.items_for_holder(&holder_key),
                id: holder_key,
                category: "vehicle".into(),
                name_en: name_en.into(),
                name_id: name_id.into(),
                desc_en: desc_en.into(),
                desc_id: desc_id.into(),
                speed_kmh,
                physics_state,
                camera_preset: None,
                follow_id: Some(tag.id.clone()),
            }
        }),
        SelectionTarget::Building(idx) => BUILDING_BOXES.get(idx).map(|b| SelectedObjectInfo {
            id: b.id.into(),
            category: "building".into(),
            name_en: b.name_en.into(),
            name_id: b.name_id.into(),
            desc_en: b.desc_en.into(),
            desc_id: b.desc_id.into(),
            speed_kmh: None,
            physics_state: None,
            cargo_items: Vec::new(),
            camera_preset: Some(b.preset.into()),
            follow_id: None,
        }),
    };

    // Target despawned (pallet dispatched, etc.): drop the selection
    if info.is_none() {
        selection.target = None;
    }
    telemetry.selected_object = info;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obb_pick_follows_rotation() {
        // 8m-long box along local X, rotated 90 degrees so it lies along world Z
        let gtf = GlobalTransform::from(
            Transform::from_xyz(10.0, 0.0, 0.0)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
        );
        let half = Vec3::new(4.0, 1.0, 1.0);
        let down = Vec3::NEG_Y;
        // 3m along world Z: inside the rotated box
        assert!(ray_obb_distance(Vec3::new(10.0, 10.0, 3.0), down, &gtf, Vec3::ZERO, half).is_some());
        // 3m along world X: outside (would hit if rotation were ignored)
        assert!(ray_obb_distance(Vec3::new(13.0, 10.0, 0.0), down, &gtf, Vec3::ZERO, half).is_none());
        let d = ray_obb_distance(Vec3::new(10.0, 10.0, 0.0), down, &gtf, Vec3::ZERO, half).unwrap();
        assert!((d - 9.0).abs() < 1e-3);
    }
}
