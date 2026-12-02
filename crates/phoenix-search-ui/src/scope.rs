use gpui::App;
use phoenix_backend::{state::Slices, types::synced_map::get_pick};

use crate::results::Search;

pub fn cross_dm<H: Slices>(app: &H) -> bool {
    get_pick(&app.synced().proto, "dm-search") == 1
}

pub fn in_dm<H: Slices>(app: &H) -> bool {
    app.sel().guild.is_none() && app.sel().channel.is_some()
}

pub fn on_context_change<H: Slices>(app: &H, cx: &mut App) {
    let Some(req) = cx.try_global::<Search>().and_then(|s| s.0.as_ref()).and_then(|s| s.request.as_ref()) else { return };
    let sel = app.sel();
    let same = if req.all_dms {
        in_dm(app)
    } else if req.guild.is_some() {
        req.guild == sel.guild
    } else {
        sel.guild.is_none() && req.channel == sel.channel
    };
    if !same {
        cx.global_mut::<Search>().0 = None;
        cx.refresh_windows();
    }
}
