//! Static batching: the scenery is spawned as hundreds of separate primitives, one draw call
//! each. Once their transforms have propagated, opaque meshes that never move are merged per
//! material and 40 m map cell, so the GPU sees a few dozen meshes and frustum culling still
//! works cell by cell.

use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::collections::HashMap;

use crate::cargo::CargoPallet;
use crate::environment::buildings::{Cutaway, GarageDoor, LighthouseBeam, TowerRadar};
use crate::environment::effects::{ShipWakeFoam, SmokePuff};
use crate::environment::ground::{OceanShimmer, OceanSurface};
use crate::environment::rail_station::{RailSignalLight, RmgCrane};
use crate::environment::warehouse::DockStatusBeacon;
use crate::environment::{SkyCloud, YardFloodLight};
use crate::vehicles::crane::StsCrane;
use crate::vehicles::ship::{CargoShip, HarborTug};
use crate::vehicles::train::FreightTrain;
use crate::vehicles::{AmberBeacon, VehicleTag};

const CELL: f32 = 40.0;

/// Anything that moves, animates, swaps its material or toggles visibility keeps its own
/// entities, along with everything parented under it.
type Dynamic = Or<(
    Or<(With<VehicleTag>, With<CargoPallet>, With<CargoShip>, With<HarborTug>, With<StsCrane>, With<FreightTrain>)>,
    Or<(With<RmgCrane>, With<TowerRadar>, With<LighthouseBeam>, With<Cutaway>, With<GarageDoor>)>,
    Or<(With<SmokePuff>, With<ShipWakeFoam>, With<OceanSurface>, With<OceanShimmer>, With<SkyCloud>)>,
    Or<(With<YardFloodLight>, With<RailSignalLight>, With<DockStatusBeacon>, With<AmberBeacon>)>,
)>;

#[derive(PartialEq, Eq, Hash)]
struct BatchKey {
    material: AssetId<StandardMaterial>,
    layout: Vec<bevy::mesh::MeshVertexAttributeId>,
    casts_shadow: bool,
    cell: (i32, i32),
}

/// Runs once, on the second frame (the first `PostUpdate` has filled `GlobalTransform` and
/// the flat-shadow pass has tagged thin meshes).
#[allow(clippy::type_complexity)]
pub fn batch_static_meshes(
    mut commands: Commands,
    mut frame: Local<u32>,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<Assets<StandardMaterial>>,
    candidates: Query<(
        Entity,
        &Mesh3d,
        &MeshMaterial3d<StandardMaterial>,
        &GlobalTransform,
        &InheritedVisibility,
        Has<NotShadowCaster>,
    )>,
    parents: Query<&ChildOf>,
    dynamic: Query<(), Dynamic>,
) {
    *frame += 1;
    if *frame != 2 {
        return;
    }

    let mut groups: HashMap<BatchKey, Vec<(Entity, Transform)>> = HashMap::new();
    let mut handles: HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>> = HashMap::new();
    for (entity, mesh, material, gt, visible, no_shadow) in &candidates {
        if !visible.get() || parents.iter_ancestors(entity).chain([entity]).any(|e| dynamic.contains(e)) {
            continue;
        }
        let Some(mat) = materials.get(&material.0) else { continue };
        let Some(m) = meshes.get(&mesh.0) else { continue };
        if mat.alpha_mode != AlphaMode::Opaque
            || m.primitive_topology() != PrimitiveTopology::TriangleList
            || m.indices().is_none()
        {
            continue;
        }
        let t = gt.translation();
        let key = BatchKey {
            material: material.0.id(),
            layout: layout(m),
            casts_shadow: !no_shadow,
            cell: ((t.x / CELL).floor() as i32, (t.z / CELL).floor() as i32),
        };
        handles.entry(key.material).or_insert_with(|| material.0.clone());
        groups.entry(key).or_default().push((entity, gt.compute_transform()));
    }

    let mut merged_parts = 0;
    let mut batches = 0;
    for (key, members) in groups {
        if members.len() < 2 {
            continue;
        }
        let parts = members.iter().filter_map(|(e, tf)| {
            let (_, mesh, ..) = candidates.get(*e).ok()?;
            Some((meshes.get(&mesh.0)?.clone(), *tf))
        });
        let Some(batch) = merge_world_meshes(parts) else { continue };
        let mut e = commands.spawn((Mesh3d(meshes.add(batch)), MeshMaterial3d(handles[&key.material].clone())));
        if !key.casts_shadow {
            e.insert(NotShadowCaster);
        }
        // The originals keep their place in the hierarchy; only their mesh goes
        for (entity, _) in &members {
            commands.entity(*entity).remove::<Mesh3d>();
        }
        merged_parts += members.len();
        batches += 1;
    }
    info!("static batching: {merged_parts} meshes merged into {batches}");
}

fn layout(m: &Mesh) -> Vec<bevy::mesh::MeshVertexAttributeId> {
    let mut ids: Vec<_> = m.attributes().map(|(attr, _)| attr.id).collect();
    ids.sort_unstable_by_key(|id| format!("{id:?}"));
    ids
}

/// Bakes each transform into its mesh and appends them into one u32-indexed mesh. `None` if
/// there is nothing to merge or the layouts disagree.
pub fn merge_world_meshes(parts: impl IntoIterator<Item = (Mesh, Transform)>) -> Option<Mesh> {
    let mut out: Option<Mesh> = None;
    for (mut m, tf) in parts {
        // u32 indices so a batch can pass 65 535 vertices
        let wide: Vec<u32> = m.indices()?.iter().map(|i| i as u32).collect();
        m.insert_indices(Indices::U32(wide));
        m.transform_by(tf);
        match &mut out {
            None => out = Some(m),
            // `merge` silently drops attributes the base lacks, so insist on equal layouts
            Some(base) if layout(base) == layout(&m) => base.merge(&m).ok()?,
            Some(_) => return None,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn merged_mesh_holds_every_part_in_world_space() {
        let cube = Mesh::from(Cuboid::from_length(1.0));
        let n = cube.count_vertices();
        let merged = merge_world_meshes([
            (cube.clone(), Transform::IDENTITY),
            (cube.clone(), Transform::from_xyz(10.0, 0.0, 0.0).with_scale(Vec3::splat(2.0))),
        ])
        .unwrap();
        assert_eq!(merged.count_vertices(), 2 * n);
        assert_eq!(merged.indices().unwrap().len(), 2 * cube.indices().unwrap().len());
        assert!(matches!(merged.indices(), Some(Indices::U32(_))));
        let Some(VertexAttributeValues::Float32x3(pos)) = merged.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("positions")
        };
        let max_x = pos.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
        assert!((max_x - 11.0).abs() < 1e-5, "second cube scaled x2 around x=10: {max_x}");
        // Indices of the second part point past the first part's vertices
        let max_i = merged.indices().unwrap().iter().max().unwrap();
        assert_eq!(max_i, 2 * n - 1);
    }

    #[test]
    fn mismatched_layouts_do_not_merge() {
        let plain = Mesh::from(Cuboid::from_length(1.0));
        let mut coloured = plain.clone();
        coloured.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0, 1.0, 1.0, 1.0]; plain.count_vertices()]);
        assert!(merge_world_meshes([(plain, Transform::IDENTITY), (coloured, Transform::IDENTITY)]).is_none());
    }
}
