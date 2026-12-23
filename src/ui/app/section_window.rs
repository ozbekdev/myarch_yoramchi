use super::handlers::{
    make_aur_install_handler, make_aur_state_handler, make_aur_update_handler,
    make_autostart_handler, make_install_handler, make_install_reflector_handler,
    make_language_handler, make_mirror_filter_handler, make_remove_handler,
    make_remove_packages_handler, make_save_mirrorlist_handler, make_search_mirrors_handler,
    make_system_locale_handler, make_theme_set_handler, make_update_handler,
};
use super::state::{AppState, Section};
use crate::core::aur::query_installed_aur_packages;
use crate::core::locale::current_system_locale;
use crate::i18n::Translations;
use crate::ui::icons::{code, icon_label};
use crate::ui::views::apps_view::{build_apps_view, AppsCallbacks};
use crate::ui::views::aur_installed_view::build_aur_installed_view;
use crate::ui::views::aur_view::{build_aur_view, AurCallbacks};
use crate::ui::views::settings_view::{build_settings_view, SettingsCallbacks};
use crate::ui::views::system_view::{build_system_view, SystemCallbacks};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Label, Orientation, Window};
use std::cell::RefCell;
use std::rc::Rc;

fn section_title(t: &Translations, section: Section) -> &'static str {
    match section {
        Section::Apps => t.nav_apps,
        Section::System => t.nav_system,
        Section::Aur => t.nav_aur,
        Section::AurInstalled => t.aur_installed_title,
        Section::Settings => t.nav_settings,
    }
}

pub fn open_section(state: &Rc<RefCell<AppState>>, section: Section) {
    let (app, home_window, lang) = {
        let s = state.borrow();
        (s.app.clone(), s.home_window.clone(), s.config.language)
    };

    let t = Translations::for_language(lang);
    let (w, h) = section.default_size();
    let win = Window::builder()
        .application(&app)
        .title(format!("{} — {}", t.app_name, section_title(t, section)))
        .icon_name("yordamchi")
        .default_width(w)
        .default_height(h)
        .build();

    home_window.set_visible(false);

    let st_close = state.clone();
    win.connect_close_request(move |_| {
        let home = {
            let mut s = st_close.borrow_mut();
            s.active_section = None;
            s.home_window.clone()
        };
        home.set_visible(true);
        home.present();
        glib::Propagation::Proceed
    });

    state.borrow_mut().active_section = Some((section, win.clone()));
    render_section_content(state, section, &win);
    win.present();
}

pub fn render_section_content(state: &Rc<RefCell<AppState>>, section: Section, win: &Window) {
    let (lang, theme_mode, installed, autostart_on, mirror_snap, aur_snap) = {
        let s = state.borrow();
        (
            s.config.language,
            s.config.theme,
            s.installed.clone(),
            s.config.autostart,
            s.mirror_snapshot(),
            s.aur_snapshot(),
        )
    };

    let (cur_w, cur_h) = (win.width(), win.height());
    let t = Translations::for_language(lang);
    let title = section_title(t, section);
    win.set_title(Some(&format!("{} — {}", t.app_name, title)));

    let mut top_extra_widget: Option<Button> = None;

    let content = match section {
        Section::Apps => {
            let out = build_apps_view(
                t,
                &installed,
                AppsCallbacks {
                    on_install_packages: make_install_handler(state.clone()),
                    on_remove_packages: make_remove_packages_handler(state.clone()),
                },
            );
            top_extra_widget = Some(out.top_action_btn);
            out.content
        }
        Section::System => build_system_view(
            t,
            &mirror_snap,
            SystemCallbacks {
                on_run_update: make_update_handler(state.clone()),
                on_run_aur_update: make_aur_update_handler(state.clone()),
                on_search_mirrors: make_search_mirrors_handler(state.clone()),
                on_save_mirrorlist: make_save_mirrorlist_handler(state.clone()),
                on_install_reflector: make_install_reflector_handler(state.clone()),
                on_mirror_filter_changed: make_mirror_filter_handler(state.clone()),
            },
        ),
        Section::Aur => build_aur_view(
            t,
            &aur_snap,
            AurCallbacks {
                on_state_changed: make_aur_state_handler(state.clone()),
                on_install_package: make_aur_install_handler(state.clone()),
            },
        ),
        Section::AurInstalled => {
            let installed_aur = query_installed_aur_packages();
            build_aur_installed_view(t, &installed_aur, make_remove_handler(state.clone()))
        }
        Section::Settings => build_settings_view(
            t,
            autostart_on,
            theme_mode,
            lang,
            current_system_locale(),
            SettingsCallbacks {
                on_toggle_autostart: make_autostart_handler(state.clone()),
                on_toggle_theme: make_theme_set_handler(state.clone()),
                on_change_language: make_language_handler(state.clone()),
                on_apply_system_locale: make_system_locale_handler(state.clone()),
            },
        ),
    };

    let wrapper = GtkBox::new(Orientation::Vertical, 0);
    wrapper.set_hexpand(true);
    wrapper.set_vexpand(true);

    // Prominent M3 top bar with tonal pill Back button
    let back_bar = GtkBox::new(Orientation::Horizontal, 14);
    back_bar.add_css_class("top-bar");
    back_bar.set_valign(Align::Center);

    let back_btn = Button::new();
    back_btn.add_css_class("back-button");
    let back_row = GtkBox::new(Orientation::Horizontal, 7);
    back_row.set_valign(Align::Center);
    back_row.append(&icon_label(code::ARROW_LEFT, "remix-icon-sm"));
    back_row.append(&Label::new(Some(t.btn_back)));
    back_btn.set_child(Some(&back_row));
    let win_for_back = win.clone();
    let state_for_back = state.clone();
    back_btn.connect_clicked(move |_| {
        if section == Section::AurInstalled {
            let win_opt = {
                let mut s = state_for_back.borrow_mut();
                if let Some((ref mut active_sec, ref active_win)) = s.active_section {
                    *active_sec = Section::Aur;
                    Some(active_win.clone())
                } else {
                    None
                }
            };
            if let Some(w) = win_opt {
                render_section_content(&state_for_back, Section::Aur, &w);
                return;
            }
        }
        win_for_back.close();
    });
    back_bar.append(&back_btn);

    let bar_title = Label::new(Some(title));
    bar_title.add_css_class("bar-title");
    bar_title.set_halign(Align::Start);
    bar_title.set_hexpand(true);
    bar_title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    back_bar.append(&bar_title);

    // Top-right conditional "Install selected (N)" button when inside Recommended Apps
    if let Some(btn) = top_extra_widget {
        back_bar.append(&btn);
    }

    // Top-right "Installed packages" button when inside AUR search
    if section == Section::Aur {
        let installed_btn = Button::new();
        installed_btn.add_css_class("footer-button");
        let btn_row = GtkBox::new(Orientation::Horizontal, 7);
        btn_row.set_valign(Align::Center);
        btn_row.append(&icon_label(code::APPS, "remix-icon-sm"));
        btn_row.append(&Label::new(Some(t.aur_btn_installed)));
        installed_btn.set_child(Some(&btn_row));

        let st_inst = state.clone();
        let win_inst = win.clone();
        installed_btn.connect_clicked(move |_| {
            if let Some((ref mut active_sec, _)) = st_inst.borrow_mut().active_section {
                *active_sec = Section::AurInstalled;
            }
            render_section_content(&st_inst, Section::AurInstalled, &win_inst);
        });
        back_bar.append(&installed_btn);
    }

    wrapper.append(&back_bar);
    wrapper.append(&content);

    win.set_child(Some(&wrapper));
    if cur_w > 0 && cur_h > 0 {
        win.set_default_size(cur_w, cur_h);
    }
}
