use crate::bridge::{call, listen, next_id};
use crate::map::MapContext;
use dioxus::prelude::*;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum PopupEvent {
    Close,
}

#[derive(Props, Clone, PartialEq)]
pub struct MapPopupProps {
    pub longitude: f64,
    pub latitude: f64,
    /// Called when the user dismisses the popup. Stop rendering the popup in response.
    pub on_close: Option<EventHandler<()>>,
    #[props(default)]
    pub close_button: bool,
    #[props(default)]
    pub close_on_click: bool,
    #[props(default = 10.0)]
    pub offset: f64,
    #[props(into, default = "300px".to_string())]
    pub max_width: String,
    #[props(into, default)]
    pub class: String,
    pub children: Element,
}

/// A popup anchored to a coordinate. It is open while it is rendered.
#[component]
pub fn MapPopup(props: MapPopupProps) -> Element {
    let map_id = use_context::<MapContext>().id;
    let popup_id = use_hook(|| next_id("mapcn-popup"));
    let el_id = format!("{popup_id}-el");

    use_hook({
        let (map_id, popup_id) = (map_id.clone(), popup_id.clone());
        let on_close = props.on_close;
        move || {
            listen::<PopupEvent, _>(&map_id, &format!("popup:{popup_id}"), move |event| {
                let PopupEvent::Close = event;
                if let Some(cb) = on_close {
                    cb.call(());
                }
            });
        }
    });

    use_effect({
        let (map_id, popup_id, el_id) = (map_id.clone(), popup_id.clone(), el_id.clone());
        let opts = json!({
            "lng": props.longitude,
            "lat": props.latitude,
            "offset": props.offset,
            "closeButton": props.close_button,
            "closeOnClick": props.close_on_click,
            "maxWidth": props.max_width,
        });
        move || {
            call(
                "addPopup",
                &[
                    map_id.clone().into(),
                    popup_id.clone().into(),
                    el_id.clone().into(),
                    opts.clone(),
                ],
            )
        }
    });

    {
        let (map_id, popup_id) = (map_id.clone(), popup_id.clone());
        let (longitude, latitude) = (props.longitude, props.latitude);
        use_effect(use_reactive!(|(map_id, popup_id, longitude, latitude)| {
            call(
                "movePopup",
                &[map_id.into(), popup_id.into(), longitude.into(), latitude.into()],
            );
        }));
    }

    use_drop({
        let (map_id, popup_id) = (map_id.clone(), popup_id.clone());
        move || call("removePopup", &[map_id.clone().into(), popup_id.clone().into()])
    });

    rsx! {
        div { id: "{el_id}", class: "mapcn-popup-body mapcn-pending {props.class}", {props.children} }
    }
}
