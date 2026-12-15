//! Shorts engine: catalog, playback session store and the JSON command surface
//! shared by the desktop shell (wry/WebView2) and the Android shell (JNI + WebView).

pub mod catalog;
pub mod commands;
pub mod model;

#[cfg(target_os = "android")]
mod jni_bridge;

pub use commands::{boot_json, dispatch, Engine};
