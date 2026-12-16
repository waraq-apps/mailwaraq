// SPDX-License-Identifier: MIT OR Apache-2.0
//! What Waraq's shared parts need from this program: the About window and the kit's font families.

use egui::FontDefinitions;

use crate::i18n::Lang;

/// The licence texts and notices the program ships, shown unchanged on About's own page.
const LICENCES: &str = concat!(
    // A line break first, so that in the program the notice does not run on from the string before it.
    "\n",
    include_str!("../../../NOTICE"),
    "\n",
    include_str!("../../../NOTICE-WARAQ.md"),
    "\n",
    include_str!("../../../LICENSE-MIT"),
    "\n",
    include_str!("../../../LICENSE-APACHE"),
);

pub(crate) fn lang() -> waraq_egui_kit::Lang {
    waraq_egui_kit::Lang::from_tag(crate::i18n::current().code())
}

/// Draws the shared About window while it is open. `Lang` follows the window's language.
pub(crate) fn show_about(about: &mut waraq_about::AboutDialog, ctx: &egui::Context) {
    if !about.is_open() {
        return;
    }
    let logo = crate::opening::logo(ctx);
    let was = mirroring(ctx, false);
    about.show(
        ctx,
        &waraq_about::AboutInfo {
            name_ar: "بريد ورق",
            name_en: "MailWaraq",
            version: env!("CARGO_PKG_VERSION"),
            line_ar: "البريد والتقويم وجهات الاتصال والمهام",
            line_en: "Mail, calendar, people and tasks",
            mark: logo.as_ref().map(|texture| egui::load::SizedTexture::new(texture.id(), egui::vec2(96.0, 96.0))),
            licences: LICENCES,
        },
        lang(),
    );
    mirroring(ctx, was);
}

/// The shared screens lay themselves out right to left on their own, so the window's mirroring is
/// put aside while they are drawn (both at once would turn them back). Answers how it was.
fn mirroring(ctx: &egui::Context, on: bool) -> bool {
    let was = ctx.global_style().right_to_left;
    if was != on {
        ctx.all_styles_mut(|style| style.right_to_left = on);
    }
    was
}

/// Adds the families the kit's widgets name (`wq-regular` and the other weights), with their
/// fonts, and leaves the program's own families as they are.
pub(crate) fn add_fonts(defs: &mut FontDefinitions) {
    let language: Lang = crate::i18n::current();
    let kit = waraq_egui_kit::fonts::definitions(waraq_egui_kit::Lang::from_tag(language.code()), FontDefinitions::default());
    for weight in waraq_egui_kit::fonts::Weight::ALL {
        let Some(names) = kit.families.get(&weight.family()) else { continue };
        let mut list = Vec::new();
        for name in names {
            let Some(data) = kit.font_data.get(name) else { continue };
            let own = format!("wq:{name}");
            defs.font_data.entry(own.clone()).or_insert_with(|| data.clone());
            list.push(own);
        }
        defs.families.insert(weight.family(), list);
    }
}

/// Draws the licence screens. True when the window must show nothing else this frame.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn gate(app: &mut crate::MailApp, ui: &mut egui::Ui) -> bool {
    use waraq_licence::ui::Access;
    let lang = lang();
    let Some(gate) = app.licence.as_mut() else { return false };
    let was = mirroring(ui.ctx(), false);
    let own = ui.style().right_to_left;
    ui.style_mut().right_to_left = false;
    let access = gate.show(ui, lang);
    ui.style_mut().right_to_left = own;
    mirroring(ui.ctx(), was);
    if access == Access::ReadOnly {
        let title = if crate::i18n::current().code() == "ar" { "بريد ورق" } else { "MailWaraq" };
        gate.sync_title(ui.ctx(), title, lang);
    }
    access == Access::Blocked
}

/// With the licence ended, mail can be read but nothing that changes the mailbox or sends runs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn refuse_when_read_only(app: &mut crate::MailApp, id: &str) -> Result<(), String> {
    let changes = app.session.registry.get(id).is_some_and(|spec| spec.mutates && !spec.reads);
    let Some(gate) = app.licence.as_mut() else { return Ok(()) };
    if !changes || gate.can_edit() {
        return Ok(());
    }
    gate.show_expired_card();
    Err(tl!("The licence does not allow changes: MailWaraq is read-only.").to_string())
}
