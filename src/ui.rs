use macroquad::prelude::*;

pub const fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::from_rgba((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, 255)
}

pub struct Button {
    pub rect: Rect,
    pub label: String,
}

impl Button {
    pub fn new(label: &str, cx: f32, cy: f32, w: f32, h: f32) -> Self {
        Self {
            rect: Rect::new(cx - w / 2.0, cy - h / 2.0, w, h),
            label: label.to_string(),
        }
    }

    pub fn hovered(&self) -> bool {
        let (mx, my) = mouse_position();
        self.rect.contains(vec2(mx, my))
    }

    pub fn clicked(&self) -> bool {
        self.hovered() && is_mouse_button_pressed(MouseButton::Left)
    }

    pub fn draw(&self) {
        let hovered = self.hovered();
        let bg = if hovered {
            Color::from_rgba(120, 90, 200, 230)
        } else {
            Color::from_rgba(45, 45, 70, 220)
        };
        draw_rectangle(self.rect.x, self.rect.y, self.rect.w, self.rect.h, bg);
        draw_rectangle_lines(self.rect.x, self.rect.y, self.rect.w, self.rect.h, 2.0, Color::from_rgba(150, 120, 220, 255));
        let dims = measure_text(&self.label, None, 30, 1.0);
        draw_text(
            &self.label,
            self.rect.x + (self.rect.w - dims.width) / 2.0,
            self.rect.y + self.rect.h / 2.0 + dims.height / 2.0,
            30.0,
            WHITE,
        );
    }
}

pub struct Slider {
    pub rect: Rect,
    pub label: String,
    pub lo: f32,
    pub hi: f32,
    pub value: f32,
    pub format: fn(f32) -> String,
}

impl Slider {
    pub fn new(
        label: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        lo: f32,
        hi: f32,
        value: f32,
        format: fn(f32) -> String,
    ) -> Self {
        Self {
            rect: Rect::new(x, y, w, h),
            label: label.to_string(),
            lo,
            hi,
            value,
            format,
        }
    }

    pub fn update(&mut self) {
        if is_mouse_button_down(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let track = Rect::new(self.rect.x, self.rect.y, self.rect.w, self.rect.h + 20.0);
            if track.contains(vec2(mx, my)) && self.rect.w > 0.0 {
                self.value = ((mx - self.rect.x) / self.rect.w).clamp(0.0, 1.0);
            }
        }
    }

    pub fn actual(&self) -> f32 {
        self.lo + self.value * (self.hi - self.lo)
    }

    pub fn draw(&self) {
        draw_text(&self.label, self.rect.x, self.rect.y - 8.0, 24.0, WHITE);
        let text = (self.format)(self.actual());
        let dims = measure_text(&text, None, 24, 1.0);
        draw_text(&text, self.rect.x + self.rect.w - dims.width, self.rect.y - 8.0, 24.0, WHITE);

        let track_y = self.rect.y + self.rect.h / 2.0;
        draw_rectangle(self.rect.x, track_y - 3.0, self.rect.w, 6.0, Color::from_rgba(70, 70, 100, 255));
        let fill_w = self.rect.w * self.value;
        draw_rectangle(self.rect.x, track_y - 3.0, fill_w, 6.0, Color::from_rgba(140, 100, 220, 255));
        draw_circle(self.rect.x + fill_w, track_y, 9.0, WHITE);
    }
}
