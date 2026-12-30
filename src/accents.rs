//! Horizon colors use the existing GNOME preference so other apps follow the
//! same hue. The solid and pastel shades carry white and dark ink respectively.
use crate::ACCENTS;
use a5os_accent::folder_icons;
use adw::prelude::*;
use gtk::{gio, glib};
use std::fmt::Write;

fn stylesheet(name: &str, dark: bool) -> String {
    let mut css = String::new();
    for (key, day, dusk) in ACCENTS {
        let color = if dark { dusk } else { day };
        let ink = if dark { "#17171f" } else { "#ffffff" };
        writeln!(
            css,
            ".a5os button.swatch.{key} {{ background: {color}; color: {ink}; }}"
        )
        .unwrap();
        if key == name {
            writeln!(
                css,
                "window.a5os {{ --accent-bg-color: {color}; --accent-color: {color};
                  --accent-fg-color: {ink}; --a5os-tint: {dusk}; --a5os-focus: {color};
                  --a5os-sunset: {color}; }}"
            )
            .unwrap();
        }
    }
    css
}

pub(super) fn install(display: &gtk::gdk::Display, style: &adw::StyleManager) {
    let provider = gtk::CssProvider::new();
    gtk::style_context_add_provider_for_display(
        display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION - 1,
    );
    let prefs = gio::Settings::new("org.gnome.desktop.interface");
    folder_icons::install(display, &prefs);
    let refresh = move |prefs: &gio::Settings, style: &adw::StyleManager| {
        let css = if style.is_high_contrast() {
            // Keep the swatches identifiable, leave the rest to the contrast theme.
            stylesheet("", style.is_dark())
        } else {
            stylesheet(&prefs.string("accent-color"), style.is_dark())
        };
        provider.load_from_string(&css);
    };
    refresh(&prefs, style);
    let update = refresh.clone();
    prefs.connect_changed(
        Some("accent-color"),
        glib::clone!(
            #[weak]
            style,
            move |prefs, _| update(prefs, &style)
        ),
    );
    let update = move |style: &adw::StyleManager| refresh(&prefs, style);
    style.connect_dark_notify(update.clone());
    style.connect_high_contrast_notify(update);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swatches_and_actions_have_contrast_in_both_schemes() {
        fn luminance(hex: &str) -> f64 {
            [0.2126, 0.7152, 0.0722]
                .iter()
                .enumerate()
                .map(|(i, weight)| {
                    let start = 1 + 2 * i;
                    let v = u8::from_str_radix(&hex[start..start + 2], 16).unwrap() as f64 / 255.0;
                    weight
                        * if v <= 0.04045 {
                            v / 12.92
                        } else {
                            ((v + 0.055) / 1.055).powf(2.4)
                        }
                })
                .sum()
        }
        for (name, day, dusk) in ACCENTS {
            assert!(1.05 / (luminance(day) + 0.05) >= 4.5, "{name}");
            assert!(
                (luminance(dusk) + 0.05) / (luminance("#17171f") + 0.05) >= 4.5,
                "{name}"
            );
            for (dark, color) in [(true, dusk), (false, day)] {
                assert!(stylesheet(name, dark).contains(&format!("--accent-bg-color: {color};")));
            }
        }
        assert!(!stylesheet("", true).contains("--accent-bg-color"));
    }
}
