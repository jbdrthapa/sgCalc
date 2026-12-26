use gtk4::{glib, prelude::*, Application};
use sgcalc::ui;

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("io.github.sgcalc.ScientificCalculator")
        .build();
    app.connect_activate(ui::build);
    app.run()
}
