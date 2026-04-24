use crate::{config::Config, OverlayState};
use hyprland::{
    data::Clients,
    event_listener::EventListenerMutable as EventListener,
    shared::{HyprData, HyprDataActiveOptional},
};
use regex::Regex;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

pub async fn run_tracker(cfg: Config, state: Arc<Mutex<OverlayState>>, tx: mpsc::Sender<OverlayState>) {
    let mut compiled_rules = Vec::new();

    for rule in cfg.rules {
        let class_re = rule.class.as_deref().and_then(|s| Regex::new(s).ok());
        let title_re = rule.title.as_deref().and_then(|s| Regex::new(s).ok());
        compiled_rules.push((class_re, title_re));
    }

    let mut listener = EventListener::new();

    let check_and_update = {
        let state = state.clone();
        let tx = tx.clone();
        let compiled_rules = compiled_rules.clone();

        move || {
            let mut matched = false;
            if let Ok(active_win) = hyprland::data::Client::get_active() {
                if let Some(win) = active_win {
                    let win_class = win.class.clone();
                    let win_title = win.title.clone();

                    for (class_re, title_re) in &compiled_rules {
                        let class_match = class_re.as_ref().map_or(true, |re| re.is_match(&win_class));
                        let title_match = title_re.as_ref().map_or(true, |re| re.is_match(&win_title));

                        if class_match && title_match && (class_re.is_some() || title_re.is_some()) {
                            if win_class != "appblocker-overlay" {
                                let mut s = state.lock().unwrap();
                                s.visible = true;
                                s.x = win.at.0 as i32;
                                s.y = win.at.1 as i32;
                                s.width = win.size.0 as i32;
                                s.height = win.size.1 as i32;
                                s.target_address = Some(win.address.to_string());
                                let _ = tx.try_send(s.clone());
                                matched = true;
                                break;
                            }
                        }
                    }
                }
            }

            if !matched {
                let mut s = state.lock().unwrap();
                if s.visible {
                    s.visible = false;
                    s.target_address = None;
                    let _ = tx.try_send(s.clone());
                }
            }
        }
    };

    // Listen to focus changes
    let check_1 = check_and_update.clone();
    listener.add_active_window_change_handler(move |_, _| {
        check_1();
    });

    // Listen to window moves/resizes (to keep the overlay locked on)
    let check_2 = check_and_update.clone();
    listener.add_window_moved_handler(move |_, _| {
        check_2();
    });

    // Run initial check
    check_and_update();

    if let Err(e) = listener.start_listener() {
        eprintln!("Hyprland listener error: {}", e);
    }
}
