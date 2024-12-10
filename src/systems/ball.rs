use crate::components::*;
use crate::constants::*;
use crate::BallBundle;
use bevy::prelude::*;
use bevy::sprite::MaterialMesh2dBundle;
use rand::Rng;

pub fn spawn_ball(
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let shape = Mesh::from(Circle::new(BALL_SIZE));
    let color = ColorMaterial::from(Color::srgb(1.0, 0.0, 0.0));

    let mesh_handle = meshes.add(shape);
    let material_handle = materials.add(color);

    commands.spawn((
        BallBundle::new(1., 0.),
        MaterialMesh2dBundle {
            mesh: mesh_handle.into(),
            material: material_handle,
            ..default()
        },
    ));
}

pub fn move_ball(mut ball: Query<(&mut Velocity, &mut Position), With<Ball>>) {
    if let Ok((velocity, mut position)) = ball.get_single_mut() {
        position.0 += velocity.0 * BALL_SPEED;
    }
}

pub fn update_entity_position(mut ball: Query<(&mut Transform, &Position)>) {
    for (mut transform, position) in ball.iter_mut() {
        transform.translation = position.0.extend(0.);
    }
}

pub fn detect_scoring(
    mut ball_query: Query<&mut Position, With<Ball>>,
    window_query: Query<&Window>,
    mut score_event_writer: EventWriter<Scored>,
) {
    let window = match window_query.get_single() {
        Ok(window) => window,
        Err(_) => return,
    };

    let half_window_width = window.resolution.width() / 2.;
    let ball_position = match ball_query.get_single_mut() {
        Ok(ball_position) => ball_position,
        Err(_) => return,
    };

    if ball_position.0.x > half_window_width {
        score_event_writer.send(Scored(Scorer::Player2));
    } else if ball_position.0.x < -half_window_width {
        score_event_writer.send(Scored(Scorer::Player1));
    }
}

pub fn respawn_ball(
    mut ball_query: Query<(&mut Position, &mut Velocity), With<Ball>>,
    mut events: EventReader<Scored>,
) {
    if let Ok((mut position, mut velocity)) = ball_query.get_single_mut() {
        for event in events.read() {
            position.0 = Vec2::new(0., 0.);

            let mut rng = rand::thread_rng();
            let pi_4 = std::f32::consts::PI / 4.0;

            let angle: f32 = match event.0 {
                Scorer::Player1 => rng.gen_range(-pi_4..pi_4),
                Scorer::Player2 => rng.gen_range(3.0 * pi_4..5.0 * pi_4),
            };

            velocity.0 = Vec2::new(angle.cos(), angle.sin()) * BALL_SPEED;
        }
    }
}
