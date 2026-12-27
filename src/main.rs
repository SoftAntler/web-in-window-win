#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;
mod config;
mod win_util;

use serde::{Deserialize, Serialize};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Fullscreen, Icon, Window, WindowBuilder};
use wry::dpi::{LogicalPosition, LogicalSize as WryLogicalSize};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

use crate::cli::{CliArgs, normalize_url};
use crate::config::{AppConfig, Bookmark, app_data_dir};

const APP_TITLE: &str = "Web in Window";
const TOOLBAR_HEIGHT: f64 = 44.0;
const OPACITY_STEPS: [u8; 5] = [100, 90, 80, 70, 55];
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");
const CHROME_HTML: &str = include_str!("chrome.html");

const CONTENT_INIT_SCRIPT: &str = r#"
(function() {
  if (window.__wiwInit) return;
  window.__wiwInit = true;
  window.__wiwBarHidden = false;
  window.__wiwLang = "en";

  function post(msg) {
    if (window.ipc) {
      window.ipc.postMessage(JSON.stringify(msg));
    }
  }

  let pill = null;
  function ensurePill() {
    if (pill || !document.body) return;
    pill = document.createElement("button");
    pill.type = "button";
    pill.style.cssText = "position:fixed;top:-34px;left:50%;transform:translateX(-50%);z-index:2147483647;background:rgba(15,18,24,0.94);color:#38bdf8;border:1px solid rgba(56,189,248,0.55);border-top:none;border-radius:0 0 10px 10px;padding:4px 14px;font:600 11.5px 'Segoe UI',sans-serif;cursor:pointer;box-shadow:0 6px 20px rgba(0,0,0,0.45);transition:top 0.16s ease;";
    pill.addEventListener("click", function() {
      pill.style.top = "-34px";
      post({ type: "show_bar" });
    });
    document.body.appendChild(pill);
  }

  window.__wiwSetBarHidden = function(hidden, lang) {
    window.__wiwBarHidden = !!hidden;
    window.__wiwLang = lang || "en";
    if (!hidden && pill) {
      pill.style.top = "-34px";
    }
  };

  window.addEventListener("mousemove", function(e) {
    if (!window.__wiwBarHidden) return;
    ensurePill();
    if (!pill) return;
    pill.textContent = window.__wiwLang === "pl" ? "F9 • Pokaż pasek" : "F9 • Show bar";
    if (e.clientY <= 10) {
      pill.style.top = "0px";
    } else if (e.clientY > 44) {
      pill.style.top = "-34px";
    }
  }, true);

  window.addEventListener("keydown", function(e) {
    if (e.key === "F9" || (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "b")) {
      e.preventDefault();
      post({ type: "toggle_bar" });
    } else if (e.key === "F11") {
      e.preventDefault();
      post({ type: "toggle_fullscreen" });
    } else if (e.ctrlKey && e.key.toLowerCase() === "l") {
      e.preventDefault();
      post({ type: "focus_url" });
    } else if (e.key === "F5" || (e.ctrlKey && e.key.toLowerCase() === "r")) {
      e.preventDefault();
      post({ type: "reload" });
    } else if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault();
      post({ type: "back" });
    } else if (e.altKey && e.key === "ArrowRight") {
      e.preventDefault();
      post({ type: "forward" });
    }
  }, true);

  function notifyUrl() {
    post({ type: "url_changed", url: window.location.href });
  }
  const origPush = history.pushState;
  history.pushState = function() {
    const r = origPush.apply(this, arguments);
    notifyUrl();
    return r;
  };
  const origReplace = history.replaceState;
  history.replaceState = function() {
    const r = origReplace.apply(this, arguments);
    notifyUrl();
    return r;
  };
  window.addEventListener("popstate", notifyUrl);
})();
"#;

#[derive(Debug)]
enum UserEvent {
    ChromeIpc(String),
    ContentIpc(String),
    UrlNavigated(String),
    TitleChanged(String),
    OpenInSameWindow(String),
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcCommand {
    Ready,
    Navigate { url: String },
    Back,
    Forward,
    Reload,
    Home,
    TogglePin,
    CycleOpacity,
    SetOpacity { value: u8 },
    ToggleBar,
    ShowBar,
    FocusUrl,
    ToggleFrameless,
    ToggleFullscreen,
    ToggleBookmark,
    AddBookmark { title: String, url: String },
    RemoveBookmark { url: String },
    ClearRecent,
    SetOpenLast { value: bool },
    SetLang { lang: String },
    DragWindow,
    Minimize,
    Close,
    UrlChanged { url: String },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ChromeStatePayload<'a> {
    lang: &'a str,
    browsing: bool,
    current_url: &'a str,
    always_on_top: bool,
    opacity: u8,
    frameless: bool,
    open_last_on_start: bool,
    bookmarks: &'a [Bookmark],
    recent_urls: &'a [String],
}

struct AppState {
    config: AppConfig,
    lang: String,
    custom_title: Option<String>,
    page_title: String,
    current_url: String,
    browsing: bool,
    bar_visible: bool,
    frameless: bool,
    fullscreen: bool,
    always_on_top: bool,
    opacity: u8,
}

fn main() {
    let cli = CliArgs::parse_from(std::env::args());
    let mut config = AppConfig::load();

    let lang = config
        .language
        .clone()
        .unwrap_or_else(|| win_util::detect_system_language().to_string());
    let always_on_top = cli.on_top.unwrap_or(config.always_on_top);
    let opacity = cli.opacity.unwrap_or(config.opacity).clamp(30, 100);
    let init_w = cli.width.unwrap_or(config.width) as f64;
    let init_h = cli.height.unwrap_or(config.height) as f64;

    let initial_url = if cli.home {
        None
    } else if cli.url.is_some() {
        cli.url.clone()
    } else if config.open_last_on_start {
        config.last_url.clone()
    } else {
        None
    };

    let browsing = initial_url.is_some();
    let bar_visible = !(cli.minimal && browsing);
    let current_url = initial_url.clone().unwrap_or_default();
    if let Some(ref u) = initial_url {
        config.record_recent(u);
    }

    let mut state = AppState {
        config,
        lang,
        custom_title: cli.title.clone(),
        page_title: String::new(),
        current_url,
        browsing,
        bar_visible,
        frameless: cli.frameless,
        fullscreen: false,
        always_on_top,
        opacity,
    };

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut win_builder = WindowBuilder::new()
        .with_title(state.custom_title.as_deref().unwrap_or(APP_TITLE))
        .with_inner_size(LogicalSize::new(init_w, init_h))
        .with_min_inner_size(LogicalSize::new(400.0, 280.0))
        .with_decorations(!state.frameless)
        .with_always_on_top(state.always_on_top);

    if let Some((rgba, w, h)) = win_util::decode_png_rgba(APP_ICON_PNG) {
        if let Ok(icon) = Icon::from_rgba(rgba, w, h) {
            win_builder = win_builder.with_window_icon(Some(icon));
        }
    }

    let window = win_builder.build(&event_loop).expect("failed to create window");
    let hwnd = window.hwnd();
    win_util::enable_dark_titlebar(hwnd);
    win_util::set_window_opacity(hwnd, state.opacity);

    let data_root = app_data_dir();
    let ui_dir = data_root.join("ui_data");
    let profile_dir = data_root.join("profile");
    let _ = std::fs::create_dir_all(&ui_dir);
    let _ = std::fs::create_dir_all(&profile_dir);

    let mut chrome_ctx = WebContext::new(Some(ui_dir));
    let mut content_ctx = WebContext::new(Some(profile_dir));

    let (init_chrome_rect, init_content_rect) = compute_bounds(&window, state.browsing, state.bar_visible);

    let chrome_proxy = proxy.clone();
    let chrome_webview = WebViewBuilder::with_web_context(&mut chrome_ctx)
        .with_bounds(init_chrome_rect)
        .with_background_color((15, 18, 24, 255))
        .with_html(CHROME_HTML)
        .with_ipc_handler(move |req| {
            let _ = chrome_proxy.send_event(UserEvent::ChromeIpc(req.body().clone()));
        })
        .build_as_child(&window)
        .expect("failed to create chrome webview");

    let content_ipc_proxy = proxy.clone();
    let nav_proxy = proxy.clone();
    let title_proxy = proxy.clone();
    let new_win_proxy = proxy.clone();

    let mut content_builder = WebViewBuilder::with_web_context(&mut content_ctx)
        .with_bounds(init_content_rect)
        .with_background_color((15, 18, 24, 255))
        .with_initialization_script(CONTENT_INIT_SCRIPT)
        .with_ipc_handler(move |req| {
            let _ = content_ipc_proxy.send_event(UserEvent::ContentIpc(req.body().clone()));
        })
        .with_navigation_handler(move |url| {
            if url != "about:blank" {
                let _ = nav_proxy.send_event(UserEvent::UrlNavigated(url));
            }
            true
        })
        .with_document_title_changed_handler(move |title| {
            let _ = title_proxy.send_event(UserEvent::TitleChanged(title));
        })
        .with_new_window_req_handler(move |url| {
            let _ = new_win_proxy.send_event(UserEvent::OpenInSameWindow(url));
            false
        });

    if let Some(ref url) = initial_url {
        content_builder = content_builder.with_url(url);
    } else {
        content_builder = content_builder.with_url("about:blank");
    }

    let content_webview = content_builder
        .build_as_child(&window)
        .expect("failed to create content webview");

    apply_layout(&window, &chrome_webview, &content_webview, &state);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    apply_layout(&window, &chrome_webview, &content_webview, &state);
                }
                WindowEvent::CloseRequested => {
                    persist_window_size(&window, &mut state);
                    state.config.save();
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            },
            Event::UserEvent(user_event) => match user_event {
                UserEvent::ChromeIpc(raw) | UserEvent::ContentIpc(raw) => {
                    if let Ok(cmd) = serde_json::from_str::<IpcCommand>(&raw) {
                        handle_command(
                            cmd,
                            &window,
                            hwnd,
                            &chrome_webview,
                            &content_webview,
                            &mut state,
                            control_flow,
                        );
                    }
                }
                UserEvent::UrlNavigated(url) => {
                    if state.browsing && url != state.current_url {
                        state.current_url = url.clone();
                        state.config.record_recent(&url);
                        state.config.save();
                        sync_chrome(&chrome_webview, &state);
                    }
                }
                UserEvent::TitleChanged(title) => {
                    if state.browsing {
                        state.page_title = title.clone();
                        update_window_title(&window, &state);
                    }
                }
                UserEvent::OpenInSameWindow(url) => {
                    if let Some(normalized) = normalize_url(&url) {
                        navigate_to(
                            &normalized,
                            &window,
                            &chrome_webview,
                            &content_webview,
                            &mut state,
                        );
                    }
                }
            },
            _ => {}
        }
    });
}

fn handle_command(
    cmd: IpcCommand,
    window: &Window,
    hwnd: isize,
    chrome_webview: &WebView,
    content_webview: &WebView,
    state: &mut AppState,
    control_flow: &mut ControlFlow,
) {
    match cmd {
        IpcCommand::Ready => {
            sync_chrome(chrome_webview, state);
            sync_content_hint(content_webview, state);
        }
        IpcCommand::Navigate { url } => {
            if let Some(normalized) = normalize_url(&url) {
                navigate_to(&normalized, window, chrome_webview, content_webview, state);
            }
        }
        IpcCommand::Back => {
            if state.browsing {
                let _ = content_webview.evaluate_script("window.history.back();");
            }
        }
        IpcCommand::Forward => {
            if state.browsing {
                let _ = content_webview.evaluate_script("window.history.forward();");
            }
        }
        IpcCommand::Reload => {
            if state.browsing {
                let _ = content_webview.evaluate_script("window.location.reload();");
            }
        }
        IpcCommand::Home => {
            state.browsing = false;
            state.bar_visible = true;
            state.page_title.clear();
            update_window_title(window, state);
            apply_layout(window, chrome_webview, content_webview, state);
            sync_chrome(chrome_webview, state);
        }
        IpcCommand::TogglePin => {
            state.always_on_top = !state.always_on_top;
            state.config.always_on_top = state.always_on_top;
            state.config.save();
            window.set_always_on_top(state.always_on_top);
            sync_chrome(chrome_webview, state);
        }
        IpcCommand::CycleOpacity => {
            let next = OPACITY_STEPS
                .iter()
                .position(|&v| v == state.opacity)
                .map(|i| OPACITY_STEPS[(i + 1) % OPACITY_STEPS.len()])
                .unwrap_or(100);
            state.opacity = next;
            state.config.opacity = next;
            state.config.save();
            win_util::set_window_opacity(hwnd, next);
            sync_chrome(chrome_webview, state);
        }
        IpcCommand::SetOpacity { value } => {
            let clamped = value.clamp(30, 100);
            state.opacity = clamped;
            state.config.opacity = clamped;
            state.config.save();
            win_util::set_window_opacity(hwnd, clamped);
            sync_chrome(chrome_webview, state);
        }
        IpcCommand::ToggleBar => {
            if state.browsing {
                state.bar_visible = !state.bar_visible;
                apply_layout(window, chrome_webview, content_webview, state);
                sync_content_hint(content_webview, state);
            }
        }
        IpcCommand::ShowBar => {
            if state.browsing && !state.bar_visible {
                state.bar_visible = true;
                apply_layout(window, chrome_webview, content_webview, state);
                sync_content_hint(content_webview, state);
            }
        }
        IpcCommand::FocusUrl => {
            if state.browsing && !state.bar_visible {
                state.bar_visible = true;
                apply_layout(window, chrome_webview, content_webview, state);
                sync_content_hint(content_webview, state);
            }
            let _ = chrome_webview.focus();
            let _ = chrome_webview.evaluate_script("window.__focusUrlBar && window.__focusUrlBar();");
        }
        IpcCommand::ToggleFrameless => {
            state.frameless = !state.frameless;
            window.set_decorations(!state.frameless);
            if !state.frameless {
                win_util::enable_dark_titlebar(hwnd);
            }
            apply_layout(window, chrome_webview, content_webview, state);
            sync_chrome(chrome_webview, state);
        }
        IpcCommand::ToggleFullscreen => {
            state.fullscreen = !state.fullscreen;
            if state.fullscreen {
                window.set_fullscreen(Some(Fullscreen::Borderless(None)));
            } else {
                window.set_fullscreen(None);
            }
            apply_layout(window, chrome_webview, content_webview, state);
        }
        IpcCommand::ToggleBookmark => {
            if !state.current_url.is_empty() {
                state.config.toggle_bookmark(&state.page_title, &state.current_url);
                state.config.save();
                sync_chrome(chrome_webview, state);
            }
        }
        IpcCommand::AddBookmark { title, url } => {
            if let Some(normalized) = normalize_url(&url) {
                state.config.add_bookmark(&title, &normalized);
                state.config.save();
                sync_chrome(chrome_webview, state);
            }
        }
        IpcCommand::RemoveBookmark { url } => {
            state.config.remove_bookmark(&url);
            state.config.save();
            sync_chrome(chrome_webview, state);
        }
        IpcCommand::ClearRecent => {
            state.config.recent_urls.clear();
            state.config.save();
            sync_chrome(chrome_webview, state);
        }
        IpcCommand::SetOpenLast { value } => {
            state.config.open_last_on_start = value;
            state.config.save();
            sync_chrome(chrome_webview, state);
        }
        IpcCommand::SetLang { lang } => {
            if lang == "pl" || lang == "en" {
                state.lang = lang.clone();
                state.config.language = Some(lang);
                state.config.save();
                sync_chrome(chrome_webview, state);
                sync_content_hint(content_webview, state);
            }
        }
        IpcCommand::DragWindow => {
            let _ = window.drag_window();
        }
        IpcCommand::Minimize => {
            window.set_minimized(true);
        }
        IpcCommand::Close => {
            persist_window_size(window, state);
            state.config.save();
            *control_flow = ControlFlow::Exit;
        }
        IpcCommand::UrlChanged { url } => {
            if state.browsing && url != "about:blank" && url != state.current_url {
                state.current_url = url.clone();
                state.config.record_recent(&url);
                state.config.save();
                sync_chrome(chrome_webview, state);
            }
        }
    }
}

fn navigate_to(
    url: &str,
    window: &Window,
    chrome_webview: &WebView,
    content_webview: &WebView,
    state: &mut AppState,
) {
    state.browsing = true;
    state.current_url = url.to_string();
    state.config.record_recent(url);
    state.config.save();
    let _ = content_webview.load_url(url);
    apply_layout(window, chrome_webview, content_webview, state);
    sync_chrome(chrome_webview, state);
    sync_content_hint(content_webview, state);
    let _ = content_webview.focus();
}

fn compute_bounds(window: &Window, browsing: bool, bar_visible: bool) -> (Rect, Rect) {
    let scale = window.scale_factor();
    let phys = window.inner_size();
    let w = (phys.width as f64 / scale).max(1.0);
    let h = (phys.height as f64 / scale).max(1.0);

    if !browsing {
        let full = Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: WryLogicalSize::new(w, h).into(),
        };
        let hidden = Rect {
            position: LogicalPosition::new(0.0, h).into(),
            size: WryLogicalSize::new(1.0, 1.0).into(),
        };
        (full, hidden)
    } else if bar_visible {
        let bar_h = TOOLBAR_HEIGHT.min(h);
        let chrome_rect = Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: WryLogicalSize::new(w, bar_h).into(),
        };
        let content_rect = Rect {
            position: LogicalPosition::new(0.0, bar_h).into(),
            size: WryLogicalSize::new(w, (h - bar_h).max(1.0)).into(),
        };
        (chrome_rect, content_rect)
    } else {
        let hidden = Rect {
            position: LogicalPosition::new(0.0, -TOOLBAR_HEIGHT).into(),
            size: WryLogicalSize::new(w, TOOLBAR_HEIGHT).into(),
        };
        let full = Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: WryLogicalSize::new(w, h).into(),
        };
        (hidden, full)
    }
}

fn apply_layout(
    window: &Window,
    chrome_webview: &WebView,
    content_webview: &WebView,
    state: &AppState,
) {
    let (chrome_rect, content_rect) = compute_bounds(window, state.browsing, state.bar_visible);
    let _ = chrome_webview.set_bounds(chrome_rect);
    let _ = content_webview.set_bounds(content_rect);
    let _ = chrome_webview.set_visible(!state.browsing || state.bar_visible);
    let _ = content_webview.set_visible(state.browsing);
}

fn sync_chrome(chrome_webview: &WebView, state: &AppState) {
    let payload = ChromeStatePayload {
        lang: &state.lang,
        browsing: state.browsing,
        current_url: &state.current_url,
        always_on_top: state.always_on_top,
        opacity: state.opacity,
        frameless: state.frameless,
        open_last_on_start: state.config.open_last_on_start,
        bookmarks: &state.config.bookmarks,
        recent_urls: &state.config.recent_urls,
    };
    if let Ok(json) = serde_json::to_string(&payload) {
        let script = format!("window.__updateChromeState && window.__updateChromeState({});", json);
        let _ = chrome_webview.evaluate_script(&script);
    }
}

fn sync_content_hint(content_webview: &WebView, state: &AppState) {
    let hidden = state.browsing && !state.bar_visible;
    let script = format!(
        "window.__wiwSetBarHidden && window.__wiwSetBarHidden({}, {:?});",
        hidden, state.lang
    );
    let _ = content_webview.evaluate_script(&script);
}

fn update_window_title(window: &Window, state: &AppState) {
    if let Some(ref custom) = state.custom_title {
        window.set_title(custom);
    } else if state.browsing && !state.page_title.trim().is_empty() {
        window.set_title(&format!("{} — {}", state.page_title.trim(), APP_TITLE));
    } else {
        window.set_title(APP_TITLE);
    }
}

fn persist_window_size(window: &Window, state: &mut AppState) {
    if !state.fullscreen && !window.is_minimized() {
        let scale = window.scale_factor();
        let phys = window.inner_size();
        let w = (phys.width as f64 / scale).round() as u32;
        let h = (phys.height as f64 / scale).round() as u32;
        if w >= 360 && h >= 260 {
            state.config.width = w;
            state.config.height = h;
        }
    }
}
