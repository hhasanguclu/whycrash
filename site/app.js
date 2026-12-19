// WhyCrash site behaviour: language, links and the live terminal demo.
(function () {
  "use strict";
  // Set by the Pages workflow from the repository name; falls back for local previews.
  var REPO = (document.querySelector('meta[name="whycrash-repo"]') || {}).content || "hhasanguclu/whycrash";
  var I18N = window.WHYCRASH_I18N;
  var LANGS = Object.keys(I18N);
  var screen = "overview";
  var cache = {};

  function pickLang() {
    var q = new URLSearchParams(location.search).get("lang");
    if (q && I18N[q]) return q;
    try {
      var saved = localStorage.getItem("whycrash-lang");
      if (saved && I18N[saved]) return saved;
    } catch (e) {}
    var nav = (navigator.languages || [navigator.language || "en"]);
    for (var i = 0; i < nav.length; i++) {
      var base = String(nav[i]).toLowerCase().split("-")[0];
      if (I18N[base]) return base;
    }
    return "en";
  }

  var lang = pickLang();

  function apply() {
    var t = I18N[lang];
    var en = I18N.en;
    document.documentElement.lang = lang === "zh" ? "zh-CN" : lang === "pt" ? "pt-BR" : lang;
    document.title = t.page_title || en.page_title;
    document.querySelectorAll("[data-i18n]").forEach(function (el) {
      var k = el.getAttribute("data-i18n");
      el.textContent = t[k] != null ? t[k] : en[k];
    });
    document.getElementById("lang").value = lang;
    loadScreen();
  }

  function loadScreen() {
    var key = lang + "-" + screen;
    var pre = document.getElementById("screen");
    document.querySelectorAll(".tabs button").forEach(function (b) {
      b.setAttribute("aria-selected", b.getAttribute("data-screen") === screen ? "true" : "false");
    });
    if (cache[key]) { pre.innerHTML = cache[key]; return; }
    fetch("screens/" + key + ".html").then(function (r) {
      if (!r.ok) throw new Error(r.status);
      return r.text();
    }).then(function (html) {
      cache[key] = html;
      if (lang + "-" + screen === key) pre.innerHTML = html;
    }).catch(function () {
      pre.textContent = "whycrash --demo";
    });
  }

  // Language picker.
  var sel = document.getElementById("lang");
  LANGS.forEach(function (code) {
    var o = document.createElement("option");
    o.value = code;
    o.textContent = I18N[code]._name;
    sel.appendChild(o);
  });
  sel.addEventListener("change", function () {
    lang = sel.value;
    try { localStorage.setItem("whycrash-lang", lang); } catch (e) {}
    var url = new URL(location.href);
    url.searchParams.set("lang", lang);
    history.replaceState(null, "", url);
    apply();
  });

  // Screen tabs, with arrow-key support like the app itself.
  var tabs = Array.prototype.slice.call(document.querySelectorAll(".tabs button"));
  tabs.forEach(function (b, i) {
    b.addEventListener("click", function () { screen = b.getAttribute("data-screen"); loadScreen(); });
    b.addEventListener("keydown", function (e) {
      var d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
      if (!d) return;
      var n = tabs[(i + d + tabs.length) % tabs.length];
      n.focus(); n.click();
    });
  });

  // Links to the repository and the latest release.
  var gh = "https://github.com/" + REPO;
  ["gh-link", "gh-btn", "gh-foot"].forEach(function (id) { document.getElementById(id).href = gh; });
  var exe = gh + "/releases/latest/download/whycrash.exe";
  document.getElementById("dl-btn2").href = exe;
  document.getElementById("rel-btn").href = gh + "/releases";
  document.getElementById("git-url").textContent = gh;

  apply();
})();
