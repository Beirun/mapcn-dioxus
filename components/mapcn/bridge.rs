//! Glue between the Rust components and the MapLibre bridge script.

use dioxus::document;
use dioxus::prelude::*;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::sync::atomic::{AtomicUsize, Ordering};

const BRIDGE_JS: &str = include_str!("js/mapcn.js");
const BRIDGE_CSS: &str = include_str!("css/mapcn.css");

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

/// A process-unique id for DOM elements and bridge records.
pub(crate) fn next_id(prefix: &str) -> String {
    format!("{prefix}-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))
}

/// Installs the bridge script and stylesheet. Safe to call more than once: the script
/// returns early when `window.__mapcn` already exists.
pub(crate) fn ensure_init() {
    let css = Value::String(BRIDGE_CSS.to_owned());
    document::eval(&format!("{BRIDGE_JS}\nwindow.__mapcn.init({css});"));
}

/// Calls `window.__mapcn.<func>(args...)`. The call does not wait for a result.
pub(crate) fn call(func: &str, args: &[Value]) {
    let args = args
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    document::eval(&format!("window.__mapcn.{func}({args});"));
}

/// Subscribes to events the bridge emits under `key` for one map. The handler runs
/// until the calling component unmounts.
pub(crate) fn listen<T, F>(map_id: &str, key: &str, mut handler: F)
where
    T: DeserializeOwned + 'static,
    F: FnMut(T) + 'static,
{
    let mut eval = document::eval(&format!(
        "window.__mapcn.listen({}, {}, dioxus);",
        Value::from(map_id),
        Value::from(key),
    ));
    spawn(async move {
        while let Ok(event) = eval.recv::<T>().await {
            handler(event);
        }
    });
}
