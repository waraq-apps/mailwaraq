// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Fuzzes every reader of a Zimbra SOAP-JSON or REST answer: the envelope and fault, the sign-in
//! (`AuthRequest`), the folder tree (`GetFolderRequest`), the delta (`SyncRequest`), a page of
//! messages (`SearchRequest`), and a message's MIME.
//!
//! Invariant: nothing panics, and an accepted answer can be inspected.

#![no_main]

use mailwaraq_zimbra::HttpResponse;

/// An accepted answer is looked at whole, as a log line or a caller would.
fn inspect<T: std::fmt::Debug, E>(answer: Result<T, E>) {
    if let Ok(value) = answer {
        std::hint::black_box(format!("{value:?}"));
    }
}

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    for status in [200, 500] {
        let response = HttpResponse::new(status, data.to_vec());
        inspect(mailwaraq_zimbra::soap::answer("AuthRequest", &response));
        inspect(mailwaraq_zimbra::auth::answer(&response));
        inspect(mailwaraq_zimbra::folders::answer(&response));
        for first in [false, true] {
            inspect(mailwaraq_zimbra::delta::answer(&response, first));
        }
        inspect(mailwaraq_zimbra::items::answer(&response));
        inspect(mailwaraq_zimbra::fetch::answer(&response));
    }
});
