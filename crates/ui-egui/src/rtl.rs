// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Right-to-left layout (#1683). One place that mirrors a row (icon, text, controls) when the
//! Layouts are written left to right: with [`egui::Style::right_to_left`] set, egui mirrors them.
//! Only what is painted by hand has to ask which side it starts on.

use egui::{Align, InnerResponse, Layout, Ui};

/// Whether the window's language is written from right to left.
pub fn is_rtl() -> bool {
    crate::i18n::current().is_rtl()
}

/// The layout of a row's cells, tops aligned.
pub fn row_layout() -> Layout {
    Layout::left_to_right(Align::Min)
}

/// A row from the reading edge, like `ui.horizontal_top`.
pub fn row<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    ui.horizontal_top(add)
}

/// A column of lines, like `ui.vertical`.
pub fn column<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    ui.vertical(add)
}

/// The layout of a row of buttons (over a finite width) that ends at the trailing edge, the first
/// added nearest that edge.
pub fn trailing_layout(cross: Align) -> Layout {
    Layout::right_to_left(cross)
}

/// The layout of cells from the leading edge, the first added nearest it.
pub fn leading_layout(cross: Align) -> Layout {
    Layout::left_to_right(cross)
}

/// Lays out `add` where it is.
pub fn body<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    add(ui)
}

/// A line of cells, like `ui.horizontal`.
pub fn line<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    ui.horizontal(add)
}

/// Like `ui.horizontal_centered`.
pub fn centered<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    ui.horizontal_centered(add)
}

/// A line that wraps, like `ui.horizontal_wrapped`.
pub fn line_wrapped<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    ui.horizontal_wrapped(add)
}

/// The x that is `inset` in from `rect`'s reading edge: from the left, or from the right in Hebrew.
pub fn x_at(rect: egui::Rect, inset: f32) -> f32 {
    if is_rtl() { rect.max.x - inset } else { rect.min.x + inset }
}

/// The anchor for text whose reading edge is at the point given to the painter.
pub fn anchor() -> egui::Align2 {
    if is_rtl() { egui::Align2::RIGHT_CENTER } else { egui::Align2::LEFT_CENTER }
}

/// Text anchor for text painted at `rect`'s reading edge: left in English, right in Hebrew.
pub fn start_anchor(rect: egui::Rect) -> (egui::Pos2, egui::Align2) {
    if is_rtl() { (rect.right_center(), egui::Align2::RIGHT_CENTER) } else { (rect.left_center(), egui::Align2::LEFT_CENTER) }
}
