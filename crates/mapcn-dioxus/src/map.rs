use crate::bridge::{call, ensure_init, listen, next_id};
use crate::types::{LngLat, Projection, Theme, ViewState};
use dioxus::prelude::*;
use serde::Deserialize;
use serde_json::json;

/// Shared by every component rendered inside a [`Map`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MapContext {
    pub id: String,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum MapEvent {
    Load,
    Click {
        lng: f64,
        lat: f64,
    },
    MoveEnd {
        lng: f64,
        lat: f64,
        zoom: f64,
        bearing: f64,
        pitch: f64,
    },
}

#[derive(Props, Clone, PartialEq)]
pub struct MapProps {
    /// DOM id and bridge id. Set it when you need a [`MapHandle`](crate::MapHandle)
    /// outside the map's children. Must be unique on the page.
    #[props(into)]
    pub id: Option<String>,
    /// Extra classes on the map container. Give the map a height here or via `style`.
    #[props(into, default)]
    pub class: String,
    /// Inline style on the map container, e.g. `"height: 400px"`.
    #[props(into, default)]
    pub style: String,
    /// Force a theme. `None` follows `.dark` on `<html>`, then the OS setting.
    #[props(default)]
    pub theme: Option<Theme>,
    /// Starting center. Later changes are ignored; use a `MapHandle` to move the camera.
    #[props(default = LngLat::new(0.0, 20.0))]
    pub center: LngLat,
    #[props(default = 1.0)]
    pub zoom: f64,
    #[props(default)]
    pub pitch: f64,
    #[props(default)]
    pub bearing: f64,
    /// MapLibre style URL for the light theme. Defaults to CARTO Positron.
    #[props(into)]
    pub light_style: Option<String>,
    /// MapLibre style URL for the dark theme. Defaults to CARTO Dark Matter.
    #[props(into)]
    pub dark_style: Option<String>,
    #[props(default)]
    pub projection: Option<Projection>,
    /// Fires once the first style has loaded.
    pub on_load: Option<EventHandler<()>>,
    /// Fires on a click on the map itself (markers and popups handle their own).
    pub on_click: Option<EventHandler<LngLat>>,
    /// Fires after any pan, zoom, rotate or pitch ends.
    pub on_move_end: Option<EventHandler<ViewState>>,
    pub children: Element,
}

/// A MapLibre map with theme-aware CARTO basemaps. Place markers, popups, routes and
/// controls as children.
#[component]
pub fn Map(props: MapProps) -> Element {
    let id = use_hook(|| props.id.clone().unwrap_or_else(|| next_id("mapcn")));
    use_context_provider(|| MapContext { id: id.clone() });
    use_hook(ensure_init);

    let canvas_id = format!("{id}-canvas");

    // Listen before create so the load event cannot be missed.
    use_hook({
        let id = id.clone();
        let (on_load, on_click, on_move_end) = (props.on_load, props.on_click, props.on_move_end);
        move || {
            listen::<MapEvent, _>(&id, "map", move |event| match event {
                MapEvent::Load => {
                    if let Some(cb) = on_load {
                        cb.call(());
                    }
                }
                MapEvent::Click { lng, lat } => {
                    if let Some(cb) = on_click {
                        cb.call(LngLat { lng, lat });
                    }
                }
                MapEvent::MoveEnd { lng, lat, zoom, bearing, pitch } => {
                    if let Some(cb) = on_move_end {
                        cb.call(ViewState {
                            center: LngLat { lng, lat },
                            zoom,
                            bearing,
                            pitch,
                        });
                    }
                }
            });
        }
    });

    use_effect({
        let id = id.clone();
        let canvas_id = canvas_id.clone();
        let opts = json!({
            "center": [props.center.lng, props.center.lat],
            "zoom": props.zoom,
            "pitch": props.pitch,
            "bearing": props.bearing,
            "theme": props.theme.map(Theme::as_str),
            "lightStyle": props.light_style,
            "darkStyle": props.dark_style,
            "projection": props.projection.map(Projection::as_str),
        });
        move || call("create", &[id.clone().into(), canvas_id.clone().into(), opts.clone()])
    });

    {
        let (id, theme) = (id.clone(), props.theme);
        use_effect(use_reactive!(|(id, theme)| {
            call("setTheme", &[id.into(), theme.map(Theme::as_str).into()]);
        }));
    }

    use_drop({
        let id = id.clone();
        move || call("destroy", &[id.clone().into()])
    });

    rsx! {
        div {
            id: "{id}",
            class: "mapcn-root {props.class}",
            style: "{props.style}",
            div { id: "{canvas_id}", class: "mapcn-canvas" }
            div { class: "mapcn-loader",
                div { class: "mapcn-dots",
                    span {}
                    span {}
                    span {}
                }
            }
            {props.children}
        }
    }
}
