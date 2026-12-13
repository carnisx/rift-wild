use macroquad::prelude::*;

use crate::character::{Skin, PALETTE};
use crate::settings::Settings;
use crate::ui::{rgb, Button, Slider};

#[derive(Clone, Copy, PartialEq)]
pub enum MenuAction {
    None,
    Play,
    Character,
    Settings,
    More,
    Back,
}

pub fn draw_background() {
    clear_background(Color::from_rgba(12, 10, 24, 255));
    let t = get_time() as f32;
    for i in 0..6 {
        let x = screen_width() * (0.08 + 0.16 * i as f32)
            + (t * 12.0 + i as f32 * 40.0).sin() * 30.0;
        draw_rectangle(
            x,
            0.0,
            50.0 + i as f32 * 14.0,
            screen_height(),
            Color::from_rgba(64, 32, 120, 14),
        );
    }
}

fn draw_title() {
    let title = "RIFTWILD";
    let dims = measure_text(title, None, 110, 1.0);
    let x = screen_width() / 2.0 - dims.width / 2.0;
    draw_text(title, x + 4.0, 184.0, 110.0, Color::from_rgba(90, 50, 170, 255));
    draw_text(title, x, 180.0, 110.0, rgb(0.93, 0.91, 0.99));
    let sub = "THE SLEEPING VALLEY";
    let dims = measure_text(sub, None, 32, 1.0);
    draw_text(
        sub,
        screen_width() / 2.0 - dims.width / 2.0,
        228.0,
        32.0,
        rgb(0.65, 0.6, 0.85),
    );
}

pub fn main_menu() -> MenuAction {
    draw_background();
    draw_title();
    let cx = screen_width() / 2.0;
    let y = screen_height() * 0.42;
    let play = Button::new("PLAY", cx, y, 340.0, 60.0);
    let character = Button::new("CHARACTER", cx, y + 84.0, 340.0, 60.0);
    let settings = Button::new("SETTINGS", cx, y + 168.0, 340.0, 60.0);
    let more = Button::new("MORE", cx, y + 252.0, 340.0, 60.0);
    play.draw();
    character.draw();
    settings.draw();
    more.draw();
    let footer = "RIFTWILD · EARLY DEVELOPMENT";
    let dims = measure_text(footer, None, 20, 1.0);
    draw_text(
        footer,
        screen_width() / 2.0 - dims.width / 2.0,
        screen_height() - 24.0,
        20.0,
        Color::from_rgba(150, 140, 180, 180),
    );

    if play.clicked() {
        return MenuAction::Play;
    }
    if character.clicked() {
        return MenuAction::Character;
    }
    if settings.clicked() {
        return MenuAction::Settings;
    }
    if more.clicked() {
        return MenuAction::More;
    }
    MenuAction::None
}

fn swatch_row(label: &str, x: f32, y: f32, current: Color) -> Option<Color> {
    draw_text(label, x, y + 24.0, 26.0, WHITE);
    let mut picked = None;
    for (i, c) in PALETTE.iter().enumerate() {
        let rect = Rect::new(x + 150.0 + i as f32 * 40.0, y, 32.0, 32.0);
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, *c);
        let selected = (c.r - current.r).abs() < 0.01
            && (c.g - current.g).abs() < 0.01
            && (c.b - current.b).abs() < 0.01;
        if selected {
            draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 3.0, WHITE);
        } else {
            draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, Color::from_rgba(0, 0, 0, 120));
        }
        let (mx, my) = mouse_position();
        if is_mouse_button_pressed(MouseButton::Left) && rect.contains(vec2(mx, my)) {
            picked = Some(*c);
        }
    }
    picked
}

pub fn character_screen(skins: &mut Vec<Skin>, selected: &mut usize) -> MenuAction {
    draw_background();
    let cx = screen_width() / 2.0;
    let title = "CHARACTER";
    let dims = measure_text(title, None, 60, 1.0);
    draw_text(title, cx - dims.width / 2.0, 110.0, 60.0, WHITE);

    let skin_y = 220.0;
    let left = Button::new("<", cx - 300.0, skin_y + 60.0, 60.0, 60.0);
    let right = Button::new(">", cx + 300.0, skin_y + 60.0, 60.0, 60.0);
    left.draw();
    right.draw();
    let name = skins[*selected].name;
    let dims = measure_text(name, None, 40, 1.0);
    draw_text(name, cx - dims.width / 2.0, skin_y + 40.0, 40.0, WHITE);
    let dims = measure_text("Default skin", None, 22, 1.0);
    draw_text(
        "Default skin",
        cx - dims.width / 2.0,
        skin_y + 130.0,
        22.0,
        rgb(0.65, 0.6, 0.85),
    );
    if left.clicked() {
        *selected = (*selected + skins.len() - 1) % skins.len();
    }
    if right.clicked() {
        *selected = (*selected + 1) % skins.len();
    }

    let skin = &mut skins[*selected];
    let row_x = cx - 330.0;
    if let Some(c) = swatch_row("Shirt", row_x, 440.0, skin.shirt) {
        skin.shirt = c;
    }
    if let Some(c) = swatch_row("Pants", row_x, 500.0, skin.pants) {
        skin.pants = c;
    }
    if let Some(c) = swatch_row("Hair", row_x, 560.0, skin.hair) {
        skin.hair = c;
    }
    if let Some(c) = swatch_row("Skin", row_x, 620.0, skin.tone) {
        skin.tone = c;
    }

    let back = Button::new("BACK", cx, screen_height() - 70.0, 240.0, 54.0);
    back.draw();
    if back.clicked() || is_key_pressed(KeyCode::Escape) {
        return MenuAction::Back;
    }
    MenuAction::None
}

fn fmt_f32(v: f32) -> String {
    format!("{:.2}", v)
}

fn fmt_int(v: f32) -> String {
    format!("{}", v.round() as i32)
}

pub fn settings_screen(settings: &mut Settings) -> MenuAction {
    draw_background();
    let cx = screen_width() / 2.0;
    let title = "SETTINGS";
    let dims = measure_text(title, None, 60, 1.0);
    draw_text(title, cx - dims.width / 2.0, 110.0, 60.0, WHITE);

    let x = cx - 340.0;
    let w = 680.0;
    let mut sens = Slider::new(
        "Mouse sensitivity",
        x,
        220.0,
        w,
        30.0,
        0.2,
        3.0,
        (settings.sensitivity - 0.2) / 2.8,
        fmt_f32,
    );
    let mut fov = Slider::new(
        "Field of view",
        x,
        320.0,
        w,
        30.0,
        60.0,
        110.0,
        (settings.fov - 60.0) / 50.0,
        fmt_f32,
    );
    let mut dist = Slider::new(
        "Render distance (chunks)",
        x,
        420.0,
        w,
        30.0,
        2.0,
        8.0,
        (settings.render_distance as f32 - 2.0) / 6.0,
        fmt_int,
    );
    sens.update();
    fov.update();
    dist.update();
    sens.draw();
    fov.draw();
    dist.draw();
    settings.sensitivity = sens.actual();
    settings.fov = fov.actual();
    settings.render_distance = dist.actual().round() as i32;

    let note = "Graphics quality, shadows and audio settings arrive in a later phase.";
    let dims = measure_text(note, None, 20, 1.0);
    draw_text(
        note,
        cx - dims.width / 2.0,
        520.0,
        20.0,
        rgb(0.6, 0.55, 0.75),
    );

    let back = Button::new("BACK", cx, screen_height() - 70.0, 240.0, 54.0);
    back.draw();
    if back.clicked() || is_key_pressed(KeyCode::Escape) {
        return MenuAction::Back;
    }
    MenuAction::None
}

pub fn more_screen() -> MenuAction {
    draw_background();
    let cx = screen_width() / 2.0;
    let title = "MORE";
    let dims = measure_text(title, None, 60, 1.0);
    draw_text(title, cx - dims.width / 2.0, 110.0, 60.0, WHITE);

    let lines = [
        "RIFTWILD — The Sleeping Valley",
        "",
        "A 3D open-world sandbox adventure about exploration,",
        "creativity, survival and mysterious dimensions.",
        "",
        "Current build: 3D foundation",
        "- Procedural voxel terrain",
        "- First and third person camera (press V in game)",
        "- Mining and building",
        "",
        "Planned: crafting, survival, biomes, structures,",
        "caves, world saving, dimensions and creatures.",
    ];
    for (i, line) in lines.iter().enumerate() {
        let dims = measure_text(line, None, 26, 1.0);
        draw_text(line, cx - dims.width / 2.0, 190.0 + i as f32 * 36.0, 26.0, WHITE);
    }

    let back = Button::new("BACK", cx, screen_height() - 70.0, 240.0, 54.0);
    back.draw();
    if back.clicked() || is_key_pressed(KeyCode::Escape) {
        return MenuAction::Back;
    }
    MenuAction::None
}

pub enum PauseAction {
    Resume,
    Menu,
    Quit,
}

pub fn pause_screen() -> PauseAction {
    let overlay = Color::from_rgba(8, 6, 18, 200);
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), overlay);
    let cx = screen_width() / 2.0;
    let title = "PAUSED";
    let dims = measure_text(title, None, 70, 1.0);
    draw_text(title, cx - dims.width / 2.0, 200.0, 70.0, WHITE);

    let resume = Button::new("RESUME", cx, 320.0, 320.0, 58.0);
    let menu = Button::new("MAIN MENU", cx, 400.0, 320.0, 58.0);
    let quit = Button::new("QUIT", cx, 480.0, 320.0, 58.0);
    resume.draw();
    menu.draw();
    quit.draw();

    if resume.clicked() || is_key_pressed(KeyCode::Escape) {
        return PauseAction::Resume;
    }
    if menu.clicked() {
        return PauseAction::Menu;
    }
    if quit.clicked() {
        return PauseAction::Quit;
    }
    PauseAction::Resume
}
