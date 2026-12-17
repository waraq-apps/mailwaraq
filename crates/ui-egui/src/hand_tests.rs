// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every clickable control shows the hand (design gate, item 11): a button, a link-like label, a
//! check box and a control drawn by hand with only a click sense, light and dark.

use egui::{CursorIcon, Event, PointerButton, Pos2, RawInput, Sense, Theme};

/// One frame with the pointer at `at` (None: nowhere); gives the rectangles drawn and the cursor.
fn frame(ctx: &egui::Context, at: Option<Pos2>) -> (Vec<egui::Rect>, CursorIcon) {
    let mut rects = Vec::new();
    let mut input = RawInput { screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(400.0, 300.0))), ..Default::default() };
    if let Some(p) = at {
        input.events.push(Event::PointerMoved(p));
    }
    let out = ctx.run_ui(input, |ui| {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            rects.push(ui.button("Send").rect);
            rects.push(ui.checkbox(&mut true, "Remember").rect);
            let (r, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), Sense::click());
            rects.push(r);
            rects.push(ui.link("waraqapps.com").rect);
        });
    });
    let _ = PointerButton::Primary;
    let mut out = out;
    out.textures_delta.clear();
    (rects, out.platform_output.cursor_icon)
}

#[test]
fn clickable_controls_show_the_hand() {
    for theme in [Theme::Light, Theme::Dark] {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, if theme == Theme::Dark { egui::ThemePreference::Dark } else { egui::ThemePreference::Light }, &Default::default());
        let (rects, _) = frame(&ctx, None);
        let _ = frame(&ctx, None);
        for (i, r) in rects.iter().enumerate() {
            let _ = frame(&ctx, Some(r.center()));
            let (_, cursor) = frame(&ctx, Some(r.center()));
            assert_eq!(cursor, CursorIcon::PointingHand, "{theme:?}: control {i} shows the hand");
        }
    }
}
