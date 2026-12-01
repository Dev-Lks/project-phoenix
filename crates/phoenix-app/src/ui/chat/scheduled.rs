use std::rc::Rc;

use chrono::Local;
use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, div, prelude::*,
};
use phoenix_api::{models::Snowflake, rest::guild_manage::AdminCall};

pub use phoenix_chat_ui::scheduled::*;

use crate::{
    actions::{ActionRequest, open_modal, with_modal},
    app::PhoenixApp,
    model::Id,
    theme::{c, generated::idx, tok, z},
    ui::{
        context_menu::MenuItem,
        controls::{BtnKind, button},
        modals::{Modal, card, close_action, field_label},
    },
};

thread_local! {
    static LIST_SCROLL: gpui::ScrollHandle = gpui::ScrollHandle::new();
}

pub fn menu_items(e: &gpui::Entity<PhoenixApp>, channel: Id) -> Vec<MenuItem> {
    let mut items: Vec<MenuItem> = presets(Local::now())
        .into_iter()
        .map(|(key, at)| {
            let e = e.clone();
            MenuItem::action(crate::t!(key), None, move |_, _, cx: &mut App| {
                set_draft(channel, Some(at));
                e.update(cx, |a, cx| {
                    a.chat.attach_menu = false;
                    cx.notify();
                });
            })
        })
        .collect();
    items.push(MenuItem::Separator);
    let e = e.clone();
    items.push(MenuItem::action(
        crate::t!("sched.custom"),
        None,
        move |_, _, cx: &mut App| {
            e.update(cx, |a, cx| {
                a.chat.attach_menu = false;
                a.open_schedule(channel, cx)
            })
        },
    ));
    items
}

pub fn bar(app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let ch = app.sel.channel?;
    let at = draft(ch)?;
    Some(
        div()
            .id("sched-bar")
            .h(z(34.))
            .rounded_t(z(8.))
            .flex()
            .items_center()
            .cursor_pointer()
            .on_click(cx.listener(move |a, _, _, cx| a.open_schedule(ch, cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .ml(z(16.))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(z(14.))
                    .line_height(z(18.))
                    .text_color(c(tok(idx::TEXT_DEFAULT)))
                    .child(bar_text(at)),
            )
            .child(
                div()
                    .id("sched-clear")
                    .mr(z(4.))
                    .px(z(12.))
                    .h(z(32.))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.stop_propagation();
                        set_draft(ch, None);
                        cx.notify();
                    }))
                    .child(
                        gpui::svg()
                            .path(crate::icons::path("close"))
                            .size(z(16.))
                            .text_color(c(tok(idx::INTERACTIVE_TEXT_DEFAULT))),
                    ),
            )
            .into_any_element(),
    )
}

fn field(
    id: &'static str,
    value: SharedString,
    open: bool,
    which: u8,
    cx: &mut Context<PhoenixApp>,
) -> gpui::Stateful<gpui::Div> {
    let base = if which == 0 {
        date_field(id, value)
    } else {
        crate::ui::controls::select_field(id, value)
    };
    base.when(open, |d| d.border_color(c(tok(idx::INPUT_BORDER_ACTIVE))))
        .on_click(cx.listener(move |_, _, _, cx| {
            let mut at = None;
            with_modal(|m| {
                if let Some(Modal::Schedule(p)) = m {
                    p.open = if p.open == Some(which) {
                        None
                    } else {
                        Some(which)
                    };
                    p.month = None;
                    at = (p.open == Some(1)).then_some(p.at);
                }
            });
            if let Some(at) = at {
                let ix = slots(local(at).date_naive())
                    .iter()
                    .position(|t| *t == at)
                    .unwrap_or(0);
                LIST_SCROLL.with(|h| h.scroll_to_top_of_item(ix));
            }
            cx.notify();
        }))
}

fn list(options: Vec<(SharedString, i64, bool)>, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let scroll = LIST_SCROLL.with(|h| h.clone());
    time_list(
        options,
        &scroll,
        Rc::new(|at| {
            set_picker(|p| {
                p.at = at;
                p.open = None;
            })
        }),
        cx,
    )
}

fn set_picker(f: impl FnOnce(&mut Picker)) {
    with_modal(|m| {
        if let Some(Modal::Schedule(p)) = m {
            f(p);
        }
    });
}

fn calendar(p: &Picker, now: i64, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let (first, last) = p.bounds(now);
    let pick: Rc<dyn Fn(CalPick)> = Rc::new(|pk| {
        set_picker(|p| match pk {
            CalPick::Day(d) => {
                p.at = with_day(p.at, d);
                p.open = None;
                p.month = None;
            }
            CalPick::Month(m) => p.month = Some(m),
        })
    });
    calendar_view(
        local(p.at).date_naive(),
        p.month,
        first,
        last,
        now,
        pick,
        cx,
    )
}

pub fn render(p: &Picker, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let now = Local::now().timestamp();
    let cur = local(p.at);
    let err = p.problem(now);
    let time_opts = slots(cur.date_naive())
        .into_iter()
        .map(|t| {
            (
                SharedString::from(crate::i18n::clock(local(t))),
                t,
                t == p.at,
            )
        })
        .collect();
    let date = div()
        .flex_1()
        .relative()
        .flex()
        .flex_col()
        .child(field_label(crate::t!("sched.date"), true))
        .child(field(
            "sched-date",
            crate::i18n::medium_date(cur.date_naive()).into(),
            p.open == Some(0),
            0,
            cx,
        ))
        .when(p.open == Some(0), |d| {
            d.child(div().relative().child(calendar(p, now, cx)))
        });
    let time = div()
        .flex_1()
        .relative()
        .flex()
        .flex_col()
        .child(field_label(crate::t!("sched.time"), true))
        .child(field(
            "sched-time",
            p.time_label(),
            p.open == Some(1),
            1,
            cx,
        ))
        .when_some(err, |d, k| {
            d.child(
                div()
                    .mt(z(8.))
                    .text_size(z(12.))
                    .line_height(z(16.))
                    .text_color(c(tok(idx::TEXT_FEEDBACK_CRITICAL)))
                    .child(crate::t!(k)),
            )
        })
        .when(p.open == Some(1), |d| {
            d.child(div().relative().child(list(time_opts, cx)))
        });
    let body = div().flex().gap(z(16.)).pb(z(16.)).child(date).child(time);
    let (channel, at, editing, existing, reminder, poll) = (
        p.channel,
        p.at,
        p.editing && p.existing.is_none(),
        p.existing,
        p.reminder,
        p.poll,
    );
    let close = close_action(cx);
    let secondary = if editing {
        crate::t!("sched.clear")
    } else {
        crate::t!("common.cancel")
    };
    let (title, primary) = if reminder.is_some() {
        (
            crate::t!("msg.remind_custom_title"),
            crate::t!("common.save"),
        )
    } else if existing.is_some() {
        (crate::t!("sched.update_title"), crate::t!("sched.update"))
    } else {
        (crate::t!("sched.title"), crate::t!("sched.set"))
    };
    let footer = div()
        .w_full()
        .flex()
        .gap(z(8.))
        .child(
            button("sched-cancel", secondary, BtnKind::Secondary)
                .flex_1()
                .on_click(move |_, w, cx| {
                    if poll {
                        crate::actions::close_modal();
                        crate::ui::modals::poll_create::restore(editing.then_some(None));
                        w.refresh();
                        return;
                    }
                    if editing {
                        set_draft(channel, None);
                    }
                    close(w, cx)
                }),
        )
        .child(
            button("sched-set", primary, BtnKind::Primary)
                .flex_1()
                .when(err.is_some(), |d| d.opacity(0.5).cursor_default())
                .on_click(cx.listener(move |a, _, _, cx| {
                    if let Some(msg) = reminder {
                        crate::actions::close_modal();
                        a.remind_message(channel, msg, at.max(0) as u64, cx);
                    } else if problem(at, Local::now().timestamp()).is_none() && poll {
                        crate::actions::close_modal();
                        crate::ui::modals::poll_create::restore(Some(Some(at)));
                    } else if problem(at, Local::now().timestamp()).is_none() {
                        crate::actions::close_modal();
                        match existing {
                            Some(id) => a.reschedule(id, at, cx),
                            None => set_draft(channel, Some(at)),
                        }
                    }
                    cx.notify();
                })),
        );
    card(
        480.,
        title,
        None,
        body.into_any_element(),
        Some(footer.into_any_element()),
        cx,
    )
}

pub struct SchedEdit {
    pub id: Id,
    pub flags: u64,
    pub input: gpui::Entity<gpui_component::input::InputState>,
    _sub: gpui::Subscription,
}

impl PhoenixApp {
    pub fn open_schedule(&mut self, channel: Id, cx: &mut Context<Self>) {
        let editing = draft(channel).is_some();
        let at = draft(channel).unwrap_or_else(|| default_at(Local::now()));
        open_modal(
            Modal::Schedule(Picker {
                channel,
                at,
                editing,
                open: None,
                existing: None,
                month: None,
                reminder: None,
                poll: false,
            }),
            None,
        );
        cx.notify();
    }

    pub fn open_custom_reminder(&mut self, channel: Id, msg: Id, cx: &mut Context<Self>) {
        self.chat.menu = None;
        let at = Local::now().timestamp();
        open_modal(
            Modal::Schedule(Picker {
                channel,
                at,
                editing: false,
                open: None,
                existing: None,
                month: None,
                reminder: Some(msg),
                poll: false,
            }),
            None,
        );
        cx.notify();
    }

    pub fn edit_scheduled_time(&mut self, id: Id, at: i64, cx: &mut Context<Self>) {
        open_modal(
            Modal::Schedule(Picker {
                channel: Id(0),
                at,
                editing: true,
                open: None,
                existing: Some(id),
                month: None,
                reminder: None,
                poll: false,
            }),
            None,
        );
        cx.notify();
    }

    fn scheduled_call(&mut self, call: AdminCall, toast: SharedString, cx: &mut Context<Self>) {
        self.action(ActionRequest::Admin(call), cx, move |a, r, cx| {
            match r {
                Ok(_) => a.parity_toast(toast, cx),
                Err(e) => a.parity_toast(e.0, cx),
            }
            a.reload_scheduled(cx);
        });
    }

    pub fn reschedule(&mut self, id: Id, at: i64, cx: &mut Context<Self>) {
        let call = AdminCall::EditScheduled {
            id: Snowflake(id.0),
            at: Some(iso(at)),
            content: None,
            flags: None,
        };
        self.scheduled_call(call, crate::t!("sched.updated"), cx);
    }

    pub fn scheduled_send_now(&mut self, id: Id, cx: &mut Context<Self>) {
        self.scheduled_call(
            AdminCall::SendScheduledNow {
                id: Snowflake(id.0),
            },
            crate::t!("sched.sent"),
            cx,
        );
    }

    pub fn edit_scheduled_message(
        &mut self,
        id: Id,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let Some(m) = self.parity.inbox.scheduled.iter().find(|m| m.id == id) else {
            return;
        };
        let (content, flags) = (m.content.clone(), m.flags);
        let input = cx.new(|cx| gpui_component::input::InputState::new(window, cx));
        input.update(cx, |s, cx| {
            s.set_value(content, window, cx);
            s.focus(window, cx);
        });
        let sub = cx.subscribe_in(
            &input,
            window,
            |this, _, ev: &gpui_component::input::InputEvent, window, cx| {
                if let gpui_component::input::InputEvent::PressEnter { shift: false, .. } = ev {
                    this.save_scheduled_edit(window, cx);
                }
            },
        );
        self.parity.inbox.sched_edit = Some(SchedEdit {
            id,
            flags,
            input,
            _sub: sub,
        });
        cx.notify();
    }

    pub fn cancel_scheduled_edit(&mut self, _: &mut gpui::Window, cx: &mut Context<Self>) {
        self.parity.inbox.sched_edit = None;
        cx.notify();
    }

    pub fn save_scheduled_edit(&mut self, _: &mut gpui::Window, cx: &mut Context<Self>) {
        let Some(ed) = self.parity.inbox.sched_edit.take() else {
            return;
        };
        let text = ed.input.read(cx).value().trim().to_string();
        if text.is_empty() {
            self.cancel_scheduled(ed.id, cx);
            return;
        }
        if let Some(m) = self
            .parity
            .inbox
            .scheduled
            .iter_mut()
            .find(|m| m.id == ed.id)
        {
            if m.content.as_ref() == text.as_str() {
                cx.notify();
                return;
            }
            m.content = text.clone().into();
        }
        self.scheduled_call(
            edit_content_call(ed.id, text, ed.flags),
            crate::t!("sched.updated"),
            cx,
        );
        cx.notify();
    }

    pub fn cancel_scheduled(&mut self, id: Id, cx: &mut Context<Self>) {
        self.parity.inbox.scheduled.retain(|m| m.id != id);
        self.scheduled_call(
            AdminCall::DeleteScheduled {
                id: Snowflake(id.0),
            },
            crate::t!("sched.cancelled"),
            cx,
        );
    }

    pub fn send_scheduled(
        &mut self,
        channel: Id,
        at: i64,
        message: phoenix_api::rest::CreateMessage,
        cx: &mut Context<Self>,
    ) {
        set_draft(channel, None);
        let call = create_call(channel, at, &message);
        self.action(ActionRequest::Admin(call), cx, move |a, r, cx| match r {
            Ok(_) => a.parity_toast(done_text(at), cx),
            Err(e) => a.parity_toast(crate::t!("sched.failed", e = e.0), cx),
        });
        cx.notify();
    }
}
