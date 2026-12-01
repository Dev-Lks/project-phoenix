use gpui::{Context, SharedString};

pub use phoenix_modals_ui::friend_requests::*;

use crate::{
    app::PhoenixApp,
    model::Id,
    ui::{
        home::data::{NavRequest, RelAction, Relationship},
        modals::Modal,
    },
};

impl FriendRequestsHost for PhoenixApp {
    fn relationships(&self) -> &[Relationship] {
        &self.nav.relationships
    }

    fn relationship_action(&mut self, user: Id, action: RelAction, cx: &mut Context<Self>) {
        PhoenixApp::relationship_action(self, user, action, cx);
    }

    fn accept_friend_request(&mut self, user: Id, cx: &mut Context<Self>) {
        PhoenixApp::accept_friend_request(self, user, cx);
    }

    fn open_friend_profile(&mut self, user: Id, cx: &mut Context<Self>) {
        self.open_profile_modal(user, cx);
    }

    fn friend_action_button(id: (&'static str, u64), name: &str, accept: bool, tip: SharedString) -> gpui::Stateful<gpui::Div> {
        crate::ui::home::friends::action_button(id, name, accept, tip)
    }
}

impl PhoenixApp {
    pub fn open_spam_requests(&mut self, cx: &mut Context<Self>) {
        crate::actions::open_modal(Modal::SpamRequests, None);
        cx.notify();
    }

    pub fn confirm_clear_pending(&mut self, count: usize, cx: &mut Context<Self>) {
        crate::actions::open_modal(Modal::ClearPending(count), None);
        cx.notify();
    }

    pub fn accept_friend_request(&mut self, user: Id, cx: &mut Context<Self>) {
        self.nav_request(NavRequest::Relationship { user, action: RelAction::Accept }, cx, move |_, res, cx| {
            if let Err(e) = res
                && crate::ui::home::add_friend::Failure::decode(&e.0).is_some_and(|f| f.code == Some(crate::ui::home::add_friend::NO_CONFIRMATION))
            {
                crate::actions::open_modal(Modal::AcceptStranger(user), None);
                cx.notify();
            }
        });
    }
}
