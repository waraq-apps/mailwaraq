//! A line across the window above the status bar: what is said, then its buttons (the settings
//! file couldn't be read, a message being sent that can be undone, and the like).

use egui::{Ui, vec2};

use crate::MailApp;
use crate::theme::Tokens;
use crate::widgets::primary_button;

/// A line across the window above the status bar: `said`, then its buttons (hit name, label,
/// whether it is the primary one); `pressed` gets the hit name of the one pressed.
pub(crate) fn bar(
    app: &mut MailApp,
    ui: &mut Ui,
    id: &'static str,
    said: &str,
    buttons: &[(&'static str, &str, bool)],
    pressed: impl FnOnce(&mut MailApp, &str),
) {
    let t = Tokens::get(ui.ctx());
    let mut clicked = None;
    // Each button's width, measured, so that the line and the buttons share the row however long
    // the labels are (in another language too).
    let label_font = egui::TextStyle::Button.resolve(ui.style());
    let padding = ui.spacing().button_padding.x * 2.0 + 4.0;
    let widths: Vec<f32> = buttons
        .iter()
        .map(|(_, label, primary)| {
            if *primary {
                crate::widgets::primary_button_width(ui, label)
            } else {
                (ui.painter().layout_no_wrap(label.to_string(), label_font.clone(), t.text).size().x + padding).max(64.0)
            }
        })
        .collect();
    let buttons_wide: f32 = widths.iter().map(|w| w + 10.0).sum();
    // Inside the margins, after the icon.
    let inside = (ui.available_width() - 24.0 - 34.0).max(0.0);
    // Too narrow for the line beside the buttons, or for the line at all (a phone): the line
    // wrapped whole, the buttons below it in as many rows as they need.
    let body = egui::TextStyle::Body.resolve(ui.style());
    let said_wide = ui.painter().layout_no_wrap(said.to_string(), body, t.text).size().x;
    let stacked = (!buttons.is_empty() && inside - buttons_wide < 160.0) || said_wide > inside - buttons_wide;
    let rows = if stacked && !buttons.is_empty() {
        let mut rows = 1;
        let mut used = 0.0;
        for w in &widths {
            if used > 0.0 && used + w > inside + 34.0 {
                rows += 1;
                used = 0.0;
            }
            used += w + 10.0;
        }
        rows
    } else {
        0
    };
    // Stacked, the line is wrapped whole: as many lines as it needs.
    let text_high = if stacked {
        let font = egui::TextStyle::Body.resolve(ui.style());
        ui.painter().layout(said.to_string(), font, t.text, inside.max(40.0)).size().y
    } else {
        0.0
    };
    let height = if stacked { 20.0 + text_high + rows as f32 * 32.0 } else { 40.0 };
    egui::Panel::bottom(id)
        .exact_size(height)
        .show_separator_line(false)
        .frame(egui::Frame::NONE.fill(t.panel).stroke(egui::Stroke::new(1.0, t.border)).inner_margin(egui::Margin {
            left: 12,
            right: 12,
            top: 0,
            bottom: 0,
        }))
        .show(ui, |ui| {
            let line = |ui: &mut Ui| {
                let down = vec2(0.0, if stacked { 0.0 } else { 11.0 });
                // The icon starts the line: at the left edge, or the right in Hebrew.
                let corner = if crate::rtl::is_rtl() { ui.max_rect().right_top() - vec2(18.0, 0.0) } else { ui.cursor().min };
                crate::icons::paint(ui.painter(), egui::Rect::from_min_size(corner + down, vec2(18.0, 18.0)), "info", t.icon, t.accent);
                ui.add_space(24.0);
                if stacked {
                    ui.scope(|ui| {
                        ui.set_max_width(inside.max(40.0));
                        ui.add(egui::Label::new(egui::RichText::new(said).color(t.text)).wrap());
                    });
                    return;
                }
                // (It fits: a longer one is stacked, above.)
                ui.label(egui::RichText::new(said).color(t.text));
            };
            let mut press = |ui: &mut Ui| {
                for (name, label, primary) in buttons {
                    let button =
                        if *primary { primary_button(ui, label, true) } else { ui.add(egui::Button::new(*label).min_size(vec2(64.0, 26.0))) };
                    app.hit.add(name, 0, button.rect);
                    if button.clicked() {
                        clicked = Some(*name);
                    }
                }
            };
            if stacked {
                ui.vertical(|ui| {
                    ui.add_space(8.0);
                    ui.allocate_ui_with_layout(vec2(ui.available_width(), text_high.max(18.0) + 4.0), crate::rtl::row_layout(), |ui| {
                        ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                        line(ui);
                    });
                    ui.add_space(4.0);
                    crate::rtl::line_wrapped(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(10.0, 6.0);
                        press(ui);
                    });
                });
            } else {
                crate::rtl::centered(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                    line(ui);
                    press(ui);
                });
            }
        });
    if let Some(name) = clicked {
        pressed(app, name);
    }
}
