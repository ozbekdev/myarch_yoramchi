use crate::core::sudo_auth::{user_in_admin_group, verify_sudo_password, SudoAuthResult};
use crate::i18n::Translations;
use crate::ui::icons::{code, icon_tile};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, Label, Orientation, PasswordEntry, Window};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

/// Prompts for the user's sudo password in a Material 3 modal dialog and verifies
/// both the password and sudo authorization before invoking `on_authorized`.
pub fn prompt_sudo_and_run(
    parent: &Window,
    t: &'static Translations,
    command_preview: &str,
    on_authorized: impl FnOnce() + 'static,
) {
    let dialog = Window::builder()
        .transient_for(parent)
        .modal(true)
        .title(t.sudo_title)
        .default_width(460)
        .resizable(false)
        .build();

    let root = GtkBox::new(Orientation::Vertical, 14);
    root.add_css_class("content-area");

    // Header
    let header = GtkBox::new(Orientation::Horizontal, 14);
    header.set_valign(Align::Center);
    header.append(&icon_tile(code::SHIELD_CHECK, "header-circle", "remix-icon-lg", 44));

    let text_col = GtkBox::new(Orientation::Vertical, 3);
    text_col.set_hexpand(true);
    let title_lbl = Label::new(Some(t.sudo_title));
    title_lbl.add_css_class("section-heading");
    title_lbl.set_halign(Align::Start);
    let desc_lbl = Label::new(Some(t.sudo_desc));
    desc_lbl.add_css_class("section-sub");
    desc_lbl.set_halign(Align::Start);
    desc_lbl.set_wrap(true);
    text_col.append(&title_lbl);
    text_col.append(&desc_lbl);
    header.append(&text_col);
    root.append(&header);

    // Command preview pill
    let cmd_lbl = Label::new(Some(command_preview));
    cmd_lbl.add_css_class("cmd-box");
    cmd_lbl.set_halign(Align::Fill);
    cmd_lbl.set_xalign(0.0);
    cmd_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    cmd_lbl.set_selectable(true);
    root.append(&cmd_lbl);

    // Password input
    let pw_entry = PasswordEntry::new();
    pw_entry.set_placeholder_text(Some(t.sudo_placeholder));
    pw_entry.set_show_peek_icon(true);
    pw_entry.set_hexpand(true);
    root.append(&pw_entry);

    // Error feedback label
    let err_lbl = Label::new(None);
    err_lbl.add_css_class("tile-sub");
    err_lbl.add_css_class("icon-danger");
    err_lbl.set_halign(Align::Start);
    err_lbl.set_wrap(true);
    err_lbl.set_visible(false);
    root.append(&err_lbl);

    // Action buttons
    let actions = GtkBox::new(Orientation::Horizontal, 10);
    actions.set_halign(Align::End);

    let cancel_btn = Button::with_label(t.sudo_btn_cancel);
    cancel_btn.add_css_class("footer-button");
    let d_cancel = dialog.clone();
    cancel_btn.connect_clicked(move |_| d_cancel.close());

    let confirm_btn = Button::with_label(t.sudo_btn_confirm);
    confirm_btn.add_css_class("inline-btn");

    // Pre-warn if the user is not in wheel/sudo/root, while still letting sudo itself verify
    if !user_in_admin_group() {
        err_lbl.set_text(t.sudo_err_not_allowed);
        err_lbl.set_visible(true);
    }

    actions.append(&cancel_btn);
    actions.append(&confirm_btn);
    root.append(&actions);

    let callback_slot: Rc<RefCell<Option<Box<dyn FnOnce()>>>> =
        Rc::new(RefCell::new(Some(Box::new(on_authorized))));

    let submit: Rc<dyn Fn()> = {
        let dialog_ref = dialog.clone();
        let entry_ref = pw_entry.clone();
        let err_ref = err_lbl.clone();
        let confirm_ref = confirm_btn.clone();
        let cancel_ref = cancel_btn.clone();
        let cb_slot = callback_slot.clone();

        Rc::new(move || {
            let password = entry_ref.text().to_string();
            if password.is_empty() {
                err_ref.set_text(t.sudo_err_empty);
                err_ref.set_visible(true);
                return;
            }

            err_ref.set_visible(false);
            confirm_ref.set_sensitive(false);
            cancel_ref.set_sensitive(false);
            entry_ref.set_sensitive(false);
            confirm_ref.set_label(t.sudo_btn_checking);

            let rx = verify_sudo_password(password);
            let d_poll = dialog_ref.clone();
            let e_poll = entry_ref.clone();
            let err_poll = err_ref.clone();
            let conf_poll = confirm_ref.clone();
            let canc_poll = cancel_ref.clone();
            let cb_poll = cb_slot.clone();

            glib::timeout_add_local(Duration::from_millis(100), move || match rx.try_recv() {
                Ok(SudoAuthResult::Authorized) => {
                    e_poll.set_text("");
                    d_poll.close();
                    if let Some(cb) = cb_poll.borrow_mut().take() {
                        cb();
                    }
                    glib::ControlFlow::Break
                }
                Ok(SudoAuthResult::WrongPassword) => {
                    err_poll.set_text(t.sudo_err_wrong_password);
                    err_poll.set_visible(true);
                    conf_poll.set_label(t.sudo_btn_confirm);
                    conf_poll.set_sensitive(true);
                    canc_poll.set_sensitive(true);
                    e_poll.set_sensitive(true);
                    e_poll.set_text("");
                    e_poll.grab_focus();
                    glib::ControlFlow::Break
                }
                Ok(SudoAuthResult::NotAllowed) => {
                    err_poll.set_text(t.sudo_err_not_allowed);
                    err_poll.set_visible(true);
                    conf_poll.set_label(t.sudo_btn_confirm);
                    conf_poll.set_sensitive(false);
                    canc_poll.set_sensitive(true);
                    e_poll.set_sensitive(false);
                    e_poll.set_text("");
                    glib::ControlFlow::Break
                }
                Ok(SudoAuthResult::Error) => {
                    err_poll.set_text(t.sudo_err_not_allowed);
                    err_poll.set_visible(true);
                    conf_poll.set_label(t.sudo_btn_confirm);
                    conf_poll.set_sensitive(true);
                    canc_poll.set_sensitive(true);
                    e_poll.set_sensitive(true);
                    glib::ControlFlow::Break
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    conf_poll.set_label(t.sudo_btn_confirm);
                    conf_poll.set_sensitive(true);
                    canc_poll.set_sensitive(true);
                    e_poll.set_sensitive(true);
                    glib::ControlFlow::Break
                }
            });
        })
    };

    {
        let s = submit.clone();
        confirm_btn.connect_clicked(move |_| s());
    }
    {
        let s = submit.clone();
        pw_entry.connect_activate(move |_| s());
    }

    dialog.set_child(Some(&root));
    dialog.present();
    pw_entry.grab_focus();
}
