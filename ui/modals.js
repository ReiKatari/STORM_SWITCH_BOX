// All interactive modal tools: RuTracker Downloader, RomFS Inspector, Control/Icon Studio,
// Direct Console Sender (HTTP Range + QR + FTP), Library Auditor, Multi-Cartridge XCI, Error Codes.
window.StormModals = (function () {
  function openModal(title, html) {
    document.getElementById("modalTitle").textContent = title;
    document.getElementById("modalBody").innerHTML = html;
    document.getElementById("modalBackdrop").classList.remove("hidden");
  }
  function closeModal() {
    document.getElementById("modalBackdrop").classList.add("hidden");
  }

  async function openRuTracker() {
    openModal("RuTracker and Cloud Downloader", `
      <div class="toolbar">
        <input class="input search" id="rtQuery" placeholder="Zelda, Mario, Xenoblade..." style="flex:1"/>
        <button class="btn primary" id="rtSearchBtn">Search</button>
        <button class="btn" id="rtCloudBtn">Resolve Cloud Link</button>
        <button class="btn" id="rtTurnstileBtn">Cloudflare Check</button>
      </div>
      <div id="rtCloudRes" class="game-sub"></div>
      <div class="table-wrap" style="max-height:52vh">
        <table class="data-table">
          <thead><tr><th>Title</th><th>TID</th><th>Ver</th><th>Seeds</th><th>Size</th><th></th></tr></thead>
          <tbody id="rtTbody"></tbody>
        </table>
      </div>`);
    const run = async () => {
      const q = document.getElementById("rtQuery").value;
      const r = await window.ipc("rutracker_search", { query: q });
      const hits = (r.data && r.data.hits) || [];
      document.getElementById("rtTbody").innerHTML = hits.map(t => `
        <tr>
          <td>${esc(t.title)}</td>
          <td class="mono nowrap">${esc(t.title_id)}</td>
          <td class="nowrap">${esc(t.display_version)}</td>
          <td class="nowrap">${t.seeds}</td>
          <td class="nowrap">${fmtSize(t.size_bytes)}</td>
          <td class="nowrap"><button class="chip-btn" data-dl-hash="${esc(t.info_hash)}" data-dl-title="${esc(t.title)}">Download</button></td>
        </tr>`).join("") || `<tr><td colspan="6" class="empty-state">No matches</td></tr>`;
      document.querySelectorAll("[data-dl-hash]").forEach(b => b.onclick = async () => {
        const res = await window.ipc("rutracker_download", { infoHash: b.dataset.dlHash, title: b.dataset.dlTitle });
        document.getElementById("rtCloudRes").textContent = res.ok ? `Started download: ${b.dataset.dlTitle}` : `Error: ${res.error}`;
      });
    };
    document.getElementById("rtSearchBtn").onclick = run;
    document.getElementById("rtQuery").onkeydown = e => { if (e.key === "Enter") run(); };
    document.getElementById("rtCloudBtn").onclick = async () => {
      const u = prompt("Paste Yandex.Disk / Google Drive / PixelDrain / Dropbox / MediaFire URL:");
      if (!u) return;
      const r = await window.ipc("resolve_cloud", { url: u });
      document.getElementById("rtCloudRes").textContent = r.ok ? ("Direct URL: " + r.data.directUrl) : ("Error: " + r.error);
    };
    document.getElementById("rtTurnstileBtn").onclick = () => window.ipc("open_turnstile", { url: "https://rutracker.org/forum/tracker.php?f=1605" });
    run();
  }

  async function openInspector(defaultPath) {
    openModal("Virtual RomFS and ExeFS Inspector", `
      <div class="toolbar">
        <input class="input" id="inspPath" value="${esc(defaultPath || "")}" placeholder="Path to NSP / NSZ / XCI / XCZ / NUP / 3DS / CIA" style="flex:1"/>
        <button class="btn primary" id="inspGo">Inspect</button>
      </div>
      <pre class="log-view" id="inspOut" style="max-height:58vh;overflow:auto">Enter a container path and click Inspect.</pre>`);
    const go = async () => {
      const p = document.getElementById("inspPath").value.trim();
      if (!p) return;
      const r = await window.ipc("inspect_romfs", { path: p });
      document.getElementById("inspOut").textContent = r.ok ? JSON.stringify(r.data, null, 2) : ("Error: " + r.error);
    };
    document.getElementById("inspGo").onclick = go;
    if (defaultPath) go();
  }

  function openControlStudio(defaultPath) {
    openModal("NACP / SMDH and Icon Studio (In-Place)", `
      <div class="set-card">
        <div class="set-row"><label>Input File</label><input class="input" id="csIn" value="${esc(defaultPath || "")}" style="flex:1"/></div>
        <div class="set-row"><label>Output File</label><input class="input" id="csOut" value="${esc(defaultPath || "")}" style="flex:1"/></div>
        <div class="set-row"><label>Title (EN)</label><input class="input" id="csEn" style="flex:1"/></div>
        <div class="set-row"><label>Title (RU)</label><input class="input" id="csRu" style="flex:1"/></div>
        <div class="set-row"><label>Publisher</label><input class="input" id="csPub" style="flex:1"/></div>
        <button class="btn primary" id="csApply">Apply In-Place Patch</button>
        <div id="csStatus" class="game-sub"></div>
      </div>`);
    document.getElementById("csApply").onclick = async () => {
      const r = await window.ipc("patch_control_inplace", {
        inputPath: document.getElementById("csIn").value.trim(),
        outputPath: document.getElementById("csOut").value.trim(),
        titleEn: document.getElementById("csEn").value.trim(),
        titleRu: document.getElementById("csRu").value.trim(),
        publisher: document.getElementById("csPub").value.trim(),
      });
      document.getElementById("csStatus").textContent = r.ok ? "Patched successfully without rebuilding Program NCA!" : ("Error: " + r.error);
    };
  }

  function openSender() {
    openModal("Direct Console Sender (DBI / Tinfoil / FBI QR / FTP)", `
      <div class="set-card">
        <div class="set-row"><label>File Path</label><input class="input" id="sndPath" style="flex:1"/></div>
        <div class="set-row"><label>HTTP Port</label><input class="input" id="sndPort" type="number" value="8765" style="width:120px"/>
          <button class="btn primary" id="sndStart">Start HTTP / QR</button>
          <button class="btn danger" id="sndStop">Stop Server</button>
        </div>
        <div id="sndInfo" class="game-sub"></div>
        <div id="sndQr" style="text-align:center"></div>
      </div>
      <div class="set-card">
        <h4>LAN FTP Upload (3DS / Switch)</h4>
        <div class="set-row">
          <input class="input" id="ftpHost" placeholder="192.168.1.x"/>
          <input class="input" id="ftpPort" type="number" value="5000" style="width:90px"/>
          <input class="input" id="ftpRemote" value="/switch/game.nsp" style="flex:1"/>
          <button class="btn accent" id="ftpSend">Upload</button>
        </div>
      </div>`);
    document.getElementById("sndStart").onclick = async () => {
      const p = document.getElementById("sndPath").value.trim();
      const port = parseInt(document.getElementById("sndPort").value, 10) || 8765;
      const r = await window.ipc("start_console_sender", { paths: p ? [p] : [], port });
      if (r.ok) {
        document.getElementById("sndInfo").textContent = `Serving at http://${r.data.ip}:${r.data.port}/ (${r.data.files.length} files)`;
        document.getElementById("sndQr").innerHTML = r.data.qrSvg || "";
      } else {
        document.getElementById("sndInfo").textContent = "Error: " + r.error;
      }
    };
    document.getElementById("sndStop").onclick = async () => {
      await window.ipc("stop_console_sender", {});
      document.getElementById("sndInfo").textContent = "Server stopped.";
      document.getElementById("sndQr").innerHTML = "";
    };
    document.getElementById("ftpSend").onclick = async () => {
      const r = await window.ipc("ftp_upload", {
        host: document.getElementById("ftpHost").value.trim(),
        port: parseInt(document.getElementById("ftpPort").value, 10) || 5000,
        remotePath: document.getElementById("ftpRemote").value.trim(),
        localPath: document.getElementById("sndPath").value.trim(),
      });
      document.getElementById("sndInfo").textContent = r.ok ? "FTP upload complete." : ("FTP error: " + r.error);
    };
  }

  async function openAuditor() {
    openModal("Library Auditor", `<div id="audOut" class="game-sub">Scanning configured catalog folders...</div>`);
    const r = await window.ipc("audit_library", {});
    const list = r.data || [];
    document.getElementById("audOut").innerHTML = list.length ? `
      <table class="data-table"><thead><tr><th>Category</th><th>File</th><th>Detail</th><th>Est. Savings</th></tr></thead>
      <tbody>${list.map(f => `<tr><td><span class="badge warn">${esc(f.category)}</span></td><td>${esc(f.path)}</td><td>${esc(f.detail)}</td><td>${fmtSize(f.est_savings)}</td></tr>`).join("")}</tbody></table>`
      : `<div class="empty-state">No issues found (add folders in Information / Catalog first).</div>`;
  }

  function openMultiCart() {
    openModal("Multi-Game Cartridge XCI Builder", `
      <div class="set-card">
        <label>Input NSP/XCI paths (one per line)</label>
        <textarea class="input" id="mcInputs" style="height:120px;padding:8px"></textarea>
        <div class="set-row"><label>Output XCI</label><input class="input" id="mcOut" style="flex:1" placeholder="multi_cart.xci"/></div>
        <button class="btn primary" id="mcBuild">Build Multi-Game XCI</button>
        <div id="mcStatus" class="game-sub"></div>
      </div>`);
    document.getElementById("mcBuild").onclick = async () => {
      const paths = document.getElementById("mcInputs").value.split(/\r?\n/).map(s => s.trim()).filter(Boolean);
      const out = document.getElementById("mcOut").value.trim();
      const r = await window.ipc("build_multicart", { paths, outputPath: out });
      document.getElementById("mcStatus").textContent = r.ok ? `Built XCI with ${r.data.entries} entries.` : ("Error: " + r.error);
    };
  }

  async function openErrorCodes() {
    openModal("Switch and Atmosphere Error Codes (2xxx-xxxx)", `
      <input class="input" id="ecSearch" placeholder="2002-4153, FS, Atmosphere..."/>
      <div class="table-wrap" style="max-height:55vh"><table class="data-table"><thead><tr><th>Code</th><th>Category</th><th>Description</th></tr></thead><tbody id="ecBody"></tbody></table></div>`);
    const load = async () => {
      const r = await window.ipc("error_codes", { query: document.getElementById("ecSearch").value });
      document.getElementById("ecBody").innerHTML = (r.data || []).map(x => `<tr><td class="mono">${esc(x.code)}</td><td><span class="badge">${esc(x.category)}</span></td><td>${esc(x.description)}</td></tr>`).join("");
    };
    document.getElementById("ecSearch").oninput = load;
    load();
  }

  function esc(s) {
    return String(s || "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  }
  function fmtSize(bytes) {
    const b = Number(bytes || 0);
    if (b >= 1073741824) return (b / 1073741824).toFixed(2) + " GB";
    if (b >= 1048576) return (b / 1048576).toFixed(2) + " MB";
    if (b >= 1024) return (b / 1024).toFixed(1) + " KB";
    return b + " B";
  }

  return { openModal, closeModal, openRuTracker, openInspector, openControlStudio, openSender, openAuditor, openMultiCart, openErrorCodes, esc, fmtSize };
})();
