//! Windows shell: a tao window hosting a WebView2 surface. The Rust engine owns the
//! catalog and playback session, the web view owns rendering and platform video decode
//! (Media Foundation inside WebView2).

use engine::dispatch;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

const INDEX: &str = include_str!("../../ui/index.html");
const STYLE: &str = include_str!("../../ui/style.css");
const APP_JS: &str = include_str!("../../ui/app.js");
const HLS_JS: &str = include_str!("../../ui/vendor/hls.min.js");

fn bundle() -> String {
    INDEX
        .replacen("/*__STYLE__*/", STYLE, 1)
        .replacen("/*__HLS__*/", HLS_JS, 1)
        .replacen("/*__APP__*/", APP_JS, 1)
}

fn main() {
    if std::env::args().any(|arg| arg == "--print-boot") {
        println!("{}", engine::boot_json());
        return;
    }

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Shorts Engine")
        .with_inner_size(LogicalSize::new(460.0, 900.0))
        .build(&event_loop)
        .expect("create window");

    let init_script = format!("window.__ENGINE_BOOT__ = {};", engine::boot_json());

    let ipc_handler = |request: wry::http::Request<String>| {
        let Ok(message) = serde_json::from_str::<serde_json::Value>(request.body()) else {
            return;
        };
        let cmd = message
            .get("cmd")
            .and_then(|value| value.as_str())
            .unwrap_or_default();
        let payload = message
            .get("payload")
            .cloned()
            .unwrap_or(serde_json::Value::Null)
            .to_string();
        let _ = dispatch(cmd, &payload);
    };

    let webview = WebViewBuilder::new()
        .with_html(bundle())
        .with_initialization_script(init_script)
        .with_ipc_handler(ipc_handler)
        .with_devtools(cfg!(debug_assertions))
        .build(&window)
        .expect("create webview");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
        let _ = &webview;
    });
}
