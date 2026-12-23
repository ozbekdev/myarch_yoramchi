use super::mirror_controls::{
    build_country_multiselect, build_protocol_multiselect, labeled_widget, FilterChangedCb,
};
use crate::core::mirrors::{is_reflector_available, MirrorProtocol, MirrorQuery, MirrorSort};
use crate::core::packages::is_paru_available;
use crate::i18n::Translations;
use crate::ui::icons::{code, icon_label, icon_tile};
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, DropDown, Grid, Label, Orientation, ScrolledWindow, StringList};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

pub struct MirrorUiState {
    pub countries: Vec<String>,
    pub selected_countries: BTreeSet<String>,
    pub selected_protocols: Vec<MirrorProtocol>,
    pub sort: MirrorSort,
    pub searching: bool,
    pub mirrorlist_preview: String,
    pub found_count: Option<usize>,
    pub last_error: Option<String>,
}

pub struct SystemCallbacks {
    pub on_run_update: Rc<dyn Fn()>,
    pub on_run_aur_update: Rc<dyn Fn()>,
    pub on_search_mirrors: Rc<dyn Fn(MirrorQuery)>,
    pub on_save_mirrorlist: Rc<dyn Fn(String)>,
    pub on_install_reflector: Rc<dyn Fn()>,
    pub on_mirror_filter_changed: FilterChangedCb,
}

pub fn build_system_view(
    t: &Translations,
    mirror_state: &MirrorUiState,
    callbacks: SystemCallbacks,
) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 12);
    root.add_css_class("content-area");
    root.set_hexpand(true);
    root.set_vexpand(true);

    // 1. Header
    let header = GtkBox::new(Orientation::Horizontal, 14);
    header.add_css_class("section-header");
    header.set_valign(Align::Center);
    header.append(&icon_tile(code::REFRESH, "header-circle", "remix-icon-lg", 44));

    let heading_box = GtkBox::new(Orientation::Vertical, 2);
    heading_box.set_hexpand(true);
    let heading = Label::new(Some(t.system_title));
    heading.add_css_class("section-heading");
    heading.set_halign(Align::Start);
    heading.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let sub = Label::new(Some(t.system_desc));
    sub.add_css_class("section-sub");
    sub.set_halign(Align::Start);
    sub.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    heading_box.append(&heading);
    heading_box.append(&sub);
    header.append(&heading_box);
    root.append(&header);

    // 2. System & AUR update buttons
    let sys_grid = Grid::new();
    sys_grid.set_column_spacing(10);
    sys_grid.set_column_homogeneous(true);
    sys_grid.set_hexpand(true);

    let update_btn = action_tile_button(
        code::ROCKET,
        "icon-warning",
        t.btn_update_system,
        "grid-button-primary",
    );
    let on_update = callbacks.on_run_update.clone();
    update_btn.connect_clicked(move |_| on_update());
    sys_grid.attach(&update_btn, 0, 0, 1, 1);

    let aur_update_btn = action_tile_button(
        code::DOWNLOAD,
        "icon-accent",
        t.btn_update_aur,
        "grid-button",
    );
    aur_update_btn.set_sensitive(is_paru_available());
    let on_aur_update = callbacks.on_run_aur_update.clone();
    aur_update_btn.connect_clicked(move |_| on_aur_update());
    sys_grid.attach(&aur_update_btn, 1, 0, 1, 1);
    root.append(&sys_grid);

    // 3. Mirror selection card (Reflector)
    let mirror_card = GtkBox::new(Orientation::Vertical, 10);
    mirror_card.add_css_class("grid-tile");
    mirror_card.set_hexpand(true);
    mirror_card.set_vexpand(true);

    let mirror_head = GtkBox::new(Orientation::Horizontal, 10);
    mirror_head.set_valign(Align::Center);
    let m_icon = icon_label(code::GLOBAL, "remix-icon");
    m_icon.add_css_class("icon-accent");
    mirror_head.append(&m_icon);

    let m_title_box = GtkBox::new(Orientation::Vertical, 1);
    m_title_box.set_hexpand(true);
    let m_title = Label::new(Some(t.mirror_title));
    m_title.add_css_class("tile-title");
    m_title.set_halign(Align::Start);
    let m_desc = Label::new(Some(t.mirror_desc));
    m_desc.add_css_class("tile-sub");
    m_desc.set_halign(Align::Start);
    m_desc.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    m_title_box.append(&m_title);
    m_title_box.append(&m_desc);
    mirror_head.append(&m_title_box);
    mirror_card.append(&mirror_head);

    let reflector_ok = is_reflector_available();
    if !reflector_ok {
        let warn = GtkBox::new(Orientation::Horizontal, 10);
        warn.add_css_class("warning-banner");
        warn.set_valign(Align::Center);
        warn.append(&icon_label(code::INFO, "remix-icon-sm"));
        let w_lbl = Label::new(Some(&format!(
            "{} sudo pacman -S reflector",
            t.mirror_missing_reflector
        )));
        w_lbl.set_hexpand(true);
        w_lbl.set_halign(Align::Start);
        w_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        warn.append(&w_lbl);

        let inst_ref_btn = Button::with_label(t.mirror_btn_install_reflector);
        inst_ref_btn.add_css_class("inline-btn");
        let on_inst_ref = callbacks.on_install_reflector.clone();
        inst_ref_btn.connect_clicked(move |_| on_inst_ref());
        warn.append(&inst_ref_btn);
        mirror_card.append(&warn);
    }

    let sel_countries = Rc::new(RefCell::new(mirror_state.selected_countries.clone()));
    let sel_protocols = Rc::new(RefCell::new(mirror_state.selected_protocols.clone()));
    let sel_sort = Rc::new(RefCell::new(mirror_state.sort));

    let filters = Grid::new();
    filters.set_column_spacing(10);
    filters.set_column_homogeneous(true);
    filters.set_hexpand(true);

    let country_menu = build_country_multiselect(
        &mirror_state.countries,
        sel_countries.clone(),
        sel_protocols.clone(),
        sel_sort.clone(),
        callbacks.on_mirror_filter_changed.clone(),
    );
    let proto_menu = build_protocol_multiselect(
        sel_countries.clone(),
        sel_protocols.clone(),
        sel_sort.clone(),
        callbacks.on_mirror_filter_changed.clone(),
    );

    let sort_items: Vec<&str> = MirrorSort::ALL.iter().map(|s| s.label()).collect();
    let sort_dd = DropDown::new(Some(StringList::new(&sort_items)), gtk4::Expression::NONE);
    sort_dd.set_selected(mirror_state.sort.index());
    sort_dd.set_hexpand(true);
    {
        let sc = sel_countries.clone();
        let sp = sel_protocols.clone();
        let ss = sel_sort.clone();
        let on_f = callbacks.on_mirror_filter_changed.clone();
        sort_dd.connect_selected_notify(move |dd| {
            let next_sort = MirrorSort::from_index(dd.selected());
            *ss.borrow_mut() = next_sort;
            on_f(sc.borrow().clone(), sp.borrow().clone(), next_sort);
        });
    }

    filters.attach(&labeled_widget(t.mirror_country, &country_menu), 0, 0, 1, 1);
    filters.attach(&labeled_widget(t.mirror_protocol, &proto_menu), 1, 0, 1, 1);
    filters.attach(&labeled_widget(t.mirror_sort, &sort_dd), 2, 0, 1, 1);
    mirror_card.append(&filters);

    // Search & Save action buttons
    let m_actions = Grid::new();
    m_actions.set_column_spacing(10);
    m_actions.set_column_homogeneous(true);
    m_actions.set_hexpand(true);

    let search_text = if mirror_state.searching {
        t.mirror_btn_searching
    } else {
        t.mirror_btn_search
    };
    let search_btn =
        action_tile_button(code::REFRESH, "icon-accent", search_text, "grid-button-primary");
    search_btn.set_sensitive(reflector_ok && !mirror_state.searching);
    {
        let on_search = callbacks.on_search_mirrors.clone();
        let sc = sel_countries.clone();
        let sp = sel_protocols.clone();
        let ss = sel_sort.clone();
        search_btn.connect_clicked(move |_| {
            on_search(MirrorQuery {
                countries: sc.borrow().iter().cloned().collect(),
                protocols: sp.borrow().clone(),
                sort: *ss.borrow(),
            });
        });
    }
    m_actions.attach(&search_btn, 0, 0, 1, 1);

    let can_save = !mirror_state.mirrorlist_preview.trim().is_empty() && !mirror_state.searching;
    let save_btn = action_tile_button(
        code::CHECK_CIRCLE_FILL,
        "icon-success",
        t.mirror_btn_save,
        "grid-button",
    );
    save_btn.set_sensitive(can_save);
    {
        let on_save = callbacks.on_save_mirrorlist.clone();
        let content = mirror_state.mirrorlist_preview.clone();
        save_btn.connect_clicked(move |_| {
            if !content.trim().is_empty() {
                on_save(content.clone());
            }
        });
    }
    m_actions.attach(&save_btn, 1, 0, 1, 1);
    mirror_card.append(&m_actions);

    if let Some(count) = mirror_state.found_count {
        let ok_lbl = Label::new(Some(&format!("{} {}", t.mirror_found_prefix, count)));
        ok_lbl.add_css_class("tile-sub");
        ok_lbl.add_css_class("icon-success");
        ok_lbl.set_halign(Align::Start);
        mirror_card.append(&ok_lbl);
    } else if let Some(ref err) = mirror_state.last_error {
        let err_lbl = Label::new(Some(err));
        err_lbl.add_css_class("tile-sub");
        err_lbl.add_css_class("icon-danger");
        err_lbl.set_halign(Align::Start);
        err_lbl.set_wrap(true);
        mirror_card.append(&err_lbl);
    }

    let preview_scroll = ScrolledWindow::new();
    preview_scroll.set_min_content_height(150);
    preview_scroll.set_vexpand(true);
    preview_scroll.add_css_class("cmd-box");
    preview_scroll.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Automatic);

    let preview_text = if mirror_state.mirrorlist_preview.trim().is_empty() {
        t.mirror_empty.to_string()
    } else {
        mirror_state.mirrorlist_preview.clone()
    };
    let preview_lbl = Label::new(Some(&preview_text));
    preview_lbl.set_halign(Align::Start);
    preview_lbl.set_valign(Align::Start);
    preview_lbl.set_selectable(true);
    preview_scroll.set_child(Some(&preview_lbl));
    mirror_card.append(&preview_scroll);

    root.append(&mirror_card);
    root
}

fn action_tile_button(glyph: &str, icon_color: &str, text: &str, css_class: &str) -> Button {
    let btn = Button::new();
    btn.add_css_class(css_class);
    btn.set_hexpand(true);

    let row = GtkBox::new(Orientation::Horizontal, 8);
    row.set_halign(Align::Center);
    row.set_valign(Align::Center);
    let icon = icon_label(glyph, "remix-icon-sm");
    icon.add_css_class(icon_color);
    row.append(&icon);
    let lbl = Label::new(Some(text));
    lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    row.append(&lbl);
    btn.set_child(Some(&row));
    btn
}
