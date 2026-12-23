use super::handlers::{make_autostart_handler, make_refresh_handler, make_update_handler};
use super::section_window::open_section;
use super::state::{AppState, Section};
use super::render_all;
use crate::config::ThemeMode;
use crate::i18n::Translations;
use crate::ui::icons::{code, icon_label};
use crate::ui::theme;
use gtk4::gdk::Display;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Grid, IconTheme, Image, Label, Orientation};
use std::cell::RefCell;
use std::rc::Rc;

pub fn render_home(state: &Rc<RefCell<AppState>>) {
    let (lang, theme_mode, autostart_on, home_window) = {
        let s = state.borrow();
        (
            s.config.language,
            s.config.theme,
            s.config.autostart,
            s.home_window.clone(),
        )
    };

    let (cur_w, cur_h) = (home_window.width(), home_window.height());
    let t = Translations::for_language(lang);
    home_window.set_title(Some(&format!("{} — Arch Linux", t.app_name)));

    let root = GtkBox::new(Orientation::Vertical, 0);
    root.set_hexpand(true);
    root.set_vexpand(true);

    let body = GtkBox::new(Orientation::Vertical, 14);
    body.add_css_class("content-area");
    body.set_hexpand(true);
    body.set_vexpand(true);

    // Header with custom Yordamchi logo
    let header = GtkBox::new(Orientation::Horizontal, 14);
    header.add_css_class("section-header");
    header.set_valign(Align::Center);

    let logo = if Display::default()
        .map(|d| IconTheme::for_display(&d).has_icon("yordamchi"))
        .unwrap_or(false)
    {
        let img = Image::from_icon_name("yordamchi");
        img.set_pixel_size(48);
        img
    } else if std::path::Path::new("assets/yordamchi.svg").exists() {
        let img = Image::from_file("assets/yordamchi.svg");
        img.set_pixel_size(48);
        img
    } else {
        let img = Image::from_icon_name("utilities-terminal");
        img.set_pixel_size(48);
        img
    };
    logo.set_valign(Align::Center);
    header.append(&logo);

    let heading_box = GtkBox::new(Orientation::Vertical, 2);
    heading_box.set_hexpand(true);
    let heading = Label::new(Some(t.app_name));
    heading.add_css_class("section-heading");
    heading.set_halign(Align::Start);
    heading.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let sub = Label::new(Some(t.app_subtitle));
    sub.add_css_class("section-sub");
    sub.set_halign(Align::Start);
    sub.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    heading_box.append(&heading);
    heading_box.append(&sub);
    header.append(&heading_box);
    body.append(&header);

    // 2x2 Menu Grid
    let grid = Grid::new();
    grid.set_column_spacing(12);
    grid.set_row_spacing(12);
    grid.set_column_homogeneous(true);
    grid.set_row_homogeneous(true);
    grid.set_hexpand(true);
    grid.set_vexpand(true);

    let menu_items = [
        (Section::Apps, code::APPS, "icon-accent", t.nav_apps, t.apps_desc, 0, 0),
        (Section::System, code::REFRESH, "icon-warning", t.nav_system, t.system_desc, 1, 0),
        (Section::Aur, code::DOWNLOAD, "icon-accent", t.nav_aur, t.aur_desc, 0, 1),
        (Section::Settings, code::SETTINGS, "icon-success", t.nav_settings, t.settings_desc, 1, 1),
    ];

    for (section, glyph, color_cls, title, desc, col, row) in menu_items {
        let btn = build_menu_tile(glyph, color_cls, title, desc);
        let st = state.clone();
        btn.connect_clicked(move |_| open_section(&st, section));
        grid.attach(&btn, col, row, 1, 1);
    }

    body.append(&grid);
    root.append(&body);
    root.append(&build_footer_bar(state, t, theme_mode, autostart_on));

    home_window.set_child(Some(&root));
    if cur_w > 0 && cur_h > 0 {
        home_window.set_default_size(cur_w, cur_h);
    }
}

fn build_menu_tile(glyph: &str, color_cls: &str, title: &str, desc: &str) -> Button {
    let btn = Button::new();
    btn.add_css_class("grid-button");
    btn.set_hexpand(true);
    btn.set_vexpand(true);

    let inner = GtkBox::new(Orientation::Horizontal, 12);
    inner.set_halign(Align::Fill);
    inner.set_valign(Align::Center);
    let icon = icon_label(glyph, "remix-icon-lg");
    icon.add_css_class(color_cls);
    inner.append(&icon);

    let text_col = GtkBox::new(Orientation::Vertical, 2);
    text_col.set_hexpand(true);
    let t_lbl = Label::new(Some(title));
    t_lbl.add_css_class("tile-title");
    t_lbl.set_halign(Align::Start);
    t_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let d_lbl = Label::new(Some(desc));
    d_lbl.add_css_class("tile-sub");
    d_lbl.set_halign(Align::Start);
    d_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    text_col.append(&t_lbl);
    text_col.append(&d_lbl);
    inner.append(&text_col);

    btn.set_child(Some(&inner));
    btn
}

fn build_footer_bar(
    state: &Rc<RefCell<AppState>>,
    t: &Translations,
    theme_mode: ThemeMode,
    autostart_on: bool,
) -> GtkBox {
    let bar = GtkBox::new(Orientation::Horizontal, 8);
    bar.add_css_class("footer-bar");
    bar.set_homogeneous(true);
    bar.set_hexpand(true);

    let refresh_btn = footer_icon_button(code::REFRESH, t.btn_refresh_status);
    let on_refresh = make_refresh_handler(state.clone());
    refresh_btn.connect_clicked(move |_| on_refresh());
    bar.append(&refresh_btn);

    let update_btn = footer_icon_button(code::ROCKET, t.btn_update_system);
    let on_update = make_update_handler(state.clone());
    update_btn.connect_clicked(move |_| on_update());
    bar.append(&update_btn);

    let (auto_glyph, auto_text) = if autostart_on {
        (code::CHECK_CIRCLE_FILL, t.settings_autostart_enabled)
    } else {
        (code::SHIELD_CHECK, t.settings_autostart_disabled)
    };
    let auto_btn = footer_icon_button(auto_glyph, auto_text);
    let on_auto = make_autostart_handler(state.clone());
    auto_btn.connect_clicked(move |_| on_auto(!autostart_on));
    bar.append(&auto_btn);

    let (theme_glyph, theme_text) = if theme_mode.is_dark() {
        (code::SUN, t.label_theme_light)
    } else {
        (code::MOON, t.label_theme_dark)
    };
    let theme_btn = footer_icon_button(theme_glyph, theme_text);
    let st = state.clone();
    theme_btn.connect_clicked(move |_| {
        {
            let mut s = st.borrow_mut();
            let next = s.config.theme.toggle();
            s.config.theme = next;
            theme::apply_theme(&s.css_provider, next);
            s.persist_config();
        }
        render_all(&st);
    });
    bar.append(&theme_btn);

    bar
}

fn footer_icon_button(glyph: &str, text: &str) -> Button {
    let btn = Button::new();
    btn.add_css_class("footer-button");
    btn.set_hexpand(true);

    let row = GtkBox::new(Orientation::Horizontal, 7);
    row.set_halign(Align::Center);
    row.set_valign(Align::Center);
    row.append(&icon_label(glyph, "remix-icon-sm"));
    let lbl = Label::new(Some(text));
    lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    lbl.set_width_chars(6);
    row.append(&lbl);
    btn.set_child(Some(&row));
    btn
}
