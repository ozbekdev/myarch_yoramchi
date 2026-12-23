use super::reboot_dialog::show_reboot_prompt;
use super::render_all;
use super::state::AppState;
use super::sudo_dialog::prompt_sudo_and_run;
use crate::config::{LanguageCode, ThemeMode};
use crate::core::aur::AurPackage;
use crate::core::autostart;
use crate::core::locale::{build_set_locale_cmd, SystemLocale};
use crate::core::mirrors::{
    fetch_mirrors, load_countries, stage_mirrorlist_save_cmd, MirrorProtocol, MirrorQuery,
    MirrorSearchOutcome, MirrorSort,
};
use crate::core::packages::is_package_installed;
use crate::core::system_cmd::{
    build_install_cmd, build_install_recommended_cmd, build_remove_cmd, run_interactive_command,
    CommandOutcome, AUR_UPDATE_CMD, PACMAN_UPDATE_CMD,
};
use crate::i18n::Translations;
use crate::ui::theme;
use gtk4::glib;
use gtk4::prelude::Cast;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::Duration;

fn poll_command(
    state: Rc<RefCell<AppState>>,
    cmd: String,
    on_done: impl FnOnce(&mut AppState, bool) + 'static,
) {
    let (parent, t) = {
        let s = state.borrow();
        let parent = s
            .active_section
            .as_ref()
            .map(|(_, w)| w.clone())
            .unwrap_or_else(|| s.home_window.clone().upcast());
        (parent, Translations::for_language(s.config.language))
    };

    let cmd_for_run = cmd.clone();
    prompt_sudo_and_run(&parent, t, &cmd, move || {
        let rx = run_interactive_command(cmd_for_run);
        let mut on_done = Some(on_done);
        glib::timeout_add_local(Duration::from_millis(250), move || match rx.try_recv() {
            Ok(CommandOutcome::Finished { ok, .. }) => {
                if let Some(cb) = on_done.take() {
                    cb(&mut state.borrow_mut(), ok);
                }
                render_all(&state);
                glib::ControlFlow::Break
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
        });
    });
}

pub fn make_system_locale_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn(SystemLocale)> {
    Rc::new(move |locale| {
        poll_command(state.clone(), build_set_locale_cmd(locale), |s, ok| {
            if ok {
                let t = Translations::for_language(s.config.language);
                let parent = s
                    .active_section
                    .as_ref()
                    .map(|(_, w)| w.clone())
                    .unwrap_or_else(|| s.home_window.clone().upcast());
                show_reboot_prompt(&parent, t);
            }
        });
    })
}

pub fn make_aur_state_handler(
    state: Rc<RefCell<AppState>>,
) -> Rc<dyn Fn(String, Vec<AurPackage>)> {
    Rc::new(move |query, results| {
        let mut s = state.borrow_mut();
        s.aur.query = query;
        s.aur.results = results;
    })
}

pub fn make_aur_install_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn(String)> {
    Rc::new(move |pkg_name| {
        let cmd = build_install_cmd(&[pkg_name.clone()]);
        poll_command(state.clone(), cmd, move |s, _| {
            if is_package_installed(&pkg_name) {
                for item in &mut s.aur.results {
                    if item.name == pkg_name {
                        item.installed = true;
                    }
                }
            }
            s.refresh_installed();
        });
    })
}

pub fn make_mirror_filter_handler(
    state: Rc<RefCell<AppState>>,
) -> Rc<dyn Fn(BTreeSet<String>, Vec<MirrorProtocol>, MirrorSort)> {
    Rc::new(move |countries, protocols, sort| {
        let mut s = state.borrow_mut();
        s.mirror.selected_countries = countries;
        s.mirror.selected_protocols = protocols;
        s.mirror.sort = sort;
    })
}

pub fn make_search_mirrors_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn(MirrorQuery)> {
    Rc::new(move |query| {
        {
            let mut s = state.borrow_mut();
            s.mirror.selected_countries = query.countries.iter().cloned().collect();
            s.mirror.selected_protocols = query.protocols.clone();
            s.mirror.sort = query.sort;
            s.mirror.searching = true;
            s.mirror.last_error = None;
            s.mirror.found_count = None;
        }
        render_all(&state);

        let rx = fetch_mirrors(query);
        let st = state.clone();
        glib::timeout_add_local(Duration::from_millis(200), move || match rx.try_recv() {
            Ok(MirrorSearchOutcome::Success { content, count }) => {
                {
                    let mut s = st.borrow_mut();
                    s.mirror.searching = false;
                    s.mirror.mirrorlist_preview = content;
                    s.mirror.found_count = Some(count);
                    s.mirror.last_error = None;
                }
                render_all(&st);
                glib::ControlFlow::Break
            }
            Ok(MirrorSearchOutcome::Error(err)) => {
                {
                    let mut s = st.borrow_mut();
                    s.mirror.searching = false;
                    s.mirror.found_count = None;
                    s.mirror.last_error = Some(err);
                }
                render_all(&st);
                glib::ControlFlow::Break
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                st.borrow_mut().mirror.searching = false;
                render_all(&st);
                glib::ControlFlow::Break
            }
        });
    })
}

pub fn make_save_mirrorlist_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn(String)> {
    Rc::new(move |content| {
        match stage_mirrorlist_save_cmd(&content) {
            Ok(cmd) => poll_command(state.clone(), cmd, |_, _| {}),
            Err(err) => {
                state.borrow_mut().mirror.last_error = Some(err);
                render_all(&state);
            }
        }
    })
}

pub fn make_install_reflector_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn()> {
    Rc::new(move || {
        poll_command(
            state.clone(),
            "sudo pacman -S reflector".to_string(),
            |s, ok| {
                if ok {
                    s.mirror.countries = load_countries();
                }
            },
        );
    })
}

pub fn make_refresh_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn()> {
    Rc::new(move || {
        state.borrow_mut().refresh_installed();
        render_all(&state);
    })
}

pub fn make_autostart_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn(bool)> {
    Rc::new(move |enabled| {
        if autostart::set_enabled(enabled).is_ok() {
            let mut s = state.borrow_mut();
            s.config.autostart = enabled;
            s.persist_config();
        }
        render_all(&state);
    })
}

pub fn make_theme_set_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn(ThemeMode)> {
    Rc::new(move |mode| {
        {
            let mut s = state.borrow_mut();
            s.config.theme = mode;
            theme::apply_theme(&s.css_provider, mode);
            s.persist_config();
        }
        render_all(&state);
    })
}

pub fn make_language_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn(LanguageCode)> {
    Rc::new(move |lang| {
        {
            let mut s = state.borrow_mut();
            s.config.language = lang;
            s.persist_config();
        }
        render_all(&state);
    })
}

pub fn make_aur_update_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn()> {
    Rc::new(move || {
        poll_command(state.clone(), AUR_UPDATE_CMD.to_string(), |s, _| {
            s.refresh_installed();
        });
    })
}

pub fn make_update_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn()> {
    Rc::new(move || {
        poll_command(state.clone(), PACMAN_UPDATE_CMD.to_string(), |s, _| {
            s.refresh_installed();
        });
    })
}

pub fn make_install_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn(Vec<String>)> {
    Rc::new(move |packages| {
        if packages.is_empty() {
            return;
        }
        let cmd = build_install_recommended_cmd(&packages);
        poll_command(state.clone(), cmd, move |s, _| {
            for pkg in &packages {
                if is_package_installed(pkg) {
                    s.config.record_managed_package(pkg);
                }
            }
            s.persist_config();
            s.refresh_installed();
        });
    })
}

pub fn make_remove_packages_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn(Vec<String>)> {
    Rc::new(move |packages| {
        if packages.is_empty() {
            return;
        }
        let cmd = build_remove_cmd(&packages);
        poll_command(state.clone(), cmd, move |s, _| {
            for pkg in &packages {
                if !is_package_installed(pkg) {
                    s.config.remove_managed_package(pkg);
                }
            }
            s.persist_config();
            s.refresh_installed();
        });
    })
}

pub fn make_remove_handler(state: Rc<RefCell<AppState>>) -> Rc<dyn Fn(String)> {
    Rc::new(move |package| {
        let cmd = build_remove_cmd(&[package.clone()]);
        poll_command(state.clone(), cmd, move |s, _| {
            if !is_package_installed(&package) {
                s.config.remove_managed_package(&package);
                s.persist_config();
            }
            s.refresh_installed();
        });
    })
}
