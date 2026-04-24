use gtk::glib;
use gtk::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;

mod config;
mod tracker;

#[derive(Clone, Default, Debug)]
pub struct OverlayState {
    pub visible: bool,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub monitor: i32,
    pub target_address: Option<String>,
}

fn main() {
    let _ = config::setup_hyprland_rules();
    let cfg = config::load_config().unwrap_or_default();

    let (tx, rx) = mpsc::channel::<OverlayState>();

    thread::spawn(move || {
        tracker::run_tracker(cfg, tx);
    });

    let app = gtk::Application::new(Some("com.appblocker.overlay"), Default::default());
    let rx_rc = Rc::new(RefCell::new(Some(rx)));

    app.connect_activate(move |app| {
        let window = gtk::ApplicationWindow::new(app);

        window.init_layer_shell();
        window.set_layer(Layer::Overlay);

        window.set_anchor(Edge::Left, true);
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Right, false);
        window.set_anchor(Edge::Bottom, false);

        window.set_exclusive_zone(-1);
        window.set_keyboard_mode(KeyboardMode::None);

        let drawing_area = gtk::DrawingArea::new();
        drawing_area.set_draw_func(|_, cr, w, h| {
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.86);
            cr.rectangle(0.0, 0.0, w as f64, h as f64);
            let _ = cr.fill();

            cr.set_source_rgba(1.0, 0.0, 0.0, 1.0);
            cr.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
            cr.set_font_size(48.0);
            let text = "APP BLOCKED";
            if let Ok(extents) = cr.text_extents(text) {
                let x = (w as f64 - extents.width()) / 2.0 - extents.x_bearing();
                let y = (h as f64 - extents.height()) / 2.0 - extents.y_bearing();
                cr.move_to(x, y);
                let _ = cr.show_text(text);
            }
        });

        window.set_child(Some(&drawing_area));
        window.set_visible(false);

        if let Some(rx) = rx_rc.borrow_mut().take() {
            glib::timeout_add_local(std::time::Duration::from_millis(16), move || {
                let mut last = None;
                while let Ok(state) = rx.try_recv() {
                    last = Some(state);
                }

                if let Some(state) = last {
                    if state.visible {
                        let display = gtk::gdk::Display::default().expect("Could not get display");
                        let monitors = display.monitors();
                        if let Some(monitor) = monitors.item(state.monitor as u32) {
                            let monitor = monitor.downcast::<gtk::gdk::Monitor>().unwrap();
                            window.set_monitor(&monitor);
                        }

                        window.set_anchor(Edge::Left, true);
                        window.set_anchor(Edge::Top, true);
                        window.set_anchor(Edge::Right, true);
                        window.set_anchor(Edge::Bottom, true);

                        window.set_margin(Edge::Left, 0);
                        window.set_margin(Edge::Top, 0);
                        window.set_margin(Edge::Right, 0);
                        window.set_margin(Edge::Bottom, 0);

                        window.set_visible(true);
                    } else {
                        window.set_visible(false);
                    }
                    drawing_area.queue_draw();
                }
                glib::ControlFlow::Continue
            });
        }
    });

    app.run();
}
