use super::bridge::call;
use super::map::MapContext;
use dioxus::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ControlPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

impl ControlPosition {
    fn as_str(self) -> &'static str {
        match self {
            ControlPosition::TopLeft => "top-left",
            ControlPosition::TopRight => "top-right",
            ControlPosition::BottomLeft => "bottom-left",
            ControlPosition::BottomRight => "bottom-right",
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct MapControlsProps {
    #[props(default)]
    pub position: ControlPosition,
    #[props(default = true)]
    pub show_zoom: bool,
    /// A compass button that rotates with the map and resets bearing and pitch on click.
    #[props(default)]
    pub show_compass: bool,
    /// Flies to the browser's geolocation.
    #[props(default)]
    pub show_locate: bool,
    #[props(default)]
    pub show_fullscreen: bool,
}

/// Zoom, compass, locate and fullscreen buttons, anchored to a corner of the map.
#[component]
pub fn MapControls(props: MapControlsProps) -> Element {
    let id = use_context::<MapContext>().id;
    let run = {
        let id = id.clone();
        move |func: &'static str, extra: Option<serde_json::Value>| {
            let mut args = vec![id.clone().into()];
            args.extend(extra);
            call(func, &args);
        }
    };

    rsx! {
        div { class: "mapcn-controls", "data-position": props.position.as_str(),
            if props.show_zoom {
                div { class: "mapcn-control-group",
                    button {
                        class: "mapcn-control-btn",
                        r#type: "button",
                        "aria-label": "Zoom in",
                        onclick: {
                            let run = run.clone();
                            move |_| run("zoomBy", Some(1.into()))
                        },
                        svg { view_box: "0 0 24 24",
                            path { d: "M5 12h14" }
                            path { d: "M12 5v14" }
                        }
                    }
                    button {
                        class: "mapcn-control-btn",
                        r#type: "button",
                        "aria-label": "Zoom out",
                        onclick: {
                            let run = run.clone();
                            move |_| run("zoomBy", Some((-1).into()))
                        },
                        svg { view_box: "0 0 24 24", path { d: "M5 12h14" } }
                    }
                }
            }
            if props.show_compass {
                div { class: "mapcn-control-group",
                    button {
                        class: "mapcn-control-btn",
                        r#type: "button",
                        "aria-label": "Reset bearing to north",
                        onclick: {
                            let run = run.clone();
                            move |_| run("resetNorth", None)
                        },
                        svg { class: "mapcn-compass-icon", view_box: "0 0 24 24",
                            circle { cx: "12", cy: "12", r: "10" }
                            polygon { points: "16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76" }
                        }
                    }
                }
            }
            if props.show_locate {
                div { class: "mapcn-control-group",
                    button {
                        class: "mapcn-control-btn",
                        r#type: "button",
                        "aria-label": "Find my location",
                        onclick: {
                            let run = run.clone();
                            move |_| run("locate", None)
                        },
                        svg { view_box: "0 0 24 24",
                            line { x1: "2", x2: "5", y1: "12", y2: "12" }
                            line { x1: "19", x2: "22", y1: "12", y2: "12" }
                            line { x1: "12", x2: "12", y1: "2", y2: "5" }
                            line { x1: "12", x2: "12", y1: "19", y2: "22" }
                            circle { cx: "12", cy: "12", r: "7" }
                            circle { cx: "12", cy: "12", r: "3" }
                        }
                    }
                }
            }
            if props.show_fullscreen {
                div { class: "mapcn-control-group",
                    button {
                        class: "mapcn-control-btn",
                        r#type: "button",
                        "aria-label": "Toggle fullscreen",
                        onclick: {
                            let run = run.clone();
                            move |_| run("toggleFullscreen", None)
                        },
                        svg { view_box: "0 0 24 24",
                            path { d: "M8 3H5a2 2 0 0 0-2 2v3" }
                            path { d: "M21 8V5a2 2 0 0 0-2-2h-3" }
                            path { d: "M3 16v3a2 2 0 0 0 2 2h3" }
                            path { d: "M16 21h3a2 2 0 0 0 2-2v-3" }
                        }
                    }
                }
            }
        }
    }
}
