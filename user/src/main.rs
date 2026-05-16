use eframe::egui;
use std::sync::Mutex;
use std::time::Duration;

use serde_json;

use std::process::Command;

static TEXT: Mutex<String> = Mutex::new(String::new());
//static MSG: Mutex<String> = Mutex::new(String::new());
static PRESSED: Mutex<bool> = Mutex::new(false);
static CHATS: Mutex<Vec<String>> = Mutex::new(vec![]);

#[tokio::main]
async fn main() {
    {
    let mut chats = CHATS.lock().unwrap();
    *chats = vec!["idk".to_string(), "idk".to_string()];
    }
    tokio::spawn(async {
        network().await;
    });
    tokio::spawn(async {
        update().await
    });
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
        egui::Area::new("messages".into())
            .show(ui, |ui| {
                let messages = CHATS.lock().unwrap();
                for message in &*messages{
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgb(50, 50, 50))
                        .show(ui, |ui| {
                            ui.label(message)
                        });
                };
            });
        egui::Area::new("area".into())
            .fixed_pos(egui::pos2(150.0, 950.0))
            .show(ui, |ui|{
                let mut text = TEXT.lock().unwrap();
                let mut visuals = ui.visuals().clone();

                let roundness: u8 = 100;
                
                visuals.text_edit_bg_color = Some(egui::Color32::from_rgb(50, 50, 50));
                visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(roundness);
                visuals.widgets.active.corner_radius = egui::CornerRadius::same(roundness);
                visuals.widgets.hovered.corner_radius= egui::CornerRadius::same(roundness);

                ui.set_visuals(visuals);

                let inp = egui::TextEdit::multiline(&mut *text)
                    .desired_width(1500.0)
                    .margin(egui::Margin::symmetric(30, 30))
                    .desired_rows(1)    
                    .font(egui::TextStyle::Heading);

                inp.show(ui);
            });
        egui::Area::new("button".into())
            .fixed_pos(egui::pos2(800.0, 950.0))
            .show(ui, |ui| {
                if ui
                    .add_sized([80.0, 80.0], egui::Button::new("idk"))
                    .clicked() {
                        println!("hello clicky click");
                        let mut press = PRESSED.lock().unwrap();
                        *press = true;
                    };
            });
    }
}

async fn network(){
    tokio::spawn(async {
        loop{
                {
                    let message = {
                        let text = TEXT.lock().unwrap();
                        text.clone()
                    };
                    let perm = {
                        let perm = PRESSED.lock().unwrap();
                        perm.clone()
                    };
                    if perm{
                        println!("{}", message);
                        let msg = message.clone();
                        {
                            let mut perm = PRESSED.lock().unwrap();
                            *perm = false;
                        }
                        Command::new("curl")
                            .args([
                                "-X", "POST",
                                "http://0.0.0.0:3000/upload",
                                "-d", &format!("{}", msg)
                            ])
                            .status()
                            .unwrap();
                    }
                }
                tokio::time::sleep(Duration::from_millis(10)).await;

            }     
    });
}

async fn update(){
    loop {
        let output = Command::new("curl")
            .args([
                "http://0.0.0.0:3000/get"
            ])
            .output()
            .unwrap();

        let text = String::from_utf8(output.stdout).unwrap();

        let arr: Vec<String> = serde_json::from_str(&text).unwrap();

        {
            let mut chats = CHATS.lock().unwrap();
            *chats = arr;
        }
        //println!("{:?}", arr);

        tokio::time::sleep(Duration::from_millis(1000)).await;
    }
}
