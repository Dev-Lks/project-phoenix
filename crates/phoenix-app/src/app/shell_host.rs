use super::*;
use phoenix_shell_ui::main_window::{Regions, ShellHost};

impl ShellHost for PhoenixApp {
    fn shell_title(&mut self, window: &mut Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        ui::title_bar::render(self, window, cx).into_any_element()
    }

    fn shell_regions(&mut self, cx: &mut Context<Self>) -> Regions {
        let regions = self.regions.get_or_insert_with(|| ui::region::Regions::new(cx));
        Regions { rail: regions.rail(), sidebar: regions.sidebar(), pane: regions.pane() }
    }

    fn shell_notice(&mut self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        crate::demo_account::notice(self, cx)
            .or_else(|| ui::join_flow::lurker_banner(self, cx))
            .or_else(|| ui::voice_elsewhere::notice(self, cx))
            .or_else(|| ui::no_input::notice(self, cx))
            .or_else(|| crate::streamer::notice(self, cx))
            .or_else(|| ui::view_as::notice(self, cx))
    }

    fn shell_panels(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        ui::sidebar::panels(self, cx).into_any_element()
    }

    fn shell_notice_height(&self) -> gpui::Pixels {
        crate::theme::z(crate::streamer::NOTICE_H)
    }
}
