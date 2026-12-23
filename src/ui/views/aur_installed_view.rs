use crate::core::aur::InstalledAurPackage;
use crate::i18n::Translations;
use crate::ui::icons::{code, icon_label, icon_tile};
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Label, Orientation, ScrolledWindow, SearchEntry};
use std::rc::Rc;

pub fn build_aur_installed_view(
    t: &Translations,
    packages: &[InstalledAurPackage],
    on_remove_package: Rc<dyn Fn(String)>,
) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 12);
    root.add_css_class("content-area");
    root.set_hexpand(true);
    root.set_vexpand(true);

    // Header
    let header = GtkBox::new(Orientation::Horizontal, 14);
    header.add_css_class("section-header");
    header.set_valign(Align::Center);
    header.append(&icon_tile(code::APPS, "header-circle", "remix-icon-lg", 44));

    let heading_box = GtkBox::new(Orientation::Vertical, 2);
    heading_box.set_hexpand(true);
    let heading = Label::new(Some(t.aur_installed_title));
    heading.add_css_class("section-heading");
    heading.set_halign(Align::Start);
    heading.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let sub = Label::new(Some(&format!("{}  ({})", t.aur_installed_desc, packages.len())));
    sub.add_css_class("section-sub");
    sub.set_halign(Align::Start);
    sub.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    heading_box.append(&heading);
    heading_box.append(&sub);
    header.append(&heading_box);
    root.append(&header);

    // Instant client-side filter box
    let filter_entry = SearchEntry::new();
    filter_entry.set_placeholder_text(Some(t.aur_search_placeholder));
    filter_entry.set_hexpand(true);
    root.append(&filter_entry);

    let scroller = ScrolledWindow::new();
    scroller.set_vexpand(true);
    scroller.set_hexpand(true);
    scroller.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    root.append(&scroller);

    let t_remove = t.btn_remove;
    let t_empty = t.aur_installed_empty;
    let t_no_results = t.aur_no_results;

    populate_list(
        &scroller,
        packages,
        "",
        t_remove,
        t_empty,
        t_no_results,
        &on_remove_package,
    );

    let all_pkgs = packages.to_vec();
    let scroller_ref = scroller.clone();
    let on_rm = on_remove_package.clone();
    filter_entry.connect_search_changed(move |se| {
        let q = se.text().trim().to_lowercase();
        populate_list(
            &scroller_ref,
            &all_pkgs,
            &q,
            t_remove,
            t_empty,
            t_no_results,
            &on_rm,
        );
    });

    root
}

fn populate_list(
    scroller: &ScrolledWindow,
    packages: &[InstalledAurPackage],
    filter: &str,
    t_remove: &str,
    t_empty: &str,
    t_no_results: &str,
    on_remove: &Rc<dyn Fn(String)>,
) {
    let filtered: Vec<&InstalledAurPackage> = packages
        .iter()
        .filter(|p| filter.is_empty() || p.name.to_lowercase().contains(filter))
        .collect();

    if filtered.is_empty() {
        let empty = GtkBox::new(Orientation::Vertical, 10);
        empty.add_css_class("grid-tile");
        empty.set_valign(Align::Center);
        empty.set_vexpand(true);
        empty.set_margin_top(16);
        empty.set_margin_bottom(16);
        let icon = icon_label(code::INFO, "remix-icon-lg");
        icon.add_css_class("icon-accent");
        icon.set_halign(Align::Center);
        let msg = Label::new(Some(if packages.is_empty() {
            t_empty
        } else {
            t_no_results
        }));
        msg.add_css_class("section-heading");
        msg.set_halign(Align::Center);
        empty.append(&icon);
        empty.append(&msg);
        scroller.set_child(Some(&empty));
        return;
    }

    let list = GtkBox::new(Orientation::Vertical, 8);
    for pkg in filtered {
        let tile = GtkBox::new(Orientation::Horizontal, 10);
        tile.add_css_class("grid-tile");
        tile.set_hexpand(true);

        let info = GtkBox::new(Orientation::Horizontal, 8);
        info.set_hexpand(true);
        info.set_valign(Align::Center);

        let name_lbl = Label::new(Some(&pkg.name));
        name_lbl.add_css_class("tile-title");
        name_lbl.set_halign(Align::Start);
        name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        info.append(&name_lbl);

        if !pkg.version.is_empty() {
            let ver_lbl = Label::new(Some(&pkg.version));
            ver_lbl.add_css_class("badge");
            ver_lbl.add_css_class("badge-missing");
            info.append(&ver_lbl);
        }
        tile.append(&info);

        let rm_btn = Button::with_label(t_remove);
        rm_btn.add_css_class("inline-btn-danger");
        rm_btn.set_valign(Align::Center);
        let cb = on_remove.clone();
        let pkg_name = pkg.name.clone();
        rm_btn.connect_clicked(move |_| cb(pkg_name.clone()));
        tile.append(&rm_btn);

        list.append(&tile);
    }

    scroller.set_child(Some(&list));
}
