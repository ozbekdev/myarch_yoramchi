mod config;
mod core;
mod i18n;
mod ui;

use gtk4::prelude::*;
use gtk4::Application;

const APP_ID: &str = "uz.yordamchi.ArchHelper";

fn main() -> gtk4::glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(ui::app::build_and_present);
    app.run()
}
