# mapcn-dioxus

Map components for Dioxus, modeled on [mapcn](https://mapcn.dev). The crate wraps
[MapLibre GL JS](https://maplibre.org) and uses the free CARTO basemaps, so there is no API key
and no Tailwind requirement. The map follows light and dark mode on its own.

## Install

Copy the source into your project, like shadcn, so you can edit it:

```sh
dx components add mapcn --git https://github.com/Beirun/mapcn-dioxus
```

This puts the files in `src/components/mapcn/` and adds `serde` and `serde_json` to your
`Cargo.toml`. Then add `mod components;` to `main.rs` and `use components::mapcn::*;` where you
need the maps. Pass `--module-path` to put them somewhere else.

Or depend on the crate and get updates through git:

```sh
cargo add --git https://github.com/Beirun/mapcn-dioxus mapcn-dioxus
```

## Example

```rust
use dioxus::prelude::*;
use mapcn_dioxus::*; // with `dx components add`: use crate::components::mapcn::*;

#[component]
fn App() -> Element {
    rsx! {
        Map {
            style: "height: 400px",
            center: LngLat::new(-74.006, 40.7128),
            zoom: 11.0,
            MapControls { show_zoom: true, show_compass: true }
            MapMarker { longitude: -74.006, latitude: 40.7128,
                MarkerContent {}
                MarkerTooltip { "New York" }
                MarkerPopup { h3 { "New York City" } p { "Population: 8.3M" } }
            }
        }
    }
}
```

## Components

| Component | What it does |
| --- | --- |
| `Map` | The map. Props: `center`, `zoom`, `pitch`, `bearing`, `theme`, `projection`, `light_style`, `dark_style`, `on_click`, `on_move_end`, `on_load`. |
| `MapControls` | Zoom, compass, locate and fullscreen buttons in any corner. |
| `MapMarker` | A point on the map, optionally `draggable` with `on_drag_end`. |
| `MarkerContent` | The marker's look. A blue dot when left empty. |
| `MarkerPopup` / `MarkerTooltip` / `MarkerLabel` | A click card, a hover label, and always-on text. |
| `MapPopup` | A popup at a coordinate, open while rendered. |
| `MapRoute` | A line through `Vec<[f64; 2]>`, with color, width, opacity and dashes. |
| `MapClusterLayer` | Clusters a GeoJSON point collection, zooms in on click. |
| `MapHandle` / `use_map` | Move the camera from code: `fly_to`, `ease_to`, `jump_to`, `fit_bounds`. |

Marker, popup and tooltip contents are ordinary Dioxus elements, so they can hold signals,
event handlers and your own components.

To drive the camera from outside the map, give it an id and build a handle:

```rust
Map { id: "city-map", /* ... */ }
let handle = MapHandle::new("city-map");
handle.fly_to(LngLat::new(139.69, 35.69), CameraOptions { zoom: Some(10.0), ..Default::default() });
```

## Theming

`Theme::Light` or `Theme::Dark` forces a scheme. Leave `theme` unset and the map follows `.dark` on
`<html>`, then the OS setting. Controls and popups read `--mapcn-*` CSS variables from
`.mapcn-root`, so override `--mapcn-bg`, `--mapcn-fg`, `--mapcn-primary` and the rest to restyle them.
Pass `light_style` and `dark_style` to swap in your own MapLibre style URLs.

## How it works

The first `Map` injects a small bridge script and stylesheet through `document::eval`, then loads
MapLibre 5.24.2 from unpkg. Components talk to the bridge by map id, so children can mount before
the map exists. Markers and popups are real Dioxus DOM that the bridge moves into MapLibre's
containers. Routes and clusters live in the map style; the bridge replays them after a theme change.

## Run the demo

```sh
dx serve --package mapcn-demo --platform web
```

The demo needs `dx` 0.7. Add `--platform android` to run it on a connected phone (needs the Android SDK, NDK and a JDK). It shows a basic map with click popups, markers, the camera handle, a
route, 600 clustered points and a globe.

## Limits

- Tested in Chrome (`web`) and in the Android WebView on one Xiaomi phone. Desktop and iOS use the same `document::eval` path but are untested.
- MapLibre and the basemaps load over the network, so the first paint needs a connection.
- `center`, `zoom`, `pitch` and `bearing` on `Map` set the starting view only. Use `MapHandle` afterwards.
