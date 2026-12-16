// SPDX-License-Identifier: MIT OR Apache-2.0
//! The licence lock, on the sample mailbox: what runs licensed, what is refused with the licence
//! ended, and the one last save of a message being written.

use std::sync::Arc;

use egui_kittest::Harness;
use mailwaraq_engine::Session;
use serde_json::{Value, json};
use waraq_licence::{
    Config, Licence,
    net::NoNetwork,
    ui::{AppName, Gate},
};

use crate::{MailApp, Services};

/// Wednesday 2026-10-14 16:00 UTC.
const NOW: i64 = 1_791_993_600;

type Window = Harness<'static, MailApp>;

/// `licensed` stands in for a licensed computer; otherwise nobody has signed in.
fn gate(licensed: bool, name: &str) -> Gate {
    let mut config = Config::new("mail", env!("CARGO_PKG_VERSION"));
    config.data_dir = std::env::temp_dir().join(format!("mw-lock-{}-{name}-{licensed}", std::process::id()));
    std::fs::create_dir_all(&config.data_dir).expect("folder");
    config.bypass = licensed;
    Gate::with_licence(Arc::new(Licence::with_transport(config, Arc::new(NoNetwork))), AppName::new("MailWaraq", "بريد ورق"))
}

/// Steps until the licence's first full check has arrived (it is worked out on another thread).
fn settle(h: &mut Window) {
    for _ in 0..200 {
        h.run_steps(2);
        if h.state().licence.as_ref().is_some_and(Gate::settled) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    h.run_steps(4);
}

fn window(licensed: bool, name: &str) -> Window {
    let mut app = MailApp::new(Session::at(mailwaraq_engine::sample::mailbox(NOW, 0), NOW, 0), Services::default());
    app.autosave = false;
    app.licence = Some(gate(licensed, name));
    let mut h = Harness::builder().with_accessibility_check(false).with_size(egui::vec2(1440.0, 900.0)).build_ui_state(
        |ui, app: &mut MailApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app,
    );
    settle(&mut h);
    h
}

fn ok(h: &mut Window, command: &str, params: Value) -> Value {
    let r = h.state_mut().execute(command, params);
    h.run_steps(4);
    r.unwrap_or_else(|e| panic!("{command}: {e}"))
}

/// Refused through the window and through the engine alike.
fn refused(h: &mut Window, command: &str, params: Value) {
    assert!(h.state_mut().execute(command, params.clone()).is_err(), "{command} ran through the window");
    let direct = h.state_mut().session.run(command, &params).expect_err(command);
    assert!(direct.to_string().ends_with(mailwaraq_engine::licence::READ_ONLY), "{command}: {direct}");
    h.run_steps(2);
}

#[test]
fn a_licensed_window_writes_and_saves_as_often_as_asked() {
    let mut h = window(true, "open");
    assert!(!h.state().session.read_only());
    ok(&mut h, "mail.markUnread", json!({"ids": [13]}));
    ok(&mut h, "mail.new", json!({}));
    for subject in ["one", "two"] {
        ok(&mut h, "compose.set", json!({"subject": subject}));
        ok(&mut h, "compose.saveDraft", json!({}));
    }
    ok(&mut h, "compose.close", json!({}));
    assert!(h.state().enabled("mail.new"));
}

#[test]
fn an_ended_licence_reads_and_does_not_write() {
    let mut h = window(false, "closed");
    assert!(h.state().session.read_only());
    let before = h.state().session.mailbox.messages.len();
    for command in ["mail.markRead", "mail.markUnread", "mail.delete", "mail.flag", "mail.archive"] {
        refused(&mut h, command, json!({"ids": [13]}));
    }
    for command in ["mail.new", "mail.reply", "compose.send", "compose.type", "calendar.new", "tasks.new", "people.new", "folder.new", "rules.add", "account.add", "file.new"] {
        refused(&mut h, command, json!({}));
    }
    assert_eq!(h.state().session.mailbox.messages.len(), before);
    for command in ["view.mail", "view.calendar", "view.people", "view.tasks"] {
        ok(&mut h, command, json!({}));
    }
    ok(&mut h, "view.mail", json!({}));
    ok(&mut h, "mail.select", json!({"id": 13}));
    ok(&mut h, "mail.get", json!({"id": 13}));
    assert!(!h.state().enabled("mail.new"), "New is not greyed");
    assert!(h.state().enabled("view.calendar"));
}

#[test]
fn work_open_when_the_licence_ends_is_saved_once_and_only_once() {
    let mut h = window(true, "last");
    ok(&mut h, "mail.new", json!({}));
    ok(&mut h, "compose.set", json!({"subject": "عمل لم يُحفظ"}));
    h.state_mut().licence = Some(gate(false, "last"));
    settle(&mut h);
    assert!(h.state().session.read_only());

    refused(&mut h, "compose.set", json!({"subject": "changed"}));
    refused(&mut h, "compose.send", json!({}));
    let saved = ok(&mut h, "compose.saveDraft", json!({}));
    let draft = saved["draft"].as_u64().expect("a draft");
    assert_eq!(h.state().session.mailbox.message(draft).expect("kept").subject, "عمل لم يُحفظ");
    assert!(h.state_mut().execute("compose.saveDraft", json!({})).is_err(), "a second save ran");
    ok(&mut h, "compose.close", json!({}));
    assert!(h.state().session.mailbox.message(draft).is_some(), "the saved draft went with closing");
}
