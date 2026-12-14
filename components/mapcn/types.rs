use serde::{Deserialize, Serialize};

/// A geographic position, in degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LngLat {
    pub lng: f64,
    pub lat: f64,
}

impl LngLat {
    pub const fn new(lng: f64, lat: f64) -> Self {
        Self { lng, lat }
    }
}

/// Where the camera currently points.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewState {
    pub center: LngLat,
    pub zoom: f64,
    pub bearing: f64,
    pub pitch: f64,
}

/// Color scheme for the basemap and the component chrome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
}

/// Map projection. `Globe` renders the earth as a sphere at low zoom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection {
    Mercator,
    Globe,
}

impl Projection {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Projection::Mercator => "mercator",
            Projection::Globe => "globe",
        }
    }
}
