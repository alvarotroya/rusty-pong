use bevy::prelude::*;
mod bundles;
mod components;
mod constants;
mod systems;

use bundles::*;
use components::*;
use systems::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(create_window()))
        .add_systems(
            Startup,
            (spawn_dotted_line, spawn_ball, spawn_paddles, spawn_camera),
        )
        .add_systems(Update, (move_ball, update_entity_position))
        .run();
}
