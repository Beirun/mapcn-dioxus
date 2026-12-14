use crate::bridge::{call, listen, next_id};
use crate::map::MapContext;
use crate::types::LngLat;
use dioxus::prelude::*;
use serde::Deserialize;
use serde_json::{json, Value};

/// A click on a single, unclustered point.
#[derive(Clone, Debug, PartialEq)]
pub struct PointClick {
    pub position: LngLat,
    /// The GeoJSON feature's `properties`.
    pub properties: Value,
}

/// A click on a cluster bubble.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClusterClick {
    pub position: LngLat,
    /// How many points the cluster holds.
    pub count: u32,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ClusterEvent {
    PointClick { lng: f64, lat: f64, properties: Value },
    ClusterClick { lng: f64, lat: f64, count: u32 },
}

#[derive(Props, Clone, PartialEq)]
pub struct MapClusterLayerProps {
    #[props(into)]
    pub id: Option<String>,
    /// A GeoJSON `FeatureCollection` of `Point` features.
    pub data: Value,
    #[props(default = 14)]
    pub cluster_max_zoom: u8,
    /// Cluster radius in pixels.
    #[props(default = 50)]
    pub cluster_radius: u32,
    /// Bubble colors for small, medium and large clusters.
    #[props(default = ["#22c55e", "#eab308", "#ef4444"].map(String::from))]
    pub cluster_colors: [String; 3],
    /// Point counts where the color and size step up.
    #[props(default = [100, 750])]
    pub cluster_thresholds: [u32; 2],
    #[props(into, default = "#3b82f6".to_string())]
    pub point_color: String,
    /// Zoom into a cluster when it is clicked.
    #[props(default = true)]
    pub zoom_on_click: bool,
    pub on_point_click: Option<EventHandler<PointClick>>,
    pub on_cluster_click: Option<EventHandler<ClusterClick>>,
}

/// Groups nearby points into bubbles that split apart as you zoom in.
#[component]
pub fn MapClusterLayer(props: MapClusterLayerProps) -> Element {
    let map_id = use_context::<MapContext>().id;
    let layer_id = use_hook(|| props.id.clone().unwrap_or_else(|| next_id("cluster")));

    use_hook({
        let (map_id, layer_id) = (map_id.clone(), layer_id.clone());
        let (on_point_click, on_cluster_click) = (props.on_point_click, props.on_cluster_click);
        move || {
            listen::<ClusterEvent, _>(&map_id, &format!("overlay:{layer_id}"), move |event| match event {
                ClusterEvent::PointClick { lng, lat, properties } => {
                    if let Some(cb) = on_point_click {
                        cb.call(PointClick {
                            position: LngLat { lng, lat },
                            properties,
                        });
                    }
                }
                ClusterEvent::ClusterClick { lng, lat, count } => {
                    if let Some(cb) = on_cluster_click {
                        cb.call(ClusterClick {
                            position: LngLat { lng, lat },
                            count,
                        });
                    }
                }
            });
        }
    });

    let (effect_map_id, effect_layer_id) = (map_id.clone(), layer_id.clone());
    let MapClusterLayerProps {
        data,
        cluster_max_zoom,
        cluster_radius,
        cluster_colors,
        cluster_thresholds,
        point_color,
        zoom_on_click,
        ..
    } = props;
    use_effect(use_reactive!(|(
        effect_map_id,
        effect_layer_id,
        data,
        cluster_max_zoom,
        cluster_radius,
        cluster_colors,
        cluster_thresholds,
        point_color,
        zoom_on_click
    )| {
        let spec = json!({
            "data": data,
            "clusterMaxZoom": cluster_max_zoom,
            "clusterRadius": cluster_radius,
            "clusterColors": cluster_colors,
            "clusterThresholds": cluster_thresholds,
            "pointColor": point_color,
            "zoomOnClick": zoom_on_click,
        });
        call(
            "setOverlay",
            &[effect_map_id.into(), effect_layer_id.into(), "cluster".into(), spec],
        );
    }));

    use_drop({
        let layer_id = layer_id.clone();
        move || call("removeOverlay", &[map_id.clone().into(), layer_id.clone().into()])
    });

    rsx! {}
}
