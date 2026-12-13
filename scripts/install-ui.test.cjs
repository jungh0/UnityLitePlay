const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const path = require("node:path");

function loadUI() {
  const read = name => fs.readFileSync(path.join(__dirname, "../desktop/UI", name), "utf8");
  const nodes = new Map([["dialog", {}], ["nav", { replaceChildren(...rows) { this.children = rows; } }]]);
  for (const match of read("index.html").matchAll(/\bid="([^"]+)"/g))
    nodes.set("#" + match[1], { value: "", textContent: "", setAttribute(key, value) { this[key] = String(value); } });
  const element = selector => nodes.get(selector);
  const play = { dataset: { act: "play" }, innerHTML: "play", click() { if (!this.disabled) this.onclick(); } };
  const pause = { dataset: { act: "pause" }, innerHTML: "pause", setAttribute() {} };
  const refresh = { dataset: { act: "refresh" }, setAttribute(key, value) { this[key] = String(value); } };
  nodes.set('[data-act="refresh"]', refresh);
  nodes.set('[data-act="pause"]', pause);
  nodes.set('[data-act="play"]', play);
  const stage = element("#stage");
  stage.getBoundingClientRect = () => ({ x: 0, y: 0, width: 100, height: 100 });
  stage.classList = { toggle() {} };
  const messages = [];
  const core = {
    invoke: (cmd, {message}) => {
      assert.equal(cmd, "dispatch");
      messages.push(message);
      return Promise.resolve(null);
    },
  };
  const publish = vm.runInNewContext(read("app.js") + "\npublish;", {
    window: { __TAURI__: { core } }, setTimeout() {},
    document: {
      querySelector: element,
      querySelectorAll: selector => selector === "[data-act]" ? [play, pause, refresh] : [],
      createElement: () => ({ append(...children) { this.children = children; }, dataset: {}, scrollIntoView() {}, setAttribute() {} }),
    },
    localStorage: { getItem() {}, setItem() {} },
    ResizeObserver: class { observe() {} },
    addEventListener() {}, devicePixelRatio: 1,
  });
  assert.equal(messages[0].type, "ready");
  return {
    element,
    messages,
    update: publish,
    publish: gitPackage => publish({ list: [], package: "C:/LitePlay/unity-package/package.json", gitPackage }),
    copy(selector) {
      element(selector).onclick();
      assert.equal(messages.at(-1).type, "copy");
      return messages.at(-1).text;
    },
  };
}

test("eye toggles the selected Windows editor without dropping its tab or stopping play", async () => {
  const ui = loadUI();
  const project = { path: "/A/Game", status: "playing", attached: true };
  const eye = ui.element("#editorWindow");
  ui.update({ list: [project] });
  await eye.onclick();
  ui.update({ list: [{ ...project, hidden: true }] });
  assert.equal(ui.element("nav").children.length, 1);
  assert.equal(eye["aria-pressed"], "true");
  await eye.onclick();
  assert.deepEqual(ui.messages.filter(m => !["rect","ready","select","snapshot"].includes(m.type))
    .map(m => [m.type, m.path]), [["hide",project.path],["show",project.path]]);
  ui.update({ externalView: true, list: [project] });
  assert.equal(eye.hidden, true);
});

test("refresh indicator follows compilation of the selected project only", () => {
  const ui = loadUI();
  const refresh = ui.element('[data-act="refresh"]');
  const update = status => ui.update({ list: [
    { path: "/Games/A", status }, { path: "/Games/B", status: "playing" },
  ] });
  update("ready");
  refresh.onclick();
  assert.equal(refresh["aria-busy"], "false");
  update("compiling");
  assert.equal(refresh["aria-busy"], "true");
  assert.equal(refresh.disabled, true);
  ui.element("nav").children[1].onclick();
  assert.equal(refresh["aria-busy"], "false");
  ui.element("nav").children[0].onclick();
  assert.equal(refresh["aria-busy"], "true");
  update("ready");
  assert.equal(refresh["aria-busy"], "false");
  assert.equal(refresh.disabled, false);
});

test("release copies only the pinned Git URL and keeps local installation available", () => {
  const ui = loadUI();
  const url = "https://github.com/example/LitePlay.git?path=/unity-package#v0.2.0";
  ui.publish(url);
  assert.equal(ui.element("#gitInstall").hidden, false);
  assert.equal(ui.copy("#quick"), url);
  assert.equal(ui.copy("#copyGit"), url);
  assert.match(ui.copy("#copy"), /Install package from disk/);
});

test("sample launch waits for the exact local path and starts it once", () => {
  const ui = loadUI();
  const sample = "D:/LitePlay/sample";
  const other = { path: "D:/Other/sample", status: "ready" };
  const state = status => ({sample, list: [other, { path: sample, status }]});
  ui.update(state("compiling"));
  assert.equal(ui.messages.filter(m => m.type === "play").length, 0);
  ui.update(state("ready"));
  ui.update(state("ready"));
  assert.deepEqual(ui.messages.filter(m => m.type === "select").map(m => m.path), [sample]);
  assert.equal(ui.messages.filter(m => m.type === "play").length, 1);
  ui.update({ ...state("ready"), sampleRequest: 2 });
  ui.update({ ...state("ready"), sampleRequest: 2 });
  assert.equal(ui.messages.filter(m => m.type === "play").length, 2);
});

test("an already running macOS sample is attached without restarting", () => {
  const ui = loadUI();
  const sample = "/dev/preview/sample";
  ui.update({ sample, externalView: true, list: [{ path: sample, status: "playing", attached: true }] });
  assert.equal(ui.messages.find(m => m.type === "select").explicitView, true);
  assert.equal(ui.messages.some(m => m.type === "play"), false);
  assert.match(ui.element("#hint").textContent, /Game View/);
});

test("local builds hide Git and copy the package path in the instructions", () => {
  const ui = loadUI();
  ui.publish(null);
  assert.equal(ui.element("#gitInstall").hidden, true);
  assert.match(ui.copy("#quick"), /C:\/LitePlay\/unity-package\/package.json/);
});

test("running projects show package status and drop previous offline selections", () => {
  const ui = loadUI();
  const installed = { path: "/Projects/A", status: "cli", packageInstalled: true };
  const missing = { path: "/Projects/B", status: "cli", packageInstalled: false };
  const active = { path: "/Projects/C", status: "paused" };
  const closed = { path: "/Projects/D", status: "offline" };
  ui.update({ list: [installed, missing, active, closed] });
  assert.equal(ui.element("#count").textContent, 3);
  const rows = () => ui.element("nav").children;
  assert.deepEqual(rows().map(b => b.children[1].textContent), ["설치됨","미설치","연결됨"]);
  assert.equal(ui.element("#name").textContent, "C");
  ui.update({ list: [installed, { ...active, status: "offline" }] });
  assert.equal(ui.element("#name").textContent, "A");
  assert.equal(ui.element("#quick").hidden, true);
  ui.update({ list: [{ ...installed, packageInstalled: false }] });
  assert.equal(rows()[0].dataset.package, "missing");
  ui.update({ list: [closed] });
  assert.equal(rows().length, 0);
  assert.equal(ui.element("#name").textContent, "LitePlay");
});

test("stage starts once and the central control follows the player state", () => {
  const ui = loadUI();
  const update = status => ui.update({ list: [{ path: "/Games/Test", status }] });
  update("ready");
  const start = ui.element("#start"), pause = ui.element('[data-act="pause"]');
  assert.equal(start.hidden, false);
  start.onclick();
  assert.equal(start.hidden, true);
  assert.equal(ui.messages.filter(m => m.type === "play").length, 1);
  update("playing");
  assert.equal(ui.element('[data-act="play"]').hidden, true);
  assert.equal(pause.hidden, false);
  pause.onclick();
  update("paused");
  assert.equal(pause.title, "재개");
  pause.onclick();
  assert.deepEqual(ui.messages.filter(m => ["pause", "resume"].includes(m.type)).map(m => m.type), ["pause", "resume"]);
});

test("update controls check once, target the selected project and support cancel", () => {
  const ui = loadUI();
  const updates = { version: "0.9.0", latest: "0.10.0", available: true, installed: true };
  const project = { path: "/A", status: "playing", packageVersion: "0.9.0", canUpdate: true };
  const show = () => ui.update({ list: [project], updates });
  show(); show();
  assert.equal(ui.messages.filter(m => m.type === "checkUpdates").length, 1);
  const app = ui.element("#updateApp"), pkg = ui.element("#updatePackage");
  assert.equal(app.hidden, false);
  assert.equal(pkg.hidden, false);
  pkg.onclick();
  assert.equal(ui.messages.at(-1).type, "updatePackage");
  assert.equal(ui.messages.at(-1).path, "/A");
  assert.equal(ui.messages.at(-1).version, "0.10.0");
  project.updateTarget = "0.10.0";
  show();
  assert.equal(app.disabled, true);
  pkg.onclick();
  assert.equal(ui.messages.at(-1).type, "cancelUpdate");
  project.submitted = true;
  show();
  assert.equal(pkg.disabled, true);
  project.updateTarget = "";
  project.packageVersion = "0.10.0";
  show();
  assert.equal(pkg.hidden, true);
  app.onclick();
  assert.equal(ui.messages.at(-1).type, "updateApp");
  assert.equal(ui.messages.at(-1).version, "0.10.0");
});

test("manual checks work with automatic checks off and local packages stay untouched", () => {
  const ui = loadUI();
  ui.element("#automatic").checked = false;
  ui.element("#automatic").onchange();
  ui.update({ list: [{ path: "/sample", status: "ready", packageVersion: "0.1.0", canUpdate: false }],
    updates: { version: "0.1.0", latest: "0.2.0", available: true, installed: false } });
  assert.equal(ui.messages.some(m => m.type === "checkUpdates"), false);
  assert.equal(ui.element("#updatePackage").hidden, true);
  assert.equal(ui.element("#updateApp").hidden, true);
  ui.element("#checkUpdates").onclick();
  assert.equal(ui.messages.at(-1).type, "checkUpdates");
});
