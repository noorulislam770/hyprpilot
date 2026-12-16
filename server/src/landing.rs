pub const LANDING_PAGE_HTML: &str = r####"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="theme-color" content="#090b10">
  <meta name="description" content="HyprPilot is a cross-platform AI assistant with a native desktop app, terminal UI, live web tools, and an approval-first system agent.">
  <title>HyprPilot — Your AI, at home on your desktop</title>
  <style>
    :root {
      color-scheme: dark;
      --bg: #090b10;
      --surface: #11151d;
      --surface-raised: #171d28;
      --line: rgba(180, 198, 226, .12);
      --text: #edf2fa;
      --muted: #9aa8bc;
      --soft: #6f7d93;
      --sky: #69bee1;
      --terra: #d97757;
      --green: #76d098;
      --amber: #e8ba62;
      --radius: 22px;
      --max: 1160px;
      font-family: Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
      scroll-behavior: smooth;
    }
    *, *::before, *::after { box-sizing: border-box; }
    body {
      margin: 0;
      background: var(--bg);
      color: var(--text);
      line-height: 1.6;
      -webkit-font-smoothing: antialiased;
    }
    a { color: inherit; text-decoration: none; }
    button { font: inherit; }
    .wrap { width: min(var(--max), calc(100% - 48px)); margin-inline: auto; }
    .ambient {
      position: fixed; inset: 0; z-index: 0; pointer-events: none; overflow: hidden;
      background:
        radial-gradient(ellipse at 82% 4%, rgba(105,190,225,.10), transparent 34%),
        radial-gradient(ellipse at 12% 35%, rgba(217,119,87,.07), transparent 32%),
        linear-gradient(180deg, #0b0e14 0%, var(--bg) 42%);
    }
    #particles { position: fixed; inset: 0; z-index: 1; width: 100%; height: 100%; pointer-events: none; opacity: .48; }
    .nav-shell, main, footer { position: relative; z-index: 2; }
    .nav-shell {
      position: sticky; top: 0; z-index: 20; border-bottom: 1px solid rgba(180,198,226,.08);
      background: rgba(9,11,16,.76); backdrop-filter: blur(18px);
    }
    .nav { min-height: 74px; display: flex; align-items: center; justify-content: space-between; gap: 24px; }
    .brand { display: inline-flex; align-items: center; gap: 11px; font-size: 15px; font-weight: 720; letter-spacing: -.025em; }
    .brand-mark {
      display: grid; width: 35px; height: 35px; place-items: center; border: 1px solid rgba(105,190,225,.28);
      border-radius: 12px; color: var(--sky); background: linear-gradient(145deg, rgba(105,190,225,.16), rgba(217,119,87,.08));
      box-shadow: 0 0 28px rgba(105,190,225,.08);
    }
    .brand-mark svg { width: 20px; height: 20px; }
    .nav-links { display: flex; align-items: center; gap: 29px; color: var(--muted); font-size: 13px; font-weight: 550; }
    .nav-links a:hover, .footer a:hover { color: var(--text); }
    .nav-actions { display: flex; align-items: center; gap: 10px; }
    .menu-toggle { display: none; }
    .button {
      display: inline-flex; align-items: center; justify-content: center; gap: 9px; min-height: 43px;
      padding: 0 17px; border: 1px solid var(--line); border-radius: 12px; color: var(--text);
      background: rgba(255,255,255,.035); font-size: 13px; font-weight: 650; transition: .2s ease;
      cursor: pointer;
    }
    .button:hover { transform: translateY(-2px); border-color: rgba(105,190,225,.38); background: rgba(105,190,225,.08); }
    .button-primary {
      color: #0a1117; border-color: transparent; background: linear-gradient(110deg, #8bd2ef, #69bee1);
      box-shadow: 0 8px 26px rgba(105,190,225,.17);
    }
    .button-primary:hover { border-color: transparent; background: linear-gradient(110deg, #a5e0f6, #76c9e8); }
    .button svg { width: 16px; height: 16px; }
    .eyebrow {
      display: inline-flex; align-items: center; gap: 9px; color: #a6dff4; font-size: 11px; font-weight: 750;
      letter-spacing: .13em; text-transform: uppercase;
    }
    .eyebrow::before { content: ""; width: 6px; height: 6px; border-radius: 50%; background: var(--terra); box-shadow: 0 0 14px var(--terra); }
    .hero { position: relative; display: grid; grid-template-columns: 1.02fr .98fr; align-items: center; gap: 50px; min-height: 665px; padding: 78px 0 90px; }
    .hero-copy { position: relative; z-index: 2; }
    .hero h1 { max-width: 650px; margin: 21px 0 18px; font-size: clamp(44px, 6.4vw, 76px); line-height: 1.02; letter-spacing: -.065em; font-weight: 750; }
    .gradient-text { color: transparent; background: linear-gradient(100deg, #a9e3f5 4%, #73c5e5 46%, #e59a77 100%); background-clip: text; -webkit-background-clip: text; }
    .hero-copy > p { max-width: 555px; margin: 0; color: #a6b2c4; font-size: 17px; line-height: 1.75; }
    .hero-cta { display: flex; flex-wrap: wrap; gap: 12px; margin-top: 30px; }
    .release-note { display: flex; align-items: center; gap: 9px; margin-top: 21px; color: var(--soft); font-size: 12px; }
    .release-note a { color: #b6c4d7; }
    .release-note a:hover { color: var(--sky); }
    .pulse { width: 7px; height: 7px; border-radius: 50%; background: var(--green); box-shadow: 0 0 0 4px rgba(118,208,152,.1); }
    .hero-art { position: relative; min-height: 420px; display: grid; place-items: center; perspective: 1100px; }
    .orbit {
      position: absolute; width: min(440px, 100%); aspect-ratio: 1; border: 1px solid rgba(105,190,225,.12);
      border-radius: 50%; transform: rotateX(68deg) rotateZ(-20deg); box-shadow: 0 0 90px rgba(105,190,225,.04);
    }
    .orbit::before, .orbit::after { content: ""; position: absolute; inset: 12%; border: 1px solid rgba(217,119,87,.13); border-radius: 50%; }
    .orbit::after { inset: 28%; border-color: rgba(105,190,225,.14); }
    .orbit-dot { position: absolute; width: 8px; height: 8px; border-radius: 50%; background: var(--terra); box-shadow: 0 0 20px var(--terra); top: 17%; right: 22%; }
    .app-window {
      position: relative; width: min(490px, 100%); transform: rotateY(-7deg) rotateX(3deg);
      border: 1px solid rgba(197,215,242,.18); border-radius: 17px; overflow: hidden;
      background: rgba(15,19,27,.91); box-shadow: 0 34px 100px rgba(0,0,0,.54), 0 0 70px rgba(105,190,225,.09);
      animation: float 7s ease-in-out infinite;
    }
    .window-bar { height: 39px; display: flex; align-items: center; gap: 6px; padding: 0 13px; border-bottom: 1px solid rgba(255,255,255,.07); color: #8290a4; font-size: 10px; }
    .window-bar .dots { display: flex; gap: 4px; margin-right: 8px; }
    .window-bar .dots i { width: 6px; height: 6px; border-radius: 50%; background: #394253; }
    .window-bar .dots i:first-child { background: var(--terra); }
    .window-bar .dots i:nth-child(2) { background: var(--amber); }
    .window-bar .dots i:nth-child(3) { background: var(--green); }
    .window-title { margin: auto; padding-right: 34px; }
    .window-body { display: grid; grid-template-columns: 126px 1fr; min-height: 288px; }
    .mock-side { padding: 13px 10px; border-right: 1px solid rgba(255,255,255,.06); background: rgba(255,255,255,.012); }
    .mock-logo { margin: 0 0 16px 3px; color: #cbd6e5; font-size: 10px; font-weight: 700; }
    .mock-link { margin: 5px 0; padding: 6px 8px; color: #8d9aaf; border-radius: 6px; font-size: 8px; }
    .mock-link.active { color: #dce8f5; background: rgba(105,190,225,.11); }
    .mock-caption { margin: 16px 0 6px 8px; color: #58667b; font-size: 7px; text-transform: uppercase; letter-spacing: .11em; }
    .mock-main { display: flex; flex-direction: column; padding: 24px 23px 15px; }
    .mock-user { align-self: flex-end; max-width: 88%; padding: 9px 11px; border: 1px solid rgba(105,190,225,.13); border-radius: 11px 11px 3px 11px; color: #d8e4f2; background: rgba(105,190,225,.07); font-size: 9px; }
    .mock-assistant { margin-top: 19px; color: #b7c3d4; font-size: 9px; line-height: 1.8; }
    .mock-assistant strong { display: block; margin-bottom: 5px; color: #edf2fa; font-size: 9px; }
    .mock-code { margin-top: 10px; padding: 9px 11px; border: 1px solid rgba(255,255,255,.065); border-radius: 7px; color: #9bc7a8; background: rgba(0,0,0,.19); font: 8px/1.8 ui-monospace, SFMono-Regular, Menlo, monospace; }
    .mock-composer { margin-top: auto; padding: 9px 11px; border: 1px solid rgba(255,255,255,.11); border-radius: 8px; color: #637087; font-size: 8px; }
    .mock-send { float: right; display: grid; width: 17px; height: 17px; place-items: center; margin-top: -3px; border-radius: 50%; color: #10141b; background: var(--terra); font-size: 10px; }
    .floating-chip {
      position: absolute; display: inline-flex; align-items: center; gap: 8px; padding: 9px 12px;
      border: 1px solid rgba(181,199,225,.16); border-radius: 12px; background: rgba(19,24,33,.88);
      box-shadow: 0 12px 35px rgba(0,0,0,.32); color: #c8d3e2; font-size: 10px; font-weight: 600;
      backdrop-filter: blur(10px);
    }
    .floating-chip svg { width: 14px; height: 14px; color: var(--sky); }
    .chip-agent { right: -2%; bottom: 13%; animation: float 6s ease-in-out infinite reverse; }
    .chip-live { left: -1%; top: 20%; animation: float 8s ease-in-out infinite; }
    .trust-row { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; padding: 20px 0; border-top: 1px solid var(--line); border-bottom: 1px solid var(--line); color: #8290a4; font-size: 12px; }
    .trust-row strong { margin-right: 9px; color: #aab6c7; font-weight: 600; }
    .trust-pill { display: inline-flex; align-items: center; gap: 7px; padding: 6px 10px; border: 1px solid rgba(180,198,226,.1); border-radius: 8px; background: rgba(255,255,255,.018); }
    .trust-pill b { color: #c4cfdd; font-size: 11px; font-weight: 600; }
    section { scroll-margin-top: 90px; }
    .section { padding: 112px 0; }
    .section-head { max-width: 660px; margin-bottom: 40px; }
    .section-head h2 { margin: 13px 0 12px; font-size: clamp(32px, 4vw, 48px); line-height: 1.1; letter-spacing: -.045em; }
    .section-head p { margin: 0; color: var(--muted); font-size: 15px; line-height: 1.75; }
    .feature-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; }
    .feature-card, .step-card, .platform-card {
      position: relative; overflow: hidden; border: 1px solid var(--line); border-radius: var(--radius);
      background: linear-gradient(145deg, rgba(22,28,39,.84), rgba(14,17,24,.82));
    }
    .feature-card { min-height: 208px; padding: 24px; transition: .24s ease; }
    .feature-card:hover { transform: translateY(-4px); border-color: rgba(105,190,225,.28); background: linear-gradient(145deg, rgba(27,36,49,.92), rgba(14,17,24,.88)); }
    .icon-box { display: grid; width: 39px; height: 39px; place-items: center; margin-bottom: 21px; border: 1px solid rgba(105,190,225,.18); border-radius: 12px; color: var(--sky); background: rgba(105,190,225,.08); }
    .icon-box.terra { color: #e49576; border-color: rgba(217,119,87,.18); background: rgba(217,119,87,.08); }
    .icon-box.green { color: var(--green); border-color: rgba(118,208,152,.17); background: rgba(118,208,152,.07); }
    .icon-box svg { width: 19px; height: 19px; }
    .feature-card h3, .step-card h3, .platform-card h3 { margin: 0 0 8px; font-size: 16px; letter-spacing: -.02em; }
    .feature-card p, .step-card p, .platform-card p { margin: 0; color: var(--muted); font-size: 13px; line-height: 1.7; }
    .feature-card .tag { position: absolute; top: 24px; right: 21px; color: #6f7c90; font-size: 9px; font-weight: 750; letter-spacing: .11em; text-transform: uppercase; }
    .split { display: grid; grid-template-columns: .82fr 1.18fr; align-items: center; gap: 70px; }
    .privacy-panel { position: relative; padding: 31px; border: 1px solid rgba(118,208,152,.17); border-radius: 24px; background: radial-gradient(ellipse at 50% 0%, rgba(118,208,152,.1), transparent 55%), rgba(15,20,26,.86); }
    .privacy-panel::before { content: ""; position: absolute; inset: -1px; border-radius: inherit; background: linear-gradient(135deg, rgba(118,208,152,.18), transparent 36%, rgba(105,190,225,.12)); mask: linear-gradient(#000 0 0) content-box, linear-gradient(#000 0 0); mask-composite: exclude; padding: 1px; pointer-events: none; }
    .privacy-top { display: flex; align-items: center; justify-content: space-between; padding-bottom: 20px; border-bottom: 1px solid var(--line); }
    .privacy-top span:first-child { font-size: 14px; font-weight: 680; }
    .secure-badge { display: inline-flex; align-items: center; gap: 6px; color: #a1e2b6; font-size: 10px; }
    .secure-badge svg { width: 14px; height: 14px; }
    .crypto-flow { display: grid; grid-template-columns: 1fr 30px 1fr 30px 1fr; align-items: center; gap: 5px; padding: 27px 0; }
    .crypto-node { min-height: 91px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 7px; padding: 9px; border: 1px solid rgba(180,198,226,.11); border-radius: 12px; background: rgba(255,255,255,.025); text-align: center; }
    .crypto-node svg { width: 20px; height: 20px; color: var(--sky); }
    .crypto-node strong { font-size: 10px; }
    .crypto-node small { color: var(--soft); font-size: 8px; }
    .crypto-arrow { color: #64748a; text-align: center; }
    .privacy-points { display: grid; gap: 12px; }
    .privacy-point { display: flex; gap: 10px; align-items: flex-start; color: #b6c2d2; font-size: 12px; }
    .privacy-point svg { flex: 0 0 auto; width: 15px; height: 15px; margin-top: 2px; color: var(--green); }
    .steps { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; counter-reset: steps; }
    .step-card { min-height: 198px; padding: 25px; counter-increment: steps; }
    .step-number { display: inline-flex; width: 30px; height: 30px; align-items: center; justify-content: center; margin-bottom: 23px; border: 1px solid rgba(105,190,225,.25); border-radius: 9px; color: var(--sky); background: rgba(105,190,225,.08); font: 11px ui-monospace, monospace; }
    .step-number::before { content: "0" counter(steps); }
    .inline-code { padding: 3px 6px; border: 1px solid rgba(180,198,226,.1); border-radius: 5px; color: #afd6e8; background: rgba(0,0,0,.2); font: 10px ui-monospace, monospace; }
    .platform-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; }
    .platform-card { min-height: 165px; padding: 20px; }
    .platform-card .platform-icon { width: 21px; height: 21px; margin-bottom: 17px; color: #c5d5e8; }
    .platform-card h3 { font-size: 14px; }
    .platform-card p { font-size: 11px; }
    .platform-card a { display: inline-flex; gap: 5px; align-items: center; margin-top: 13px; color: var(--sky); font-size: 11px; font-weight: 650; }
    .platform-card a:hover { color: #a8e3f7; }
    .release-panel {
      display: grid; grid-template-columns: 1fr auto; align-items: center; gap: 30px; padding: 34px;
      border: 1px solid rgba(105,190,225,.19); border-radius: 24px;
      background: radial-gradient(ellipse at 95% 0%, rgba(105,190,225,.13), transparent 45%), linear-gradient(130deg, rgba(19,27,37,.95), rgba(17,21,29,.92));
    }
    .release-panel h3 { margin: 7px 0; font-size: 24px; letter-spacing: -.04em; }
    .release-panel p { margin: 0; color: var(--muted); font-size: 13px; }
    .release-badge { display: inline-flex; align-items: center; gap: 7px; color: #a8e2bb; font-size: 10px; font-weight: 700; }
    .release-actions { display: flex; flex-direction: column; align-items: stretch; gap: 9px; }
    .release-actions .button { min-width: 180px; }
    .contribute { display: grid; grid-template-columns: 1fr 1fr; gap: 34px; align-items: center; }
    .terminal {
      overflow: hidden; border: 1px solid rgba(180,198,226,.15); border-radius: 16px; background: #0d1118;
      box-shadow: 0 20px 50px rgba(0,0,0,.2);
    }
    .terminal-top { display: flex; align-items: center; gap: 5px; height: 38px; padding: 0 13px; border-bottom: 1px solid rgba(255,255,255,.07); color: #738198; font-size: 9px; }
    .terminal-top i { width: 6px; height: 6px; border-radius: 50%; background: #485366; }
    .terminal-top i:first-child { background: var(--terra); }
    .terminal-top span { margin-left: 6px; }
    .terminal pre { overflow-x: auto; margin: 0; padding: 17px 19px 21px; color: #b8c5d6; font: 10px/2 ui-monospace, SFMono-Regular, Menlo, monospace; }
    .terminal code { color: inherit; }
    .terminal .prompt { color: var(--green); }
    .contribute-copy h2 { margin: 12px 0; font-size: clamp(30px, 4vw, 43px); line-height: 1.1; letter-spacing: -.045em; }
    .contribute-copy p { margin: 0 0 20px; color: var(--muted); font-size: 14px; line-height: 1.75; }
    .contribute-links { display: flex; flex-wrap: wrap; gap: 10px; }
    .faq { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
    details { padding: 18px 20px; border: 1px solid var(--line); border-radius: 14px; background: rgba(17,21,29,.68); }
    summary { cursor: pointer; color: #dce5f1; font-size: 13px; font-weight: 650; list-style: none; }
    summary::-webkit-details-marker { display: none; }
    summary::after { content: "+"; float: right; color: var(--sky); font-size: 18px; font-weight: 400; line-height: 1; }
    details[open] summary::after { content: "−"; }
    details p { margin: 11px 0 0; color: var(--muted); font-size: 12px; line-height: 1.7; }
    .footer { padding: 27px 0 38px; border-top: 1px solid var(--line); color: #758197; font-size: 11px; }
    .footer-inner { display: flex; align-items: center; justify-content: space-between; gap: 20px; }
    .footer-links { display: flex; flex-wrap: wrap; gap: 19px; }
    .footer .brand { color: #c2cede; font-size: 12px; }
    .js .reveal { opacity: 0; transform: translateY(16px); transition: opacity .65s ease, transform .65s ease; }
    .js .reveal.visible { opacity: 1; transform: translateY(0); }
    @keyframes float { 0%,100% { translate: 0 0; } 50% { translate: 0 -9px; } }
    @media (max-width: 900px) {
      .hero { gap: 24px; min-height: auto; padding: 80px 0 68px; }
      .hero-art { min-height: 370px; }
      .feature-grid { grid-template-columns: repeat(2, 1fr); }
      .split { grid-template-columns: 1fr; gap: 34px; }
      .platform-grid { grid-template-columns: repeat(2, 1fr); }
    }
    @media (max-width: 680px) {
      .wrap { width: min(var(--max), calc(100% - 34px)); }
      .nav { min-height: 66px; }
      .nav-links {
        display: none; position: absolute; top: 65px; left: 0; right: 0; padding: 16px 20px 20px;
        flex-direction: column; align-items: stretch; gap: 3px; border-bottom: 1px solid var(--line);
        background: rgba(9,11,16,.97);
      }
      .nav-links.open { display: flex; }
      .nav-links a { padding: 10px 4px; }
      .nav-actions > .button { min-height: 38px; padding-inline: 11px; font-size: 11px; }
      .menu-toggle { display: inline-grid; width: 38px; height: 38px; place-items: center; padding: 0; }
      .hero { grid-template-columns: 1fr; gap: 7px; padding: 67px 0 40px; }
      .hero h1 { max-width: 500px; font-size: clamp(44px, 13vw, 67px); }
      .hero-copy > p { font-size: 15px; }
      .hero-art { min-height: 325px; margin: 0 -5px; }
      .app-window { width: min(440px, 100%); }
      .chip-live { left: 1%; top: 12%; }
      .chip-agent { right: 1%; bottom: 8%; }
      .trust-row { gap: 8px; padding: 16px 0; }
      .trust-row strong { flex-basis: 100%; }
      .section { padding: 78px 0; }
      .section-head { margin-bottom: 27px; }
      .section-head h2 { font-size: 36px; }
      .feature-grid, .steps, .faq { grid-template-columns: 1fr; }
      .feature-card { min-height: auto; }
      .crypto-flow { grid-template-columns: 1fr; gap: 9px; }
      .crypto-node { min-height: 75px; }
      .crypto-arrow { transform: rotate(90deg); height: 12px; }
      .release-panel { grid-template-columns: 1fr; padding: 25px; }
      .release-actions { flex-direction: row; flex-wrap: wrap; }
      .release-actions .button { min-width: 0; flex: 1; }
      .contribute { grid-template-columns: 1fr; gap: 27px; }
      .footer-inner { align-items: flex-start; flex-direction: column; }
    }
    @media (prefers-reduced-motion: reduce) {
      *, *::before, *::after { scroll-behavior: auto !important; animation-duration: .01ms !important; animation-iteration-count: 1 !important; transition-duration: .01ms !important; }
      #particles { display: none; }
      .js .reveal { opacity: 1; transform: none; }
    }
  </style>
</head>
<body>
  <div class="ambient" aria-hidden="true"></div>
  <canvas id="particles" aria-hidden="true"></canvas>
  <header class="nav-shell">
    <nav class="nav wrap" aria-label="Main navigation">
      <a class="brand" href="#" aria-label="HyprPilot home">
        <span class="brand-mark" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none"><path d="M12 2.8 14.2 9l6.3 2.3-6.3 2.1-2.2 6.4-2.1-6.4-6.4-2.1L9.9 9 12 2.8Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="m19 16 .9 2.2 2.2.8-2.2.8L19 22l-.8-2.2-2.2-.8 2.2-.8L19 16Z" fill="currentColor"/></svg></span>
        <span>HyprPilot</span>
      </a>
      <div class="nav-links" id="nav-links">
        <a href="#features">Features</a><a href="/docs/">Documentation</a><a href="#privacy">Privacy</a><a href="#get-started">Get started</a><a href="#contribute">Contribute</a>
      </div>
      <div class="nav-actions">
        <a class="button" href="https://github.com/noorulislam770/hyprpilot" target="_blank" rel="noreferrer">GitHub <svg viewBox="0 0 20 20" fill="none" aria-hidden="true"><path d="M7 4h9v9M15.5 4.5 6 14" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg></a>
        <a class="button button-primary" href="https://github.com/noorulislam770/hyprpilot/releases/latest">Download</a>
        <button class="button menu-toggle" id="menu-toggle" type="button" aria-label="Open navigation menu" aria-expanded="false"><svg viewBox="0 0 20 20" width="17" height="17" fill="none"><path d="M3 5h14M3 10h14M3 15h14" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg></button>
      </div>
    </nav>
  </header>

  <main>
    <section class="hero wrap" aria-labelledby="hero-title">
      <div class="hero-copy">
        <span class="eyebrow">Open source · Cross-platform AI</span>
        <h1 id="hero-title">A capable copilot.<br><span class="gradient-text">On your terms.</span></h1>
        <p>One thoughtful workspace for AI chat, live web research, and hands-on system help. Run it in a native desktop app or a keyboard-first terminal—your conversations stay yours.</p>
        <div class="hero-cta">
          <a class="button button-primary" href="https://github.com/noorulislam770/hyprpilot/releases/latest" id="hero-download">Get the latest release <svg viewBox="0 0 20 20" fill="none" aria-hidden="true"><path d="M10 3v9m0 0 3.5-3.5M10 12 6.5 8.5M4 13v3h12v-3" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg></a>
          <a class="button" href="#features">Explore HyprPilot <span aria-hidden="true">↓</span></a>
        </div>
        <div class="release-note"><span class="pulse" aria-hidden="true"></span><span>Latest release <a href="https://github.com/noorulislam770/hyprpilot/releases/latest" id="release-inline"><strong id="release-version">v0.28.1</strong></a></span><span aria-hidden="true">·</span><a href="https://github.com/noorulislam770/hyprpilot/releases">Release notes</a></div>
      </div>
      <div class="hero-art" aria-label="Illustration of the HyprPilot desktop chat interface">
        <div class="orbit" aria-hidden="true"><span class="orbit-dot"></span></div>
        <div class="floating-chip chip-live"><span class="pulse"></span> Live response</div>
        <div class="app-window">
          <div class="window-bar"><span class="dots"><i></i><i></i><i></i></span><span class="window-title">HyprPilot · Native Chat</span></div>
          <div class="window-body">
            <aside class="mock-side" aria-hidden="true"><div class="mock-logo">✦ &nbsp;HyprPilot</div><div class="mock-link active">＋ &nbsp;New chat</div><div class="mock-link">⌕ &nbsp;Search</div><div class="mock-caption">Today</div><div class="mock-link">Set up my dev env</div><div class="mock-link">Explain this diff</div><div class="mock-link">Latest releases</div><div class="mock-caption">Workspace</div><div class="mock-link">⚙ &nbsp;Settings</div></aside>
            <div class="mock-main" aria-hidden="true">
              <div class="mock-user">Help me understand what changed in this project.</div>
              <div class="mock-assistant"><strong>✦ &nbsp;HyprPilot <span style="color:#76869c;font-weight:400">· Gemini</span></strong>I’ll map the main architecture and summarize recent work. I can also inspect files directly when you enable Agent Mode.</div>
              <div class="mock-code">▸ project map<br>  ├─ native desktop + terminal clients<br>  └─ shared session daemon</div>
              <div class="mock-composer">Ask anything… <span class="mock-send">↑</span></div>
            </div>
          </div>
        </div>
        <div class="floating-chip chip-agent"><svg viewBox="0 0 20 20" fill="none" aria-hidden="true"><path d="M10 2.5 12 7l4.8 2-4.8 1.8L10 15.5l-1.8-4.7L3.5 9 8.2 7 10 2.5Z" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round"/><path d="M15.7 13.5v4m-2-2h4" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/></svg> Agent tools · Approval-first</div>
      </div>
    </section>

    <div class="trust-row wrap" aria-label="Supported platforms and capabilities">
      <strong>Built for your workflow</strong>
      <span class="trust-pill"><b>Linux</b> <span>Hyprland · GNOME · KDE</span></span>
      <span class="trust-pill"><b>macOS</b> <span>Apple Silicon</span></span>
      <span class="trust-pill"><b>Windows</b> <span>Desktop + WebView2</span></span>
      <span class="trust-pill"><b>Terminal</b> <span>Ratatui TUI</span></span>
    </div>

    <section class="section wrap" id="features">
      <div class="section-head reveal"><span class="eyebrow">One workspace, many ways to work</span><h2>More than a chat box.</h2><p>Move from a quick question to real work without switching tools. HyprPilot brings your models, files, web research, and system workflow into one place.</p></div>
      <div class="feature-grid">
        <article class="feature-card reveal"><span class="tag">01 · Chat</span><div class="icon-box"><svg viewBox="0 0 24 24" fill="none"><path d="M20 11.5a7.5 7.5 0 0 1-7.5 7.5H6l-3 2v-6a7.5 7.5 0 1 1 17-3.5Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M8 10h8M8 13h5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg></div><h3>Your choice of models</h3><p>Use OpenAI, Anthropic, Gemini, OpenAI-compatible providers, or local Ollama. Stream answers, switch models, and keep chat history locally.</p></article>
        <article class="feature-card reveal"><span class="tag">02 · Agent</span><div class="icon-box terra"><svg viewBox="0 0 24 24" fill="none"><path d="M4 5.5h16v13H4zM8 9l2.5 2.5L8 14m5 0h3" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg></div><h3>System help, with guardrails</h3><p>Ask it to inspect files, analyze folders, compare changes, or work over SSH. Risky actions wait for your approval; catastrophic commands are blocked.</p></article>
        <article class="feature-card reveal"><span class="tag">03 · Web</span><div class="icon-box green"><svg viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="1.5"/><path d="M3.5 12h17M12 3c2.3 2.5 3.4 5.5 3.4 9S14.3 18.5 12 21c-2.3-2.5-3.4-5.5-3.4-9S9.7 5.5 12 3Z" stroke="currentColor" stroke-width="1.3"/></svg></div><h3>Answers grounded in the live web</h3><p>Search, fetch public pages, and check weather with built-in tools. Persistent browser portals let you use your existing web sessions too.</p></article>
        <article class="feature-card reveal"><span class="tag">04 · Interface</span><div class="icon-box"><svg viewBox="0 0 24 24" fill="none"><rect x="3.5" y="4" width="17" height="16" rx="2" stroke="currentColor" stroke-width="1.5"/><path d="M8 4v16M3.5 9h4.5" stroke="currentColor" stroke-width="1.5"/></svg></div><h3>Desktop comfort. Terminal speed.</h3><p>Use the GTK desktop app or a full-featured keyboard-driven TUI. Both share the same sessions, settings, and background daemon.</p></article>
        <article class="feature-card reveal"><span class="tag">05 · Files</span><div class="icon-box terra"><svg viewBox="0 0 24 24" fill="none"><path d="M5 3.5h9l5 5v12H5zM14 3.5v5h5M8 14h8m-8 3h6" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" stroke-linecap="round"/></svg></div><h3>Bring your files along</h3><p>Attach images, PDFs, and code. Preview Markdown, HTML, SVG, and documents inline, then export or branch conversations when you need to.</p></article>
        <article class="feature-card reveal"><span class="tag">06 · Workflow</span><div class="icon-box green"><svg viewBox="0 0 24 24" fill="none"><path d="M4 7h16M4 12h10M4 17h7" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/><circle cx="18" cy="16.5" r="2.5" stroke="currentColor" stroke-width="1.5"/></svg></div><h3>Designed to stay out of the way</h3><p>Fast keyboard shortcuts, persistent sessions, background streaming, cross-device encrypted sync, and thoughtful controls across platforms.</p></article>
      </div>
    </section>

    <section class="section wrap" id="privacy">
      <div class="split">
        <div class="section-head reveal"><span class="eyebrow">Local-first by design</span><h2>Your AI workspace. Your boundaries.</h2><p>HyprPilot connects to the providers you configure and keeps your conversation history in a local SQLite database. Cloud sync is optional and encrypts records on your device before upload.</p>
          <div class="privacy-points" style="margin-top:24px">
            <div class="privacy-point"><svg viewBox="0 0 20 20" fill="none"><path d="m4 10 4 4 8-8" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg><span>Choose your provider, endpoint, and whether to use cloud sync.</span></div>
            <div class="privacy-point"><svg viewBox="0 0 20 20" fill="none"><path d="m4 10 4 4 8-8" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg><span>Optional sync encrypts conversations on-device; the server stores ciphertext.</span></div>
            <div class="privacy-point"><svg viewBox="0 0 20 20" fill="none"><path d="m4 10 4 4 8-8" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg><span>Telemetry can be turned off in Settings or from the terminal UI.</span></div>
          </div>
        </div>
        <div class="privacy-panel reveal">
          <div class="privacy-top"><span>Optional encrypted sync</span><span class="secure-badge"><svg viewBox="0 0 20 20" fill="none"><path d="M5 9V6.5a5 5 0 0 1 10 0V9m-11 0h12v8H4z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/></svg> Client-side encryption</span></div>
          <div class="crypto-flow" aria-label="Conversation encrypted on your device before syncing">
            <div class="crypto-node"><svg viewBox="0 0 20 20" fill="none"><path d="M3 4h14v10H3zM7 17h6m-3-3v3" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/></svg><strong>Your device</strong><small>Conversation data</small></div>
            <div class="crypto-arrow" aria-hidden="true">→</div>
            <div class="crypto-node"><svg viewBox="0 0 20 20" fill="none"><path d="M5 9V6a5 5 0 0 1 10 0v3M4 9h12v8H4z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round"/></svg><strong>AES-256-GCM</strong><small>Encrypted locally</small></div>
            <div class="crypto-arrow" aria-hidden="true">→</div>
            <div class="crypto-node"><svg viewBox="0 0 20 20" fill="none"><ellipse cx="10" cy="4" rx="6" ry="2.5" stroke="currentColor" stroke-width="1.3"/><path d="M4 4v11c0 1.4 2.7 2.5 6 2.5s6-1.1 6-2.5V4M4 9.5c0 1.4 2.7 2.5 6 2.5s6-1.1 6-2.5" stroke="currentColor" stroke-width="1.3"/></svg><strong>Sync server</strong><small>Ciphertext only</small></div>
          </div>
          <div class="privacy-point"><svg viewBox="0 0 20 20" fill="none"><path d="m4 10 4 4 8-8" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg><span>Sync is optional. Your passphrase is never sent to the server.</span></div>
        </div>
      </div>
    </section>

    <section class="section wrap" id="get-started">
      <div class="section-head reveal"><span class="eyebrow">Start in a few minutes</span><h2>Pick your platform.<br>Make it yours.</h2><p>Download a release package, install it, then add a provider API key—or connect a local Ollama instance.</p></div>
      <div class="platform-grid">
        <article class="platform-card reveal"><svg class="platform-icon" viewBox="0 0 24 24" fill="none" aria-hidden="true"><path d="M4 5h16l-1.5 14h-13L4 5Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/><path d="M8 8h8M8 11h8m-7 5h6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg><h3>Linux</h3><p>Arch, Ubuntu 24.04+, and Debian 13+. The Debian package requires compatible GTK4, Libadwaita, and WebKitGTK runtimes.</p><a href="https://github.com/noorulislam770/hyprpilot/releases/latest">Linux downloads ↗</a></article>
        <article class="platform-card reveal"><svg class="platform-icon" viewBox="0 0 24 24" fill="none" aria-hidden="true"><circle cx="12" cy="12" r="8.5" stroke="currentColor" stroke-width="1.5"/><path d="M12 3.5v17M3.5 12h17M6 6l12 12M18 6 6 18" stroke="currentColor" stroke-width="1.2"/></svg><h3>macOS</h3><p>Native desktop build and terminal interface for Apple Silicon Macs.</p><a href="https://github.com/noorulislam770/hyprpilot/releases/latest">macOS downloads ↗</a></article>
        <article class="platform-card reveal"><svg class="platform-icon" viewBox="0 0 24 24" fill="none" aria-hidden="true"><path d="M4 5h7v6H4zM13 5h7v6h-7zM4 13h7v6H4zM13 13h7v6h-7z" stroke="currentColor" stroke-width="1.5"/></svg><h3>Windows</h3><p>Portable release includes the desktop runtime and WebView2 components.</p><a href="https://github.com/noorulislam770/hyprpilot/releases/latest">Windows downloads ↗</a></article>
        <article class="platform-card reveal"><svg class="platform-icon" viewBox="0 0 24 24" fill="none" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="2" stroke="currentColor" stroke-width="1.5"/><path d="m7 9 3 3-3 3m6 0h4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg><h3>Terminal-first</h3><p>Run the Ratatui TUI and daemon without building the desktop interface.</p><a href="https://github.com/noorulislam770/hyprpilot#option-b-build-from-source">Build from source ↗</a></article>
      </div>
      <div style="height:25px"></div>
      <div class="steps">
        <article class="step-card reveal"><span class="step-number"></span><h3>Install HyprPilot</h3><p>Choose your operating system from the latest GitHub release. Linux users can also build from source or install the Debian package.</p></article>
        <article class="step-card reveal"><span class="step-number"></span><h3>Connect an AI provider</h3><p>Open Settings → AI Providers and add an API key. Or run Ollama locally and select it—no cloud key required.</p></article>
        <article class="step-card reveal"><span class="step-number"></span><h3>Start chatting</h3><p>Use the desktop app or launch <span class="inline-code">hyprpilot-tui</span>. Enable Agent or web tools when you want more than a standard chat.</p></article>
      </div>
    </section>

    <section class="section wrap" id="release">
      <div class="release-panel reveal">
        <div><span class="release-badge"><span class="pulse"></span> Latest stable release</span><h3>HyprPilot <span id="release-version-panel">v0.28.1</span></h3><p id="release-description">Cross-platform AI workspace with system-agent tools, live web research, and optional end-to-end encrypted sync.</p></div>
        <div class="release-actions"><a class="button button-primary" id="release-download" href="https://github.com/noorulislam770/hyprpilot/releases/latest">View latest release <span aria-hidden="true">↗</span></a><a class="button" href="https://github.com/noorulislam770/hyprpilot/releases">All releases</a></div>
      </div>
    </section>

    <section class="section wrap" id="contribute">
      <div class="contribute">
        <div class="terminal reveal" aria-label="Example commands to build and test HyprPilot">
          <div class="terminal-top"><i></i><i></i><i></i><span>terminal — hyprpilot</span></div>
          <pre><code><span class="prompt">$</span> git clone https://github.com/noorulislam770/hyprpilot.git
<span class="prompt">$</span> cd hyprpilot
<span class="prompt">$</span> cargo build --release --locked --bins
<span class="prompt">$</span> cargo test --offline</code></pre>
        </div>
        <div class="contribute-copy reveal"><span class="eyebrow">Built in the open</span><h2>Make the next thing better.</h2><p>HyprPilot is open source and welcomes thoughtful contributions—bug reports, documentation, design improvements, tests, and code. Read the project guidance, open an issue to discuss larger changes, and send a pull request.</p><div class="contribute-links"><a class="button button-primary" href="https://github.com/noorulislam770/hyprpilot">Explore the source ↗</a><a class="button" href="https://github.com/noorulislam770/hyprpilot/issues">Report an issue ↗</a></div></div>
      </div>
    </section>

    <section class="section wrap" id="faq">
      <div class="section-head reveal"><span class="eyebrow">A few quick answers</span><h2>Good to know.</h2></div>
      <div class="faq">
        <details class="reveal"><summary>Do I need a paid subscription?</summary><p>HyprPilot is free and open source. Native AI chat generally uses a provider API key, which may have its own costs or free tier. You can also use local Ollama models.</p></details>
        <details class="reveal"><summary>Can I use my ChatGPT or Claude web account?</summary><p>Yes. Use the embedded Web Portals for supported services and sign in with your browser account. Native model chat uses provider APIs and is separate from those subscriptions.</p></details>
        <details class="reveal"><summary>Does the AI agent run commands automatically?</summary><p>Read-only actions can run automatically. Changes to existing files or other mutating actions require your approval, and catastrophic commands are blocked.</p></details>
        <details class="reveal"><summary>Is cloud sync required?</summary><p>No. Conversation history stays local unless you opt into sync. Sync encrypts your data on-device and the server receives ciphertext, not your passphrase.</p></details>
      </div>
    </section>
  </main>

  <footer class="footer">
    <div class="footer-inner wrap"><a class="brand" href="#"><span class="brand-mark" aria-hidden="true">✦</span><span>HyprPilot</span></a><span>Open source, built for your own workflow.</span><div class="footer-links"><a href="/docs/">Documentation</a><a href="https://github.com/noorulislam770/hyprpilot">GitHub</a><a href="https://github.com/noorulislam770/hyprpilot/releases">Releases</a><a href="https://github.com/noorulislam770/hyprpilot/issues">Issues</a><a href="/admin">Admin</a></div></div>
  </footer>
  <script>
    (() => {
      document.documentElement.classList.add("js");
      const menu = document.getElementById("menu-toggle");
      const links = document.getElementById("nav-links");
      menu.addEventListener("click", () => {
        const open = menu.getAttribute("aria-expanded") !== "true";
        menu.setAttribute("aria-expanded", String(open));
        menu.setAttribute("aria-label", open ? "Close navigation menu" : "Open navigation menu");
        links.classList.toggle("open", open);
      });
      links.addEventListener("click", event => {
        if (event.target.closest("a")) {
          links.classList.remove("open");
          menu.setAttribute("aria-expanded", "false");
          menu.setAttribute("aria-label", "Open navigation menu");
        }
      });

      const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
      if ("IntersectionObserver" in window && !reduceMotion) {
        const observer = new IntersectionObserver(entries => {
          entries.forEach(entry => {
            if (entry.isIntersecting) {
              entry.target.classList.add("visible");
              observer.unobserve(entry.target);
            }
          });
        }, { threshold: 0.12 });
        document.querySelectorAll(".reveal").forEach(el => observer.observe(el));
      } else {
        document.querySelectorAll(".reveal").forEach(el => el.classList.add("visible"));
      }

      const versionEls = [document.getElementById("release-version"), document.getElementById("release-version-panel")];
      fetch("https://api.github.com/repos/noorulislam770/hyprpilot/releases/latest", {
        headers: { Accept: "application/vnd.github+json" }
      }).then(response => {
        if (!response.ok) throw new Error("release lookup unavailable");
        return response.json();
      }).then(release => {
        if (!release.tag_name) return;
        versionEls.forEach(el => { el.textContent = release.tag_name; });
        document.getElementById("release-description").textContent =
          (release.name && release.name !== release.tag_name ? release.name + " · " : "") +
          "See the release notes and download the latest build for your platform.";
        document.getElementById("release-inline").href = release.html_url;
        document.getElementById("release-download").href = release.html_url;
        document.getElementById("hero-download").href = release.html_url;
      }).catch(() => {});

      if (reduceMotion) return;
      const canvas = document.getElementById("particles");
      const ctx = canvas.getContext("2d");
      if (!ctx) return;
      let width = 0, height = 0, points = [], raf = 0;
      const resize = () => {
        const scale = Math.min(window.devicePixelRatio || 1, 1.5);
        width = window.innerWidth; height = window.innerHeight;
        canvas.width = width * scale; canvas.height = height * scale;
        ctx.setTransform(scale, 0, 0, scale, 0, 0);
        const count = Math.min(54, Math.floor(width * height / 23000));
        points = Array.from({ length: count }, () => ({
          x: Math.random() * width, y: Math.random() * height,
          vx: (Math.random() - .5) * .17, vy: (Math.random() - .5) * .17
        }));
      };
      const draw = () => {
        ctx.clearRect(0, 0, width, height);
        points.forEach((point, i) => {
          point.x += point.vx; point.y += point.vy;
          if (point.x < 0 || point.x > width) point.vx *= -1;
          if (point.y < 0 || point.y > height) point.vy *= -1;
          ctx.beginPath(); ctx.arc(point.x, point.y, 1.2, 0, Math.PI * 2);
          ctx.fillStyle = "rgba(151,199,222,.48)"; ctx.fill();
          for (let j = i + 1; j < points.length; j++) {
            const other = points[j], dx = point.x - other.x, dy = point.y - other.y;
            const distance = Math.sqrt(dx * dx + dy * dy);
            if (distance < 118) {
              ctx.beginPath(); ctx.moveTo(point.x, point.y); ctx.lineTo(other.x, other.y);
              ctx.strokeStyle = `rgba(105,190,225,${(1 - distance / 118) * .12})`; ctx.stroke();
            }
          }
        });
        raf = requestAnimationFrame(draw);
      };
      resize(); draw();
      window.addEventListener("resize", resize, { passive: true });
      document.addEventListener("visibilitychange", () => {
        if (document.hidden) cancelAnimationFrame(raf);
        else if (!reduceMotion) draw();
      });
    })();
  </script>
</body>
</html>"####;
