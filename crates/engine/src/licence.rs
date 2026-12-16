// SPDX-License-Identifier: MIT OR Apache-2.0
//! What still runs when the program's licence has ended: reading, looking, exporting, printing and
//! fetching mail. Everything that writes, composes or sends is refused here, under every caller.
//! The host says when ([`Session::set_read_only`]) and may grant each message being written one
//! last save ([`Session::grant_last_save`]).

use crate::{CommandSpec, Session};

/// What a refused command says.
pub const READ_ONLY: &str = "The licence does not allow changes: MailWaraq is read-only.";

/// Commands, not marked as only reading, that write nothing the owner made.
const ALLOWED: &[&str] = &[
    "account.deviceLimits", "account.list", "account.offlineSize", "account.preset", "account.senderAddresses", "account.automaticReplies",
    "calendar.calendars", "calendar.contactAttendees", "calendar.freeBusy", "calendar.get", "calendar.invitation", "calendar.list",
    "calendar.proposals", "calendar.refreshSubscribed", "calendar.search", "calendar.setCurrent", "calendar.showInvitation",
    "calendar.subscriptionSettings", "calendar.timeZones", "calendar.tracking", "category.list", "compose.close", "compose.select",
    "edit.copy", "edit.find", "file.account", "file.exportCalendar", "file.exportContacts", "file.exportFolder", "file.exportMessage",
    "file.info", "file.open", "file.options", "file.print", "file.save", "file.saveAs", "file.saveAsPdf", "folder.properties",
    "help.feedback", "help.help", "help.support", "help.training", "help.whatsNew", "journal.get", "journal.list", "junk.list",
    "mail.checkAgain", "mail.decryptAgain", "mail.dismissReminder", "mail.dueReminders", "mail.findFromSender", "mail.findRelated",
    "mail.openAttachment", "mail.returnDue", "mail.saveAllAttachments", "mail.saveAttachment", "mail.savePicture",
    "mail.settleReminders", "mail.viewSource", "notes.get", "notes.list", "people.arrange", "people.findDuplicates", "people.get",
    "people.list", "people.search", "people.select", "review.wordCount", "rules.list", "search.openServerResult", "tasks.arrange",
    "tasks.get", "tasks.list", "tasks.select", "tasks.statusReport",
];

/// Whether `spec` may run with the licence ended.
fn reading(spec: &CommandSpec) -> bool {
    let id = spec.id;
    spec.reads || ALLOWED.contains(&id) || id.starts_with("view.") || (!spec.mutates && id.starts_with("sync."))
}

impl Session {
    pub fn read_only(&self) -> bool {
        self.read_only
    }

    /// The licence ended, or came back. Ending holds what waits in an Outbox, so that nothing is
    /// sent afterwards; a held message is sent with Send Again once the licence is back.
    pub fn set_read_only(&mut self, on: bool) {
        if self.read_only == on {
            return;
        }
        self.read_only = on;
        if !on {
            self.save_passes.clear();
            return;
        }
        let outboxes: Vec<_> = self.mailbox.folders.iter().filter(|f| f.kind == mailwaraq_model::FolderKind::Outbox).map(|f| f.id).collect();
        let waiting: Vec<_> = outboxes.iter().flat_map(|f| self.mailbox.messages_in(*f)).filter(|m| m.held.is_empty()).map(|m| m.id).collect();
        for id in &waiting {
            if let Ok(m) = self.mailbox.message_mut(*id) {
                m.held = READ_ONLY.to_string();
            }
        }
        if !waiting.is_empty() {
            self.mailbox_changed();
        }
    }

    /// One save of the message being written `compose`, with the licence ended.
    pub fn grant_last_save(&mut self, compose: u64) {
        self.save_passes.insert(compose);
    }

    /// Whether the licence lets `id` run now. A command that isn't there is left to say so itself.
    pub fn licence_allows(&self, id: &str, params: &serde_json::Value) -> bool {
        if !self.read_only {
            return true;
        }
        if id == "compose.saveDraft" {
            let named = params.get("compose").and_then(serde_json::Value::as_u64).or_else(|| self.compose_id());
            return named.is_some_and(|c| self.save_passes.contains(&c));
        }
        self.registry.get(id).is_none_or(reading)
    }
}
