//! The window in Arabic, its default language: drawn on the sample mailbox (never a real
//! account) and saved as pictures to look at. Set `MAILWARAQ_SHOTS_DIR` to keep them.

use std::sync::Arc;

use egui_kittest::Harness;
use mailwaraq_engine::Session;
use mailwaraq_ui_egui::waraq_licence::{
    Config, Licence,
    net::NoNetwork,
    ui::{AppName, Gate},
};
use mailwaraq_ui_egui::{MailApp, Services};
use serde_json::{Value, json};

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;

const MAIL: [(u64, &str, &str); 3] = [
    (
        13,
        "تقرير المشروع النهائي (نسخة Final v2)",
        "السلام عليكم،\n\nأرسل فريق العمل التقرير النهائي إلى العميل بقيمة 1,457,600 ريال، ثم طلب مراجعة الملف project-plan.pdf قبل يوم 14/11.\nنرجو الرد خلال يومين؟\n\nمع التحية،\nورق للحلول الذكية",
    ),
    (12, "دعوة إلى اجتماع التنسيق الأسبوعي", "نلتقي يوم الأحد الساعة 10:00 لمراجعة الأعمال."),
    (11, "Re: عرض الأسعار المحدّث", "مرفق العرض المحدّث بعد الملاحظات."),
];

fn window() -> Harness<'static, MailApp> {
    let mut mailbox = mailwaraq_engine::sample::mailbox(NOW, 0);
    for (id, subject, text) in MAIL {
        if let Ok(m) = mailbox.message_mut(id) {
            m.subject = subject.into();
            m.body.text = text.into();
            m.body.html = None;
        }
    }
    let mut app = MailApp::new(Session::at(mailbox, NOW, 0), Services::default());
    app.autosave = false;
    let mut h = Harness::builder()
        .with_accessibility_check(false)
        .with_size(egui::vec2(1440.0, 900.0))
        .wgpu()
        .build_ui_state(
            |ui, app: &mut MailApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
    h.run_steps(4);
    run(&mut h, "ui.theme", json!({"value": "light"}));
    run(&mut h, "ui.dismissReminder", json!({"all": true}));
    run(&mut h, "view.mail", json!({}));
    run(&mut h, "mail.select", json!({"id": 13}));
    h
}

/// Steps until the licence's first full check has arrived (it is worked out on another thread).
fn settle(h: &mut Harness<'static, MailApp>) {
    for _ in 0..200 {
        h.run_steps(2);
        if h.state().licence.as_ref().is_some_and(Gate::settled) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    h.run_steps(4);
}

fn signed_gate() -> Gate {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use p256::ecdsa::{Signature, SigningKey, signature::Signer};
    use mailwaraq_ui_egui::waraq_licence::token::{b64url, format_day};
    let key = SigningKey::from_slice(&[7u8; 32]).expect("key");
    let point = key.verifying_key().to_encoded_point(false);
    let mut config = Config::new("mail", env!("CARGO_PKG_VERSION"));
    config.data_dir = std::env::temp_dir().join(format!("mw-signed-{}", std::process::id()));
    std::fs::create_dir_all(&config.data_dir).expect("folder");
    config.bypass = false;
    config.test_key = None;
    config.public_key = STANDARD.encode(&point.as_bytes()[1..]);
    let licence = Licence::with_transport(config, Arc::new(NoNetwork));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("clock").as_secs() as i64;
    let today = now.div_euclid(86_400);
    let payload = json!({"v": 1, "sub": "sara@example.com", "name": "سارة أحمد", "deviceId": licence.device_id(),
        "products": {"mail": {"plan": "1y", "start": format_day(today - 200), "end": format_day(today + 75)}},
        "iat": now - 60, "checkBy": null});
    let body = b64url(payload.to_string().as_bytes());
    let signature: Signature = key.sign(body.as_bytes());
    assert!(licence.accept(&format!("{body}.{}", b64url(&signature.to_bytes()))));
    Gate::with_licence(Arc::new(licence), AppName::new("MailWaraq", "بريد ورق"))
}

fn settle_licence(h: &mut Harness<'static, MailApp>) {
    for _ in 0..200 {
        h.run_steps(2);
        if h.state().licence.as_ref().is_some_and(Gate::settled) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    h.run_steps(4);
}

/// A command; one that isn't there or can't run now is said, and the pictures are still taken.
fn run(h: &mut Harness<'static, MailApp>, command: &str, params: Value) {
    if let Err(e) = h.state_mut().execute(command, params) {
        println!("{command}: {e}");
    }
    h.run_steps(6);
}

fn shot(h: &mut Harness<'static, MailApp>, name: &str) {
    h.run_steps(6);
    let picture = h.render().expect("render");
    if let Ok(dir) = std::env::var("MAILWARAQ_SHOTS_DIR") {
        picture.save(std::path::Path::new(&dir).join(format!("{name}.png"))).expect("save");
    }
}

#[test]
fn the_window_is_arabic_and_right_to_left_by_default() {
    let mut h = window();
    assert_eq!(h.state().language().code(), "ar");
    assert!(h.ctx.global_style().right_to_left);
    shot(&mut h, "01-main");

    run(&mut h, "mail.new", json!({}));
    shot(&mut h, "02-compose");

    for (name, command, params) in [
        ("03-dialog-folder-properties", "ui.dialog", json!({"name": "folderProperties"})),
        ("04-dialog-go-to-date", "ui.dialog", json!({"name": "goToDate"})),
        ("05-backstage-options", "ui.backstage", json!({"value": true, "page": "options"})),
        ("06-backstage-info", "ui.backstage", json!({"value": true, "page": "info"})),
        ("07-calendar", "view.calendar", json!({})),
        ("08-people", "view.people", json!({})),
        ("09-tasks", "view.tasks", json!({})),
    ] {
        let mut h = window();
        run(&mut h, command, params);
        shot(&mut h, name);
    }
}

#[test]
fn the_calendar_and_about_are_drawn_in_arabic() {
    for (name, command) in [("10-calendar-day", "view.day"), ("11-calendar-week", "view.week"), ("12-calendar-month", "view.month")] {
        let mut h = window();
        run(&mut h, "view.calendar", json!({}));
        run(&mut h, command, json!({}));
        shot(&mut h, name);
    }
    let mut h = window();
    run(&mut h, "ui.dialog", json!({"name": "about"}));
    shot(&mut h, "13-about");
    use egui_kittest::kittest::Queryable as _;
    h.get_by_label("التراخيص والإشعارات").click();
    shot(&mut h, "14-about-licences");
}

/// The licence as the desktop program sets it, with no network and a folder of its own. `signed`
/// stands in for a licensed computer (no user); otherwise nobody has signed in.
fn gate(signed: bool) -> Gate {
    let mut config = Config::new("mail", env!("CARGO_PKG_VERSION"));
    config.data_dir = std::env::temp_dir().join(format!("mw-licence-{}-{signed}", std::process::id()));
    std::fs::create_dir_all(&config.data_dir).expect("folder");
    config.bypass = signed;
    Gate::with_licence(Arc::new(Licence::with_transport(config, Arc::new(NoNetwork))), AppName::new("MailWaraq", "بريد ورق"))
}

#[test]
fn the_account_page_and_the_lock() {
    // Signed in, not the owner: the library's own window, on a small laptop screen.
    let mut h = window();
    h.set_size(egui::vec2(1366.0, 768.0));
    h.state_mut().licence = Some(signed_gate());
    settle_licence(&mut h);
    h.state_mut().licence.as_mut().expect("gate").open_account();
    h.run_steps(6);
    shot(&mut h, "15-account");
    {
        use egui_kittest::kittest::Queryable as _;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1366.0, 768.0));
        for label in ["إدارة الحساب", "إغلاق", "الخروج من كل برامج ورق"] {
            let at = h.get_by_label(label).rect();
            assert!(screen.contains_rect(at), "{label} is off the screen: {at:?}");
            assert!(at.height() < 60.0, "{label} is stretched: {at:?}");
        }
    }

    let mut h = window();
    h.state_mut().licence = Some(gate(false));
    settle(&mut h);
    assert!(h.state_mut().execute("mail.markRead", json!({"id": 13})).is_err(), "a change ran without a licence");
    let read = h.state_mut().execute("folder.select", json!({"kind": "sent"}));
    assert!(read.is_ok(), "reading is allowed: {read:?}");
    let read = h.state_mut().execute("view.calendar", json!({}));
    assert!(read.is_ok(), "looking is allowed: {read:?}");
    shot(&mut h, "16-sign-in");
    use egui_kittest::kittest::Queryable as _;
    let card = h.get_by_label("تابِع للقراءة فقط");
    card.click();
    shot(&mut h, "17-read-only");
    run(&mut h, "view.mail", json!({}));
    shot(&mut h, "18-read-only-mail");
}


/// The update bar in its three states: a version offered, a version downloaded (restart now), and
/// the restart waiting while a message being written has changes that are not saved. Nothing is
/// asked of the network and nothing is installed.
#[test]
fn the_update_bar_in_arabic() {
    use egui_kittest::kittest::Queryable as _;
    use mailwaraq_ui_egui::waraq_site_update::{SiteUpdate, ui::Status};
    let offered = SiteUpdate { version: "0.16.3".into(), url: "/download/53".into(), sha256: "0".repeat(64), sig: String::new(), notes: String::new() };
    let ready = || Status::Ready { version: "0.16.3".into(), package: None };

    let mut h = window();
    let ctx = h.ctx.clone();
    h.state_mut().site_update.show_status(&ctx, Status::Available(offered));
    h.run_steps(6);
    h.get_by_label("حدّث الآن");
    h.get_by_label("لاحقاً");
    shot(&mut h, "19-update-available");

    let ctx = h.ctx.clone();
    h.state_mut().site_update.show_status(&ctx, ready());
    h.run_steps(6);
    h.get_by_label("أعد التشغيل الآن");
    shot(&mut h, "20-update-ready");

    run(&mut h, "mail.new", json!({}));
    run(&mut h, "compose.set", json!({"subject": "رسالة لم تُحفظ بعد"}));
    let ctx = h.ctx.clone();
    h.state_mut().site_update.show_status(&ctx, ready());
    h.run_steps(6);
    h.get_by_label("أعد التشغيل الآن").click();
    h.run_steps(6);
    assert!(h.state().site_update.held_back(), "the restart did not wait for the unsaved message");
    h.get_by_label_contains("احفظ رسالتك أولاً");
    shot(&mut h, "21-update-held-unsaved-draft");
}
