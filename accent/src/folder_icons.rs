//! Shared with the A5OS GTK clients. GTK merges same-named themes across
//! search paths, and refreshes existing GIcons when the path changes.
use gtk::{gdk, gio, glib, prelude::*};
use std::path::PathBuf;

pub fn install(display: &gdk::Display, prefs: &gio::Settings) {
    let theme = gtk::IconTheme::for_display(display);
    let system = glib::system_data_dirs();
    let Some(base) = theme.search_path().into_iter().find(|path| {
        system.iter().any(|dir| dir.join("icons") == *path) && path.join("A5OS/accents").is_dir()
    }) else {
        return;
    };
    let root = base.join("A5OS/accents");
    let update = move |prefs: &gio::Settings| {
        let name = prefs.string("accent-color");
        let paths = theme.search_path();
        let mut next = paths.clone();
        next.retain(|path| path.parent() != Some(&root));
        // Insert beside the system icons so personal overrides still win.
        // Orange is the original artwork in the main theme.
        if name != "orange"
            && let Some(index) = next.iter().position(|path| *path == base)
        {
            next.insert(index, root.join(name.as_str()));
        }
        if next != paths {
            theme.set_search_path(&next.iter().map(PathBuf::as_path).collect::<Vec<_>>());
        }
    };
    update(prefs);
    prefs.connect_changed(Some("accent-color"), move |prefs, _| update(prefs));
}
