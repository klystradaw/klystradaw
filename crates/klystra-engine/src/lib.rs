use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
    Arc,
};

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

pub struct AudioEngine {
    pub transport: Arc<SharedTransport>,
    _stream: cpal::Stream,
}

impl Default for AudioEngine {
    fn default() -> Self {
        let transport = Arc::new(SharedTransport::default());
        let _stream = Self::start_stream(Arc::clone(&transport));
        Self { transport, _stream }
    }
}

impl AudioEngine {
    fn start_stream(transport: Arc<SharedTransport>) -> cpal::Stream {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .expect("no output device detexted");
        let config = device.default_output_config().unwrap();
        let sample_rate = config.sample_rate() as f32;
        let channels = config.channels() as usize;

        let stream = device
            .build_output_stream(
                config.into(),
                move |data: &mut [f32], _| {
                    let is_playing = transport.is_playing.load(Ordering::Relaxed);

                    for frame in data.chunks_mut(channels) {
                        let sample = if is_playing {
                            let pos = transport.sample_pos.fetch_add(1, Ordering::Relaxed);
                            let t = pos as f32 / sample_rate;
                            let angle = t * 440.0 * std::f32::consts::TAU;
                            angle.sin() * 0.2
                        } else {
                            0.0
                        };

                        for out in frame.iter_mut() {
                            *out = sample;
                        }
                    }
                },
                |err| eprintln!("Stream error"),
                None,
            )
            .unwrap();

        stream.play().unwrap();
        stream
    }
}
