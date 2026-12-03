(() => {
  "use strict";

  // Bilingual dictionary (English primary + Indonesian toggle)
  const I18N = {
    en: {
      loading_title: "Initializing 3D Port & Warehouse Engine",
      loading_wasm: "Loading Rust WebAssembly module and building 3D port, cargo ship, trucks, and warehouse racks.",
      loading_shaders: "Preparing GPU shaders. The first visit can take up to a minute or two on integrated graphics; later visits load in seconds.",
      error_title: "WebGL2 Required",
      error_webgl: "This browser could not initialize WebGL2 for the Rust 3D engine. Enable hardware acceleration or open in Chrome, Edge, or Firefox.",
      retry_btn: "Reload Simulation",
      error_load_title: "Simulation Failed to Start",
      error_load: "The 3D engine stopped while loading or running. Reload to try again; if it keeps failing, update the browser or enable hardware acceleration.",
      status_running: "Running",
      status_paused: "Paused",
      light_day: "Day",
      light_sunset: "Sunset",
      light_night: "Night",
      btn_inspector: "Inspector",
      drawer_title: "Yard Telemetry",
      sec_capacity: "Warehouse Storage",
      metric_on_truck: "On Truck",
      metric_trucks_done: "Trucks Done",
      metric_containers: "Containers",
      metric_ships_done: "Ships Done",
      metric_trains_sent: "Trains Sent",
      metric_outbound: "Outbound",
      btn_export_manifest: "CSV",
      sec_fleet: "Active Fleet & Berth",
      hint_click_follow: "Click to follow",
      unit_ship: "Cargo Ship",
      unit_train: "Freight Train",
      unit_crane: "Port STS Crane 01",
      unit_crane2: "Port STS Crane 02",
      unit_rmg: "Rail Gantry Crane",
      unit_truck: "Port Flatbed Truck",
      unit_fl1: "Forklift 01",
      unit_fl2: "Forklift 02",
      unit_reefer: "Cold-Chain Reefer",
      unit_van: "Parts Delivery Van",
      unit_tanker: "Oil Tanker Truck",
      unit_shuttle: "Inventory -> Rail Truck",
      sec_zones: "Industrial Zones",
      zone_rail: "Rail Station",
      zone_oil: "Oil Terminal",
      zone_tower: "Control Tower",
      zone_plant: "Factory & Silos",
      zone_cold: "Cold Storage",
      zone_hq: "HQ Office",
      zone_fuel: "Fuel & Solar",
      sec_manifest: "Cargo Manifest",
      flt_all: "All",
      flt_cnt: "Cnt",
      flt_plt: "Plt",
      flt_oil: "Oil",
      manifest_empty: "Manifest records will populate as ships, trucks, and trains exchange cargo.",
      pick_cargo_head: "Cargo Manifest Onboard / Item",
      sec_log: "Live Activity Log",
      log_empty: "Waiting for first vehicle dispatch event from the 3D engine.",
      btn_pause: "Pause",
      btn_resume: "Resume",
      cam_overview: "Overview",
      cam_ship: "Port & Ship",
      cam_bay: "Loading Bay",
      cam_racks: "Warehouse",
      cam_forklift: "Forklift",
      cam_truck: "Truck",
      btn_spawn_truck: "Dispatch Truck",
      btn_clear_racks: "Clear Racks",
      btn_reset: "Reset",
      confirm_reset: "Reset the yard? All pallets, manifest records, and statistics will be cleared.",
      btn_export_csv: "Export CSV",
      btn_focus_object: "Focus Camera",
      mode_inbound: "Inbound",
      mode_outbound: "Outbound",
      help_title: "3D Controls & Shortcuts",
      help_orbit_k: "Left Drag",
      help_orbit_v: "Orbit 3D camera around yard",
      help_pan_k: "Right Drag",
      help_pan_v: "Pan camera across port and warehouse",
      help_zoom_k: "Scroll Wheel",
      help_zoom_v: "Zoom in or out",
      help_space_v: "Pause or resume simulation",
      help_cams_v: "Switch camera presets instantly",
      help_drawer_v: "Toggle Yard Telemetry Inspector",
      help_touch_k: "Touch",
      help_touch_v: "One finger orbits, two fingers pinch to zoom and drag to pan, tap selects",
      sec_kpi: "Cargo Flow",
      kpi_in: "Stored / sim-hour",
      kpi_out: "Dispatched / sim-hour",
      kpi_dwell: "Avg rack dwell",
      kpi_queue: "Rail platform queue",
      kpi_util: "Rack occupancy, last 10 sim-minutes",
      kpi_util_empty: "Occupancy history appears after the first 20 sim-seconds.",
      sec_map: "Yard Map",
      map_hint: "Click a dot to follow, ground to move",
      map_loading: "Map loads with the 3D engine.",
    },
    id: {
      loading_title: "Memuat Engine 3D Pelabuhan & Gudang",
      loading_wasm: "Memuat modul Rust WebAssembly dan membangun pelabuhan 3D, kapal kargo, truk bak, serta rak gudang.",
      loading_shaders: "Menyiapkan shader GPU. Kunjungan pertama bisa sampai satu-dua menit di grafis terintegrasi; kunjungan berikutnya hanya beberapa detik.",
      error_title: "WebGL2 Diperlukan",
      error_webgl: "Browser ini tidak dapat menjalankan WebGL2 untuk engine Rust 3D. Aktifkan akselerasi hardware atau buka di Chrome, Edge, atau Firefox.",
      retry_btn: "Muat Ulang Simulasi",
      error_load_title: "Simulasi Gagal Dimulai",
      error_load: "Engine 3D berhenti saat dimuat atau berjalan. Muat ulang untuk mencoba lagi; jika terus gagal, perbarui browser atau aktifkan akselerasi hardware.",
      status_running: "Berjalan",
      status_paused: "Dijeda",
      light_day: "Siang",
      light_sunset: "Sore",
      light_night: "Malam",
      btn_inspector: "Inspektur",
      drawer_title: "Telemetri Yard",
      sec_capacity: "Kapasitas Gudang",
      metric_on_truck: "Di Truk",
      metric_trucks_done: "Truk Selesai",
      metric_containers: "Kontainer",
      metric_ships_done: "Kapal Selesai",
      metric_trains_sent: "Kereta Jalan",
      metric_outbound: "Kirim Balik",
      btn_export_manifest: "CSV",
      sec_fleet: "Armada & Dermaga",
      hint_click_follow: "Klik untuk ikuti",
      unit_ship: "Kapal Kargo",
      unit_train: "Kereta Api Barang",
      unit_crane: "Crane STS 01",
      unit_crane2: "Crane STS 02",
      unit_rmg: "Crane Gantry Stasiun",
      unit_truck: "Truk Bak Pelabuhan",
      unit_fl1: "Forklift 01",
      unit_fl2: "Forklift 02",
      unit_reefer: "Truk Pendingin",
      unit_van: "Van Pengiriman Komponen",
      unit_tanker: "Truk Tangki Minyak",
      unit_shuttle: "Truk Inventory -> Stasiun",
      sec_zones: "Zona Bangunan",
      zone_rail: "Stasiun Kereta",
      zone_oil: "Terminal Minyak",
      zone_tower: "Menara Kontrol",
      zone_plant: "Pabrik & Silo",
      zone_cold: "Gudang Pendingin",
      zone_hq: "Kantor HQ",
      zone_fuel: "BBM & Panel Surya",
      sec_manifest: "Manifest Barang",
      flt_all: "Semua",
      flt_cnt: "Knt",
      flt_plt: "Plt",
      flt_oil: "Minyak",
      manifest_empty: "Daftar manifest akan terisi saat kapal, truk, dan kereta bertukar muatan.",
      pick_cargo_head: "Daftar Barang / Manifest Unit",
      sec_log: "Log Aktivitas Langsung",
      log_empty: "Menunggu aktivitas kendaraan pertama dari engine 3D.",
      btn_pause: "Jeda",
      btn_resume: "Lanjut",
      cam_overview: "Overview",
      cam_ship: "Dermaga & Kapal",
      cam_bay: "Loading Bay",
      cam_racks: "Rak Gudang",
      cam_forklift: "Forklift",
      cam_truck: "Truk Bak",
      btn_spawn_truck: "Kirim Truk",
      btn_clear_racks: "Kosongkan Rak",
      btn_reset: "Reset",
      confirm_reset: "Reset yard? Semua palet, manifest, dan statistik akan dihapus.",
      btn_export_csv: "Ekspor CSV",
      btn_focus_object: "Fokus Kamera",
      mode_inbound: "Bongkar",
      mode_outbound: "Muat Balik",
      help_title: "Kontrol 3D & Pintasan",
      help_orbit_k: "Tarik Klik Kiri",
      help_orbit_v: "Putar kamera 3D mengelilingi yard",
      help_pan_k: "Tarik Klik Kanan",
      help_pan_v: "Geser kamera melintasi pelabuhan & gudang",
      help_zoom_k: "Scroll Mouse",
      help_zoom_v: "Perbesar atau perkecil tampilan",
      help_space_v: "Jeda atau lanjutkan simulasi",
      help_cams_v: "Pindah sudut preset kamera secara cepat",
      help_drawer_v: "Buka atau lipat panel Telemetri Yard",
      help_touch_k: "Sentuh",
      help_touch_v: "Satu jari memutar, dua jari cubit untuk zoom dan geser, ketuk untuk memilih",
      sec_kpi: "Alur Kargo",
      kpi_in: "Masuk rak / jam sim",
      kpi_out: "Keluar / jam sim",
      kpi_dwell: "Rata-rata lama di rak",
      kpi_queue: "Antrean peron kereta",
      kpi_util: "Okupansi rak, 10 menit sim terakhir",
      kpi_util_empty: "Riwayat okupansi muncul setelah 20 detik sim pertama.",
      sec_map: "Peta Yard",
      map_hint: "Klik titik untuk mengikuti, area untuk pindah",
      map_loading: "Peta dimuat bersama engine 3D.",
    },
  };

  // Indonesian renderings of the engine's English log templates; unmatched lines stay as-is
  const LOG_ID = [
    [/^(\S+) picked (\S+) \(Pallet #(\d+)\) from flatbed truck$/, "$1 mengambil $2 (Palet #$3) dari truk bak"],
    [/^(\S+) stored (\S+) \(Pallet #(\d+)\) into (\S+)$/, "$1 menyimpan $2 (Palet #$3) ke rak $4"],
    [/^(\S+) landed (\S+) from (\S+) on the quay$/, "$1 menurunkan $2 dari $3 ke dermaga"],
    [/^(\S+) pulled (\S+) from warehouse racks -> (.+)$/, "$1 mengambil $2 dari rak gudang -> $3"],
    [/^(\S+) delivered (\S+) to (.+)$/, "$1 mengantar $2 ke $3"],
    [/^(\S+) loaded (\S+) from (.+) -> (.+)$/, "$1 memuat $2 dari $3 -> $4"],
    [/^Racks full: (\S+) dispatching stored pallet to free space$/, "Rak penuh: $1 mengeluarkan palet agar ada slot kosong"],
    [/^(\S+) dispatched Outbound shipment #(\d+) at BAY-01$/, "$1 mengirim muatan keluar #$2 di BAY-01"],
    [/^(\S+) pulled Pallet #(\d+) from (\S+) for Outbound$/, "$1 menarik Palet #$2 dari $3 untuk dikirim"],
    [/^RMG-01 loaded (\S+) onto (\S+) Flatcar #(\d+)$/, "RMG-01 memuat $1 ke gerbong datar #$3 $2"],
    [/^(\S+) docked at Berth 1 with container manifest$/, "$1 bersandar di Dermaga 1 membawa manifest kontainer"],
    [/^(\S+) transferred container #(\d+) from (\S+) to Quay$/, "$1 memindahkan kontainer #$2 dari $3 ke dermaga"],
    [/^TRK-(\d+) fully unloaded, closing flatbed gates$/, "TRK-$1 selesai dibongkar, menutup pintu bak"],
  ];

  function translateLog(text) {
    if (currentLang !== "id") return text;
    for (const [re, tpl] of LOG_ID) {
      if (re.test(text)) return text.replace(re, tpl);
    }
    return text;
  }

  // Optional status phrase translation when ID is active
  const STATUS_ID = {
    "Berthed / Unloading": "Bersandar / Bongkar",
    "Trolley -> Ship": "Troli -> Kapal",
    "Grabbing Container": "Mengambil Kontainer",
    "Hoisting Container": "Mengangkat Kontainer",
    "Trolley -> Quay Yard": "Troli -> Dermaga",
    "Placing on Quay": "Menaruh di Dermaga",
    "Returning to Ship": "Kembali ke Kapal",
    "Approaching BAY-01": "Menuju BAY-01",
    "Opening Flatbed": "Membuka Pintu Bak",
    "Unloading Cargo": "Bongkar Muatan",
    "Closing Flatbed": "Menutup Pintu Bak",
    "Departing Yard": "Keluar Yard",
    "Dispatching Next Truck": "Menyiapkan Truk Berikut",
    "Standby / Ready": "Siaga / Siap",
    "Approaching Truck": "Menuju Truk Bak",
    "Aligning Forks": "Menyelaraskan Garpu",
    "Picking Pallet": "Mengambil Palet",
    "Clearing Flatbed": "Mundur dari Bak",
    "Hauling to Aisle": "Menuju Lorong Rak",
    "Approaching Rack": "Menuju Slot Rak",
    "Raising Mast": "Menaikkan Tiang Garpu",
    "Placing on Rack": "Menaruh di Rak",
    "Clearing Rack": "Mundur dari Rak",
    "Outbound -> Aisle": "Outbound -> Lorong",
    "Outbound -> Rack": "Outbound -> Rak",
    "Raising to Pick": "Angkat Ambil Palet",
    "Pulling from Rack": "Tarik Palet dari Rak",
    "Dispatching Outbound": "Kirim ke Zona Outbound",
    "Returning Standby": "Kembali ke Siaga",
    "Heading to Cold Storage": "Menuju Gudang Pendingin",
    "Approaching Cold Storage": "Mendekati Gudang Pendingin",
    "Loading at Cold Storage": "Muat di Gudang Pendingin",
    "Delivering South Dispatch": "Antar ke Gudang Selatan",
    "Returning to Plant": "Kembali ke Pabrik",
    "Entering Assembly Plant": "Masuk Pabrik Perakitan",
    "Loading at Assembly Plant": "Muat di Pabrik Perakitan",
    "Hauling Parts -> Dispatch": "Antar Komponen -> Gudang Selatan",
    "Unloading at Dispatch": "Bongkar di Gudang Selatan",
    "Transit -> South Warehouse": "Menuju Gudang Selatan",
    "Docking South Dispatch": "Parkir di Gudang Selatan",
    "Heading to Fuel Depot": "Menuju Stasiun BBM",
    "Entering Fuel Station": "Masuk Area Pengisian BBM",
    "Refueling at Fuel Depot": "Isi Muatan di Depot BBM",
    "Transit -> Assembly Plant": "Menuju Pabrik Produksi",
    "Delivering to Factory": "Bongkar di Pabrik",
    "Hauling Container East": "Bawa Kontainer ke Timur",
    "Waiting for Warehouse Stock": "Menunggu Stok Gudang",
    "Approaching HQ / East Rd": "Melintas Jalan Timur / HQ",
    "Turning South Ring": "Belok Jalan Lingkar Selatan",
    "Customs Check at HQ": "Pemeriksaan Bea Cukai HQ",
    "Returning West Yard": "Kembali ke Yard Barat",
    "Staging West Gate": "Siaga di Gerbang Barat",
  };

  let currentLang = "en";
  let isPaused = false;
  let lastTriggerEl = null;
  let latestLogs = [];
  let latestManifest = [];
  let manifestFilter = "all";
  let latestSelection = null;

  const $ = (id) => document.getElementById(id);

  // Telemetry lands every 120ms; only touch the DOM when a value actually changed so
  // hover, focus, text selection, and screen readers are not reset on every tick.
  function setText(id, value) {
    const el = $(id);
    if (el && el.textContent !== value) el.textContent = value;
  }
  const renderKeys = {};
  function changed(slot, data) {
    const key = JSON.stringify(data);
    if (renderKeys[slot] === key) return false;
    renderKeys[slot] = key;
    return true;
  }

  function translateStatus(text) {
    if (currentLang === "id" && STATUS_ID[text]) {
      return STATUS_ID[text];
    }
    return text;
  }

  function applyLanguage(lang) {
    currentLang = lang;
    document.documentElement.lang = lang;
    const dict = I18N[lang];
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (dict[key]) {
        el.textContent = dict[key];
      }
    });
    updatePlayPauseVisual();
    document.querySelectorAll("[data-lang]").forEach((btn) => {
      const active = btn.getAttribute("data-lang") === lang;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-pressed", String(active));
    });
  }

  function getWasm() {
    return window.wasmBindings || null;
  }

  function checkWebGL2Support() {
    try {
      const testCanvas = document.createElement("canvas");
      const gl = testCanvas.getContext("webgl2");
      return Boolean(gl);
    } catch (_) {
      return false;
    }
  }

  function updatePlayPauseVisual() {
    const dict = I18N[currentLang];
    const btn = $("btn-play-pause");
    const label = $("label-play-pause");
    const pill = $("sim-status-pill");
    const pillLabel = $("sim-status-label");
    const iconPause = $("icon-pause");
    const iconPlay = $("icon-play");

    btn.setAttribute("aria-pressed", String(isPaused));
    label.textContent = isPaused ? dict.btn_resume : dict.btn_pause;
    iconPause.hidden = isPaused;
    iconPlay.hidden = !isPaused;

    pill.classList.toggle("status-paused", isPaused);
    pill.classList.toggle("status-running", !isPaused);
    pillLabel.textContent = isPaused ? dict.status_paused : dict.status_running;
  }

  function togglePause() {
    isPaused = !isPaused;
    updatePlayPauseVisual();
    const wasm = getWasm();
    if (wasm && typeof wasm.sim_set_paused === "function") {
      wasm.sim_set_paused(isPaused);
    }
  }

  function setActiveCamera(preset) {
    document.querySelectorAll("[data-cam]").forEach((b) => {
      const active = b.getAttribute("data-cam") === preset;
      b.classList.toggle("is-active", active);
      b.setAttribute("aria-pressed", String(active));
    });
    document.querySelectorAll("[data-follow]").forEach((b) => {
      b.classList.remove("is-active");
      b.setAttribute("aria-pressed", "false");
    });
    const wasm = getWasm();
    if (wasm && typeof wasm.sim_set_camera === "function") {
      wasm.sim_set_camera(preset);
    }
  }

  function setDrawerOpen(open) {
    const drawer = $("ops-drawer");
    const toggle = $("btn-toggle-drawer");
    drawer.classList.toggle("is-collapsed", !open);
    toggle.setAttribute("aria-expanded", String(open));
  }

  function openHelpModal() {
    lastTriggerEl = document.activeElement;
    const modal = $("help-modal");
    modal.hidden = false;
    $("btn-close-help").focus();
  }

  function closeHelpModal() {
    const modal = $("help-modal");
    if (!modal.hidden) {
      modal.hidden = true;
      if (lastTriggerEl && typeof lastTriggerEl.focus === "function") {
        lastTriggerEl.focus();
      }
    }
  }

  function formatClock(totalSeconds) {
    const mins = Math.floor(totalSeconds / 60);
    const secs = totalSeconds % 60;
    return `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
  }

  // Buttons flip optimistically on click; the snapshot is the truth (a click made while the
  // engine was still loading never reached it, and dragging the camera leaves its preset).
  function setPressed(attr, isActive) {
    document.querySelectorAll(`[${attr}]`).forEach((b) => {
      const active = isActive(b.getAttribute(attr));
      b.classList.toggle("is-active", active);
      b.setAttribute("aria-pressed", String(active));
    });
  }
  function syncControls(snap) {
    const state = [snap.paused, snap.speed, snap.lighting, snap.operation_mode, snap.camera_preset, snap.follow_target];
    if (!changed("controls", state)) return;
    if (isPaused !== Boolean(snap.paused)) {
      isPaused = Boolean(snap.paused);
      updatePlayPauseVisual();
    }
    setPressed("data-speed", (v) => parseFloat(v) === snap.speed);
    setPressed("data-lighting", (v) => v === snap.lighting);
    setPressed("data-opmode", (v) => v === snap.operation_mode);
    setPressed("data-cam", (v) => v === snap.camera_preset);
    setPressed("data-follow", (v) => v === snap.follow_target);
  }

  // Shows the error card in place of the loading screen (or over a crashed sim)
  function showFatal(titleKey, detailKey) {
    $("loading-overlay").hidden = true;
    const title = $("error-overlay").querySelector(".state-title");
    title.setAttribute("data-i18n", titleKey);
    title.textContent = I18N[currentLang][titleKey];
    $("error-detail").setAttribute("data-i18n", detailKey);
    $("error-detail").textContent = I18N[currentLang][detailKey];
    $("error-overlay").hidden = false;
  }

  function renderTelemetry(snap) {
    syncControls(snap);
    setText("sim-clock", formatClock(snap.sim_seconds || 0));
    const occ = snap.racks_occupied || 0;
    const cap = snap.racks_capacity || 24;
    setText("rack-ratio", `${occ} / ${cap}`);
    const pct = Math.min(100, Math.round((occ / Math.max(1, cap)) * 100));
    $("rack-progress-fill").style.width = `${pct}%`;
    const bar = $("rack-progress-bar");
    bar.setAttribute("aria-valuemax", String(cap));
    bar.setAttribute("aria-valuenow", String(occ));

    setText("metric-on-truck", String(snap.pallets_on_truck ?? 0));
    setText("metric-trucks-done", String(snap.trucks_completed ?? 0));
    setText("metric-containers", String(snap.containers_moved ?? 0));
    setText("metric-ships-done", String(snap.ships_completed ?? 0));
    setText("metric-trains-sent", String(snap.trains_dispatched ?? 0));
    setText("metric-outbound", String(snap.outbound_dispatched ?? 0));

    setText("code-ship", snap.ship_label || "SHIP-01");
    setText("status-ship", translateStatus(snap.ship_status || ""));
    setText("code-train", snap.train_label || "TRAIN-01");
    setText("status-train", translateStatus(snap.train_status || ""));
    setText("status-crane", translateStatus(snap.crane_status || ""));
    setText("status-crane2", translateStatus(snap.crane2_status || ""));
    setText("status-rmg", translateStatus(snap.rmg_status || ""));
    setText("code-truck", snap.truck_label || "TRK-01");
    setText("status-truck", translateStatus(snap.truck_status || ""));
    setText("status-fl1", translateStatus(snap.fl1_status || ""));
    setText("status-fl2", translateStatus(snap.fl2_status || ""));
    setText("status-reefer", translateStatus(snap.reefer_status || ""));
    setText("status-tanker", translateStatus(snap.tanker_status || ""));
    setText("status-shuttle", translateStatus(snap.shuttle_status || ""));
    setText("status-van", translateStatus(snap.van_status || ""));

    latestManifest = snap.manifest_items || [];
    renderManifestLedger();
    renderKpi(snap.kpi);
    latestUnits = snap.units || [];
    renderMinimap();

    const logs = snap.logs || [];
    latestLogs = logs;
    const emptyEl = $("log-empty");
    const listEl = $("log-list");
    if (!changed("logs", [currentLang, logs.slice(0, 12)])) {
      // unchanged
    } else if (logs.length === 0) {
      emptyEl.hidden = false;
      listEl.hidden = true;
    } else {
      emptyEl.hidden = true;
      listEl.hidden = false;
      listEl.innerHTML = "";
      for (const entry of logs.slice(0, 12)) {
        const li = document.createElement("li");
        li.className = "log-entry";
        const t = document.createElement("span");
        t.className = "log-time";
        t.textContent = entry.time;
        const m = document.createElement("span");
        m.className = "log-msg";
        m.textContent = translateLog(entry.message);
        li.append(t, m);
        listEl.appendChild(li);
      }
    }

    // Update 3D Click-Picked Object Floating Info Card
    latestSelection = snap.selected_object || null;
    renderSelectionCard();
  }

  function formatDwell(secs) {
    if (!secs) return "-";
    const m = Math.floor(secs / 60);
    const s = Math.round(secs % 60);
    return m > 0 ? `${m}m ${String(s).padStart(2, "0")}s` : `${s}s`;
  }

  function renderKpi(kpi) {
    if (!kpi) return;
    setText("kpi-in", kpi.inbound_per_hour.toFixed(0));
    setText("kpi-out", kpi.outbound_per_hour.toFixed(0));
    setText("kpi-dwell", formatDwell(kpi.avg_dwell_secs));
    setText("kpi-queue", String(kpi.rail_platform_queue));

    const hist = kpi.util_history || [];
    if (!changed("util", [currentLang, hist])) return;
    const empty = $("kpi-util-empty");
    const svg = $("kpi-util-svg");
    if (hist.length < 2) {
      empty.hidden = false;
      svg.hidden = true;
      setText("kpi-util-now", "");
      return;
    }
    empty.hidden = true;
    svg.hidden = false;
    const w = 240;
    const h = 40;
    const step = w / (hist.length - 1);
    const pts = hist.map((v, i) => `${(i * step).toFixed(1)},${(h - (v / 100) * h).toFixed(1)}`);
    $("kpi-util-line").setAttribute("points", pts.join(" "));
    $("kpi-util-area").setAttribute("points", `0,${h} ${pts.join(" ")} ${w},${h}`);
    const last = hist[hist.length - 1];
    svg.setAttribute("aria-label", `${I18N[currentLang].kpi_util}: ${last}%`);
    setText("kpi-util-now", `${last}%`);
  }

  // ---- Minimap: top-down yard with live unit dots; bounds mirror the camera pan clamp
  const MAP_BOUNDS = { minX: -125, maxX: 125, minZ: -65, maxZ: 110 };
  let latestUnits = [];
  let mapLayout = null;
  let followId = null;

  function mapToWorld(px, py, w, h) {
    return {
      x: MAP_BOUNDS.minX + (px / w) * (MAP_BOUNDS.maxX - MAP_BOUNDS.minX),
      z: MAP_BOUNDS.minZ + (py / h) * (MAP_BOUNDS.maxZ - MAP_BOUNDS.minZ),
    };
  }

  function worldToMap(x, z, w, h) {
    return {
      x: ((x - MAP_BOUNDS.minX) / (MAP_BOUNDS.maxX - MAP_BOUNDS.minX)) * w,
      y: ((z - MAP_BOUNDS.minZ) / (MAP_BOUNDS.maxZ - MAP_BOUNDS.minZ)) * h,
    };
  }

  function ensureLayout() {
    if (mapLayout) return true;
    const wasm = getWasm();
    if (!wasm || typeof wasm.sim_layout_json !== "function") return false;
    try {
      mapLayout = JSON.parse(wasm.sim_layout_json());
    } catch (_) {
      mapLayout = [];
    }
    $("map-loading").hidden = true;
    $("minimap").hidden = false;
    return true;
  }

  function renderMinimap() {
    if (!ensureLayout()) return;
    const canvas = $("minimap");
    const dpr = window.devicePixelRatio || 1;
    const w = canvas.clientWidth;
    const h = canvas.clientHeight;
    if (!w || !h) return; // drawer collapsed
    if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
    }
    const ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const css = getComputedStyle(document.documentElement);
    const col = (name) => css.getPropertyValue(name).trim();

    ctx.fillStyle = col("--bg-subtle");
    ctx.fillRect(0, 0, w, h);
    // Harbour water north of the quay wall
    const quay = worldToMap(0, -10, w, h).y;
    ctx.fillStyle = col("--accent-blue-soft");
    ctx.fillRect(0, 0, w, quay);

    ctx.strokeStyle = col("--border-strong");
    ctx.fillStyle = col("--border-color");
    ctx.lineWidth = 1;
    for (const b of mapLayout) {
      const a = worldToMap(b.x - b.half_x, b.z - b.half_z, w, h);
      const c = worldToMap(b.x + b.half_x, b.z + b.half_z, w, h);
      ctx.fillRect(a.x, a.y, c.x - a.x, c.y - a.y);
      ctx.strokeRect(a.x + 0.5, a.y + 0.5, c.x - a.x - 1, c.y - a.y - 1);
    }

    for (const u of latestUnits) {
      const p = worldToMap(u.x, u.z, w, h);
      const isFollow = u.id === followId;
      ctx.beginPath();
      ctx.arc(p.x, p.y, isFollow ? 4.5 : 3, 0, Math.PI * 2);
      ctx.fillStyle = col("--accent-blue");
      ctx.fill();
      if (isFollow) {
        ctx.lineWidth = 2;
        ctx.strokeStyle = col("--text-primary");
        ctx.stroke();
      }
    }
  }

  function onMinimapClick(ev) {
    const canvas = $("minimap");
    const rect = canvas.getBoundingClientRect();
    const px = ev.clientX - rect.left;
    const py = ev.clientY - rect.top;
    const wasm = getWasm();
    if (!wasm) return;
    // Nearest unit within 9px wins; otherwise move the camera to that ground point
    let best = null;
    let bestD = 9;
    for (const u of latestUnits) {
      const p = worldToMap(u.x, u.z, rect.width, rect.height);
      const d = Math.hypot(p.x - px, p.y - py);
      if (d < bestD) {
        bestD = d;
        best = u;
      }
    }
    // The camera leaves its preset either way, so no preset button should stay lit
    document.querySelectorAll("[data-cam]").forEach((b) => {
      b.classList.remove("is-active");
      b.setAttribute("aria-pressed", "false");
    });
    if (best && typeof wasm.sim_follow_vehicle === "function") {
      followId = best.id;
      wasm.sim_follow_vehicle(best.id);
    } else if (typeof wasm.sim_focus_point === "function") {
      followId = null;
      const pt = mapToWorld(px, py, rect.width, rect.height);
      wasm.sim_focus_point(pt.x, pt.z);
    }
    renderMinimap();
  }

  function buildManifestRow(item) {
    const li = document.createElement("li");
    li.className = "manifest-row";
    const top = document.createElement("div");
    top.className = "manifest-row-top";
    const codeSpan = document.createElement("strong");
    codeSpan.className = "mono-value";
    codeSpan.style.fontSize = "0.74rem";
    codeSpan.textContent = `${item.code} - ${item.cargo_name}`;
    const timeSpan = document.createElement("span");
    timeSpan.className = "log-time";
    timeSpan.textContent = item.updated_time;
    top.append(codeSpan, timeSpan);

    const sub = document.createElement("div");
    sub.className = "manifest-row-sub";
    sub.textContent = `${item.weight_kg} kg | ${item.current_holder} | ${item.status}`;
    li.append(top, sub);
    return li;
  }

  function renderManifestLedger() {
    const emptyEl = $("manifest-empty");
    const listEl = $("manifest-list");
    const filtered = latestManifest.filter((it) => {
      if (manifestFilter === "all") return true;
      if (manifestFilter === "oil") {
        return it.category === "oil_drum" || it.category === "liquid_bulk";
      }
      return it.category === manifestFilter;
    });
    if (filtered.length === 0) {
      emptyEl.hidden = false;
      listEl.hidden = true;
      return;
    }
    emptyEl.hidden = true;
    listEl.hidden = false;
    if (!changed("manifest", filtered.slice(0, 10))) return;
    listEl.innerHTML = "";
    for (const item of filtered.slice(0, 10)) {
      listEl.appendChild(buildManifestRow(item));
    }
  }

  function renderSelectionCard() {
    const card = $("pick-card");
    if (!latestSelection) {
      card.hidden = true;
      return;
    }
    card.hidden = false;
    $("pick-code").textContent = latestSelection.id;
    $("pick-title").textContent =
      currentLang === "id" ? latestSelection.name_id : latestSelection.name_en;
    $("pick-desc").textContent =
      currentLang === "id" ? latestSelection.desc_id : latestSelection.desc_en;

    const physWrap = $("pick-physics");
    if (typeof latestSelection.speed_kmh === "number") {
      physWrap.hidden = false;
      $("pick-speed").textContent = `${latestSelection.speed_kmh.toFixed(1)} km/h`;
      $("pick-phys-state").textContent = latestSelection.physics_state || "Active";
    } else {
      physWrap.hidden = true;
    }

    const cargoWrap = $("pick-cargo-wrap");
    const cargoList = $("pick-cargo-list");
    const items = latestSelection.cargo_items || [];
    if (items.length > 0) {
      cargoWrap.hidden = false;
      if (!changed("pickCargo", items)) return;
      cargoList.innerHTML = "";
      for (const item of items) {
        cargoList.appendChild(buildManifestRow(item));
      }
    } else {
      cargoWrap.hidden = true;
    }
  }

  function exportManifestCsv() {
    const rows = [
      "Code,CargoName,Category,WeightKg,Origin,Destination,Holder,Arrived,Updated,Status",
    ];
    for (const it of latestManifest) {
      const esc = (s) => `"${String(s || "").replace(/"/g, '""')}"`;
      rows.push(
        [
          esc(it.code),
          esc(it.cargo_name),
          esc(it.category),
          it.weight_kg || 0,
          esc(it.origin),
          esc(it.destination),
          esc(it.current_holder),
          esc(it.arrived_time),
          esc(it.updated_time),
          esc(it.status),
        ].join(",")
      );
    }
    const blob = new Blob([rows.join("\n")], { type: "text/csv;charset=utf-8;" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "portyard-3d-manifest.csv";
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
  }

  function exportLogsCsv() {
    const rows = ["Time,Event"];
    for (const entry of latestLogs) {
      const safeMsg = String(entry.message || "").replace(/"/g, '""');
      rows.push(`"${entry.time}","${safeMsg}"`);
    }
    const blob = new Blob([rows.join("\n")], { type: "text/csv;charset=utf-8;" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "portyard-3d-log.csv";
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
  }

  function init() {
    if (!checkWebGL2Support()) {
      showFatal("error_title", "error_webgl");
    }

    // A failed wasm fetch/instantiate rejects Trunk's loader, and a Rust panic (panic=abort)
    // traps as WebAssembly.RuntimeError; without this the loading screen would spin forever.
    // winit throws a deliberate "Using exceptions for control flow" error to start its loop.
    let engineStarted = false;
    const onEngineError = (err) => {
      const msg = String((err && err.message) || err || "");
      if (msg.includes("Using exceptions for control flow")) return;
      const wasmTrap =
        err instanceof WebAssembly.RuntimeError ||
        err instanceof WebAssembly.CompileError ||
        err instanceof WebAssembly.LinkError ||
        /unreachable|wasm/i.test(msg);
      if (wasmTrap || !engineStarted) {
        showFatal("error_load_title", "error_load");
      }
    };
    window.addEventListener("error", (ev) => onEngineError(ev.error || ev.message));
    window.addEventListener("unhandledrejection", (ev) => onEngineError(ev.reason));

    // Default collapsed inspector on narrow mobile viewports so 3D canvas has room
    if (window.innerWidth <= 900) {
      setDrawerOpen(false);
    }

    $("btn-retry").addEventListener("click", () => window.location.reload());

    // Language switch
    document.querySelectorAll("[data-lang]").forEach((btn) => {
      btn.addEventListener("click", () => applyLanguage(btn.getAttribute("data-lang")));
    });

    // Lighting switch
    document.querySelectorAll("[data-lighting]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const mode = btn.getAttribute("data-lighting");
        document.querySelectorAll("[data-lighting]").forEach((b) => {
          const active = b === btn;
          b.classList.toggle("is-active", active);
          b.setAttribute("aria-pressed", String(active));
        });
        const wasm = getWasm();
        if (wasm && typeof wasm.sim_set_lighting === "function") {
          wasm.sim_set_lighting(mode);
        }
      });
    });

    // Playback & Speed
    $("btn-play-pause").addEventListener("click", togglePause);

    document.querySelectorAll("[data-speed]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const val = parseFloat(btn.getAttribute("data-speed"));
        document.querySelectorAll("[data-speed]").forEach((b) => {
          const active = b === btn;
          b.classList.toggle("is-active", active);
          b.setAttribute("aria-pressed", String(active));
        });
        const wasm = getWasm();
        if (wasm && typeof wasm.sim_set_speed === "function") {
          wasm.sim_set_speed(val);
        }
      });
    });

    // Camera Presets
    document.querySelectorAll("[data-cam]").forEach((btn) => {
      btn.addEventListener("click", () => setActiveCamera(btn.getAttribute("data-cam")));
    });

    // Fleet item click -> follow vehicle & sync active highlight
    document.querySelectorAll("[data-follow]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const id = btn.getAttribute("data-follow");
        document.querySelectorAll("[data-follow]").forEach((b) => {
          const active = b === btn;
          b.classList.toggle("is-active", active);
          b.setAttribute("aria-pressed", String(active));
        });
        document.querySelectorAll("[data-cam]").forEach((b) => {
          b.classList.remove("is-active");
          b.setAttribute("aria-pressed", "false");
        });
        const wasm = getWasm();
        if (wasm && typeof wasm.sim_follow_vehicle === "function") {
          wasm.sim_follow_vehicle(id);
        }
      });
    });

    // Operation Mode Switch (Inbound vs Outbound)
    document.querySelectorAll("[data-opmode]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const mode = btn.getAttribute("data-opmode");
        document.querySelectorAll("[data-opmode]").forEach((b) => {
          const active = b === btn;
          b.classList.toggle("is-active", active);
          b.setAttribute("aria-pressed", String(active));
        });
        const wasm = getWasm();
        if (wasm && typeof wasm.sim_set_operation_mode === "function") {
          wasm.sim_set_operation_mode(mode);
        }
      });
    });

    // Export CSV Log & Manifest CSV
    $("btn-export-csv").addEventListener("click", exportLogsCsv);
    $("minimap").addEventListener("click", onMinimapClick);
    window.addEventListener("resize", renderMinimap);
    $("btn-export-manifest").addEventListener("click", exportManifestCsv);

    // Manifest Category Filter Chips
    document.querySelectorAll("[data-mfilter]").forEach((b) => {
      b.setAttribute("aria-pressed", String(b.classList.contains("is-active")));
    });
    document.querySelectorAll("[data-mfilter]").forEach((btn) => {
      btn.addEventListener("click", () => {
        manifestFilter = btn.getAttribute("data-mfilter");
        document.querySelectorAll("[data-mfilter]").forEach((b) => {
          b.classList.toggle("is-active", b === btn);
          b.setAttribute("aria-pressed", String(b === btn));
        });
        renderManifestLedger();
      });
    });

    // 3D Picked Object Card buttons
    $("btn-close-pick").addEventListener("click", () => {
      latestSelection = null;
      renderSelectionCard();
      const wasm = getWasm();
      if (wasm && typeof wasm.sim_clear_selection === "function") {
        wasm.sim_clear_selection();
      }
    });
    $("btn-focus-pick").addEventListener("click", () => {
      if (!latestSelection) return;
      const wasm = getWasm();
      if (latestSelection.follow_id && wasm && typeof wasm.sim_follow_vehicle === "function") {
        wasm.sim_follow_vehicle(latestSelection.follow_id);
      } else if (latestSelection.camera_preset) {
        setActiveCamera(latestSelection.camera_preset);
      }
    });

    // Yard Actions
    $("btn-spawn-truck").addEventListener("click", () => {
      const wasm = getWasm();
      if (wasm && typeof wasm.sim_spawn_truck === "function") {
        wasm.sim_spawn_truck();
      }
    });

    $("btn-clear-racks").addEventListener("click", () => {
      const wasm = getWasm();
      if (wasm && typeof wasm.sim_clear_racks === "function") {
        wasm.sim_clear_racks();
      }
    });

    $("btn-reset-yard").addEventListener("click", () => {
      if (!window.confirm(I18N[currentLang].confirm_reset)) return;
      const wasm = getWasm();
      if (wasm && typeof wasm.sim_reset_yard === "function") {
        wasm.sim_reset_yard();
      }
    });

    // Drawer & Modal toggles
    $("btn-toggle-drawer").addEventListener("click", () => {
      const isOpen = $("btn-toggle-drawer").getAttribute("aria-expanded") === "true";
      setDrawerOpen(!isOpen);
    });
    $("btn-close-drawer").addEventListener("click", () => setDrawerOpen(false));
    $("btn-help").addEventListener("click", openHelpModal);
    $("btn-close-help").addEventListener("click", closeHelpModal);
    $("help-modal").addEventListener("click", (ev) => {
      if (ev.target === $("help-modal")) {
        closeHelpModal();
      }
    });

    // Keyboard shortcuts (R-32)
    window.addEventListener("keydown", (ev) => {
      const modal = $("help-modal");
      if (ev.key === "Tab" && !modal.hidden) {
        const items = [...modal.querySelectorAll("button, [href], [tabindex]:not([tabindex='-1'])")];
        const first = items[0];
        const last = items[items.length - 1];
        if (!modal.contains(document.activeElement)) {
          ev.preventDefault();
          first.focus();
        } else if (ev.shiftKey && document.activeElement === first) {
          ev.preventDefault();
          last.focus();
        } else if (!ev.shiftKey && document.activeElement === last) {
          ev.preventDefault();
          first.focus();
        }
        return;
      }
      if (ev.key === "Escape") {
        closeHelpModal();
        if (window.innerWidth <= 900) {
          setDrawerOpen(false);
        }
        return;
      }
      if (ev.target && (ev.target.tagName === "INPUT" || ev.target.tagName === "TEXTAREA")) {
        return;
      }
      if (ev.code === "Space" && ev.target.tagName !== "BUTTON") {
        ev.preventDefault();
        togglePause();
      } else if (ev.key === "i" || ev.key === "I") {
        const isOpen = $("btn-toggle-drawer").getAttribute("aria-expanded") === "true";
        setDrawerOpen(!isOpen);
      } else if (ev.key === "?") {
        openHelpModal();
      } else if (ev.key >= "1" && ev.key <= "6") {
        const presets = [
          "overview",
          "port_ship",
          "loading_bay",
          "warehouse_racks",
          "follow_forklift",
          "follow_truck",
        ];
        setActiveCamera(presets[Number(ev.key) - 1]);
      }
    });

    // The engine reports ready before the GPU has compiled its shaders, which freezes the page
    // for many seconds per shader on a cold cache. Keep the overlay up until frames keep coming;
    // the 1.5 s gap still passes a throttled background tab (1 fps) but not a compile stall.
    let engineReady = false;
    let smoothFrames = 0;
    let lastFrameAt = 0;
    const watchFrames = (now) => {
      smoothFrames = lastFrameAt && now - lastFrameAt < 1500 ? smoothFrames + 1 : 0;
      lastFrameAt = now;
      if (engineReady && smoothFrames >= 8) {
        $("loading-overlay").hidden = true;
        return;
      }
      requestAnimationFrame(watchFrames);
    };
    requestAnimationFrame(watchFrames);

    // Poll Rust telemetry bridge node cleanly (120ms)
    let lastJson = "";
    const bridge = $("sim-bridge");
    window.setInterval(() => {
      if (!engineReady && bridge.getAttribute("data-ready") === "true") {
        engineReady = true;
        engineStarted = true;
        $("loading-detail").setAttribute("data-i18n", "loading_shaders");
        $("loading-detail").textContent = I18N[currentLang].loading_shaders;
      }
      const raw = bridge.getAttribute("data-telemetry");
      if (raw && raw !== lastJson) {
        lastJson = raw;
        try {
          renderTelemetry(JSON.parse(raw));
        } catch (_) {
          // Ignore partial reads
        }
      }
    }, 120);

    applyLanguage("en");
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
