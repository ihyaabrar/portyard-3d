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

    pub fn clear_all(&mut self) -> Vec<Entity> {
        let mut entities = Vec::new();
        for slot in &mut self.slots {
            if let Some(ent) = slot.cargo_entity.take() {
                entities.push(ent);
            }
            slot.status = SlotStatus::Empty;
        }
        entities
    }
}

pub fn spawn_storage_racks(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut registry: ResMut<RackRegistry>,
) {
    let upright_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.38, 0.62), // Maritime Blue steel uprights
        perceptual_roughness: 0.38,
        metallic: 0.6,
        ..default()
    });
    let beam_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.56, 0.12), // High-vis industrial orange beams
        perceptual_roughness: 0.4,
        metallic: 0.3,
        ..default()
    });
    let deck_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.90, 0.94), // Clean galvanized light steel deck
        perceptual_roughness: 0.55,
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

    let upright_mesh = meshes.add(Cuboid::new(0.14, 5.2, 0.14));
    let cross_beam_mesh = meshes.add(Cuboid::new(6.8, 0.14, 0.10));
    let side_brace_mesh = meshes.add(Cuboid::new(0.10, 0.10, 1.65));
    let deck_mesh = meshes.add(Cuboid::new(3.1, 0.06, 1.55));

    for (unit_name, cx, cz) in units {
        // Spawn physical rack steel frame
        commands
            .spawn((Transform::from_xyz(cx, 0.0, cz), Visibility::default()))
            .with_children(|rack| {
                // 6 upright posts (left, center, right x front & back)
                for ux in [-3.35_f32, 0.0, 3.35] {
                    for uz in [-0.82_f32, 0.82] {
                        rack.spawn((
                            Mesh3d(upright_mesh.clone()),
                            MeshMaterial3d(upright_mat.clone()),
                            Transform::from_xyz(ux, 2.6, uz),
                        ));
                    }
                    // Side horizontal braces per tier
                    for &ty in &tier_heights {
                        rack.spawn((
                            Mesh3d(side_brace_mesh.clone()),
                            MeshMaterial3d(upright_mat.clone()),
                            Transform::from_xyz(ux, ty, 0.0),
                        ));
                    }
                }

                // Horizontal orange beams & steel shelf decks per tier
                for &ty in &tier_heights {
                    for bz in [-0.80_f32, 0.80] {
                        rack.spawn((
                            Mesh3d(cross_beam_mesh.clone()),
                            MeshMaterial3d(beam_mat.clone()),
                            Transform::from_xyz(0.0, ty, bz),
                        ));
                    }
                    for &bx in &bay_offsets_x {
                        rack.spawn((
                            Mesh3d(deck_mesh.clone()),
                            MeshMaterial3d(deck_mat.clone()),
                            Transform::from_xyz(bx, ty + 0.03, 0.0),
                        ));
                    }
                }
            });

        // Register 6 logical slots for this rack unit
        for (tier_idx, &ty) in tier_heights.iter().enumerate() {
            for (bay_idx, &bx) in bay_offsets_x.iter().enumerate() {
                let slot_x = cx + bx;
                let code = format!("{}-B{}-L{}", unit_name, bay_idx + 1, tier_idx + 1);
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
}
