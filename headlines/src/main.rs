use eframe::{App, CreationContext, NativeOptions, egui::CentralPanel, run_native};

#[derive(Default)]
struct Headlines {}

impl Headlines {
    fn new(_cc: &CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl App for Headlines {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        CentralPanel::default().show(ctx, |ui| {
            ui.label("article text 123");
        });
    }
}

fn main() {
    let win_option = NativeOptions {
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let _ = run_native(
        "Headlines",
        win_option,
        Box::new(|cc| Box::new(Headlines::new(cc))),
    );
}
