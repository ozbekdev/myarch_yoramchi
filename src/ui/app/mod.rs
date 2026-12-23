mod handlers;
mod home_window;
mod reboot_dialog;
mod section_window;
mod state;
mod sudo_dialog;

use crate::config::storage::load_config;
use crate::core::autostart;
use crate::core::mirrors::{load_countries, MirrorProtocol, MirrorSort};
use crate::core::packages::query_installed_recommended;
use crate::core::updates::{check_updates_async, send_desktop_notification};
use crate::i18n::Translations;
use crate::ui::theme;
use crate::ui::views::aur_view::AurUiState;
use crate::ui::views::system_view::MirrorUiState;
use gtk4::gdk::Display;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, IconTheme};
use state::AppState;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

const WATCH_PACKAGES_INTERVAL_SECS: u64 = 4;
const INITIAL_UPDATE_CHECK_SECS: u64 = 10;
const UPDATE_CHECK_INTERVAL_SECS: u64 = 30 * 60;

pub fn build_and_present(app: &Application) {
    let config = load_config();

    if config.autostart && !autostart::is_enabled() {
        let _ = autostart::set_enabled(true);
    } else if !config.autostart && autostart::is_enabled() {
        let _ = autostart::set_enabled(false);
    }

    // Register local `assets/` directory for dev runs (`cargo run`), alongside system hicolor icons.
    if let Some(display) = Display::default() {
        let icon_theme = IconTheme::for_display(&display);
        let local_assets = Path::new("assets");
        if local_assets.is_dir() {
            icon_theme.add_search_path(local_assets);
        }
    }

    let css_provider = theme::create_provider();
    theme::apply_theme(&css_provider, config.theme);

    let home_window = ApplicationWindow::builder()
        .application(app)
        .title("Yordamçi — Arch Linux")
        .icon_name("yordamchi")
        .default_width(760)
        .default_height(360)
        .build();

    let countries = load_countries();
    let mut selected_countries = BTreeSet::new();
    if countries.iter().any(|c| c == "Uzbekistan") {
        selected_countries.insert("Uzbekistan".to_string());
    }

    let state = Rc::new(RefCell::new(AppState {
        app: app.clone(),
        config,
        installed: query_installed_recommended(),
        mirror: MirrorUiState {
            countries,
            selected_countries,
            selected_protocols: vec![MirrorProtocol::Https],
            sort: MirrorSort::Rate,
            searching: false,
            mirrorlist_preview: String::new(),
            found_count: None,
            last_error: None,
        },
        aur: AurUiState {
            query: String::new(),
            results: Vec::new(),
        },
        home_window: home_window.clone(),
        active_section: None,
        css_provider,
        last_notified_updates: None,
    }));

    render_all(&state);
    home_window.present();

    start_installed_package_watcher(state.clone());
    start_background_update_checker(state);
}

/// Automatically detects packages installed or removed externally and refreshes the UI live.
fn start_installed_package_watcher(state: Rc<RefCell<AppState>>) {
    glib::timeout_add_seconds_local(WATCH_PACKAGES_INTERVAL_SECS as u32, move || {
        let current = query_installed_recommended();
        let changed = {
            let mut s = state.borrow_mut();
            if s.installed != current {
                s.installed = current;
                true
            } else {
                false
            }
        };
        if changed {
            render_all(&state);
        }
        glib::ControlFlow::Continue
    });
}

/// Checks for pacman and AUR updates in the background when online and sends a notification.
fn start_background_update_checker(state: Rc<RefCell<AppState>>) {
    let st_initial = state.clone();
    glib::timeout_add_seconds_local_once(INITIAL_UPDATE_CHECK_SECS as u32, move || {
        trigger_update_check(st_initial);
    });

    glib::timeout_add_seconds_local(UPDATE_CHECK_INTERVAL_SECS as u32, move || {
        trigger_update_check(state.clone());
        glib::ControlFlow::Continue
    });
}

fn trigger_update_check(state: Rc<RefCell<AppState>>) {
    let rx = check_updates_async();
    glib::timeout_add_local(Duration::from_millis(400), move || match rx.try_recv() {
        Ok(Some(res)) => {
            if res.total() > 0 {
                let mut s = state.borrow_mut();
                if s.last_notified_updates.as_ref() != Some(&res) {
                    let t = Translations::for_language(s.config.language);
                    let body = format!(
                        "{} {} (pacman: {}, AUR: {})",
                        t.notif_updates_body_prefix,
                        res.total(),
                        res.repo_count,
                        res.aur_count
                    );
                    send_desktop_notification(t.notif_updates_title, &body);
                    s.last_notified_updates = Some(res);
                }
            } else {
                state.borrow_mut().last_notified_updates = None;
            }
            glib::ControlFlow::Break
        }
        Ok(None) => glib::ControlFlow::Break,
        Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(std::sync::mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
    });
}

/// Re-renders the home screen and any currently open section window.
pub fn render_all(state: &Rc<RefCell<AppState>>) {
    home_window::render_home(state);
    let open = state.borrow().active_section.clone();
    if let Some((section, win)) = open {
        section_window::render_section_content(state, section, &win);
    }
}
