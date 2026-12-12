//! Farbthema der Oberfläche – dieselben Werte wie das `Application.Resources`-Feld von `App.xaml`
//! der C#-Fassung: dunkles Paneel, türkise Akzente, helle Schrift.

use egui::{Color32, CornerRadius, FontId, Stroke, TextStyle, Theme, Visuals};

/// Fenstergrund (`WindowBrush`).
pub const WINDOW: Color32 = Color32::from_rgb(0x12, 0x16, 0x1C);

/// Paneelfläche (`PanelBrush`).
pub const PANEL: Color32 = Color32::from_rgb(0x1B, 0x21, 0x29);

/// Knopf- und Kopffläche (`PanelSoftBrush`).
pub const PANEL_SOFT: Color32 = Color32::from_rgb(0x22, 0x2A, 0x34);

/// Linien und Rahmen (`BorderBrush`).
pub const BORDER: Color32 = Color32::from_rgb(0x2E, 0x39, 0x45);

/// Normale Schrift (`TextBrush`).
pub const TEXT: Color32 = Color32::from_rgb(0xE8, 0xED, 0xF2);

/// Gedämpfte Schrift (`MutedBrush`).
pub const MUTED: Color32 = Color32::from_rgb(0x93, 0xA1, 0xAF);

/// Akzentfarbe (`AccentBrush`).
pub const ACCENT: Color32 = Color32::from_rgb(0x38, 0xC6, 0xE4);

/// Geschriebene Zeilen (`OkBrush`).
pub const OK: Color32 = Color32::from_rgb(0x74, 0xD3, 0x94);

/// Anstehende Änderung (`WarnBrush`).
pub const WARN: Color32 = Color32::from_rgb(0xE9, 0xBB, 0x63);

/// Fehler (`ErrorBrush`).
pub const ERROR: Color32 = Color32::from_rgb(0xEA, 0x7A, 0x6D);

/// Übersprungene Zeilen (`SkipBrush`).
pub const SKIP: Color32 = Color32::from_rgb(0x8C, 0x97, 0xA4);

/// Abwechselnde Tabellenzeilen (`AlternatingRowBackground`).
pub const ROW_ALT: Color32 = Color32::from_rgb(0x17, 0x1D, 0x25);

/// Schrift auf akzentfarbigem Grund.
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x08, 0x13, 0x1A);

/// Theme auf den Fensterkontext legen – einmal beim Start, damit die egui-Fenster dieselbe
/// Anmutung bekommen wie das WPF-Fenster.
pub fn apply(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();

    visuals.panel_fill = WINDOW;
    visuals.extreme_bg_color = WINDOW;
    visuals.text_edit_bg_color = Some(PANEL);
    visuals.window_fill = PANEL;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = CornerRadius::same(7);
    visuals.hyperlink_color = ACCENT;
    visuals.warn_fg_color = WARN;
    visuals.error_fg_color = ERROR;
    visuals.grid.striped = true;
    visuals.table.striped = true;

    // Beschriftungen und Linien: Tabellen- und Feldtexte folgen `TextBrush`, Linien `BorderBrush`.
    visuals.widgets.noninteractive.bg_fill = PANEL_SOFT;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    // Knöpfe, Schalter und Felder: weiche Fläche, dünner Rand, Akzent bei Berührung.
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.bg_fill = PANEL_SOFT;
        widget.weak_bg_fill = PANEL_SOFT;
        widget.bg_stroke = Stroke::new(1.0, BORDER);
        widget.fg_stroke = Stroke::new(1.0, TEXT);
        widget.corner_radius = CornerRadius::same(7);
    }

    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.active.bg_fill = ACCENT;
    visuals.widgets.active.weak_bg_fill = ACCENT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, ON_ACCENT);
    visuals.widgets.open.bg_fill = ACCENT;
    visuals.widgets.open.weak_bg_fill = ACCENT;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, ON_ACCENT);

    // Tabelle: Kopf wie die Spaltenköpfe der C#-Fassung, Zeilen mit waagerechten Linien.
    visuals.table.header_fill = PANEL_SOFT;
    visuals.table.header_stroke = Stroke::new(1.0, BORDER);
    visuals.table.row_stroke = Stroke::new(1.0, BORDER);
    visuals.table.outer_stroke = Stroke::new(1.0, BORDER);
    visuals.table.column_stroke = Stroke::new(0.0, BORDER);
    visuals.table.stripe_fill = Some(ROW_ALT);
    visuals.table.hovered_row_fill = Some(PANEL_SOFT);
    visuals.table.selected_row_fill = Some(Color32::from_rgb(0x1F, 0x3A, 0x44));
    visuals.table.resize_stroke = Some(Stroke::new(2.0, ACCENT));
    visuals.table.cell_margin = egui::Margin::symmetric(8, 4);
    visuals.table.corner_radius = CornerRadius::same(0);

    // Maß und Schrift: eguis Vorgabe für „klein“ ist 9 Punkt, und damit werden die Überschriften
    // und Hinweise des Fensters kaum lesbar – wie das WPF-Fenster, das mit 12 bis 14 Punkt arbeitet.
    // Die Abstände wachsen ebenfalls, sonst kleben Radioknöpfe, Schalter und Felder aneinander.
    ctx.all_styles_mut(move |style| {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 4.0);
        style.spacing.interact_size = egui::vec2(24.0, 22.0);

        style.text_styles.insert(TextStyle::Small, FontId::proportional(11.5));
        style.text_styles.insert(TextStyle::Body, FontId::proportional(13.0));
        style.text_styles.insert(TextStyle::Button, FontId::proportional(13.0));
        style.text_styles.insert(TextStyle::Monospace, FontId::monospace(12.5));
    });

    // egui 0.38 kennt eine Ansicht je Grundthema, und ohne Vorgabe gilt das Systemthema. Die
    // Oberfläche schreibt ihre Farben – wie `App.xaml` der C#-Fassung – fest vor, deshalb gilt die
    // eigene Ansicht für beide Grundthemen, und das Fenster bleibt bei Dunkel.
    ctx.set_theme(Theme::Dark);
    ctx.set_visuals_of(Theme::Dark, visuals.clone());
    ctx.set_visuals_of(Theme::Light, visuals);
}
