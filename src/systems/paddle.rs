use crate::components::*;
use crate::constants::*;
use crate::PaddleBundle;
use bevy::prelude::*;
use bevy::sprite::MaterialMesh2dBundle;

pub fn spawn_paddles(
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    window: Query<&Window>,
) {
    if let Ok(window) = window.get_single() {
        let window_width = window.resolution.width();
        let padding = 50.;
        let right_paddle_x = window_width / 2. - padding;
        let left_paddle_x = -window_width / 2. + padding;

        let mesh = Mesh::from(Rectangle::new(PADDLE_WIDTH, PADDLE_HEIGTH));
        let mesh_handle = meshes.add(mesh);

        commands.spawn((
            Player1,
            PaddleBundle::new(right_paddle_x, 0.),
            MaterialMesh2dBundle {
                mesh: mesh_handle.clone().into(),
                material: materials.add(ColorMaterial::from(Color::srgb(0.0, 1.0, 0.0))),
                ..default()
            },
        ));

        commands.spawn((
            Player2,
            PaddleBundle::new(left_paddle_x, 0.),
            MaterialMesh2dBundle {
                mesh: mesh_handle.clone().into(),
                material: materials.add(ColorMaterial::from(Color::srgb(0.0, 0.0, 1.0))),
                ..default()
            },
        ));
    }
}

pub fn move_player1_paddle(
    mut paddle: Query<&mut Velocity, With<Player1>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    if let Ok(mut velocity) = paddle.get_single_mut() {
        if keyboard_input.pressed(KeyCode::ArrowUp) {
            velocity.0 = Vec2::new(0., 1.0);
        } else if keyboard_input.pressed(KeyCode::ArrowDown) {
            velocity.0 = Vec2::new(0., -1.0);
        } else {
            // stop paddle if no key is pressed
            velocity.0 = Vec2::new(0., 0.);
        }
    }
}

pub fn move_player2_paddle(
    mut paddle: Query<&mut Velocity, With<Player2>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    if let Ok(mut velocity) = paddle.get_single_mut() {
        if keyboard_input.pressed(KeyCode::ArrowLeft) {
            velocity.0 = Vec2::new(0., 1.0);
        } else if keyboard_input.pressed(KeyCode::ArrowRight) {
            velocity.0 = Vec2::new(0., -1.0);
        } else {
            // stop paddle if no key is pressed
            velocity.0 = Vec2::new(0., 0.);
        }
    }
}

pub fn move_paddles(
    mut paddle: Query<(&Velocity, &mut Position), With<Paddle>>,
    window: Query<&Window>,
) {
    if let Ok(window) = window.get_single() {
        let window_height = window.resolution.height();

        for (velocity, mut position) in paddle.iter_mut() {
            let new_position = position.0 + velocity.0 * PADDLE_SPEED;
            if new_position.y.abs() < window_height / 2.0 - PADDLE_HEIGTH / 2.0 {
                position.0 = new_position;
            }
        }
    }
}
