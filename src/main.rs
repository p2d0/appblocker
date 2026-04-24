use eframe::egui;
use hyprland::dispatch::{Dispatch, DispatchType, WindowIdentifier, Position};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

mod config;
mod tracker;

#[derive(Clone, Default, Debug)]
pub struct OverlayState {
    pub visible: bool,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub target_address: Option<String>,
}

struct AppBlockerOverlay {
    state: Arc<Mutex<OverlayState>>,
    _rx: mpsc::Receiver<OverlayState>,
}

impl AppBlockerOverlay {
    fn new(state: Arc<Mutex<OverlayState>>, rx: mpsc::Receiver<OverlayState>) -> Self {
        Self { state, _rx: rx }
    }
}

impl eframe::App for AppBlockerOverlay {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let state = self.state.lock().unwrap().clone();

        if state.visible {
            // Apply coordinates via hyprland dispatch so it snaps instantly
            let _ = Dispatch::call(DispatchType::MoveWindowPixel(
                Position::Exact(state.x as i16, state.y as i16),
                WindowIdentifier::ClassRegularExpression("appblocker-overlay"),
            ));
            let _ = Dispatch::call(DispatchType::ResizeWindowPixel(
                Position::Exact(state.width as i16, state.height as i16),
                WindowIdentifier::ClassRegularExpression("appblocker-overlay"),
            ));

            egui::CentralPanel::default()
                .frame(
                    egui::Frame::default()
                        .fill(egui::Color32::from_rgba_unmultiplied(0, 0, 0, 200)) // 80% opacity dark overlay
                        .inner_margin(egui::Margin::same(0)),
                )
                .show(ctx, |ui| {
                    ui.centered_and_justified(|ui| {
                        ui.heading(
                            egui::RichText::new("APP BLOCKED")
                                .color(egui::Color32::RED)
                                .size(48.0)
                                .strong(),
                        );
                    });
                });
            
            // Wake up UI to render
            ctx.request_repaint();
        } else {
            // Hide the window offscreen when not active
            let _ = Dispatch::call(DispatchType::MoveWindowPixel(
                Position::Exact(-9999, -9999),
                WindowIdentifier::ClassRegularExpression("appblocker-overlay"),
            ));
            
            egui::CentralPanel::default()
                .frame(egui::Frame::default().fill(egui::Color32::TRANSPARENT))
                .show(ctx, |_| {});
                
            ctx.request_repaint_after(std::time::Duration::from_millis(100)); // poll slowly when hidden
        }
    }
    
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0] // completely transparent window background
    }
}

#[tokio::main]
async fn main() -> Result<(), eframe::Error> {
    let _ = config::setup_hyprland_rules();
    let cfg = config::load_config().unwrap_or_default();

    println!("AppBlocker loaded {} rules.", cfg.rules.len());
    println!("Please ensure 'source = ~/.config/hypr/conf.d/appblocker-windowrules.conf' is in your hyprland.conf");

    let state = Arc::new(Mutex::new(OverlayState::default()));
    let (tx, rx) = mpsc::channel(32);

    // Spawn the Hyprland IPC listener thread
    let tracker_state = state.clone();
    tokio::spawn(async move {
        tracker::run_tracker(cfg, tracker_state, tx).await;
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("appblocker-overlay")
            .with_title("AppBlocker Overlay")
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_mouse_passthrough(false),
        ..Default::default()
    };

    eframe::run_native(
        "appblocker-overlay",
        options,
        Box::new(|_cc| Ok(Box::new(AppBlockerOverlay::new(state, rx)))),
    )
}
