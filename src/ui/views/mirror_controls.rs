use crate::core::mirrors::{MirrorProtocol, MirrorSort};
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, CheckButton, MenuButton, Orientation, Popover, ScrolledWindow};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

pub type FilterChangedCb = Rc<dyn Fn(BTreeSet<String>, Vec<MirrorProtocol>, MirrorSort)>;

pub fn format_countries_label(selected: &BTreeSet<String>) -> String {
    if selected.is_empty() {
        return "Worldwide".to_string();
    }
    let items: Vec<&String> = selected.iter().collect();
    if items.len() == 1 {
        items[0].clone()
    } else {
        format!("{} +{}", items[0], items.len() - 1)
    }
}

pub fn format_protocols_label(selected: &[MirrorProtocol]) -> String {
    if selected.is_empty() {
        return "HTTPS".to_string();
    }
    selected
        .iter()
        .map(|p| p.label())
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn build_country_multiselect(
    countries: &[String],
    sel_countries: Rc<RefCell<BTreeSet<String>>>,
    sel_protocols: Rc<RefCell<Vec<MirrorProtocol>>>,
    sel_sort: Rc<RefCell<MirrorSort>>,
    on_changed: FilterChangedCb,
) -> MenuButton {
    let menu_btn = MenuButton::new();
    menu_btn.add_css_class("multi-select");
    menu_btn.set_hexpand(true);
    menu_btn.set_label(&format_countries_label(&sel_countries.borrow()));

    let popover = Popover::new();
    let scroller = ScrolledWindow::new();
    scroller.set_min_content_width(210);
    scroller.set_min_content_height(220);
    scroller.set_max_content_height(260);
    scroller.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);

    let list_box = GtkBox::new(Orientation::Vertical, 4);
    list_box.add_css_class("popover-list");

    for country in countries {
        let cb = CheckButton::with_label(country);
        cb.set_active(sel_countries.borrow().contains(country));
        let c_name = country.clone();
        let sc = sel_countries.clone();
        let sp = sel_protocols.clone();
        let ss = sel_sort.clone();
        let mb = menu_btn.clone();
        let on_f = on_changed.clone();
        cb.connect_toggled(move |btn| {
            {
                let mut set = sc.borrow_mut();
                if btn.is_active() {
                    if c_name == "Worldwide" {
                        set.clear();
                    } else {
                        set.remove("Worldwide");
                        set.insert(c_name.clone());
                    }
                } else {
                    set.remove(&c_name);
                }
            }
            mb.set_label(&format_countries_label(&sc.borrow()));
            on_f(sc.borrow().clone(), sp.borrow().clone(), *ss.borrow());
        });
        list_box.append(&cb);
    }

    scroller.set_child(Some(&list_box));
    popover.set_child(Some(&scroller));
    menu_btn.set_popover(Some(&popover));
    menu_btn
}

pub fn build_protocol_multiselect(
    sel_countries: Rc<RefCell<BTreeSet<String>>>,
    sel_protocols: Rc<RefCell<Vec<MirrorProtocol>>>,
    sel_sort: Rc<RefCell<MirrorSort>>,
    on_changed: FilterChangedCb,
) -> MenuButton {
    let menu_btn = MenuButton::new();
    menu_btn.add_css_class("multi-select");
    menu_btn.set_hexpand(true);
    menu_btn.set_label(&format_protocols_label(&sel_protocols.borrow()));

    let popover = Popover::new();
    let list_box = GtkBox::new(Orientation::Vertical, 4);
    list_box.add_css_class("popover-list");
    list_box.set_width_request(160);

    for proto in MirrorProtocol::ALL {
        let cb = CheckButton::with_label(proto.label());
        cb.set_active(sel_protocols.borrow().contains(&proto));
        let sc = sel_countries.clone();
        let sp = sel_protocols.clone();
        let ss = sel_sort.clone();
        let mb = menu_btn.clone();
        let on_f = on_changed.clone();
        cb.connect_toggled(move |btn| {
            {
                let mut vec = sp.borrow_mut();
                if btn.is_active() {
                    if !vec.contains(&proto) {
                        vec.push(proto);
                    }
                } else {
                    vec.retain(|p| *p != proto);
                }
            }
            mb.set_label(&format_protocols_label(&sp.borrow()));
            on_f(sc.borrow().clone(), sp.borrow().clone(), *ss.borrow());
        });
        list_box.append(&cb);
    }

    popover.set_child(Some(&list_box));
    menu_btn.set_popover(Some(&popover));
    menu_btn
}

pub fn labeled_widget(label_text: &str, widget: &impl IsA<gtk4::Widget>) -> GtkBox {
    let col = GtkBox::new(Orientation::Vertical, 4);
    let lbl = gtk4::Label::new(Some(label_text));
    lbl.add_css_class("tile-sub");
    lbl.set_halign(Align::Start);
    col.append(&lbl);
    col.append(widget);
    col
}
