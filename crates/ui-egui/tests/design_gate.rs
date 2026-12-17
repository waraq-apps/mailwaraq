//! The design gate: the real window (real version number, the sample mailbox) drawn in Arabic and
//! English, light and dark, at 100% and 150%: home, compose, settings, account, About, the save
//! prompt, the update control, a confirm dialog, the calendar and People. Set `MAILWARAQ_GATE_DIR`
//! to keep the pictures (`<lang>-<theme>-<scale>-<view>.png`).

use std::sync::Arc;

use egui_kittest::{Harness, kittest::{NodeT as _, Queryable}};
use mailwaraq_engine::Session;
use mailwaraq_ui_egui::waraq_licence::{
    Config, Licence,
    net::NoNetwork,
    ui::{AppName, Gate},
};
use mailwaraq_ui_egui::waraq_site_update::{SiteUpdate, ui::Status};
use mailwaraq_ui_egui::{MailApp, Services};
use serde_json::{Value, json};

const NOW: i64 = 1_791_993_600;

type Win = Harness<'static, MailApp>;

fn signed_gate(plan: &str) -> Option<Gate> {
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
        "products": {"mail": if plan == "owner" { json!({"plan": "owner", "start": format_day(today - 200), "end": null}) } else { json!({"plan": "1y", "start": format_day(today - 200), "end": format_day(today + 75)}) }},
        "iat": now - 60, "checkBy": null});
    let body = b64url(payload.to_string().as_bytes());
    let signature: Signature = key.sign(body.as_bytes());
    if !licence.accept(&format!("{body}.{}", b64url(&signature.to_bytes()))) {
        println!("the {plan} licence was not accepted");
        return None;
    }
    Some(Gate::with_licence(Arc::new(licence), AppName::new("MailWaraq", "بريد ورق")))
}


fn settle(h: &mut Win) {
    for _ in 0..200 {
        h.run_steps(2);
        if h.state().licence.as_ref().is_some_and(Gate::settled) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    h.run_steps(4);
}

fn run(h: &mut Win, command: &str, params: Value) {
    if let Err(e) = h.state_mut().execute(command, params) {
        println!("{command}: {e}");
    }
    h.run_steps(6);
}

fn shot(h: &mut Win, tag: &str, view: &str) {
    h.run_steps(6);
    let picture = h.render().expect("render");
    if let Ok(dir) = std::env::var("MAILWARAQ_GATE_DIR") {
        picture.save(std::path::Path::new(&dir).join(format!("{tag}-{view}.png"))).expect("save");
    }
}

static CURSOR: std::sync::Mutex<Option<egui::CursorIcon>> = std::sync::Mutex::new(None);

fn window(lang: &str, theme: &str, scale: f32) -> Win {
    window_with(lang, theme, scale, "1y").expect("the licence is accepted")
}

fn window_with(lang: &str, theme: &str, scale: f32, plan: &str) -> Option<Win> {
    let mut app = MailApp::new(Session::at(mailwaraq_engine::sample::mailbox(NOW, 0), NOW, 0), Services::default());
    app.autosave = false;
    app.licence = Some(signed_gate(plan)?);
    app.site_update.configure("mail", env!("CARGO_PKG_VERSION"));
    let mut h = Harness::builder()
        .with_accessibility_check(false)
        .with_pixels_per_point(scale)
        .with_size(egui::vec2(1366.0, 768.0))
        .wgpu()
        .build_ui_state(
            |ui, app: &mut MailApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
                *CURSOR.lock().unwrap() = Some(ctx.output(|o| o.cursor_icon));
            },
            app,
        );
    settle(&mut h);
    run(&mut h, "ui.language", json!({"language": lang}));
    run(&mut h, "ui.theme", json!({"value": theme}));
    run(&mut h, "ui.dismissReminder", json!({"all": true}));
    Some(h)
}

/// Closes the account window with its own Close button (it is a modal that Escape does not close).
fn close_account(h: &mut Win) {
    for word in ["Close", "إغلاق"] {
        let found = h.query_all_by_label(word).next();
        if let Some(node) = found {
            node.click();
            h.run_steps(6);
            return;
        }
    }
    println!("close_account: no Close button found");
}

fn esc(h: &mut Win) {
    h.key_press(egui::Key::Escape);
    h.run_steps(6);
}

fn update(h: &mut Win, status: Status) {
    let ctx = h.ctx.clone();
    h.state_mut().site_update.show_status(&ctx, status);
    h.run_steps(6);
}

#[test]
fn the_design_gate_set() {
    // The offered version is always one above the build's own, as a real offer is.
    let mut parts: Vec<u32> = env!("CARGO_PKG_VERSION").split('.').map(|p| p.parse().unwrap_or(0)).collect();
    parts[2] += 1;
    let higher = parts.iter().map(u32::to_string).collect::<Vec<_>>().join(".");
    let offered = SiteUpdate { version: higher.clone(), url: "/download/53".into(), sha256: "0".repeat(64), sig: String::new(), notes: String::new() };
    for lang in ["ar", "en"] {
        for theme in ["light", "dark"] {
            for (scale, pct) in [(1.0f32, "100"), (1.5, "150")] {
                let tag = format!("{lang}-{theme}-{pct}");
                let mut h = window(lang, theme, scale);
                shot(&mut h, &tag, "01-main");
                update(&mut h, Status::Available(offered.clone()));
                shot(&mut h, &tag, "02-update-available");
                update(&mut h, Status::Checking);
                shot(&mut h, &tag, "03-update-checking");
                update(&mut h, Status::Ready { version: higher.clone(), package: None });
                shot(&mut h, &tag, "04-update-ready");
                update(&mut h, Status::Idle);
                run(&mut h, "ui.backstage", json!({"value": true, "page": "options"}));
                shot(&mut h, &tag, "05-settings");
                run(&mut h, "ui.backstage", json!({"value": false}));
                run(&mut h, "ui.dialog", json!({"name": "about"}));
                shot(&mut h, &tag, "06-about");
                esc(&mut h);
                run(&mut h, "ui.dialog", json!({"name": "licence"}));
                shot(&mut h, &tag, "07-account");
                close_account(&mut h);
                // The owner's account card («غير محدود»), when the owner licence is accepted.
                if let Some(mut o) = window_with(lang, theme, scale, "owner") {
                    run(&mut o, "ui.dialog", json!({"name": "licence"}));
                    shot(&mut o, &tag, "07b-account-owner");
                }
                run(&mut h, "mail.new", json!({}));
                shot(&mut h, &tag, "08-compose");
                run(&mut h, "compose.set", json!({"subject": "تقرير / Report"}));
                run(&mut h, "ui.dialog", json!({"name": "discardDraft"}));
                shot(&mut h, &tag, "09-save-prompt");
                // Answer the question with its own «Don't Save», then ask the confirm as the owner does.
                for word in ["Don't Save", "عدم الحفظ"] {
                    let found = h.query_all_by_label(word).next();
                    if let Some(node) = found {
                        node.click();
                        h.run_steps(6);
                        break;
                    }
                }
                let account = h.state().session.mailbox.accounts[0].id;
                let asked = h.state_mut().run("account.remove", json!({"id": account}));
                println!("account.remove: {:?}, a dialog is open: {}", asked.err(), h.state().dialog.is_some());
                h.run_steps(6);
                shot(&mut h, &tag, "10-confirm");
                esc(&mut h);
                run(&mut h, "view.calendar", json!({}));
                shot(&mut h, &tag, "11-calendar");
                run(&mut h, "view.people", json!({}));
                shot(&mut h, &tag, "12-people");
                // The hand over a button (a picture has no pointer, so the cursor is written down
                // beside it, and the hovered button is shot).
                run(&mut h, "view.mail", json!({}));
                for word in ["New Email", "جديد"] {
                    let found = h.query_all_by_label_contains(word).next();
                    if let Some(node) = found {
                        h.input_mut().events.push(egui::Event::PointerGone);
                        h.run_steps(6);
                        let found = h.query_all_by_label_contains(word).next();
                        let Some(node) = found else { continue };
                        node.hover();
                        h.run_steps(4);
                        let cursor = CURSOR.lock().unwrap().unwrap_or_default();
                        println!("HAND {tag} {word}: {cursor:?}");
                        if let Ok(dir) = std::env::var("MAILWARAQ_GATE_DIR") {
                            use std::io::Write;
                            let mut file = std::fs::OpenOptions::new().create(true).append(true).open(std::path::Path::new(&dir).join("hand-cursor.txt")).expect("open");
                            writeln!(file, "{tag} {word}: {cursor:?}").expect("write");
                        }
                        shot(&mut h, &tag, "13-hover-hand");
                        break;
                    }
                }
                // Attachments named in Arabic, in English and in both.
                run(&mut h, "mail.new", json!({}));
                for name in ["تقرير الربع الأول.pdf", "Budget 2026.xlsx", "عرض Afniah النهائي v2.pptx"] {
                    run(&mut h, "compose.attach", json!({"name": name, "data": "aGVsbG8="}));
                }
                shot(&mut h, &tag, "14-attachments");
                run(&mut h, "compose.discard", json!({}));
                // The page that offers to switch a Microsoft account to Graph.
                let added = h.state_mut().execute(
                    "account.add",
                    json!({"email": "owner@contoso.example", "auth": "oauth2", "provider": "microsoft", "incoming": {"host": "outlook.office365.com"}, "outgoing": {"host": "smtp.office365.com", "port": 587, "security": "starttls"}}),
                );
                println!("account.add for the switch page: {:?}", added.err());
                run(&mut h, "ui.graphSwitch", json!({}));
                shot(&mut h, &tag, "15-graph-switch");
                esc(&mut h);
            }
        }
    }
}

/// Every button of the main window, of compose and of the dialogs has a name a screen reader can say.
#[test]
fn buttons_have_names() {
    use egui::accesskit::Role;
    let mut missing: Vec<String> = Vec::new();
    for lang in ["ar", "en"] {
        let mut h = window(lang, "light", 1.0);
        for view in ["main", "compose", "settings", "calendar", "people"] {
            match view {
                "compose" => run(&mut h, "mail.new", json!({})),
                "settings" => run(&mut h, "ui.backstage", json!({"value": true, "page": "options"})),
                "calendar" => {
                    run(&mut h, "ui.backstage", json!({"value": false}));
                    run(&mut h, "compose.discard", json!({}));
                    run(&mut h, "view.calendar", json!({}));
                }
                "people" => run(&mut h, "view.people", json!({})),
                _ => {}
            }
            let unnamed = h.get_all_by_role(Role::Button).filter(|n| n.accesskit_node().label().is_none_or(|l| l.trim().is_empty())).count();
            println!("{lang} {view}: {unnamed} buttons without a name");
            if unnamed > 0 {
                missing.push(format!("{lang} {view}: {unnamed}"));
            }
        }
    }
    assert!(missing.is_empty(), "buttons without a name: {missing:?}");
}

/// The hand shows over every button of the real window (main and compose, Arabic and English).
#[test]
fn buttons_show_the_hand() {
    use egui::accesskit::Role;
    let mut wrong: Vec<String> = Vec::new();
    let mut checked = 0;
    for lang in ["ar", "en"] {
        let mut h = window(lang, "light", 1.0);
        for view in ["main", "compose"] {
            if view == "compose" {
                run(&mut h, "mail.new", json!({}));
            }
            let names: Vec<String> = h
                .get_all_by_role(Role::Button)
                .filter_map(|n| n.accesskit_node().label().map(|l| l.trim().to_string()))
                .filter(|l| !l.is_empty())
                .collect();
            for name in names {
                let found = h.query_all_by_label(name.as_str()).next();
                let Some(node) = found else { continue };
                let rect = node.rect();
                // The pointer leaves first, so that the tip of the last button is gone and does
                // not stand over this one.
                h.input_mut().events.push(egui::Event::PointerMoved(egui::pos2(300.0, 420.0)));
                h.run_steps(6);
                let found = h.query_all_by_label(name.as_str()).next();
                let Some(node) = found else { continue };
                node.hover();
                h.run_steps(3);
                checked += 1;
                let mut cursor = CURSOR.lock().unwrap().unwrap_or_default();
                // A frame that was drawn before the pointer settled is asked again, twice.
                for _ in 0..2 {
                    if cursor == egui::CursorIcon::PointingHand {
                        break;
                    }
                    h.run_steps(4);
                    cursor = CURSOR.lock().unwrap().unwrap_or_default();
                }
                if cursor != egui::CursorIcon::PointingHand {
                    wrong.push(format!("{lang} {view}: {name:?} at {:?} shows {cursor:?}", rect));
                }
            }
        }
    }
    println!("{checked} buttons hovered, {} without the hand", wrong.len());
    for w in &wrong {
        println!("NO-HAND {w}");
    }
    assert!(wrong.is_empty(), "{} buttons without the hand", wrong.len());
}
