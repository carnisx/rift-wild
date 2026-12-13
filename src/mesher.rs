use macroquad::models::Vertex;
use macroquad::prelude::*;

use crate::textures::{block_face_tile, tile_uv};
use crate::world::*;

pub struct ChunkMeshes {
    pub opaque: Mesh,
    pub water: Mesh,
}

fn to_rgba(c: Color) -> [u8; 4] {
    [
        (c.r * 255.0) as u8,
        (c.g * 255.0) as u8,
        (c.b * 255.0) as u8,
        (c.a * 255.0) as u8,
    ]
}

const FACE_NORMALS: [[f32; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
];

const FACE_SHADE: [f32; 6] = [0.78, 0.78, 1.0, 0.52, 0.88, 0.88];

fn face_verts(dir: usize, x: i32, y: i32, z: i32) -> [Vec3; 4] {
    let (x, y, z) = (x as f32, y as f32, z as f32);
    match dir {
        0 => [
            vec3(x + 1.0, y, z),
            vec3(x + 1.0, y + 1.0, z),
            vec3(x + 1.0, y + 1.0, z + 1.0),
            vec3(x + 1.0, y, z + 1.0),
        ],
        1 => [
            vec3(x, y, z + 1.0),
            vec3(x, y + 1.0, z + 1.0),
            vec3(x, y + 1.0, z),
            vec3(x, y, z),
        ],
        2 => [
            vec3(x, y + 1.0, z),
            vec3(x, y + 1.0, z + 1.0),
            vec3(x + 1.0, y + 1.0, z + 1.0),
            vec3(x + 1.0, y + 1.0, z),
        ],
        3 => [
            vec3(x, y, z),
            vec3(x + 1.0, y, z),
            vec3(x + 1.0, y, z + 1.0),
            vec3(x, y, z + 1.0),
        ],
        4 => [
            vec3(x, y, z + 1.0),
            vec3(x + 1.0, y, z + 1.0),
            vec3(x + 1.0, y + 1.0, z + 1.0),
            vec3(x, y + 1.0, z + 1.0),
        ],
        _ => [
            vec3(x + 1.0, y, z),
            vec3(x, y, z),
            vec3(x, y + 1.0, z),
            vec3(x + 1.0, y + 1.0, z),
        ],
    }
}

fn vertex_ao(world: &World, block: (i32, i32, i32), dir: usize, vert: Vec3) -> f32 {
    let n = FACE_NORMALS[dir];
    let (bx, by, bz) = block;
    let nx = bx + n[0] as i32;
    let ny = by + n[1] as i32;
    let nz = bz + n[2] as i32;

    let axes = match dir {
        0 | 1 => [1usize, 2usize],
        2 | 3 => [0usize, 2usize],
        _ => [0usize, 1usize],
    };

    let coords = [bx as f32, by as f32, bz as f32];
    let vcoords = [vert.x, vert.y, vert.z];
    let off = |axis: usize| -> f32 {
        if vcoords[axis] - coords[axis] > 0.5 {
            1.0
        } else {
            -1.0
        }
    };
    let d1 = off(axes[0]);
    let d2 = off(axes[1]);

    let at = |a: f32, b: f32| -> bool {
        let p = [
            nx + if a != 0.0 && axes[0] == 0 { a as i32 } else { 0 },
            ny + if a != 0.0 && axes[0] == 1 { a as i32 } else { 0 },
            nz + if a != 0.0 && axes[0] == 2 { a as i32 } else { 0 },
        ];
        let q = [
            p[0] + if b != 0.0 && axes[1] == 0 { b as i32 } else { 0 },
            p[1] + if b != 0.0 && axes[1] == 1 { b as i32 } else { 0 },
            p[2] + if b != 0.0 && axes[1] == 2 { b as i32 } else { 0 },
        ];
        is_opaque(world.get_block(q[0], q[1], q[2]))
    };

    let s1 = at(d1, 0.0);
    let s2 = at(0.0, d2);
    let corner = at(d1, d2);

    let ao = if s1 && s2 {
        0
    } else {
        3 - (s1 as i32 + s2 as i32 + corner as i32)
    };
    0.58 + 0.14 * ao as f32
}

fn push_quad(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u16>,
    verts: [Vec3; 4],
    normal: Vec3,
    tile: u8,
    shade: f32,
    ao: [f32; 4],
    tint: Color,
) {
    if vertices.len() + 4 > 65_500 {
        return;
    }
    let (u0, v0, u1, v1) = tile_uv(tile);
    let base = vertices.len() as u16;
    for (i, v) in verts.iter().enumerate() {
        let fu = (v.x - v.x.floor()).clamp(0.0, 1.0);
        let fv = (v.y - v.y.floor()).clamp(0.0, 1.0);
        let horiz_u = u0 + fu * (u1 - u0);
        let vert_v = v0 + (1.0 - fv) * (v1 - v0);
        let uv = if normal.y != 0.0 {
            let fz = (v.z - v.z.floor()).clamp(0.0, 1.0);
            (horiz_u, v0 + fz * (v1 - v0))
        } else {
            (horiz_u, vert_v)
        };
        let bright = shade * ao[i];
        vertices.push(Vertex {
            position: *v,
            uv: vec2(uv.0, uv.1),
            color: to_rgba(Color::new(
                tint.r * bright,
                tint.g * bright,
                tint.b * bright,
                tint.a,
            )),
            normal: vec4(normal.x, normal.y, normal.z, 0.0),
        });
    }
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

pub fn build_chunk_mesh(world: &World, cx: i32, cz: i32, texture: &Texture2D) -> ChunkMeshes {
    let mut opaque_v: Vec<Vertex> = Vec::new();
    let mut opaque_i: Vec<u16> = Vec::new();
    let mut water_v: Vec<Vertex> = Vec::new();
    let mut water_i: Vec<u16> = Vec::new();

    let base_x = cx * CHUNK_SIZE;
    let base_z = cz * CHUNK_SIZE;

    for lx in 0..CHUNK_SIZE {
        for lz in 0..CHUNK_SIZE {
            let wx = base_x + lx;
            let wz = base_z + lz;
            for y in 0..WORLD_HEIGHT {
                let block = world.get_block(wx, y, wz);
                if block == AIR {
                    continue;
                }
                if block == WATER {
                    for dir in 0..6 {
                        let n = FACE_NORMALS[dir];
                        let nb = world.get_block(wx + n[0] as i32, y + n[1] as i32, wz + n[2] as i32);
                        if nb == AIR {
                            let verts = face_verts(dir, wx, y, wz);
                            push_quad(
                                &mut water_v,
                                &mut water_i,
                                verts,
                                vec3(n[0], n[1], n[2]),
                                block_face_tile(block, dir),
                                FACE_SHADE[dir],
                                [1.0; 4],
                                Color::new(0.35, 0.55, 0.9, 1.0),
                            );
                        }
                    }
                    continue;
                }
                for dir in 0..6 {
                    let n = FACE_NORMALS[dir];
                    let nb =
                        world.get_block(wx + n[0] as i32, y + n[1] as i32, wz + n[2] as i32);
                    if is_opaque(nb) {
                        continue;
                    }
                    let verts = face_verts(dir, wx, y, wz);
                    let mut ao = [1.0f32; 4];
                    for (i, v) in verts.iter().enumerate() {
                        ao[i] = vertex_ao(world, (wx, y, wz), dir, *v);
                    }
                    push_quad(
                        &mut opaque_v,
                        &mut opaque_i,
                        verts,
                        vec3(n[0], n[1], n[2]),
                        block_face_tile(block, dir),
                        FACE_SHADE[dir],
                        ao,
                        WHITE,
                    );
                }
            }
        }
    }

    ChunkMeshes {
        opaque: Mesh {
            vertices: opaque_v,
            indices: opaque_i,
            texture: Some(texture.clone()),
        },
        water: Mesh {
            vertices: water_v,
            indices: water_i,
            texture: Some(texture.clone()),
        },
    }
}
