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
    let lang = lang();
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
        waraq_licence::ui::footer(ui, lang, env!("CARGO_PKG_VERSION"));
    });
    mirroring(ui.ctx(), was);
}

/// Help, Licence. Licensed: the account window below. Otherwise: the licence card.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn open_account(app: &mut crate::MailApp) {
    let Some(gate) = app.licence.as_mut() else { return };
    if gate.is_read_only() {
        gate.show_expired_card();
    } else {
        app.licence_account.open = true;
    }
}

/// The account window's state.
#[derive(Default)]
pub struct AccountWindow {
    pub open: bool,
    confirm_sign_out: bool,
    /// Stands in for the gate's own verdict, for tests and their pictures.
    #[cfg(not(target_arch = "wasm32"))]
    pub shown_instead: Option<waraq_licence::Status>,
}

/// The account window, of the program's own: the library's one stretches its lines over the whole
/// height of the screen and pushes its buttons off it.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn show_account(app: &mut crate::MailApp, ctx: &egui::Context) {
    if !app.licence_account.open {
        return;
    }
    let Some(gate) = app.licence.as_ref() else { return };
    let st = app.licence_account.shown_instead.clone().unwrap_or_else(|| gate.status().clone());
    let licence = gate.licence().clone();
    let plan = match st.plan.as_str() {
        "trial" => tl!("Trial").to_string(),
        "gift" => tl!("Gift").to_string(),
        "6m" => tl!("6 months").to_string(),
        "1y" => tl!("1 year").to_string(),
        "owner" => tl!("Owner").to_string(),
        "test" => tl!("Test").to_string(),
        other => other.to_string(),
    };
    let confirm = app.licence_account.confirm_sign_out;
    let (mut close, mut sign_out) = (false, false);
    let modal = egui::Modal::new(egui::Id::unique("mailwaraq-account")).frame(egui::Frame::popup(&ctx.global_style()).inner_margin(20)).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.heading(tl!("Account and licence"));
        if !st.name.is_empty() {
            ui.strong(&st.name);
        }
        if !st.email.is_empty() {
            ui.label(&st.email);
        }
        ui.label(format!("{}: {plan}", tl!("Plan")));
        if !st.owner {
            ui.label(format!("{}: {}", tl!("Ends"), st.end.clone().unwrap_or_else(|| tl!("No end date").to_string())));
            if let Some(days) = st.days_left {
                ui.label(format!("{}: {}", tl!("Days left"), days.max(0)));
            }
        }
        ui.add_space(6.0);
        let signed_in = !st.owner && !st.test;
        ui.horizontal(|ui| {
            if signed_in && ui.button(tl!("Manage account")).clicked() {
                let licence = licence.clone();
                std::thread::spawn(move || waraq_licence::ui::open_url(&licence.web_link("/account")));
            }
            if ui.button(tl!("Close")).clicked() {
                close = true;
            }
        });
        if signed_in {
            if confirm {
                ui.colored_label(ui.visuals().error_fg_color, tl!("You will be signed out of every Waraq program on this computer. Press again to confirm."));
            }
            sign_out = ui.button(tl!("Sign out of all programs")).clicked();
        }
    });
    if sign_out && confirm {
        let licence = licence.clone();
        std::thread::spawn(move || licence.sign_out_all());
        close = true;
    } else if sign_out {
        app.licence_account.confirm_sign_out = true;
    }
    if close || modal.should_close() {
        app.licence_account.open = false;
        app.licence_account.confirm_sign_out = false;
    }
}

/// Updates from waraqapps.com, or through the Waraq Hub (waraq-site-update).
#[derive(Default)]
pub struct SiteUpdates {
    #[cfg(not(target_arch = "wasm32"))]
    cfg: Option<waraq_site_update::Config>,
    #[cfg(not(target_arch = "wasm32"))]
    updater: Option<waraq_site_update::ui::Updater>,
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
    let action = updater.show(ui, lang());
    ui.style_mut().right_to_left = own;
    mirroring(ui.ctx(), was);
    if action == waraq_site_update::ui::Action::Restart && !app.session.all_composing().any(|c| c.dirty) {
        let _ = app.run("file.save", serde_json::json!({}));
        if updater.restart() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    app.site_update.updater = Some(updater);
}
