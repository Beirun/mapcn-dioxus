use super::bridge::{call, listen, next_id};
use super::map::MapContext;
use super::types::LngLat;
use dioxus::prelude::*;
use serde::Deserialize;
use serde_json::json;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MarkerContext {
    pub map_id: String,
    pub marker_id: String,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum MarkerEvent {
    DragEnd { lng: f64, lat: f64 },
}

#[derive(Props, Clone, PartialEq)]
pub struct MapMarkerProps {
    pub longitude: f64,
    pub latitude: f64,
    /// Lets the user drag the marker. Listen with `on_drag_end` to save the new spot.
    #[props(default)]
    pub draggable: bool,
    pub on_click: Option<EventHandler<MouseEvent>>,
    pub on_drag_end: Option<EventHandler<LngLat>>,
    pub children: Element,
}

/// A point on the map. Fill it with [`MarkerContent`], and optionally
/// [`MarkerPopup`], [`MarkerTooltip`] and [`MarkerLabel`].
#[component]
pub fn MapMarker(props: MapMarkerProps) -> Element {
    let map_id = use_context::<MapContext>().id;
    let marker_id = use_hook(|| next_id("mapcn-marker"));
    let el_id = format!("{marker_id}-el");
    use_context_provider(|| MarkerContext {
        map_id: map_id.clone(),
        marker_id: marker_id.clone(),
    });

    use_hook({
        let (map_id, marker_id) = (map_id.clone(), marker_id.clone());
        let on_drag_end = props.on_drag_end;
        move || {
            listen::<MarkerEvent, _>(&map_id, &format!("marker:{marker_id}"), move |event| {
                let MarkerEvent::DragEnd { lng, lat } = event;
                if let Some(cb) = on_drag_end {
                    cb.call(LngLat { lng, lat });
                }
            });
        }
    });

    use_effect({
        let (map_id, marker_id, el_id) = (map_id.clone(), marker_id.clone(), el_id.clone());
        let opts = json!({
            "lng": props.longitude,
            "lat": props.latitude,
            "draggable": props.draggable,
        });
        move || {
            call(
                "addMarker",
                &[
                    map_id.clone().into(),
                    marker_id.clone().into(),
                    el_id.clone().into(),
                    opts.clone(),
                ],
            )
        }
    });

    {
        let (map_id, marker_id) = (map_id.clone(), marker_id.clone());
        let (longitude, latitude) = (props.longitude, props.latitude);
        use_effect(use_reactive!(|(map_id, marker_id, longitude, latitude)| {
            call(
                "moveMarker",
                &[map_id.into(), marker_id.into(), longitude.into(), latitude.into()],
            );
        }));
    }

    {
        let (map_id, marker_id, draggable) = (map_id.clone(), marker_id.clone(), props.draggable);
        use_effect(use_reactive!(|(map_id, marker_id, draggable)| {
            call(
                "setMarkerDraggable",
                &[map_id.into(), marker_id.into(), draggable.into()],
            );
        }));
    }

    use_drop({
        let (map_id, marker_id) = (map_id.clone(), marker_id.clone());
        move || call("removeMarker", &[map_id.clone().into(), marker_id.clone().into()])
    });

    let on_click = props.on_click;
    rsx! {
        div {
            id: "{el_id}",
            class: "mapcn-marker mapcn-pending",
            onclick: move |evt| {
                if let Some(cb) = on_click {
                    cb.call(evt);
                }
            },
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct MarkerContentProps {
    /// What the marker looks like. Leave it out for a blue dot.
    pub children: Element,
}

/// The visible part of a marker.
#[component]
pub fn MarkerContent(props: MarkerContentProps) -> Element {
    // Dioxus fills a missing `children` with a shared placeholder node.
    let empty = matches!(&props.children, Ok(node) if *node == VNode::placeholder());
    if empty {
        rsx! { div { class: "mapcn-marker-dot" } }
    } else {
        rsx! { {props.children} }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct MarkerPopupProps {
    #[props(into, default)]
    pub class: String,
    /// Distance in pixels between the marker and the popup tip.
    #[props(default = 16.0)]
    pub offset: f64,
    #[props(default)]
    pub close_button: bool,
    #[props(into, default = "300px".to_string())]
    pub max_width: String,
    pub children: Element,
}

/// A card that opens when the marker is clicked.
#[component]
pub fn MarkerPopup(props: MarkerPopupProps) -> Element {
    let ctx = use_context::<MarkerContext>();
    let el_id = use_hook(|| next_id("mapcn-popup-el"));

    use_effect({
        let (ctx, el_id) = (ctx.clone(), el_id.clone());
        let opts = json!({
            "offset": props.offset,
            "closeButton": props.close_button,
            "maxWidth": props.max_width,
        });
        move || {
            call(
                "setMarkerPopup",
                &[
                    ctx.map_id.clone().into(),
                    ctx.marker_id.clone().into(),
                    el_id.clone().into(),
                    opts.clone(),
                ],
            )
        }
    });

    use_drop({
        let ctx = ctx.clone();
        move || call("removeMarkerPopup", &[ctx.map_id.clone().into(), ctx.marker_id.clone().into()])
    });

    rsx! {
        div {
            id: "{el_id}",
            class: "mapcn-popup-body mapcn-pending {props.class}",
            // The popup is a child of the marker in the component tree, so keep its clicks
            // from reaching the marker's own `on_click`.
            onclick: move |evt| evt.stop_propagation(),
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct MarkerTooltipProps {
    #[props(into, default)]
    pub class: String,
    #[props(default = 16.0)]
    pub offset: f64,
    pub children: Element,
}

/// A small label shown while the pointer is over the marker.
#[component]
pub fn MarkerTooltip(props: MarkerTooltipProps) -> Element {
    let ctx = use_context::<MarkerContext>();
    let el_id = use_hook(|| next_id("mapcn-tooltip-el"));

    use_effect({
        let (ctx, el_id) = (ctx.clone(), el_id.clone());
        let opts = json!({ "offset": props.offset });
        move || {
            call(
                "setMarkerTooltip",
                &[
                    ctx.map_id.clone().into(),
                    ctx.marker_id.clone().into(),
                    el_id.clone().into(),
                    opts.clone(),
                ],
            )
        }
    });

    rsx! {
        div {
            id: "{el_id}",
            class: "mapcn-tooltip-body mapcn-pending {props.class}",
            {props.children}
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelPosition {
    #[default]
    Top,
    Bottom,
}

#[derive(Props, Clone, PartialEq)]
pub struct MarkerLabelProps {
    #[props(default)]
    pub position: LabelPosition,
    #[props(into, default)]
    pub class: String,
    pub children: Element,
}

/// Text that is always visible next to the marker.
#[component]
pub fn MarkerLabel(props: MarkerLabelProps) -> Element {
    let position = match props.position {
        LabelPosition::Top => "top",
        LabelPosition::Bottom => "bottom",
    };
    rsx! {
        span { class: "mapcn-marker-label {props.class}", "data-position": position, {props.children} }
    }
}
