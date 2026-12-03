use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlotStatus {
    Empty,
    Reserved,
    Occupied,
}

#[derive(Clone, Debug)]
pub struct RackSlot {
    pub code: String,
    pub position: Vec3,
    pub approach_pos: Vec3,
    pub shelf_y: f32,
    pub status: SlotStatus,
    pub cargo_entity: Option<Entity>,
}

#[derive(Resource, Default)]
pub struct RackRegistry {
    pub slots: Vec<RackSlot>,
}

impl RackRegistry {
    /// Reserves the next available empty rack slot (fills lower tiers first for realism).
    pub fn reserve_next_empty(&mut self) -> Option<usize> {
        // Prefer lower tiers (shelf_y ascending) then rack order
        let mut best: Option<(usize, f32)> = None;
        for (idx, slot) in self.slots.iter().enumerate() {
            if slot.status == SlotStatus::Empty {
                match best {
                    None => best = Some((idx, slot.shelf_y)),
                    Some((_, best_y)) if slot.shelf_y < best_y - 0.05 => {
                        best = Some((idx, slot.shelf_y));
                    }
                    _ => {}
                }
            }
        }
        if let Some((idx, _)) = best {
            self.slots[idx].status = SlotStatus::Reserved;
            Some(idx)
        } else {
            None
        }
    }

    pub fn mark_occupied(&mut self, idx: usize, cargo: Entity) {
        if let Some(slot) = self.slots.get_mut(idx) {
            slot.status = SlotStatus::Occupied;
            slot.cargo_entity = Some(cargo);
        }
    }

    /// Reserves an occupied slot for Outbound dispatch (highest tier first).
    pub fn reserve_next_occupied(&mut self) -> Option<(usize, Entity)> {
        let mut best: Option<(usize, f32, Entity)> = None;
        for (idx, slot) in self.slots.iter().enumerate() {
            if slot.status == SlotStatus::Occupied {
                if let Some(ent) = slot.cargo_entity {
                    match best {
                        None => best = Some((idx, slot.shelf_y, ent)),
                        Some((_, best_y, _)) if slot.shelf_y > best_y + 0.05 => {
                            best = Some((idx, slot.shelf_y, ent));
                        }
                        _ => {}
                    }
                }
            }
        }
        if let Some((idx, _, ent)) = best {
            self.slots[idx].status = SlotStatus::Reserved;
            Some((idx, ent))
        } else {
            None
        }
    }

    pub fn release_slot(&mut self, idx: usize) {
        if let Some(slot) = self.slots.get_mut(idx) {
            slot.status = SlotStatus::Empty;
            slot.cargo_entity = None;
        }
    }

    pub fn occupied_count(&self) -> usize {
        self.slots
            .iter()
            .filter(|s| s.status == SlotStatus::Occupied)
            .count()
    }

    pub fn total_capacity(&self) -> usize {
        self.slots.len()
    }

    /// Empties every slot, reserved ones included; only for a yard reset that also sends
    /// every forklift home.
    pub fn reset(&mut self) {
        for slot in &mut self.slots {
            slot.status = SlotStatus::Empty;
            slot.cargo_entity = None;
        }
    }

    /// Empties every occupied slot and returns the pallets that were in them. Reserved slots
    /// belong to a forklift mid-job (storing, or picking for dispatch) and are left to it.
    pub fn clear_all(&mut self) -> Vec<Entity> {
        let mut entities = Vec::new();
        for slot in self.slots.iter_mut().filter(|s| s.status == SlotStatus::Occupied) {
            entities.extend(slot.cargo_entity.take());
            slot.status = SlotStatus::Empty;
        }
        entities
    }
}

pub fn spawn_storage_racks(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut registry: ResMut<RackRegistry>,
) {
    let rack_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.42,
        metallic: 0.45,
        ..default()
    });

    // 4 rack units, each with 2 horizontal bays x 3 vertical tiers = 24 total slots
    let units: [(&str, f32, f32); 4] = [
        ("A1", -7.2, 12.6),
        ("A2", 7.2, 12.6),
        ("B1", -7.2, 18.8),
        ("B2", 7.2, 18.8),
    ];

    let tier_heights = [0.18_f32, 1.85_f32, 3.52_f32];
    let bay_offsets_x = [-1.65_f32, 1.65_f32];
    let rack_mesh = meshes.add(rack_unit_mesh(&tier_heights));

    for (unit_name, cx, cz) in units {
        commands.spawn((
            Mesh3d(rack_mesh.clone()),
            MeshMaterial3d(rack_mat.clone()),
            Transform::from_xyz(cx, 0.0, cz),
        ));

        // Register 6 logical slots for this rack unit
        for (tier_idx, &ty) in tier_heights.iter().enumerate() {
            for (bay_idx, &bx) in bay_offsets_x.iter().enumerate() {
                let slot_x = cx + bx;
                let code = format!("{}-B{}-L{}", unit_name, bay_idx + 1, tier_idx + 1);
                let art = crate::labels::make_label(&mut meshes, &mut materials, &mut images, &code, Color::srgb(0.08, 0.09, 0.10), 0.06);
                crate::labels::spawn_label(&mut commands, &art, Vec3::new(slot_x, ty, cz - 0.862), crate::labels::FACE_NEG_Z, None);
                registry.slots.push(RackSlot {
                    code,
                    position: Vec3::new(slot_x, ty + 0.07, cz),
                    approach_pos: Vec3::new(slot_x, 0.0, cz - 2.35),
                    shelf_y: ty + 0.07,
                    status: SlotStatus::Empty,
                    cargo_entity: None,
                });
            }
        }
    }
}

/// One selective pallet rack unit (2 bays x 3 levels): perforated uprights with zig-zag
/// frame bracing and foot plates, step beams with connectors, decking, column guards
/// and location labels.
fn rack_unit_mesh(tier_heights: &[f32; 3]) -> Mesh {
    use crate::meshkit::Kit;
    let blue = Color::srgb(0.02, 0.38, 0.62);
    let orange = Color::srgb(0.95, 0.56, 0.12);
    let galv = Color::srgb(0.86, 0.90, 0.94);
    let hole = Color::srgb(0.05, 0.10, 0.16);
    let yellow = Color::srgb(0.96, 0.78, 0.10);
    let black = Color::srgb(0.08, 0.09, 0.10);
    let white = Color::srgb(0.97, 0.98, 1.0);
    let mut k = Kit::new();
    for ux in [-3.35_f32, 0.0, 3.35] {
        for uz in [-0.82_f32, 0.82] {
            k.cube(Vec3::new(0.14, 5.2, 0.14), Vec3::new(ux, 2.6, uz), blue);
            k.cube(Vec3::new(0.24, 0.02, 0.22), Vec3::new(ux, 0.01, uz), galv);
            // Slot perforations on the aisle face
            for h in 0..12 {
                let y = 0.3 + h as f32 * 0.4;
                k.cube(Vec3::new(0.04, 0.07, 0.004), Vec3::new(ux, y, uz - 0.072), hole);
            }
        }
        // Frame horizontals and diagonals zig-zagging between the front and back uprights
        let mut y = 0.25_f32;
        let mut up = true;
        k.cube(Vec3::new(0.06, 0.06, 1.5), Vec3::new(ux, y, 0.0), blue);
        while y < 4.6 {
            let dy = 0.8;
            let len = (dy * dy + 1.5 * 1.5_f32).sqrt();
            let angle = (dy / 1.5).atan();
            k.part(
                Cuboid::new(0.05, 0.05, len),
                Transform::from_xyz(ux, y + dy * 0.5, 0.0)
                    .with_rotation(Quat::from_rotation_x(if up { -angle } else { angle })),
                blue,
            );
            y += dy;
            up = !up;
        }
        k.cube(Vec3::new(0.06, 0.06, 1.5), Vec3::new(ux, 5.05, 0.0), blue);
        // Yellow column guard with black chevrons on the aisle side
        k.bevel(Vec3::new(0.30, 0.42, 0.16), 0.03, Transform::from_xyz(ux, 0.21, -0.98), yellow);
        for b in 0..2 {
            k.cube(Vec3::new(0.31, 0.06, 0.165), Vec3::new(ux, 0.12 + b as f32 * 0.16, -0.98), black);
        }
    }
    for &ty in tier_heights {
        for bz in [-0.80_f32, 0.80] {
            k.cube(Vec3::new(6.8, 0.14, 0.10), Vec3::new(0.0, ty, bz), orange);
            k.cube(Vec3::new(6.8, 0.03, 0.06), Vec3::new(0.0, ty + 0.08, bz + 0.02 * bz.signum()), orange);
            for ux in [-3.35_f32, 0.0, 3.35] {
                k.cube(Vec3::new(0.22, 0.26, 0.11), Vec3::new(ux, ty - 0.02, bz), Color::srgb(0.82, 0.48, 0.10));
            }
        }
        for bx in [-1.65_f32, 1.65] {
            // Mesh deck: frame plate plus support channels underneath
            k.cube(Vec3::new(3.1, 0.03, 1.55), Vec3::new(bx, ty + 0.045, 0.0), galv);
            for s in 0..3 {
                k.cube(Vec3::new(0.06, 0.05, 1.55), Vec3::new(bx - 1.0 + s as f32, ty + 0.005, 0.0), galv);
            }
            for g in 0..9 {
                k.cube(Vec3::new(3.1, 0.006, 0.02), Vec3::new(bx, ty + 0.062, -0.7 + g as f32 * 0.175), Color::srgb(0.70, 0.74, 0.78));
            }
            // Location label on the front beam
            k.cube(Vec3::new(0.34, 0.10, 0.006), Vec3::new(bx, ty, -0.856), white);
        }
    }
    k.build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rack_registry_reserves_lowest_tier_without_conflicts() {
        let mut reg = RackRegistry::default();
        reg.slots.push(RackSlot {
            code: "A1-B1-L2".into(),
            position: Vec3::new(0.0, 1.9, 12.6),
            approach_pos: Vec3::new(0.0, 0.0, 10.2),
            shelf_y: 1.9,
            status: SlotStatus::Empty,
            cargo_entity: None,
        });
        reg.slots.push(RackSlot {
            code: "A1-B1-L1".into(),
            position: Vec3::new(0.0, 0.25, 12.6),
            approach_pos: Vec3::new(0.0, 0.0, 10.2),
            shelf_y: 0.25,
            status: SlotStatus::Empty,
            cargo_entity: None,
        });

        let first = reg.reserve_next_empty().expect("should reserve L1 first");
        assert_eq!(first, 1);
        assert_eq!(reg.slots[1].status, SlotStatus::Reserved);

        let second = reg.reserve_next_empty().expect("should reserve L2 second");
        assert_eq!(second, 0);
        assert_eq!(reg.reserve_next_empty(), None);
    }

    #[test]
    fn clear_all_leaves_slots_a_forklift_has_reserved() {
        let slot = |status, cargo: Option<u32>| RackSlot {
            code: String::new(),
            position: Vec3::ZERO,
            approach_pos: Vec3::ZERO,
            shelf_y: 0.25,
            status,
            cargo_entity: cargo.map(Entity::from_raw_u32).map(Option::unwrap),
        };
        let mut reg = RackRegistry::default();
        reg.slots.push(slot(SlotStatus::Occupied, Some(1)));
        reg.slots.push(slot(SlotStatus::Reserved, Some(2))); // outbound pick in progress
        reg.slots.push(slot(SlotStatus::Reserved, None)); // inbound store in progress

        let cleared = reg.clear_all();
        assert_eq!(cleared.len(), 1);
        assert_eq!(reg.slots[0].status, SlotStatus::Empty);
        assert_eq!(reg.slots[1].status, SlotStatus::Reserved);
        assert!(reg.slots[1].cargo_entity.is_some());
        assert_eq!(reg.slots[2].status, SlotStatus::Reserved);
    }
}
