// STORM SWITCH BOX 10.0.0 - Shared Rust Core (Windows desktop + Android JNI)
pub mod models;
pub mod storage;
pub mod hac;
pub mod hacpack;
pub mod n3ds;
pub mod services;
pub mod ipc;
pub mod web;

#[cfg(target_os = "windows")]
pub mod taskbar;
#[cfg(target_os = "windows")]
pub mod tray;

#[cfg(target_os = "android")]
pub mod android;
