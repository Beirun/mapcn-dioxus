use dioxus::prelude::*;
use mapcn_dioxus::*;
use serde_json::{json, Value};

const DEMO_CSS: Asset = asset!("/assets/demo.css");

fn main() {
    dioxus::launch(App);
}

struct City {
    name: &'static str,
    note: &'static str,
    lng: f64,
    lat: f64,
}

const CITIES: [City; 5] = [
    City { name: "New York", note: "The Big Apple", lng: -74.006, lat: 40.7128 },
    City { name: "London", note: "On the Thames", lng: -0.1276, lat: 51.5072 },
    City { name: "Tokyo", note: "Largest metro area on earth", lng: 139.6917, lat: 35.6895 },
    City { name: "Cape Town", note: "Beneath Table Mountain", lng: 18.4241, lat: -33.9249 },
    City { name: "Sydney", note: "Harbour city", lng: 151.2093, lat: -33.8688 },
];

/// A few hundred scattered points, so the cluster demo has something to group.
fn sample_points() -> Value {
    let mut seed: u64 = 42;
    let mut next = move || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as f64 / (1u64 << 31) as f64
    };
    let hubs = [(-122.4, 37.8), (-74.0, 40.7), (-87.6, 41.9), (-95.4, 29.8), (-118.2, 34.0)];
    let features: Vec<Value> = (0..600)
        .map(|i| {
            let (hx, hy) = hubs[i % hubs.len()];
            let (dx, dy) = ((next() - 0.5) * 3.0, (next() - 0.5) * 2.0);
            json!({
                "type": "Feature",
                "properties": { "id": i, "name": format!("Spot #{i}") },
                "geometry": { "type": "Point", "coordinates": [hx + dx, hy + dy] }
            })
        })
        .collect();
    json!({ "type": "FeatureCollection", "features": features })
}

#[component]
fn App() -> Element {
    let mut dark = use_signal(|| false);

    rsx! {
        document::Stylesheet { href: DEMO_CSS }
        main { class: "page",
            header { class: "page-head",
                div {
                    h1 { "mapcn-dioxus" }
                    p { "Map components for Dioxus, built on MapLibre GL. No API key." }
                }
                button {
                    class: "toggle",
                    r#type: "button",
                    onclick: move |_| {
                        let next = !dark();
                        dark.set(next);
                        document::eval(&format!(
                            "document.documentElement.classList.toggle('dark', {next});"
                        ));
                    },
                    if dark() { "Light mode" } else { "Dark mode" }
                }
            }

            Section { title: "Basic map", text: "Zoom, compass, locate and fullscreen controls. Click anywhere to read the coordinates.",
                BasicDemo {}
            }
            Section { title: "Markers", text: "Hover for a tooltip, click for a popup. The blue pin is draggable.",
                MarkerDemo {}
            }
            Section { title: "Camera handle", text: "A MapHandle moves the camera from outside the map.",
                CameraDemo {}
            }
            Section { title: "Route", text: "A dashed line with start and end markers.",
                RouteDemo {}
            }
            Section { title: "Clusters", text: "600 points grouped by density. Click a bubble to zoom in, or a point to inspect it.",
                ClusterDemo {}
            }
            Section { title: "Globe", text: "Set the projection to Globe.",
                div { class: "frame",
                    Map { projection: Projection::Globe, zoom: 1.6, MapControls { show_zoom: true } }
                }
            }
        }
    }
}

#[component]
fn Section(title: String, text: String, children: Element) -> Element {
    rsx! {
        section { class: "demo",
            h2 { "{title}" }
            p { class: "lede", "{text}" }
            {children}
        }
    }
}

#[component]
fn BasicDemo() -> Element {
    let mut clicked = use_signal(|| None::<LngLat>);
    let mut view = use_signal(|| None::<ViewState>);

    rsx! {
        div { class: "frame",
            Map {
                center: LngLat::new(-74.006, 40.7128),
                zoom: 10.5,
                on_click: move |p| clicked.set(Some(p)),
                on_move_end: move |v| view.set(Some(v)),
                MapControls {
                    position: ControlPosition::BottomRight,
                    show_zoom: true,
                    show_compass: true,
                    show_locate: true,
                    show_fullscreen: true,
                }
                if let Some(p) = clicked() {
                    MapPopup {
                        longitude: p.lng,
                        latitude: p.lat,
                        close_button: true,
                        on_close: move |_| clicked.set(None),
                        div { class: "card",
                            strong { "{p.lat:.4}, {p.lng:.4}" }
                            span { "You clicked here" }
                        }
                    }
                }
            }
        }
        p { class: "readout",
            if let Some(p) = clicked() {
                "Clicked {p.lng:.4}, {p.lat:.4}"
            } else {
                "Click the map"
            }
            if let Some(v) = view() {
                " · zoom {v.zoom:.2}"
            }
        }
    }
}

#[component]
fn MarkerDemo() -> Element {
    let mut pin = use_signal(|| LngLat::new(-0.1276, 51.5072));

    rsx! {
        div { class: "frame",
            Map { center: LngLat::new(-0.09, 51.505), zoom: 11.0,
                MapControls {}
                for city in [(-0.1419, 51.5014, "Buckingham Palace"), (-0.0754, 51.5055, "Tower Bridge"), (-0.1246, 51.5007, "Big Ben")] {
                    MapMarker { longitude: city.0, latitude: city.1,
                        MarkerContent {}
                        MarkerTooltip { "{city.2}" }
                        MarkerPopup {
                            div { class: "card",
                                strong { "{city.2}" }
                                span { "London, UK" }
                            }
                        }
                    }
                }
                MapMarker {
                    longitude: pin().lng,
                    latitude: pin().lat,
                    draggable: true,
                    on_drag_end: move |p| pin.set(p),
                    MarkerContent {
                        div { class: "pin" }
                    }
                    MarkerLabel { position: LabelPosition::Bottom, "Drag me" }
                }
            }
        }
        p { class: "readout", "Pin at {pin().lng:.4}, {pin().lat:.4}" }
    }
}

#[component]
fn CameraDemo() -> Element {
    let handle = MapHandle::new("city-map");
    let mut selected = use_signal(|| 0usize);

    rsx! {
        div { class: "pills",
            for (i, city) in CITIES.iter().enumerate() {
                button {
                    class: if selected() == i { "pill active" } else { "pill" },
                    r#type: "button",
                    onclick: {
                        let handle = handle.clone();
                        move |_| {
                            selected.set(i);
                            handle.fly_to(
                                LngLat::new(CITIES[i].lng, CITIES[i].lat),
                                CameraOptions { zoom: Some(10.0), ..Default::default() },
                            );
                        }
                    },
                    "{city.name}"
                }
            }
        }
        div { class: "frame",
            Map { id: "city-map", center: LngLat::new(CITIES[0].lng, CITIES[0].lat), zoom: 10.0,
                MapControls { show_compass: true }
                for city in CITIES.iter() {
                    MapMarker { longitude: city.lng, latitude: city.lat,
                        MarkerContent {}
                        MarkerPopup {
                            div { class: "card",
                                strong { "{city.name}" }
                                span { "{city.note}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn RouteDemo() -> Element {
    let path: Vec<[f64; 2]> = vec![
        [-73.9857, 40.7484],
        [-73.9801, 40.7527],
        [-73.9772, 40.7614],
        [-73.9733, 40.7644],
        [-73.9712, 40.7721],
        [-73.9654, 40.7812],
        [-73.9578, 40.7931],
    ];
    let (start, end) = (path[0], path[path.len() - 1]);

    rsx! {
        div { class: "frame",
            Map { center: LngLat::new(-73.97, 40.77), zoom: 12.0,
                MapControls {}
                MapRoute { coordinates: path.clone(), color: "#ef4444", width: 4.0, dash_array: [2.0, 2.0] }
                MapMarker { longitude: start[0], latitude: start[1],
                    MarkerContent { div { class: "pin green" } }
                    MarkerTooltip { "Start" }
                }
                MapMarker { longitude: end[0], latitude: end[1],
                    MarkerContent { div { class: "pin red" } }
                    MarkerTooltip { "End" }
                }
            }
        }
    }
}

#[component]
fn ClusterDemo() -> Element {
    let data = use_hook(sample_points);
    let mut picked = use_signal(|| None::<String>);

    rsx! {
        div { class: "frame",
            Map { center: LngLat::new(-98.0, 38.5), zoom: 3.3,
                MapControls {}
                MapClusterLayer {
                    data,
                    cluster_thresholds: [50, 120],
                    on_point_click: move |p: PointClick| {
                        picked.set(p.properties["name"].as_str().map(str::to_owned));
                    },
                }
            }
        }
        p { class: "readout",
            if let Some(name) = picked() {
                "Selected {name}"
            } else {
                "Click a point"
            }
        }
    }
}
