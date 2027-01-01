use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU32, Ordering};

pub struct SharedTransport {
    pub is_playing: AtomicBool,
    bpm_bits: AtomicU32,
    pub sample_pos: AtomicU64,
}

impl Default for SharedTransport {
    fn default() -> Self {
        Self {
            is_playing: AtomicBool::new(false),
            bpm_bits: AtomicU32::new(120.0_f32.to_bits()),
            sample_pos: AtomicU64::new(0),
        }
    }
}

impl SharedTransport {
    pub fn bpm(&self) -> f32 {
        f32::from_bits(self.bpm_bits.load(Ordering::Relaxed))
    }

    pub fn set_bpm(&self, bpm: f32) {
        self.bpm_bits.store(bpm.to_bits(), Ordering::Relaxed);
    }
}