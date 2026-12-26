use gtk4::{
    glib,
    prelude::*,
    Application, ApplicationWindow, Button, CssProvider, Entry, EventControllerKey, Grid,
    HeaderBar, Label, ListBox, MenuButton, Orientation, Popover, ScrolledWindow,
};
use std::{cell::RefCell, rc::Rc};

use crate::calculator::{activate_button, refresh_history, CalculatorState};

pub fn build(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("sgCalc")
        .default_width(860)
        .default_height(680)
        .build();

    let header = HeaderBar::new();
    header.set_title_widget(Some(&Label::new(Some("sgCalc"))));
    header.add_css_class("gnome-header");

    let history_popover = Popover::new();
    history_popover.set_position(gtk4::PositionType::Bottom);

    let history_toggle = MenuButton::new();
    history_toggle.set_label("󰋚");
    history_toggle.set_tooltip_text(Some("Toggle history (Ctrl+H or F9)"));
    history_toggle.set_popover(Some(&history_popover));
    header.pack_end(&history_toggle);
    window.set_titlebar(Some(&header));

    let provider = CssProvider::new();
    provider.load_from_data(include_str!("theme.css"));
    gtk4::style_context_add_provider_for_display(
        &gtk4::prelude::RootExt::display(&window),
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let root = gtk4::Box::new(Orientation::Horizontal, 14);
    root.set_margin_top(14);
    root.set_margin_bottom(14);
    root.set_margin_start(14);
    root.set_margin_end(14);

    let left = gtk4::Box::new(Orientation::Vertical, 12);
    left.set_hexpand(true);

    let display_card = gtk4::Box::new(Orientation::Vertical, 0);
    display_card.add_css_class("display-card");

    let entry = Entry::new();
    entry.add_css_class("display-entry");
    entry.set_hexpand(true);
    gtk4::prelude::EditableExt::set_alignment(&entry, 1.0);
    entry.set_text("0");
    display_card.append(&entry);

    let grid = Grid::new();
    grid.set_row_spacing(8);
    grid.set_column_spacing(8);
    grid.set_vexpand(true);
    grid.set_hexpand(true);

    let history_pane = gtk4::Box::new(Orientation::Vertical, 6);
    history_pane.set_width_request(320);
    history_pane.set_height_request(420);
    history_pane.add_css_class("history-pane");

    let history_title = Label::new(Some("History"));
    history_title.add_css_class("history-title");
    history_title.set_xalign(0.0);

    let history_list = ListBox::new();
    history_list.add_css_class("history");
    let scrolled_history = ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .child(&history_list)
        .build();

    let clear_history = Button::with_label("Clear History");
    clear_history.add_css_class("clear-history");

    history_pane.append(&history_title);
    history_pane.append(&scrolled_history);
    history_pane.append(&clear_history);
    history_popover.set_child(Some(&history_pane));

    left.append(&display_card);
    left.append(&grid);
    root.append(&left);
    window.set_child(Some(&root));

    let state = Rc::new(RefCell::new(CalculatorState::default()));
    state.borrow_mut().load_history();
    refresh_history(&history_list, &state.borrow());

    let keys = [
        ("C", 0, 0, "clear"), ("back", 1, 0, "backspace"), ("%", 2, 0, "function"), ("÷", 3, 0, "operator-divide"),
        ("7", 0, 1, ""), ("8", 1, 1, ""), ("9", 2, 1, ""), ("×", 3, 1, "operator-multiply"),
        ("4", 0, 2, ""), ("5", 1, 2, ""), ("6", 2, 2, ""), ("-", 3, 2, "operator-subtract"),
        ("1", 0, 3, ""), ("2", 1, 3, ""), ("3", 2, 3, ""), ("+", 3, 3, "operator-add"),
        ("±", 0, 4, "function"), ("0", 1, 4, ""), (".", 2, 4, ""),
        ("(", 0, 5, "function"), (")", 1, 5, "function"),
    ];

    for (key, column, row, css) in keys {
        let button = if key == "back" { Button::with_label("⌫") } else { Button::with_label(key) };
        button.set_hexpand(true);
        button.set_vexpand(true);
        if css.is_empty() { button.add_css_class("number"); } else { button.add_css_class(css); }

        let state = state.clone();
        let entry = entry.clone();
        let history_list = history_list.clone();
        let key = key.to_string();
        button.connect_clicked(move |_| activate_button(&state, &entry, &history_list, &key));
        grid.attach(&button, column, row, 1, 1);
    }

    let equals_button = Button::with_label("=");
    equals_button.set_hexpand(true);
    equals_button.set_vexpand(true);
    equals_button.add_css_class("equals");
    let state_for_equals = state.clone();
    let entry_for_equals = entry.clone();
    let history_for_equals = history_list.clone();
    equals_button.connect_clicked(move |_| {
        activate_button(&state_for_equals, &entry_for_equals, &history_for_equals, "=");
    });
    grid.attach(&equals_button, 3, 4, 1, 2);

    let functions_popover = Popover::new();
    let functions_grid = Grid::new();
    functions_grid.set_row_spacing(8);
    functions_grid.set_column_spacing(8);
    functions_grid.set_margin_start(8);
    functions_grid.set_margin_end(8);
    functions_grid.set_margin_top(8);
    functions_grid.set_margin_bottom(8);

    let advanced_keys = [
        ("1/x", 0, 0), ("n√x", 1, 0), ("ln", 2, 0),
        ("pi", 0, 1), ("log", 1, 1), ("log2", 2, 1),
        ("abs", 0, 2), ("x²", 1, 2), ("!", 2, 2),
        ("^", 1, 3),
    ];

    for (key, column, row) in advanced_keys {
        let button = Button::with_label(key);
        button.set_hexpand(true);
        button.set_vexpand(true);
        button.add_css_class("function");

        let state = state.clone();
        let entry = entry.clone();
        let history_list = history_list.clone();
        let functions_popover = functions_popover.clone();
        let key = key.to_string();
        button.connect_clicked(move |_| {
            activate_button(&state, &entry, &history_list, &key);
            functions_popover.popdown();
        });
        functions_grid.attach(&button, column, row, 1, 1);
    }

    functions_popover.set_child(Some(&functions_grid));

    let functions_menu = MenuButton::new();
    functions_menu.set_label("Fn");
    functions_menu.set_popover(Some(&functions_popover));
    functions_menu.set_hexpand(true);
    functions_menu.set_vexpand(true);
    functions_menu.add_css_class("function");
    grid.attach(&functions_menu, 2, 5, 1, 1);

    entry.connect_activate({
        let state = state.clone();
        let history_list = history_list.clone();
        let entry = entry.clone();
        move |_| activate_button(&state, &entry, &history_list, "=")
    });

    history_list.connect_row_activated({
        let state = state.clone();
        let entry = entry.clone();
        move |_, row| {
            let index = row.index() as usize;
            let item = {
                let state_ref = state.borrow();
                state_ref.history.iter().nth(index).cloned()
            };
            if let Some(item) = item {
                entry.set_text(&item.expression);
                {
                    let mut state_ref = state.borrow_mut();
                    state_ref.expression = item.expression;
                    state_ref.reset_after_result = false;
                }
                entry.grab_focus();
                entry.set_position(-1);
            }
        }
    });

    clear_history.connect_clicked({
        let state = state.clone();
        let history_list = history_list.clone();
        move |_| {
            {
                let mut state_ref = state.borrow_mut();
                state_ref.history.clear();
                state_ref.save_history();
            }
            refresh_history(&history_list, &state.borrow());
        }
    });

    let controller = EventControllerKey::new();
    controller.connect_key_pressed({
        let history_popover = history_popover.clone();
        move |_, key, _, modifiers| {
            let name = key.name().map(|name| name.to_ascii_lowercase()).unwrap_or_default();
            let toggles_history = name == "f9"
                || (name == "h" && modifiers.contains(gtk4::gdk::ModifierType::CONTROL_MASK));
            if toggles_history {
                if history_popover.is_visible() {
                    history_popover.popdown();
                } else {
                    history_popover.popup();
                }
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        }
    });
    window.add_controller(controller);
    window.present();
}
