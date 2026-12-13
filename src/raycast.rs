use macroquad::prelude::*;

use crate::world::World;

pub struct RayHit {
    pub block: (i32, i32, i32),
    pub adjacent: (i32, i32, i32),
}

pub fn raycast(world: &World, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<RayHit> {
    let dir = dir.normalize_or_zero();
    let mut x = origin.x.floor() as i32;
    let mut y = origin.y.floor() as i32;
    let mut z = origin.z.floor() as i32;

    let step_x = if dir.x > 0.0 { 1 } else { -1 };
    let step_y = if dir.y > 0.0 { 1 } else { -1 };
    let step_z = if dir.z > 0.0 { 1 } else { -1 };

    let t_delta_x = if dir.x != 0.0 { 1.0 / dir.x.abs() } else { f32::INFINITY };
    let t_delta_y = if dir.y != 0.0 { 1.0 / dir.y.abs() } else { f32::INFINITY };
    let t_delta_z = if dir.z != 0.0 { 1.0 / dir.z.abs() } else { f32::INFINITY };

    let mut t_max_x = if dir.x != 0.0 {
        let frac = if dir.x > 0.0 {
            x as f32 + 1.0 - origin.x
        } else {
            origin.x - x as f32
        };
        frac * t_delta_x
    } else {
        f32::INFINITY
    };
    let mut t_max_y = if dir.y != 0.0 {
        let frac = if dir.y > 0.0 {
            y as f32 + 1.0 - origin.y
        } else {
            origin.y - y as f32
        };
        frac * t_delta_y
    } else {
        f32::INFINITY
    };
    let mut t_max_z = if dir.z != 0.0 {
        let frac = if dir.z > 0.0 {
            z as f32 + 1.0 - origin.z
        } else {
            origin.z - z as f32
        };
        frac * t_delta_z
    } else {
        f32::INFINITY
    };

    let mut prev;

    if world.is_solid_at(x, y, z) {
        return Some(RayHit {
            block: (x, y, z),
            adjacent: (x, y, z),
        });
    }

    loop {
        prev = (x, y, z);
        if t_max_x < t_max_y && t_max_x < t_max_z {
            x += step_x;
            if t_max_x > max_dist {
                return None;
            }
            t_max_x += t_delta_x;
        } else if t_max_y < t_max_z {
            y += step_y;
            if t_max_y > max_dist {
                return None;
            }
            t_max_y += t_delta_y;
        } else {
            z += step_z;
            if t_max_z > max_dist {
                return None;
            }
            t_max_z += t_delta_z;
        }
        if world.is_solid_at(x, y, z) {
            return Some(RayHit {
                block: (x, y, z),
                adjacent: prev,
            });
        }
    }
}
