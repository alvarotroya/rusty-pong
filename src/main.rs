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
        .init_resource::<Score>()
        .add_event::<Scored>()
        .add_systems(
            Startup,
            (
                spawn_dotted_line,
                spawn_ball,
                spawn_boundary,
                spawn_paddles,
                spawn_camera,
                spawn_scoreboard,
            ),
        )
        .add_systems(
            Update,
            (
                move_ball,
                move_player1_paddle,
                move_player2_paddle,
                detect_scoring,
                update_entity_position,
                respawn_ball.after(detect_scoring),
                update_score.after(detect_scoring),
                update_scoreboard.after(update_score),
                move_paddles.after(move_player1_paddle),
                move_paddles.after(move_player2_paddle),
                handle_collisions.after(move_ball),
            ),
        )
        .run();
}
