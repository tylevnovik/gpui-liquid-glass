//! A native reader for a trusted, embedded HTML fragment. No address bar,
//! arbitrary URLs, script bridge or dependency on a remote service.
use super::*;

#[cfg(all(windows, feature = "webview"))]
mod windows_host;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WebStatus {
    #[default]
    Loading,
    Ready,
    Unavailable,
    Failed,
}

#[derive(Clone, PartialEq)]
struct Page {
    title: SharedString,
    body: &'static str,
    dark: bool,
}
#[cfg(any(test, all(windows, feature = "webview")))]
impl Page {
    fn source(&self) -> Option<String> {
        let colors = if self.dark {
            "#212123;color:#f5f5f7"
        } else {
            "#fff;color:#1d1d1f"
        };
        let title = self
            .title
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        let html = format!(
            r#"<!doctype html><html><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<title>{title}</title><style>body{{margin:12px 16px;font:15px/1.5 'Segoe UI',sans-serif;background:{colors}}}h2,p{{margin:0 0 .55em}}img{{max-width:100%}}</style></head><body>{}</body></html>"#,
            self.body
        );
        // NavigateToString accepts up to 2 MiB. Include the UTF-16 terminator.
        (!html.contains('\0') && html.encode_utf16().count() < 1_048_576).then_some(html)
    }
}

/// Native WebView2 child window for app-owned documents such as offline help.
/// Supply only trusted static HTML. The content policy is not a sanitizer.
/// Pass `visible(false)` when presenting a GPUI overlay over the native child.
/// With WebView2 absent or the `webview` feature disabled, the fallback remains
/// available. Callers own history and permission to open the viewer.
#[derive(gpui::IntoElement)]
pub struct WebView {
    id: &'static str,
    title: SharedString,
    body: &'static str,
    visible: bool,
    change: Option<Handler<WebStatus>>,
    fallback: Option<AnyElement>,
}

impl WebView {
    pub fn new(id: &'static str, title: impl Into<SharedString>, body: &'static str) -> Self {
        Self {
            id,
            title: title.into(),
            body,
            visible: true,
            change: None,
            fallback: None,
        }
    }
    pub fn visible(mut self, value: bool) -> Self {
        self.visible = value;
        self
    }
    pub fn on_status(mut self, f: impl Fn(&WebStatus, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
    pub fn fallback(mut self, fallback: impl IntoElement) -> Self {
        self.fallback = Some(fallback.into_any_element());
        self
    }
}

struct State {
    status: Option<WebStatus>,
    #[cfg(all(windows, feature = "webview"))]
    native: Rc<windows_host::Native>,
    #[cfg(all(windows, feature = "webview"))]
    current: Option<Page>,
    #[cfg(all(windows, feature = "webview"))]
    started: Instant,
}

impl State {
    fn new(_w: &Window) -> Self {
        Self {
            status: None,
            #[cfg(all(windows, feature = "webview"))]
            native: windows_host::Native::new(_w),
            #[cfg(all(windows, feature = "webview"))]
            current: None,
            #[cfg(all(windows, feature = "webview"))]
            started: Instant::now(),
        }
    }
    #[cfg(all(windows, feature = "webview"))]
    fn update(&mut self, page: Page, w: &Window) -> WebStatus {
        if self.native.initialized()
            && self.current.as_ref() != Some(&page)
            && (self.current.is_none() || self.native.status() != WebStatus::Loading)
        {
            self.native.load(&page);
            self.current = Some(page);
            self.started = Instant::now();
        }
        if self.native.status() == WebStatus::Loading {
            if self.started.elapsed() > Duration::from_secs(15) {
                return WebStatus::Failed;
            }
            w.request_animation_frame();
        }
        self.native.status()
    }
    #[cfg(not(all(windows, feature = "webview")))]
    fn update(&mut self, _page: Page, _w: &Window) -> WebStatus {
        WebStatus::Unavailable
    }
}

impl RenderOnce for WebView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            title,
            body,
            change,
            visible,
            fallback,
        } = self;
        let p = Palette::get(cx);
        let state = w.use_keyed_state((ElementId::from(id), "webview"), cx, |w, _| State::new(w));
        let page = Page {
            title: title.clone(),
            body,
            dark: p.dark,
        };
        let status = state.update(cx, |s, cx| {
            let now = s.update(page, w);
            if s.status.replace(now) != Some(now)
                && let Some(f) = change
            {
                w.defer(cx, move |w, cx| f(&now, w, cx));
            }
            now
        });
        let mut host = div()
            .size_full()
            .relative()
            .bg(p.panel())
            .id(id)
            .role(Role::Group)
            .aria_label(title.clone());
        if status != WebStatus::Ready || !visible {
            host = host.child(if status == WebStatus::Loading && visible {
                row()
                    .size_full()
                    .justify_center()
                    .gap(px(9.))
                    .child(ActivityIndicator::new())
                    .child(text(title.clone(), 14., p.muted))
                    .into_any_element()
            } else {
                fallback.unwrap_or_else(|| text(title.clone(), 14., p.ink).into_any_element())
            });
        }
        #[cfg(all(windows, feature = "webview"))]
        {
            let host_state = state.read(cx).native.clone();
            // A child HWND cannot be clipped by GPUI's GPU mask. Intersect
            // with the document scrollport before publishing physical pixels.
            host = host.child(
                canvas(
                    move |bounds, w, _cx| {
                        let clipped = bounds.intersect(&w.content_mask().bounds);
                        let physical = |v: Pixels| (f32::from(v) * w.scale_factor()).round() as i32;
                        let show = visible
                            && status == WebStatus::Ready
                            && clipped.size.width > px(1.)
                            && clipped.size.height > px(1.);
                        host_state.position(show.then(|| {
                            [
                                physical(clipped.left()),
                                physical(clipped.top()),
                                physical(clipped.right()),
                                physical(clipped.bottom()),
                            ]
                        }));
                        #[cfg(feature = "capture")]
                        if _cx.has_global::<crate::capture::Preview>() {
                            let x = |raw: i32| px(raw as f32 / w.scale_factor());
                            let measured = host_state.measured(&title).map(|[l, t, r, b]| {
                                Bounds::new(point(x(l), x(t)), size(x(r - l), x(b - t)))
                            });
                            crate::capture::record(
                                &format!("{id}-child"),
                                measured.as_slice(),
                                _cx,
                            );
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            );
        }
        host
    }
}

#[cfg(test)]
mod tests {
    use super::Page;
    #[test]
    fn documents_escape_titles_and_reject_truncation() {
        let page = Page {
            title: "<Page & notes>".into(),
            body: "<p>Hi</p>",
            dark: true,
        };
        let source = page.source().unwrap();
        assert!(source.contains("&lt;Page &amp; notes&gt;"));
        assert!(source.contains("default-src 'none'"));
        assert!(
            Page {
                body: "A\0B",
                ..page
            }
            .source()
            .is_none()
        );
    }
}
