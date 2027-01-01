use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    atomic::{Ordering},
    Arc,
};

pub mod transport;
use crate::transport::SharedTransport;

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
