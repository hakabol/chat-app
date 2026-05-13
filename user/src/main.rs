use eframe::egui;
use std::sync::Mutex;
use std::time::Duration;

<<<<<<< Updated upstream
=======
use std::process::Command;

use axum::{routing::{get, post}, Router};

>>>>>>> Stashed changes
static TEXT: Mutex<String> = Mutex::new(String::new());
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
        let mut text = "".to_string();
        let mut perm = false;
        let mut msg = "".to_string();

    tokio::spawn(async {
        network(&mut text, &mut perm, &mut msg).await;
    });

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
                let mut visuals = ui.visuals().clone();

                let roundness: u8 = 100;
                
                visuals.text_edit_bg_color = Some(egui::Color32::from_rgb(50, 50, 50));
                visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(roundness);
                visuals.widgets.active.corner_radius = egui::CornerRadius::same(roundness);
                visuals.widgets.hovered.corner_radius= egui::CornerRadius::same(roundness);

                ui.set_visuals(visuals);

                let inp = egui::TextEdit::multiline(&mut text)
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
                        perm = true;
                    };
            });
    }
}

<<<<<<< Updated upstream
async fn network(){
    loop{
        {
        let message = TEXT.lock().unwrap();
        let mut perm = PRESSED.lock().unwrap();
        if *perm{
            *perm = false;
            println!("{}", *message);
        }
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
=======
async fn network(text: &mut String, perm: &mut bool, msg: &mut String){
    tokio::spawn(async {
        loop{
                {
                    let message = TEXT.lock().unwrap();
                    let mut perm = PRESSED.lock().unwrap();
                    let mut msg = MSG.lock().unwrap();
                    if *perm{
                        *perm = false;
                        println!("{}", *message);
                        *msg = message.clone();

                        let output = Command::new("curl")
                            .args([
                                "-X", "POST",
                                "https://0.0.0.0:3000",
                                "-d", &{
                                    let msg = MSG.lock().unwrap();
                                    msg.clone()
                                    }
                                ])
                            .output()
                            .unwrap();

                        println!("{:?}", output);


                    }
                }
                tokio::time::sleep(Duration::from_millis(10)).await;

            }     
    });
    /*
    let app = Router::new().route("/", get(|| async { 
        let msg = MSG.lock().unwrap();
        msg.clone()
    }));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
    */

    Command::new("curl")
        .args([
            "-X", "POST",
            "https://0.0.0.0:3000",
            "-d", &{
                let msg = MSG.lock().unwrap();
                msg.clone()
            }
        ]);

>>>>>>> Stashed changes
}
