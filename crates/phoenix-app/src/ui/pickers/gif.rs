use std::rc::Rc;

use gpui::{AnyElement, Context, IntoElement};

use super::{Pickers, PICKER_W, close, types::GifItem, with_app};
use crate::app::PhoenixApp;

pub use phoenix_pickers_ui::gif::{GifState, is_picked_gif, load_home, picked_gif_content, pin_favorite_tile, run, search_debounced};
use phoenix_pickers_ui::gif::{GifBody, GifEvent};

fn send(app: &mut PhoenixApp, gif: &GifItem, window: &mut gpui::Window, cx: &mut Context<PhoenixApp>) {
    let Some(ch) = app.sel.channel else { return };
    let fut = app.backend.send_message(ch, picked_gif_content(gif), None);
    super::detach(fut, cx);
    close(app, window, cx);
}

fn favorites(cx: &gpui::App) -> Vec<GifItem> {
    cx.global::<Pickers>().frecency.as_ref().map(|f| f.favorite_gifs.clone()).unwrap_or_default()
}

fn on_event(ev: GifEvent, w: &mut gpui::Window, cx: &mut gpui::App) {
    with_app(cx, w, move |a, w, cx| match ev {
        GifEvent::Favorites => {
            phoenix_pickers_ui::gif::show_favorites(favorites(cx), cx);
            cx.notify();
        }
        GifEvent::Trending => run(a, String::new(), cx),
        GifEvent::Category(name) => {
            if let Some(op) = cx.global::<Pickers>().open.as_ref() {
                let input = op.input.clone();
                input.update(cx, |s, cx| s.set_value(name.to_string(), w, cx));
            }
            run(a, name.to_string(), cx);
        }
        GifEvent::Pick(item) => send(a, &item, w, cx),
    });
}

pub fn render_body(_app: &PhoenixApp, cx: &mut Context<PhoenixApp>) -> AnyElement {
    let p = cx.global::<Pickers>();
    let props = GifBody {
        typed: p.open.as_ref().map(|o| !o.input.read(cx).value().trim().is_empty()).unwrap_or(false),
        favs: favorites(cx),
        picker: p.open.as_ref().map(|o| o.input.entity_id()),
        col_w: phoenix_pickers_ui::gif::col_width(PICKER_W),
        on_event: Rc::new(on_event),
        favorite: Box::new(|_, gif, group, cx| {
            let fav = phoenix_api::rest::frecency::NewFavoriteGif {
                url: gif.url.to_string(),
                src: gif.preview.to_string(),
                gif_src: None,
                width: gif.width,
                height: gif.height,
                format: crate::ui::chat::gif_favorite::format_of(&gif.preview),
            };
            crate::ui::chat::gif_favorite::in_picker(format!("pick-{}", gif.url), fav, group, cx).into_any_element()
        }),
    };
    phoenix_pickers_ui::gif::render_body(props, cx)
}
