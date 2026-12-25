//! WebView2 callbacks run on the GPUI STA. Never block that thread, pump a
//! nested message loop, retain a GPUI borrow, or capture a strong controller
//! from one of its own callbacks.
use super::{Page, WebStatus, Window};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::cell::RefCell;
use std::{
    cell::{Cell, OnceCell},
    path::PathBuf,
    rc::Rc,
};
use webview2_com::{
    CreateCoreWebView2ControllerCompletedHandler as ControllerReady,
    CreateCoreWebView2EnvironmentCompletedHandler as EnvironmentReady,
    Microsoft::Web::WebView2::Win32::*, NavigationCompletedEventHandler,
    NavigationStartingEventHandler, NewWindowRequestedEventHandler, ProcessFailedEventHandler,
    take_pwstr,
};
use windows::{
    Win32::Foundation::{E_FAIL, HWND, RECT},
    core::{BOOL, Error, HSTRING, Interface, PCWSTR, PWSTR, Result},
};

struct Host(ICoreWebView2Controller);
impl Drop for Host {
    fn drop(&mut self) {
        // SAFETY: UI-thread-owned controller. Close releases the HWND and
        // unregisters all events before its final COM reference goes away.
        let _ = unsafe { self.0.Close() };
        #[cfg(feature = "capture")]
        crate::capture::WEB_WINDOWS.set(crate::capture::web_windows() - 1);
    }
}

#[derive(Default)]
pub(super) struct Native {
    host: OnceCell<Host>,
    status: Cell<WebStatus>,
    published: Cell<Option<RECT>>,
    navigation: Cell<Option<u64>>,
    waiting: RefCell<Option<String>>,
}

impl Native {
    pub(super) fn new(w: &Window) -> Rc<Self> {
        let state = Rc::new(Self::default());
        if state.start(w).is_err() {
            state.status.set(WebStatus::Unavailable);
        }
        state
    }
    fn start(self: &Rc<Self>, w: &Window) -> Result<()> {
        let fail = || Error::from(E_FAIL);
        let RawWindowHandle::Win32(raw) = HasWindowHandle::window_handle(w)
            .map_err(|_| fail())?
            .as_raw()
        else {
            return Err(fail());
        };
        let parent = HWND(raw.hwnd.get() as *mut _);
        let exe = std::env::current_exe().map_err(|_| fail())?;
        let folder = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or_else(fail)?)
            .join("GPUI Liquid Glass")
            .join(exe.file_name().ok_or_else(fail)?)
            .join("WebView2");
        let dir = HSTRING::from(folder.as_os_str());
        let weak = Rc::downgrade(self);
        let handler = EnvironmentReady::create(Box::new(move |hr, env| {
            let Some(state) = weak.upgrade() else {
                return Ok(());
            };
            if hr.is_err() || env.is_none_or(|env| state.create_controller(parent, &env).is_err()) {
                state.status.set(WebStatus::Unavailable);
            }
            Ok(())
        }));
        // SAFETY: GPUI initializes COM before opening the window. The loader
        // copies the directory and retains the callback until completion.
        unsafe { CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &dir, None, &handler) }
    }
    fn create_controller(
        self: &Rc<Self>,
        parent: HWND,
        env: &ICoreWebView2Environment,
    ) -> Result<()> {
        let weak = Rc::downgrade(self);
        let callback = ControllerReady::create(Box::new(move |hr, controller| {
            let host = controller.map(|controller| {
                #[cfg(feature = "capture")]
                crate::capture::WEB_WINDOWS.set(crate::capture::web_windows() + 1);
                Host(controller)
            });
            let Some(state) = weak.upgrade() else {
                return Ok(());
            };
            if hr.is_err() || host.is_none_or(|host| state.attach(host).is_err()) {
                state.status.set(WebStatus::Unavailable);
            }
            Ok(())
        }));
        // SAFETY: Only the live window's keyed state can reach this point.
        unsafe { env.CreateCoreWebView2Controller(parent, &callback) }
    }
    fn attach(self: &Rc<Self>, host: Host) -> Result<()> {
        // SAFETY: This is the controller creation callback, running on its
        // owner thread. Apply settings before the first document is loaded.
        let web = unsafe {
            host.0.SetIsVisible(false)?;
            host.0
                .cast::<ICoreWebView2Controller4>()?
                .SetAllowExternalDrop(false)?;
            let web = host.0.CoreWebView2()?;
            let settings = web.Settings()?;
            settings.SetIsScriptEnabled(false)?;
            settings.SetIsWebMessageEnabled(false)?;
            settings.SetAreHostObjectsAllowed(false)?;
            settings.SetAreDefaultContextMenusEnabled(false)?;
            settings.SetIsStatusBarEnabled(false)?;
            settings.SetAreDevToolsEnabled(false)?;
            settings
                .cast::<ICoreWebView2Settings3>()?
                .SetAreBrowserAcceleratorKeysEnabled(false)?;
            let autofill = settings.cast::<ICoreWebView2Settings4>()?;
            autofill.SetIsGeneralAutofillEnabled(false)?;
            autofill.SetIsPasswordAutosaveEnabled(false)?;
            web
        };
        let weak = Rc::downgrade(self);
        let start = NavigationStartingEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                // SAFETY: WebView2 owns args for this callback. take_pwstr
                // takes and frees the COM-allocated string returned by Uri.
                unsafe {
                    let mut uri = PWSTR::null();
                    args.Uri(&mut uri)?;
                    let location = take_pwstr(uri);
                    let mut id = 0;
                    args.NavigationId(&mut id)?;
                    if let Some(state) = weak.upgrade()
                        && state.accepts(&location)
                    {
                        state.navigation.set(Some(id));
                    } else {
                        args.SetCancel(true)?;
                    }
                }
            }
            Ok(())
        }));
        let weak = Rc::downgrade(self);
        let finish = NavigationCompletedEventHandler::create(Box::new(move |_, args| {
            if let (Some(state), Some(args)) = (weak.upgrade(), args) {
                let mut ok = BOOL::default();
                let mut id = 0;
                // SAFETY: Both out parameters live until the calls return.
                unsafe {
                    args.NavigationId(&mut id)?;
                    args.IsSuccess(&mut ok)?;
                }
                if state.navigation.get() == Some(id) {
                    state.navigation.set(None);
                    state.status.set(if ok.as_bool() {
                        WebStatus::Ready
                    } else {
                        WebStatus::Failed
                    });
                }
            }
            Ok(())
        }));
        let popup = NewWindowRequestedEventHandler::create(Box::new(|_, args| {
            // SAFETY: The event arguments are valid during this callback.
            if let Some(args) = args {
                unsafe { args.SetHandled(true)? }
            }
            Ok(())
        }));
        let weak = Rc::downgrade(self);
        let failure = ProcessFailedEventHandler::create(Box::new(move |_, _| {
            if let Some(state) = weak.upgrade() {
                state.status.set(WebStatus::Failed);
            }
            Ok(())
        }));
        // SAFETY: These handlers use weak state and are unregistered together
        // by Close. No per-handler removal tokens are needed.
        unsafe {
            let mut token = 0;
            web.add_NavigationStarting(&start, &mut token)?;
            web.add_NavigationCompleted(&finish, &mut token)?;
            web.add_NewWindowRequested(&popup, &mut token)?;
            web.add_ProcessFailed(&failure, &mut token)?;
        }
        let _ = self.host.set(host);
        Ok(())
    }

    pub(super) fn status(&self) -> WebStatus {
        self.status.get()
    }
    pub(super) fn initialized(&self) -> bool {
        self.host.get().is_some()
    }
    // Some runtime versions report NavigateToString as a generated data
    // URL at NavigationStarting. Match the exact document, once, instead
    // of permitting navigation to arbitrary inline content.
    fn accepts(&self, location: &str) -> bool {
        let mut pending = self.waiting.borrow_mut();
        let Some(expected) = pending.as_deref() else {
            return false;
        };
        let approved = location == "about:blank"
            || location.split_once(',').is_some_and(|(meta, bytes)| {
                (meta.eq_ignore_ascii_case("data:text/html;charset=utf-8;base64")
                    || meta.eq_ignore_ascii_case("data:text/html;base64"))
                    && bytes == expected
            });
        if approved {
            pending.take();
        }
        approved
    }
    pub(super) fn load(&self, page: &Page) {
        let Some(host) = self.host.get() else { return };
        self.status.set(WebStatus::Loading);
        let Some(source) = page.source() else {
            self.status.set(WebStatus::Failed);
            return;
        };
        self.waiting.replace(Some(STANDARD.encode(&source)));
        let html = HSTRING::from(source);
        // SAFETY: NavigateToString copies UTF-16 before returning. The child
        // is hidden before navigating to avoid displaying the previous page.
        unsafe {
            let _ = host.0.SetIsVisible(false);
            self.published.set(None);
            if host
                .0
                .CoreWebView2()
                .and_then(|web| web.NavigateToString(&html))
                .is_err()
            {
                self.status.set(WebStatus::Failed)
            }
        }
    }
    pub(super) fn position(&self, rect: Option<[i32; 4]>) {
        let Some(host) = self.host.get() else { return };
        let rect =
            rect.filter(|_| self.status() == WebStatus::Ready)
                .map(|[left, top, right, bottom]| RECT {
                    left,
                    top,
                    right,
                    bottom,
                });
        if rect == self.published.get() {
            return;
        }
        // SAFETY: The paint pass runs on the same thread as the controller.
        let result = unsafe {
            if let Some(r) = rect {
                host.0.SetBounds(r).and_then(|_| host.0.SetIsVisible(true))
            } else {
                host.0.SetIsVisible(false)
            }
        };
        if result.is_ok() {
            self.published.set(rect)
        } else {
            self.status.set(WebStatus::Failed)
        }
    }
}

#[cfg(feature = "capture")]
impl Native {
    // Inspect only this opt-in test view. No browser pixels or document
    // content are copied into the application's own screenshot.
    pub(super) fn measured(&self, expected: &str) -> Option<[i32; 4]> {
        let host = self.host.get()?;
        let mut visible = BOOL::default();
        let mut bounds = RECT::default();
        let mut title = PWSTR::null();
        // SAFETY: These are getters on the current child, on its own thread.
        // take_pwstr releases the COM allocation before comparing the title.
        unsafe {
            host.0.IsVisible(&mut visible).ok()?;
            if !visible.as_bool() {
                return None;
            }
            host.0.Bounds(&mut bounds).ok()?;
            host.0.CoreWebView2().ok()?.DocumentTitle(&mut title).ok()?;
            if take_pwstr(title) != expected {
                return None;
            }
        }
        Some([bounds.left, bounds.top, bounds.right, bounds.bottom])
    }
}

#[cfg(test)]
mod tests {
    use super::Native;
    #[test]
    fn only_accept_our_requested_document_once() {
        let browser = Native::default();
        assert!(!browser.accepts("about:blank"));
        browser.waiting.replace(Some("YWJj".into()));
        assert!(!browser.accepts("https://example.org"));
        assert!(!browser.accepts("data:text/html;base64,Zm9v"));
        assert!(!browser.accepts("data:text/plain;base64,YWJj"));
        let uri = "data:text/html;charset=UTF-8;base64,YWJj";
        assert!(browser.accepts(uri));
        assert!(!browser.accepts(uri));
    }
}
