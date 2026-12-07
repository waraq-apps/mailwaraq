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
    let family = fonts.families.entry(FontFamily::Proportional).or_default();
    family.insert(0, "inter".into());
    family.insert(1, "plex".into());

    let mut harness = Harness::builder()
        .with_size(egui::vec2(640.0, 440.0))
        .with_pixels_per_point(2.0)
        .wgpu()
        .build_ui(|ui| {
            for (what, text) in SAMPLES {
                ui.label(RichText::new(*what).size(11.0).weak());
                ui.label(RichText::new(*text).size(22.0));
            }
        });
    harness.ctx.set_theme(egui::Theme::Light);
    harness.ctx.set_fonts(fonts);
    harness.run();
    harness.run();
    harness.render().expect("render").save("arabic.png").expect("save");
}
