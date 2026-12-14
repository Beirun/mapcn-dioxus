use crate::bridge::call;
use crate::map::MapContext;
use crate::types::LngLat;
use dioxus::prelude::*;
use serde_json::{json, Value};

/// Imperative access to a map's camera.
///
/// Inside a [`Map`](crate::Map) use [`use_map`]. Anywhere else, give the map an `id`
/// and build a handle with [`MapHandle::new`].
#[derive(Clone, Debug, PartialEq)]
pub struct MapHandle {
    id: String,
}

/// Options shared by the camera animation methods. `None` keeps the current value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraOptions {
    pub zoom: Option<f64>,
    pub bearing: Option<f64>,
    pub pitch: Option<f64>,
    /// Animation length in milliseconds.
    pub duration_ms: Option<u32>,
}

impl MapHandle {
    /// A handle for the map rendered with `Map { id: "..." }`.
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }

    fn camera(&self, kind: &str, center: LngLat, opts: &CameraOptions) {
        let mut o = serde_json::Map::new();
        o.insert("center".into(), json!([center.lng, center.lat]));
        if let Some(v) = opts.zoom {
            o.insert("zoom".into(), v.into());
        }
        if let Some(v) = opts.bearing {
            o.insert("bearing".into(), v.into());
        }
        if let Some(v) = opts.pitch {
            o.insert("pitch".into(), v.into());
        }
        if let Some(v) = opts.duration_ms {
            o.insert("duration".into(), v.into());
        }
        call("camera", &[self.id.clone().into(), kind.into(), Value::Object(o)]);
    }

    /// Animates along an arc to the target.
    pub fn fly_to(&self, center: LngLat, opts: CameraOptions) {
        self.camera("fly", center, &opts);
    }

    /// Animates in a straight line to the target.
    pub fn ease_to(&self, center: LngLat, opts: CameraOptions) {
        self.camera("ease", center, &opts);
    }

    /// Moves to the target with no animation.
    pub fn jump_to(&self, center: LngLat, opts: CameraOptions) {
        self.camera("jump", center, &opts);
    }

    /// Fits the view to a south-west and north-east corner.
    pub fn fit_bounds(&self, south_west: LngLat, north_east: LngLat, padding: f64) {
        call(
            "fitBounds",
            &[
                self.id.clone().into(),
                json!([[south_west.lng, south_west.lat], [north_east.lng, north_east.lat]]),
                json!({ "padding": padding }),
            ],
        );
    }

    pub fn zoom_in(&self) {
        call("zoomBy", &[self.id.clone().into(), 1.into()]);
    }

    pub fn zoom_out(&self) {
        call("zoomBy", &[self.id.clone().into(), (-1).into()]);
    }

    /// Resets bearing and pitch.
    pub fn reset_north(&self) {
        call("resetNorth", &[self.id.clone().into()]);
    }
}

/// The handle for the nearest enclosing [`Map`](crate::Map). Panics outside one.
pub fn use_map() -> MapHandle {
    let ctx = use_context::<MapContext>();
    MapHandle::new(ctx.id)
}
