mod camera;
mod character;
mod menu;
mod mesher;
mod noise;
mod player;
mod raycast;
mod settings;
mod textures;
mod ui;
mod world;

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use macroquad::models::draw_mesh;
use macroquad::prelude::*;

use camera::{first_person, third_person};
use character::{default_skins, draw_character, Skin};
use menu::{main_menu, pause_screen, MenuAction, PauseAction};
use mesher::{build_chunk_mesh, ChunkMeshes};
use player::Player;
use raycast::raycast;
use settings::Settings;
use textures::{build_atlas, Atlas};
use world::{
    block_name, is_solid, HOTBAR_BLOCKS, World, AIR, CHUNK_SIZE, WORLD_HEIGHT,
};

const SKY: Color = Color::new(0.55, 0.72, 0.95, 1.0);
const MAX_RADIUS: i32 = 10;

enum Screen {
    Menu,
    Character,
    Settings,
    More,
    Playing,
    Paused,
}

struct App {
    screen: Screen,
    settings: Settings,
    skins: Vec<Skin>,
    skin_index: usize,
    world: World,
    player: Option<Player>,
    atlas: Option<Atlas>,
    meshes: HashMap<(i32, i32), ChunkMeshes>,
    first_person: bool,
    selected: usize,
    spawn_point: Vec3,
    offsets: Vec<(i32, i32, f32)>,
}

impl App {
    fn new() -> Self {
        let mut offsets = Vec::new();
        for dx in -MAX_RADIUS..=MAX_RADIUS {
            for dz in -MAX_RADIUS..=MAX_RADIUS {
                let d = ((dx * dx + dz * dz) as f32).sqrt();
                if d <= MAX_RADIUS as f32 {
                    offsets.push((dx, dz, d));
                }
            }
        }
        offsets.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as u64 ^ (d.as_secs() << 20))
            .unwrap_or(12345);
        Self {
            screen: Screen::Menu,
            settings: Settings::default(),
            skins: default_skins(),
            skin_index: 0,
            world: World::new(seed),
            player: None,
            atlas: None,
            meshes: HashMap::new(),
            first_person: true,
            selected: 0,
            spawn_point: vec3(8.0, 40.0, 8.0),
            offsets,
        }
    }

    fn start_game(&mut self) {
        if self.atlas.is_none() {
            self.atlas = Some(build_atlas());
        }
        for dx in -2..=2 {
            for dz in -2..=2 {
                self.world.ensure_chunk(dx, dz);
            }
        }
        let mut surface = 40;
        for y in (0..WORLD_HEIGHT).rev() {
            if is_solid(self.world.get_block(8, y, 8)) {
                surface = y + 1;
                break;
            }
        }
        self.spawn_point = vec3(8.5, surface as f32 + 0.1, 8.5);
        self.player = Some(Player::new(self.spawn_point));
        self.meshes.clear();
        let texture = self.atlas.as_ref().unwrap().texture.clone();
        for dx in -1..=1 {
            for dz in -1..=1 {
                let m = build_chunk_mesh(&self.world, dx, dz, &texture);
                self.meshes.insert((dx, dz), m);
                if let Some(c) = self.world.chunks.get_mut(&(dx, dz)) {
                    c.dirty = false;
                }
            }
        }
        self.first_person = true;
        self.screen = Screen::Playing;
        set_cursor_grab(true);
    }

    fn stream_chunks(&mut self) {
        let r = self.settings.render_distance;
        let player = match self.player.as_ref() {
            Some(p) => p,
            None => return,
        };
        let (pcx, pcz) = World::chunk_key(player.pos.x as i32, player.pos.z as i32);

        let mut generated = 0;
        for &(dx, dz, d) in &self.offsets {
            if d > (r as f32 + 1.0) {
                break;
            }
            let key = (pcx + dx, pcz + dz);
            if !self.world.chunks.contains_key(&key) {
                self.world.ensure_chunk(key.0, key.1);
                generated += 1;
                if generated >= 2 {
                    break;
                }
            }
        }

        let mut meshed = 0;
        for &(dx, dz, d) in &self.offsets {
            if d > r as f32 {
                break;
            }
            let key = (pcx + dx, pcz + dz);
            let dirty = self
                .world
                .chunks
                .get(&key)
                .map(|c| c.dirty)
                .unwrap_or(false);
            if dirty {
                let texture = self.atlas.as_ref().unwrap().texture.clone();
                let m = build_chunk_mesh(&self.world, key.0, key.1, &texture);
                self.meshes.insert(key, m);
                if let Some(c) = self.world.chunks.get_mut(&key) {
                    c.dirty = false;
                }
                meshed += 1;
                if meshed >= 2 {
                    break;
                }
            }
        }

        let keep = ((r + 2) * (r + 2)) as f32;
        self.meshes.retain(|(cx, cz), _| {
            let ddx = (cx - pcx) as f32;
            let ddz = (cz - pcz) as f32;
            ddx * ddx + ddz * ddz <= keep
        });
    }

    fn rebuild_meshes_near(&mut self, x: i32, _y: i32, z: i32) {
        let (cx, cz) = World::chunk_key(x, z);
        let texture = self.atlas.as_ref().unwrap().texture.clone();
        let lx = x.rem_euclid(CHUNK_SIZE);
        let lz = z.rem_euclid(CHUNK_SIZE);
        let mut keys = vec![(cx, cz)];
        if lx == 0 {
            keys.push((cx - 1, cz));
        }
        if lx == CHUNK_SIZE - 1 {
            keys.push((cx + 1, cz));
        }
        if lz == 0 {
            keys.push((cx, cz - 1));
        }
        if lz == CHUNK_SIZE - 1 {
            keys.push((cx, cz + 1));
        }
        for key in keys {
            if self.world.chunks.contains_key(&key) {
                let m = build_chunk_mesh(&self.world, key.0, key.1, &texture);
                self.meshes.insert(key, m);
                if let Some(c) = self.world.chunks.get_mut(&key) {
                    c.dirty = false;
                }
            }
        }
    }

    fn play(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            self.screen = Screen::Paused;
            set_cursor_grab(false);
            return;
        }
        if is_key_pressed(KeyCode::V) {
            self.first_person = !self.first_person;
        }

        let delta = mouse_delta_position();
        let player = self.player.as_mut().unwrap();
        player.apply_look(delta.x, delta.y, self.settings.sensitivity);

        let fwd = (is_key_down(KeyCode::W) as i32 - is_key_down(KeyCode::S) as i32) as f32;
        let strafe = (is_key_down(KeyCode::D) as i32 - is_key_down(KeyCode::A) as i32) as f32;
        let sprint = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        player.move_player(
            get_frame_time(),
            &self.world,
            vec2(fwd, strafe),
            sprint,
            is_key_down(KeyCode::Space),
        );
        if player.pos.y < -20.0 {
            player.pos = self.spawn_point;
            player.vel = vec3(0.0, 0.0, 0.0);
        }

        for (i, key) in [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
        ]
        .iter()
        .enumerate()
        {
            if is_key_pressed(*key) {
                self.selected = i;
            }
        }
        let wheel = mouse_wheel().1;
        if wheel > 0.0 {
            self.selected = (self.selected + HOTBAR_BLOCKS.len() - 1) % HOTBAR_BLOCKS.len();
        } else if wheel < 0.0 {
            self.selected = (self.selected + 1) % HOTBAR_BLOCKS.len();
        }

        let player = self.player.as_ref().unwrap();
        let hit = raycast(
            &self.world,
            player.eye_pos(),
            player.look_dir(),
            6.0,
        );
        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(h) = &hit {
                if h.block.1 > 0 {
                    self.world
                        .set_block(h.block.0, h.block.1, h.block.2, AIR);
                    self.rebuild_meshes_near(h.block.0, h.block.1, h.block.2);
                }
            }
        }
        if is_mouse_button_pressed(MouseButton::Right) {
            if let Some(h) = &hit {
                let (px, py, pz) = h.adjacent;
                let player = self.player.as_ref().unwrap();
                let overlaps = ((px + 1) as f32) > player.pos.x - 0.3
                    && ((px) as f32) < player.pos.x + 0.3
                    && ((pz + 1) as f32) > player.pos.z - 0.3
                    && ((pz) as f32) < player.pos.z + 0.3
                    && ((py + 1) as f32) > player.pos.y
                    && ((py) as f32) < player.pos.y + 1.8;
                if !overlaps {
                    let block = HOTBAR_BLOCKS[self.selected];
                    self.world.set_block(px, py, pz, block);
                    self.rebuild_meshes_near(px, py, pz);
                }
            }
        }

        self.stream_chunks();
        self.render(hit.as_ref());
    }

    fn render(&self, hit: Option<&raycast::RayHit>) {
        clear_background(SKY);
        let player = self.player.as_ref().unwrap();
        let cam = if self.first_person {
            first_person(player, self.settings.fov)
        } else {
            third_person(player, &self.world, self.settings.fov)
        };
        set_camera(&cam);

        for m in self.meshes.values() {
            draw_mesh(&m.opaque);
        }
        if !self.first_person {
            draw_character(player.pos, player.yaw, &self.skins[self.skin_index]);
        }
        for m in self.meshes.values() {
            if !m.water.indices.is_empty() {
                draw_mesh(&m.water);
            }
        }
        if let Some(h) = hit {
            draw_cube_wires(
                vec3(h.block.0 as f32 + 0.5, h.block.1 as f32 + 0.5, h.block.2 as f32 + 0.5),
                vec3(1.002, 1.002, 1.002),
                WHITE,
            );
        }

        set_default_camera();
        self.draw_hud();
    }

    fn draw_hud(&self) {
        let cx = screen_width() / 2.0;
        let cy = screen_height() / 2.0;
        draw_line(cx - 12.0, cy, cx + 12.0, cy, 2.0, WHITE);
        draw_line(cx, cy - 12.0, cx, cy + 12.0, 2.0, WHITE);

        let slot = 54.0;
        let total = HOTBAR_BLOCKS.len() as f32 * (slot + 6.0) - 6.0;
        let mut x = cx - total / 2.0;
        let y = screen_height() - slot - 20.0;
        for (i, b) in HOTBAR_BLOCKS.iter().enumerate() {
            let rect = Rect::new(x, y, slot, slot);
            let selected = i == self.selected;
            let bg = if selected {
                Color::from_rgba(240, 240, 255, 120)
            } else {
                Color::from_rgba(20, 20, 35, 140)
            };
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);
            draw_rectangle_lines(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                if selected { 3.0 } else { 1.5 },
                if selected { WHITE } else { Color::from_rgba(200, 200, 220, 120) },
            );
            let name = block_name(*b);
            let dims = measure_text(name, None, 16, 1.0);
            draw_text(
                name,
                x + (slot - dims.width) / 2.0,
                y + slot / 2.0 + 6.0,
                16.0,
                WHITE,
            );
            draw_text(&format!("{}", i + 1), x + 5.0, y + 18.0, 16.0, WHITE);
            x += slot + 6.0;
        }

        let player = self.player.as_ref().unwrap();
        let info = format!(
            "XYZ {:.1} {:.1} {:.1}   FPS {}   V camera   Esc menu",
            player.pos.x,
            player.pos.y,
            player.pos.z,
            get_fps()
        );
        draw_text(&info, 14.0, screen_height() - 14.0, 20.0, WHITE);
    }

    fn leave_to_menu(&mut self) {
        self.screen = Screen::Menu;
        set_cursor_grab(false);
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "RIFTWILD — The Sleeping Valley".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::new();
    loop {
        match app.screen {
            Screen::Menu => match main_menu() {
                MenuAction::Play => app.start_game(),
                MenuAction::Character => app.screen = Screen::Character,
                MenuAction::Settings => app.screen = Screen::Settings,
                MenuAction::More => app.screen = Screen::More,
                MenuAction::None | MenuAction::Back => {}
            },
            Screen::Character => {
                if let MenuAction::Back = menu::character_screen(&mut app.skins, &mut app.skin_index)
                {
                    app.leave_to_menu();
                }
            }
            Screen::Settings => {
                if let MenuAction::Back = menu::settings_screen(&mut app.settings) {
                    app.leave_to_menu();
                }
            }
            Screen::More => {
                if let MenuAction::Back = menu::more_screen() {
                    app.leave_to_menu();
                }
            }
            Screen::Playing => app.play(),
            Screen::Paused => {
                match pause_screen() {
                    PauseAction::Resume => {
                        app.screen = Screen::Playing;
                        set_cursor_grab(true);
                    }
                    PauseAction::Menu => app.leave_to_menu(),
                    PauseAction::Quit => std::process::exit(0),
                }
            }
        }
        next_frame().await
    }
}
