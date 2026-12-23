use crate::core::packages::{is_paru_available, RECOMMENDED_APPS};
use crate::i18n::Translations;
use crate::ui::icons::{app_icon_glyph, code, icon_label, icon_tile};
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, CheckButton, Grid, Label, Orientation, ScrolledWindow, SizeGroup,
    SizeGroupMode,
};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

pub struct AppsCallbacks {
    pub on_install_packages: Rc<dyn Fn(Vec<String>)>,
    pub on_remove_packages: Rc<dyn Fn(Vec<String>)>,
}

pub struct AppsViewOutput {
    pub content: GtkBox,
    pub top_action_btn: Button,
}

pub fn build_apps_view(
    t: &Translations,
    installed: &BTreeSet<String>,
    callbacks: AppsCallbacks,
) -> AppsViewOutput {
    let root = GtkBox::new(Orientation::Vertical, 12);
    root.add_css_class("content-area");
    root.set_hexpand(true);
    root.set_vexpand(true);

    // Circular icon + heading row (EndeavourOS Welcome style)
    let header = GtkBox::new(Orientation::Horizontal, 14);
    header.add_css_class("section-header");
    header.set_valign(Align::Center);

    header.append(&icon_tile(code::APPS, "header-circle", "remix-icon-lg", 44));

    let heading_box = GtkBox::new(Orientation::Vertical, 2);
    heading_box.set_hexpand(true);
    let heading = Label::new(Some(t.apps_title));
    heading.add_css_class("section-heading");
    heading.set_halign(Align::Start);
    heading.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let sub = Label::new(Some(&format!(
        "{}  ({}: {}/{})",
        t.apps_desc,
        t.apps_summary_format,
        installed.len(),
        RECOMMENDED_APPS.len()
    )));
    sub.add_css_class("section-sub");
    sub.set_halign(Align::Start);
    sub.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    heading_box.append(&heading);
    heading_box.append(&sub);
    header.append(&heading_box);
    root.append(&header);

    // Paru warning banner if missing
    let paru_ok = is_paru_available();
    if !paru_ok {
        let banner = GtkBox::new(Orientation::Horizontal, 8);
        banner.add_css_class("warning-banner");
        banner.append(&icon_label(code::INFO, "remix-icon-sm"));
        let msg = Label::new(Some(t.apps_paru_missing));
        msg.set_halign(Align::Start);
        msg.set_wrap(true);
        banner.append(&msg);
        root.append(&banner);
    }

    // Track selected uninstalled packages; install-selected button is hidden until >=1 selected
    let selected: Rc<RefCell<BTreeSet<String>>> = Rc::new(RefCell::new(BTreeSet::new()));
    let install_selected_label_prefix = t.btn_install_selected.to_string();

    let batch_btn = Button::new();
    batch_btn.add_css_class("inline-btn");
    batch_btn.set_valign(Align::Center);
    batch_btn.set_visible(false);
    let batch_row = GtkBox::new(Orientation::Horizontal, 6);
    batch_row.set_valign(Align::Center);
    batch_row.append(&icon_label(code::DOWNLOAD, "remix-icon-sm"));
    let batch_label = Label::new(Some(""));
    batch_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    batch_row.append(&batch_label);
    batch_btn.set_child(Some(&batch_row));

    let on_install_batch = callbacks.on_install_packages.clone();
    let selected_for_btn = selected.clone();
    batch_btn.connect_clicked(move |_| {
        let pkgs: Vec<String> = selected_for_btn.borrow().iter().cloned().collect();
        if !pkgs.is_empty() {
            on_install_batch(pkgs);
        }
    });

    // Responsive 2-column grid of uniform bordered rows
    let scroller = ScrolledWindow::new();
    scroller.set_vexpand(true);
    scroller.set_hexpand(true);
    scroller.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);

    let grid = Grid::new();
    grid.set_column_spacing(10);
    grid.set_row_spacing(10);
    grid.set_column_homogeneous(true);
    grid.set_hexpand(true);

    // Ensure every Install / Remove button has the exact same width & height
    let action_group = SizeGroup::new(SizeGroupMode::Both);

    for (idx, app) in RECOMMENDED_APPS.iter().enumerate() {
        let col = (idx % 2) as i32;
        let row = (idx / 2) as i32;

        let is_installed = installed.contains(app.id);

        let tile = GtkBox::new(Orientation::Horizontal, 10);
        tile.add_css_class("grid-tile");
        tile.set_hexpand(true);
        tile.set_valign(Align::Fill);

        // App icon (aligned on one clean vertical line for EVERY row)
        let glyph = icon_label(app_icon_glyph(app.icon_key), "remix-icon");
        glyph.add_css_class(if is_installed {
            "icon-success"
        } else {
            "icon-accent"
        });
        tile.append(&glyph);

        // Name & package subtitle
        let info = GtkBox::new(Orientation::Vertical, 1);
        info.set_hexpand(true);
        info.set_valign(Align::Center);
        let name = Label::new(Some(app.display_name));
        name.add_css_class("tile-title");
        name.set_halign(Align::Start);
        name.set_ellipsize(gtk4::pango::EllipsizeMode::End);

        let pkg = Label::new(Some(app.subtitle));
        pkg.add_css_class("tile-sub");
        pkg.set_halign(Align::Start);
        pkg.set_ellipsize(gtk4::pango::EllipsizeMode::End);

        info.append(&name);
        info.append(&pkg);
        tile.append(&info);

        // Right-aligned controls (checkbox sits neatly next to Install button)
        if is_installed {
            let rm_btn = Button::with_label(t.btn_remove);
            rm_btn.add_css_class("inline-btn-danger");
            rm_btn.set_valign(Align::Center);
            rm_btn.set_halign(Align::End);
            let on_rm = callbacks.on_remove_packages.clone();
            let pkg_list: Vec<String> = app.packages.iter().map(|s| (*s).to_string()).collect();
            rm_btn.connect_clicked(move |_| on_rm(pkg_list.clone()));
            action_group.add_widget(&rm_btn);
            tile.append(&rm_btn);
        } else {
            let check = CheckButton::new();
            check.set_valign(Align::Center);
            check.set_sensitive(paru_ok);

            let pkg_list: Vec<String> = app.packages.iter().map(|s| (*s).to_string()).collect();
            let sel_ref = selected.clone();
            let btn_ref = batch_btn.clone();
            let lbl_ref = batch_label.clone();
            let prefix = install_selected_label_prefix.clone();
            check.connect_toggled(move |cb| {
                let mut set = sel_ref.borrow_mut();
                if cb.is_active() {
                    for p in &pkg_list {
                        set.insert(p.clone());
                    }
                } else {
                    for p in &pkg_list {
                        set.remove(p);
                    }
                }
                let count = set.len();
                if count > 0 {
                    lbl_ref.set_text(&format!("{} ({})", prefix, count));
                    btn_ref.set_visible(true);
                } else {
                    btn_ref.set_visible(false);
                }
            });
            tile.append(&check);

            let inst_btn = Button::with_label(t.btn_install);
            inst_btn.add_css_class("inline-btn");
            inst_btn.set_valign(Align::Center);
            inst_btn.set_halign(Align::End);
            inst_btn.set_sensitive(paru_ok);
            let on_inst = callbacks.on_install_packages.clone();
            let pkg_list: Vec<String> = app.packages.iter().map(|s| (*s).to_string()).collect();
            inst_btn.connect_clicked(move |_| on_inst(pkg_list.clone()));
            action_group.add_widget(&inst_btn);
            tile.append(&inst_btn);
        }

        grid.attach(&tile, col, row, 1, 1);
    }

    scroller.set_child(Some(&grid));
    root.append(&scroller);
    AppsViewOutput {
        content: root,
        top_action_btn: batch_btn,
    }
}
