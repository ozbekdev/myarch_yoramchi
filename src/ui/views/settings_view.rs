use crate::config::{LanguageCode, ThemeMode};
use crate::core::locale::SystemLocale;
use crate::i18n::Translations;
use crate::ui::icons::{code, icon_label, icon_tile};
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, DropDown, Grid, Label, Orientation, StringList, Switch};
use std::rc::Rc;

pub struct SettingsCallbacks {
    pub on_toggle_autostart: Rc<dyn Fn(bool)>,
    pub on_toggle_theme: Rc<dyn Fn(ThemeMode)>,
    pub on_change_language: Rc<dyn Fn(LanguageCode)>,
    pub on_apply_system_locale: Rc<dyn Fn(SystemLocale)>,
}

pub fn build_settings_view(
    t: &Translations,
    autostart_enabled: bool,
    theme: ThemeMode,
    language: LanguageCode,
    system_locale: SystemLocale,
    callbacks: SettingsCallbacks,
) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 12);
    root.add_css_class("content-area");
    root.set_hexpand(true);
    root.set_vexpand(true);

    // Circular icon + heading row
    let header = GtkBox::new(Orientation::Horizontal, 14);
    header.add_css_class("section-header");
    header.set_valign(Align::Center);
    header.append(&icon_tile(code::SETTINGS, "header-circle", "remix-icon-lg", 44));

    let heading_box = GtkBox::new(Orientation::Vertical, 2);
    heading_box.set_hexpand(true);
    let heading = Label::new(Some(t.settings_title));
    heading.add_css_class("section-heading");
    heading.set_halign(Align::Start);
    let sub = Label::new(Some(t.settings_desc));
    sub.add_css_class("section-sub");
    sub.set_halign(Align::Start);
    heading_box.append(&heading);
    heading_box.append(&sub);
    header.append(&heading_box);
    root.append(&header);

    // 2-column grid of uniform setting tiles
    let grid = Grid::new();
    grid.set_column_spacing(10);
    grid.set_row_spacing(10);
    grid.set_column_homogeneous(true);
    grid.set_hexpand(true);

    // 1. Autostart tile
    let auto_tile = GtkBox::new(Orientation::Horizontal, 10);
    auto_tile.add_css_class("grid-tile");
    let auto_icon = icon_label(code::ROCKET, "remix-icon");
    auto_icon.add_css_class("icon-accent");
    auto_tile.append(&auto_icon);
    let auto_text = GtkBox::new(Orientation::Vertical, 2);
    auto_text.set_hexpand(true);
    let auto_t = Label::new(Some(t.settings_autostart_title));
    auto_t.add_css_class("tile-title");
    auto_t.set_halign(Align::Start);
    auto_t.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let auto_s = Label::new(Some(if autostart_enabled {
        t.settings_autostart_enabled
    } else {
        t.settings_autostart_disabled
    }));
    auto_s.add_css_class("tile-sub");
    auto_s.set_halign(Align::Start);
    auto_text.append(&auto_t);
    auto_text.append(&auto_s);
    auto_tile.append(&auto_text);
    let auto_sw = Switch::new();
    auto_sw.set_active(autostart_enabled);
    auto_sw.set_valign(Align::Center);
    let on_auto = callbacks.on_toggle_autostart.clone();
    auto_sw.connect_state_set(move |_, active| {
        on_auto(active);
        gtk4::glib::Propagation::Proceed
    });
    auto_tile.append(&auto_sw);
    grid.attach(&auto_tile, 0, 0, 1, 1);

    // 2. Theme tile
    let theme_tile = GtkBox::new(Orientation::Horizontal, 10);
    theme_tile.add_css_class("grid-tile");
    let theme_icon = icon_label(
        if theme.is_dark() { code::MOON } else { code::SUN },
        "remix-icon",
    );
    theme_icon.add_css_class("icon-warning");
    theme_tile.append(&theme_icon);
    let theme_text = GtkBox::new(Orientation::Vertical, 2);
    theme_text.set_hexpand(true);
    let theme_t = Label::new(Some(t.settings_theme_title));
    theme_t.add_css_class("tile-title");
    theme_t.set_halign(Align::Start);
    let theme_s = Label::new(Some(if theme.is_dark() {
        t.label_theme_dark
    } else {
        t.label_theme_light
    }));
    theme_s.add_css_class("tile-sub");
    theme_s.set_halign(Align::Start);
    theme_text.append(&theme_t);
    theme_text.append(&theme_s);
    theme_tile.append(&theme_text);
    let theme_sw = Switch::new();
    theme_sw.set_active(theme.is_dark());
    theme_sw.set_valign(Align::Center);
    let on_theme = callbacks.on_toggle_theme.clone();
    theme_sw.connect_state_set(move |_, is_dark| {
        on_theme(if is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        });
        gtk4::glib::Propagation::Proceed
    });
    theme_tile.append(&theme_sw);
    grid.attach(&theme_tile, 1, 0, 1, 1);

    // 3. Language tile (spans full width cleanly)
    let lang_tile = GtkBox::new(Orientation::Horizontal, 10);
    lang_tile.add_css_class("grid-tile");
    let lang_icon = icon_label(code::GLOBAL, "remix-icon");
    lang_icon.add_css_class("icon-accent");
    lang_tile.append(&lang_icon);
    let lang_text = GtkBox::new(Orientation::Vertical, 2);
    lang_text.set_hexpand(true);
    let lang_t = Label::new(Some(t.settings_language_title));
    lang_t.add_css_class("tile-title");
    lang_t.set_halign(Align::Start);
    let lang_s = Label::new(Some(t.settings_language_desc));
    lang_s.add_css_class("tile-sub");
    lang_s.set_halign(Align::Start);
    lang_s.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    lang_text.append(&lang_t);
    lang_text.append(&lang_s);
    lang_tile.append(&lang_text);
    let items: Vec<&str> = LanguageCode::ALL.iter().map(|l| l.native_name()).collect();
    let model = StringList::new(&items);
    let dd = DropDown::new(Some(model), gtk4::Expression::NONE);
    dd.set_selected(language.index());
    dd.set_valign(Align::Center);
    let on_lang = callbacks.on_change_language.clone();
    dd.connect_selected_notify(move |widget| {
        let next = LanguageCode::from_index(widget.selected());
        if next != language {
            on_lang(next);
        }
    });
    lang_tile.append(&dd);
    grid.attach(&lang_tile, 0, 1, 2, 1);

    // 4. System Language (locale) tile (spans full width)
    let sys_lang_tile = GtkBox::new(Orientation::Horizontal, 10);
    sys_lang_tile.add_css_class("grid-tile");
    let sys_lang_icon = icon_label(code::TERMINAL_BOX, "remix-icon");
    sys_lang_icon.add_css_class("icon-success");
    sys_lang_tile.append(&sys_lang_icon);

    let sys_lang_text = GtkBox::new(Orientation::Vertical, 2);
    sys_lang_text.set_hexpand(true);
    let sys_lang_t = Label::new(Some(t.settings_sys_lang_title));
    sys_lang_t.add_css_class("tile-title");
    sys_lang_t.set_halign(Align::Start);
    let sys_lang_s = Label::new(Some(t.settings_sys_lang_desc));
    sys_lang_s.add_css_class("tile-sub");
    sys_lang_s.set_halign(Align::Start);
    sys_lang_s.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    sys_lang_text.append(&sys_lang_t);
    sys_lang_text.append(&sys_lang_s);
    sys_lang_tile.append(&sys_lang_text);

    let sys_items: Vec<&str> = SystemLocale::ALL.iter().map(|l| l.label()).collect();
    let sys_dd = DropDown::new(Some(StringList::new(&sys_items)), gtk4::Expression::NONE);
    sys_dd.set_selected(system_locale.index());
    sys_dd.set_valign(Align::Center);
    sys_lang_tile.append(&sys_dd);

    let apply_btn = Button::with_label(t.settings_sys_lang_apply);
    apply_btn.add_css_class("inline-btn");
    apply_btn.set_valign(Align::Center);
    let on_apply_locale = callbacks.on_apply_system_locale.clone();
    let dd_ref = sys_dd.clone();
    apply_btn.connect_clicked(move |_| {
        let selected = SystemLocale::from_index(dd_ref.selected());
        on_apply_locale(selected);
    });
    sys_lang_tile.append(&apply_btn);
    grid.attach(&sys_lang_tile, 0, 2, 2, 1);

    // 5. About tile (spans full width)
    let about_tile = GtkBox::new(Orientation::Horizontal, 10);
    about_tile.add_css_class("grid-tile");
    let about_icon = icon_label(code::INFO, "remix-icon");
    about_icon.add_css_class("icon-accent");
    about_tile.append(&about_icon);
    let about_text = GtkBox::new(Orientation::Vertical, 2);
    about_text.set_hexpand(true);
    let about_t = Label::new(Some(&format!("{} — v0.1.0", t.settings_about_title)));
    about_t.add_css_class("tile-title");
    about_t.set_halign(Align::Start);
    let about_s = Label::new(Some(t.settings_about_desc));
    about_s.add_css_class("tile-sub");
    about_s.set_halign(Align::Start);
    about_s.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    about_text.append(&about_t);
    about_text.append(&about_s);
    about_tile.append(&about_text);
    grid.attach(&about_tile, 0, 3, 2, 1);

    root.append(&grid);
    root
}
