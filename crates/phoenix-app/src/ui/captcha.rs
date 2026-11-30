use std::cell::RefCell;
use std::rc::Rc;

use futures::StreamExt;
use futures::channel::{mpsc, oneshot};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div, prelude::*};
use parking_lot::Mutex;

use crate::app::PhoenixApp;
use crate::theme::{c, generated::idx, tok, z};
use crate::ui::controls::{BtnKind, button};

enum Msg {
    Show { url: String, embed: String, cancel: oneshot::Sender<()> },
    Dismiss,
}

struct State {
    url: String,
    embed: String,
    cancel: Option<oneshot::Sender<()>>,
    started: bool,
    #[cfg(all(feature = "captcha-webview", any(target_os = "windows", target_os = "macos")))]
    view: Option<web::View>,
}

static TX: Mutex<Option<mpsc::UnboundedSender<Msg>>> = Mutex::new(None);

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

pub fn install(cx: &mut Context<PhoenixApp>) {
    let (tx, mut rx) = mpsc::unbounded();
    *TX.lock() = Some(tx);
    cx.spawn(async move |this, cx| {
        while let Some(msg) = rx.next().await {
            STATE.with(|s| {
                let mut s = s.borrow_mut();
                match msg {
                    Msg::Show { url, embed, cancel } => {
                        *s = Some(State {
                            url,
                            embed,
                            cancel: Some(cancel),
                            started: false,
                            #[cfg(all(feature = "captcha-webview", any(target_os = "windows", target_os = "macos")))]
                            view: None,
                        })
                    }
                    Msg::Dismiss => *s = None,
                }
            });
            if this.update(cx, |_, cx| cx.notify()).is_err() {
                break;
            }
        }
    })
    .detach();
}

pub fn present(url: String, embed: String) -> Option<oneshot::Receiver<()>> {
    let (cancel, rx) = oneshot::channel();
    let tx = TX.lock();
    tx.as_ref()?.unbounded_send(Msg::Show { url, embed, cancel }).ok()?;
    Some(rx)
}

pub fn dismiss() {
    if let Some(tx) = TX.lock().as_ref() {
        let _ = tx.unbounded_send(Msg::Dismiss);
    }
}

fn cancel() {
    STATE.with(|s| {
        if let Some(mut st) = s.borrow_mut().take()
            && let Some(tx) = st.cancel.take()
        {
            let _ = tx.send(());
        }
    });
}

fn css_color(h: gpui::Hsla) -> String {
    let r = gpui::Rgba::from(h);
    format!("rgba({},{},{},{:.3})", (r.r * 255.).round(), (r.g * 255.).round(), (r.b * 255.).round(), r.a)
}

pub fn page_css() -> String {
    [
        ("page", idx::BACKGROUND_BASE_LOWEST),
        ("scrim", idx::BACKGROUND_SCRIM),
        ("surface", idx::BACKGROUND_SURFACE_HIGH),
        ("border", idx::BORDER_SUBTLE),
        ("strong", idx::TEXT_STRONG),
        ("subtle", idx::TEXT_SUBTLE),
        ("muted", idx::TEXT_MUTED),
        ("icon", idx::CONTROL_ICON_ONLY_ICON_DEFAULT),
        ("icon-hover", idx::CONTROL_ICON_ONLY_BACKGROUND_HOVER),
    ]
    .iter()
    .map(|(k, i)| format!("--{k}:{};", css_color(c(tok(*i)))))
    .collect()
}

pub fn render(window: &mut Window, cx: &mut Context<PhoenixApp>) -> Option<AnyElement> {
    let (url, first) = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let st = s.as_mut()?;
        let first = !st.started;
        st.started = true;
        #[cfg(all(feature = "captcha-webview", any(target_os = "windows", target_os = "macos")))]
        {
            if first {
                st.view = web::View::open(window, &st.embed);
            }
            if let Some(v) = &st.view {
                v.fit(window);
                return Some((None, false));
            }
        }
        let _ = &st.embed;
        Some((Some(st.url.clone()), first))
    })?;
    let url = url?;
    if first {
        cx.open_url(&url);
    }
    let _ = &window;
    let close: crate::ui::modal::Action = Rc::new(|w, _| {
        cancel();
        w.refresh();
    });
    let body = div()
        .pb(z(8.))
        .text_size(z(16.))
        .line_height(z(20.))
        .text_color(c(tok(idx::TEXT_DEFAULT)))
        .child(crate::t!("captcha.in_browser"));
    let footer = div()
        .flex_1()
        .flex()
        .gap(z(8.))
        .child(button("captcha-cancel", crate::t!("common.cancel"), BtnKind::Secondary).flex_1().on_click({
            let close = close.clone();
            move |_, w, cx| close(w, cx)
        }))
        .child(button("captcha-open", crate::t!("captcha.open_again"), BtnKind::Primary).flex_1().on_click(move |_, _, cx| cx.open_url(&url)));
    Some(crate::ui::modals::card_with(
        440.,
        crate::t!("captcha.modal_title"),
        Some(crate::t!("captcha.modal_subtitle")),
        body.into_any_element(),
        Some(footer.into_any_element()),
        close,
    ))
}

#[cfg(all(feature = "captcha-webview", any(target_os = "windows", target_os = "macos")))]
mod web {
    use gpui::Window;
    use wry::dpi::{LogicalPosition, LogicalSize};

    pub struct View(wry::WebView);

    fn bounds(window: &Window) -> wry::Rect {
        let vp = window.viewport_size();
        wry::Rect { position: LogicalPosition::new(0.0, 0.0).into(), size: LogicalSize::new(f64::from(f32::from(vp.width)), f64::from(f32::from(vp.height))).into() }
    }

    impl View {
        pub fn open(window: &Window, url: &str) -> Option<Self> {
            let view = wry::WebViewBuilder::new().with_url(url).with_transparent(true).with_focused(true).with_bounds(bounds(window)).build_as_child(window);
            match view {
                Ok(v) => Some(Self(v)),
                Err(e) => {
                    tracing::warn!("captcha: embedded webview unavailable: {e}");
                    None
                }
            }
        }

        pub fn fit(&self, window: &Window) {
            let _ = self.0.set_bounds(bounds(window));
        }
    }
}
