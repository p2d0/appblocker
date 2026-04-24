use crate::{config::Config, OverlayState};
use hyprland::{data::Client, event_listener::EventListener, shared::HyprDataActiveOptional};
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
            let mut matched = false;
            if let Ok(active_win) = <Client as HyprDataActiveOptional>::get_active() {
                if let Some(win) = active_win {
                    let win_class = win.class.clone();
                    let win_title = win.title.clone();
                    println!(
                        "Focused window: class='{}', title='{}'",
                        win_class, win_title
                    );

                    for (class_re, title_re) in &compiled_rules {
                        let class_match =
                            class_re.as_ref().map_or(true, |re| re.is_match(&win_class));
                        let title_match =
                            title_re.as_ref().map_or(true, |re| re.is_match(&win_title));

                        if class_match && title_match && (class_re.is_some() || title_re.is_some())
                        {
                            if win_class != "appblocker-overlay" {
                                println!("MATCHED! Displaying overlay");
                                let _ = tx.send(OverlayState {
                                    visible: true,
                                    x: win.at.0 as i32,
                                    y: win.at.1 as i32,
                                    width: win.size.0 as i32,
                                    height: win.size.1 as i32,
                                    target_address: Some(win.address.to_string()),
                                });
                                matched = true;
                                break;
                            }
                        }
                    }
                }
            }

            if !matched {
                let _ = tx.send(OverlayState::default());
            }
        }
    };

    let check_1 = check_and_update.clone();
    listener.add_active_window_changed_handler(move |_| {
        check_1();
    });

    let check_2 = check_and_update.clone();
    listener.add_window_moved_handler(move |_| {
        check_2();
    });

    check_and_update();

    if let Err(e) = listener.start_listener() {
        eprintln!("Hyprland listener error: {}", e);
    }
}
