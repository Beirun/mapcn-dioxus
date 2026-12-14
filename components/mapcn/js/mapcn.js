// mapcn-dioxus bridge: a thin layer between Dioxus components and MapLibre GL JS.
// Rust calls the functions on window.__mapcn through document::eval. Every function
// takes a map id first, and waits for the map to exist, so components can call in
// any order (children can mount before the Map has finished creating itself).
(function () {
  if (window.__mapcn) return;

  const MAPLIBRE_VERSION = "5.24.2";
  const MAPLIBRE_JS = `https://unpkg.com/maplibre-gl@${MAPLIBRE_VERSION}/dist/maplibre-gl.js`;
  const MAPLIBRE_CSS = `https://unpkg.com/maplibre-gl@${MAPLIBRE_VERSION}/dist/maplibre-gl.css`;
  const DEFAULT_STYLES = {
    light: "https://basemaps.cartocdn.com/gl/positron-gl-style/style.json",
    dark: "https://basemaps.cartocdn.com/gl/dark-matter-gl-style/style.json",
  };

  const maps = new Map();

  function deferred() {
    let resolve;
    const promise = new Promise((r) => (resolve = r));
    return { promise, resolve };
  }

  let libPromise = null;
  function loadLib() {
    if (libPromise) return libPromise;
    libPromise = new Promise((resolve, reject) => {
      if (window.maplibregl) return resolve(window.maplibregl);
      const link = document.createElement("link");
      link.rel = "stylesheet";
      link.href = MAPLIBRE_CSS;
      document.head.appendChild(link);
      const script = document.createElement("script");
      script.src = MAPLIBRE_JS;
      script.onload = () => resolve(window.maplibregl);
      script.onerror = () => reject(new Error("mapcn: failed to load MapLibre GL JS"));
      document.head.appendChild(script);
    });
    return libPromise;
  }

  function rec(id) {
    let r = maps.get(id);
    if (!r) {
      r = {
        id,
        map: null,
        mapReady: deferred(),
        root: null,
        theme: null, // "light" | "dark" | null (follow the page)
        currentTheme: null,
        styles: { ...DEFAULT_STYLES },
        styleReady: false,
        overlays: new Map(), // overlay id -> { type, spec }
        markers: new Map(), // marker id -> { marker, ready, cleanups }
        popups: new Map(),
        channels: new Map(), // key -> send function
        buffers: new Map(), // key -> events sent before the Rust side listened
        cleanups: [],
      };
      maps.set(id, r);
    }
    return r;
  }

  function markerRec(r, id) {
    let m = r.markers.get(id);
    if (!m) {
      m = { marker: null, ready: deferred(), cleanups: [] };
      r.markers.set(id, m);
    }
    return m;
  }

  // ---- events from JS to Rust ------------------------------------------------

  function emit(r, key, payload) {
    const send = r.channels.get(key);
    if (!send) {
      if (!r.buffers.has(key)) r.buffers.set(key, []);
      r.buffers.get(key).push(payload);
      return;
    }
    try {
      send(payload);
    } catch (_) {
      r.channels.delete(key);
    }
  }

  function listen(mapId, key, dioxus) {
    const r = rec(mapId);
    r.channels.set(key, (v) => dioxus.send(v));
    const pending = r.buffers.get(key);
    if (pending) {
      r.buffers.delete(key);
      pending.forEach((v) => emit(r, key, v));
    }
  }

  function unlisten(mapId, key) {
    const r = maps.get(mapId);
    if (r) {
      r.channels.delete(key);
      r.buffers.delete(key);
    }
  }

  // ---- theme -----------------------------------------------------------------

  function pageTheme() {
    const html = document.documentElement;
    if (html.classList.contains("dark") || html.dataset.theme === "dark") return "dark";
    if (html.classList.contains("light") || html.dataset.theme === "light") return "light";
    return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  }

  function resolveTheme(r) {
    return r.theme === "light" || r.theme === "dark" ? r.theme : pageTheme();
  }

  function applyTheme(r) {
    const next = resolveTheme(r);
    if (r.root) r.root.dataset.mapcnTheme = next;
    if (!r.map || next === r.currentTheme) return;
    r.currentTheme = next;
    r.styleReady = false;
    r.map.setStyle(r.styles[next], { diff: false });
  }

  function setTheme(mapId, theme) {
    const r = rec(mapId);
    r.theme = theme;
    applyTheme(r);
  }

  // ---- map lifecycle ---------------------------------------------------------

  async function create(mapId, canvasId, opts) {
    const r = rec(mapId);
    const ml = await loadLib();
    const el = document.getElementById(canvasId);
    if (!el || r.map) return;

    r.root = el.parentElement;
    r.theme = opts.theme || null;
    r.styles = {
      light: opts.lightStyle || DEFAULT_STYLES.light,
      dark: opts.darkStyle || DEFAULT_STYLES.dark,
    };
    r.currentTheme = resolveTheme(r);
    r.root.dataset.mapcnTheme = r.currentTheme;

    const map = new ml.Map({
      container: el,
      style: r.styles[r.currentTheme],
      center: opts.center,
      zoom: opts.zoom,
      pitch: opts.pitch,
      bearing: opts.bearing,
      attributionControl: { compact: true },
    });
    r.map = map;

    map.on("style.load", () => {
      r.styleReady = true;
      if (opts.projection) {
        try {
          map.setProjection({ type: opts.projection });
        } catch (_) {}
      }
      r.overlays.forEach((ov, id) => applyOverlay(r, id, ov));
    });
    map.on("load", () => {
      r.root.dataset.loaded = "true";
      emit(r, "map", { type: "load" });
    });
    map.on("click", (e) => {
      emit(r, "map", { type: "click", lng: e.lngLat.lng, lat: e.lngLat.lat });
    });
    map.on("moveend", () => {
      const c = map.getCenter();
      emit(r, "map", {
        type: "move_end",
        lng: c.lng,
        lat: c.lat,
        zoom: map.getZoom(),
        bearing: map.getBearing(),
        pitch: map.getPitch(),
      });
    });
    const syncBearing = () => {
      r.root.style.setProperty("--mapcn-bearing", map.getBearing() + "deg");
      r.root.style.setProperty("--mapcn-pitch", map.getPitch() + "deg");
    };
    map.on("rotate", syncBearing);
    map.on("pitch", syncBearing);

    // Follow the page theme when the app flips `.dark` on <html> or the OS theme changes.
    const observer = new MutationObserver(() => applyTheme(r));
    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["class", "data-theme"],
    });
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const onMedia = () => applyTheme(r);
    media.addEventListener("change", onMedia);
    r.cleanups.push(() => {
      observer.disconnect();
      media.removeEventListener("change", onMedia);
    });

    r.mapReady.resolve(map);
  }

  function destroy(mapId) {
    const r = maps.get(mapId);
    if (!r) return;
    r.cleanups.forEach((fn) => fn());
    r.markers.forEach((m) => m.marker && m.marker.remove());
    r.popups.forEach((p) => p.popup && p.popup.remove());
    if (r.map) r.map.remove();
    maps.delete(mapId);
  }

  // ---- camera ----------------------------------------------------------------

  async function camera(mapId, kind, opts) {
    const r = rec(mapId);
    const map = await r.mapReady.promise;
    if (kind === "jump") map.jumpTo(opts);
    else if (kind === "ease") map.easeTo(opts);
    else map.flyTo(opts);
  }

  async function fitBounds(mapId, bounds, opts) {
    const map = await rec(mapId).mapReady.promise;
    map.fitBounds(bounds, opts);
  }

  async function zoomBy(mapId, delta) {
    const map = await rec(mapId).mapReady.promise;
    delta > 0 ? map.zoomIn() : map.zoomOut();
  }

  async function resetNorth(mapId) {
    const map = await rec(mapId).mapReady.promise;
    map.easeTo({ bearing: 0, pitch: 0 });
  }

  async function locate(mapId, zoom) {
    const map = await rec(mapId).mapReady.promise;
    if (!navigator.geolocation) return;
    navigator.geolocation.getCurrentPosition(
      (pos) => {
        map.flyTo({
          center: [pos.coords.longitude, pos.coords.latitude],
          zoom: Math.max(map.getZoom(), zoom || 14),
          duration: 1500,
        });
      },
      () => {},
    );
  }

  function toggleFullscreen(mapId) {
    const r = maps.get(mapId);
    if (!r || !r.root) return;
    if (document.fullscreenElement) document.exitFullscreen();
    else if (r.root.requestFullscreen) r.root.requestFullscreen();
  }

  // ---- markers ---------------------------------------------------------------

  async function addMarker(mapId, markerId, elId, opts) {
    const r = rec(mapId);
    const ml = await loadLib();
    const map = await r.mapReady.promise;
    const el = document.getElementById(elId);
    const rm = markerRec(r, markerId);
    if (!el) return;
    el.classList.remove("mapcn-pending");
    const marker = new ml.Marker({
      element: el,
      draggable: !!opts.draggable,
      anchor: opts.anchor || "center",
    })
      .setLngLat([opts.lng, opts.lat])
      .addTo(map);
    marker.on("dragend", () => {
      const p = marker.getLngLat();
      emit(r, "marker:" + markerId, { type: "drag_end", lng: p.lng, lat: p.lat });
    });
    rm.marker = marker;
    rm.ready.resolve(marker);
  }

  async function moveMarker(mapId, markerId, lng, lat) {
    const rm = markerRec(rec(mapId), markerId);
    const marker = await rm.ready.promise;
    const p = marker.getLngLat();
    if (p.lng !== lng || p.lat !== lat) marker.setLngLat([lng, lat]);
  }

  async function setMarkerDraggable(mapId, markerId, draggable) {
    const marker = await markerRec(rec(mapId), markerId).ready.promise;
    marker.setDraggable(!!draggable);
  }

  async function setMarkerPopup(mapId, markerId, elId, opts) {
    const r = rec(mapId);
    const ml = await loadLib();
    const rm = markerRec(r, markerId);
    const marker = await rm.ready.promise;
    const el = document.getElementById(elId);
    if (!el) return;
    el.classList.remove("mapcn-pending");
    const popup = new ml.Popup({
      offset: opts.offset,
      closeButton: opts.closeButton,
      maxWidth: opts.maxWidth,
      className: "mapcn-popup",
    }).setDOMContent(el);
    marker.setPopup(popup);
    // A tooltip would sit on top of the card, so drop it while the card is open.
    popup.on("open", () => rm.hideTooltip && rm.hideTooltip());
    rm.cleanups.push(() => marker.setPopup(null));
  }

  function removeMarkerPopup(mapId, markerId) {
    const r = maps.get(mapId);
    const rm = r && r.markers.get(markerId);
    if (rm && rm.marker) rm.marker.setPopup(null);
  }

  async function setMarkerTooltip(mapId, markerId, elId, opts) {
    const r = rec(mapId);
    const ml = await loadLib();
    const map = await r.mapReady.promise;
    const rm = markerRec(r, markerId);
    const marker = await rm.ready.promise;
    const el = document.getElementById(elId);
    if (!el) return;
    el.classList.remove("mapcn-pending");
    const tip = new ml.Popup({
      offset: opts.offset,
      closeButton: false,
      closeOnClick: false,
      focusAfterOpen: false,
      className: "mapcn-tooltip",
    }).setDOMContent(el);
    const host = marker.getElement();
    const enter = () => {
      const card = marker.getPopup();
      if (card && card.isOpen()) return;
      tip.setLngLat(marker.getLngLat()).addTo(map);
    };
    const leave = () => tip.remove();
    rm.hideTooltip = leave;
    host.addEventListener("mouseenter", enter);
    host.addEventListener("mouseleave", leave);
    rm.cleanups.push(() => {
      host.removeEventListener("mouseenter", enter);
      host.removeEventListener("mouseleave", leave);
      tip.remove();
    });
  }

  function removeMarker(mapId, markerId) {
    const r = maps.get(mapId);
    if (!r) return;
    const rm = r.markers.get(markerId);
    if (!rm) return;
    rm.cleanups.forEach((fn) => fn());
    if (rm.marker) rm.marker.remove();
    r.markers.delete(markerId);
    unlisten(mapId, "marker:" + markerId);
  }

  // ---- standalone popups -----------------------------------------------------

  async function addPopup(mapId, popupId, elId, opts) {
    const r = rec(mapId);
    const ml = await loadLib();
    const map = await r.mapReady.promise;
    const el = document.getElementById(elId);
    if (!el) return;
    el.classList.remove("mapcn-pending");
    const entry = { popup: null, silent: false };
    const popup = new ml.Popup({
      offset: opts.offset,
      closeButton: opts.closeButton,
      closeOnClick: opts.closeOnClick,
      maxWidth: opts.maxWidth,
      className: "mapcn-popup",
    })
      .setLngLat([opts.lng, opts.lat])
      .setDOMContent(el)
      .addTo(map);
    popup.on("close", () => {
      if (!entry.silent) emit(r, "popup:" + popupId, { type: "close" });
    });
    entry.popup = popup;
    r.popups.set(popupId, entry);
  }

  function movePopup(mapId, popupId, lng, lat) {
    const r = maps.get(mapId);
    const entry = r && r.popups.get(popupId);
    if (entry && entry.popup) entry.popup.setLngLat([lng, lat]);
  }

  function removePopup(mapId, popupId) {
    const r = maps.get(mapId);
    const entry = r && r.popups.get(popupId);
    if (!entry) return;
    entry.silent = true;
    entry.popup.remove();
    r.popups.delete(popupId);
    unlisten(mapId, "popup:" + popupId);
  }

  // ---- style-bound overlays (routes, clusters) ---------------------------------
  // Overlays live in the map style, so a theme switch wipes them. We keep the spec
  // for each one and re-apply it on every `style.load`.

  function setOverlay(mapId, id, type, spec) {
    const r = rec(mapId);
    const ov = { type, spec };
    r.overlays.set(id, ov);
    r.mapReady.promise.then(() => {
      // A style that is still loading will replay overlays from its own style.load.
      if (r.styleReady && r.overlays.get(id) === ov) applyOverlay(r, id, ov);
    });
  }

  function removeOverlay(mapId, id) {
    const r = maps.get(mapId);
    if (!r) return;
    const ov = r.overlays.get(id);
    r.overlays.delete(id);
    unlisten(mapId, "overlay:" + id);
    if (r.map && ov && r.styleReady) clearOverlay(r.map, id, ov.type);
  }

  function applyOverlay(r, id, ov) {
    try {
      if (ov.type === "route") applyRoute(r.map, id, ov.spec);
      else if (ov.type === "cluster") applyCluster(r, id, ov.spec);
    } catch (e) {
      console.error("mapcn: could not apply overlay", id, e);
    }
  }

  function clearOverlay(map, id, type) {
    const ids = type === "route" ? routeIds(id) : clusterIds(id);
    [ids.line, ids.casing, ids.count, ids.points, ids.clusters].forEach((l) => {
      if (l && map.getLayer(l)) map.removeLayer(l);
    });
    if (map.getSource(ids.source)) map.removeSource(ids.source);
  }

  function routeIds(id) {
    const source = `mapcn-route-${id}`;
    return { source, line: `${source}-line` };
  }

  function applyRoute(map, id, s) {
    const ids = routeIds(id);
    const data = {
      type: "Feature",
      properties: {},
      geometry: { type: "LineString", coordinates: s.coordinates },
    };
    const paint = {
      "line-color": s.color,
      "line-width": s.width,
      "line-opacity": s.opacity,
    };
    if (map.getSource(ids.source) && map.getLayer(ids.line)) {
      map.getSource(ids.source).setData(data);
      Object.entries(paint).forEach(([k, v]) => map.setPaintProperty(ids.line, k, v));
      map.setPaintProperty(ids.line, "line-dasharray", s.dashArray || null);
      return;
    }
    if (map.getSource(ids.source)) map.removeSource(ids.source);
    map.addSource(ids.source, { type: "geojson", data });
    map.addLayer({
      id: ids.line,
      type: "line",
      source: ids.source,
      layout: { "line-join": "round", "line-cap": "round" },
      paint: s.dashArray ? { ...paint, "line-dasharray": s.dashArray } : paint,
    });
  }

  function clusterIds(id) {
    const source = `mapcn-cluster-${id}`;
    return {
      source,
      clusters: `${source}-clusters`,
      count: `${source}-count`,
      points: `${source}-points`,
    };
  }

  function applyCluster(r, id, s) {
    const map = r.map;
    const ids = clusterIds(id);
    const sourceKey = JSON.stringify([s.clusterMaxZoom, s.clusterRadius]);
    const existing = map.getSource(ids.source);
    if (existing && existing.__mapcnKey === sourceKey && map.getLayer(ids.clusters)) {
      existing.setData(s.data);
      return;
    }
    clearOverlay(map, id, "cluster");

    map.addSource(ids.source, {
      type: "geojson",
      data: s.data,
      cluster: true,
      clusterMaxZoom: s.clusterMaxZoom,
      clusterRadius: s.clusterRadius,
    });
    map.getSource(ids.source).__mapcnKey = sourceKey;

    const [c0, c1, c2] = s.clusterColors;
    const [t0, t1] = s.clusterThresholds;
    map.addLayer({
      id: ids.clusters,
      type: "circle",
      source: ids.source,
      filter: ["has", "point_count"],
      paint: {
        "circle-color": ["step", ["get", "point_count"], c0, t0, c1, t1, c2],
        "circle-radius": ["step", ["get", "point_count"], 18, t0, 24, t1, 30],
        "circle-stroke-width": 2,
        "circle-stroke-color": "#ffffff",
        "circle-opacity": 0.9,
      },
    });
    map.addLayer({
      id: ids.count,
      type: "symbol",
      source: ids.source,
      filter: ["has", "point_count"],
      layout: {
        "text-field": ["get", "point_count_abbreviated"],
        "text-font": ["Montserrat Medium", "Open Sans Regular"],
        "text-size": 12,
        "text-allow-overlap": true,
      },
      paint: { "text-color": "#ffffff" },
    });
    map.addLayer({
      id: ids.points,
      type: "circle",
      source: ids.source,
      filter: ["!", ["has", "point_count"]],
      paint: {
        "circle-color": s.pointColor,
        "circle-radius": 6,
        "circle-stroke-width": 2,
        "circle-stroke-color": "#ffffff",
      },
    });

    // Handlers are bound to layer ids, which survive style swaps. Bind them once.
    if (!r.clusterBound) r.clusterBound = new Set();
    if (r.clusterBound.has(id)) return;
    r.clusterBound.add(id);
    const key = "overlay:" + id;
    const current = () => (r.overlays.get(id) || {}).spec || s;

    map.on("click", ids.clusters, async (e) => {
      const f = map.queryRenderedFeatures(e.point, { layers: [ids.clusters] })[0];
      if (!f) return;
      const [lng, lat] = f.geometry.coordinates;
      emit(r, key, { type: "cluster_click", lng, lat, count: f.properties.point_count });
      if (current().zoomOnClick === false) return;
      try {
        const zoom = await map.getSource(ids.source).getClusterExpansionZoom(f.properties.cluster_id);
        map.easeTo({ center: [lng, lat], zoom });
      } catch (_) {}
    });
    map.on("click", ids.points, (e) => {
      const f = e.features && e.features[0];
      if (!f) return;
      const [lng, lat] = f.geometry.coordinates.slice();
      emit(r, key, { type: "point_click", lng, lat, properties: f.properties || {} });
    });
    [ids.clusters, ids.points].forEach((layer) => {
      map.on("mouseenter", layer, () => (map.getCanvas().style.cursor = "pointer"));
      map.on("mouseleave", layer, () => (map.getCanvas().style.cursor = ""));
    });
  }

  // ---- bootstrap -----------------------------------------------------------------

  function init(css) {
    if (!document.getElementById("mapcn-css")) {
      const style = document.createElement("style");
      style.id = "mapcn-css";
      style.textContent = css;
      document.head.appendChild(style);
    }
    loadLib().catch((e) => console.error(e));
  }

  window.__mapcn = {
    init,
    create,
    destroy,
    listen,
    unlisten,
    setTheme,
    camera,
    fitBounds,
    zoomBy,
    resetNorth,
    locate,
    toggleFullscreen,
    addMarker,
    moveMarker,
    setMarkerDraggable,
    setMarkerPopup,
    removeMarkerPopup,
    setMarkerTooltip,
    removeMarker,
    addPopup,
    movePopup,
    removePopup,
    setOverlay,
    removeOverlay,
  };
})();
