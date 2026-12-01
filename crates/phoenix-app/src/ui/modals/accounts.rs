use gpui::{AnyElement, App, Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*};

use crate::{
    app::PhoenixApp,
    theme::{c, generated::idx, tok, z},
    ui::{
        context_menu::MenuItem,
        controls::{BtnKind, button},
        modals::card,
    },
};

pub const MAX_ACCOUNTS: usize = 5;

thread_local! {
    static MENU: std::cell::Cell<Option<gpui::Point<gpui::Pixels>>> = const { std::cell::Cell::new(None) };
    static LIMIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn limit_shown() -> bool {
    LIMIT.with(std::cell::Cell::get)
}

pub fn request_add(app: &mut PhoenixApp, saved: usize, cx: &mut Context<PhoenixApp>) {
    if saved >= MAX_ACCOUNTS {
        LIMIT.with(|l| l.set(true));
        cx.notify();
        return;
    }
    LIMIT.with(|l| l.set(false));
    app.add_account(cx);
}

fn account_card(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> gpui::Div {
    let me = app.store.users.get(&app.store.me.id);
    let name = SharedString::from(app.store.me.name.to_string());
    let more = div()
        .id("acct-more")
        .size(z(32.))
        .flex_none()
        .rounded(z(8.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(c(tok(idx::BACKGROUND_MOD_SUBTLE))))
        .on_click(cx.listener(|_, ev: &gpui::ClickEvent, w, cx| {
            MENU.with(|m| m.set(Some(ev.position())));
            w.refresh();
            cx.notify();
        }))
        .child(gpui::svg().path(crate::icons::path("more-horizontal")).size(z(20.)).text_color(c(tok(idx::INTERACTIVE_TEXT_DEFAULT))));
    div().flex().px(z(16.)).py(z(12.)).child(
        div()
            .w_full()
            .flex()
            .items_center()
            .child(crate::ui::avatar(me, 40.))
            .child(
                div()
                    .ml(z(8.))
                    .max_w(gpui::relative(0.76))
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .text_size(z(16.))
                            .line_height(z(20.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(tok(idx::TEXT_STRONG)))
                            .flex()
                            .items_center()
                            .gap(z(8.))
                            .child(name)
                            .when(crate::demo_account::shown(), |d| d.child(crate::demo_account::badge())),
                    )
                    .child(
                        div()
                            .text_size(z(14.))
                            .line_height(z(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(tok(idx::TEXT_FEEDBACK_POSITIVE)))
                            .child(crate::t!("accounts.active")),
                    ),
            )
            .child(div().ml_auto().flex().items_center().gap(z(8.)).child(more)),
    )
}

fn saved_card(user: crate::model::User, cx: &mut Context<PhoenixApp>) -> gpui::Div {
    let id = user.id.0;
    let demo = id == crate::demo_account::ID;
    let switch = button(("acct-switch-to", id), crate::t!("accounts.switch"), BtnKind::Secondary).on_click(cx.listener(move |a, _, _, cx| {
        crate::actions::close_modal();
        a.switch_account(id, cx);
    }));
    div().flex().px(z(16.)).py(z(12.)).border_t_1().border_color(c(tok(idx::BORDER_SUBTLE))).child(
        div()
            .w_full()
            .flex()
            .items_center()
            .child(crate::ui::avatar(Some(&user), 40.))
            .child(
                div()
                    .ml(z(8.))
                    .max_w(gpui::relative(if demo { 0.3 } else { 0.6 }))
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(z(16.))
                    .line_height(z(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(tok(idx::TEXT_STRONG)))
                    .child(user.display_name.clone()),
            )
            .when(demo, |d| {
                d.child(div().ml(z(8.)).child(crate::demo_account::badge())).child(
                    div().ml(z(8.)).min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_size(z(12.)).text_color(c(tok(idx::TEXT_MUTED))).child(crate::t!("accounts.demo_hint")),
                )
            })
            .child(div().ml_auto().flex().items_center().child(switch)),
    )
}

pub fn render(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let demo = crate::demo_account::active();
    let mut list = div().flex().flex_col().rounded(z(8.)).bg(c(tok(idx::BACKGROUND_MOD_SUBTLE))).child(account_card(app, cx));
    for user in crate::demo_account::targets(app.store.me.id.0) {
        list = list.child(saved_card(user, cx));
    }
    let add = button("acct-add", crate::t!("status.add_account"), BtnKind::Secondary)
        .flex_1()
        .on_click(cx.listener(|a, _, _, cx| request_add(a, crate::saved_accounts::load().len(), cx)));
    let footer = div().w_full().flex().when(!demo, |d| d.child(add));
    let limit = limit_shown().then(|| div().mb(z(16.)).child(crate::ui::login_gate::inline_notice(crate::t!("accounts.limit", n = MAX_ACCOUNTS), None)));
    let mut body = div().relative().pb(z(16.)).children(limit).child(list);
    if let Some(pos) = MENU.with(|m| m.get()) {
        let e = cx.entity();
        let back = e.clone();
        let items = if demo && crate::demo_account::parked_id().is_some() {
            vec![MenuItem::action(crate::t!("accounts.demo_back"), None, move |_, _, cx: &mut App| {
                MENU.with(|m| m.set(None));
                back.update(cx, |a, cx| {
                    crate::actions::close_modal();
                    a.leave_demo(cx);
                });
            })]
        } else {
            vec![MenuItem::danger(crate::t!("accounts.log_out"), None, move |_, _, cx: &mut App| {
            MENU.with(|m| m.set(None));
            e.update(cx, |a, cx| {
                let id = a.store.me.id.0;
                let fut = a.backend.forget_account(id);
                cx.spawn(async move |_, _| {
                    let _ = fut.await;
                })
                .detach();
                crate::actions::close_modal();
                a.logout(cx);
            });
        })]
        };
        let dismiss: crate::ui::context_menu::Dismiss = std::rc::Rc::new(|w, _| {
            MENU.with(|m| m.set(None));
            w.refresh();
        });
        body = body.child(crate::ui::context_menu::render_anchored_at(pos, gpui::Anchor::TopLeft, items, dismiss, 40));
    }
    card(480., crate::t!("status.manage_accounts"), Some(crate::t!("accounts.subtitle")), body.into_any_element(), Some(footer.into_any_element()), cx)
}

impl PhoenixApp {
    pub fn open_switch_accounts(&mut self, cx: &mut Context<Self>) {
        self.people.close_overlays();
        MENU.with(|m| m.set(None));
        LIMIT.with(|l| l.set(false));
        crate::actions::open_modal(crate::ui::modals::Modal::SwitchAccounts, None);
        cx.notify();
    }
}
