use gpui::Context;

use crate::app::PhoenixApp;
use crate::ui::modals::Modal;
use crate::ui::settings::LocalPrefs;
pub use phoenix_voice_ui::device_suggest::*;

impl DeviceSuggestHost for PhoenixApp {
    fn local_prefs_mut(&mut self) -> &mut LocalPrefs {
        &mut self.prefs.local
    }

    fn modal_open() -> bool {
        crate::actions::with_modal(|m| m.is_some())
    }

    fn offer_device_suggest(&mut self, s: Suggest, cx: &mut Context<Self>) {
        crate::actions::open_modal(Modal::DeviceSuggest(s), None);
        cx.notify();
    }

    fn with_device_suggest(f: &mut dyn FnMut(&mut Suggest)) {
        crate::actions::with_modal(|m| {
            if let Some(Modal::DeviceSuggest(s)) = m {
                f(s);
            }
        });
    }
}
