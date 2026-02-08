use crate::constants::*;
use crate::BoundaryBundle;
use bevy::prelude::*;
use bevy::sprite::MaterialMesh2dBundle;

pub fn spawn_boundary(
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    window: Query<&Window>,
) {
    if let Ok(window) = window.get_single() {
        let window_width = window.resolution.width();
        let window_height = window.resolution.height();

        let top_boundary_y = window_height / 2.0 - BOUNDARY_HEIGHT / 2.0;
        let bottom_boundary_y = -window_height / 2.0 + BOUNDARY_HEIGHT / 2.0;

        let top_boundary = BoundaryBundle::new(0., top_boundary_y, window_width);
        let bottom_boundary = BoundaryBundle::new(0., bottom_boundary_y, window_width);

        let mesh = Mesh::from(Rectangle::from_size(top_boundary.shape.0));
        let material = ColorMaterial::from(Color::srgb(1.0, 1.0, 1.0));

        let mesh_handle = meshes.add(mesh);
        let material_handle = materials.add(material);

        commands.spawn((
            top_boundary,
            MaterialMesh2dBundle {
                mesh: mesh_handle.clone().into(),
                material: material_handle.clone(),
                ..default()
            },
        ));

        commands.spawn((
            bottom_boundary,
            MaterialMesh2dBundle {
                mesh: mesh_handle.clone().into(),
                material: material_handle.clone(),
                ..default()
            },
        ));
    }
}
