use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, SharedString, Stateful, Styled, Window, div, prelude::*};

use super::{Page, SettingsState};
use crate::{
    app::PhoenixApp,
    theme::{c, generated::idx, tok, z},
    ui::controls,
};

pub use phoenix_settings_ui::view::{
    SettingsViewHost, go_to_page, profiles, render, reset_nav, select_page, slider, theme_card,
};
use phoenix_settings_ui::blocks::query;
use phoenix_settings_ui::view::{divider, field_row, filtered, secondary};

type Cx<'a> = Context<'a, PhoenixApp>;

fn st(app: &mut PhoenixApp) -> Option<&mut SettingsState> {
    app.settings.as_mut()
}

fn masked_value(shown: bool, v: String, masked: String, id: &'static str, flip: fn(&mut PhoenixApp), cx: &mut Cx) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(z(4.))
        .child(super::account::value(if shown { v } else { masked }))
        .child(super::account::reveal_button(id, shown, flip, cx))
        .into_any_element()
}

fn my_account(app: &PhoenixApp, cx: &mut Cx) -> Div {
    use super::account as acct;
    let me = &app.me;
    let info = acct::info();
    let (reveal_em, reveal_ph) = if app.prefs.local.streamer_hides_info() {
        (false, false)
    } else {
        app.settings.as_ref().map_or((false, false), |s| (s.reveal_email, s.reveal_phone))
    };
    let trailing = |val: AnyElement, btn: Stateful<Div>| div().flex().items_center().gap(z(20.)).child(val).child(btn).into_any_element();
    use crate::ui::modals::account_edit::{EmailStep, Flow};
    let email_flow = if info.email.is_some() && info.verified { Flow::Email(EmailStep::Start) } else { Flow::Email(EmailStep::Form) };
    let phone_flow = if info.phone.is_some() { Flow::Phone } else { Flow::PhoneEntry };
    let edit = |id: &'static str, label: SharedString, flow: Flow| {
        secondary(id, label).on_click(cx.listener(move |a, _, w, cx| a.open_account_edit(flow, w, cx)))
    };
    let edit_em = edit("edit-em", if info.email.is_some() { crate::t!("common.edit") } else { crate::t!("common.add") }, email_flow);
    let edit_ph = edit("edit-ph", if info.phone.is_some() { crate::t!("common.edit") } else { crate::t!("common.add") }, phone_flow);
    let edit_un = edit("edit-un", crate::t!("common.edit"), Flow::Username);
    let change_pw = edit("change-pw", crate::t!("common.edit"), Flow::Password);
    let email_row = match info.email.clone() {
        Some(e) => {
            let m = acct::mask_email(&e);
            let v = masked_value(reveal_em, e, m, "reveal-email", |a| {
                if let Some(s) = st(a) {
                    s.reveal_email = !s.reveal_email;
                }
            }, cx);
            controls::control_item(crate::t!("settings.account.email"), None, Some(trailing(v, edit_em)))
        }
        None => controls::control_item(crate::t!("settings.account.email"), None, Some(trailing(acct::value(crate::t!("settings.account.no_email")).into_any_element(), edit_em))),
    }
    .into_any_element();
    let phone_row = match info.phone.clone() {
        Some(p) => {
            let m = acct::mask_phone(&p);
            let v = masked_value(reveal_ph, p, m, "reveal-phone", |a| {
                if let Some(s) = st(a) {
                    s.reveal_phone = !s.reveal_phone;
                }
            }, cx);
            controls::control_item(crate::t!("settings.account.phone"), None, Some(trailing(v, edit_ph))).into_any_element()
        }
        None => field_row(crate::t!("settings.account.phone"), crate::t!("settings.account.no_phone"), Some(edit_ph.into_any_element())),
    };
    let link_row = |id: &'static str, title: SharedString, v: Option<SharedString>, to: super::nested::Nested| {
        controls::control_item(title, None, Some(acct::value_chevron(v)))
            .id(id)
            .cursor_pointer()
            .hover(|s| s.bg(c(tok(idx::INTERACTIVE_BACKGROUND_HOVER))))
            .on_click(cx.listener(move |a, _, _, cx| super::nested::open(a, to, cx)))
            .into_any_element()
    };
    let devices = acct::sessions().map(|n| crate::t!("settings.account.devices_n", n = n));
    let q = query(app, cx);
    let t = |k: &str| crate::t!(k);
    let info_rows = vec![
        (t("settings.account.username"), field_row(crate::t!("settings.account.username"), me.name.clone(), Some(edit_un.into_any_element()))),
        (t("settings.account.email"), email_row),
        (t("settings.account.phone"), phone_row),
    ];
    let security_rows = vec![
        (
            t("settings.account.password"),
            controls::control_item(crate::t!("settings.account.password"), None, Some(change_pw.into_any_element())).into_any_element(),
        ),
        (
            t("settings.account.mfa"),
            link_row(
                "acct-mfa",
                crate::t!("settings.account.mfa"),
                Some(if info.mfa { crate::t!("settings.account.mfa_on") } else { crate::t!("settings.account.mfa_off") }),
                super::nested::Nested::Mfa,
            ),
        ),
        (t("settings.account.devices"), link_row("acct-devices", crate::t!("settings.account.devices"), devices, super::nested::Nested::Devices)),
    ];
    let mut standing_labels = Vec::new();
    if info.adult.is_some() {
        standing_labels.push(t("settings.account.age_group"));
    }
    standing_labels.push(t("settings.account.status"));
    let standing_rows = standing_labels.into_iter().zip(acct::standing_rows(&info, cx)).collect();
    let family_rows = vec![(
        t("settings.account.family_setup"),
        controls::control_item(crate::t!("settings.account.family_setup"), Some(crate::t!("settings.account.family_d")), Some(acct::value_chevron(None)))
            .id("acct-family")
            .cursor_pointer()
            .hover(|s| s.bg(c(tok(idx::INTERACTIVE_BACKGROUND_HOVER))))
            .on_click(cx.listener(|a, _, _, cx| super::nested::open(a, super::nested::Nested::FamilyCenter, cx)))
            .into_any_element(),
    )];
    let removal: Vec<(SharedString, AnyElement)> = [t("settings.account.disable"), t("settings.account.close")].into_iter().zip(acct::removal_rows(cx)).collect();
    let sections: Vec<Div> = [
        filtered(&q, Some(crate::t!("settings.account.info")), info_rows),
        filtered(&q, Some(crate::t!("settings.account.security")), security_rows),
        filtered(&q, Some(crate::t!("settings.account.status")), standing_rows),
        filtered(&q, Some(crate::t!("settings.account.family")), family_rows),
        filtered(&q, None, removal),
    ]
    .into_iter()
    .flatten()
    .collect();
    let last = sections.len().saturating_sub(1);
    div().children(sections.into_iter().enumerate().map(|(i, d)| if i < last { d.child(divider()) } else { d }))
}

impl SettingsViewHost for PhoenixApp {
    fn settings_page(&self, page: Page, cx: &mut Cx) -> Div {
        match page {
            Page::MyAccount => my_account(self, cx),
            Page::VoiceVideo => super::voice::render(self, cx),
            p => super::pages::render(self, super::pages::blocks(p), cx),
        }
    }

    fn profile_editor(&self, window: &mut Window, cx: &mut Cx) -> AnyElement {
        super::profile_editor::render(self, window, cx)
    }

    fn page_titles(page: Page) -> Vec<SharedString> {
        super::pages::titles(page)
    }

    fn page_matches(page: Page, q: &str) -> bool {
        super::pages::matches(page, q)
    }

    fn page_opened(&mut self, page: Page, cx: &mut Cx) {
        if page == Page::RegisteredGames {
            super::games::refresh(self, cx);
        }
    }

    fn close_settings(&mut self) {
        self.settings = None;
    }

    fn log_out(&mut self, cx: &mut Cx) {
        self.logout(cx);
    }

    fn debug_report(&self, window: &mut Window) -> String {
        let gpu = window.gpu_specs().map(crate::diagnostics::Gpu::from);
        crate::diagnostics::collect(gpu, &self.prefs.local).render()
    }

    fn version_line() -> String {
        crate::diagnostics::version_line()
    }

    fn log_dir() -> Option<std::path::PathBuf> {
        crate::logging::log_dir()
    }

    fn more_menu_open() -> bool {
        crate::ui::extra_menus::opened() == Some(crate::ui::extra_menus::Target::SettingsMore)
    }

    fn open_more_menu(at: gpui::Point<gpui::Pixels>, window: &mut Window) {
        crate::ui::extra_menus::open(crate::ui::extra_menus::Target::SettingsMore, at, window)
    }

    fn save_hwaccel(&mut self, on: bool) {
        self.prefs.local.ui.insert(crate::hwaccel::PREF.to_owned(), on as u64);
        self.prefs.local.save_blocking();
    }

    fn relaunch(cx: &mut gpui::App) {
        crate::hwaccel::relaunch(cx);
    }

    fn settings_overlays(cx: &mut Cx) -> Option<AnyElement> {
        super::authorized_apps::confirm_modal(cx)
    }
}
