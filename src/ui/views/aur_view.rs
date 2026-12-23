use crate::core::aur::{search_packages, AurPackage, AurSearchOutcome};
use crate::core::packages::is_paru_available;
use crate::i18n::Translations;
use crate::ui::icons::{code, icon_label, icon_tile};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Label, Orientation, ScrolledWindow, SearchEntry};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

const SEARCH_DEBOUNCE_MS: u64 = 350;

pub struct AurUiState {
    pub query: String,
    pub results: Vec<AurPackage>,
}

pub struct AurCallbacks {
    pub on_state_changed: Rc<dyn Fn(String, Vec<AurPackage>)>,
    pub on_install_package: Rc<dyn Fn(String)>,
}

pub fn build_aur_view(
    t: &Translations,
    aur_state: &AurUiState,
    callbacks: AurCallbacks,
) -> GtkBox {
    let root = GtkBox::new(Orientation::Vertical, 12);
    root.add_css_class("content-area");
    root.set_hexpand(true);
    root.set_vexpand(true);

    // Circular icon + heading row
    let header = GtkBox::new(Orientation::Horizontal, 14);
    header.add_css_class("section-header");
    header.set_valign(Align::Center);
    header.append(&icon_tile(code::DOWNLOAD, "header-circle", "remix-icon-lg", 44));

    let heading_box = GtkBox::new(Orientation::Vertical, 2);
    heading_box.set_hexpand(true);
    let heading = Label::new(Some(t.aur_title));
    heading.add_css_class("section-heading");
    heading.set_halign(Align::Start);
    heading.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let sub = Label::new(Some(t.aur_desc));
    sub.add_css_class("section-sub");
    sub.set_halign(Align::Start);
    sub.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    heading_box.append(&heading);
    heading_box.append(&sub);
    header.append(&heading_box);
    root.append(&header);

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

    // Live SearchEntry (no button needed; listens while typing with debounce)
    let entry = SearchEntry::new();
    entry.set_placeholder_text(Some(t.aur_search_placeholder));
    entry.set_text(&aur_state.query);
    entry.set_hexpand(true);
    entry.set_sensitive(paru_ok);
    root.append(&entry);

    // Status label updated in-place without rebuilding the SearchEntry
    let status_lbl = Label::new(None);
    status_lbl.add_css_class("tile-sub");
    status_lbl.set_halign(Align::Start);
    status_lbl.set_visible(false);
    root.append(&status_lbl);

    // Persistent scroller whose child is swapped in-place when results arrive
    let scroller = ScrolledWindow::new();
    scroller.set_vexpand(true);
    scroller.set_hexpand(true);
    scroller.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    root.append(&scroller);

    // Copy needed static strings for closures
    let t_searching = t.aur_btn_searching;
    let _t_empty = t.aur_empty;
    let t_no_results = t.aur_no_results;
    let t_found_prefix = t.aur_found_prefix;
    let t_installed = t.status_installed;
    let t_btn_install = t.btn_install;

    // Initial render of results list
    populate_results(
        &scroller,
        &status_lbl,
        &aur_state.results,
        !aur_state.query.trim().is_empty(),
        paru_ok,
        t_no_results,
        t_found_prefix,
        t_installed,
        t_btn_install,
        &callbacks.on_install_package,
    );

    // Monotonic generation counter to cancel stale debounces & out-of-order responses
    let generation = Rc::new(Cell::new(0u64));
    let active_timer: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None));

    let on_install = callbacks.on_install_package.clone();
    let on_state_changed = callbacks.on_state_changed.clone();
    let scroller_ref = scroller.clone();
    let status_ref = status_lbl.clone();

    entry.connect_search_changed(move |se| {
        if let Some(id) = active_timer.borrow_mut().take() {
            id.remove();
        }

        let current_gen = generation.get().wrapping_add(1);
        generation.set(current_gen);

        let query = se.text().trim().to_string();
        if query.is_empty() {
            on_state_changed(String::new(), Vec::new());
            populate_results(
                &scroller_ref,
                &status_ref,
                &[],
                false,
                paru_ok,
                t_no_results,
                t_found_prefix,
                t_installed,
                t_btn_install,
                &on_install,
            );
            return;
        }

        status_ref.set_text(t_searching);
        status_ref.remove_css_class("icon-success");
        status_ref.remove_css_class("icon-danger");
        status_ref.set_visible(true);

        let gen_ref = generation.clone();
        let sc_ref = scroller_ref.clone();
        let st_ref = status_ref.clone();
        let on_inst = on_install.clone();
        let on_sc = on_state_changed.clone();
        let timer_slot = active_timer.clone();

        let source_id = glib::timeout_add_local_once(
            Duration::from_millis(SEARCH_DEBOUNCE_MS),
            move || {
                timer_slot.borrow_mut().take();
                if gen_ref.get() != current_gen {
                    return;
                }

                let rx = search_packages(query.clone());
                let gen_poll = gen_ref.clone();
                let sc_poll = sc_ref.clone();
                let st_poll = st_ref.clone();
                let on_inst_poll = on_inst.clone();
                let on_sc_poll = on_sc.clone();
                let q_poll = query.clone();

                glib::timeout_add_local(Duration::from_millis(120), move || {
                    if gen_poll.get() != current_gen {
                        return glib::ControlFlow::Break;
                    }
                    match rx.try_recv() {
                        Ok(AurSearchOutcome::Success(results)) => {
                            on_sc_poll(q_poll.clone(), results.clone());
                            populate_results(
                                &sc_poll,
                                &st_poll,
                                &results,
                                true,
                                paru_ok,
                                t_no_results,
                                t_found_prefix,
                                t_installed,
                                t_btn_install,
                                &on_inst_poll,
                            );
                            glib::ControlFlow::Break
                        }
                        Ok(AurSearchOutcome::Error(err)) => {
                            st_poll.set_text(&err);
                            st_poll.remove_css_class("icon-success");
                            st_poll.add_css_class("icon-danger");
                            st_poll.set_visible(true);
                            glib::ControlFlow::Break
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            glib::ControlFlow::Break
                        }
                    }
                });
            },
        );
        *active_timer.borrow_mut() = Some(source_id);
    });

    root
}

#[allow(clippy::too_many_arguments)]
fn populate_results(
    scroller: &ScrolledWindow,
    status_lbl: &Label,
    results: &[AurPackage],
    searched: bool,
    paru_ok: bool,
    t_no_results: &str,
    t_found_prefix: &str,
    t_installed: &str,
    t_btn_install: &str,
    on_install: &Rc<dyn Fn(String)>,
) {
    status_lbl.remove_css_class("icon-danger");
    if results.is_empty() {
        status_lbl.set_visible(false);
        if !searched {
            scroller.set_child(gtk4::Widget::NONE);
            return;
        }
        let empty = GtkBox::new(Orientation::Vertical, 10);
        empty.add_css_class("grid-tile");
        empty.set_valign(Align::Center);
        empty.set_vexpand(true);
        empty.set_margin_top(16);
        empty.set_margin_bottom(16);
        let icon = icon_label(code::INFO, "remix-icon-lg");
        icon.add_css_class("icon-accent");
        icon.set_halign(Align::Center);
        let msg = Label::new(Some(t_no_results));
        msg.add_css_class("section-heading");
        msg.set_halign(Align::Center);
        empty.append(&icon);
        empty.append(&msg);
        scroller.set_child(Some(&empty));
        return;
    }

    status_lbl.set_text(&format!("{} {}", t_found_prefix, results.len()));
    status_lbl.add_css_class("icon-success");
    status_lbl.set_visible(true);

    let list = GtkBox::new(Orientation::Vertical, 8);
    for pkg in results {
        let tile = GtkBox::new(Orientation::Horizontal, 10);
        tile.add_css_class("grid-tile");
        tile.set_hexpand(true);

        let info = GtkBox::new(Orientation::Vertical, 2);
        info.set_hexpand(true);
        info.set_valign(Align::Center);

        let title_row = GtkBox::new(Orientation::Horizontal, 8);
        let name_lbl = Label::new(Some(&format!("{}/{}", pkg.repo, pkg.name)));
        name_lbl.add_css_class("tile-title");
        name_lbl.set_halign(Align::Start);
        name_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        title_row.append(&name_lbl);

        let ver_lbl = Label::new(Some(&pkg.version));
        ver_lbl.add_css_class("badge");
        ver_lbl.add_css_class("badge-missing");
        title_row.append(&ver_lbl);
        info.append(&title_row);

        if !pkg.description.is_empty() {
            let desc_lbl = Label::new(Some(&pkg.description));
            desc_lbl.add_css_class("tile-sub");
            desc_lbl.set_halign(Align::Start);
            desc_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            info.append(&desc_lbl);
        }

        tile.append(&info);

        if pkg.installed {
            let badge = Label::new(Some(t_installed));
            badge.add_css_class("badge");
            badge.add_css_class("badge-installed");
            badge.set_valign(Align::Center);
            tile.append(&badge);
        } else {
            let inst_btn = Button::with_label(t_btn_install);
            inst_btn.add_css_class("inline-btn");
            inst_btn.set_valign(Align::Center);
            inst_btn.set_sensitive(paru_ok);
            let on_inst = on_install.clone();
            let pkg_name = pkg.name.clone();
            inst_btn.connect_clicked(move |_| on_inst(pkg_name.clone()));
            tile.append(&inst_btn);
        }

        list.append(&tile);
    }

    scroller.set_child(Some(&list));
}
