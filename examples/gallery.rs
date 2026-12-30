//! An in-memory exercise of the A5OS components. No preferences are saved.
use adw::prelude::*;
use gtk::{
    Align,
    Orientation::{Horizontal, Vertical},
    accessible::Property,
    gio, glib,
};

fn main() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id("org.a5os.Gallery")
        .build();
    app.connect_startup(|_| a5os_ui::init());
    app.connect_activate(show);
    app.run()
}

fn landscape(style: &adw::StyleManager) -> gtk::Box {
    let css = gtk::CssProvider::new();
    let landscape = glib::base64_encode(include_bytes!("horizon.svg"));
    css.load_from_string(&include_str!("gallery.css").replace("HORIZON_SVG", &landscape));
    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().unwrap(),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let banner = gtk::Box::new(Vertical, 12);
    banner.add_css_class("gallery-landscape");
    let refresh = glib::clone!(
        #[weak]
        banner,
        move |style: &adw::StyleManager| {
            if style.is_high_contrast() {
                banner.remove_css_class("illustrated");
            } else {
                banner.add_css_class("illustrated");
            }
        }
    );
    refresh(style);
    style.connect_high_contrast_notify(refresh);
    let title = gtk::Label::builder()
        .label("Horizon")
        .xalign(0.0)
        .accessible_role(gtk::AccessibleRole::Heading)
        .css_classes(["a5os-heading"])
        .build();
    banner.append(&title);
    let samples = gtk::Box::new(Vertical, 8);
    samples.add_css_class("gallery-palette");
    for (name, token) in [
        ("ink", "--window-fg-color"),
        ("secondary", "--a5os-secondary"),
        ("surface", "--a5os-surface"),
        ("focus", "--a5os-focus"),
        ("tint", "--a5os-tint"),
        ("sunset", "--a5os-sunset"),
    ] {
        let row = gtk::Box::new(Horizontal, 12);
        let sample = gtk::Box::new(Horizontal, 0);
        sample.set_css_classes(&["gallery-swatch", name]);
        row.append(&sample);
        let label = gtk::Label::new(Some(token));
        label.add_css_class("monospace");
        row.append(&label);
        samples.append(&row);
    }
    let palette = gtk::Popover::builder()
        .child(&samples)
        .css_classes(["a5os-popover"])
        .build();
    palette.connect_show(|_| println!("Palette opened"));
    let button = gtk::MenuButton::builder()
        .label("Color Palette")
        .popover(&palette)
        .halign(Align::Start)
        .build();
    banner.append(&button);
    banner
}

fn icons() -> gtk::Box {
    let section = gtk::Box::new(Vertical, 12);
    let row = gtk::Box::new(Horizontal, 8);
    let label = gtk::Label::builder()
        .label("App icons")
        .xalign(0.0)
        .hexpand(true)
        .accessible_role(gtk::AccessibleRole::Heading)
        .css_classes(["a5os-section"])
        .build();
    row.append(&label);
    const SIZES: [i32; 4] = [24, 32, 44, 64];
    let labels = SIZES.map(|size| format!("{size} px"));
    let sizes = gtk::DropDown::from_strings(&labels.each_ref().map(String::as_str));
    sizes.update_property(&[Property::Label("Icon size")]);
    sizes.set_selected(3);
    row.append(&sizes);
    section.append(&row);
    let grid = gtk::FlowBox::builder()
        .homogeneous(true)
        .min_children_per_line(1)
        .max_children_per_line(9)
        .row_spacing(12)
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["a5os-card"])
        .build();
    let mut images = Vec::new();
    macro_rules! icon {
        ($name:literal) => {
            include_bytes!(concat!("icons/org.a5os.", $name, ".svg")).as_slice()
        };
    }
    for (name, bytes) in [
        ("Files", icon!("Files")),
        ("Lumen", icon!("Lumen")),
        ("Preview", icon!("Preview")),
        ("Editor", icon!("Editor")),
        ("Player", icon!("Player")),
        ("a5snap", icon!("a5snap")),
        ("Calculator", icon!("Calculator")),
        ("Disks", icon!("Disks")),
        ("Settings", icon!("Settings")),
    ] {
        let tile = gtk::Box::new(Vertical, 8);
        let icon = gio::BytesIcon::new(&glib::Bytes::from_static(bytes));
        let image = gtk::Image::from_gicon(&icon);
        image.set_pixel_size(SIZES[sizes.selected() as usize]);
        image.set_accessible_role(gtk::AccessibleRole::Presentation);
        tile.append(&image);
        tile.append(&gtk::Label::new(Some(name)));
        grid.append(&tile);
        images.push(image);
    }
    sizes.connect_selected_notify(move |sizes| {
        let size = SIZES[sizes.selected() as usize];
        for image in &images {
            image.set_pixel_size(size);
        }
        println!("Icon size = {size}");
    });
    section.append(&grid);
    section
}

fn note_page() -> (gtk::Box, gtk::Entry, gtk::Button) {
    let page = gtk::Box::new(Vertical, 0);
    let actions = gtk::Box::new(Horizontal, 8);
    actions.add_css_class("a5os-toolbar");
    let back = a5os_ui::button("go-previous-symbolic", "Return to gallery");
    actions.append(&back);
    actions.append(&gtk::Label::new(Some("Temporary note")));
    page.append(&actions);
    let content = gtk::Box::new(Vertical, 12);
    content.add_css_class("a5os-page");
    let card = gtk::Box::new(Vertical, 12);
    card.add_css_class("a5os-card");
    let label = gtk::Label::builder()
        .label("Untitled")
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(["a5os-heading"])
        .build();
    let entry = gtk::Entry::builder().placeholder_text("Note title").build();
    entry.update_property(&[Property::Label("Note title")]);
    card.append(&label);
    entry.connect_changed(move |entry| {
        let title = entry.text();
        label.set_text(if title.is_empty() { "Untitled" } else { &title });
    });
    card.append(&entry);
    content.append(&card);
    page.append(&content);
    (page, entry, back)
}

fn show(app: &adw::Application) {
    if let Some(window) = app.active_window() {
        window.present();
        return;
    }
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("A5OS Gallery")
        .default_width(920)
        .default_height(610)
        .build();
    a5os_ui::style_window(&window);
    let header = a5os_ui::header("Gallery");
    let style = adw::StyleManager::default();
    let dark = a5os_ui::button(
        if style.is_dark() {
            "weather-clear-symbolic"
        } else {
            "weather-clear-night-symbolic"
        },
        "Switch appearance",
    );
    println!("Dark = {}", style.is_dark());
    println!("High contrast = {}", style.is_high_contrast());
    println!(
        "Animations = {}",
        window.settings().is_gtk_enable_animations()
    );
    let home = gtk::Box::new(Vertical, 24);
    home.add_css_class("a5os-page");
    home.append(&landscape(&style));
    home.append(&icons());
    dark.connect_clicked(move |button| {
        let light = style.is_dark();
        style.set_color_scheme(if light {
            adw::ColorScheme::ForceLight
        } else {
            adw::ColorScheme::ForceDark
        });
        button.set_icon_name(if light {
            "weather-clear-night-symbolic"
        } else {
            "weather-clear-symbolic"
        });
        println!("Dark = {}", style.is_dark());
    });
    header.pack_start(&dark);
    let menu = a5os_ui::menu_button("open-menu-symbolic", "Gallery menu");
    let model = gio::Menu::new();
    model.append(Some("New Note"), Some("win.new"));
    model.append(Some("Show Empty State"), Some("win.empty"));
    model.append(Some("Show Error"), Some("win.error"));
    menu.set_menu_model(Some(&model));
    menu.set_primary(true);
    header.pack_end(&menu);

    let stack = gtk::Stack::builder()
        .vexpand(true)
        .vhomogeneous(false)
        .hhomogeneous(false)
        .transition_type(gtk::StackTransitionType::Crossfade)
        .transition_duration(160)
        .build();
    let trial = gtk::Box::new(Horizontal, 12);
    trial.add_css_class("a5os-card");
    let text = gtk::Box::new(Vertical, 4);
    text.set_hexpand(true);
    text.append(
        &gtk::Label::builder()
            .label("Temporary note")
            .wrap(true)
            .xalign(0.0)
            .css_classes(["a5os-section"])
            .build(),
    );
    text.append(
        &gtk::Label::builder()
            .label("Try typing a title, then discard your changes.")
            .wrap(true)
            .xalign(0.0)
            .css_classes(["a5os-muted"])
            .build(),
    );
    trial.append(&text);
    let new = a5os_ui::primary_button("New Note");
    new.set_valign(Align::Center);
    new.set_action_name(Some("win.new"));
    trial.append(&new);
    home.append(&trial);
    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&home)
        .build();
    stack.add_named(&scroll, Some("home"));

    let empty = a5os_ui::empty_state(
        "document-edit-symbolic",
        "No notes yet",
        "Notes stay in this window until you close it.",
    );
    let done = gtk::Button::with_label("Back to Gallery");
    done.set_halign(Align::Center);
    empty.append(&done);
    stack.add_named(&empty, Some("empty"));

    let (page, entry, back) = note_page();
    stack.add_named(&page, Some("note"));
    let footer = gtk::Label::builder()
        .label("Changes stay in this window")
        .xalign(0.0)
        .wrap(true)
        .css_classes(["a5os-status", "a5os-muted"])
        .build();
    let root = adw::ToolbarView::new();
    root.add_top_bar(&header);
    root.set_content(Some(&stack));
    root.add_bottom_bar(&footer);
    window.set_content(Some(&root));

    for (name, target, focus) in [
        ("new", "note", entry.clone().upcast::<gtk::Widget>()),
        ("empty", "empty", done.clone().upcast::<gtk::Widget>()),
    ] {
        let action = gio::SimpleAction::new(name, None);
        action.connect_activate(glib::clone!(
            #[weak]
            stack,
            #[weak]
            focus,
            move |_, _| {
                stack.set_visible_child_name(target);
                focus.grab_focus();
                println!("Opened {target}");
            }
        ));
        window.add_action(&action);
        stack.connect_visible_child_name_notify(move |stack| {
            action.set_enabled(stack.visible_child_name().as_deref() == Some("home"));
        });
    }
    app.set_accels_for_action("win.new", &["<Control>n"]);
    let error = gio::SimpleAction::new("error", None);
    error.connect_activate(glib::clone!(
        #[weak]
        window,
        move |_, _| {
            let dialog = a5os_ui::error_dialog(
                "Couldn’t open the note",
                "“Maps & routes.txt” has moved. Choose the file again.",
            );
            dialog.connect_response(None, |_, response| println!("Error response = {response}"));
            dialog.present(Some(&window));
        }
    ));
    window.add_action(&error);
    app.set_accels_for_action("win.error", &["<Control>e"]);
    let return_home = glib::clone!(
        #[weak]
        stack,
        #[weak]
        new,
        #[weak]
        entry,
        move || {
            entry.set_text("");
            stack.set_visible_child_name("home");
            new.grab_focus();
            println!("Returned home");
        }
    );
    done.connect_clicked(glib::clone!(
        #[strong]
        return_home,
        move |_| return_home()
    ));
    back.connect_clicked(glib::clone!(
        #[weak]
        window,
        #[weak]
        entry,
        move |_| {
            if entry.text_length() == 0 {
                return_home();
                return;
            }
            let dialog =
                a5os_ui::confirm_discard("Discard this note?", "The temporary title will be lost.");
            dialog.connect_response(
                None,
                glib::clone!(
                    #[strong]
                    return_home,
                    move |_, response| {
                        println!("Response = {response}");
                        if response == "discard" {
                            return_home();
                        }
                    }
                ),
            );
            dialog.present(Some(&window));
        }
    ));
    entry.connect_activate(glib::clone!(
        #[weak]
        back,
        move |entry| {
            println!("Entry length = {}", entry.text_length());
            back.grab_focus();
        }
    ));
    window.present();
    new.grab_focus();
}
