//! ranger's look: its brand, and the few words its pages use to ask the palette for a colour.
//!
//! The palette, the type scale, the spacing and the radii are [`vn_ui::theme`]'s; an
//! application supplies its name, its sentence, its accent family, its mark inlay and the
//! geometry it was measured against. That is a value, not a file, so there is nothing to keep
//! in step by hand.
//!
//! The accessors below are not a second palette: each one is the kit's own value under the
//! name this application's pages already read it by (`ok`, `warn`, `danger`, `ember`). They
//! take the `Ui` because that is where the context is, and a page that asks for a colour has
//! one.

use egui::{Color32, Ui};

use crate::theme::{self, Accent, Brand, Geometry, Mark, Palette};
use crate::widgets;

/// The label size of a quiet control: a little smaller than the suite's button text.
///
/// A control that lives on the top bar or inside a notice has to stay beside the page's
/// prose, not above it. This is the one place the type scale steps below micro (11).
pub const QUIET_TEXT: f32 = 10.5;

/// ranger's identity.
///
/// The tagline names the three jobs. The accent and the mark are the suite's ember — the
/// colour inside ranger's crystal — and the geometry is the app-core v0.8.0 window: a
/// 264-point rail, a 58-point top bar, and a 1400 × 900 starting window.
pub const BRAND: Brand = Brand {
    name: "ranger",
    tagline: "Cleaner, checker and scout.",
    accent: Accent::EMBER,
    mark: Mark::EMBER,
    geometry: Geometry {
        radius: 6,
        radius_small: 4,
        sidebar_width: 264.0,
        content_margin: 20.0,
        content_max_width: 1_440.0,
        window_start: [1_400.0, 900.0],
        window_min: [980.0, 740.0],
        top_bar: 58.0,
        rail_row: 44.0,
        rail_foot: 64.0,
    },
};

/// The palette in force, read from the context the page is drawing on.
#[must_use]
pub fn palette(ui: &Ui) -> Palette {
    theme::palette(ui.ctx())
}

/// Muted text: captions and hints.
#[must_use]
pub fn muted(ui: &Ui) -> Color32 {
    palette(ui).text_3
}

/// A card's hairline.
#[must_use]
pub fn border(ui: &Ui) -> Color32 {
    palette(ui).border
}

/// Give the controls drawn in this scope the quiet treatment.
///
/// egui's built-in dark theme fills a secondary button grey; app-core's palette has no grey
/// in it. A quiet control is the app-core surface colours on hover only — text at rest,
/// `surface_2` while pointed at, `surface_3` while held or open — and its label carries the
/// affordance. Use it for the top bar's menu buttons and for a warning card's dismiss.
pub fn quiet_controls(ui: &mut Ui) {
    let palette = palette(ui);
    let widgets = &mut ui.style_mut().visuals.widgets;
    widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    widgets.hovered.weak_bg_fill = palette.surface_2;
    widgets.active.weak_bg_fill = palette.surface_3;
    widgets.open.weak_bg_fill = palette.surface_3;
    widgets.inactive.bg_stroke = egui::Stroke::NONE;
    widgets.hovered.bg_stroke = egui::Stroke::NONE;
    widgets.active.bg_stroke = egui::Stroke::NONE;
    widgets.open.bg_stroke = egui::Stroke::NONE;
    widgets.inactive.fg_stroke = egui::Stroke::new(1.0, palette.text_2);
    widgets.hovered.fg_stroke = egui::Stroke::new(1.0, palette.text);
    widgets.active.fg_stroke = egui::Stroke::new(1.0, palette.text);
    widgets.open.fg_stroke = egui::Stroke::new(1.0, palette.text);
    ui.style_mut()
        .text_styles
        .insert(egui::TextStyle::Button, egui::FontId::proportional(QUIET_TEXT));
}

/// Point egui's own widgets at app-core's surface colours.
///
/// `vn_ui::theme` paints the suite's widgets from its palette, but the `weak_bg_fill` that
/// a plain `ui.button`, `ComboBox` or `Checkbox` reads stays at egui's built-in neutral
/// grey. That is the grey on the old Settings buttons and the sort menu. Replacing those
/// fills with the palette's surface steps makes a raw egui control sit in the same colour
/// world as the suite's `widgets::button`.
///
/// The shell re-applies the theme itself when the light/dark choice changes, so the caller
/// applies this again after that; it is two style writes and cheap.
pub fn apply_button_surfaces(ctx: &egui::Context) {
    let palette = theme::palette(ctx);
    ctx.all_styles_mut(|style| {
        let widgets = &mut style.visuals.widgets;
        widgets.inactive.weak_bg_fill = palette.surface;
        widgets.hovered.weak_bg_fill = palette.surface_2;
        widgets.active.weak_bg_fill = palette.surface_3;
        widgets.open.weak_bg_fill = palette.surface_3;
        widgets.inactive.bg_stroke = egui::Stroke::new(1.0, palette.border_2);
        widgets.hovered.bg_stroke = egui::Stroke::new(1.0, palette.accent_border);
        widgets.active.bg_stroke = egui::Stroke::new(1.0, palette.accent_border);
        widgets.open.bg_stroke = egui::Stroke::new(1.0, palette.border_2);
    });
}

/// The surface a card is drawn on.
#[must_use]
pub fn surface(ui: &Ui) -> Color32 {
    palette(ui).surface
}

/// Good news.
#[must_use]
pub fn ok(ui: &Ui) -> Color32 {
    palette(ui).ok
}

/// Something a person should look at.
#[must_use]
pub fn warn(ui: &Ui) -> Color32 {
    palette(ui).warn
}

/// Something is wrong, or a signature matched.
#[must_use]
pub fn danger(ui: &Ui) -> Color32 {
    palette(ui).danger
}

/// The ember fill: the selected row's rail and the primary button.
#[must_use]
pub fn accent(ui: &Ui) -> Color32 {
    palette(ui).accent
}

/// Text and icons placed on an ember fill.
#[must_use]
pub fn accent_fg(ui: &Ui) -> Color32 {
    palette(ui).accent_fg
}

/// A bordered row inside a card, for a list of things a person can act on.
pub fn row<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let palette = palette(ui);
    egui::Frame::new()
        .fill(palette.surface_2)
        .corner_radius(theme::radius_small())
        .inner_margin(egui::Margin::symmetric(10, 8))
        .outer_margin(egui::Margin {
            bottom: 6,
            ..egui::Margin::ZERO
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// One definition: a quiet key and its monospaced value, as ranger's detail panels read.
pub fn key_value(ui: &mut Ui, key: &str, value: &str) {
    // The kit's definition list is the suite's shape for this; a single row is a list of one.
    widgets::defs(
        ui,
        &[widgets::Def {
            label: key,
            value,
            small: None,
        }],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_brand_names_the_application_and_keeps_its_sentence() {
        assert_eq!(BRAND.name, "ranger");
        assert_eq!(BRAND.tagline, "Cleaner, checker and scout.");
    }

    #[test]
    fn the_accent_and_the_mark_are_the_same_family() {
        // An ember accent beside a teal crystal would read as two products in one bar.
        assert_eq!(BRAND.accent, Accent::EMBER);
        assert_eq!(BRAND.mark, Mark::EMBER);
    }

    #[test]
    fn the_geometry_is_the_window_the_application_was_measured_against() {
        assert_eq!(BRAND.geometry.sidebar_width, 264.0);
        assert_eq!(BRAND.geometry.top_bar, 58.0);
        assert_eq!(BRAND.geometry.window_min, [980.0, 740.0]);
    }
}
