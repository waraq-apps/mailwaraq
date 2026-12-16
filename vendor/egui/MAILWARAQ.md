# Vendored egui

egui 0.37.0 as carried by the fork at revision `6efc317490d9aaac118cd7a2bc9471b0a2eca96d`
(MIT OR Apache-2.0, licences beside this file; the fork's own changes are listed in PATCHES.md).
It gives right-to-left text order, paragraph alignment, caret and selection, and
`Style::right_to_left`. Only the crates MailWaraq builds are kept.

MailWaraq's changes:
- `Style::right_to_left` also mirrors layouts given by the caller (`Layout::mirrored_if`), so the
  window's left-to-right layout code mirrors by itself.
- Left and right panels swap sides.
- egui-winit builds on the program's winit: without the fork's tokened IME reset and tool windows.
- `PaintList::mutate_since`, for mirroring rows the program paints by hand.
- The collapsing header no longer mirrors its row by hand.
