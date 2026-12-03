//! A minimal eframe window that counts the frames it has drawn.
//! If the number keeps going up on a monitor, drawing works there.
#![windows_subsystem = "windows"]

use eframe::egui;

fn main() -> eframe::Result {
    let wgpu = std::env::args().any(|a| a == "--wgpu");
    let renderer = if wgpu { eframe::Renderer::Wgpu } else { eframe::Renderer::Glow };
    let name = if wgpu { "gltest (wgpu / Direct3D)" } else { "gltest (OpenGL, same as Spotifast)" };
    let options = eframe::NativeOptions {
        renderer,
        viewport: egui::ViewportBuilder::default().with_inner_size([480.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native(name, options, Box::new(|_| Ok(Box::new(Counter { frames: 0, name }))))
}

struct Counter {
    frames: u64,
    name: &'static str,
}

impl eframe::App for Counter {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frames += 1;
        ui.heading(self.name);
        ui.label(egui::RichText::new(format!("{}", self.frames)).size(64.0));
        ui.label("If this number keeps counting up, drawing works on this monitor.");
        ui.ctx().request_repaint();
    }
}
