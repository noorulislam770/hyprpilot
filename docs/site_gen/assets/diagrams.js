(function () {
  "use strict";
  var svg = document.getElementById("system-flow");
  var stage = document.getElementById("diagram-stage");
  if (!svg || !stage) return;

  var NS = "http://www.w3.org/2000/svg";
  var nodes = [
    { id: "client", x: 18, title: "GUI / TUI", subtitle: "Desktop clients" },
    { id: "daemon", x: 199, title: "hyprpilotd", subtitle: "Shared runtime" },
    { id: "provider", x: 380, title: "AI provider", subtitle: "SSE stream" },
    { id: "history", x: 561, title: "SQLite", subtitle: "Local history" },
    { id: "sync", x: 742, title: "Connected clients", subtitle: "Live state sync" }
  ];
  var edgeList = [
    { id: "client-daemon", from: 163, to: 199 },
    { id: "daemon-provider", from: 344, to: 380 },
    { id: "daemon-history", from: 344, to: 561, curve: true },
    { id: "daemon-sync", from: 344, to: 742, curve: true },
    { id: "provider-daemon", from: 380, to: 344, curve: true }
  ];
  var scenarios = {
    conversation: {
      title: "Conversation lifecycle",
      steps: [
        { title: "A prompt starts in either client", text: "The GTK application and terminal UI are separate clients. Both connect to the shared daemon over local IPC.", nodes: ["client"], edges: [], link: "guides/02_daemon_and_ipc.html" },
        { title: "The daemon coordinates the request", text: "The client sends a DaemonCmd::SendPrompt. The daemon owns conversation state, provider configuration, and stream lifetimes.", nodes: ["client", "daemon"], edges: ["client-daemon"], link: "guides/02_daemon_and_ipc.html" },
        { title: "The provider streams a reply", text: "The provider adapter parses SSE events and forwards incremental deltas; the daemon associates each stream with its conversation.", nodes: ["daemon", "provider"], edges: ["daemon-provider", "provider-daemon"], link: "guides/05_ai_and_preview.html" },
        { title: "Conversation history is persisted", text: "The daemon writes messages and response statistics to the local SQLite database. The GUI and TUI do not compete as independent writers.", nodes: ["daemon", "history"], edges: ["daemon-history"], link: "guides/06_storage_and_hyprland.html" },
        { title: "Clients stay synchronized", text: "Stream deltas and conversation snapshots are broadcast to connected clients, keeping the desktop and terminal views aligned.", nodes: ["daemon", "sync"], edges: ["daemon-sync"], link: "guides/02_daemon_and_ipc.html" }
      ]
    },
    agent: {
      title: "Agent approval gate",
      steps: [
        { title: "A request enters Agent Mode", text: "The user explicitly enables Agent Mode and gives the assistant a task. Tool calls are interpreted by the daemon.", nodes: ["client", "daemon"], edges: ["client-daemon"], link: "guides/05_ai_and_preview.html" },
        { title: "Every tool call is classified", text: "The risk policy distinguishes blocked operations, safe read-only actions, and changes that need user approval.", nodes: ["daemon", "policy"], edges: ["daemon-policy"], link: "guides/07_operations_and_contributing.html" },
        { title: "Blocked actions stay blocked", text: "Catastrophic or explicitly disallowed operations do not run. The assistant receives a rejection and can choose another approach.", nodes: ["policy"], edges: [], link: "guides/07_operations_and_contributing.html" },
        { title: "Mutating actions pause for consent", text: "A change requiring approval is shown to the user with its command and context. No mutation proceeds while approval is pending.", nodes: ["policy", "approval", "client"], edges: ["policy-approval", "approval-client"], link: "guides/05_ai_and_preview.html" },
        { title: "Approved work runs with a bounded result", text: "Only after the user approves does the daemon execute the action and return its result to the conversation.", nodes: ["client", "approval", "execution"], edges: ["approval-execute"], link: "guides/07_operations_and_contributing.html" }
      ]
    }
  };
  var agentNodes = [
    { id: "client", x: 18, title: "User", subtitle: "Explicit intent" },
    { id: "daemon", x: 199, title: "Agent daemon", subtitle: "Tool orchestration" },
    { id: "policy", x: 380, title: "Risk policy", subtitle: "Classify each call" },
    { id: "approval", x: 561, title: "Approval gate", subtitle: "User consent" },
    { id: "execution", x: 742, title: "Approved action", subtitle: "Bounded execution" }
  ];
  var agentEdges = [
    { id: "client-daemon", from: 163, to: 199 },
    { id: "daemon-policy", from: 344, to: 380 },
    { id: "policy-approval", from: 525, to: 561 },
    { id: "approval-client", from: 561, to: 163, curve: true },
    { id: "approval-execute", from: 706, to: 742 }
  ];
  var currentScenario = "conversation";
  var currentStep = 0;
  var timer = null;
  var playing = false;
  var speed = 1;
  var reducedMotion = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var caption = document.querySelector(".diagram-caption");
  var stepList = document.getElementById("diagram-steps");
  var progress = document.querySelector(".diagram-progress span");
  var select = document.getElementById("diagram-scenario");
  var speedSelect = document.getElementById("diagram-speed");
  var playButton = document.querySelector('[data-action="play"]');

  function element(tag, attributes, parent) {
    var child = document.createElementNS(NS, tag);
    Object.keys(attributes || {}).forEach(function (key) { child.setAttribute(key, attributes[key]); });
    if (parent) parent.appendChild(child);
    return child;
  }
  function currentNodes() { return currentScenario === "agent" ? agentNodes : nodes; }
  function currentEdges() { return currentScenario === "agent" ? agentEdges : edgeList; }

  function draw() {
    svg.textContent = "";
    var defs = element("defs", {}, svg);
    var marker = element("marker", { id: "flow-arrow", viewBox: "0 0 10 10", refX: "9", refY: "5", markerWidth: "6", markerHeight: "6", orient: "auto" }, defs);
    element("path", { d: "M0 0 L10 5 L0 10 z", fill: "context-stroke" }, marker);
    currentEdges().forEach(function (edge) {
      var group = element("g", { "class": "diagram-edge", "data-edge": edge.id }, svg);
      var d = edge.curve
        ? "M" + edge.from + " 115 C " + ((edge.from + edge.to) / 2) + " " + (edge.from < edge.to ? 205 : 22) + ", " + ((edge.from + edge.to) / 2) + " " + (edge.from < edge.to ? 205 : 22) + ", " + edge.to + " 115"
        : "M" + edge.from + " 115 L" + edge.to + " 115";
      element("path", { d: d }, group);
      element("circle", { cx: (edge.from + edge.to) / 2, cy: edge.curve ? (edge.from < edge.to ? 174 : 57) : 115, r: "3" }, group);
    });
    currentNodes().forEach(function (node) {
      var group = element("g", { "class": "diagram-node", "data-node": node.id }, svg);
      element("rect", { x: node.x, y: "85", width: "145", height: "60", rx: "9" }, group);
      var title = element("text", { x: node.x + 72.5, y: "111" }, group);
      title.textContent = node.title;
      var subtitle = element("text", { x: node.x + 72.5, y: "129", "class": "sub-label" }, group);
      subtitle.textContent = node.subtitle;
    });
  }
  function renderSteps() {
    stepList.textContent = "";
    scenarios[currentScenario].steps.forEach(function (step, index) {
      var item = document.createElement("li");
      var button = document.createElement("button");
      button.type = "button";
      button.textContent = (index + 1) + ". " + step.title;
      button.addEventListener("click", function () { pause(); go(index, true); });
      item.appendChild(button);
      stepList.appendChild(item);
    });
  }
  function go(index, animate) {
    var steps = scenarios[currentScenario].steps;
    if (index < 0 || index >= steps.length) return;
    currentStep = index;
    var step = steps[index];
    svg.querySelectorAll(".diagram-node").forEach(function (node) {
      node.classList.toggle("active", step.nodes.indexOf(node.dataset.node) >= 0);
    });
    svg.querySelectorAll(".diagram-edge").forEach(function (edge) {
      edge.classList.toggle("active", step.edges.indexOf(edge.dataset.edge) >= 0);
    });
    caption.querySelector(".step-count").textContent = (index + 1) + " / " + steps.length;
    caption.querySelector(".step-title").textContent = step.title;
    caption.querySelector(".step-text").textContent = step.text;
    var link = caption.querySelector(".step-link");
    if (!link) {
      link = document.createElement("a");
      link.className = "step-link";
      link.textContent = "Read related guide →";
      caption.querySelector("div:last-child").appendChild(link);
    }
    link.href = (document.body.dataset.base || "") + step.link;
    progress.style.width = ((index + 1) / steps.length * 100) + "%";
    Array.prototype.forEach.call(stepList.querySelectorAll("button"), function (button, stepIndex) {
      button.classList.toggle("active", stepIndex === index);
    });
    var url = new URL(window.location.href);
    url.searchParams.set("scenario", currentScenario);
    url.searchParams.set("step", String(index + 1));
    window.history.replaceState(null, "", url);
    if (animate && !reducedMotion) {
      svg.classList.remove("step-change");
      void svg.getBoundingClientRect();
      svg.classList.add("step-change");
    }
  }
  function pause() {
    playing = false;
    clearTimeout(timer);
    if (playButton) { playButton.textContent = "▶ Play"; playButton.classList.remove("on"); }
  }
  function play() {
    if (playing) return pause();
    playing = true;
    playButton.textContent = "Ⅱ Pause";
    playButton.classList.add("on");
    function advance() {
      if (!playing) return;
      var next = currentStep + 1;
      if (next >= scenarios[currentScenario].steps.length) { pause(); return; }
      go(next, true);
      timer = setTimeout(advance, 3000 / speed);
    }
    timer = setTimeout(advance, 2200 / speed);
  }
  function selectScenario(id) {
    if (!scenarios[id]) return;
    pause();
    currentScenario = id;
    currentStep = 0;
    draw();
    renderSteps();
    go(0, false);
  }
  document.querySelectorAll("[data-action]").forEach(function (button) {
    button.addEventListener("click", function () {
      switch (button.dataset.action) {
        case "prev": pause(); go(currentStep - 1, true); break;
        case "next": pause(); go(currentStep + 1, true); break;
        case "play": play(); break;
        case "restart": pause(); go(0, true); break;
        case "steps":
          stepList.hidden = !stepList.hidden;
          button.textContent = stepList.hidden ? "Show steps" : "Hide steps";
          break;
      }
    });
  });
  select.addEventListener("change", function () { selectScenario(select.value); });
  speedSelect.addEventListener("change", function () { speed = Number(speedSelect.value) || 1; });
  stage.addEventListener("keydown", function (event) {
    if (event.target.tagName === "SELECT") return;
    if (event.key === "ArrowRight") { event.preventDefault(); pause(); go(currentStep + 1, true); }
    else if (event.key === "ArrowLeft") { event.preventDefault(); pause(); go(currentStep - 1, true); }
    else if (event.key === " ") { event.preventDefault(); play(); }
  });

  var params = new URLSearchParams(window.location.search);
  var initialScenario = scenarios[params.get("scenario")] ? params.get("scenario") : "conversation";
  currentScenario = initialScenario;
  select.value = initialScenario;
  draw();
  renderSteps();
  var initialStep = Math.min(
    Math.max((Number(params.get("step")) || 1) - 1, 0),
    scenarios[currentScenario].steps.length - 1
  );
  go(initialStep, false);
})();
