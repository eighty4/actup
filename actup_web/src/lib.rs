//! # actup_web TODOs:
//!
//! Use Playwright to test the WASM API in the browser
//!
//! The most efficient WASM Rust window.fetch is skipping `js_sys::JsString`.
//! Using `response.array_buffer()` instead of `response.text()` prevents utf16
//! to utf8 transcoding wrap the result in a `js_sys::Uint8Array` and copy to
//! `Vec<u8>` with `.to_vec()`

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
compile_error!("This crate only supports the wasm32 build target.");
