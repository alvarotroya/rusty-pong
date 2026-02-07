use crate::components::*;
use crate::constants::*;
use bevy::math::Vec2;
use bevy::prelude::*;

#[derive(Bundle)]
pub struct BallBundle {
    pub ball: Ball,
    pub position: Position,
    pub velocity: Velocity,
    pub shape: Shape,
}

impl BallBundle {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            ball: Ball,
            position: Position(Vec2::new(0., 0.)),
            velocity: Velocity(Vec2::new(x, y)),
            shape: Shape(Vec2::new(BALL_SIZE, BALL_SIZE)),
        }
    }
}

#[derive(Bundle)]
pub struct PaddleBundle {
    pub paddle: Paddle,
    pub position: Position,
    pub velocity: Velocity,
    pub shape: Shape,
}

impl PaddleBundle {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            paddle: Paddle,
            position: Position(Vec2::new(x, y)),
            velocity: Velocity(Vec2::new(0., 0.)),
            shape: Shape(Vec2::new(PADDLE_WIDTH, PADDLE_HEIGTH)),
        }
    }
}

#[derive(Bundle)]
pub struct BoundaryBundle {
    pub boundary: Boundary,
    pub position: Position,
    pub shape: Shape,
}

impl BoundaryBundle {
    pub fn new(x: f32, y: f32, width: f32) -> Self {
        Self {
            boundary: Boundary,
            position: Position(Vec2::new(x, y)),
            shape: Shape(Vec2::new(width, BOUNDARY_HEIGHT)),
        }
    }
}
