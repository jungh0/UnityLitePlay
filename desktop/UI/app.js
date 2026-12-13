const $ = (q) => document.querySelector(q);
const send = (type, data = {}) =>
  window.__TAURI__.core.invoke("dispatch", { message: { type, ...data } })
    .catch(error => {
      if (["checkUpdates","updatePackage","updateApp","cancelUpdate"].includes(type)) {
        updateError = String(error);
        renderUpdates();
        return false;
      }
      if (type === "hide" || type === "show") {
        $("#windowError").textContent = String(error);
        return false;
      }
      $("#result").textContent = String(error);
      $("#feedback").textContent = String(error);
      return false;
    });
let externalView = false, handledSample = 0;
const labels = {
  waiting: "연결 중",
  ready: "준비 완료",
  playing: "재생 중",
  paused: "일시 정지",
  compiling: "컴파일 중",
  error: "연결 오류",
};
let current = "",
  list = [],
  last = "",
  pending = 0;
const name = (p) => p.path.split(/[\\/]/).filter(Boolean).pop();
const size = () =>
  Number(localStorage.getItem("size:" + current)) === 1080 ? 1080 : 1920;
const stage = $("#stage"),
  nav = $("nav"),
  dialog = $("dialog");
nav.onwheel = e => {
  if (e.deltaX || e.ctrlKey || nav.scrollWidth <= nav.clientWidth) return;
  e.preventDefault();
  nav.scrollLeft += e.deltaY;
};
const diskInstructions = () => !$("#diskPath").value ? "" :
  "Unity Package Manager에서 + → Install package from disk를 선택하고 아래 파일을 여세요.\n" +
  $("#diskPath").value + "\n설치 후 이 폴더를 이동하거나 삭제하지 마세요.";
function bounds() {
  const r = stage.getBoundingClientRect(),
    px = (n) => Math.round(n * devicePixelRatio);
  send("rect", {
    x: px(r.x),
    y: px(r.y),
    w: px(r.width),
    h: px(r.height),
    blocked: dialog.open,
  });
}
new ResizeObserver(bounds).observe(stage);
addEventListener("resize", bounds);
function choose(path, explicitView = false) {
  $("#windowError").textContent = "";
  current = path;
  pending = 0;
  localStorage.setItem("last", path);
  send("select", { path, width: size(), explicitView });
  $("#feedback").textContent = "";
  render();
}
function packageState(p) {
  if (p.status === "waiting") return ["installed", "연결 중"];
  if (p.status !== "cli") return ["online", "연결됨"];
  if (p.packageInstalled === true) return ["installed", "설치됨"];
  if (p.packageInstalled === false) return ["missing", "미설치"];
  return ["unknown", "확인 필요"];
}
let updates = {}, updateError = "", previousMessage = "", noticeUntil = 0, nextCheck = 0;
const automatic = $("#automatic");
automatic.checked = localStorage.getItem("autoCheck") !== "off";
function checkUpdates() {
  if (updates.busy) return;
  updateError = "";
  nextCheck = Date.now() + 6 * 60 * 60 * 1000;
  send("checkUpdates");
}
automatic.onchange = () => {
  localStorage.setItem("autoCheck", automatic.checked ? "on" : "off");
  if (automatic.checked) checkUpdates();
};
$("#checkUpdates").onclick = checkUpdates;
function packageUpgrade(p) {
  if (!p || !updates.latest || !/^\d+\.\d+\.\d+$/.test(p.packageVersion)) return false;
  const old = p.packageVersion.split(".").map(Number);
  const diff = updates.latest.split(".").map((n,i) => Number(n) - old[i]);
  return diff.find(n => n !== 0) > 0;
}
function renderUpdates() {
  const p = list.find(x => x.path === current);
  const app = $("#updateApp"), pkg = $("#updatePackage");
  const waiting = p?.updateTarget && !p.submitted;
  const active = list.some(x => x.updateTarget);
  app.hidden = !updates.available || !updates.installed;
  app.disabled = !!updates.busy || active;
  app.title = active ? "패키지 작업 완료 후 앱 업데이트 가능" :
    `앱 ${updates.version} → ${updates.latest} 업데이트 후 재시작`;
  pkg.hidden = !(p?.canUpdate && packageUpgrade(p)) && !p?.updateTarget;
  pkg.disabled = !!updates.busy || (!!p?.updateTarget && !waiting);
  $("#packageAction").textContent = waiting ? "대기 취소" : "패키지";
  pkg.title = waiting ? "패키지 업데이트 대기 취소" :
    `${p ? name(p) : ""} · 패키지 ${p?.packageVersion} → ${updates.latest} 업데이트`;
  $("#checkUpdates").disabled = !!updates.busy;
  const local = p?.packageVersion && !p.canUpdate;
  $("#versions").textContent = [
    updates.version && "앱 " + updates.version,
    p && name(p) + " 패키지 " + (p.packageVersion || "확인 대기"),
    updates.latest && "최신 " + updates.latest,
  ].filter(Boolean).join("  ·  ");
  const progress = updates.busy === "download" ? "앱 다운로드 및 검증 중…" :
    updates.busy === "check" ? "새 버전 확인 중…" : "";
  const info = updates.available && !updates.installed ? "앱 " + updates.latest + " 출시 · 배포 ZIP에서 업데이트" :
    local && packageUpgrade(p) ? "패키지 " + updates.latest + " 출시 · 수동 설치 필요" : "";
  const message = updateError || progress || p?.updateMessage || updates.error || info;
  const tip = [
    updates.available && !updates.installed && "앱 교체는 배포 ZIP에서만 가능합니다.",
    local && "공식 Git 설치만 패키지 업데이트를 지원합니다.",
    (!app.hidden || !pkg.hidden) && "창을 닫고 상단의 업데이트 버튼을 누르세요.",
  ].filter(Boolean).join(" ");
  $("#updateResult").textContent = [message,tip].filter(Boolean).join(" ") || (updates.latest ? "확인 완료" : "");
  if (message !== previousMessage) {
    noticeUntil = Date.now() + 8000;
    previousMessage = message;
  }
  const notice = $("#updateNotice");
  notice.textContent = (updates.busy === "download" || p?.updateTarget || Date.now() < noticeUntil) &&
    updates.busy !== "check" ? message : "";
  notice.title = message;
}
$("#updateApp").onclick = () => {
  updateError = "";
  $("#updateApp").disabled = true;
  send("updateApp", {version: updates.latest});
};
$("#updatePackage").onclick = () => {
  const p = list.find(x => x.path === current);
  if (!p) return;
  updateError = "";
  $("#updatePackage").disabled = true;
  send(p.updateTarget && !p.submitted ? "cancelUpdate" : "updatePackage", {path: p.path, version: updates.latest});
};
function render() {
  renderUpdates();
  const p = list.find((p) => p.path === current);
  const eye = $("#editorWindow");
  eye.hidden = externalView || !p;
  if (!eye.hidden) {
    const label = name(p) + (p.hidden ? " · Unity 창 다시 표시" : " · Unity 창 숨기기");
    if (eye.title !== label) {
      eye.title = label;
      eye.setAttribute("aria-label", label);
      eye.setAttribute("aria-pressed", !!p.hidden);
    }
  }
  const key = JSON.stringify(list.map(p => p.path));
  if (last !== key) {
    last = key;
    $("#count").textContent = list.length;
    nav.replaceChildren(
      ...list.map((x) => {
        const b = document.createElement("button");
        const title = document.createElement("span");
        title.textContent = name(x);
        const badge = document.createElement("small");
        b.append(title, badge);
        b.onclick = () => {
          const project = list.find(item => item.path === x.path);
          if (project) choose(project.path, ["playing", "paused"].includes(project.status));
        };
        return b;
      }),
    );
  }
  list.forEach((x, i) => {
    const b = nav.children[i], [state, text] = packageState(x);
    b.dataset.upgrade = String(packageUpgrade(x));
    const title = [x.path, "LitePlay 패키지 " + text, labels[x.status]].filter(Boolean).join(" · ");
    if (b.title !== title) b.title = title;
    if (b.dataset.package !== state) b.dataset.package = state;
    if (b.children[1].textContent !== text) b.children[1].textContent = text;
    const selected = x === p;
    if (selected !== (b.className === "active")) {
      b.className = selected ? "active" : "";
      b.setAttribute("aria-current", selected);
      if (selected) b.scrollIntoView({ inline: "nearest", block: "nearest" });
    }
  });
  const live = ["ready", "playing", "paused"].includes(p?.status),
    playing = ["playing", "paused"].includes(p?.status);
  if (playing) pending = 0;
  const waiting = Date.now() < pending;
  $("#name").textContent = p ? name(p) : "LitePlay";
  $("#status").textContent = waiting ? "시작 중" : p?.status === "cli"
    ? "패키지 " + packageState(p)[1] : labels[p?.status] || "";
  $("#scene").textContent = p?.scene || "";
  $("#stats").textContent = playing
    ? (p.attached && p.width ? p.width + " × " + p.height + " · " : "") +
      p.fps +
      " FPS"
    : "";
  $("#input").textContent = p?.attached ? (externalView ? "Unity · 별도 창" : "Game View") : "";
  $("#quick").hidden = p?.status !== "cli" || p.packageInstalled === true || (!$("#gitUrl").value && !$("#diskPath").value);
  $("#connect").hidden = !playing || p.attached;
  $("#start").hidden = waiting || p?.status !== "ready";
  const hint = stageHint(p, waiting, playing);
  if ($("#hint").textContent !== hint) $("#hint").textContent = hint;
  for (const b of document.querySelectorAll("[data-width]")) {
    b.disabled = !p;
    b.setAttribute("aria-pressed", Number(b.dataset.width) === size());
    b.onclick = () => {
      localStorage.setItem("size:" + current, b.dataset.width);
      choose(current, playing);
    };
  }
  stage.classList.toggle("portrait", size() === 1080);
  for (const b of document.querySelectorAll("[data-act]")) {
    const a = b.dataset.act;
    if (a === "play") b.hidden = playing;
    if (a === "pause") b.hidden = !playing;
    if (a === "refresh") {
      const compiling = p?.status === "compiling";
      b.setAttribute("aria-busy", compiling);
      b.title = compiling ? labels.compiling : "Unity 변경 반영";
      b.setAttribute("aria-label", b.title);
    }
    b.disabled =
      waiting ||
      !live ||
      (a === "play" && playing) ||
      (["pause", "stop"].includes(a) && !playing);
    if (a === "pause") {
      b.title = p?.status === "paused" ? "재개" : "일시 정지";
      b.setAttribute("aria-label", b.title);
      b.dataset.original ||= b.innerHTML;
      const icon =
        p?.status === "paused"
          ? $('[data-act="play"]').innerHTML
          : b.dataset.original;
      if (b.innerHTML !== icon) b.innerHTML = icon;
    }
    b.onclick = () => {
      if (a === "play") pending = Date.now() + 20000;
      send(a === "pause" && p.status === "paused" ? "resume" : a);
      render();
    };
  }
  const logs = $("#logs"),
    text = (p?.logs || []).join("\n");
  if (logs.textContent !== text) {
    logs.textContent = text;
    logs.scrollTop = logs.scrollHeight;
  }
  $("#errors").textContent = /^(Exception|Error|Assert)/m.test(text) ? "●" : "";
  bounds();
}
function stageHint(p, waiting, playing) {
  if (!p) return "Unity에서 프로젝트를 열어 주세요";
  if (waiting) return "재생 시작 중…";
  if (p.error) return p.error;
  if (playing && !p.attached) return "게임 연결";
  if (externalView && p.attached) return "Unity Game View 창에서 직접 조작하세요.";
  if (playing || p.status === "ready") return "";
  if (p.status !== "cli") return labels[p.status] || "";
  if (p.packageInstalled === true) return "연결 대기 중 · Unity 컴파일 상태를 확인하세요";
  if (p.packageInstalled === false) return "LitePlay 패키지 미설치";
  return "패키지 설치 확인 필요";
}
function publish(data) {
  updates = data.updates || {};
  if (automatic.checked && data.updates && Date.now() >= nextCheck) checkUpdates();
  externalView = data.externalView;
  list = data.list.filter(p => p.status !== "offline");
  if (current && !list.some(p => p.path === current)) {
    current = "";
    pending = 0;
    $("#feedback").textContent = "";
  }
  const git = data.gitPackage || "";
  $("#gitInstall").hidden = !git;
  if ($("#gitUrl").value !== git) $("#gitUrl").value = git;
  $("#quickLabel").textContent = git ? "Git URL 복사" : "설치 안내 복사";
  $("#diskInstall").hidden = !data.package;
  if ($("#diskPath").value !== (data.package || "")) $("#diskPath").value = data.package || "";
  $("#doc").disabled = !git && !data.package;
  const request = data.sampleRequest ?? 1;
  if (data.sample && request > handledSample) {
    const lab = list.find(p => p.path.toLowerCase() === data.sample.toLowerCase());
    if (lab && ["ready", "playing", "paused"].includes(lab.status)) {
      handledSample = request;
      choose(lab.path, lab.status !== "ready");
      if (lab.status === "ready") $('[data-act="play"]').click();
    } else render();
  } else if (!current && list.length) {
    const first =
      list.find(
        (p) =>
          p.path === localStorage.getItem("last"),
      ) ||
      list.find((p) => p.status !== "cli") ||
      list[0];
    choose(first.path);
  } else render();
}
$("#editorWindow").onclick = async () => {
  const p = list.find(item => item.path === current);
  if (!p || externalView) return;
  $("#windowError").textContent = "";
  $("#editorWindow").disabled = true;
  const result = await send(p.hidden ? "show" : "hide", { path: p.path });
  if (result !== false) {
    const data = await send("snapshot");
    if (data) publish(data);
  }
  $("#editorWindow").disabled = false;
};
$("#start").onclick = () => $('[data-act="play"]').click();
$("#connect").onclick = () => choose(current, true);
$("#doc").onclick = () => {
  $("#result").textContent = $("#gitResult").textContent = "";
  dialog.showModal();
  bounds();
};
dialog.onclose = bounds;
for (const id of ["quick", "copy", "copyGit"])
  $("#" + id).onclick = async () => {
    const git = id !== "copy" && $("#gitUrl").value;
    if (await send("copy", { text: git || diskInstructions() }) === false) return;
    $(id === "quick" ? "#feedback" : git ? "#gitResult" : "#result").textContent = "복사 완료";
  };
$("#clear").onclick = () => send("clear");
function expand(wide) {
  document.body.classList.toggle("wide", wide);
  $("#full").setAttribute("aria-pressed", wide);
  $("#full").title = wide ? "확대 해제 (Esc)" : "화면 확대";
  $("#full").setAttribute("aria-label", $("#full").title);
  bounds();
}
$("#full").onclick = () => expand(!document.body.classList.contains("wide"));
addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !dialog.open) expand(false);
});
$("#toggle").onclick = () => {
  if (document.body.classList.contains("wide")) {
    $("#logs").hidden = true;
    expand(false);
  }
  const l = $("#logs");
  l.hidden = !l.hidden;
  $("#clear").hidden = l.hidden;
  $("#toggle").setAttribute("aria-expanded", !l.hidden);
  l.scrollTop = l.scrollHeight;
  bounds();
};
async function poll(type) {
  const data = await send(type);
  if (data) publish(data);
  setTimeout(() => poll("snapshot"), 500);
}
poll("ready");
