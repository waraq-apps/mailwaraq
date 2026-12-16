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

/// Where `r`, laid out left to right inside `frame`, is once the frame is mirrored: what a
/// hand-painted row asks the pointer about. `r` itself when the window reads left to right.
pub fn flip(frame: egui::Rect, r: egui::Rect) -> egui::Rect {
    if !is_rtl() {
        return r;
    }
    let sum = frame.min.x + frame.max.x;
    egui::Rect::from_min_max(egui::pos2(sum - r.max.x, r.min.y), egui::pos2(sum - r.min.x, r.max.y))
}

/// The start of what [`mirror_since`] mirrors: the next shape of this layer.
pub fn mark(painter: &egui::Painter) -> usize {
    let layer = painter.layer_id();
    painter.ctx().graphics(|g| g.get(layer).map_or(0, |list| list.all_entries().len()))
}

/// Mirrors what was painted since `mark` about the middle of `frame`, so that a row painted by
/// hand left to right reads from the right: shapes are reflected, while text and pictures only
/// change place. Nothing when the window reads left to right.
pub fn mirror_since(painter: &egui::Painter, mark: usize, frame: egui::Rect) {
    if is_rtl() {
        reflect_since(painter, mark, frame);
    }
}

/// [`mirror_since`], whatever the language.
pub fn reflect_since(painter: &egui::Painter, mark: usize, frame: egui::Rect) {
    let layer = painter.layer_id();
    let sum = frame.min.x + frame.max.x;
    painter.ctx().graphics_mut(|g| {
        g.entry(layer).mutate_since(mark, |clipped| {
            let clip = clipped.clip_rect;
            // A clip inside the frame moves with its content; a wider one stays.
            if clip.min.x >= frame.min.x - 0.5 && clip.max.x <= frame.max.x + 0.5 {
                clipped.clip_rect = reflect_rect(clip, sum);
            }
            reflect(&mut clipped.shape, sum);
        });
    });
}

fn reflect_rect(r: egui::Rect, sum: f32) -> egui::Rect {
    egui::Rect::from_min_max(egui::pos2(sum - r.max.x, r.min.y), egui::pos2(sum - r.min.x, r.max.y))
}

fn reflect(shape: &mut egui::Shape, sum: f32) {
    use egui::Shape;
    let flip = |p: &mut egui::Pos2| p.x = sum - p.x;
    match shape {
        Shape::Vec(shapes) => shapes.iter_mut().for_each(|s| reflect(s, sum)),
        Shape::Circle(c) => flip(&mut c.center),
        Shape::Ellipse(e) => flip(&mut e.center),
        Shape::LineSegment { points, .. } => points.iter_mut().for_each(flip),
        Shape::Path(path) => {
            path.points.iter_mut().for_each(flip);
            // (Keep the winding the tessellator expects.)
            path.points.reverse();
        }
        Shape::Rect(r) => {
            r.rect = reflect_rect(r.rect, sum);
            let c = &mut r.corner_radius;
            std::mem::swap(&mut c.nw, &mut c.ne);
            std::mem::swap(&mut c.sw, &mut c.se);
            r.angle = -r.angle;
        }
        Shape::Text(t) => {
            // The words keep their own order; only where they stand changes.
            let shown = t.galley.rect;
            t.pos.x = sum - t.pos.x - shown.min.x - shown.max.x;
        }
        Shape::Mesh(mesh) => {
            let textured = mesh.texture_id != egui::TextureId::default();
            let bounds = mesh.calc_bounds();
            let mesh = std::sync::Arc::make_mut(mesh);
            for v in &mut mesh.vertices {
                // A picture moves whole; a drawn mesh is reflected.
                v.pos.x = if textured { v.pos.x + sum - bounds.min.x - bounds.max.x } else { sum - v.pos.x };
            }
        }
        Shape::QuadraticBezier(b) => b.points.iter_mut().for_each(flip),
        Shape::CubicBezier(b) => b.points.iter_mut().for_each(flip),
        _ => {}
    }
}
