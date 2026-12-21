//! The job tracker's backend, compiled to WebAssembly so the whole tracker runs in a browser tab.
//!
//! The page talks to it with JSON: first `{"op": "load", ...}` with whatever the browser has stored, then one
//! `{"op": "request", ...}` per navigation or form submission. Each response says what to show and which
//! records to write back to the browser's storage. An assistant's tool call arrives as `{"op": "tool", ...}`.

pub mod app;
pub mod input;
pub mod model;
pub mod store;
pub mod tools;

use std::cell::RefCell;

use job_tracker_core::tools::{INSTRUCTIONS, definitions};
use serde::Deserialize;
use serde_json::json;

use crate::app::{App, Request};
use crate::store::{Counters, Data};
use crate::tools::ToolCall;

thread_local! {
    static APP: RefCell<App> = RefCell::new(App::default());
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Call {
    Load {
        #[serde(default)]
        data: Data,
        #[serde(default)]
        counters: Counters,
    },
    Request(Request),
    Tool(ToolCall),
    Tools,
}

/// Answer one JSON message from the page with one JSON message.
pub fn call(message: &str) -> String {
    let answer = match serde_json::from_str::<Call>(message) {
        Ok(Call::Load { data, counters }) => {
            let app = App::load(data, counters);
            let loaded = json!({ "kind": "loaded", "applications": app.data().applications.len() });

            APP.set(app);

            loaded
        }
        Ok(Call::Request(request)) => APP.with_borrow_mut(|app| json!(app.handle(&request))),
        Ok(Call::Tool(call)) => APP.with_borrow_mut(|app| json!(app.tool(&call))),
        Ok(Call::Tools) => json!({ "kind": "tools", "instructions": INSTRUCTIONS, "tools": definitions() }),
        Err(error) => json!({ "kind": "error", "message": error.to_string() }),
    };

    answer.to_string()
}

#[cfg(target_arch = "wasm32")]
mod abi {
    //! The page passes text in and out through the module's memory: it allocates a buffer, writes UTF-8 into
    //! it, and receives the address and length of the answer packed into one 64-bit number.

    /// Reserve `length` bytes for the page to write a message into.
    #[unsafe(no_mangle)]
    pub extern "C" fn jt_alloc(length: usize) -> *mut u8 {
        Box::into_raw(vec![0u8; length].into_boxed_slice()).cast()
    }

    /// Release a buffer from `jt_alloc` or an answer from `jt_call`.
    ///
    /// # Safety
    ///
    /// `pointer` and `length` must describe exactly one such buffer, and it must not be used afterwards.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn jt_free(pointer: *mut u8, length: usize) {
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(pointer, length)) });
    }

    /// Answer the message at `pointer`. Returns the answer's address in the high 32 bits and its length in the
    /// low 32 bits; release it with `jt_free`.
    ///
    /// # Safety
    ///
    /// `pointer` must be a buffer from `jt_alloc` holding `length` bytes.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn jt_call(pointer: *const u8, length: usize) -> u64 {
        let message = unsafe { std::slice::from_raw_parts(pointer, length) };
        let answer = super::call(&String::from_utf8_lossy(message))
            .into_bytes()
            .into_boxed_slice();
        let answer_length = answer.len() as u64;
        let answer_pointer = Box::into_raw(answer).cast::<u8>() as u64;

        (answer_pointer << 32) | answer_length
    }
}
