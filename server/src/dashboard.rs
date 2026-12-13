pub const ADMIN_DASHBOARD_HTML: &str = r####"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>HyprPilot Analytics Console</title>
  <style>
    :root {
      --bg: #0b0f17;
      --bg-elev: #111827;
      --surface: #151e2e;
      --surface-2: #1c273b;
      --border: #28354f;
      --text: #f1f5f9;
      --muted: #94a3b8;
      --dim: #64748b;
      --indigo: #6366f1;
      --sky: #38bdf8;
      --emerald: #34d399;
      --amber: #fbbf24;
      --rose: #fb7185;
      --violet: #a78bfa;
      --brand: #e27857;
    }
    * { box-sizing: border-box; }
    html, body { height: 100%; }
    body {
      margin: 0;
      font-family: Inter, ui-sans-serif, system-ui, -apple-system, Segoe UI, sans-serif;
      background: radial-gradient(circle at 15% 0%, #162038 0%, var(--bg) 52%);
      color: var(--text);
      -webkit-font-smoothing: antialiased;
    }
    .hidden { display: none !important; }
    button, input, select {
      font-family: inherit;
      font-size: 13px;
      color: var(--text);
      background: var(--surface-2);
      border: 1px solid var(--border);
      border-radius: 8px;
      padding: 8px 12px;
      outline: none;
      transition: border-color .15s, background .15s;
    }
    button:hover, select:hover, input:focus { border-color: var(--sky); }
    button { cursor: pointer; font-weight: 500; }
    button.primary {
      background: linear-gradient(135deg, var(--indigo), #4f46e5);
      border: none;
      color: #fff;
      font-weight: 600;
    }
    button.primary:hover { filter: brightness(1.08); }
    button.ghost { background: transparent; }

    /* Login Gate */
    .login-shell {
      min-height: 100vh;
      display: grid;
      place-items: center;
      padding: 24px;
    }
    .login-card {
      width: 100%;
      max-width: 400px;
      background: var(--bg-elev);
      border: 1px solid var(--border);
      border-radius: 16px;
      padding: 28px;
      box-shadow: 0 24px 64px rgba(0,0,0,0.5);
    }
    .logo-row {
      display: flex; align-items: center; gap: 10px; margin-bottom: 18px;
    }
    .logo-badge {
      width: 34px; height: 34px; border-radius: 10px;
      background: linear-gradient(135deg, var(--indigo), var(--sky));
      display: grid; place-items: center; font-weight: 800; color: #fff; font-size: 16px;
    }
    .login-card h1 { margin: 0; font-size: 19px; font-weight: 700; }
    .login-card p.sub { margin: 4px 0 20px; font-size: 13px; color: var(--muted); }
    .field { margin-bottom: 14px; }
    .field label { display: block; font-size: 12px; color: var(--muted); margin-bottom: 6px; font-weight: 500; }
    .field input { width: 100%; padding: 10px 12px; background: var(--surface); }
    .login-err {
      background: rgba(251, 113, 133, 0.12);
      border: 1px solid rgba(251, 113, 133, 0.45);
      color: #fda4af;
      border-radius: 8px;
      padding: 9px 12px;
      font-size: 12.5px;
      margin-bottom: 14px;
    }

    /* Main App Layout */
    .app-shell {
      display: grid;
      grid-template-columns: 236px 1fr;
      min-height: 100vh;
    }
    .sidebar {
      background: rgba(17, 24, 39, 0.88);
      border-right: 1px solid var(--border);
      padding: 20px 14px;
      display: flex;
      flex-direction: column;
      justify-content: space-between;
    }
    .nav-btn {
      width: 100%;
      text-align: left;
      background: transparent;
      border: 1px solid transparent;
      color: var(--muted);
      padding: 10px 12px;
      border-radius: 10px;
      margin-bottom: 4px;
      display: flex;
      align-items: center;
      justify-content: space-between;
      font-size: 13px;
    }
    .nav-btn:hover { background: var(--surface); color: var(--text); border-color: transparent; }
    .nav-btn.active {
      background: rgba(99, 102, 241, 0.16);
      border-color: rgba(99, 102, 241, 0.4);
      color: #fff;
      font-weight: 600;
    }
    .pill-mini {
      font-size: 11px; padding: 2px 7px; border-radius: 999px;
      background: var(--surface-2); color: var(--sky);
    }
    .health-box {
      background: var(--surface);
      border: 1px solid var(--border);
      border-radius: 10px;
      padding: 12px;
      font-size: 12px;
      color: var(--muted);
    }
    .dot {
      display: inline-block; width: 8px; height: 8px; border-radius: 50%;
      background: var(--emerald); margin-right: 6px;
      box-shadow: 0 0 8px var(--emerald);
    }
    .main {
      padding: 20px 26px 40px;
      max-width: 1420px;
      width: 100%;
    }
    .topbar {
      display: flex; flex-wrap: wrap; gap: 12px;
      align-items: center; justify-content: space-between;
      margin-bottom: 20px;
      padding-bottom: 14px;
      border-bottom: 1px solid var(--border);
    }
    .topbar-left h2 { margin: 0; font-size: 19px; font-weight: 700; }
    .topbar-left span { font-size: 12px; color: var(--muted); }
    .controls { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
    .user-pill {
      padding: 6px 11px; border-radius: 999px;
      background: var(--surface); border: 1px solid var(--border);
      font-size: 12px; color: var(--sky); font-weight: 600;
    }

    /* KPI Grid */
    .kpi-grid {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(195px, 1fr));
      gap: 12px;
      margin-bottom: 18px;
    }
    .kpi {
      background: var(--surface);
      border: 1px solid var(--border);
      border-radius: 12px;
      padding: 15px 16px;
    }
    .kpi-head {
      display: flex; justify-content: space-between; align-items: center;
      font-size: 11.5px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.05em;
    }
    .kpi-val {
      font-size: 26px; font-weight: 700; margin: 7px 0 4px;
      letter-spacing: -0.02em; color: #fff;
    }
    .kpi-sub { font-size: 12px; color: var(--muted); }
    .badge-ok { color: var(--emerald); font-weight: 600; }
    .badge-warn { color: var(--amber); font-weight: 600; }
    .badge-bad { color: var(--rose); font-weight: 600; }

    /* Cards & Charts */
    .grid-2 { display: grid; grid-template-columns: repeat(auto-fit, minmax(380px, 1fr)); gap: 16px; margin-bottom: 16px; }
    .grid-3 { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 16px; margin-bottom: 16px; }
    .card {
      background: var(--surface);
      border: 1px solid var(--border);
      border-radius: 12px;
      padding: 18px;
      margin-bottom: 16px;
    }
    .card-hdr {
      display: flex; justify-content: space-between; align-items: center;
      margin-bottom: 14px;
    }
    .card h3 { margin: 0; font-size: 14px; font-weight: 600; color: var(--text); }
    .card-note { font-size: 12px; color: var(--dim); }

    /* Progress Bars */
    .bar-row { margin-bottom: 10px; }
    .bar-meta {
      display: flex; justify-content: space-between; gap: 10px;
      font-size: 12.5px; margin-bottom: 4px;
    }
    .bar-lbl { color: var(--text); font-weight: 500; overflow-wrap: anywhere; }
    .bar-num { color: var(--muted); white-space: nowrap; font-variant-numeric: tabular-nums; }
    .bar-track { height: 8px; border-radius: 999px; background: #0c1220; overflow: hidden; }
    .bar-fill { height: 100%; border-radius: 999px; transition: width .25s ease; }

    /* Donut Layout */
    .donut-wrap { display: flex; flex-wrap: wrap; gap: 18px; align-items: center; }
    .legend { flex: 1; min-width: 190px; }
    .leg-item {
      display: flex; justify-content: space-between; align-items: center;
      font-size: 12.5px; padding: 5px 0; border-bottom: 1px solid rgba(40,53,79,0.5);
    }
    .leg-dot { display: inline-block; width: 10px; height: 10px; border-radius: 3px; margin-right: 8px; }

    /* Tables */
    table { width: 100%; border-collapse: collapse; font-size: 12.5px; }
    th, td { text-align: left; padding: 9px 10px; border-bottom: 1px solid var(--border); }
    th { color: var(--muted); font-weight: 600; font-size: 11.5px; text-transform: uppercase; letter-spacing: 0.04em; }
    tr:hover td { background: rgba(56, 189, 248, 0.04); }
    a.issue-link { color: var(--sky); text-decoration: none; font-weight: 500; }
    a.issue-link:hover { text-decoration: underline; }
    .tag {
      display: inline-block; padding: 2px 8px; border-radius: 999px; font-size: 11px; font-weight: 600;
    }
    .tag-open { background: rgba(251, 191, 36, 0.16); color: var(--amber); }
    .tag-fixed { background: rgba(52, 211, 153, 0.16); color: var(--emerald); }
    .tag-closed { background: rgba(148, 163, 184, 0.16); color: var(--muted); }

    /* SVG Chart tooltip */
    .chart-box { position: relative; width: 100%; overflow-x: auto; }
    .chart-tip {
      position: absolute; pointer-events: none;
      background: #0b0f17; border: 1px solid var(--sky);
      border-radius: 8px; padding: 8px 10px; font-size: 11.5px;
      color: var(--text); box-shadow: 0 8px 24px rgba(0,0,0,0.55);
      z-index: 20; white-space: nowrap;
    }
    @media (max-width: 860px) {
      .app-shell { grid-template-columns: 1fr; }
      .sidebar { flex-direction: row; flex-wrap: wrap; gap: 8px; align-items: center; }
    }
  </style>
</head>
<body>
  <!-- LOGIN VIEW -->
  <div id="login-view" class="login-shell">
    <form id="login-form" class="login-card">
      <div class="logo-row">
        <div class="logo-badge">H</div>
        <div>
          <h1>HyprPilot Analytics</h1>
          <span style="font-size:12px;color:var(--muted);">Cloud Telemetry &amp; Vitals Console</span>
        </div>
      </div>
      <p class="sub">Sign in to view active installations, model usage %, reported bugs, and API reliability metrics.</p>
      <div id="login-err" class="login-err hidden"></div>
      <div class="field">
        <label for="u-in">Username</label>
        <input id="u-in" type="text" autocomplete="username" placeholder="noor" required />
      </div>
      <div class="field">
        <label for="p-in">Password</label>
        <input id="p-in" type="password" autocomplete="current-password" placeholder="Enter password" required />
      </div>
      <button id="login-btn" type="submit" class="primary" style="width:100%;padding:10px;">Sign In</button>
    </form>
  </div>

  <!-- ANALYTICS CONSOLE -->
  <div id="app-view" class="app-shell hidden">
    <aside class="sidebar">
      <div>
        <div class="logo-row" style="padding:4px 6px 14px;">
          <div class="logo-badge">H</div>
          <div>
            <div style="font-weight:700;font-size:15px;">HyprPilot</div>
            <div style="font-size:11px;color:var(--muted);">Vitals &amp; Telemetry</div>
          </div>
        </div>
        <button class="nav-btn active" data-tab="overview">Overview &amp; Vitals</button>
        <button class="nav-btn" data-tab="models">Models &amp; AI <span id="nav-models-cnt" class="pill-mini">0</span></button>
        <button class="nav-btn" data-tab="bugs">Bugs &amp; Issues <span id="nav-bugs-cnt" class="pill-mini">0</span></button>
        <button class="nav-btn" data-tab="releases">Releases &amp; Errors</button>
        <button class="nav-btn" data-tab="explorer">Event Explorer</button>
      </div>
      <div class="health-box">
        <div><span id="health-dot" class="dot"></span><strong id="health-lbl" style="color:var(--text);">Server Online</strong></div>
        <div id="health-sub" style="margin-top:4px;font-size:11px;">Checking /v1/health...</div>
      </div>
    </aside>

    <main class="main">
      <div class="topbar">
        <div class="topbar-left">
          <h2 id="tab-title">Overview &amp; Product Vitals</h2>
          <span id="last-updated">Loading telemetry metrics...</span>
        </div>
        <div class="controls">
          <select id="days-sel" title="Time window">
            <option value="7">Last 7 Days</option>
            <option value="14">Last 14 Days</option>
            <option value="30" selected>Last 30 Days</option>
            <option value="90">Last 90 Days</option>
          </select>
          <select id="os-sel" title="Operating system filter">
            <option value="all" selected>All Platforms</option>
            <option value="linux">Linux</option>
            <option value="windows">Windows</option>
            <option value="macos">macOS</option>
          </select>
          <button id="refresh-btn" class="primary">Refresh</button>
          <button id="export-json-btn">Export JSON</button>
          <button id="export-csv-btn">Export CSV</button>
          <span id="server-ver-pill" class="user-pill" title="Exact version of the analytics server binary running on Fly.io">Server v…</span>
          <span id="user-pill" class="user-pill">noor</span>
          <button id="pw-open-btn" class="ghost">Password</button>
          <button id="logout-btn" class="ghost">Sign Out</button>
        </div>
      </div>

      <!-- CHANGE PASSWORD MODAL -->
      <div id="pw-modal" class="hidden" style="position:fixed;inset:0;background:rgba(5,9,16,0.75);display:grid;place-items:center;z-index:50;">
        <form id="pw-form" class="login-card" style="max-width:380px;">
          <h3 style="margin:0 0 6px;font-size:16px;">Rotate Admin Password</h3>
          <p class="sub" style="margin:0 0 14px;">Updates login password immediately inside persistent SQLite storage.</p>
          <div id="pw-msg" class="login-err hidden"></div>
          <div class="field"><label for="pw-cur">Current Password</label><input id="pw-cur" type="password" required /></div>
          <div class="field"><label for="pw-new">New Password (8+ chars)</label><input id="pw-new" type="password" minlength="8" required /></div>
          <div style="display:flex;gap:8px;justify-content:flex-end;">
            <button type="button" id="pw-cancel-btn" class="ghost">Cancel</button>
            <button type="submit" class="primary">Update Password</button>
          </div>
        </form>
      </div>

      <div id="dash-err" class="login-err hidden"></div>

      <!-- TAB: OVERVIEW -->
      <section id="tab-overview">
        <div id="kpi-strip" class="kpi-grid"></div>
        <div class="card">
          <div class="card-hdr">
            <h3>Daily Vitals Trend (Active Installs, New Installs, Chats &amp; Events)</h3>
            <span class="card-note">Hover over any day column for exact counts</span>
          </div>
          <div id="trend-box" class="chart-box"></div>
        </div>
        <div class="grid-3">
          <div class="card">
            <div class="card-hdr"><h3>Model Usage Share (%)</h3><span class="card-note">Chat requests by model</span></div>
            <div id="ov-models"></div>
          </div>
          <div class="card">
            <div class="card-hdr"><h3>Operating System Split</h3><span class="card-note">Active installs</span></div>
            <div id="ov-os"></div>
          </div>
          <div class="card">
            <div class="card-hdr"><h3>Frontend &amp; Features</h3><span class="card-note">GUI vs TUI &amp; capabilities</span></div>
            <div id="ov-features"></div>
          </div>
        </div>
      </section>

      <!-- TAB: MODELS & AI -->
      <section id="tab-models" class="hidden">
        <div class="grid-2">
          <div class="card">
            <div class="card-hdr"><h3>AI Model Distribution (%)</h3><span class="card-note">Share across all chat_sent events</span></div>
            <div id="mod-donut"></div>
          </div>
          <div class="card">
            <div class="card-hdr"><h3>Provider Engine Breakdown (%)</h3><span class="card-note">OpenAI / Anthropic / Gemini / Ollama</span></div>
            <div id="mod-providers"></div>
          </div>
        </div>
        <div class="card">
          <div class="card-hdr"><h3>Agent &amp; Live Web Tool Executions</h3><span class="card-note">get_weather, web_search, analyze_dir, diff_files, etc.</span></div>
          <div id="mod-tools"></div>
        </div>
      </section>

      <!-- TAB: BUGS & ISSUES -->
      <section id="tab-bugs" class="hidden">
        <div id="bug-kpis" class="kpi-grid"></div>
        <div class="grid-3">
          <div class="card"><div class="card-hdr"><h3>Telemetry Bugs by OS</h3></div><div id="bug-os"></div></div>
          <div class="card"><div class="card-hdr"><h3>Telemetry Bugs by Version</h3></div><div id="bug-ver"></div></div>
          <div class="card"><div class="card-hdr"><h3>Submission Channel</h3></div><div id="bug-chan"></div></div>
        </div>
        <div class="card">
          <div class="card-hdr">
            <h3>GitHub Issue Tracker (Live from github.com/noorulislam770/hyprpilot)</h3>
            <button id="gh-reload-btn">Sync GitHub Issues</button>
          </div>
          <div id="gh-issues-box">Loading GitHub issues...</div>
        </div>
      </section>

      <!-- TAB: RELEASES & ERRORS -->
      <section id="tab-releases" class="hidden">
        <div class="grid-2">
          <div class="card"><div class="card-hdr"><h3>Client Version Adoption (%)</h3></div><div id="rel-versions"></div></div>
          <div class="card"><div class="card-hdr"><h3>CPU Architecture Split</h3></div><div id="rel-arch"></div></div>
        </div>
        <div class="grid-2">
          <div class="card"><div class="card-hdr"><h3>Auto-Updater Outcomes</h3><span class="card-note">installed vs failures</span></div><div id="rel-updates"></div></div>
          <div class="card"><div class="card-hdr"><h3>API &amp; App Error Categories</h3></div><div id="rel-errors"></div></div>
        </div>
      </section>

      <!-- TAB: EXPLORER -->
      <section id="tab-explorer" class="hidden">
        <div class="card">
          <div class="card-hdr">
            <h3>Top Telemetry Events &amp; Dimension Keys</h3>
            <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;">
              <input id="exp-filter" type="search" placeholder="Filter event or dimension..." style="width:240px;" />
              <button id="reset-tel-btn" style="border-color:rgba(251,113,133,0.45);color:#fda4af;">Reset Telemetry</button>
            </div>
          </div>
          <div id="exp-table"></div>
        </div>
      </section>
    </main>
  </div>

  <script>
    const COLORS = ["#6366f1", "#38bdf8", "#34d399", "#fbbf24", "#fb7185", "#a78bfa", "#2dd4bf", "#f97316"];
    let lastReport = null;
    let ghIssues = null;
    let autoTimer = null;

    const $ = id => document.getElementById(id);
    const esc = s => String(s ?? "").replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;");
    const fmt = n => Number(n || 0).toLocaleString();

    function pctBars(containerId, items, emptyMsg, colorIdx = 0) {
      const el = $(containerId);
      if (!items || !items.length) {
        el.innerHTML = `<div style="color:var(--dim);font-size:12.5px;">${esc(emptyMsg)}</div>`;
        return;
      }
      const total = items.reduce((a, x) => a + x.count, 0) || 1;
      const top = items[0].count || 1;
      el.innerHTML = items.map((x, i) => {
        const share = ((x.count / total) * 100).toFixed(1);
        const w = Math.max(3, Math.round((x.count / top) * 100));
        const col = COLORS[(i + colorIdx) % COLORS.length];
        return `<div class="bar-row">
          <div class="bar-meta"><span class="bar-lbl">${esc(x.label)}</span><span class="bar-num">${fmt(x.count)} (${share}%)</span></div>
          <div class="bar-track"><div class="bar-fill" style="width:${w}%;background:${col}"></div></div>
        </div>`;
      }).join("");
    }

    function renderDonut(containerId, items, emptyMsg) {
      const el = $(containerId);
      if (!items || !items.length || items.every(x => x.count === 0)) {
        el.innerHTML = `<div style="color:var(--dim);font-size:12.5px;">${esc(emptyMsg)}</div>`;
        return;
      }
      const total = items.reduce((a, x) => a + x.count, 0) || 1;
      const R = 56, C = 2 * Math.PI * R;
      let offset = 0;
      const arcs = items.slice(0, 7).map((item, idx) => {
        const frac = item.count / total;
        const len = Math.max(2, frac * C);
        const arc = `<circle cx="72" cy="72" r="${R}" fill="none" stroke="${COLORS[idx % COLORS.length]}" stroke-width="18" stroke-dasharray="${len.toFixed(2)} ${C.toFixed(2)}" stroke-dashoffset="${(-offset).toFixed(2)}" transform="rotate(-90 72 72)"/>`;
        offset += frac * C;
        return arc;
      }).join("");
      const leg = items.slice(0, 8).map((item, idx) => {
        const share = ((item.count / total) * 100).toFixed(1);
        return `<div class="leg-item">
          <span><span class="leg-dot" style="background:${COLORS[idx % COLORS.length]}"></span>${esc(item.label)}</span>
          <strong style="color:var(--text);font-variant-numeric:tabular-nums;">${share}% <span style="color:var(--dim);font-weight:400;">(${fmt(item.count)})</span></strong>
        </div>`;
      }).join("");
      el.innerHTML = `<div class="donut-wrap">
        <svg width="144" height="144" viewBox="0 0 144 144">
          <circle cx="72" cy="72" r="${R}" fill="none" stroke="#0c1220" stroke-width="18"/>
          ${arcs}
          <text x="72" y="69" text-anchor="middle" fill="#f1f5f9" font-size="16" font-weight="700">${fmt(total)}</text>
          <text x="72" y="85" text-anchor="middle" fill="#94a3b8" font-size="10">total</text>
        </svg>
        <div class="legend">${leg}</div>
      </div>`;
    }

    function renderTrendChart(daily) {
      const box = $("trend-box");
      if (!daily || !daily.length) {
        box.innerHTML = `<div style="color:var(--dim);font-size:13px;padding:18px 0;">No daily activity recorded in the selected window yet.</div>`;
        return;
      }
      const W = Math.max(700, daily.length * 42);
      const H = 230, padL = 44, padR = 20, padT = 18, padB = 34;
      const pw = W - padL - padR, ph = H - padT - padB;
      const maxVal = Math.max(...daily.map(d => Math.max(d.events, d.chats, d.active_installs)), 4);
      const step = pw / daily.length;
      const bw = Math.min(20, Math.max(6, step * 0.44));

      let grid = "";
      for (let i = 0; i <= 4; i++) {
        const v = Math.round((maxVal * i) / 4);
        const y = padT + ph - (ph * i) / 4;
        grid += `<line x1="${padL}" y1="${y}" x2="${W - padR}" y2="${y}" stroke="#233048" stroke-width="1"/>`;
        grid += `<text x="${padL - 8}" y="${y + 4}" text-anchor="end" fill="#64748b" font-size="10">${v}</text>`;
      }

      const evPts = [], actPts = [];
      let bars = "", labels = "", hotspots = "";
      daily.forEach((d, idx) => {
        const cx = padL + idx * step + step / 2;
        const chH = (d.chats / maxVal) * ph;
        bars += `<rect x="${(cx - bw / 2).toFixed(1)}" y="${(padT + ph - chH).toFixed(1)}" width="${bw.toFixed(1)}" height="${chH.toFixed(1)}" rx="3" fill="#6366f1" opacity="0.82"/>`;
        const ey = padT + ph - (d.events / maxVal) * ph;
        const ay = padT + ph - (d.active_installs / maxVal) * ph;
        evPts.push(`${cx.toFixed(1)},${ey.toFixed(1)}`);
        actPts.push(`${cx.toFixed(1)},${ay.toFixed(1)}`);
        if (daily.length <= 16 || idx % Math.ceil(daily.length / 14) === 0 || idx === daily.length - 1) {
          labels += `<text x="${cx.toFixed(1)}" y="${H - 10}" text-anchor="middle" fill="#94a3b8" font-size="10">${esc(d.day.slice(5))}</text>`;
        }
        hotspots += `<rect class="day-hit" data-idx="${idx}" x="${(padL + idx * step).toFixed(1)}" y="${padT}" width="${step.toFixed(1)}" height="${ph}" fill="transparent"/>`;
      });

      box.innerHTML = `<div id="trend-tip" class="chart-tip hidden"></div>
        <svg viewBox="0 0 ${W} ${H}" style="width:100%;min-width:620px;height:230px;display:block;">
          ${grid}${bars}
          <polyline fill="none" stroke="#38bdf8" stroke-width="2.2" points="${evPts.join(" ")}"/>
          <polyline fill="none" stroke="#34d399" stroke-width="2" stroke-dasharray="4,3" points="${actPts.join(" ")}"/>
          ${evPts.map(p => { const [x,y] = p.split(","); return `<circle cx="${x}" cy="${y}" r="3" fill="#38bdf8"/>`; }).join("")}
          ${labels}${hotspots}
        </svg>
        <div style="display:flex;gap:18px;font-size:11.5px;color:var(--muted);margin-top:6px;">
          <span><span class="leg-dot" style="background:#38bdf8"></span>Total Events</span>
          <span><span class="leg-dot" style="background:#6366f1"></span>Chats Sent</span>
          <span><span class="leg-dot" style="background:#34d399"></span>Active Installs</span>
        </div>`;

      const tip = $("trend-tip");
      box.querySelectorAll(".day-hit").forEach(rect => {
        rect.addEventListener("mousemove", e => {
          const d = daily[Number(rect.dataset.idx)];
          const bRect = box.getBoundingClientRect();
          tip.innerHTML = `<strong>${esc(d.day)}</strong><br/>Active: ${fmt(d.active_installs)} (New: ${fmt(d.new_installs)})<br/>Chats: ${fmt(d.chats)} · Events: ${fmt(d.events)}<br/>Bugs: ${fmt(d.bugs)} · Errors: ${fmt(d.errors)}`;
          tip.style.left = Math.min(e.clientX - bRect.left + 12, bRect.width - 190) + "px";
          tip.style.top = Math.max(6, e.clientY - bRect.top - 52) + "px";
          tip.classList.remove("hidden");
        });
        rect.addEventListener("mouseleave", () => tip.classList.add("hidden"));
      });
    }

    function renderReport(r) {
      lastReport = r;
      const topModel = (r.by_model && r.by_model[0]) ? r.by_model[0] : null;
      const totMod = (r.by_model || []).reduce((a, x) => a + x.count, 0);
      const topModelPct = (topModel && totMod > 0) ? ((topModel.count / totMod) * 100).toFixed(1) + "%" : "—";
      const relScore = Math.max(0, 100 - (r.error_rate_pct || 0)).toFixed(1);

      $("nav-models-cnt").textContent = String((r.by_model || []).length);
      $("nav-bugs-cnt").textContent = String(r.total_bugs_reported || 0);
      $("last-updated").textContent = `Window: ${r.days}d · Filter: ${r.os_filter} · Updated ${new Date().toLocaleTimeString()}`;

      $("kpi-strip").innerHTML = `
        <div class="kpi"><div class="kpi-head"><span>Total Installs</span><span>Window</span></div><div class="kpi-val">${fmt(r.total_installs)}</div><div class="kpi-sub"><span class="badge-ok">+${fmt(r.new_installs_window)} new</span> · ${fmt(r.returning_installs_window)} returning</div></div>
        <div class="kpi"><div class="kpi-head"><span>DAU / WAU / MAU</span><span>Stickiness</span></div><div class="kpi-val">${fmt(r.dau)} / ${fmt(r.wau)} / ${fmt(r.mau)}</div><div class="kpi-sub"><span class="badge-ok">${r.stickiness_pct}%</span> DAU/MAU ratio</div></div>
        <div class="kpi"><div class="kpi-head"><span>AI Chats &amp; Tools</span><span>Usage</span></div><div class="kpi-val">${fmt(r.total_chats)}</div><div class="kpi-sub">${fmt(r.total_tool_calls)} agent/web tool calls · ${fmt(r.total_events)} events</div></div>
        <div class="kpi"><div class="kpi-head"><span>Leading Model</span><span>Share</span></div><div class="kpi-val">${topModelPct}</div><div class="kpi-sub">${topModel ? esc(topModel.label) : "No model data yet"}</div></div>
        <div class="kpi"><div class="kpi-head"><span>Bugs Reported</span><span>Feedback</span></div><div class="kpi-val">${fmt(r.total_bugs_reported)}</div><div class="kpi-sub">${fmt(r.total_errors)} API/app errors recorded</div></div>
        <div class="kpi"><div class="kpi-head"><span>API Reliability</span><span>Health</span></div><div class="kpi-val">${relScore}%</div><div class="kpi-sub">Update success: <span class="badge-ok">${r.update_conversion_pct}%</span> · E2EE Sync: ${fmt(r.sync_users_total)} users (${fmt(r.sync_records_total)} blobs)</div></div>
      `;

      renderTrendChart(r.daily);
      renderDonut("ov-models", r.by_model, "No chat model telemetry recorded yet.");
      pctBars("ov-os", r.by_os, "No OS data yet.", 1);
      const featMerged = [
        ...(r.by_frontend || []).map(x => ({ label: `Frontend: ${x.label.toUpperCase()}`, count: x.count })),
        ...(r.by_feature || []).map(x => ({ label: `Feature: ${x.label}`, count: x.count })),
      ];
      pctBars("ov-features", featMerged, "No frontend/feature metrics yet.", 2);

      renderDonut("mod-donut", r.by_model, "No model usage data yet.");
      pctBars("mod-providers", r.by_provider, "No provider data yet.", 0);
      pctBars("mod-tools", r.by_tool, "No agent or web tools executed yet.", 3);

      $("bug-kpis").innerHTML = `
        <div class="kpi"><div class="kpi-head"><span>Client Bug Events</span></div><div class="kpi-val">${fmt(r.total_bugs_reported)}</div><div class="kpi-sub">In selected ${r.days}d window</div></div>
        <div class="kpi"><div class="kpi-head"><span>API / Runtime Errors</span></div><div class="kpi-val">${fmt(r.total_errors)}</div><div class="kpi-sub">Error rate per chat: ${r.error_rate_pct}%</div></div>
        <div class="kpi"><div class="kpi-head"><span>Top Bug Platform</span></div><div class="kpi-val">${r.bugs_by_os?.[0]?.label || "—"}</div><div class="kpi-sub">${r.bugs_by_os?.[0] ? fmt(r.bugs_by_os[0].count) + " reports" : "Zero reports"}</div></div>
      `;
      pctBars("bug-os", r.bugs_by_os, "No bugs reported for this window.", 4);
      pctBars("bug-ver", r.bugs_by_version, "No versioned bug data.", 5);
      pctBars("bug-chan", r.bugs_by_channel, "No submission channel data.", 1);

      pctBars("rel-versions", r.by_version, "No version metrics yet.", 0);
      pctBars("rel-arch", r.by_arch, "No architecture metrics yet.", 2);
      pctBars("rel-updates", r.update_outcomes, "No auto-update events yet.", 3);
      pctBars("rel-errors", r.error_categories, "No API/app errors recorded.", 4);

      renderExplorerTable();
    }

    function renderExplorerTable() {
      const box = $("exp-table");
      if (!lastReport) return;
      const q = ($("exp-filter").value || "").trim().toLowerCase();
      const rows = (lastReport.top_events || []).filter(x => !q || x.label.toLowerCase().includes(q));
      const total = lastReport.total_events || 1;
      if (!rows.length) {
        box.innerHTML = `<div style="color:var(--dim);font-size:12.5px;">No matching events.</div>`;
        return;
      }
      box.innerHTML = `<table><thead><tr><th>Event &amp; Dimensions</th><th>Count</th><th>Share</th></tr></thead><tbody>` +
        rows.map(r => `<tr><td>${esc(r.label)}</td><td>${fmt(r.count)}</td><td>${((r.count / total) * 100).toFixed(1)}%</td></tr>`).join("") +
        `</tbody></table>`;
    }

    async function loadGithubIssues() {
      const box = $("gh-issues-box");
      box.textContent = "Fetching public GitHub issues...";
      try {
        const res = await fetch("https://api.github.com/repos/noorulislam770/hyprpilot/issues?state=all&per_page=30");
        if (!res.ok) throw new Error(`HTTP ${res.status}`);
        const raw = await res.json();
        ghIssues = raw.filter(i => !i.pull_request);
        const openCnt = ghIssues.filter(i => i.state === "open").length;
        const fixedCnt = ghIssues.filter(i => i.state === "closed" && (i.labels || []).some(l => l.name === "fixed")).length;
        const closedOther = ghIssues.filter(i => i.state === "closed").length - fixedCnt;
        box.innerHTML = `<div style="display:flex;gap:14px;flex-wrap:wrap;margin-bottom:12px;font-size:12.5px;">
          <span class="tag tag-open">Open: ${openCnt}</span>
          <span class="tag tag-fixed">Fixed: ${fixedCnt}</span>
          <span class="tag tag-closed">Other Closed: ${closedOther}</span>
          <span style="color:var(--muted);">Total tracked: ${ghIssues.length}</span>
        </div>
        <table><thead><tr><th>#</th><th>Title</th><th>Status</th><th>Labels</th><th>Updated</th></tr></thead><tbody>` +
        ghIssues.slice(0, 20).map(i => {
          const isFixed = i.state === "closed" && (i.labels || []).some(l => l.name === "fixed");
          const cls = i.state === "open" ? "tag-open" : (isFixed ? "tag-fixed" : "tag-closed");
          const lbls = (i.labels || []).map(l => esc(l.name)).join(", ") || "—";
          return `<tr><td>#${i.number}</td><td><a class="issue-link" href="${esc(i.html_url)}" target="_blank" rel="noopener">${esc(i.title)}</a></td><td><span class="tag ${cls}">${isFixed ? "fixed" : esc(i.state)}</span></td><td style="color:var(--muted);">${lbls}</td><td style="color:var(--dim);">${esc((i.updated_at || "").slice(0,10))}</td></tr>`;
        }).join("") + `</tbody></table>`;
      } catch (e) {
        box.innerHTML = `<div style="color:var(--muted);font-size:12.5px;">Could not load GitHub issues (${esc(e.message)}).</div>`;
      }
    }

    function fmtUptime(s) {
      s = Number(s || 0);
      const d = Math.floor(s / 86400), h = Math.floor((s % 86400) / 3600), m = Math.floor((s % 3600) / 60);
      return d > 0 ? `${d}d ${h}h` : h > 0 ? `${h}h ${m}m` : `${m}m`;
    }

    async function checkHealth() {
      const t0 = performance.now();
      try {
        const res = await fetch("/v1/health");
        const ms = Math.round(performance.now() - t0);
        if (res.ok) {
          const j = await res.json();
          $("health-dot").style.background = "var(--emerald)";
          $("health-lbl").textContent = "Server Online";
          $("health-sub").textContent = `server v${j.server_version || "?"} · schema v${j.schema_version} · up ${fmtUptime(j.uptime_secs)} · ${ms} ms RTT`;
          const sv = $("server-ver-pill");
          if (sv) sv.textContent = `Server v${j.server_version || "?"}`;
        } else throw new Error("bad status");
      } catch {
        $("health-dot").style.background = "var(--rose)";
        $("health-lbl").textContent = "Unreachable";
        $("health-sub").textContent = "Health probe failed";
      }
    }

    async function loadSummary() {
      $("dash-err").classList.add("hidden");
      const days = $("days-sel").value;
      const os = $("os-sel").value;
      const res = await fetch(`/v1/admin/summary?days=${encodeURIComponent(days)}&os=${encodeURIComponent(os)}`, {
        credentials: "same-origin"
      });
      if (res.status === 401) {
        showLogin();
        return;
      }
      if (!res.ok) {
        $("dash-err").textContent = `Server returned HTTP ${res.status}: ${await res.text()}`;
        $("dash-err").classList.remove("hidden");
        return;
      }
      const report = await res.json();
      renderReport(report);
    }

    function showApp(user) {
      $("login-view").classList.add("hidden");
      $("app-view").classList.remove("hidden");
      $("user-pill").textContent = user || "admin";
      checkHealth();
      loadSummary();
      if (!ghIssues) loadGithubIssues();
      if (autoTimer) clearInterval(autoTimer);
      autoTimer = setInterval(() => { checkHealth(); loadSummary(); }, 60000);
    }

    function showLogin() {
      if (autoTimer) { clearInterval(autoTimer); autoTimer = null; }
      $("app-view").classList.add("hidden");
      $("login-view").classList.remove("hidden");
    }

    document.querySelectorAll(".nav-btn").forEach(btn => {
      btn.addEventListener("click", () => {
        document.querySelectorAll(".nav-btn").forEach(b => b.classList.remove("active"));
        btn.classList.add("active");
        const target = btn.dataset.tab;
        ["overview", "models", "bugs", "releases", "explorer"].forEach(t => {
          $("tab-" + t).classList.toggle("hidden", t !== target);
        });
        $("tab-title").textContent = btn.textContent.replace(/\d+$/, "").trim();
      });
    });

    $("login-form").addEventListener("submit", async e => {
      e.preventDefault();
      $("login-err").classList.add("hidden");
      $("login-btn").disabled = true;
      $("login-btn").textContent = "Signing in...";
      try {
        const res = await fetch("/v1/admin/login", {
          method: "POST",
          credentials: "same-origin",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ username: $("u-in").value.trim(), password: $("p-in").value }),
        });
        if (!res.ok) {
          $("login-err").textContent = await res.text() || "Invalid username or password";
          $("login-err").classList.remove("hidden");
          return;
        }
        const data = await res.json();
        showApp(data.username);
      } catch (err) {
        $("login-err").textContent = `Network error: ${err.message}`;
        $("login-err").classList.remove("hidden");
      } finally {
        $("login-btn").disabled = false;
        $("login-btn").textContent = "Sign In";
      }
    });

    $("logout-btn").addEventListener("click", async () => {
      await fetch("/v1/admin/logout", { method: "POST", credentials: "same-origin" });
      showLogin();
    });
    $("pw-open-btn").addEventListener("click", () => {
      $("pw-msg").classList.add("hidden");
      $("pw-cur").value = "";
      $("pw-new").value = "";
      $("pw-modal").classList.remove("hidden");
    });
    $("pw-cancel-btn").addEventListener("click", () => $("pw-modal").classList.add("hidden"));
    $("pw-form").addEventListener("submit", async e => {
      e.preventDefault();
      $("pw-msg").classList.add("hidden");
      const res = await fetch("/v1/admin/password", {
        method: "POST",
        credentials: "same-origin",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ current_password: $("pw-cur").value, new_password: $("pw-new").value }),
      });
      if (!res.ok) {
        $("pw-msg").textContent = await res.text();
        $("pw-msg").classList.remove("hidden");
        return;
      }
      $("pw-modal").classList.add("hidden");
    });
    $("reset-tel-btn").addEventListener("click", async () => {
      if (!confirm("Reset all telemetry install & rollup counters to 0? E2EE sync accounts are untouched.")) return;
      const res = await fetch("/v1/admin/reset-telemetry", { method: "POST", credentials: "same-origin" });
      if (res.ok) loadSummary();
    });
    $("refresh-btn").addEventListener("click", () => { checkHealth(); loadSummary(); });
    $("days-sel").addEventListener("change", loadSummary);
    $("os-sel").addEventListener("change", loadSummary);
    $("exp-filter").addEventListener("input", renderExplorerTable);
    $("gh-reload-btn").addEventListener("click", loadGithubIssues);

    $("export-json-btn").addEventListener("click", () => {
      if (!lastReport) return;
      const blob = new Blob([JSON.stringify(lastReport, null, 2)], { type: "application/json" });
      const a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = `hyprpilot-telemetry-${lastReport.days}d-${lastReport.os_filter}.json`;
      a.click();
    });
    $("export-csv-btn").addEventListener("click", () => {
      if (!lastReport) return;
      const lines = ["day,active_installs,new_installs,chats,events,bugs,errors"];
      (lastReport.daily || []).forEach(d => lines.push([d.day, d.active_installs, d.new_installs, d.chats, d.events, d.bugs, d.errors].join(",")));
      const blob = new Blob([lines.join("\n")], { type: "text/csv" });
      const a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = `hyprpilot-daily-vitals-${lastReport.days}d.csv`;
      a.click();
    });

    (async () => {
      try {
        const res = await fetch("/v1/admin/me", { credentials: "same-origin" });
        if (res.ok) {
          const me = await res.json();
          showApp(me.username);
          return;
        }
      } catch {}
      showLogin();
    })();
  </script>
</body>
</html>
"####;
