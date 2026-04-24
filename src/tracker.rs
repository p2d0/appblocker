use crate::{config::Config, OverlayState};
use hyprland::{
    data::{Client, Monitors},
    event_listener::EventListener,
    shared::{HyprData, HyprDataActiveOptional},
};
use regex::Regex;
use std::sync::mpsc;

pub fn run_tracker(cfg: Config, tx: mpsc::Sender<OverlayState>) {
    let mut compiled_rules: Vec<(Option<Regex>, Option<Regex>, Option<String>, Option<String>)> =
        Vec::new();

    for rule in cfg.rules {
        let class_re = rule.class.as_deref().and_then(|s| {
            Regex::new(s)
                .map_err(|e| {
                    eprintln!("Failed to compile class regex '{}': {}", s, e);
                })
                .ok()
        });
        let title_re = rule.title.as_deref().and_then(|s| {
            Regex::new(s)
                .map_err(|e| {
                    eprintln!("Failed to compile title regex '{}': {}", s, e);
                })
                .ok()
        });
        compiled_rules.push((class_re, title_re, rule.start_time, rule.end_time));
    }

    let mut listener = EventListener::new();

    let check_and_update = {
        let tx = tx.clone();
        let compiled_rules = compiled_rules.clone();

        move || {
            let mut matched_win = None;

            if let Ok(active_win) = <Client as HyprDataActiveOptional>::get_active() {
                if let Some(active) = active_win {
                    let win_class = active.class.clone();
                    let win_title = active.title.clone();

                    let mut is_blocked = false;
                    let now = chrono::Local::now().time();

                    for (class_re, title_re, start_time, end_time) in &compiled_rules {
                        let class_match =
                            class_re.as_ref().map_or(true, |re| re.is_match(&win_class));
                        let title_match =
                            title_re.as_ref().map_or(true, |re| re.is_match(&win_title));

                        if class_match && title_match && (class_re.is_some() || title_re.is_some())
                        {
                            let in_allowed_range = if let (Some(start), Some(end)) =
                                (start_time.as_ref(), end_time.as_ref())
                            {
                                if let (Ok(s), Ok(e)) = (
                                    chrono::NaiveTime::parse_from_str(start, "%H:%M"),
                                    chrono::NaiveTime::parse_from_str(end, "%H:%M"),
                                ) {
                                    if s <= e {
                                        now >= s && now <= e
                                    } else {
                                        now >= s || now <= e
                                    }
                                } else {
                                    false
                                }
                            } else {
                                false
                            };

                            if !in_allowed_range && win_class != "appblocker-overlay" {
                                is_blocked = true;
                                break;
                            }
                        }
                    }

                    if is_blocked {
                        matched_win = Some(active);
                    }
                }
            }

            if let Some(win) = matched_win {
                let (m_x, m_y) = Monitors::get()
                    .ok()
                    .and_then(|ms| {
                        ms.iter()
                            .find(|m| m.id == win.monitor.unwrap_or(0))
                            .map(|m| (m.x, m.y))
                    })
                    .unwrap_or((0, 0));

                let _ = tx.send(OverlayState {
                    visible: true,
                    x: (win.at.0 as i32 - m_x as i32),
                    y: (win.at.1 as i32 - m_y as i32),
                    width: win.size.0 as i32,
                    height: win.size.1 as i32,
                    monitor: win.monitor.map(|m| m as i32).unwrap_or(0),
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
