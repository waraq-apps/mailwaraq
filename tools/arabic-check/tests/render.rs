use std::sync::Arc;

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, Galley, RichText, text::CCursor};
use egui_kittest::Harness;

const WRAPPED: &str = "أرسل فريق العمل التقرير النهائي إلى العميل (نسخة Final v2) بقيمة ١٬٤٥٧٬٦٠٠ ريال، ثم طلب مراجعة الملف project-plan.pdf قبل يوم 14/11. نرجو الرد خلال يومين؟";

const SAMPLES: &[(&str, &str)] = &[
    ("joined letters", "بريد ورق للحلول الذكية"),
    ("lam-alef", "لا الأعمال الإدارة الآن"),
    ("diacritics", "مُحَمَّدٌ رَسُولٌ العَرَبِيَّةُ"),
    ("mixed line", "تم تسليم المرحلة Phase 2 يوم 14/11"),
    ("digits", "CT-2026-114 ١٬٤٥٧٬٦٠٠"),
    ("Arabic-Indic digits alone", "١٬٤٥٧٬٦٠٠"),
    ("e-mail", "أرسل إلى info@example.com اليوم"),
    ("parentheses", "(قرار رقم 5)."),
    ("punctuation", "هل وصل الملف؟ نعم، وصل: «العقد» [نسخة 3]!"),
    ("left-to-right base", "Hello مرحبا بكم world (اختبار) 12:30"),
    ("folders", "صندوق الوارد · المرسلة · المسودات · المحذوفات"),
    ("credit", "عارف أبورويس، شركة ورق للحلول الذكية"),
];

/// The characters of a row as seen from left to right.
fn visual(row: &egui::epaint::text::Row) -> String {
    // A ligature or an accented letter is one drawn glyph followed by zero-width ones.
    let mut clusters: Vec<(f32, String)> = Vec::new();
    for glyph in &row.glyphs {
        match clusters.last_mut() {
            Some((_, text)) if glyph.advance_width == 0.0 => text.push(glyph.chr),
            _ => clusters.push((glyph.pos.x, glyph.chr.to_string())),
        }
    }
    clusters.sort_by(|a, b| a.0.total_cmp(&b.0));
    clusters
        .into_iter()
        .map(|(_, text)| if text.chars().count() > 1 { rev(&text) } else { text })
        .collect()
}

fn rev(s: &str) -> String {
    s.chars().rev().collect()
}

fn layout(ctx: &egui::Context, text: &str, width: f32) -> Arc<Galley> {
    ctx.fonts_mut(|f| f.layout(text.to_owned(), FontId::proportional(22.0), Color32::BLACK, width))
}

/// Every character has a glyph, in logical order, and no cursor operation panics.
fn check_cursors(galley: &Galley, text: &str) {
    let logical: String = galley.rows.iter().map(|r| r.text()).collect();
    assert_eq!(logical, text.replace('\n', ""), "glyphs are not in logical order");
    for i in 0..=text.chars().count() {
        let cursor = CCursor::new(i);
        let rect = galley.pos_from_cursor(cursor);
        assert!(rect.min.x.is_finite());
        galley.cursor_from_pos(rect.center().to_vec2());
        galley.cursor_up_one_row(&cursor, None);
        galley.cursor_down_one_row(&cursor, None);
        galley.cursor_end_of_row(&cursor);
        galley.cursor_begin_of_row(&cursor);
    }
}

fn check_order(ctx: &egui::Context) {
    let expect = |text: &str, wanted: String| {
        let galley = layout(ctx, text, f32::INFINITY);
        assert_eq!(galley.rows.len(), 1);
        assert_eq!(visual(&galley.rows[0]), wanted, "visual order of {text:?}");
        check_cursors(&galley, text);
    };

    expect("١٬٤٥٧٬٦٠٠", "١٬٤٥٧٬٦٠٠".to_owned());
    expect("CT-2026-114 ١٬٤٥٧٬٦٠٠", "CT-2026-114 ١٬٤٥٧٬٦٠٠".to_owned());
    expect(
        "تم تسليم المرحلة Phase 2 يوم 14/11",
        format!("14/11 {} Phase 2 {} {} {}", rev("يوم"), rev("المرحلة"), rev("تسليم"), rev("تم")),
    );
    expect(
        "أرسل إلى info@example.com اليوم",
        format!("{} info@example.com {} {}", rev("اليوم"), rev("إلى"), rev("أرسل")),
    );
    // The characters are the logical ones: the mirrored "(" on the right is drawn as ")".
    expect("(قرار رقم 5).", format!(".)5 {} {}(", rev("رقم"), rev("قرار")));
    expect("Hello مرحبا بكم world", format!("Hello {} world", rev("مرحبا بكم")));
    // Left-to-right text stays as typed.
    expect("Plain text (v2), 14/11.", "Plain text (v2), 14/11.".to_owned());

    // Wrapped right-to-left rows read from the right, row after row.
    let galley = layout(ctx, WRAPPED, 300.0);
    assert!(galley.rows.len() > 2, "did not wrap");
    check_cursors(&galley, WRAPPED);
    let arabic = |c: char| ('\u{0621}'..='\u{064A}').contains(&c);
    for row in &galley.rows {
        let text = row.text();
        let seen = visual(row);
        println!("row: {text:?} -> {seen:?}");
        let first = text.trim().chars().next().unwrap();
        let last = text.trim().chars().last().unwrap();
        if arabic(first) {
            assert_eq!(seen.trim().chars().last(), Some(first), "row {text:?}");
        }
        if arabic(last) {
            assert_eq!(seen.trim().chars().next(), Some(last), "row {text:?}");
        }
    }

    // Elided, multi-line and empty text must lay out too.
    for text in ["سطر أول\nsecond line\n\nسطر (ثالث) 3", "\u{200F}", "مُ", "لا"] {
        for width in [1.0, 40.0, f32::INFINITY] {
            check_cursors(&layout(ctx, text, width), text);
        }
    }
    let mut job = egui::text::LayoutJob::simple_singleline(WRAPPED.to_owned(), FontId::proportional(22.0), Color32::BLACK);
    job.wrap.max_width = 200.0;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let elided = ctx.fonts_mut(|f| f.layout_job(job));
    assert!(elided.elided);
    assert_eq!(visual(&elided.rows[0]).chars().next(), Some('…'), "the ellipsis ends a right-to-left row on the left");
}

/// A right-to-left paragraph starts at the right, and its caret moves leftwards.
fn check_alignment_and_caret(ctx: &egui::Context) {
    // Two paragraphs of different lengths: both end flush at the right edge of the wider one.
    let galley = layout(ctx, "صندوق الوارد وكل الرسائل الجديدة اليوم\nمرحبا", 1000.0);
    assert_eq!(galley.rows.len(), 2);
    let right = |i: usize| galley.rows[i].pos.x + galley.rows[i].size.x;
    assert!((right(0) - right(1)).abs() < 1.0, "right edges {} and {}", right(0), right(1));
    assert!(galley.rows[1].pos.x > 1.0, "the short paragraph is not moved to the right");

    // A left-to-right paragraph still starts at the left.
    let galley = layout(ctx, "a much longer left-to-right line\nshort", 1000.0);
    assert!(galley.rows[1].pos.x.abs() < 1.0);

    let text = "مرحبا";
    let galley = layout(ctx, text, f32::INFINITY);
    let x: Vec<f32> = (0..=text.chars().count()).map(|i| galley.pos_from_cursor(CCursor::new(i)).min.x).collect();
    println!("caret x: {x:?}");
    let row = &galley.rows[0];
    assert!((x[0] - (row.pos.x + row.size.x)).abs() < 1.5, "the caret before the first letter is on the right: {x:?}");
    assert!((x[x.len() - 1] - row.pos.x).abs() < 1.5, "the caret after the last letter is on the left: {x:?}");
    assert!(x.windows(2).all(|w| w[1] < w[0]), "the caret moves leftwards: {x:?}");
}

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
        .with_size(egui::vec2(640.0, 940.0))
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
            ui.label(RichText::new("underline and background").size(11.0).weak());
            ui.label(RichText::new("راجع الملف report.pdf اليوم").size(22.0).underline());
            ui.label(RichText::new("راجع الملف report.pdf اليوم").size(22.0).background_color(Color32::YELLOW));
            ui.label(RichText::new("wrapped, 300 points").size(11.0).weak());
            ui.scope(|ui| {
                ui.set_max_width(300.0);
                ui.add(egui::Label::new(RichText::new(WRAPPED).size(22.0)).wrap());
            });
        });
    harness.run();
    harness.run();
    // The picture first, so that there is one to look at when an assertion fails.
    harness.render().expect("render").save("arabic.png").expect("save");
    check_order(&harness.ctx);
    check_alignment_and_caret(&harness.ctx);
}
