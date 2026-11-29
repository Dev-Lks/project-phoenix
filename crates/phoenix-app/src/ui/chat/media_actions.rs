use std::cell::RefCell;
use std::rc::Rc;

use gpui::{AnyElement, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, svg};

use crate::app::PhoenixApp;
use crate::backend::AttachmentPatch;
use crate::model::{Attachment, AttachmentKind, Id};
use crate::theme::generated::idx;
use crate::theme::z;
use crate::ui::chat::icons::ChatIcon;
use crate::ui::chat::tk;

pub const BUTTON: f32 = 32.;

#[derive(Clone, Debug, Default)]
pub struct Owner {
    pub channel: Id,
    pub message: Id,
    pub attachments: Vec<Attachment>,
    pub has_content: bool,
}

thread_local! {
    static OWNER: RefCell<Option<Rc<Owner>>> = const { RefCell::new(None) };
}

pub fn set_owner(o: Option<Owner>) {
    OWNER.with(|c| *c.borrow_mut() = o.map(Rc::new));
}

fn owner_of(a: &Attachment) -> Option<Rc<Owner>> {
    OWNER.with(|c| c.borrow().clone()).filter(|o| a.id != Id::default() && o.attachments.iter().any(|x| x.id == a.id))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Edit,
    Remove,
    Download,
}

pub fn actions(a: &Attachment, own: bool, removable: bool, hide_media_options: bool) -> Vec<Action> {
    let mut out = Vec::new();
    if own {
        out.push(Action::Edit);
        if removable {
            out.push(Action::Remove);
        }
    }
    let download = match a.kind {
        AttachmentKind::Video | AttachmentKind::Audio => !hide_media_options,
        AttachmentKind::File => true,
        _ => false,
    };
    if download {
        out.push(Action::Download);
    }
    out
}

pub fn fit(n: usize, width: f32) -> usize {
    let slots = ((width - 8.) / BUTTON).floor().max(0.) as usize;
    n.min(slots)
}

fn removable(o: &Owner) -> bool {
    o.attachments.len() > 1 || o.has_content
}

pub fn bar(a: &Attachment, group: SharedString, width: f32, visual: bool) -> Option<AnyElement> {
    let owner = owner_of(a);
    let list = actions(a, owner.is_some(), owner.as_deref().is_some_and(removable), false);
    let keep = fit(list.len(), width);
    if keep == 0 {
        return None;
    }
    let skip = list.len() - keep;
    let url: SharedString = if a.original.is_empty() { a.url.clone() } else { a.original.clone() };
    let buttons = list.into_iter().skip(skip).map(|act| button(act, a, owner.clone(), url.clone()));
    Some(
        div()
            .absolute()
            .when(visual, |d| d.top(z(4.)).right(z(4.)))
            .when(!visual, |d| d.top(z(-8.)).right(z(-8.)).border_1().border_color(tk(idx::BACKGROUND_BASE_LOWER)))
            .rounded(z(5.))
            .overflow_hidden()
            .flex()
            .bg(tk(idx::BACKGROUND_BASE_LOW))
            .opacity(0.)
            .group_hover(group, |s| s.opacity(1.))
            .children(buttons)
            .into_any_element(),
    )
}

fn button(act: Action, a: &Attachment, owner: Option<Rc<Owner>>, url: SharedString) -> AnyElement {
    let (key, icon, tip) = match act {
        Action::Edit => ("edit", ChatIcon::Edit.path(), crate::t!("upload.modify")),
        Action::Remove => ("remove", ChatIcon::Trash.path(), crate::t!("media_actions.delete")),
        Action::Download => ("download", crate::icons::path("download"), crate::t!("media_actions.download")),
    };
    let critical = act == Action::Remove;
    let target = a.clone();
    let group: SharedString = format!("mact-{key}-{}", a.url).into();
    div()
        .id(gpui::ElementId::Name(format!("mact-{key}-{}", a.url).into()))
        .p(z(6.))
        .flex()
        .cursor_pointer()
        .when(!critical, |d| d.hover(|s| s.bg(tk(idx::INTERACTIVE_BACKGROUND_HOVER))).active(|s| s.bg(tk(idx::INTERACTIVE_BACKGROUND_ACTIVE))))
        .when(critical, |d| d.hover(|s| s.bg(tk(idx::CONTROL_CRITICAL_PRIMARY_BACKGROUND_DEFAULT))).active(|s| s.bg(tk(idx::CONTROL_CRITICAL_PRIMARY_BACKGROUND_ACTIVE))))
        .tooltip(crate::ui::tooltip::tip(tip))
        .group(group.clone())
        .child(
            svg()
                .path(icon)
                .flex_none()
                .size(z(20.))
                .text_color(tk(idx::INTERACTIVE_TEXT_DEFAULT))
                .group_hover(group.clone(), |s| s.text_color(tk(if critical { idx::CONTROL_CRITICAL_PRIMARY_TEXT_DEFAULT } else { idx::INTERACTIVE_TEXT_HOVER })))
                .group_active(group, |s| s.text_color(if critical { gpui::white() } else { tk(idx::INTERACTIVE_TEXT_ACTIVE) })),
        )
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            match (act, owner.as_deref()) {
                (Action::Edit, Some(o)) => open_edit(o.clone(), target.clone()),
                (Action::Remove, Some(o)) => open_remove(o.clone(), target.id),
                (Action::Download, _) => cx.open_url(&url),
                _ => {}
            }
        })
        .into_any_element()
}

pub fn edit_patch(list: &[Attachment], id: Id, description: &str, spoiler: bool) -> Vec<AttachmentPatch> {
    list.iter()
        .map(|x| {
            if x.id == id {
                AttachmentPatch { id, description: Some(description.to_owned()), spoiler: Some(spoiler) }
            } else {
                AttachmentPatch { id: x.id, ..Default::default() }
            }
        })
        .collect()
}

pub fn remove_patch(list: &[Attachment], id: Id) -> Vec<AttachmentPatch> {
    list.iter().filter(|x| x.id != id).map(|x| AttachmentPatch { id: x.id, ..Default::default() }).collect()
}

fn open_edit(o: Owner, a: Attachment) {
    use crate::ui::modals::{Field, Form, Modal};
    let visual = matches!(a.kind, AttachmentKind::Image | AttachmentKind::Video);
    let mut fields = vec![Field::new(crate::t!("upload.filename"), "".into(), a.filename.to_string()).disabled()];
    if visual {
        fields.push(Field::new(crate::t!("upload.description"), crate::t!("upload.description_ph"), a.description.as_deref().unwrap_or_default().to_owned()).rows(3).max_len(1024));
    }
    let preview = (a.kind == AttachmentKind::Image).then(|| {
        let src = crate::media::resized(&a.url, a.width.min(1024), a.height.min(1024));
        (gpui::ImageSource::from(src), a.width, a.height)
    });
    crate::actions::open_modal(
        Modal::Form(Form {
            title: crate::t!("upload.modify"),
            subtitle: None,
            fields,
            choices: Vec::new(),
            choice: None,
            check: Some((crate::t!("upload.mark_spoiler"), a.spoiler)),
            submit: crate::t!("upload.save"),
            danger: false,
            preview,
            width: 480.,
            on_submit: Rc::new(move |app: &mut PhoenixApp, v: Vec<String>, _: Option<usize>, cx: &mut gpui::Context<PhoenixApp>| {
                let mut v = v.into_iter().skip(1);
                let description = if visual { v.next().unwrap_or_default() } else { a.description.as_deref().unwrap_or_default().to_owned() };
                let spoiler = v.next().is_some_and(|s| s == "1");
                app.patch_attachments(o.channel, o.message, edit_patch(&o.attachments, a.id, description.trim(), spoiler), cx);
            }),
        }),
        None,
    );
}

fn open_remove(o: Owner, id: Id) {
    use crate::ui::modals::{Form, Modal};
    crate::actions::open_modal(
        Modal::Form(Form {
            title: crate::t!("media_actions.remove_title"),
            subtitle: Some(crate::t!("media_actions.remove_body")),
            fields: Vec::new(),
            choices: Vec::new(),
            choice: None,
            check: None,
            submit: crate::t!("media_actions.remove_confirm"),
            danger: true,
            preview: None,
            width: 440.,
            on_submit: Rc::new(move |app: &mut PhoenixApp, _: Vec<String>, _: Option<usize>, cx: &mut gpui::Context<PhoenixApp>| app.patch_attachments(o.channel, o.message, remove_patch(&o.attachments, id), cx)),
        }),
        None,
    );
}

impl PhoenixApp {
    pub(crate) fn patch_attachments(&mut self, channel: Id, message: Id, list: Vec<AttachmentPatch>, cx: &mut gpui::Context<Self>) {
        let fut = self.backend.patch_attachments(channel, message, list);
        cx.spawn(async move |this, cx| {
            let res = fut.await;
            let _ = this.update(cx, |this, cx| match res {
                Ok(m) => this.replace_message(m, cx),
                Err(e) => this.chat.error = Some(e.0.into()),
            });
        })
        .detach();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(id: u64, kind: AttachmentKind) -> Attachment {
        Attachment { id: Id(id), kind, url: format!("https://x/{id}").into(), ..Default::default() }
    }

    #[test]
    fn own_media_gets_edit_and_remove_others_only_download_where_allowed() {
        let img = at(1, AttachmentKind::Image);
        let vid = at(2, AttachmentKind::Video);
        let file = at(3, AttachmentKind::File);
        assert_eq!(actions(&img, true, true, false), vec![Action::Edit, Action::Remove]);
        assert_eq!(actions(&img, true, false, false), vec![Action::Edit]);
        assert!(actions(&img, false, false, false).is_empty());
        assert_eq!(actions(&vid, false, false, false), vec![Action::Download]);
        assert!(actions(&vid, false, false, true).is_empty());
        assert_eq!(actions(&file, true, true, true), vec![Action::Edit, Action::Remove, Action::Download]);
    }

    #[test]
    fn narrow_items_keep_the_last_buttons_that_fit() {
        assert_eq!(fit(3, 550.), 3);
        assert_eq!(fit(3, 72.), 2);
        assert_eq!(fit(3, 39.), 0);
    }

    #[test]
    fn patches_follow_the_client_bodies() {
        let list = vec![at(1, AttachmentKind::Image), at(2, AttachmentKind::Image)];
        let body = crate::backend::attachment_patch_body(&edit_patch(&list, Id(2), "alt", true));
        assert_eq!(body, serde_json::json!([{ "id": "1" }, { "id": "2", "description": "alt", "is_spoiler": true }]));
        let body = crate::backend::attachment_patch_body(&remove_patch(&list, Id(1)));
        assert_eq!(body, serde_json::json!([{ "id": "2" }]));
    }
}
