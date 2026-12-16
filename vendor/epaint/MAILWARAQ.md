# epaint 0.37.0, patched

A copy of epaint 0.37.0 from crates.io (MIT OR Apache-2.0, by the egui authors), used through
`[patch.crates-io]`. The one change is display of right-to-left text (UAX #9) in
`src/text/text_layout.rs` (plus four private `Glyph` fields and the `unicode-bidi` dependency).
The first commit that added this directory is the unchanged crate: diff against it to see the patch.
Cursor movement and selection in right-to-left text are not handled yet.
