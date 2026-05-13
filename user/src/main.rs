use eframe::egui;
use std::sync::Mutex;

static TEXT: Mutex<String> = Mutex::new(String::new());

fn main() {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native("My egui App", native_options, Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc))))).unwrap();
}

#[derive(Default)]
struct MyEguiApp {}

impl MyEguiApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_global_style.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
        Self::default()
    }
}

impl eframe::App for MyEguiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    let mut visuals = ui.visuals().clone();
        
    visuals.dark_mode = false;

    ui.set_visuals(visuals);


        egui::Area::new("area".into())
            .fixed_pos(egui::pos2(0.0, 0.0))
            .show(ui, |ui|{
                let mut text = TEXT.lock().unwrap();
                let mut visuals = ui.visuals().clone();
                
                visuals.dark_mode = false;

                ui.set_visuals(visuals);

                ui.text_edit_multiline(&mut *text);
            });
    }
}
