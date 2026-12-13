use macroquad::prelude::*;

use crate::ui::rgb;

#[derive(Clone)]
pub struct Skin {
    pub name: &'static str,
    pub shirt: Color,
    pub pants: Color,
    pub hair: Color,
    pub tone: Color,
}

pub const PALETTE: [Color; 10] = [
    rgb(0.16, 0.55, 0.55),
    rgb(0.20, 0.42, 0.80),
    rgb(0.45, 0.20, 0.65),
    rgb(0.80, 0.30, 0.30),
    rgb(0.92, 0.70, 0.20),
    rgb(0.25, 0.65, 0.30),
    rgb(0.92, 0.92, 0.92),
    rgb(0.25, 0.25, 0.30),
    rgb(0.55, 0.38, 0.24),
    rgb(0.85, 0.68, 0.55),
];

pub fn default_skins() -> Vec<Skin> {
    vec![
        Skin {
            name: "Wayfinder",
            shirt: PALETTE[0],
            pants: PALETTE[8],
            hair: PALETTE[7],
            tone: PALETTE[9],
        },
        Skin {
            name: "Riftbound",
            shirt: PALETTE[2],
            pants: PALETTE[7],
            hair: PALETTE[6],
            tone: PALETTE[3],
        },
    ]
}

pub fn draw_character(center: Vec3, yaw: f32, skin: &Skin) {
    let (sy, cy) = yaw.sin_cos();
    let local = |dx: f32, dy: f32, dz: f32| {
        center + vec3(-cy * dx + sy * dz, dy, sy * dx + cy * dz)
    };

    draw_cube(local(-0.125, 0.35, 0.0), vec3(0.25, 0.7, 0.25), None, skin.pants);
    draw_cube(local(0.125, 0.35, 0.0), vec3(0.25, 0.7, 0.25), None, skin.pants);
    draw_cube(local(0.0, 1.0, 0.0), vec3(0.5, 0.6, 0.28), None, skin.shirt);
    draw_cube(local(-0.375, 1.0, 0.0), vec3(0.25, 0.6, 0.25), None, skin.shirt);
    draw_cube(local(0.375, 1.0, 0.0), vec3(0.25, 0.6, 0.25), None, skin.shirt);
    draw_cube(local(0.0, 1.55, 0.0), vec3(0.45, 0.45, 0.45), None, skin.tone);
    draw_cube(local(0.0, 1.79, 0.0), vec3(0.5, 0.12, 0.5), None, skin.hair);
}
