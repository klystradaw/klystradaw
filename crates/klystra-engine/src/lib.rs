pub struct EngineState {
    pub is_playing: bool,
    pub bpm: f32,
}

impl Default for EngineState {
    fn default() -> Self {
        Self {
            is_playing: false,
            bpm: 120.0,
        }
    }
}
