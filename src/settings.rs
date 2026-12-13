pub struct Settings {
    pub sensitivity: f32,
    pub fov: f32,
    pub render_distance: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sensitivity: 1.0,
            fov: 80.0,
            render_distance: 4,
        }
    }
}
