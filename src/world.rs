use std::collections::HashMap;

use crate::noise::{mix_coords, Noise2D, Rng};

pub const CHUNK_SIZE: i32 = 32;
pub const WORLD_HEIGHT: i32 = 64;
pub const SEA_LEVEL: i32 = 20;

pub const AIR: u8 = 0;
pub const GRASS: u8 = 1;
pub const DIRT: u8 = 2;
pub const STONE: u8 = 3;
pub const SAND: u8 = 4;
pub const LOG: u8 = 5;
pub const LEAVES: u8 = 6;
pub const SNOW: u8 = 7;
pub const CRYSTAL: u8 = 8;
pub const WATER: u8 = 9;

pub const HOTBAR_BLOCKS: [u8; 8] = [GRASS, DIRT, STONE, SAND, LOG, LEAVES, SNOW, CRYSTAL];

pub fn block_name(b: u8) -> &'static str {
    match b {
        GRASS => "Grass",
        DIRT => "Dirt",
        STONE => "Stone",
        SAND => "Sand",
        LOG => "Log",
        LEAVES => "Leaves",
        SNOW => "Snow",
        CRYSTAL => "Crystal",
        WATER => "Water",
        _ => "Air",
    }
}

pub fn is_solid(b: u8) -> bool {
    b != AIR && b != WATER
}

pub fn is_opaque(b: u8) -> bool {
    b != AIR && b != WATER
}

#[derive(Clone)]
pub struct Chunk {
    pub blocks: Vec<u8>,
    pub dirty: bool,
}

impl Chunk {
    fn index(lx: i32, y: i32, lz: i32) -> usize {
        (lz * CHUNK_SIZE * WORLD_HEIGHT + y * CHUNK_SIZE + lx) as usize
    }
}

pub struct World {
    pub chunks: HashMap<(i32, i32), Chunk>,
    pub seed: u64,
    height_noise: Noise2D,
    detail_noise: Noise2D,
}

impl World {
    pub fn new(seed: u64) -> Self {
        Self {
            chunks: HashMap::new(),
            seed,
            height_noise: Noise2D::new(seed),
            detail_noise: Noise2D::new(seed ^ 0x5EED_5EED_0000_0001),
        }
    }

    pub fn chunk_key(x: i32, z: i32) -> (i32, i32) {
        (x.div_euclid(CHUNK_SIZE), z.div_euclid(CHUNK_SIZE))
    }

    pub fn terrain_height(&self, x: i32, z: i32) -> i32 {
        let base = self.height_noise.fbm(x as f32 * 0.006, z as f32 * 0.006, 4);
        let detail = self.detail_noise.fbm(x as f32 * 0.03, z as f32 * 0.03, 3);
        let ridge = (base - 0.5).max(0.0) * 2.0;
        let h = 16.0 + base * 22.0 + detail * 6.0 + ridge * ridge * 44.0;
        (h as i32).clamp(1, WORLD_HEIGHT - 10)
    }

    pub fn get_block(&self, x: i32, y: i32, z: i32) -> u8 {
        if y < 0 || y >= WORLD_HEIGHT {
            return AIR;
        }
        let (cx, cz) = Self::chunk_key(x, z);
        match self.chunks.get(&(cx, cz)) {
            Some(c) => {
                let lx = x.rem_euclid(CHUNK_SIZE);
                let lz = z.rem_euclid(CHUNK_SIZE);
                c.blocks[Chunk::index(lx, y, lz)]
            }
            None => AIR,
        }
    }

    pub fn is_solid_at(&self, x: i32, y: i32, z: i32) -> bool {
        if y < 0 {
            return true;
        }
        if y >= WORLD_HEIGHT {
            return false;
        }
        let (cx, cz) = Self::chunk_key(x, z);
        if !self.chunks.contains_key(&(cx, cz)) {
            return true;
        }
        is_solid(self.get_block(x, y, z))
    }

    pub fn set_block(&mut self, x: i32, y: i32, z: i32, b: u8) {
        if y < 0 || y >= WORLD_HEIGHT {
            return;
        }
        let (cx, cz) = Self::chunk_key(x, z);
        let lx = x.rem_euclid(CHUNK_SIZE);
        let lz = z.rem_euclid(CHUNK_SIZE);
        {
            let chunk = match self.chunks.get_mut(&(cx, cz)) {
                Some(c) => c,
                None => return,
            };
            chunk.blocks[Chunk::index(lx, y, lz)] = b;
            chunk.dirty = true;
        }
        let mark = |w: &mut World, ccx: i32, ccz: i32| {
            if let Some(c) = w.chunks.get_mut(&(ccx, ccz)) {
                c.dirty = true;
            }
        };
        if lx == 0 {
            mark(self, cx - 1, cz);
        }
        if lx == CHUNK_SIZE - 1 {
            mark(self, cx + 1, cz);
        }
        if lz == 0 {
            mark(self, cx, cz - 1);
        }
        if lz == CHUNK_SIZE - 1 {
            mark(self, cx, cz + 1);
        }
    }

    pub fn ensure_chunk(&mut self, cx: i32, cz: i32) {
        if self.chunks.contains_key(&(cx, cz)) {
            return;
        }
        let chunk = self.generate_chunk(cx, cz);
        self.chunks.insert((cx, cz), chunk);
    }

    fn generate_chunk(&self, cx: i32, cz: i32) -> Chunk {
        let mut blocks = vec![AIR; (CHUNK_SIZE * CHUNK_SIZE * WORLD_HEIGHT) as usize];
        let base_x = cx * CHUNK_SIZE;
        let base_z = cz * CHUNK_SIZE;

        for lx in 0..CHUNK_SIZE {
            for lz in 0..CHUNK_SIZE {
                let wx = base_x + lx;
                let wz = base_z + lz;
                let h = self.terrain_height(wx, wz);
                for y in 0..=h {
                    let b = if y == h {
                        if h <= SEA_LEVEL + 1 {
                            SAND
                        } else if h > 46 {
                            SNOW
                        } else if h > 38 {
                            STONE
                        } else {
                            GRASS
                        }
                    } else if y > h - 4 {
                        if h > 38 {
                            STONE
                        } else if h <= SEA_LEVEL + 1 {
                            SAND
                        } else {
                            DIRT
                        }
                    } else {
                        STONE
                    };
                    blocks[Chunk::index(lx, y, lz)] = b;
                }
                for y in h + 1..=SEA_LEVEL {
                    blocks[Chunk::index(lx, y, lz)] = WATER;
                }
                if h > 40 && h + 1 < WORLD_HEIGHT {
                    let mut rng = Rng::new(mix_coords(self.seed, wx, wz, 0xC705_7A1));
                    if rng.chance(0.03) {
                        blocks[Chunk::index(lx, h + 1, lz)] = CRYSTAL;
                    }
                }
            }
        }

        for lx in 2..CHUNK_SIZE - 2 {
            for lz in 2..CHUNK_SIZE - 2 {
                let wx = base_x + lx;
                let wz = base_z + lz;
                let h = self.terrain_height(wx, wz);
                if h <= SEA_LEVEL + 1 || h > 38 {
                    continue;
                }
                if blocks[Chunk::index(lx, h, lz)] != GRASS {
                    continue;
                }
                let mut rng = Rng::new(mix_coords(self.seed, wx, wz, 0x7EE5));
                if rng.chance(0.012) {
                    let trunk = rng.range(4.0, 6.0) as i32;
                    let top = (h + trunk).min(WORLD_HEIGHT - 4);
                    for i in 1..=trunk {
                        if h + i < WORLD_HEIGHT {
                            blocks[Chunk::index(lx, h + i, lz)] = LOG;
                        }
                    }
                    for dy in -2..=2 {
                        for dx in -2..=2 {
                            for dz in -2..=2 {
                                if dx * dx + dy * dy + dz * dz > 5 {
                                    continue;
                                }
                                let nx = lx + dx;
                                let ny = top + dy + 1;
                                let nz = lz + dz;
                                if ny <= 0 || ny >= WORLD_HEIGHT {
                                    continue;
                                }
                                let i = Chunk::index(nx, ny, nz);
                                if blocks[i] == AIR {
                                    blocks[i] = LEAVES;
                                }
                            }
                        }
                    }
                }
            }
        }

        Chunk { blocks, dirty: true }
    }
}
