use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, RichText};
use egui_kittest::Harness;

const SAMPLES: &[(&str, &str)] = &[
    ("joined letters", "بريد ورق للحلول الذكية"),
    ("lam-alef", "لا الأعمال الإدارة الآن"),
    ("diacritics", "مُحَمَّدٌ رَسُولٌ العَرَبِيَّةُ"),
    ("mixed line", "تم تسليم المرحلة Phase 2 يوم 14/11"),
    ("digits", "CT-2026-114 ١٬٤٥٧٬٦٠٠"),
    ("e-mail", "أرسل إلى info@example.com اليوم"),
    ("folders", "صندوق الوارد · المرسلة · المسودات · المحذوفات"),
    ("credit", "عارف أبورويس، شركة ورق للحلول الذكية"),
];

#[test]
fn arabic() {
    let mut fonts = FontDefinitions::default();
    let inter: &[u8] = include_bytes!("../fonts/Inter-Regular.ttf");
    let plex: &[u8] = include_bytes!("../fonts/IBMPlexSansArabic-400.ttf");
    fonts.font_data.insert("inter".into(), Arc::new(FontData::from_static(inter)));
    fonts.font_data.insert("plex".into(), Arc::new(FontData::from_static(plex)));
    for kind in [FontFamily::Proportional, FontFamily::Monospace] {
        let family = fonts.families.entry(kind).or_default();
        family.insert(0, "inter".into());
        family.insert(1, "plex".into());
    }

    // egui is built here without its own fonts, so no text may be laid out before ours are installed.
    let mut fonts = Some(fonts);
    let mut harness = Harness::builder()
        .with_size(egui::vec2(640.0, 440.0))
        .with_pixels_per_point(2.0)
        .wgpu()
        .build_ui(move |ui| {
            if let Some(fonts) = fonts.take() {
                ui.ctx().set_theme(egui::Theme::Light);
                ui.ctx().set_fonts(fonts);
                return;
            }
            for (what, text) in SAMPLES {
                ui.label(RichText::new(*what).size(11.0).weak());
                ui.label(RichText::new(*text).size(22.0));
            }
        });
    harness.run();
    harness.run();
    harness.render().expect("render").save("arabic.png").expect("save");
}
