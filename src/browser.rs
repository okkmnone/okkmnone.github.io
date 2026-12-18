//! Minimal browser integration for opening article links in a new tab.
//!
//! All application state and hit-testing remain in Rust. This module only
//! bridges the resolved URL to the host browser and handles popup activation.

#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code)]
mod wasm {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        #[link_name = "open_article"]
        fn js_open_article(url_ptr: *const u8, url_len: usize);
        #[link_name = "cancel_article"]
        fn js_cancel_article();
        #[link_name = "arm_article_popup"]
        fn js_arm_article_popup(armed: i32);
    }

    pub fn open_article(url: &str) {
        // SAFETY: the pointer and length reference the live UTF-8 string for
        // this synchronous call; JavaScript copies the string immediately.
        unsafe { js_open_article(url.as_ptr(), url.len()) }
    }

    pub fn cancel_article_popup() {
        // SAFETY: this no-argument import only closes an unused pre-opened tab.
        unsafe { js_cancel_article() }
    }

    pub fn arm_article_popup(armed: bool) {
        // SAFETY: the integer flag is consumed synchronously by the JS loader.
        unsafe { js_arm_article_popup(i32::from(armed)) }
    }
}

/// Opens an article URL. Native builds leave opening to their host environment.
pub fn open_article(url: &str) {
    #[cfg(target_arch = "wasm32")]
    wasm::open_article(url);

    #[cfg(not(target_arch = "wasm32"))]
    let _ = url;
}

/// Tells the loader whether the pointer is currently over an article row.
pub fn arm_article_popup(armed: bool) {
    #[cfg(target_arch = "wasm32")]
    wasm::arm_article_popup(armed);

    #[cfg(not(target_arch = "wasm32"))]
    let _ = armed;
}

/// Closes a pre-opened tab when a click was not an article click.
pub fn cancel_article_popup() {
    #[cfg(target_arch = "wasm32")]
    wasm::cancel_article_popup();
}
