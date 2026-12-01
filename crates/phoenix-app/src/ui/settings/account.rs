use gpui::{AnyElement, Context, Div, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*};

use crate::{
    app::PhoenixApp,
    theme::{c, generated::idx, tok, z},
    ui::controls::{self, BtnKind},
};
pub use phoenix_settings_ui::widgets::{bold_desc, bracket_runs, linked_desc};
pub use phoenix_backend::types::account::{AccountInfo, set_from_user, info, set_activity_restricted, activity_restricted, set_dm_restricted, dm_restricted, set_connections, connections};

type Cx<'a> = Context<'a, PhoenixApp>;

pub use phoenix_settings_ui::nested::{account_standing as standing, fetch_sessions};

impl phoenix_settings_ui::nested::NestedHost for PhoenixApp {
    fn nested_toast(&mut self, msg: SharedString, cx: &mut Cx) {
        self.parity_toast(msg, cx);
    }
    fn open_mfa_flow(&mut self, flow: phoenix_settings_ui::nested::MfaFlow, window: &mut gpui::Window, cx: &mut Cx) {
        use crate::ui::modals::account_edit::{Confirm, Flow};
        use phoenix_settings_ui::nested::MfaFlow;
        let flow = match flow {
            MfaFlow::RemoveTotp => Flow::RemoveTotp,
            MfaFlow::DisableSms => Flow::Confirm(Confirm::DisableSms),
            MfaFlow::BackupCodes => Flow::Confirm(Confirm::BackupCodes),
        };
        self.open_account_edit(flow, window, cx);
    }
    fn security_key_menu_opened(id: &str) -> bool {
        matches!(crate::ui::extra_menus::opened(), Some(crate::ui::extra_menus::Target::SecurityKey { id: open, .. }) if open == id)
    }
    fn open_security_key_menu(id: String, name: SharedString, last: bool, at: gpui::Point<gpui::Pixels>, window: &mut gpui::Window) {
        crate::ui::extra_menus::open(crate::ui::extra_menus::Target::SecurityKey { id, name, last }, at, window)
    }
}

pub fn mask_email(e: &str) -> String {
    match e.split_once('@') {
        Some((local, domain)) => format!("{}@{domain}", "*".repeat(local.chars().count())),
        None => "*".repeat(e.chars().count()),
    }
}

pub fn mask_phone(p: &str) -> String {
    let n = p.chars().count();
    p.chars().enumerate().map(|(i, ch)| if i + 4 < n { '*' } else { ch }).collect()
}

pub(super) fn value(t: impl Into<SharedString>) -> Div {
    div()
        .text_size(z(16.))
        .line_height(z(20.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(c(tok(idx::TEXT_DEFAULT)))
        .whitespace_nowrap()
        .child(t.into())
}

pub(super) fn value_chevron(v: Option<SharedString>) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(z(16.))
        .children(v.map(value))
        .child(gpui::svg().path(crate::icons::path("mod/chevron-large-right")).size(z(24.)).text_color(c(tok(idx::INTERACTIVE_ICON_DEFAULT))))
        .into_any_element()
}

pub(super) fn reveal_button(id: &'static str, shown: bool, on: impl Fn(&mut PhoenixApp) + 'static, cx: &mut Cx) -> AnyElement {
    div()
        .id(id)
        .text_size(z(16.))
        .line_height(z(20.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(c(tok(idx::TEXT_BRAND)))
        .cursor_pointer()
        .on_click(cx.listener(move |a, _, _, cx| {
            on(a);
            cx.notify();
        }))
        .child(if shown { crate::t!("common.hide") } else { crate::t!("common.reveal") })
        .into_any_element()
}

fn leading_item(icon: &'static str, bg: gpui::Hsla, title: SharedString, desc: SharedString, trailing: AnyElement) -> AnyElement {
    div()
        .flex()
        .gap(z(12.))
        .mx(z(-12.))
        .p(z(12.))
        .min_h(z(48.))
        .rounded(z(16.))
        .child(
            div().w(z(48.)).flex_none().flex().items_center().child(
                div()
                    .size(z(48.))
                    .rounded(z(8.))
                    .bg(bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(gpui::svg().path(crate::icons::path(icon)).size(z(24.)).text_color(c(tok(idx::TEXT_DEFAULT)))),
            ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .justify_center()
                .gap(z(4.))
                .child(div().text_size(z(16.)).line_height(z(20.)).font_weight(FontWeight::MEDIUM).text_color(c(tok(idx::TEXT_STRONG))).child(title))
                .child(linked_desc(desc)),
        )
        .child(div().flex_none().flex().items_center().child(trailing))
        .into_any_element()
}

pub(super) fn standing_rows(info: &AccountInfo, cx: &mut Cx) -> Vec<AnyElement> {
    let mut rows = Vec::new();
    if let Some(adult) = info.adult {
        rows.push(leading_item(
            "user-circle",
            c(tok(idx::BACKGROUND_MOD_MUTED)),
            crate::t!("settings.account.age_group"),
            if adult { crate::t!("settings.account.age_adult_d") } else { crate::t!("settings.account.age_teen_d") },
            value(if adult { crate::t!("settings.account.age_adult") } else { crate::t!("settings.account.age_teen") }).into_any_element(),
        ));
    }
    let mut ok = c(tok(idx::STATUS_POSITIVE));
    ok.a = 0.078;
    let state = standing();
    rows.push(
        div()
            .id("acct-standing")
            .cursor_pointer()
            .on_click(cx.listener(|a, _, _, cx| super::nested::open(a, super::nested::Nested::Standing, cx)))
            .child(leading_item("check", ok, crate::t!("settings.account.status"), state.description(), value_chevron(Some(state.label()))))
            .into_any_element(),
    );
    rows
}

pub fn removal_flow(owns_server: bool, delete: bool) -> Option<crate::ui::modals::account_edit::Flow> {
    use crate::ui::modals::account_edit::{Confirm, Flow};
    (!owns_server).then_some(Flow::Confirm(if delete { Confirm::DeleteAccount } else { Confirm::DisableAccount }))
}

pub fn owns_team(teams: &serde_json::Value, me: u64) -> bool {
    teams.as_array().is_some_and(|a| a.iter().any(|t| t.get("owner_user_id").and_then(serde_json::Value::as_str).and_then(|s| s.parse::<u64>().ok()) == Some(me)))
}

fn removal_alert(title: SharedString, body: SharedString, window: &mut gpui::Window) {
    crate::actions::open_modal(
        crate::ui::modals::Modal::Form(crate::ui::modals::Form {
            title,
            subtitle: Some(body),
            fields: Vec::new(),
            choices: Vec::new(),
            choice: None,
            check: None,
            submit: crate::t!("common.okay"),
            danger: false,
            on_submit: std::rc::Rc::new(|_, _, _, _| {}),
            preview: None,
            width: 440.,
        }),
        Some(window),
    );
}

fn start_removal(a: &mut PhoenixApp, delete: bool, window: &mut gpui::Window, cx: &mut Cx) {
    let me = a.me.id;
    let fut = a.backend.teams();
    cx.spawn_in(window, async move |this, cx| {
        let teams = fut.await.unwrap_or(serde_json::Value::Null);
        let _ = this.update_in(cx, |a, window, cx| {
            if owns_team(&teams, me.0) {
                removal_alert(crate::t!("acct.owns_teams_title"), crate::t!("acct.owns_teams_body"), window);
            } else {
                let owns = a.guilds.iter().any(|g| g.owner == Some(me));
                match removal_flow(owns, delete) {
                    Some(flow) => a.open_account_edit(flow, window, cx),
                    None => removal_alert(crate::t!("acct.owns_servers_title"), crate::t!("acct.owns_servers_body"), window),
                }
            }
            cx.notify();
        });
    })
    .detach();
}

pub(super) fn removal_rows(cx: &mut Cx) -> Vec<AnyElement> {
    let disable = controls::button("acct-disable", crate::t!("settings.account.disable_btn"), BtnKind::CriticalSecondary)
        .on_click(cx.listener(|a, _, w, cx| start_removal(a, false, w, cx)));
    let delete = controls::button("acct-delete", crate::t!("settings.account.delete_btn"), BtnKind::Critical).on_click(cx.listener(|a, _, w, cx| start_removal(a, true, w, cx)));
    vec![
        controls::control_item(crate::t!("settings.account.disable"), Some(crate::t!("settings.account.disable_d")), Some(disable.into_any_element()))
            .into_any_element(),
        controls::control_item(crate::t!("settings.account.close"), Some(crate::t!("settings.account.close_d")), Some(delete.into_any_element()))
            .into_any_element(),
    ]
}

pub fn sessions() -> Option<usize> {
    super::sessions::list().map(|l| l.len())
}

#[cfg(test)]
mod tests {
    #[test]
    fn removal_follows_the_client() {
        use crate::ui::modals::account_edit::{Confirm, Flow};
        assert_eq!(super::removal_flow(true, true), None);
        assert_eq!(super::removal_flow(false, false), Some(Flow::Confirm(Confirm::DisableAccount)));
        assert_eq!(super::removal_flow(false, true), Some(Flow::Confirm(Confirm::DeleteAccount)));
        let teams = serde_json::json!([{ "id": "1", "owner_user_id": "7" }, { "id": "2", "owner_user_id": "8" }]);
        assert!(super::owns_team(&teams, 8));
        assert!(!super::owns_team(&teams, 9));
        assert!(!super::owns_team(&serde_json::Value::Null, 7));
    }

    #[test]
    fn masks_like_the_client() {
        assert_eq!(super::mask_email("abc@gmail.com"), "***@gmail.com");
        assert_eq!(super::mask_phone("+33612344599"), "********4599");
        assert_eq!(super::mask_phone("12"), "12");
    }
}
