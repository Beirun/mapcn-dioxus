//! Map components for Dioxus, in the spirit of [mapcn](https://mapcn.dev).
//!
//! The crate wraps [MapLibre GL JS](https://maplibre.org) and uses free CARTO basemaps,
//! so no API key is needed. It runs wherever Dioxus renders to a webview or the browser
//! (web, desktop, mobile). The first [`Map`] loads MapLibre from unpkg.
//!
//! ```ignore
//! use dioxus::prelude::*;
//! use mapcn_dioxus::*; // or `use crate::components::mapcn::*;` when added with `dx components add`
//!
//! #[component]
//! fn App() -> Element {
//!     rsx! {
//!         Map {
//!             style: "height: 400px",
//!             center: LngLat::new(-74.006, 40.7128),
//!             zoom: 11.0,
//!             MapControls { show_zoom: true, show_compass: true }
//!             MapMarker { longitude: -74.006, latitude: 40.7128,
//!                 MarkerContent {}
//!                 MarkerTooltip { "New York" }
//!                 MarkerPopup { h3 { "New York City" } p { "Population: 8.3M" } }
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! Colors come from `--mapcn-*` CSS variables set on `.mapcn-root`; override them to
//! restyle the controls and popups. Dark mode follows `.dark` on `<html>` or the OS.

// This is a library of parts: a project that copies it in will not use every component.
#![allow(dead_code, unused_imports)]

mod bridge;
mod cluster;
mod controls;
mod handle;
mod map;
mod marker;
mod popup;
mod route;
mod types;

pub use cluster::{ClusterClick, MapClusterLayer, MapClusterLayerProps, PointClick};
pub use controls::{ControlPosition, MapControls, MapControlsProps};
pub use handle::{use_map, CameraOptions, MapHandle};
pub use map::{Map, MapProps};
pub use marker::{
    LabelPosition, MapMarker, MapMarkerProps, MarkerContent, MarkerContentProps, MarkerLabel,
    MarkerLabelProps, MarkerPopup, MarkerPopupProps, MarkerTooltip, MarkerTooltipProps,
};
pub use popup::{MapPopup, MapPopupProps};
pub use route::{MapRoute, MapRouteProps};
pub use types::{LngLat, Projection, Theme, ViewState};
