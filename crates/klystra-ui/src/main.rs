use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui;
use klystra_engine::audio::AudioEngine;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Klystra DAW",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(KlystraApp::default()))
        }),
    )
}

struct KlystraApp {
    engine: AudioEngine,
    bpm_ui: f32,
}

impl Default for KlystraApp {
    fn default() -> Self {
        Self { 
            engine: AudioEngine::default(),
            bpm_ui: 120.0 }
    }
}

impl eframe::App for KlystraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("KLYSTRA");

                if ui.button("PLAY").clicked() {
                   self.engine.transport.is_playing.store(true, Ordering::Relaxed);
                }

                if ui.button("STOP").clicked() {
                   self.engine.transport.is_playing.store(false, Ordering::Relaxed);
                }

                let bpm_drag = egui::DragValue::new(&mut self.bpm_ui)
                    .range(20.0..=400.0)
                    .speed(0.1)
                    .fixed_decimals(2)
                    .suffix(" BPM");

                if ui.add(bpm_drag).changed() {
                    // TODO: update engine BPM
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let sample_pos  = self.engine.transport.sample_pos.load(Ordering::Relaxed);
            let label = ui.add(egui::Label::new(format!("Arrangement {sample_pos}")));
        });

        ctx.request_repaint();
    }
}
