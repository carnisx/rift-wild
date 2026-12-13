use macroquad::prelude::*;

use crate::noise::Rng;
use crate::world::*;

pub const ATLAS_COLS: u16 = 4;
pub const ATLAS_ROWS: u16 = 4;
const TILE_PX: u16 = 16;

pub const T_GRASS_TOP: u8 = 0;
pub const T_GRASS_SIDE: u8 = 1;
pub const T_DIRT: u8 = 2;
pub const T_STONE: u8 = 3;
pub const T_SAND: u8 = 4;
pub const T_LOG_SIDE: u8 = 5;
pub const T_LOG_TOP: u8 = 6;
pub const T_LEAVES: u8 = 7;
pub const T_SNOW: u8 = 8;
pub const T_CRYSTAL: u8 = 9;
pub const T_WATER: u8 = 10;

pub struct Atlas {
    pub texture: Texture2D,
}

pub fn block_face_tile(block: u8, dir: usize) -> u8 {
    match block {
        GRASS => {
            if dir == 2 {
                T_GRASS_TOP
            } else if dir == 3 {
                T_DIRT
            } else {
                T_GRASS_SIDE
            }
        }
        DIRT => T_DIRT,
        STONE => T_STONE,
        SAND => T_SAND,
        LOG => {
            if dir == 2 || dir == 3 {
                T_LOG_TOP
            } else {
                T_LOG_SIDE
            }
        }
        LEAVES => T_LEAVES,
        SNOW => T_SNOW,
        CRYSTAL => T_CRYSTAL,
        WATER => T_WATER,
        _ => T_DIRT,
    }
}

fn rgb(r: i32, g: i32, b: i32) -> Color {
    Color::from_rgba(r.clamp(0, 255) as u8, g.clamp(0, 255) as u8, b.clamp(0, 255) as u8, 255)
}

fn speckle(rng: &mut Rng, base: (i32, i32, i32), amount: i32) -> Color {
    let v = (rng.next_f32() * 2.0 - 1.0) * amount as f32;
    rgb(base.0 + v as i32, base.1 + v as i32, base.2 + v as i32)
}

fn tile_color(tile: u8, px: i32, py: i32, rng: &mut Rng) -> Color {
    match tile {
        T_GRASS_TOP => speckle(rng, (72, 158, 66), 22),
        T_GRASS_SIDE => {
            let grass_depth = 3 + ((px * 7 + 3) % 3);
            if py < grass_depth {
                speckle(rng, (72, 158, 66), 22)
            } else {
                speckle(rng, (122, 87, 60), 18)
            }
        }
        T_DIRT => speckle(rng, (122, 87, 60), 18),
        T_STONE => speckle(rng, (126, 126, 132), 16),
        T_SAND => speckle(rng, (216, 201, 152), 14),
        T_LOG_SIDE => {
            if px % 4 < 1 {
                speckle(rng, (86, 60, 36), 10)
            } else {
                speckle(rng, (108, 76, 46), 12)
            }
        }
        T_LOG_TOP => {
            let dx = px - 7;
            let dy = py - 7;
            let ring = (dx * dx + dy * dy) % 5 < 2;
            if ring {
                speckle(rng, (120, 86, 52), 10)
            } else {
                speckle(rng, (150, 112, 70), 10)
            }
        }
        T_LEAVES => {
            if rng.chance(0.16) {
                rgb(24, 62, 28)
            } else {
                speckle(rng, (46, 118, 50), 20)
            }
        }
        T_SNOW => speckle(rng, (236, 240, 246), 10),
        T_CRYSTAL => {
            if (px + py) % 8 < 2 {
                rgb(232, 182, 255)
            } else {
                speckle(rng, (168, 92, 226), 22)
            }
        }
        T_WATER => speckle(rng, (52, 112, 202), 12),
        _ => rgb(20, 20, 24),
    }
}

pub fn build_atlas() -> Atlas {
    let w = ATLAS_COLS * TILE_PX;
    let h = ATLAS_ROWS * TILE_PX;
    let mut img = Image::gen_image_color(w, h, WHITE);
    let mut rng = Rng::new(0xA71A_5EED);
    for tile in 0..(ATLAS_COLS * ATLAS_ROWS) as u8 {
        let ox = ((tile as u16) % ATLAS_COLS) * TILE_PX;
        let oy = ((tile as u16) / ATLAS_COLS) * TILE_PX;
        for px in 0..TILE_PX {
            for py in 0..TILE_PX {
                img.set_pixel(
                    (ox + px) as u32,
                    (oy + py) as u32,
                    tile_color(tile, px as i32, py as i32, &mut rng),
                );
            }
        }
    }
    let texture = Texture2D::from_image(&img);
    texture.set_filter(FilterMode::Nearest);
    Atlas { texture }
}

pub fn tile_uv(tile: u8) -> (f32, f32, f32, f32) {
    let col = (tile as u16) % ATLAS_COLS;
    let row = (tile as u16) / ATLAS_COLS;
    let u0 = col as f32 / ATLAS_COLS as f32;
    let u1 = (col + 1) as f32 / ATLAS_COLS as f32;
    let v0 = row as f32 / ATLAS_ROWS as f32;
    let v1 = (row + 1) as f32 / ATLAS_ROWS as f32;
    (u0, v0, u1, v1)
}
