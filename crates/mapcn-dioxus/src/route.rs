use crate::bridge::{call, next_id};
use crate::map::MapContext;
use dioxus::prelude::*;
use serde_json::json;

#[derive(Props, Clone, PartialEq)]
pub struct MapRouteProps {
    /// Needed only when you render several routes and want stable layer names.
    #[props(into)]
    pub id: Option<String>,
    /// Points along the line, as `[longitude, latitude]`.
    pub coordinates: Vec<[f64; 2]>,
    #[props(into, default = "#4285F4".to_string())]
    pub color: String,
    /// Line width in pixels.
    #[props(default = 3.0)]
    pub width: f64,
    #[props(default = 0.8)]
    pub opacity: f64,
    /// Dash and gap lengths, in line widths. `None` draws a solid line.
    #[props(default)]
    pub dash_array: Option<[f64; 2]>,
}

/// A line through a list of coordinates.
#[component]
pub fn MapRoute(props: MapRouteProps) -> Element {
    let map_id = use_context::<MapContext>().id;
    let route_id = use_hook(|| props.id.clone().unwrap_or_else(|| next_id("route")));
    let MapRouteProps { coordinates, color, width, opacity, dash_array, .. } = props;

    let (effect_map_id, effect_route_id) = (map_id.clone(), route_id.clone());
    use_effect(use_reactive!(|(
        effect_map_id,
        effect_route_id,
        coordinates,
        color,
        width,
        opacity,
        dash_array
    )| {
        let spec = json!({
            "coordinates": coordinates,
            "color": color,
            "width": width,
            "opacity": opacity,
            "dashArray": dash_array,
        });
        call(
            "setOverlay",
            &[effect_map_id.into(), effect_route_id.into(), "route".into(), spec],
        );
    }));

    use_drop({
        let (map_id, route_id) = (map_id.clone(), route_id.clone());
        move || call("removeOverlay", &[map_id.clone().into(), route_id.clone().into()])
    });

    rsx! {}
}
