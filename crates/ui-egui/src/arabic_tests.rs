// SPDX-License-Identifier: MIT OR Apache-2.0
//! Clicks in mirrored rows and Arabic typing, in the right-to-left window on the sample mailbox.

use egui_kittest::Harness;
use mailwaraq_engine::Session;
use mailwaraq_model::{FlagStatus, FolderKind, Message};
use serde_json::{Value, json};

use crate::{MailApp, Services, i18n};

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;

type Window = Harness<'static, MailApp>;

fn app() -> MailApp {
    let mut app = MailApp::new(Session::at(mailwaraq_engine::sample::mailbox(NOW, 0), NOW, 0), Services::default());
    app.autosave = false;
    app
}

fn window(app: MailApp) -> Window {
    let mut h = Harness::builder().with_accessibility_check(false).with_size(egui::vec2(1440.0, 900.0)).build_ui_state(
        |ui, app: &mut MailApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app,
    );
    h.run_steps(3);
    run(&mut h, "ui.language", json!({"language": "ar"}));
    run(&mut h, "ui.dismissReminder", json!({"all": true}));
    assert!(h.ctx.global_style().right_to_left, "the window is not right to left");
    h
}

fn run(h: &mut Window, command: &str, params: Value) {
    if let Err(e) = h.state_mut().execute(command, params) {
        panic!("{command}: {e}");
    }
    h.run_steps(4);
}

fn rect(h: &Window, kind: &str, id: u64) -> egui::Rect {
    h.state().hit.rect(kind, id).unwrap_or_else(|| panic!("nothing drawn for {kind} {id}"))
}

fn click(h: &mut Window, pos: egui::Pos2) {
    h.event(egui::Event::PointerMoved(pos));
    h.run_steps(2);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
        h.run_steps(1);
    }
    h.run_steps(3);
}

fn key(h: &mut Window, key: egui::Key) {
    for pressed in [true, false] {
        h.event(egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() });
        h.run_steps(1);
    }
}

fn type_text(h: &mut Window, text: &str) {
    h.event(egui::Event::Text(text.to_string()));
    h.run_steps(3);
}

#[test]
fn flag_and_delete_in_a_mirrored_message_row() {
    let _language = i18n::RestoreLanguage::hold();
    let mut h = window(app());
    let rows: Vec<u64> = h.state_mut().session.rows().iter().map(|r| r.id).collect();
    let (first, second) = (rows[0], rows[1]);
    let over = |h: &mut Window, id: u64| {
        let at = rect(h, "message", id).center();
        h.event(egui::Event::PointerMoved(at));
        h.run_steps(2);
    };

    over(&mut h, first);
    let flag = rect(&h, "messageFlag", first);
    assert!(flag.center().x < rect(&h, "message", first).center().x, "the flag sits at the left end in Arabic");
    let was = h.state().session.mailbox.message(first).unwrap().flag;
    click(&mut h, flag.center());
    let now = h.state().session.mailbox.message(first).unwrap().flag;
    assert!(now != was && (now == FlagStatus::Flagged || was == FlagStatus::Flagged));

    over(&mut h, second);
    let delete = rect(&h, "messageDelete", second).center();
    click(&mut h, delete);
    let account = h.state().session.mailbox.message(second).unwrap().account;
    let bin = h.state().session.mailbox.folder_of_kind(account, FolderKind::Deleted).unwrap();
    assert_eq!(h.state().session.mailbox.message(second).unwrap().folder, bin);
}

#[test]
fn the_task_check_box_is_clicked_where_it_is_drawn() {
    let _language = i18n::RestoreLanguage::hold();
    let mut h = window(app());
    run(&mut h, "view.tasks", json!({}));
    let ids: Vec<u64> = h.state().session.mailbox.tasks.keys().copied().collect();
    let id = ids
        .into_iter()
        .find(|id| h.state().hit.rect("task", *id).is_some() && h.state().session.mailbox.tasks.get(id).is_some_and(|t| !t.is_complete()))
        .expect("an open task is listed");
    let row = rect(&h, "task", id);
    // The box is 24 in from the row's start, which is its right end in Arabic.
    click(&mut h, egui::pos2(row.max.x - 24.0, row.center().y));
    assert!(h.state().session.mailbox.tasks.get(&id).is_some_and(|t| t.is_complete()), "the task was not ticked");
}

#[test]
fn from_and_bcc_answer_where_they_are_drawn() {
    let _language = i18n::RestoreLanguage::hold();
    let mut h = window(app());
    // The From line is there when there is another address to choose.
    let mut two = app();
    let account = two.session.mailbox.accounts[0].id;
    if let Some(account) = two.session.mailbox.account_mut(account) {
        account.kind = mailwaraq_model::AccountKind::Imap;
        account.sender_addresses = vec![mailwaraq_model::SenderAddress { email: "support@lumen.example".into(), display_name: "Support".into(), signature: String::new() }];
    }
    h = window(two);
    run(&mut h, "mail.new", json!({}));
    let bcc = rect(&h, "composeBccLink", 0).center();
    click(&mut h, bcc);
    assert!(h.state().bcc_shown(), "the Bcc line did not open");
    assert!(h.state().hit.rect("composeBccLink", 0).is_none());
    let from = rect(&h, "composeFrom", 0).center();
    click(&mut h, from);
    assert!(h.state().hit.rect("composeFromMenu", 0).is_some(), "the From list did not open");
}

#[test]
fn the_message_list_scroll_arrows_work_on_the_left() {
    let _language = i18n::RestoreLanguage::hold();
    let mut a = app();
    let inbox = a.session.view.folder;
    for i in 0..60u32 {
        let from = mailwaraq_model::Address::new(format!("Sender {i}"), format!("s{i}@example.org"));
        let m = Message { folder: inbox, subject: format!("Message {i}"), from, date: NOW - 3600, received: NOW - 3600 - i64::from(i), ..Default::default() };
        a.session.mailbox.add_message(m).unwrap();
    }
    a.session.mailbox_changed();
    let mut h = window(a);
    let down = rect(&h, "listScroll", 1);
    let rows: Vec<u64> = h.state_mut().session.rows().iter().map(|r| r.id).collect();
    let id = rows[5];
    let was = rect(&h, "message", id);
    assert!(down.center().x < was.min.x + 1.0, "the scroll bar is left of the rows: {down:?} {was:?}");
    click(&mut h, down.center());
    assert!(rect(&h, "message", id).min.y < was.min.y, "the list did not scroll");
}

#[test]
fn arabic_typed_into_a_new_message_keeps_its_order_and_caret() {
    let _language = i18n::RestoreLanguage::hold();
    let mut h = window(app());
    run(&mut h, "mail.new", json!({}));
    let compose = h.state().session.compose_id().expect("a message is being written");
    let body = |h: &Window| h.state().session.compose.as_ref().map(|c| c.body.plain()).unwrap_or_default();
    h.ctx.memory_mut(|m| m.request_focus(crate::compose::editor::id_of(compose)));
    h.run_steps(3);
    let before = body(&h);
    key(&mut h, egui::Key::Home);
    type_text(&mut h, "مرحبا ");
    type_text(&mut h, "بالعالم");
    let typed = body(&h);
    assert!(typed.starts_with("مرحبا بالعالم"), "typed: {typed:?} (before: {before:?})");
    // Home is the line's start, its right end: what is typed there goes first.
    key(&mut h, egui::Key::Home);
    type_text(&mut h, "أ");
    assert!(body(&h).starts_with("أمرحبا بالعالم"), "after Home: {:?}", body(&h));
    // End is the line's end, its left end.
    key(&mut h, egui::Key::End);
    type_text(&mut h, "؟");
    assert!(body(&h).starts_with("أمرحبا بالعالم؟"), "after End: {:?}", body(&h));
    // The right arrow moves towards the start of right-to-left text.
    key(&mut h, egui::Key::ArrowRight);
    type_text(&mut h, "X");
    assert!(body(&h).starts_with("أمرحبا بالعالمX؟"), "after the right arrow: {:?}", body(&h));
}
