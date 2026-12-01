use gpui::{AnyElement, Bounds, Context, Pixels, Point, Size, Window};
use phoenix_profile_ui::roles::RolesHost;

use crate::{app::PhoenixApp, model::Id};

impl RolesHost for PhoenixApp {
    fn ui_font() -> &'static str {
        crate::theme::FONT_UI()
    }

    fn role_removable(&self, guild: Id, target: Id, role: &crate::model::Role) -> bool {
        crate::ui::profile::role_removable(self, guild, target, role)
    }

    fn can_manage_roles(&self, guild: Id) -> bool {
        crate::ui::profile::can_manage_roles(self, guild)
    }

    fn open_role_picker(&mut self, guild: Id, user: Id, window: &mut Window, cx: &mut Context<Self>) {
        crate::ui::role_picker::open(guild, user, window, cx)
    }

    fn role_picker_anchor(b: Bounds<Pixels>, viewport: Size<Pixels>) {
        crate::ui::role_picker::note_anchor(b, viewport)
    }

    fn role_picker(&self, user: Id, cx: &mut Context<Self>) -> Option<AnyElement> {
        crate::ui::role_picker::render(self, user, cx)
    }

    fn remove_profile_role(&mut self, guild: Id, user: Id, role: &crate::model::Role, cx: &mut Context<Self>) {
        PhoenixApp::remove_profile_role(self, guild, user, role, cx)
    }

    fn open_role_menu(role: Id, pos: Point<Pixels>, window: &mut Window) {
        crate::ui::extra_menus::open(crate::ui::extra_menus::Target::ProfileRole(role), pos, window)
    }
}
