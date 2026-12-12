pub const ADMIN_DASHBOARD_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>HyprPilot Telemetry Admin</title>
  <style>
    :root {
      --bg: #11151f;
      --surface: #181e2c;
      --border: #2c374d;
      --text: #eef2f8;
      --muted: #8b9bb4;
      --brand: #d97757;
      --sky: #69bee1;
      --ok: #76d098;
      --warn: #e8ba62;
    }
    * { box-sizing: border-box; }
    body {
      margin: 0;
      font-family: ui-sans-serif, system-ui, -apple-system, sans-serif;
      background: var(--bg);
      color: var(--text);
      padding: 24px;
    }
    .wrap { max-width: 1120px; margin: 0 auto; }
    header {
      display: flex; flex-wrap: wrap; gap: 12px; align-items: center; justify-content: space-between;
      margin-bottom: 20px;
    }
    h1 { margin: 0; font-size: 20px; font-weight: 700; letter-spacing: -0.01em; }
    .brand { color: var(--brand); }
    .controls { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
    input, select, button {
      background: var(--surface); color: var(--text); border: 1px solid var(--border);
      border-radius: 8px; padding: 8px 12px; font-size: 13px;
    }
    button.primary {
      background: var(--brand); color: #11151f; font-weight: 600; border: none; cursor: pointer;
    }
    .kpis {
      display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
      gap: 12px; margin-bottom: 20px;
    }
    .card {
      background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 16px;
    }
    .kpi-label { font-size: 12px; color: var(--muted); text-transform: uppercase; letter-spacing: 0.05em; }
    .kpi-value { font-size: 28px; font-weight: 700; margin-top: 6px; color: var(--sky); }
    .grid {
      display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 16px;
    }
    .card h2 { margin: 0 0 12px; font-size: 14px; font-weight: 600; color: var(--text); }
    .bar-row { margin-bottom: 9px; }
    .bar-meta { display: flex; justify-content: space-between; font-size: 12px; margin-bottom: 4px; color: var(--muted); }
    .bar-meta strong { color: var(--text); font-weight: 500; overflow-wrap: anywhere; }
    .bar-track { height: 7px; border-radius: 999px; background: #10141e; overflow: hidden; }
    .bar-fill { height: 100%; background: linear-gradient(90deg, var(--brand), var(--sky)); border-radius: 999px; }
    .err { color: #f4a88e; font-size: 13px; margin-bottom: 14px; }
    .empty { color: var(--muted); font-size: 12px; }
  </style>
</head>
<body>
  <div class="wrap">
    <header>
      <h1><span class="brand">✦ HyprPilot</span> Anonymous Telemetry</h1>
      <div class="controls">
        <input id="tok" type="password" placeholder="Admin Bearer Token" />
        <select id="days">
          <option value="7">Last 7 days</option>
          <option value="30" selected>Last 30 days</option>
          <option value="90">Last 90 days</option>
        </select>
        <button class="primary" id="load">Load Summary</button>
      </div>
    </header>
    <div id="err" class="err"></div>
    <section class="kpis">
      <div class="card"><div class="kpi-label">Total Installs</div><div class="kpi-value" id="k-total">-</div></div>
      <div class="card"><div class="kpi-label">Active Today</div><div class="kpi-value" id="k-today">-</div></div>
      <div class="card"><div class="kpi-label">Active Window</div><div class="kpi-value" id="k-win">-</div></div>
      <div class="card"><div class="kpi-label">Total Events</div><div class="kpi-value" id="k-ev">-</div></div>
    </section>
    <section class="grid" id="panels"></section>
  </div>
  <script>
    const tokEl = document.getElementById('tok');
    const daysEl = document.getElementById('days');
    const errEl = document.getElementById('err');
    const saved = sessionStorage.getItem('hyprpilot_admin_tok');
    if (saved) tokEl.value = saved;

    function esc(s) {
      return String(s).replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
    }
    function renderPanel(title, items) {
      const max = items.reduce((m, x) => Math.max(m, x.count), 1);
      const body = items.length ? items.map(x => `
        <div class="bar-row">
          <div class="bar-meta"><strong>${esc(x.label)}</strong><span>${x.count}</span></div>
          <div class="bar-track"><div class="bar-fill" style="width:${Math.round((x.count / max) * 100)}%"></div></div>
        </div>`).join('') : '<div class="empty">No data in this window.</div>';
      return `<div class="card"><h2>${esc(title)}</h2>${body}</div>`;
    }
    async function load() {
      errEl.textContent = '';
      const tok = tokEl.value.trim();
      if (!tok) { errEl.textContent = 'Enter HYPRPILOT_ADMIN_TOKEN to view stats.'; return; }
      sessionStorage.setItem('hyprpilot_admin_tok', tok);
      try {
        const res = await fetch('/v1/admin/summary?days=' + encodeURIComponent(daysEl.value), {
          headers: { 'Authorization': 'Bearer ' + tok }
        });
        if (!res.ok) {
          const txt = await res.text();
          errEl.textContent = `HTTP ${res.status}: ${txt}`;
          return;
        }
        const d = await res.json();
        document.getElementById('k-total').textContent = d.total_installs;
        document.getElementById('k-today').textContent = d.active_today;
        document.getElementById('k-win').textContent = d.active_window;
        document.getElementById('k-ev').textContent = d.total_events;
        document.getElementById('panels').innerHTML = [
          renderPanel('By Operating System', d.by_os),
          renderPanel('By App Version', d.by_version),
          renderPanel('By Frontend', d.by_frontend),
          renderPanel('Top Events & Features', d.top_events),
          renderPanel('Update Outcomes', d.update_outcomes),
          renderPanel('Error Categories', d.error_categories),
        ].join('');
      } catch (e) {
        errEl.textContent = 'Request failed: ' + e;
      }
    }
    document.getElementById('load').addEventListener('click', load);
    if (saved) load();
  </script>
</body>
</html>
"##;
