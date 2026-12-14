(function () {
  "use strict";
  var base = document.body.dataset.base || "";
  var input = document.getElementById("site-search");
  var results = document.getElementById("search-results");
  var searchIndex = null;
  var activeResult = -1;

  function closeResults() {
    if (results) results.hidden = true;
    activeResult = -1;
  }
  function loadIndex() {
    if (!searchIndex) {
      searchIndex = fetch(base + "search-index.json").then(function (response) {
        if (!response.ok) throw new Error("Unable to load documentation search index");
        return response.json();
      });
    }
    return searchIndex;
  }
  function search(query) {
    if (!query || !results) return closeResults();
    loadIndex().then(function (entries) {
      var words = query.toLowerCase().trim().split(/\s+/).filter(Boolean);
      var matches = entries.map(function (entry) {
        var title = entry.title.toLowerCase();
        var text = (entry.text || "").toLowerCase();
        var type = (entry.type || "").toLowerCase();
        var score = 0;
        words.forEach(function (word) {
          if (title === word) score += 12;
          else if (title.indexOf(word) === 0) score += 8;
          else if (title.indexOf(word) >= 0) score += 5;
          if (type.indexOf(word) >= 0) score += 2;
          if (text.indexOf(word) >= 0) score += 1;
        });
        return { entry: entry, score: score };
      }).filter(function (item) { return item.score > 0; })
        .sort(function (a, b) { return b.score - a.score || a.entry.title.localeCompare(b.entry.title); })
        .slice(0, 10);
      results.innerHTML = "";
      if (!matches.length) {
        var empty = document.createElement("div");
        empty.className = "search-empty";
        empty.textContent = "No matching documentation found.";
        results.appendChild(empty);
      } else {
        matches.forEach(function (match) {
          var link = document.createElement("a");
          link.className = "search-result";
          link.setAttribute("role", "option");
          link.href = base + match.entry.url;
          var title = document.createElement("strong");
          title.textContent = match.entry.title;
          var meta = document.createElement("span");
          meta.textContent = match.entry.type + " · " + match.entry.url;
          link.appendChild(title);
          link.appendChild(meta);
          results.appendChild(link);
        });
      }
      results.hidden = false;
      activeResult = -1;
    }).catch(function () {
      results.innerHTML = '<div class="search-empty">Search is temporarily unavailable.</div>';
      results.hidden = false;
    });
  }
  if (input) {
    input.addEventListener("input", function () { search(input.value); });
    input.addEventListener("keydown", function (event) {
      var links = results ? results.querySelectorAll(".search-result") : [];
      if (event.key === "Escape") { closeResults(); input.blur(); }
      else if (event.key === "ArrowDown" && links.length) {
        event.preventDefault();
        activeResult = (activeResult + 1) % links.length;
        links.forEach(function (link, index) { link.setAttribute("aria-selected", index === activeResult ? "true" : "false"); });
      } else if (event.key === "ArrowUp" && links.length) {
        event.preventDefault();
        activeResult = (activeResult + links.length - 1) % links.length;
        links.forEach(function (link, index) { link.setAttribute("aria-selected", index === activeResult ? "true" : "false"); });
      } else if (event.key === "Enter" && activeResult >= 0 && links[activeResult]) {
        window.location.href = links[activeResult].href;
      }
    });
  }
  document.addEventListener("click", function (event) {
    if (results && !results.contains(event.target) && event.target !== input) closeResults();
  });
  document.addEventListener("keydown", function (event) {
    if (event.key === "/" && !event.ctrlKey && !event.metaKey && !event.altKey &&
        !/INPUT|TEXTAREA|SELECT/.test(document.activeElement.tagName)) {
      event.preventDefault();
      if (input) input.focus();
    }
    if (event.key === "Escape") document.body.classList.remove("nav-open");
  });

  var themeButton = document.querySelector(".theme-toggle");
  if (themeButton) themeButton.addEventListener("click", function () {
    var next = document.documentElement.dataset.theme === "light" ? "dark" : "light";
    document.documentElement.dataset.theme = next;
    try { localStorage.setItem("hyprpilot-docs-theme", next); } catch (_) {}
  });
  var navButton = document.querySelector(".nav-toggle");
  var scrim = document.querySelector(".mobile-scrim");
  if (navButton) navButton.addEventListener("click", function () {
    var open = document.body.classList.toggle("nav-open");
    navButton.setAttribute("aria-expanded", String(open));
  });
  if (scrim) scrim.addEventListener("click", function () {
    document.body.classList.remove("nav-open");
    if (navButton) navButton.setAttribute("aria-expanded", "false");
  });

  document.querySelectorAll(".copy-code").forEach(function (button) {
    button.addEventListener("click", function () {
      var container = button.closest(".code-block");
      var code = container && container.querySelector("pre code");
      if (!code && button.hasAttribute("data-copy-source")) {
        code = document.querySelector(".source-code pre code");
      }
      if (!code || !navigator.clipboard) return;
      navigator.clipboard.writeText(code.innerText).then(function () {
        var old = button.textContent;
        button.textContent = "Copied";
        setTimeout(function () { button.textContent = old; }, 1200);
      });
    });
  });

  var tocLinks = Array.prototype.slice.call(document.querySelectorAll(".toc a"));
  if (tocLinks.length && "IntersectionObserver" in window) {
    var observer = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (!entry.isIntersecting) return;
        tocLinks.forEach(function (link) {
          link.classList.toggle("active", link.hash === "#" + entry.target.id);
        });
      });
    }, { rootMargin: "-88px 0px -70% 0px" });
    tocLinks.forEach(function (link) {
      var section = document.getElementById(decodeURIComponent(link.hash.slice(1)));
      if (section) observer.observe(section);
    });
  }

  document.querySelectorAll(".diagram-thumb").forEach(function (link) {
    link.addEventListener("click", function (event) {
      event.preventDefault();
      var dialog = document.querySelector(".diagram-modal");
      var image = dialog && dialog.querySelector("img");
      if (!dialog || !image) return;
      image.src = link.href;
      image.alt = link.querySelector("img").alt;
      if (dialog.showModal) dialog.showModal();
      else window.open(link.href, "_blank", "noopener");
    });
  });
  var modal = document.querySelector(".diagram-modal");
  if (modal) {
    modal.querySelector(".modal-close").addEventListener("click", function () { modal.close(); });
    modal.addEventListener("click", function (event) { if (event.target === modal) modal.close(); });
  }
})();
