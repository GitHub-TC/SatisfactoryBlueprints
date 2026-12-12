#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod bild;
mod icon;
mod rows;
mod settings;
mod strings;
mod table;
mod theme;

use egui::ViewportBuilder;
use sbpupdowngrade_core::locale;

use crate::settings::Settings;

/// Oberfläche starten: Systemsprache feststellen, gespeicherte Vorgabens laden und, wenn eine
/// Sprache gemerkt wurde, sie anlegen. Fenstergröße und -lage folgen der Einstelldatei.
fn main() -> eframe::Result {
    locale::detect();

    let settings = Settings::load();

    if !settings.language.is_empty() {
        let _ = locale::require(Some(&settings.language));
    }

    let mut viewport = ViewportBuilder::default().with_min_inner_size([1120.0, 620.0]);

    if settings.window_width >= 1120.0 && settings.window_height >= 620.0 {
        viewport = viewport.with_inner_size([settings.window_width, settings.window_height]);
    } else {
        viewport = viewport.with_inner_size([1240.0, 820.0]);
    }

    if settings.window_left >= 0.0 && settings.window_top >= 0.0 {
        viewport = viewport.with_position(egui::pos2(settings.window_left, settings.window_top));
    }

    // Das Fenstericon (Taskleiste, Alt-Tab) kommt aus dem eigenen Quelltext: `icon.rs` trägt die
    // RGBA-Pixel des vorhandenen Icons, generated aus `assets\SbpUpDowngrade-32.png`
    // (`tools\icon-aus-png.ps1`) – deshalb braucht der Bau keine Bildbibliothek.
    viewport = viewport.with_icon(egui::IconData {
        rgba: icon::ICON_RGBA.to_vec(),
        width: icon::ICON_SEITE,
        height: icon::ICON_SEITE,
    });

    let args: Vec<String> = std::env::args().skip(1).collect();

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "SbpUpDowngrade",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, &args, settings)))),
    )
}
