use macroquad::prelude::*;

use crate::player::Player;
use crate::world::World;

pub fn first_person(p: &Player, fov: f32) -> Camera3D {
    let eye = p.eye_pos();
    Camera3D {
        position: eye,
        target: eye + p.look_dir(),
        up: vec3(0.0, 1.0, 0.0),
        fovy: fov,
        projection: Projection::Perspective,
        ..Default::default()
    }
}

pub fn third_person(p: &Player, world: &World, fov: f32) -> Camera3D {
    let head = p.pos + vec3(0.0, 1.5, 0.0);
    let back = -p.look_dir();
    let mut dist = 4.0;
    for i in 1..=16 {
        let d = 4.0 * (i as f32 / 16.0);
        let point = head + back * d;
        if world.is_solid_at(
            point.x.floor() as i32,
            point.y.floor() as i32,
            point.z.floor() as i32,
        ) {
            dist = (d - 0.35).max(0.5);
            break;
        }
    }
    Camera3D {
        position: head + back * dist,
        target: head + vec3(0.0, 0.1, 0.0),
        up: vec3(0.0, 1.0, 0.0),
        fovy: fov,
        projection: Projection::Perspective,
        ..Default::default()
    }
}
