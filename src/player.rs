use macroquad::prelude::*;

use crate::world::World;

pub const PLAYER_RADIUS: f32 = 0.3;
pub const PLAYER_HEIGHT: f32 = 1.8;
pub const EYE_HEIGHT: f32 = 1.62;

pub struct Player {
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub on_ground: bool,
    pub walk_time: f32,
}

impl Player {
    pub fn new(pos: Vec3) -> Self {
        Self {
            pos,
            vel: vec3(0.0, 0.0, 0.0),
            yaw: 0.0,
            pitch: -0.2,
            on_ground: false,
            walk_time: 0.0,
        }
    }

    pub fn eye_pos(&self) -> Vec3 {
        self.pos + vec3(0.0, EYE_HEIGHT, 0.0)
    }

    pub fn look_dir(&self) -> Vec3 {
        let cp = self.pitch.cos();
        vec3(cp * self.yaw.sin(), self.pitch.sin(), cp * self.yaw.cos())
    }

    pub fn apply_look(&mut self, dx: f32, dy: f32, sensitivity: f32) {
        self.yaw -= dx * 0.0025 * sensitivity;
        self.pitch -= dy * 0.0025 * sensitivity;
        self.pitch = self.pitch.clamp(-1.55, 1.55);
        self.yaw = self.yaw.rem_euclid(std::f32::consts::TAU);
    }

    pub fn move_player(
        &mut self,
        dt: f32,
        world: &World,
        input: Vec2,
        sprint: bool,
        jump: bool,
    ) {
        let speed = if sprint { 9.0 } else { 5.5 };
        let dir_h = vec3(self.yaw.sin(), 0.0, self.yaw.cos());
        let right_h = vec3(-self.yaw.cos(), 0.0, self.yaw.sin());
        let mut wish = dir_h * input.x + right_h * input.y;
        if wish.length_squared() > 1e-6 {
            wish = wish.normalize() * speed;
        }
        let t = (1.0 - (-dt * 12.0).exp()).min(1.0);
        self.vel.x += (wish.x - self.vel.x) * t;
        self.vel.z += (wish.z - self.vel.z) * t;
        self.vel.y -= 26.0 * dt;
        if jump && self.on_ground {
            self.vel.y = 8.6;
        }
        self.vel.y = self.vel.y.max(-50.0);

        let horiz_speed = (self.vel.x * self.vel.x + self.vel.z * self.vel.z).sqrt();
        if self.on_ground && horiz_speed > 0.5 {
            self.walk_time += dt * horiz_speed;
        }

        self.on_ground = false;
        self.move_axis(world, vec3(self.vel.x * dt, 0.0, 0.0), 0);
        self.move_axis(world, vec3(0.0, self.vel.y * dt, 0.0), 1);
        self.move_axis(world, vec3(0.0, 0.0, self.vel.z * dt), 2);
    }

    fn move_axis(&mut self, world: &World, delta: Vec3, axis: usize) {
        self.pos += delta;
        let min = vec3(
            self.pos.x - PLAYER_RADIUS,
            self.pos.y,
            self.pos.z - PLAYER_RADIUS,
        );
        let max = vec3(
            self.pos.x + PLAYER_RADIUS,
            self.pos.y + PLAYER_HEIGHT,
            self.pos.z + PLAYER_RADIUS,
        );
        let x0 = min.x.floor() as i32;
        let x1 = max.x.floor() as i32;
        let y0 = min.y.floor() as i32;
        let y1 = max.y.floor() as i32;
        let z0 = min.z.floor() as i32;
        let z1 = max.z.floor() as i32;
        for bx in x0..=x1 {
            for by in y0..=y1 {
                for bz in z0..=z1 {
                    if !world.is_solid_at(bx, by, bz) {
                        continue;
                    }
                    match axis {
                        0 => {
                            if delta.x > 0.0 {
                                self.pos.x = bx as f32 - PLAYER_RADIUS - 0.001;
                            } else if delta.x < 0.0 {
                                self.pos.x = bx as f32 + 1.0 + PLAYER_RADIUS + 0.001;
                            }
                            self.vel.x = 0.0;
                        }
                        1 => {
                            if delta.y > 0.0 {
                                self.pos.y = by as f32 - PLAYER_HEIGHT - 0.001;
                            } else if delta.y < 0.0 {
                                self.pos.y = by as f32 + 1.0 + 0.001;
                                self.on_ground = true;
                            }
                            self.vel.y = 0.0;
                        }
                        _ => {
                            if delta.z > 0.0 {
                                self.pos.z = bz as f32 - PLAYER_RADIUS - 0.001;
                            } else if delta.z < 0.0 {
                                self.pos.z = bz as f32 + 1.0 + PLAYER_RADIUS + 0.001;
                            }
                            self.vel.z = 0.0;
                        }
                    }
                    return;
                }
            }
        }
    }
}
