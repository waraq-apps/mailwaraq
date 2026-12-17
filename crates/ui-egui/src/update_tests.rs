// SPDX-License-Identifier: MIT OR Apache-2.0
//! The update bar (waraq-site-update): what it says in Arabic and English, that a new version is
//! offered and a downloaded one is ready, and that «أعد التشغيل الآن» waits while a message being
//! written has changes that are not saved. Nothing here asks the network or installs anything.

use egui_kittest::{Harness, kittest::Queryable as _};
use mailwaraq_engine::Session;
use serde_json::{Value, json};
use waraq_site_update::{
    SiteUpdate,
    ui::{Lang, Status, words},
};

use crate::{MailApp, Services};

const NOW: i64 = 1_791_993_600;

type Window = Harness<'static, MailApp>;

fn window() -> Window {
    let mut app = MailApp::new(Session::at(mailwaraq_engine::sample::mailbox(NOW, 0), NOW, 0), Services::default());
    app.autosave = false;
    let mut h = Harness::builder().with_accessibility_check(false).with_size(egui::vec2(1440.0, 900.0)).build_ui_state(
        |ui, app: &mut MailApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app,
    );
    h.run_steps(4);
    h.state_mut().execute("ui.language", json!({"language": "ar"})).expect("Arabic");
    h.run_steps(4);
    h
}

fn ok(h: &mut Window, command: &str, params: Value) {
    h.state_mut().execute(command, params).unwrap_or_else(|e| panic!("{command}: {e}"));
    h.run_steps(4);
}

fn offered() -> SiteUpdate {
    SiteUpdate { version: "0.16.3".into(), url: "/download/53".into(), sha256: "0".repeat(64), sig: String::new(), notes: String::new() }
}

fn show(h: &mut Window, status: Status) {
    let ctx = h.ctx.clone();
    h.state_mut().site_update.show_status(&ctx, status);
    h.run_steps(4);
}

fn ready() -> Status {
    Status::Ready { version: "0.16.3".into(), package: None }
}

#[test]
fn the_bar_says_each_state_in_both_languages() {
    let (text, first, second) = words(Lang::Ar, &Status::Available(offered())).expect("a bar");
    assert!(text.contains("0.16.3") && first == Some("حدّث الآن") && second == "لاحقاً", "{text}");
    let (text, first, second) = words(Lang::En, &Status::Available(offered())).expect("a bar");
    assert!(text.contains("0.16.3") && first == Some("Update now") && second == "Later", "{text}");
    let (_, first, second) = words(Lang::Ar, &ready()).expect("a bar");
    assert!(first == Some("أعد التشغيل الآن") && second == "لاحقاً");
    let (_, first, _) = words(Lang::En, &ready()).expect("a bar");
    assert_eq!(first, Some("Restart now"));
    let (_, first, second) = words(Lang::Ar, &Status::Failed("x".into())).expect("a bar");
    assert!(first.is_none() && second == "إغلاق");
    assert!(words(Lang::Ar, &Status::Idle).is_none());
}

#[test]
fn a_new_version_is_offered_with_update_now() {
    let _language = crate::i18n::RestoreLanguage::hold();
    let mut h = window();
    assert_eq!(h.state().language().code(), "ar");
    assert!(h.query_by_label("حدّث الآن").is_none(), "a bar with nothing to say");
    show(&mut h, Status::Available(offered()));
    assert!(h.query_by_label("حدّث الآن").is_some(), "Update now is not on the bar");
    assert!(h.query_by_label("لاحقاً").is_some());
    assert!(h.query_all_by_label_contains("0.16.3").next().is_some(), "the version is not said");
    assert!(h.query_by_label("أعد التشغيل الآن").is_none());
}

#[test]
fn a_downloaded_version_offers_restart_now_and_restarts_when_all_is_saved() {
    let _language = crate::i18n::RestoreLanguage::hold();
    let mut h = window();
    show(&mut h, ready());
    assert!(h.query_by_label("أعد التشغيل الآن").is_some(), "Restart now is not on the bar");
    assert!(h.query_by_label("حدّث الآن").is_none());
    h.get_by_label("أعد التشغيل الآن").click();
    h.run_steps(4);
    // Nothing is waiting for a save; with no Hub here the restart itself hands over to nobody, so the bar stays.
    assert!(!h.state().site_update.held_back());
    assert!(matches!(h.state().site_update.status(), Some(Status::Ready { .. })));
}

#[test]
fn restart_now_waits_while_a_message_being_written_is_not_saved() {
    let _language = crate::i18n::RestoreLanguage::hold();
    let mut h = window();
    ok(&mut h, "mail.new", json!({}));
    ok(&mut h, "compose.set", json!({"subject": "لم تُحفظ بعد"}));
    assert!(h.state().session.all_composing().any(|c| c.dirty), "the message is not unsaved");
    show(&mut h, ready());
    h.get_by_label("أعد التشغيل الآن").click();
    h.run_steps(4);
    assert!(h.state().site_update.held_back(), "the restart did not wait");
    assert!(matches!(h.state().site_update.status(), Some(Status::Ready { .. })), "the bar went away");
    assert!(h.query_by_label_contains("احفظ رسالتك أولاً").is_some(), "the bar does not say why it waits");
    assert!(h.state().session.all_composing().any(|c| c.dirty), "the message was saved or closed behind the person's back");

    // Saved: the wait is over, and the next press restarts.
    ok(&mut h, "compose.saveDraft", json!({}));
    h.run_steps(2);
    assert!(!h.state().site_update.held_back());
    assert!(h.query_by_label_contains("احفظ رسالتك أولاً").is_none());
}
