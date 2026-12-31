use eframe::egui;
use klystra_engine::EngineState;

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

#[derive(Default)]
struct KlystraApp {
    engine: EngineState,
}

impl eframe::App for KlystraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Top Transport Bar
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("KLYSTRA");

                if ui.button("PLAY").clicked() {
                    self.engine.is_playing = true;
                }

                if ui.button("STOP").clicked() {
                    self.engine.is_playing = false;
                };

                ui.add(
                    egui::DragValue::new(&mut self.engine.bpm)
                        .range(20..=400)
                        .speed(0.1)
                        .fixed_decimals(2)
                        .suffix(" BPM"),
                );
            })
        });

        // Main Arrangement / Timeline Workspace
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.engine.is_playing {
                ui.label(format!("Track is playing at {:.2} BPM", self.engine.bpm));
            } else {
                ui.label("Track stopped");
            }
        });
    }
}
