use crate::i18n::Translations;
use crate::ui::icons::{code, icon_tile};
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Label, Orientation, Window};
use std::process::Command;

/// Shows a Material 3 modal dialog asking the user to restart now or later
/// after changing the system locale.
pub fn show_reboot_prompt(parent: &Window, t: &Translations) {
    let dialog = Window::builder()
        .transient_for(parent)
        .modal(true)
        .title(t.reboot_title)
        .default_width(440)
        .resizable(false)
        .build();

    let root = GtkBox::new(Orientation::Vertical, 16);
    root.add_css_class("content-area");

    let header = GtkBox::new(Orientation::Horizontal, 14);
    header.set_valign(Align::Center);
    header.append(&icon_tile(code::REFRESH, "header-circle", "remix-icon-lg", 44));

    let text_col = GtkBox::new(Orientation::Vertical, 4);
    text_col.set_hexpand(true);
    let title_lbl = Label::new(Some(t.reboot_title));
    title_lbl.add_css_class("section-heading");
    title_lbl.set_halign(Align::Start);

    let msg_lbl = Label::new(Some(t.reboot_message));
    msg_lbl.add_css_class("section-sub");
    msg_lbl.set_halign(Align::Start);
    msg_lbl.set_wrap(true);

    text_col.append(&title_lbl);
    text_col.append(&msg_lbl);
    header.append(&text_col);
    root.append(&header);

    let actions = GtkBox::new(Orientation::Horizontal, 10);
    actions.set_halign(Align::End);

    let later_btn = Button::with_label(t.reboot_btn_later);
    later_btn.add_css_class("footer-button");
    let d_later = dialog.clone();
    later_btn.connect_clicked(move |_| d_later.close());

    let reboot_btn = Button::with_label(t.reboot_btn_now);
    reboot_btn.add_css_class("inline-btn");
    let d_reboot = dialog.clone();
    reboot_btn.connect_clicked(move |_| {
        let _ = Command::new("systemctl").arg("reboot").spawn();
        d_reboot.close();
    });

    actions.append(&later_btn);
    actions.append(&reboot_btn);
    root.append(&actions);

    dialog.set_child(Some(&root));
    dialog.present();
}
