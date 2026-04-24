use crate::{config::Config, OverlayState};
use hyprland::{
    data::{Client, Clients},
    event_listener::EventListener,
    shared::{HyprData, HyprDataActiveOptional},
};
use regex::Regex;
use std::sync::mpsc;

pub fn run_tracker(cfg: Config, tx: mpsc::Sender<OverlayState>) {
    let mut compiled_rules = Vec::new();

    for rule in cfg.rules {
        let class_re = rule.class.as_deref().and_then(|s| Regex::new(s).ok());
        let title_re = rule.title.as_deref().and_then(|s| Regex::new(s).ok());
        compiled_rules.push((class_re, title_re));
    }

    let mut listener = EventListener::new();

    let check_and_update = {
        let tx = tx.clone();
        let compiled_rules = compiled_rules.clone();

        move || {
            let mut matched_win = None;

            if let Ok(clients) = Clients::get() {
                let active_win = <Client as HyprDataActiveOptional>::get_active()
                    .ok()
                    .flatten();
                let active_addr = active_win.as_ref().map(|c| c.address.to_string());

                let mut candidates = Vec::new();
                for win in clients {
                    let win_class = win.class.clone();
                    let win_title = win.title.clone();

                    for (class_re, title_re) in &compiled_rules {
                        let class_match =
                            class_re.as_ref().map_or(true, |re| re.is_match(&win_class));
                        let title_match =
                            title_re.as_ref().map_or(true, |re| re.is_match(&win_title));

                        if class_match && title_match && (class_re.is_some() || title_re.is_some())
                        {
                            if win_class != "appblocker-overlay" {
                                candidates.push(win);
                                break;
                            }
                        }
                    }
                }

                // Prioritize the active window if it's a candidate
                if let Some(addr) = active_addr {
                    if let Some(idx) = candidates
                        .iter()
                        .position(|c| c.address.to_string() == addr)
                    {
                        matched_win = Some(candidates.remove(idx));
                    }
                }

                // Otherwise just pick the first candidate
                if matched_win.is_none() && !candidates.is_empty() {
                    matched_win = Some(candidates.remove(0));
                }
            }

            if let Some(win) = matched_win {
                let _ = tx.send(OverlayState {
                    visible: true,
                    x: win.at.0 as i32,
                    y: win.at.1 as i32,
                    width: win.size.0 as i32,
                    height: win.size.1 as i32,
                    target_address: Some(win.address.to_string()),
                });
            } else {
                let _ = tx.send(OverlayState::default());
            }
        }
    };

    let c = check_and_update.clone();
    listener.add_active_window_changed_handler(move |_| c());

    let c = check_and_update.clone();
    listener.add_window_moved_handler(move |_| c());

    let c = check_and_update.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(100));
        c();
    });

    let c = check_and_update.clone();
    listener.add_window_opened_handler(move |_| c());

    let c = check_and_update.clone();
    listener.add_window_closed_handler(move |_| c());

    let c = check_and_update.clone();
    listener.add_workspace_changed_handler(move |_| c());

    let c = check_and_update.clone();
    listener.add_fullscreen_state_changed_handler(move |_| c());

    check_and_update();

    if let Err(e) = listener.start_listener() {
        eprintln!("Hyprland listener error: {}", e);
    }
}
