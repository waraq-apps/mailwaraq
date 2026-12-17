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

/// `ar` in Arabic, `en` otherwise: the words of the small title-bar controls.
pub(crate) fn pick(ar: &'static str, en: &'static str) -> &'static str {
    if crate::i18n::current().code() == "ar" { ar } else { en }
}

/// How the update control in the title bar looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UpdateMark {
    /// Nothing waits: grey.
    Grey,
    /// Asking or downloading: a spinner.
    Spinner,
    /// An update waits (offered or downloaded): blue, with how many.
    Blue(u32),
}

/// Each shared crate names the kit's `Lang` through its own pinned copy: the same tag, made here.
fn tag() -> &'static str {
    crate::i18n::current().code()
}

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
        waraq_about::Lang::from_tag(tag()),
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
    let lang = waraq_licence::ui::Lang::from_tag(tag());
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

/// Tells the engine where the licence stands, so that every caller is held to it. Each message
/// being written with unsaved work is granted its one last save ([`Gate::may_save`]). Until the
/// first full check nothing is locked: the owner is never locked, not even for a moment.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn sync_lock(app: &mut crate::MailApp) {
    let Some(gate) = app.licence.as_mut() else { return };
    let ended = gate.settled() && gate.is_read_only();
    app.session.set_read_only(ended);
    if !ended {
        return;
    }
    let unsaved: Vec<u64> = app.session.all_composing().filter(|c| c.dirty).map(|c| c.id).collect();
    for compose in unsaved {
        if gate.may_save(&format!("compose-{compose}")) {
            app.session.grant_last_save(compose);
        }
    }
}

/// A command the licence no longer allows: the licence card is shown and the command refused.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn refuse_when_read_only(app: &mut crate::MailApp, id: &str, params: &serde_json::Value) -> Result<(), String> {
    sync_lock(app);
    if app.session.licence_allows(id, params) {
        return Ok(());
    }
    if let Some(gate) = app.licence.as_mut() {
        gate.show_expired_card();
    }
    Err(tl!("The licence does not allow changes: MailWaraq is read-only.").to_string())
}

/// The shared notice bar, under the ribbon. In the grace days its own "Licence" button is greyed:
/// it would open the library's account window, which this program replaces (Help, Licence).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn notice_bar(app: &mut crate::MailApp, ui: &mut egui::Ui) {
    let Some(gate) = app.licence.as_mut() else { return };
    let lang = waraq_licence::ui::Lang::from_tag(tag());
    let grace = gate.state() == waraq_licence::ui::LicenceState::Grace;
    if !grace && !gate.is_read_only() {
        return;
    }
    let was = mirroring(ui.ctx(), false);
    egui::Panel::top("waraq-licence-notice").frame(egui::Frame::NONE).show_separator_line(false).show(ui, |ui| {
        ui.style_mut().right_to_left = false;
        ui.add_enabled_ui(!grace, |ui| gate.notice_bar(ui, lang));
    });
    mirroring(ui.ctx(), was);
}

/// The shared footer line, at the foot of the window.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn footer(app: &crate::MailApp, ui: &mut egui::Ui) {
    if app.licence.is_none() {
        return;
    }
    let lang = lang();
    let was = mirroring(ui.ctx(), false);
    let frame = egui::Frame::NONE.fill(ui.visuals().panel_fill).inner_margin(egui::Margin::symmetric(12, 0));
    egui::Panel::bottom("waraq-footer").frame(frame).show_separator_line(false).show(ui, |ui| {
        ui.style_mut().right_to_left = false;
        // The library's own footer names the old company; this one says «ورق للبرمجيات» / "Waraq Software".
        let mute = waraq_egui_kit::Tokens::of(ui).color.mute;
        let rtl = lang.is_rtl();
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 22.0), lang.row_layout(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(pick("© 2026 ورق للبرمجيات", "© 2026 Waraq Software")).size(12.0).color(mute));
            let side = if rtl { egui::Layout::left_to_right(egui::Align::Center) } else { egui::Layout::right_to_left(egui::Align::Center) };
            ui.with_layout(side, |ui| {
                ui.label(egui::RichText::new(format!("{} {}", pick("الإصدار", "Version"), env!("CARGO_PKG_VERSION"))).size(12.0).color(mute));
            });
        });
    });
    mirroring(ui.ctx(), was);
}

/// Help, Licence: the library's own account window, or the licence card when the licence ended.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn open_account(app: &mut crate::MailApp) {
    let Some(gate) = app.licence.as_mut() else { return };
    if gate.is_read_only() {
        gate.show_expired_card();
    } else {
        gate.open_account();
    }
}

/// Updates from waraqapps.com, or through the Waraq Hub (waraq-site-update).
#[derive(Default)]
pub struct SiteUpdates {
    #[cfg(not(target_arch = "wasm32"))]
    cfg: Option<waraq_site_update::Config>,
    #[cfg(not(target_arch = "wasm32"))]
    updater: Option<waraq_site_update::ui::Updater>,
    /// «أعد التشغيل الآن» was pressed while a message being written has unsaved changes: the restart waits.
    #[cfg(not(target_arch = "wasm32"))]
    held: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl SiteUpdates {
    /// The site's product id and the program's own version; a `waraq-package.json` beside the exe wins.
    pub fn configure(&mut self, product: &str, version: &str) {
        self.cfg = Some(waraq_site_update::Config::new(product, version));
    }

    /// Help, Check for Updates: asks now and says the answer in the bar.
    pub fn check_now(&mut self) {
        if let Some(updater) = self.updater.as_mut() {
            updater.check_now();
        }
    }

    /// Tests and pictures: the bar in a given state, with nothing asked of the network.
    #[doc(hidden)]
    pub fn show_status(&mut self, ctx: &egui::Context, status: waraq_site_update::ui::Status) {
        let cfg = self.cfg.clone().unwrap_or_else(|| waraq_site_update::Config::new("mail", env!("CARGO_PKG_VERSION")));
        self.updater = Some(waraq_site_update::ui::Updater::with_status(cfg.clone(), ctx, status));
        self.cfg = Some(cfg);
        self.held = false;
    }

    /// Where the update stands, once the bar has been made.
    pub fn status(&self) -> Option<waraq_site_update::ui::Status> {
        self.updater.as_ref().map(|u| u.status())
    }

    /// What the title bar's update icon shows and says.
    pub(crate) fn mark(&self) -> (UpdateMark, String) {
        use waraq_site_update::ui::Status;
        match self.status() {
            None | Some(Status::Idle) => (UpdateMark::Grey, pick("التحقق من وجود تحديث", "Check for updates").to_string()),
            Some(Status::UpToDate) => (UpdateMark::Grey, pick("بريد ورق محدَّث", "MailWaraq is up to date").to_string()),
            Some(Status::Checking) => (UpdateMark::Spinner, pick("جارٍ البحث عن تحديث…", "Checking for updates…").to_string()),
            Some(Status::Downloading { .. }) => (UpdateMark::Spinner, pick("جارٍ تنزيل التحديث…", "Downloading the update…").to_string()),
            Some(Status::Available(u)) => (UpdateMark::Blue(1), format!("{} {}", pick("تحديث متاح", "Update available"), u.version)),
            Some(Status::Ready { version, .. }) => (UpdateMark::Blue(1), format!("{} {}", pick("التحديث جاهز", "Update ready"), version)),
            Some(Status::Failed(_)) => (UpdateMark::Grey, pick("تعذّر التحقق من التحديث، اضغط للمحاولة", "Couldn't check for updates, click to try again").to_string()),
        }
    }

    /// A click on the update icon: asks again unless something is already under way or waiting.
    pub(crate) fn icon_clicked(&mut self) {
        if matches!(self.mark().0, UpdateMark::Grey) {
            self.check_now();
        }
    }

    /// Whether the restart is waiting for a message being written to be saved.
    pub fn held_back(&self) -> bool {
        self.held
    }

    /// Call when the window closes: lets a staged update be installed.
    pub fn closing(&self) -> bool {
        self.updater.as_ref().is_some_and(|u| u.closing())
    }
}

#[cfg(target_arch = "wasm32")]
impl SiteUpdates {
    pub fn closing(&self) -> bool {
        false
    }
    pub(crate) fn mark(&self) -> (UpdateMark, String) {
        (UpdateMark::Grey, String::new())
    }
    pub(crate) fn icon_clicked(&mut self) {}
}

/// The update bar, under the notice bar. «أعد التشغيل الآن» saves first, and is held back while a
/// message being written has changes that are not saved.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn update_bar(app: &mut crate::MailApp, ui: &mut egui::Ui) {
    if app.site_update.updater.is_none() {
        let Some(cfg) = app.site_update.cfg.clone() else { return };
        app.site_update.updater = Some(waraq_site_update::ui::Updater::start(cfg, ui.ctx()));
    }
    let Some(mut updater) = app.site_update.updater.take() else { return };
    let was = mirroring(ui.ctx(), false);
    let own = ui.style().right_to_left;
    ui.style_mut().right_to_left = false;
    let action = updater.show(ui, waraq_site_update::ui::Lang::from_tag(tag()));
    ui.style_mut().right_to_left = own;
    mirroring(ui.ctx(), was);
    let unsaved = app.session.all_composing().any(|c| c.dirty);
    if action == waraq_site_update::ui::Action::Restart {
        if unsaved {
            // Not while a message being written has changes that are not saved: the bar stays, and says why.
            app.site_update.held = true;
        } else {
            app.site_update.held = false;
            let _ = app.run("file.save", serde_json::json!({}));
            if updater.restart() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
    if !unsaved {
        app.site_update.held = false;
    }
    if app.site_update.held {
        held_note(ui);
    }
    app.site_update.updater = Some(updater);
}

/// The line under the update bar while the restart waits for a message to be saved.
#[cfg(not(target_arch = "wasm32"))]
fn held_note(ui: &mut egui::Ui) {
    use waraq_egui_kit::Tokens;
    let lang = lang();
    let said = if matches!(lang, waraq_egui_kit::Lang::Ar) {
        "احفظ رسالتك أولاً، ثم اضغط «أعد التشغيل الآن»"
    } else {
        "Save your message first, then press Restart now"
    };
    let was = mirroring(ui.ctx(), false);
    let own = ui.style().right_to_left;
    ui.style_mut().right_to_left = false;
    let fill = Tokens::of(ui).color.info_bg;
    egui::Panel::top("waraq-site-update-held").frame(egui::Frame::new().fill(fill).inner_margin(egui::Margin::symmetric(12, 4))).show(ui, |ui| {
        let ink = Tokens::of(ui).color.ink;
        ui.with_layout(lang.row_layout(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(said).color(ink));
        });
    });
    ui.style_mut().right_to_left = own;
    mirroring(ui.ctx(), was);
}
