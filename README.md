# RIFTWILD — The Sleeping Valley

A 3D open-world sandbox adventure about exploration, creativity, survival and
mysterious dimensions. Written in Rust with [Macroquad](https://macroquad.rs).

## Current build — Phase 1: 3D foundation + sandbox core

- Fully 3D procedural voxel terrain (chunked, streamed around the player)
- First-person and third-person camera (`V` to switch), with terrain-aware third-person framing
- Player movement with AABB collision, gravity, jumping and sprinting
- Mining (left click) and block placing (right click) with a voxel raycast and target highlight
- Hotbar with 8 block types (digits `1`–`8` or mouse wheel)
- Procedural texture atlas with per-face textures, baked face shading and ambient occlusion
- Water rendering, trees, crystal outcrops, beaches and snowy peaks
- Main menu (Play / Character / Settings / More), pause menu
- Character customiser with the two default skins (Wayfinder, Riftbound) and colour selection
- Settings: mouse sensitivity, field of view, render distance

## Download

Single-file download of the full source:
[riftwild-v0.1.0-source.zip](riftwild-v0.1.0-source.zip) — unpack and run:

```bash
cd riftwild
cargo run --release
```

## Build and run

```bash
cargo run --release
```

## Controls

| Input        | Action                          |
| ------------ | ------------------------------- |
| `W A S D`    | Move                            |
| Mouse        | Look                            |
| `Space`      | Jump                            |
| `Shift`      | Sprint                          |
| `V`          | Toggle first/third person       |
| Left click   | Mine block                      |
| Right click  | Place selected block            |
| `1`–`8`/wheel| Select hotbar slot              |
| `Esc`        | Pause menu                      |

## Roadmap

1. **Phase 1 — 3D foundation** ← this build
2. **Phase 2 — Character and menus**: more skins, saved designs, inventory UI
3. **Phase 3 — Graphics**: custom GLSL shaders, shadows, fog, particles, water effects
4. **Phase 4 — Sandbox gameplay**: crafting, inventory, survival systems
5. **Phase 5 — World generation**: biomes, structures, caves, world saving
6. **Phase 6 — Dimensions and content**: The Rift, creatures, rare discoveries

## Project layout

```
src/
├── main.rs        Game loop, screens, chunk streaming, HUD
├── world.rs       Chunk storage, procedural terrain generation
├── mesher.rs      Chunk meshing with face culling, shading and AO
├── textures.rs    Procedural texture atlas
├── noise.rs       Value noise / fBm and seeded RNG
├── player.rs      Movement, physics, collision
├── camera.rs      First and third person cameras
├── raycast.rs     Voxel ray traversal (DDA)
├── character.rs   Skins and blocky character model
├── menu.rs        Menu, character, settings, more, pause screens
├── settings.rs    Settings state
└── ui.rs          Buttons, sliders, colour helpers
```
