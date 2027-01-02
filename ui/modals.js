/* STORM SWITCH BOX 11.0.0 - Styled Modals, Custom Select Portal, Unified Context Menu, FocusTrap, Esc LIFO Stack, RuTracker, Studio, Inspector, Sender, Auditor */
(function () {
  "use strict";

  const ico = (name, cls) => window.StormIcons ? window.StormIcons.get(name, cls) : "";
  const fmtBytes = (b) => {
    const n = Number(b || 0);
    if (n <= 0) return "0 B";
    const u = ["B", "KB", "MB", "GB", "TB"];
    const i = Math.min(u.length - 1, Math.floor(Math.log(n) / Math.log(1024)));
    return (n / Math.pow(1024, i)).toFixed(i === 0 ? 0 : 2) + " " + u[i];
  };
  const fmtSpeed = (bps) => (Number(bps || 0) > 0 ? fmtBytes(bps) + "/s" : "0 B/s");
  const debounce = (fn, ms) => {
    let t = null;
    return function (...args) {
      if (t) clearTimeout(t);
      t = setTimeout(() => { t = null; fn.apply(this, args); }, ms);
    };
  };
  const bindMediaDropZone = (el, inputEl, exts, onFilePreview) => {
    if (!el || !inputEl) return;
    el.addEventListener("dragenter", (e) => { e.preventDefault(); e.stopPropagation(); el.classList.add("drop-active"); });
    el.addEventListener("dragover", (e) => { e.preventDefault(); e.stopPropagation(); el.classList.add("drop-active"); });
    el.addEventListener("dragleave", (e) => {
      if (!el.contains(e.relatedTarget)) el.classList.remove("drop-active");
    });
    el.addEventListener("drop", (e) => {
      e.preventDefault();
      e.stopPropagation();
      el.classList.remove("drop-active");
      const ov = document.getElementById("dragOverlay");
      if (ov) ov.classList.add("hidden");
      const f = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
      if (!f) return;
      const name = String(f.path || f.name || "");
      const ext = name.includes(".") ? name.split(".").pop().toLowerCase() : "";
      if (exts.length && !exts.includes(ext)) {
        const app = window.STORM_APP;
        if (app) app.toast("warn", `.${exts.join(", .")}`);
        return;
      }
      if (f.path) {
        inputEl.value = f.path;
        inputEl.dispatchEvent(new Event("input", { bubbles: true }));
        inputEl.dispatchEvent(new Event("change", { bubbles: true }));
      } else if (typeof FileReader === "function") {
        // WebView2 drag-and-drop fallback: attach FileReader data URL directly so image/cover drops succeed
        const frFallback = new FileReader();
        frFallback.onload = () => {
          if (typeof frFallback.result === "string") {
            inputEl.value = frFallback.result;
            inputEl.dispatchEvent(new Event("input", { bubbles: true }));
            inputEl.dispatchEvent(new Event("change", { bubbles: true }));
            if (onFilePreview) onFilePreview(frFallback.result, name);
          }
        };
        frFallback.onerror = (err) => { console.debug("FileReader fallback error", err); };
        frFallback.readAsDataURL(f);
        return;
      }
      if (onFilePreview && typeof FileReader === "function") {
        const fr = new FileReader();
        fr.onload = () => { if (typeof fr.result === "string") onFilePreview(fr.result, name); };
        fr.onerror = (err) => { console.debug("FileReader preview error", err); };
        fr.readAsDataURL(f);
      }
    });
  };
  const tr = (key, ruFallback, enFallback) => {
    const app = window.STORM_APP;
    if (app && typeof app.t === "function") {
      const val = app.t(key);
      if (val && val !== key) return val;
    }
    const isRu = app && typeof app.lang === "function" && app.lang() === "ru";
    return isRu ? ruFallback : enFallback;
  };

  // Unified Global Esc / Android Back LIFO Stack (DEF-047: delegates strictly to StormModalStack)
  const StormEscStack = (function () {
    const stack = [];
    function notifySnap() {
      const app = window.STORM_APP;
      if (app && typeof app.syncWinMaxBtnRect === "function") app.syncWinMaxBtnRect();
    }
    function push(id, closeFn) {
      pop(id, true);
      stack.push({ id, closeFn });
      if (window.StormModalStack && typeof window.StormModalStack.push === "function") {
        window.StormModalStack.push(id, () => {
          pop(id, true);
          try { if (typeof closeFn === "function") closeFn(); } catch (err) { console.debug("ModalStack close error", err); }
          notifySnap();
        });
      }
      notifySnap();
    }
    function pop(id, silent) {
      for (let i = stack.length - 1; i >= 0; i--) {
        if (stack[i].id === id) {
          stack.splice(i, 1);
          break;
        }
      }
      if (!silent && window.StormModalStack && typeof window.StormModalStack.remove === "function") {
        window.StormModalStack.remove(id);
      }
      if (!silent) notifySnap();
    }
    function closeTop() {
      if (window.StormModalStack && typeof window.StormModalStack.popTop === "function" && window.StormModalStack.peek && window.StormModalStack.peek()) {
        const res = window.StormModalStack.popTop();
        notifySnap();
        return !!res;
      }
      if (!stack.length) return false;
      const top = stack.pop();
      try { if (top && typeof top.closeFn === "function") top.closeFn(); } catch (err) { console.debug("EscStack close error", err); }
      notifySnap();
      return true;
    }
    function hasAny() {
      if (window.StormModalStack && typeof window.StormModalStack.peek === "function" && window.StormModalStack.peek()) return true;
      return stack.length > 0;
    }
    function size() {
      if (window.StormModalStack && typeof window.StormModalStack.getStack === "function") {
        const ms = window.StormModalStack.getStack();
        if (Array.isArray(ms) && ms.length > 0) return ms.length;
      }
      return stack.length;
    }
    return { push, pop, closeTop, hasAny, size };
  })();

  // Reusable WCAG Keyboard Focus Trap with Focus Restoration (P1-018)
  const StormFocusTrap = (function () {
    const traps = new WeakMap();
    const FOCUSABLE_SEL = 'button:not([disabled]):not([tabindex="-1"]), [href], input:not([disabled]):not([type="hidden"]):not([tabindex="-1"]), select:not([disabled]):not([tabindex="-1"]), textarea:not([disabled]):not([tabindex="-1"]), [tabindex]:not([tabindex="-1"])';
    function getFocusables(el) {
      return Array.from(el.querySelectorAll(FOCUSABLE_SEL)).filter((node) => {
        if (node.offsetParent === null && getComputedStyle(node).position !== "fixed") return false;
        return !node.closest(".hidden");
      });
    }
    function attach(container) {
      if (!container) return;
      detach(container, true);
      const prevFocus = document.activeElement;
      const onKeyDown = (ev) => {
        if (ev.key !== "Tab") return;
        const nodes = getFocusables(container);
        if (!nodes.length) return;
        const first = nodes[0];
        const last = nodes[nodes.length - 1];
        if (ev.shiftKey) {
          if (document.activeElement === first || !container.contains(document.activeElement)) {
            ev.preventDefault();
            last.focus();
          }
        } else {
          if (document.activeElement === last || !container.contains(document.activeElement)) {
            ev.preventDefault();
            first.focus();
          }
        }
      };
      container.addEventListener("keydown", onKeyDown);
      traps.set(container, { onKeyDown, prevFocus });
      setTimeout(() => {
        if (!container.contains(document.activeElement)) {
          const nodes = getFocusables(container);
          if (nodes.length) {
            try { nodes[0].focus(); } catch (err) { console.debug("FocusTrap initial focus failed", err); }
          }
        }
      }, 20);
    }
    function detach(container, skipRestore) {
      if (!container) return;
      const info = traps.get(container);
      if (!info) return;
      container.removeEventListener("keydown", info.onKeyDown);
      traps.delete(container);
      if (!skipRestore && info.prevFocus && document.contains(info.prevFocus) && typeof info.prevFocus.focus === "function") {
        try { info.prevFocus.focus(); } catch (err) { console.debug("FocusTrap restore focus failed", err); }
      }
    }
    return { attach, detach };
  })();

  // Web Audio gentle chime (zero external audio files, respects EnableSoundNotifications)
  function playChime() {
    try {
      const ctx = new (window.AudioContext || window.webkitAudioContext)();
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(587.33, ctx.currentTime);
      osc.frequency.exponentialRampToValueAtTime(880, ctx.currentTime + 0.12);
      gain.gain.setValueAtTime(0.06, ctx.currentTime);
      gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.35);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start();
      osc.stop(ctx.currentTime + 0.36);
    } catch (err) { console.debug("Audio chime unavailable", err); }
  }

  // Custom Centered Modal Select Portal (Laws #50 and #55)
  let _lastSelectTrigger = null;
  function closeSelectMenu() {
    const old = document.getElementById("stormSelectPortal");
    if (old) {
      StormFocusTrap.detach(old, true);
      old.remove();
    }
    StormEscStack.pop("selectPortal");
    document.querySelectorAll(".storm-select-trigger.open").forEach((t) => {
      t.classList.remove("open");
      t.setAttribute("aria-expanded", "false");
    });
    if (_lastSelectTrigger && document.contains(_lastSelectTrigger)) {
      try { _lastSelectTrigger.focus(); } catch (err) { console.debug("Select restore focus failed", err); }
    }
    _lastSelectTrigger = null;
  }

  function openSelectMenu(sel, trigger) {
    const app = window.STORM_APP;
    const wasOpen = trigger.classList.contains("open");
    closeSelectMenu();
    if (wasOpen || sel.disabled) return;
    trigger.classList.add("open");

    const portal = document.createElement("div");
    portal.id = "stormSelectPortal";
    portal.className = "ss-portal";

    const card = document.createElement("div");
    card.className = "ss-menu";
    card.setAttribute("role", "dialog");
    card.setAttribute("aria-modal", "true");

    let headTitle = app ? app.t("select_option_title") : "Select option";
    const block = sel.closest(".setting-row, .field-block");
    if (block) {
      const lbl = block.querySelector("label, .field-label");
      if (lbl && lbl.textContent.trim()) headTitle = lbl.textContent.trim();
    } else if (sel.getAttribute("aria-label")) {
      headTitle = sel.getAttribute("aria-label");
    } else if (sel.title) {
      headTitle = sel.title;
    }

    const head = document.createElement("div");
    head.className = "ss-head";
    const hTitle = document.createElement("span");
    hTitle.className = "ss-head-title";
    hTitle.textContent = headTitle;
    const hClose = document.createElement("button");
    hClose.type = "button";
    hClose.className = "storm-sq-btn storm-sq-sm storm-sq-close";
    hClose.setAttribute("aria-label", app ? app.t("btn_close") : "Close");
    hClose.innerHTML = ico("close");
    hClose.onclick = (ev) => { ev.stopPropagation(); closeSelectMenu(); };
    head.appendChild(hTitle);
    head.appendChild(hClose);
    card.appendChild(head);

    if ((sel.options || []).length > 5) {
      const searchInp = document.createElement("input");
      searchInp.type = "search";
      searchInp.className = "storm-sel-search";
      searchInp.placeholder = tr("search_ph", "Поиск...", "Search...");
      searchInp.setAttribute("aria-label", tr("search_ph", "Поиск...", "Search..."));
      searchInp.addEventListener("input", () => {
        const q = searchInp.value.trim().toLowerCase();
        listWrap.querySelectorAll(".ss-item").forEach((b) => {
          const match = !q || (b.textContent || "").toLowerCase().includes(q);
          b.style.display = match ? "" : "none";
        });
      });
      card.appendChild(searchInp);
    }

    const listWrap = document.createElement("div");
    listWrap.className = "ss-list";
    listWrap.setAttribute("role", "listbox");

    function setOptLabel(el, opt) {
      el.innerHTML = "";
      if (!opt) return;
      if (opt.dataset && opt.dataset.icon) {
        const icWrap = document.createElement("span");
        icWrap.style.display = "inline-flex";
        icWrap.style.alignItems = "center";
        icWrap.style.flexShrink = "0";
        icWrap.innerHTML = ico(opt.dataset.icon);
        el.appendChild(icWrap);
      }
      const txt = document.createElement("span");
      txt.textContent = opt.textContent || "";
      txt.style.overflow = "hidden";
      txt.style.textOverflow = "ellipsis";
      el.appendChild(txt);
    }

    Array.from(sel.options || []).forEach((opt) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "ss-item" + (opt.value === sel.value ? " active" : "");
      btn.disabled = opt.disabled;
      if (opt.dataset.fontFamily) btn.style.fontFamily = opt.dataset.fontFamily;
      const sq = document.createElement("span");
      sq.className = "ss-mark";
      btn.appendChild(sq);
      if (opt.dataset && opt.dataset.icon) {
        const icWrap = document.createElement("span");
        icWrap.style.display = "inline-flex";
        icWrap.style.alignItems = "center";
        icWrap.style.flexShrink = "0";
        icWrap.innerHTML = ico(opt.dataset.icon);
        btn.appendChild(icWrap);
      }
      const lbl = document.createElement("span");
      lbl.textContent = opt.textContent || "";
      btn.appendChild(lbl);
      btn.onclick = (ev) => {
        ev.stopPropagation();
        if (opt.disabled) return;
        sel.value = opt.value;
        const tLbl = trigger.querySelector(".ss-trig-label");
        if (tLbl) setOptLabel(tLbl, opt);
        closeSelectMenu();
        sel.dispatchEvent(new Event("change", { bubbles: true }));
      };
      listWrap.appendChild(btn);
    });

    card.appendChild(listWrap);
    portal.appendChild(card);

    let downOnPortal = false;
    portal.addEventListener("pointerdown", (ev) => { downOnPortal = (ev.target === portal); });
    portal.addEventListener("click", (ev) => {
      if (downOnPortal && ev.target === portal) closeSelectMenu();
      downOnPortal = false;
    });
    _lastSelectTrigger = trigger;
    trigger.setAttribute("aria-expanded", "true");
    card.addEventListener("keydown", (ev) => {
      const items = Array.from(listWrap.querySelectorAll(".ss-item:not(:disabled)"));
      if (!items.length) return;
      const curIdx = items.indexOf(document.activeElement);
      if (ev.key === "ArrowDown") {
        ev.preventDefault();
        items[(curIdx + 1 + items.length) % items.length].focus();
      } else if (ev.key === "ArrowUp") {
        ev.preventDefault();
        items[(curIdx - 1 + items.length) % items.length].focus();
      } else if (ev.key === "Home") {
        ev.preventDefault();
        items[0].focus();
      } else if (ev.key === "End") {
        ev.preventDefault();
        items[items.length - 1].focus();
      } else if (ev.key === "Tab") {
        const focusables = [hClose, ...items];
        const fi = focusables.indexOf(document.activeElement);
        if (ev.shiftKey && fi <= 0) { ev.preventDefault(); focusables[focusables.length - 1].focus(); }
        else if (!ev.shiftKey && fi === focusables.length - 1) { ev.preventDefault(); focusables[0].focus(); }
      }
    });
    document.body.appendChild(portal);
    StormEscStack.push("selectPortal", closeSelectMenu);

    const activeEl = listWrap.querySelector(".ss-item.active") || listWrap.querySelector(".ss-item:not(:disabled)");
    if (activeEl) {
      activeEl.scrollIntoView({ block: "nearest" });
      try { activeEl.focus(); } catch (err) { console.debug("Select active item focus failed", err); }
    }
  }

  function paintSelectLabel(el, opt) {
    el.innerHTML = "";
    if (!opt) return;
    if (opt.dataset && opt.dataset.icon) {
      const icWrap = document.createElement("span");
      icWrap.style.display = "inline-flex";
      icWrap.style.alignItems = "center";
      icWrap.style.flexShrink = "0";
      icWrap.innerHTML = ico(opt.dataset.icon);
      el.appendChild(icWrap);
    }
    const txt = document.createElement("span");
    txt.textContent = opt.textContent || "";
    txt.style.overflow = "hidden";
    txt.style.textOverflow = "ellipsis";
    el.appendChild(txt);
  }

  function syncSelects(root) {
    (root || document).querySelectorAll("select.storm-select").forEach((sel) => {
      if (sel.dataset.ssEnhanced === "1") {
        const trig = sel.nextElementSibling;
        if (trig && trig.classList.contains("storm-select-trigger")) {
          const cur = sel.options[sel.selectedIndex];
          const lbl = trig.querySelector(".ss-trig-label");
          if (lbl) paintSelectLabel(lbl, cur);
          trig.disabled = sel.disabled;
        }
        return;
      }
      sel.dataset.ssEnhanced = "1";
      const wrap = document.createElement("div");
      wrap.className = "storm-select-wrap";
      if (sel.classList.contains("tb-sel-plat")) wrap.classList.add("tb-sel-plat");
      if (sel.classList.contains("tb-sel-fmt")) wrap.classList.add("tb-sel-fmt");
      wrap.style.maxWidth = "100%";
      if (sel.style.width) wrap.style.width = sel.style.width;
      if (sel.style.minWidth) wrap.style.minWidth = sel.style.minWidth;
      if (sel.style.flex) wrap.style.flex = sel.style.flex;

      const trig = document.createElement("button");
      trig.type = "button";
      trig.className = "storm-select-trigger" + (sel.classList.contains("compact") ? " compact" : "");
      trig.disabled = sel.disabled;

      const cur = sel.options[sel.selectedIndex];
      const lbl = document.createElement("span");
      lbl.className = "ss-trig-label";
      paintSelectLabel(lbl, cur);

      trig.appendChild(lbl);
      const spanChev = document.createElement("span");
      spanChev.innerHTML = ico("chev_down");
      trig.appendChild(spanChev.firstChild);
      trig.onclick = (ev) => {
        ev.preventDefault();
        ev.stopPropagation();
        openSelectMenu(sel, trig);
      };

      sel.parentNode.insertBefore(wrap, sel);
      wrap.appendChild(sel);
      wrap.appendChild(trig);
      sel.classList.add("storm-select-native");
      sel.addEventListener("change", () => {
        const opt = sel.options[sel.selectedIndex];
        paintSelectLabel(lbl, opt);
        trig.disabled = sel.disabled;
      });
      sel.tabIndex = -1;
      sel.setAttribute("aria-hidden", "true");
    });
  }

  function syncRange(el) {
    const min = Number(el.min || 0);
    const max = Number(el.max || 100);
    const val = Number(el.value || 0);
    const pct = max > min ? Math.max(0, Math.min(100, ((val - min) / (max - min)) * 100)) : 0;
    const pctStr = pct.toFixed(1) + "%";
    el.style.setProperty("--range-pct", pctStr);
    el.style.setProperty("--st-pct", pctStr);
  }

  function syncRanges(root) {
    (root || document).querySelectorAll('input[type="range"]').forEach((el) => {
      if (!el.classList.contains("st-range")) el.classList.add("st-range");
      syncRange(el);
      if (!el.dataset.rngBound) {
        el.dataset.rngBound = "1";
        el.addEventListener("input", () => syncRange(el));
        el.addEventListener("change", () => syncRange(el));
      }
    });
  }

  // Unified Context Menu Engine (Single SSOT at z-index 9650 with ARIA role="menu" & keyboard navigation)
  let _ctxPrevFocus = null;
  function closeCtxMenu() {
    const m = document.getElementById("stormCtxMenu");
    if (m && !m.classList.contains("hidden")) {
      m.classList.add("hidden");
      m.hidden = true;
      StormEscStack.pop("ctxMenu");
      if (_ctxPrevFocus && document.contains(_ctxPrevFocus) && typeof _ctxPrevFocus.focus === "function") {
        try { _ctxPrevFocus.focus(); } catch (err) { console.debug("CtxMenu restore focus failed", err); }
      }
      _ctxPrevFocus = null;
    }
  }

  function openCtxMenu(x, y, items) {
    closeCtxMenu();
    _ctxPrevFocus = document.activeElement;
    let m = document.getElementById("stormCtxMenu");
    if (!m) {
      m = document.createElement("div");
      m.id = "stormCtxMenu";
      m.className = "storm-ctx-menu hidden";
      m.setAttribute("role", "menu");
      document.body.appendChild(m);
    }
    m.innerHTML = "";
    const app = window.STORM_APP;
    (items || []).forEach((it) => {
      if (!it) return;
      if (it.sep) {
        const s = document.createElement("div");
        s.className = "storm-ctx-sep";
        s.setAttribute("role", "separator");
        m.appendChild(s);
        return;
      }
      if (it.hdr) {
        const h = document.createElement("div");
        h.className = "storm-ctx-hdr";
        h.textContent = it.hdr;
        m.appendChild(h);
        return;
      }
      const b = document.createElement("button");
      b.type = "button";
      b.setAttribute("role", "menuitem");
      b.className = "storm-ctx-item" + (it.danger ? " danger" : "");
      if (it.tip) b.setAttribute("data-tip", it.tip);
      if (it.disabled) b.disabled = true;
      b.innerHTML = (it.icon ? ico(it.icon) : "") + `<span>${app ? app.esc(it.label) : it.label}</span>`;
      b.onclick = () => {
        closeCtxMenu();
        if (!it.disabled && it.onClick) it.onClick();
      };
      m.appendChild(b);
    });
    m.onkeydown = (ev) => {
      const btns = Array.from(m.querySelectorAll(".storm-ctx-item:not(:disabled)"));
      if (!btns.length) return;
      const cur = btns.indexOf(document.activeElement);
      if (ev.key === "ArrowDown") {
        ev.preventDefault();
        btns[(cur + 1 + btns.length) % btns.length].focus();
      } else if (ev.key === "ArrowUp") {
        ev.preventDefault();
        btns[(cur - 1 + btns.length) % btns.length].focus();
      } else if (ev.key === "Home") {
        ev.preventDefault();
        btns[0].focus();
      } else if (ev.key === "End") {
        ev.preventDefault();
        btns[btns.length - 1].focus();
      }
    };
    m.hidden = false;
    m.classList.remove("hidden");
    const rect = m.getBoundingClientRect();
    const px = Math.min(x, window.innerWidth - rect.width - 10);
    const py = Math.min(y, window.innerHeight - rect.height - 10);
    m.style.left = Math.max(8, px) + "px";
    m.style.top = Math.max(8, py) + "px";
    StormEscStack.push("ctxMenu", closeCtxMenu);
    const firstItem = m.querySelector(".storm-ctx-item:not(:disabled)");
    if (firstItem) {
      try { firstItem.focus(); } catch (err) { console.debug("CtxMenu initial focus failed", err); }
    }
  }

  // Shared Modal Host
  let activePickerCallback = null;
  let activeRtLocalDrop = null;
  function clearModalResize() {
    const card = document.getElementById("modalCard");
    if (!card) return;
    card.querySelectorAll(".m-resize").forEach((el) => el.remove());
    card.classList.remove("is-custom-sized");
    card.style.width = "";
    card.style.height = "";
    card.style.maxWidth = "";
    card.style.maxHeight = "";
  }

  function attachModalResize(card, resizableKey) {
    const app = window.STORM_APP;
    if (!resizableKey || (app && app.isMobileViewport && app.isMobileViewport())) return;
    // Always open strictly at 90% x 90% of main window (STORM TORRENT restoreModalSize parity).
    // Manual drag sets is-custom-sized for the current session only.
    card.classList.remove("is-custom-sized");
    card.style.width = "";
    card.style.height = "";
    card.style.maxWidth = "";
    card.style.maxHeight = "";

    const activeResizeCleanups = [];
    ["n", "s", "w", "e", "se"].forEach((dir) => {
      const g = document.createElement("div");
      g.className = `m-resize mrg-${dir}`;
      g.dataset.mres = dir;
      card.appendChild(g);
      g.addEventListener("pointerdown", (e) => {
        e.preventDefault();
        const sx = e.clientX;
        const sy = e.clientY;
        const rect = card.getBoundingClientRect();
        const curMaxW = Math.max(320, Math.floor(window.innerWidth * 0.98));
        const curMaxH = Math.max(300, Math.floor(window.innerHeight * 0.96));
        const curMinW = Math.min(860, curMaxW);
        const curMinH = Math.min(540, curMaxH);
        try { g.setPointerCapture(e.pointerId); } catch (err) { console.debug("Modal resize pointerCapture failed", err); }
        const onMove = (ev) => {
          card.classList.add("is-custom-sized");
          card.style.maxWidth = "98vw";
          card.style.maxHeight = "96vh";
          if (dir.includes("e")) card.style.width = Math.max(curMinW, Math.min(curMaxW, rect.width + (ev.clientX - sx))) + "px";
          if (dir.includes("w")) card.style.width = Math.max(curMinW, Math.min(curMaxW, rect.width - (ev.clientX - sx))) + "px";
          if (dir.includes("s")) card.style.height = Math.max(curMinH, Math.min(curMaxH, rect.height + (ev.clientY - sy))) + "px";
          if (dir.includes("n")) card.style.height = Math.max(curMinH, Math.min(curMaxH, rect.height - (ev.clientY - sy))) + "px";
        };
        const cleanup = () => {
          window.removeEventListener("pointermove", onMove);
          window.removeEventListener("pointerup", onUp);
          window.removeEventListener("pointercancel", onUp);
          const idx = activeResizeCleanups.indexOf(cleanup);
          if (idx >= 0) activeResizeCleanups.splice(idx, 1);
        };
        const onUp = () => {
          cleanup();
          const finalRect = card.getBoundingClientRect();
          if (app && app.state && app.state.settings) {
            app.state.settings[resizableKey + "W"] = Math.round(finalRect.width);
            app.state.settings[resizableKey + "H"] = Math.round(finalRect.height);
            app.ipc("save_settings", app.state.settings);
          }
        };
        activeResizeCleanups.push(cleanup);
        window.addEventListener("pointermove", onMove);
        window.addEventListener("pointerup", onUp);
        window.addEventListener("pointercancel", onUp);
      });
    });
    card._stormCleanupResize = () => {
      while (activeResizeCleanups.length) {
        try { activeResizeCleanups.pop()(); } catch (err) { console.debug("Resize cleanup err", err); }
      }
    };
  }

  function openModal(title, html, sizeClsOrOpts, footHtmlArg, iconNameArg) {
    const app = window.STORM_APP;
    const isOpts = sizeClsOrOpts && typeof sizeClsOrOpts === "object";
    const opts = isOpts ? sizeClsOrOpts : {};
    const sizeCls = isOpts ? (opts.sizeCls || "") : (sizeClsOrOpts || "");
    const footHtml = isOpts ? (opts.footHtml || "") : (footHtmlArg || "");
    const iconName = isOpts ? (opts.iconName || "") : (iconNameArg || "");
    const resizableKey = opts.resizableKey || "";

    const bd = document.getElementById("modalBackdrop");
    const card = document.getElementById("modalCard");
    const foot = document.getElementById("modalFoot");
    if (card && typeof card._stormCleanupResize === "function") card._stormCleanupResize();
    clearModalResize();
    card.className = "modal-card " + sizeCls;
    const setH = (el, h) => {
      if (window.StormSafeHtml && typeof window.StormSafeHtml.setHtml === "function") {
        window.StormSafeHtml.setHtml(el, h);
      } else {
        el.innerHTML = h;
      }
    };
    setH(document.getElementById("modalTitle"), (iconName ? ico(iconName) : "") + `<span>${app.esc(title)}</span>`);
    setH(document.getElementById("modalBody"), html);
    document.getElementById("btnModalClose").classList.remove("hidden");
    if (footHtml) {
      setH(foot, footHtml);
      foot.classList.remove("hidden");
    } else {
      setH(foot, "");
      foot.classList.add("hidden");
    }
    bd.classList.remove("hidden");
    attachModalResize(card, resizableKey);
    if (window.StormIcons) window.StormIcons.hydrate(card);
    syncSelects(card);
    syncRanges(card);
    if (app && app.promoteTooltips) app.promoteTooltips(card);
    StormFocusTrap.attach(card);
    StormEscStack.push("sharedModal", closeModal);
    return document.getElementById("modalBody");
  }

  function closeModal() {
    const card = document.getElementById("modalCard");
    if (card) {
      if (typeof card._stormCleanupResize === "function") card._stormCleanupResize();
      StormFocusTrap.detach(card);
    }
    clearModalResize();
    document.getElementById("modalBackdrop").classList.add("hidden");
    StormEscStack.pop("sharedModal");
    activePickerCallback = null;
    activeRtLocalDrop = null;
  }

  // Styled Async Dialogs (ZERO native alert/confirm/prompt!)
  function styledConfirm(title, message, okLabel, danger) {
    const app = window.STORM_APP;
    return new Promise((resolve) => {
      openModal(
        title,
        `<p style="color:var(--muted);line-height:1.5">${app.esc(message)}</p>`,
        "modal-sm",
        `<button class="btn-3d ${danger ? "btn-danger" : "btn-primary"}" id="dlgOk" type="button">${app.esc(okLabel || app.t("btn_ok"))}</button>
         <button class="btn-3d btn-ghost" id="dlgCancel" type="button">${app.esc(app.t("btn_cancel"))}</button>`,
        danger ? "errors" : "check"
      );
      document.getElementById("dlgOk").onclick = () => { closeModal(); resolve(true); };
      document.getElementById("dlgCancel").onclick = () => { closeModal(); resolve(false); };
    });
  }

  function styledPrompt(title, message, defaultVal, placeholder) {
    const app = window.STORM_APP;
    return new Promise((resolve) => {
      openModal(
        title,
        `<p style="color:var(--muted);line-height:1.45">${app.esc(message)}</p>
         <input class="storm-input" id="dlgInput" value="${app.esc(defaultVal || "")}" placeholder="${app.esc(placeholder || "")}" style="width:100%"/>`,
        "modal-sm",
        `<button class="btn-3d btn-primary" id="dlgOk" type="button">${app.esc(app.t("btn_ok"))}</button>
         <button class="btn-3d btn-ghost" id="dlgCancel" type="button">${app.esc(app.t("btn_cancel"))}</button>`,
        "wrench"
      );
      const inp = document.getElementById("dlgInput");
      setTimeout(() => { inp.focus(); inp.select(); }, 30);
      document.getElementById("dlgOk").onclick = () => { const v = inp.value; closeModal(); resolve(v); };
      document.getElementById("dlgCancel").onclick = () => { closeModal(); resolve(null); };
      inp.addEventListener("keydown", (e) => {
        if (e.key === "Enter") { const v = inp.value; closeModal(); resolve(v); }
      });
    });
  }

  // Handle native picker results sent via SSE __PICKED__
  function handlePicked(payload) {
    if (!payload) return;
    const paths = payload.paths || [];
    if (!paths.length) return;
    if (activePickerCallback) {
      activePickerCallback(payload.mode, paths);
    }
  }

  // Live transfer dock updater (consumed from __TRANSFERS__ SSE)
  let liveTransfers = [];
  function updateTransfers(list) {
    liveTransfers = Array.isArray(list) ? list : [];
    const dock = document.getElementById("rtTransfersDock");
    if (dock) renderTransfersDock(dock);
  }

  function renderTransfersDock(dock) {
    const app = window.STORM_APP;
    const seedingOnly = dock.dataset.seedingOnly === "1";
    const list = seedingOnly ? liveTransfers.filter((t) => t.seeding || t.stage === "seeding") : liveTransfers;
    if (!list.length) {
      dock.innerHTML = `<div style="color:var(--muted);font-size:12px;text-align:center;padding:8px">${app.esc(app.t("rt_queue"))}: 0</div>`;
      return;
    }
    const statusMap = {
      queued: "st_pending", metadata: "st_metadata", downloading: "st_downloading",
      seeding: "st_seeding", paused: "st_paused", completed: "st_completed", failed: "st_failed"
    };
    dock.innerHTML = list.map((item, idx) => `
      <div class="rt-tr-row">
        <div style="flex:1;min-width:0">
          <div style="font-size:12px;font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${app.esc(item.title)}</div>
          <div class="prog-track" style="margin-top:3px"><div class="prog-fill ${item.stage === "failed" ? "err" : item.stage === "completed" || item.stage === "seeding" ? "ok" : "info"}" style="width:${Number(item.progress || 0).toFixed(1)}%"></div></div>
        </div>
        <span class="badge ${item.stage === "failed" ? "err" : item.stage === "seeding" || item.stage === "completed" ? "ok" : "info"}">${app.esc(app.t(statusMap[item.stage] || "st_running"))}</span>
        <span class="tabular" style="font-size:11px;color:var(--muted);min-width:60px;text-align:right">${Number(item.progress || 0).toFixed(1)}%</span>
        <span class="tabular" style="font-size:11px;color:var(--muted);min-width:118px;text-align:right">↓ ${fmtSpeed(item.down_bps)} ↑ ${fmtSpeed(item.up_bps)}</span>
        <span class="tabular" style="font-size:11px;color:var(--muted);min-width:56px;text-align:right">${app.esc(app.t("rt_ratio"))}: ${Number(item.ratio || 0).toFixed(2)}</span>
        ${!seedingOnly ? `<button class="storm-sq-btn storm-sq-xs" data-rtmove="up" data-trid="${app.esc(item.id)}" ${idx === 0 ? "disabled" : ""} title="${app.esc(tr("rt_move_up", "Поднять в очереди", "Move up"))}"><span style="display:inline-flex;transform:rotate(180deg)">${ico("chev_down")}</span></button>
        <button class="storm-sq-btn storm-sq-xs" data-rtmove="down" data-trid="${app.esc(item.id)}" ${idx === list.length - 1 ? "disabled" : ""} title="${app.esc(tr("rt_move_down", "Опустить в очереди", "Move down"))}">${ico("chev_down")}</button>` : ""}
        <button class="storm-sq-btn storm-sq-xs" data-tract="open_folder" data-trid="${app.esc(item.id)}" title="${app.esc(app.t("btn_open_folder"))}">${ico("folder")}</button>
        <button class="storm-sq-btn storm-sq-xs" data-tract="reannounce" data-trid="${app.esc(item.id)}" title="${app.esc(app.t("rt_reannounce"))}">${ico("refresh")}</button>
        <button class="storm-sq-btn storm-sq-xs" data-tract="${item.paused ? "resume" : "pause"}" data-trid="${app.esc(item.id)}" title="${app.esc(item.paused ? app.t("btn_resume_all") : app.t("btn_pause_all"))}">${ico(item.paused ? "play" : "pause")}</button>
        <button class="storm-sq-btn storm-sq-xs danger" data-tract="remove" data-trid="${app.esc(item.id)}" title="${app.esc(app.t("btn_delete"))}">${ico("trash")}</button>
      </div>
    `).join("");
    dock.querySelectorAll("[data-tract]").forEach((b) => {
      b.onclick = () => app.ipc("rutracker_queue_action", { action: b.dataset.tract, id: b.dataset.trid });
    });
    dock.querySelectorAll("[data-rtmove]").forEach((b) => {
      b.onclick = async () => {
        const id = b.dataset.trid;
        const direction = b.dataset.rtmove;
        const r = await app.ipc("rt_move_queue", { id, direction });
        if (!r.ok) { app.toast("err", r.error || "Error"); return; }
        const curIdx = liveTransfers.findIndex((x) => x.id === id);
        if (curIdx >= 0) {
          const targetIdx = r.data && typeof r.data.index === "number"
            ? Math.max(0, Math.min(liveTransfers.length - 1, r.data.index))
            : Math.max(0, Math.min(liveTransfers.length - 1, curIdx + (direction === "up" ? -1 : 1)));
          if (targetIdx !== curIdx) {
            const [moved] = liveTransfers.splice(curIdx, 1);
            liveTransfers.splice(targetIdx, 0, moved);
            renderTransfersDock(dock);
          }
        }
      };
    });
  }

  // ==================== 1. 3-PANE RUTRACKER AND CLOUD DOWNLOADER ====================
  async function openRuTracker(arg) {
    const app = window.STORM_APP;
    const initObj = (arg && typeof arg === "object") ? arg : { query: arg || "", topicId: "" };
    const initialQuery = String(initObj.query || "");
    const initialTopicId = String(initObj.topicId || "");
    const s = app.state.settings || {};
    let hits = [];
    let selectedTopic = null;
    let inspectSeq = 0;
    let userModifiedSlots = false;
    let selectedFileIdxs = new Set();
    let inspectedCloud = [];
    let gameSlots = [];
    let fileSlotMap = {};
    let localFilesAdded = [];
    let posterUrl = "";
    let loadingFiles = false;
    let accessOpen = false;
    let sortMode = "seeds";
    let roleFilter = "ALL";
    let topicFilterText = "";
    let fileFilterText = "";
    let activeTab = "all";
    let fileViewMode = "flat";
    let collapsedCats = new Set();
    let allSlotsCollapsed = false;
    let defaultStitchDlc = false;
    let defaultAppendTags = true;

    const normalizeAsciiHyphen = (str) => String(str || "").replace(/[\u2012\u2013\u2014\u2015]/g, "-");
    const cleanDlcName = (rawPath) => {
      let name = String(rawPath || "").split(/[\\/]/).pop() || "";
      name = name.replace(/\.(nsp|nsz|xci|xcz|nup|cia|3ds|cci|cxi|zip|rar|7z|tar|gz)$/i, "");
      name = normalizeAsciiHyphen(name);
      name = name.replace(/\[[^\]]*\]/g, " ");
      name = name.replace(/\((?:DLC|UNLOCKER|UPDATE|PATCH|BASE|MOD|USA|EUR|JPN|WW|RF|RUS|ENG|JP|EN|MULTI\d*|NSP|NSZ|XCI|XCZ|NUP|CIA|3DS|ESHOP|NSW|NINTENDO\s*SWITCH|v?\d+(?:\.\d+)*|[0-9a-fA-F]{16}|\d+(?:[.,]\d+)?\s*(?:B|KB|MB|GB|TB|KiB|MiB|GiB))\)/gi, " ");
      name = name.replace(/\b0[0-9a-fA-F]{15}\b/g, " ").replace(/\b[0-9a-fA-F]{16}\b/g, " ");
      name = name.replace(/\b\d+(?:[.,]\d+)?\s*(?:B|KB|MB|GB|TB|KiB|MiB|GiB)\b/gi, " ");
      name = name.replace(/\bv\d+(?:\.\d+)*\b/gi, " ").replace(/\bver\.?\s*\d+(?:\.\d+)*\b/gi, " ");
      name = name.replace(/^(?:DLC|UNLOCKER|ADDON|ДОПОЛНЕНИЕ)\s*[-:_]\s*/i, "");
      name = name.replace(/\s+/g, " ").replace(/^[\s\-_.]+|[\s\-_.]+$/g, "");
      return name;
    };
    const collectDlcNames = (rawList, filesSubset) => {
      const seen = new Set();
      const out = [];
      const pushClean = (val) => {
        const cleaned = normalizeAsciiHyphen(val).replace(/\s+/g, " ").trim();
        if (cleaned && !seen.has(cleaned.toLowerCase())) {
          seen.add(cleaned.toLowerCase());
          out.push(cleaned);
        }
      };
      if (Array.isArray(rawList) && rawList.length) {
        rawList.forEach((n) => pushClean(cleanDlcName(n)));
      } else if (Array.isArray(filesSubset)) {
        filesSubset
          .filter((f) => String((f && f.kind) || "").toUpperCase() === "DLC")
          .forEach((f) => pushClean(cleanDlcName(f.path)));
      }
      return out;
    };
    const renderMetaBarHtml = (meta, scopeAttr) => {
      const dispVer = String(meta.displayVersion || "").trim();
      const intVer = Number(meta.internalVersion || 0);
      const intVerStr = intVer > 0 ? String(intVer) : "";
      const tid = String(meta.titleId || "").trim();
      const dlcs = Array.isArray(meta.dlcNames) ? meta.dlcNames : [];
      const copyTip = tr("btn_copy", "Копировать", "Copy");
      return `<div class="rt-meta-bar">
        <button class="rt-meta-pill" type="button" data-rt-copy="${app.esc(dispVer)}" ${dispVer ? "" : "disabled"} data-tip="${app.esc(copyTip)}">
          <span class="hv-field-label">${app.esc(tr("rt_disp_ver", "Отображаемая версия", "Display version"))}:</span>
          <span class="rt-meta-val tabular">${app.esc(dispVer || "-")}</span>
        </button>
        <button class="rt-meta-pill" type="button" data-rt-copy="${app.esc(intVerStr)}" ${intVerStr ? "" : "disabled"} data-tip="${app.esc(copyTip)}">
          <span class="hv-field-label">${app.esc(tr("rt_int_ver", "Внутренняя версия", "Internal version"))}:</span>
          <span class="rt-meta-val mono tabular">${app.esc(intVerStr || "-")}</span>
        </button>
        <button class="rt-meta-pill" type="button" data-rt-copy="${app.esc(tid)}" ${tid ? "" : "disabled"} data-tip="${app.esc(copyTip)}">
          <span class="hv-field-label">${app.esc(tr("rt_title_id", "Title ID", "Title ID"))}:</span>
          <span class="rt-meta-val mono">${app.esc(tid || "-")}</span>
        </button>
        ${dlcs.length ? `<button class="btn-3d btn-sm btn-ghost rt-copy-dlc-btn" type="button" data-rt-copy-dlc="${app.esc(scopeAttr)}" data-tip="${app.esc(tr("rt_tip_copy_dlc", "Скопировать чистый список названий DLC построчно", "Copy clean DLC names line by line"))}">${ico("copy")}<span>${app.esc(tr("rt_copy_dlc_btn", "Копировать DLC", "Copy DLC"))} (${dlcs.length})</span></button>` : ""}
      </div>`;
    };

    const RT_CAT_ORDER = ["Base", "Update", "DLC", "Mod", "Other"];
    const fileCategory = (f) => {
      const k = String((f && f.kind) || "OTHER").toUpperCase();
      if (k === "BASE") return "Base";
      if (k === "UPDATE" || k === "PATCH") return "Update";
      if (k === "DLC" || k === "UNLOCKER") return "DLC";
      if (k === "MOD") return "Mod";
      return "Other";
    };
    const normalizeExtraLinks = (raw) => {
      const map = { update: "", dlc: "", mod: "", rus: "" };
      const extra = [];
      if (Array.isArray(raw)) {
        raw.forEach((item) => {
          const u = String(item || "").trim();
          if (!u) return;
          const low = u.toLowerCase();
          if (!map.update && (low.includes("upd") || low.includes("patch"))) map.update = u;
          else if (!map.dlc && low.includes("dlc")) map.dlc = u;
          else if (!map.rus && (low.includes("rus") || low.includes("русс"))) map.rus = u;
          else if (!map.mod && low.includes("mod")) map.mod = u;
          else if (!map.update) map.update = u;
          else if (!map.dlc) map.dlc = u;
          else if (!map.mod) map.mod = u;
          else if (!map.rus) map.rus = u;
          else extra.push(u);
        });
      } else if (raw && typeof raw === "object") {
        map.update = String(raw.update || "").trim();
        map.dlc = String(raw.dlc || "").trim();
        map.mod = String(raw.mod || "").trim();
        map.rus = String(raw.rus || "").trim();
      }
      return { map, extra };
    };
    const serializeExtraLinks = (sl) => {
      const m = (sl && sl.extraLinksMap) || {};
      const rest = Array.isArray(sl && sl.extraLinksExtra) ? sl.extraLinksExtra : [];
      return [m.update, m.dlc, m.mod, m.rus, ...rest].map((x) => String(x || "").trim()).filter(Boolean);
    };
    const normalizeSlot = (raw, si) => {
      const r = raw || {};
      const rawLinks = r.extraLinks != null ? r.extraLinks : (r.ExtraLinks != null ? r.ExtraLinks : r.extra_links);
      const parsedLinks = normalizeExtraLinks(rawLinks);
      const title = r.title != null ? r.title : (r.Title != null ? r.Title : (r.titleEn != null ? r.titleEn : (r.TitleEn != null ? r.TitleEn : `Game #${si + 1}`)));
      const stitchRaw = r.stitchDlcUnlocker != null ? r.stitchDlcUnlocker : (r.StitchDlcUnlocker != null ? r.StitchDlcUnlocker : r.stitch_dlc_unlocker);
      const tagsRaw = r.appendAutoTags != null ? r.appendAutoTags : (r.AppendAutoTags != null ? r.AppendAutoTags : r.append_auto_tags);
      const rawIntVer = r.internalVersion != null ? r.internalVersion : (r.InternalVersion != null ? r.InternalVersion : r.internal_version);
      const rawDlcNames = r.dlcNames != null ? r.dlcNames : (r.DlcNames != null ? r.DlcNames : r.dlc_names);
      return {
        slotIndex: r.slotIndex != null ? r.slotIndex : (r.index != null ? r.index : (r.Index != null ? r.Index : si + 1)),
        enabled: r.enabled !== undefined ? r.enabled !== false : (r.Enabled !== undefined ? r.Enabled !== false : true),
        title: String(title || ""),
        titleEn: String(r.titleEn != null ? r.titleEn : (r.TitleEn != null ? r.TitleEn : (r.title_en != null ? r.title_en : title || ""))),
        titleRu: String(r.titleRu != null ? r.titleRu : (r.TitleRu != null ? r.TitleRu : (r.title_ru || ""))),
        publisher: String(r.publisher != null ? r.publisher : (r.Publisher || "")),
        titleId: String(r.titleId != null ? r.titleId : (r.TitleId != null ? r.TitleId : (r.title_id || ""))),
        displayVersion: String(r.displayVersion != null ? r.displayVersion : (r.DisplayVersion != null ? r.DisplayVersion : (r.display_version || r.version || ""))),
        internalVersion: Number(rawIntVer || 0),
        dlcNames: Array.isArray(rawDlcNames) ? rawDlcNames : [],
        outputFilename: String(r.outputFilename != null ? r.outputFilename : (r.OutputFilename != null ? r.OutputFilename : (r.output_filename || ""))),
        format: String(r.format != null ? r.format : (r.Format || "NSZ")).toUpperCase(),
        buildMode: String(r.buildMode != null ? r.buildMode : (r.BuildMode != null ? r.BuildMode : (r.build_mode || ""))),
        iconPath: String(r.iconPath != null ? r.iconPath : (r.IconPath != null ? r.IconPath : (r.icon_path || ""))),
        iconUrl: String(r.iconUrl != null ? r.iconUrl : (r.IconUrl || "")),
        badgePreset: String(r.badgePreset != null ? r.badgePreset : (r.BadgePreset != null ? r.BadgePreset : (r.badge_preset || ""))),
        badgeText: String(r.badgeText != null ? r.badgeText : (r.BadgeText != null ? r.BadgeText : (r.badge_text || ""))),
        audioPath: String(r.audioPath != null ? r.audioPath : (r.AudioPath != null ? r.AudioPath : (r.audio_path || ""))),
        modNameRomFs: String(r.modNameRomFs != null ? r.modNameRomFs : (r.ModNameRomFs != null ? r.ModNameRomFs : (r.mod_name_romfs || r.customModTitle || r.CustomModTitle || ""))),
        modNameExeFs: String(r.modNameExeFs != null ? r.modNameExeFs : (r.ModNameExeFs != null ? r.ModNameExeFs : (r.mod_name_exefs || ""))),
        fileIndices: Array.isArray(r.fileIndices) ? r.fileIndices : (Array.isArray(r.FileIndices) ? r.FileIndices : []),
        extraLinksMap: parsedLinks.map,
        extraLinksExtra: parsedLinks.extra,
        stitchDlcUnlocker: stitchRaw != null ? !!stitchRaw : defaultStitchDlc,
        appendAutoTags: tagsRaw != null ? !!tagsRaw : defaultAppendTags,
        collapsed: !!allSlotsCollapsed
      };
    };
    const buildSlotMapFromSlots = (slotsArr, filesArr) => {
      const map = {};
      slotsArr.forEach((sl, sIdx) => {
        (sl.fileIndices || []).forEach((fi) => { map[fi] = sIdx; });
      });
      if (!Object.keys(map).length && slotsArr.length > 1 && Array.isArray(filesArr)) {
        filesArr.forEach((f, fi) => {
          const ftid = String(f.title_id || f.titleId || "").toUpperCase();
          if (ftid.length >= 13) {
            const pref = ftid.slice(0, 13);
            const matchIdx = slotsArr.findIndex((sl) => String(sl.titleId || "").toUpperCase().startsWith(pref));
            if (matchIdx >= 0) map[fi] = matchIdx;
          }
        });
      }
      return map;
    };

    const body = openModal(
      app.t("tool_rutracker"),
      `<div class="rt-shell">
        <div style="display:flex;align-items:center;gap:7px;flex-wrap:wrap">
          <div class="pill-bar" id="rtTabs">
            <button class="filter-pill active" data-rttab="all" type="button">${app.esc(app.t("rt_tab_overview"))}</button>
            <button class="filter-pill" data-rttab="files" type="button">${app.esc(app.t("rt_tab_files"))}</button>
            <button class="filter-pill" data-rttab="cloud" type="button">${app.esc(app.t("rt_tab_cloud"))}</button>
            <button class="filter-pill" data-rttab="downloads" type="button">${app.esc(app.t("rt_tab_downloads"))}</button>
            <button class="filter-pill" data-rttab="seeding" type="button">${app.esc(app.t("rt_seeding_tab"))}</button>
          </div>
          <div class="grow"></div>
          <button class="btn-3d btn-sm btn-ghost" id="rtOpenNetSettings" type="button">${ico("settings")}<span>${app.esc(tr("open_net_settings", "Настройки сети", "Open Network Settings"))}</span></button>
          <button class="btn-3d btn-sm btn-amber" id="rtCfCheck" type="button">${ico("globe")}<span>${app.esc(app.t("rt_cf_check"))}</span></button>
          <button class="btn-3d btn-sm btn-ghost" id="rtImportTorrent" type="button">${ico("add_file")}<span>${app.esc(app.t("rt_import_torrent"))}</span></button>
        </div>

        <div class="rt-access-banner" id="rtAccessBanner">
          <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;min-width:0">
            <span class="badge info">${app.esc(s.RuTrackerMirror || "https://rutracker.org")}</span>
            <span class="badge ${s.RuTrackerUsername || s.RuTrackerCookie ? "ok" : "warn"}">${app.esc(s.RuTrackerUsername ? s.RuTrackerUsername : (s.RuTrackerCookie ? "Cookie OK" : app.t("rt_login_btn")))}</span>
            <span class="badge" id="rtSpeedBannerBadge">${app.esc((() => {
              const m = s.RuTrackerSpeedLimitMode || "AutoHeadroom";
              const mb = Number(s.RuTrackerGlobalSpeedLimitMbPerSec || 0);
              return (m === "Manual" || m === "Custom") && mb > 0
                ? `${app.t("rt_speed_manual")}: ${mb} ${app.t("rt_speed_mb_unit")}`
                : (m === "Unlimited" ? app.t("rt_speed_unlim") : (m === "Manual" || m === "Custom" ? app.t("rt_speed_manual") : app.t("rt_speed_auto")));
            })())}</span>
            ${s.RuTrackerDownloadFolder ? `<span class="badge mono" title="${app.esc(s.RuTrackerDownloadFolder)}" style="display:inline-block;max-width:340px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;vertical-align:middle">${app.esc(s.RuTrackerDownloadFolder)}</span>` : ""}
          </div>
        </div>

        <div style="display:flex;align-items:center;gap:7px;flex-wrap:wrap">
          <select class="storm-select" id="rtCat" style="width:165px">
            <option value="all">${app.esc(app.t("rt_cat_all"))}</option>
            <option value="games">${app.esc(app.t("rt_cat_games"))}</option>
            <option value="mods">${app.esc(app.t("rt_cat_mods"))}</option>
          </select>
          <input class="storm-input grow" id="rtQuery" value="${app.esc(initialQuery || "")}" placeholder="${app.esc(app.t("search_ph"))}"/>
          <button class="btn-3d btn-primary" id="rtBtnSearch" type="button">${ico("search")}<span>${app.esc(app.t("btn_search"))}</span></button>
          <button class="btn-3d btn-emerald" id="rtBtnLive" type="button">${ico("globe")}<span>${app.esc(app.t("rt_find_open"))}</span></button>
        </div>

        <div class="pill-bar">
          <button class="filter-pill" data-rtchip="Zelda" type="button">Zelda</button>
          <button class="filter-pill" data-rtchip="Mario" type="button">Mario</button>
          <button class="filter-pill" data-rtchip="Xenoblade" type="button">Xenoblade</button>
          <button class="filter-pill" data-rtchip="RUS" type="button">RUS</button>
          <button class="filter-pill" data-rtchip="" type="button">${app.esc(app.t("rt_chip_hits"))}</button>
          <div class="grow"></div>
          <span class="badge accent tabular" id="rtCount">${app.state.rutrackerCount || 0}</span>
        </div>

        <div class="rt-bento" id="rtBento">
          <div class="rt-pane" id="rtPaneTopics">
            <div class="rt-pane-head">
              <span>${ico("rutracker")} ${app.esc(app.t("rt_topics"))}</span>
              <select class="storm-select compact" id="rtSort" style="width:98px">
                <option value="seeds">${app.esc(app.t("rt_seeds"))}</option>
                <option value="size">${app.esc(app.t("rt_size"))}</option>
              </select>
            </div>
            <div style="padding:6px 8px 0"><input class="storm-input" id="rtTopicsFilter" placeholder="${app.esc(app.t("rt_filter_files"))}" style="width:100%;height:28px;font-size:11.5px"/></div>
            <div class="rt-pane-body" id="rtTopicsList"></div>
          </div>

          <div class="rt-pane" id="rtPaneFiles">
            <div class="rt-pane-head">
              <div class="rt-pane-title-row">
                <span class="rt-pane-title-lbl">${ico("multi")} <span>${app.esc(app.t("rt_files_hdr"))}</span></span>
                <div class="rt-slot-actions">
                  <button class="btn-3d btn-sm btn-ghost" id="rtAddSlot" type="button" data-tip="${app.esc(tr("rt_tip_add_slot", "Добавить новый игровой слот для отдельной сборки", "Add a new game slot for separate packaging"))}">+ ${app.esc(app.t("rt_add_slot"))}</button>
                  <button class="btn-3d btn-sm btn-ghost" id="rtAutoSplit" type="button" data-tip="${app.esc(tr("rt_tip_auto_split", "Автоматически разделить файлы сборника по играм", "Automatically split multi-game pack into game slots"))}">${ico("bolt")}<span>${app.esc(tr("rt_auto_split", "Авторазделить игры", "Auto-split games"))}</span></button>
                  <button class="btn-3d btn-sm btn-ghost" id="rtToggleSlots" type="button" data-tip="${app.esc(tr("rt_tip_toggle_slots", "Свернуть или развернуть карточки слотов игр", "Collapse or expand all game slot cards"))}">${ico("collapse")}<span>${app.esc(tr("rt_collapse_slots", "Свернуть слоты", "Collapse slots"))}</span></button>
                </div>
              </div>
              <div class="rt-pane-toolbar">
                <div class="rt-tb-group">
                  <button class="btn-3d btn-sm btn-ghost" id="rtViewToggle" type="button" data-tip="${app.esc(tr("rt_tip_view_toggle", "Переключить отображение: дерево категорий или плоский список", "Switch view between category tree and flat list"))}">${ico("multi")}<span>${app.esc(tr("rt_view_tree", "Дерево категорий", "Category tree"))}</span></button>
                  <button class="btn-3d btn-sm btn-ghost" id="rtAddPc" type="button" data-tip="${app.esc(tr("rt_tip_add_pc", "Добавить локальные файлы или патчи с компьютера", "Add local files or patches from your device"))}">${app.esc(document.documentElement.classList.contains("is-android") ? tr("rt_add_device", "+ с устройства", "+ from device") : app.t("rt_add_pc"))}</button>
                </div>
                <div class="rt-tb-group">
                  <button class="btn-3d btn-sm btn-ghost" id="rtSelAll" type="button" data-tip="${app.esc(tr("rt_tip_sel_all", "Выбрать все файлы в раздаче", "Select all files in release"))}">${app.esc(app.t("rt_all_files"))}</button>
                  <button class="btn-3d btn-sm btn-ghost" id="rtSelMods" type="button" data-tip="${app.esc(tr("rt_tip_sel_mods", "Выбрать только обновления, DLC и моды", "Select only updates, DLC, and mods"))}">${app.esc(app.t("rt_mods_only"))}</button>
                  <button class="btn-3d btn-sm btn-ghost" id="rtSelNone" type="button" data-tip="${app.esc(tr("rt_tip_sel_none", "Снять выделение со всех файлов", "Clear selection of all files"))}">${app.esc(app.t("rt_none_files"))}</button>
                </div>
              </div>
            </div>
            <div class="rt-pane-body" id="rtFilesBody" data-drop-role="rt_local"><div style="color:var(--muted);padding:16px;text-align:center">${app.esc(app.t("rt_select_topic"))}</div></div>
          </div>

          <div class="rt-pane" id="rtPaneCloud">
            <div class="rt-pane-head"><span>${ico("globe")} ${app.esc(app.t("rt_cloud_hdr"))}</span></div>
            <div class="rt-pane-body" id="rtCloudBody">
              <div id="rtPosterWrap" class="rt-poster-box hidden"></div>
              <div id="rtCloudLinks" style="display:flex;flex-direction:column;gap:6px"></div>
              <div class="setting-section rt-cloud-card">
                <div class="field-block">
                  <label class="field-label">${app.esc(app.t("rt_manual_cloud"))}</label>
                  <input class="storm-input" id="rtManualCloud" placeholder="https://disk.yandex.ru/..."/>
                </div>
                <div class="rt-cloud-actions">
                  <button class="btn-3d btn-sm btn-ghost" id="rtResolveCloud" type="button">${app.esc(app.t("rt_resolve"))}</button>
                  <button class="btn-3d btn-sm btn-primary" id="rtDlCloud" type="button">${app.esc(app.t("rt_dl_mods_bind"))}</button>
                </div>
                <div class="rt-cloud-checks">
                  <label class="check-row"><input class="storm-check" type="checkbox" id="rtAutoBuild" ${s.RuTrackerAutoBuildTask ? "checked" : ""}/><span>${app.esc(app.t("rt_auto_build"))}</span></label>
                  <label class="check-row"><input class="storm-check" type="checkbox" id="rtDelSrc" ${s.RuTrackerDeleteSourceOnSuccess ? "checked" : ""}/><span>${app.esc(app.t("lbl_del_src"))}</span></label>
                  <label class="check-row"><input class="storm-check" type="checkbox" id="rtDefaultStitchDlc"/><span>${app.esc(tr("rt_stitch_dlc", "Вшить DLC unlocker по умолчанию", "Stitch DLC unlocker by default"))}</span></label>
                  <label class="check-row"><input class="storm-check" type="checkbox" id="rtDefaultAutoTags" checked/><span>${app.esc(tr("rt_auto_tags", "Добавлять авто-теги по умолчанию", "Append auto-tags by default"))}</span></label>
                </div>
                <div id="rtCloudResult" class="mono selectable" style="font-size:11px;color:var(--cyan);word-break:break-all"></div>
              </div>
            </div>
          </div>
        </div>

        <div id="rtQueueWrap" style="display:flex;flex-direction:column;gap:6px;flex-shrink:0">
          <div style="display:flex;align-items:center;flex-wrap:wrap;gap:6px">
            <strong style="font-size:12px;white-space:nowrap">${ico("download")} ${app.esc(app.t("rt_queue"))}</strong>
            <select class="storm-select compact" id="rtSpeedMode" style="width:138px" title="${app.esc(app.t("rt_speed_mode"))}">
              <option value="AutoHeadroom" ${(s.RuTrackerSpeedLimitMode || "AutoHeadroom") === "AutoHeadroom" ? "selected" : ""}>${app.esc(app.t("rt_speed_auto"))}</option>
              <option value="Manual" ${(s.RuTrackerSpeedLimitMode === "Manual" || s.RuTrackerSpeedLimitMode === "Custom") ? "selected" : ""}>${app.esc(app.t("rt_speed_manual"))}</option>
              <option value="Unlimited" ${s.RuTrackerSpeedLimitMode === "Unlimited" ? "selected" : ""}>${app.esc(app.t("rt_speed_unlim"))}</option>
            </select>
            <span id="rtSpeedManualWrap" class="${(s.RuTrackerSpeedLimitMode === "Manual" || s.RuTrackerSpeedLimitMode === "Custom") ? "" : "hidden"}" style="display:inline-flex;align-items:center;gap:4px">
              <input class="storm-input tabular" id="rtSpeedManualMb" type="number" step="0.5" min="0" max="10000" value="${Number(s.RuTrackerGlobalSpeedLimitMbPerSec || 0) > 0 ? Number(s.RuTrackerGlobalSpeedLimitMbPerSec) : ""}" placeholder="${app.esc(app.t("rt_speed_mb_unit"))}" title="${app.esc(app.t("rt_speed_manual_mb"))}" style="width:76px;height:26px;font-size:11.4px"/>
              <span style="font-size:11px;color:var(--muted);white-space:nowrap">${app.esc(app.t("rt_speed_mb_unit"))}</span>
            </span>
            <div class="grow"></div>
            <button class="btn-3d btn-sm btn-emerald" id="rtKeepSeeding" type="button">${ico("refresh")}<span>${app.esc(tr("rt_keep_all_seeding", "Оставить всё на раздаче", "Keep all active queue for seeding"))}</span></button>
            <button class="btn-3d btn-sm btn-ghost" id="rtPauseAll" type="button">${ico("pause")}<span>${app.esc(app.t("btn_pause_all"))}</span></button>
            <button class="btn-3d btn-sm btn-ghost" id="rtResumeAll" type="button">${ico("play")}<span>${app.esc(app.t("btn_resume_all"))}</span></button>
            <button class="btn-3d btn-sm btn-ghost" id="rtClearDone" type="button">${ico("trash")}<span>${app.esc(app.t("rt_clear_done"))}</span></button>
          </div>
          <div class="rt-dock" id="rtTransfersDock"></div>
        </div>
      </div>`,
      {
        sizeCls: "modal-xl",
        footHtml: `<button class="btn-3d btn-ghost" id="rtFootOpen" type="button">${ico("external")}<span>${app.esc(app.t("rt_open_browser"))}</span></button>
       <button class="btn-3d btn-amber" id="rtFootMods" type="button">${ico("download")}<span>${app.esc(app.t("rt_dl_mods_bind"))}</span></button>
       <button class="btn-3d btn-primary" id="rtFootBuild" type="button">${ico("multi")}<span>${app.esc(app.t("rt_dl_build_tasks"))}</span></button>
       <button class="btn-3d btn-ghost" id="rtFootClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
        iconName: "rutracker",
        resizableKey: "RuTrackerModal"
      }
    );

    const dock = body.querySelector("#rtTransfersDock");
    renderTransfersDock(dock);

    function applyTabLayout() {
      const pT = body.querySelector("#rtPaneTopics");
      const pF = body.querySelector("#rtPaneFiles");
      const pC = body.querySelector("#rtPaneCloud");
      const bento = body.querySelector("#rtBento");
      const qWrap = body.querySelector("#rtQueueWrap");
      const isQ = activeTab === "downloads" || activeTab === "seeding";
      bento.classList.toggle("hidden", isQ);
      pT.classList.toggle("hidden", activeTab === "cloud");
      pF.classList.toggle("hidden", activeTab === "cloud");
      pC.classList.toggle("hidden", activeTab === "files");
      qWrap.style.flex = isQ ? "1" : "0 0 auto";
      dock.dataset.seedingOnly = activeTab === "seeding" ? "1" : "0";
      dock.style.maxHeight = isQ ? "460px" : "120px";
      bento.style.gridTemplateColumns = "";
      bento.classList.toggle("rt-bento-files", activeTab === "files");
      bento.classList.toggle("rt-bento-cloud", activeTab === "cloud");
      renderTransfersDock(dock);
    }

    function applyInspectPayload(targetTopic, data, isQuick) {
      if (Array.isArray(data.files) && data.files.length) {
        targetTopic.files = data.files;
        selectedFileIdxs = new Set(data.files.map((_, idx) => idx));
      }
      if (data.torrentPath) targetTopic.torrent_path = data.torrentPath;
      if (data.titleId) targetTopic.title_id = data.titleId;
      if (data.displayVersion) targetTopic.display_version = data.displayVersion;
      if (data.internalVersion != null && Number(data.internalVersion) > 0) {
        targetTopic.internal_version = Number(data.internalVersion) || 0;
      }
      if (Array.isArray(data.dlcNames) && (data.dlcNames.length || !isQuick)) {
        targetTopic.dlc_names = data.dlcNames;
      }
      if (!isQuick && Array.isArray(data.cloudLinks)) {
        inspectedCloud = data.cloudLinks;
      } else if (Array.isArray(data.cloudLinks) && data.cloudLinks.length) {
        inspectedCloud = data.cloudLinks;
      }
      if (!userModifiedSlots && Array.isArray(data.slots) && data.slots.length) {
        gameSlots = data.slots.map((sl, si) => normalizeSlot(sl, si));
        fileSlotMap = buildSlotMapFromSlots(gameSlots, targetTopic.files || []);
      } else if (gameSlots[0]) {
        const s0 = (Array.isArray(data.slots) && data.slots[0]) || {};
        if (!gameSlots[0].titleId) gameSlots[0].titleId = targetTopic.title_id || s0.titleId || "";
        if (!gameSlots[0].displayVersion) gameSlots[0].displayVersion = targetTopic.display_version || s0.displayVersion || "";
        if (!gameSlots[0].internalVersion) gameSlots[0].internalVersion = targetTopic.internal_version || Number(s0.internalVersion || 0);
        if ((!gameSlots[0].dlcNames || !gameSlots[0].dlcNames.length) && Array.isArray(targetTopic.dlc_names)) gameSlots[0].dlcNames = targetTopic.dlc_names;
        if (!gameSlots[0].iconUrl && s0.iconUrl) gameSlots[0].iconUrl = s0.iconUrl;
      }
      if (data.posterUrl) posterUrl = data.posterUrl;
    }

    async function selectAndInspectTopic(topic) {
      if (!topic) return;
      const mySeq = ++inspectSeq;
      const reqTid = String(topic.topic_id || "");
      userModifiedSlots = false;
      selectedTopic = topic;
      selectedFileIdxs = new Set((selectedTopic.files || []).map((_, idx) => idx));
      inspectedCloud = selectedTopic.cloud_links || [];
      gameSlots = [normalizeSlot({
        slotIndex: 1,
        title: selectedTopic.game_name || selectedTopic.title || "Game #1",
        titleId: selectedTopic.title_id || "",
        displayVersion: selectedTopic.display_version || "",
        internalVersion: selectedTopic.internal_version || 0,
        dlcNames: selectedTopic.dlc_names || [],
        format: "NSZ",
        fileIndices: Array.from(selectedFileIdxs),
        enabled: true
      }, 0)];
      fileSlotMap = {};
      posterUrl = "";
      loadingFiles = true;
      // Preserve left-list scroll position by toggling .active in-place instead of resetting innerHTML
      body.querySelectorAll("#rtTopicsList .rt-topic").forEach((b) => {
        const idx = Number(b.dataset.rti);
        const bt = (window.__rtSortedCache || [])[idx];
        b.classList.toggle("active", !!(bt && bt.topic_id === reqTid));
      });
      renderFiles();
      renderCloud();

      // Phase 1: Instant zero-network cached metadata & TitleDB lookup (<5ms)
      const qRes = await app.ipc("rutracker_quick_meta", {
        topicId: reqTid,
        infoHash: topic.info_hash || "",
        title: topic.title || ""
      });
      if (mySeq !== inspectSeq || !selectedTopic || String(selectedTopic.topic_id || "") !== reqTid) {
        return;
      }
      if (qRes && qRes.ok && qRes.data) {
        const prevDv = selectedTopic.display_version || "";
        applyInspectPayload(selectedTopic, qRes.data, true);
        if ((selectedTopic.display_version || "") !== prevDv) renderTopics();
        if (qRes.data.fromCache === true) {
          loadingFiles = false;
          renderFiles();
          renderCloud();
          return;
        }
        renderFiles();
        renderCloud();
      }

      // Phase 2: Parallel live HTML + torrent/filetree inspection with strict staleness guard
      const res = await app.ipc("rutracker_inspect_files", {
        topicId: reqTid,
        infoHash: topic.info_hash || "",
        title: topic.title || ""
      });
      if (mySeq !== inspectSeq || !selectedTopic || String(selectedTopic.topic_id || "") !== reqTid) {
        return;
      }
      loadingFiles = false;
      if (res && res.ok && res.data) {
        const prevDv2 = selectedTopic.display_version || "";
        applyInspectPayload(selectedTopic, res.data, false);
        if ((selectedTopic.display_version || "") !== prevDv2) renderTopics();
        if (res.data.cfChallenge) app.toast("warn", app.t("rt_cf_check"));
      }
      renderFiles();
      renderCloud();
    }

    function renderTopics(resetScroll) {
      const list = body.querySelector("#rtTopicsList");
      const prevScroll = resetScroll ? 0 : (list ? list.scrollTop : 0);
      const fLow = topicFilterText.toLowerCase();
      const sorted = hits
        .filter((t) => !fLow || (t.title + " " + t.game_name + " " + t.title_id).toLowerCase().includes(fLow))
        .slice()
        .sort((a, b) => sortMode === "size" ? (b.size_bytes - a.size_bytes) : (b.seeds - a.seeds));
      window.__rtSortedCache = sorted;
      body.querySelector("#rtCount").textContent = String(sorted.length);
      if (!sorted.length) {
        list.innerHTML = `<div style="color:var(--muted);text-align:center;padding:18px">${app.esc(app.t("rt_no_matches"))}</div>`;
        return;
      }
      list.innerHTML = sorted.slice(0, 150).map((t, i) => `
        <button class="rt-topic ${selectedTopic && selectedTopic.topic_id === t.topic_id ? "active" : ""}" data-rti="${i}" type="button">
          <div class="rt-topic-title">${app.esc(t.game_name || t.title)}</div>
          <div style="display:flex;flex-wrap:wrap;gap:4px;align-items:center">
            ${t.has_rus ? '<span class="badge ok">RUS</span>' : ""}
            ${t.display_version ? `<span class="badge info tabular">${app.esc(t.display_version)}</span>` : ""}
            <span class="badge accent tabular">▲ ${t.seeds || 0}</span>
            <span class="badge tabular">${fmtBytes(t.size_bytes)}</span>
          </div>
        </button>
      `).join("");
      list.scrollTop = prevScroll;
      list.querySelectorAll("[data-rti]").forEach((btn) => {
        btn.onclick = () => selectAndInspectTopic(sorted[Number(btn.dataset.rti)]);
      });
    }

    function updateRtToolbarLabels() {
      const tBtn = body.querySelector("#rtToggleSlots");
      if (tBtn) {
        const sp = tBtn.querySelector("span");
        if (sp) sp.textContent = allSlotsCollapsed
          ? tr("rt_expand_slots", "Развернуть слоты", "Expand slots")
          : tr("rt_collapse_slots", "Свернуть слоты", "Collapse slots");
      }
      const vBtn = body.querySelector("#rtViewToggle");
      if (vBtn) {
        const sp = vBtn.querySelector("span");
        if (sp) sp.textContent = fileViewMode === "tree"
          ? tr("rt_view_flat", "Плоский список", "Flat list")
          : tr("rt_view_tree", "Дерево категорий", "Category tree");
      }
    }

    function renderFiles() {
      const fb = body.querySelector("#rtFilesBody");
      updateRtToolbarLabels();
      if (!selectedTopic) {
        fb.innerHTML = `<div style="color:var(--muted);padding:16px;text-align:center">${app.esc(app.t("rt_select_topic"))}</div>`;
        return;
      }
      const files = selectedTopic.files || [];
      const fLow = fileFilterText.toLowerCase();
      const topicMeta = {
        displayVersion: selectedTopic.display_version || selectedTopic.displayVersion || "",
        internalVersion: Number(selectedTopic.internal_version != null ? selectedTopic.internal_version : (selectedTopic.internalVersion || 0)),
        titleId: selectedTopic.title_id || selectedTopic.titleId || "",
        dlcNames: collectDlcNames(selectedTopic.dlc_names || selectedTopic.dlcNames, files)
      };
      const slotDlcCache = {};
      const slotHtml = gameSlots.length ? `
        <div style="display:flex;flex-direction:column;gap:5px;padding-bottom:6px;border-bottom:1px solid var(--border)">
          <div style="font-size:11.2px;font-weight:800;color:var(--muted)">${app.esc(app.t("rt_slots_hdr"))} (${gameSlots.length})</div>
          ${gameSlots.map((sl, si) => {
            const hasCustom = !!(sl.titleEn || sl.titleRu || sl.publisher || sl.iconPath || sl.badgePreset || sl.audioPath || sl.outputFilename || sl.modNameRomFs || sl.modNameExeFs);
            const xm = sl.extraLinksMap || { update: "", dlc: "", mod: "", rus: "" };
            const isCol = !!sl.collapsed;
            const slotFiles = gameSlots.length === 1
              ? files
              : files.filter((_, fIdx) => (fileSlotMap[fIdx] != null ? fileSlotMap[fIdx] : 0) === si);
            const slotMeta = {
              displayVersion: sl.displayVersion || (gameSlots.length === 1 ? topicMeta.displayVersion : ""),
              internalVersion: Number(sl.internalVersion || (gameSlots.length === 1 ? topicMeta.internalVersion : 0)),
              titleId: sl.titleId || (gameSlots.length === 1 ? topicMeta.titleId : ""),
              dlcNames: collectDlcNames(sl.dlcNames, slotFiles)
            };
            slotDlcCache[String(si)] = slotMeta.dlcNames;
            return `<div class="rt-slot-card${isCol ? " rt-slot-collapsed" : ""}" style="flex-wrap:wrap">
            <button class="storm-sq-btn storm-sq-xs" data-rtslot-col="${si}" type="button" title="${app.esc(isCol ? tr("rt_expand_slots", "Развернуть", "Expand") : tr("rt_collapse_slots", "Свернуть", "Collapse"))}"><span style="display:inline-flex;transform:rotate(${isCol ? "-90deg" : "0deg"})">${ico("chev_down")}</span></button>
            <input class="storm-check" type="checkbox" data-rtslot-en="${si}" ${sl.enabled !== false ? "checked" : ""}/>
            ${sl.iconUrl ? `<img class="rt-slot-thumb" data-rtslot-cover="${si}" data-tip="${app.esc(tr("tip_zoom_cover", "Увеличить обложку", "Zoom cover"))}" src="${app.esc(sl.iconUrl)}" alt=""/>` : ""}
            <span class="badge ${hasCustom ? "ok" : "accent"}">${app.esc(app.t("rt_slot_prefix"))} #${si + 1}${hasCustom ? " *" : ""}</span>
            <input class="storm-input" data-rtslot-title="${si}" value="${app.esc(sl.title || "")}" placeholder="${app.esc(app.t("lbl_title_en"))}" style="flex:1;min-width:140px;height:28px;font-size:11.6px"/>
            ${!isCol ? `<select class="storm-select compact" data-rtslot-fmt="${si}" style="width:74px">
              ${["NSZ", "NSP", "XCZ", "XCI"].map((f) => `<option value="${f}" ${(sl.format || "NSZ") === f ? "selected" : ""}>${f}</option>`).join("")}
            </select>
            <button class="btn-3d btn-sm btn-ghost" data-rtslot-studio="${si}" type="button" title="${app.esc(app.t("tool_studio"))}">${ico("studio")}</button>
            ${gameSlots.length > 1 ? `<button class="storm-sq-btn storm-sq-xs danger" data-rtslot-del="${si}" type="button" title="${app.esc(tr("rt_del_slot", "Удалить слот", "Remove slot"))}">${ico("trash")}</button>` : ""}
            ${renderMetaBarHtml(slotMeta, String(si))}
            <div class="rt-slot-outname-row">
              <label class="field-label hv-field-label">${app.esc(app.t("lbl_out_file") || "Имя файла")}</label>
              <textarea class="storm-input storm-textarea mono rt-slot-outname" rows="3" data-rtslot-outname="${si}" data-drop-role="filename" placeholder="${app.esc(app.t("lbl_out_file") || "Output filename")}">${app.esc(sl.outputFilename || "")}</textarea>
            </div>
            <div style="width:100%;display:flex;align-items:center;gap:12px;flex-wrap:wrap;padding-top:2px">
              <label class="check-row" style="font-size:11.2px"><input class="storm-check" type="checkbox" data-rtslot-dlc="${si}" ${sl.stitchDlcUnlocker ? "checked" : ""}/><span>${app.esc(tr("rt_stitch_dlc_short", "Вшить DLC unlocker", "Stitch DLC unlocker"))}</span></label>
              <label class="check-row" style="font-size:11.2px"><input class="storm-check" type="checkbox" data-rtslot-tags="${si}" ${sl.appendAutoTags !== false ? "checked" : ""}/><span>${app.esc(tr("rt_auto_tags_short", "Авто-теги", "Append auto-tags"))}</span></label>
            </div>` : `${gameSlots.length > 1 ? `<button class="storm-sq-btn storm-sq-xs danger" data-rtslot-del="${si}" type="button" title="${app.esc(tr("rt_del_slot", "Удалить слот", "Remove slot"))}">${ico("trash")}</button>` : ""}`}
            <div class="rt-extra-links">
              <div style="font-size:10.8px;font-weight:700;color:var(--muted)">${app.esc(tr("rt_extra_links_hdr", "Дополнительные ссылки (Mega / облако / HTTP / путь)", "Extra links (Mega / cloud / HTTP / local path)"))}</div>
              <div class="rt-extra-row"><span class="badge info" style="min-width:58px;justify-content:center">Update</span><input class="storm-input grow" data-rtslot-x="${si}:update" value="${app.esc(xm.update || "")}" placeholder="${app.esc(tr("rt_extra_upd_ph", "Ссылка на патч", "Update URL"))}" style="height:26px;font-size:11.2px"/></div>
              <div class="rt-extra-row"><span class="badge warn" style="min-width:58px;justify-content:center">DLC</span><input class="storm-input grow" data-rtslot-x="${si}:dlc" value="${app.esc(xm.dlc || "")}" placeholder="${app.esc(tr("rt_extra_dlc_ph", "Ссылка на DLC", "DLC URL"))}" style="height:26px;font-size:11.2px"/></div>
              <div class="rt-extra-row"><span class="badge ok" style="min-width:58px;justify-content:center">Mod</span><input class="storm-input grow" data-rtslot-x="${si}:mod" value="${app.esc(xm.mod || "")}" placeholder="${app.esc(tr("rt_extra_mod_ph", "Ссылка на мод", "Mod URL"))}" style="height:26px;font-size:11.2px"/></div>
              <div class="rt-extra-row"><span class="badge accent" style="min-width:58px;justify-content:center">Rus</span><input class="storm-input grow" data-rtslot-x="${si}:rus" value="${app.esc(xm.rus || "")}" placeholder="${app.esc(tr("rt_extra_rus_ph", "Ссылка на русификатор", "Russian translation URL"))}" style="height:26px;font-size:11.2px"/></div>
            </div>
          </div>`;
          }).join("")}
        </div>` : "";

      const localHtml = localFilesAdded.length ? `<div style="display:flex;flex-wrap:wrap;gap:4px">${localFilesAdded.map((p, i) => `<span class="badge ok">${app.esc(p.split(/[\\/]/).pop())} <button type="button" style="border:0;background:none;color:inherit;cursor:pointer;display:inline-flex;align-items:center" data-rmlocal="${i}" aria-label="${app.esc(app.t("btn_delete"))}">${ico("close")}</button></span>`).join("")}</div>` : "";

      const renderFileRow = (f, idx) => {
        const cls = f.kind === "BASE" ? "accent" : f.kind === "UPDATE" ? "info" : f.kind === "DLC" ? "warn" : f.kind === "MOD" ? "ok" : "";
        const assigned = fileSlotMap[idx] != null ? fileSlotMap[idx] : 0;
        return `<div class="check-row rt-file-row">
          <input class="storm-check" type="checkbox" data-rtf="${idx}" ${selectedFileIdxs.has(idx) ? "checked" : ""}/>
          <span class="badge ${cls}">${app.esc(f.kind || "FILE")}</span>
          <span style="flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:11.4px" title="${app.esc(f.path)}">${app.esc(f.path)}</span>
          ${gameSlots.length > 1 ? `<select class="storm-select compact" data-rtf-slot="${idx}" style="width:76px">${gameSlots.map((_, si) => `<option value="${si}" ${assigned === si ? "selected" : ""}>#${si + 1}</option>`).join("")}</select>` : ""}
          <span class="tabular" style="font-size:10.8px;color:var(--muted)">${fmtBytes(f.size)}</span>
        </div>`;
      };

      const filteredEntries = files
        .map((f, idx) => ({ f, idx }))
        .filter(({ f }) => {
          if (roleFilter !== "ALL" && (f.kind || "OTHER").toUpperCase() !== roleFilter) return false;
          if (fLow && !String(f.path || "").toLowerCase().includes(fLow)) return false;
          return true;
        });

      const catBadgeCls = { Base: "accent", Update: "info", DLC: "warn", Mod: "ok", Other: "" };
      const filesContent = loadingFiles
        ? `<div style="color:var(--cyan);padding:14px;text-align:center">${app.esc(app.t("rt_fetching_files"))}</div>`
        : !files.length
          ? `<div style="color:var(--muted);padding:14px;text-align:center;font-size:12px">${app.esc(app.t("rt_files_empty"))}</div>`
          : !filteredEntries.length
            ? `<div style="color:var(--muted);padding:14px;text-align:center;font-size:12px">${app.esc(app.t("rt_no_matches"))}</div>`
            : fileViewMode === "tree"
              ? RT_CAT_ORDER.map((cat) => {
                  const items = filteredEntries.filter(({ f }) => fileCategory(f) === cat);
                  if (!items.length) return "";
                  const totalCatSize = items.reduce((acc, it) => acc + Number(it.f.size || 0), 0);
                  const isCatCol = collapsedCats.has(cat);
                  const allSel = items.every((it) => selectedFileIdxs.has(it.idx));
                  return `<div class="rt-cat-group">
                    <div class="rt-cat-hdr" data-rtcat-toggle="${cat}">
                      <div style="display:flex;align-items:center;gap:6px;min-width:0">
                        <span style="display:inline-flex;transform:rotate(${isCatCol ? "-90deg" : "0deg"})">${ico("chev_down")}</span>
                        <span class="badge ${catBadgeCls[cat] || ""}">${cat}</span>
                        <span class="tabular" style="color:var(--muted)">(${items.length})</span>
                      </div>
                      <div style="display:flex;align-items:center;gap:6px">
                        <span class="tabular" style="font-size:10.8px;color:var(--muted)">${fmtBytes(totalCatSize)}</span>
                        <button class="btn-3d btn-sm btn-ghost" data-rtcat-sel="${cat}" type="button" style="height:22px;padding:0 7px;font-size:10.6px">${app.esc(allSel ? tr("rt_none_files", "Снять", "None") : tr("rt_all_files", "Все", "All"))}</button>
                      </div>
                    </div>
                    ${!isCatCol ? items.map(({ f, idx }) => renderFileRow(f, idx)).join("") : ""}
                  </div>`;
                }).join("")
              : filteredEntries.map(({ f, idx }) => renderFileRow(f, idx)).join("");

      fb.innerHTML = `
        <div style="display:flex;flex-direction:column;gap:6px;padding-bottom:6px;border-bottom:1px solid var(--border)">
          <div style="display:flex;flex-wrap:wrap;gap:6px;align-items:center">
            <div style="flex:1;min-width:140px;font-weight:800;font-size:12.4px">${app.esc(selectedTopic.game_name || selectedTopic.title)}</div>
          </div>
          ${gameSlots.length === 1 ? "" : renderMetaBarHtml(topicMeta, "topic")}
        </div>
        ${slotHtml}
        ${localHtml}
        <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap">
          <div class="pill-bar">
            ${["ALL", "BASE", "UPDATE", "DLC", "MOD"].map((r) => `<button class="filter-pill ${roleFilter === r ? "active" : ""}" data-rtrole="${r}" type="button">${r === "ALL" ? app.esc(app.t("flt_all")) : r}</button>`).join("")}
          </div>
          <input class="storm-input grow" id="rtFilesFilter" value="${app.esc(fileFilterText)}" placeholder="${app.esc(app.t("rt_filter_files"))}" style="height:28px;font-size:11.5px;min-width:110px"/>
        </div>
        <div style="display:flex;flex-direction:column;gap:4px">
          ${filesContent}
        </div>`;

      window.StormUI.syncSelects(fb);
      if (app.promoteTooltips) app.promoteTooltips(fb);
      fb.querySelectorAll("[data-rt-copy]").forEach((b) => {
        b.onclick = () => {
          const txt = b.dataset.rtCopy || "";
          if (!txt) return;
          app.ipc("copy_text", { text: txt });
          app.toast("ok", `${app.t("btn_copied")}: ${txt}`);
        };
      });
      fb.querySelectorAll("[data-rt-copy-dlc]").forEach((b) => {
        b.onclick = () => {
          const scope = b.dataset.rtCopyDlc;
          const list = scope === "topic" ? topicMeta.dlcNames : (slotDlcCache[scope] || []);
          if (!list.length) return;
          app.ipc("copy_text", { text: list.join("\n") });
          app.toast("ok", `${tr("rt_copied_dlc", "Скопировано DLC", "Copied DLC")}: ${list.length}`);
        };
      });
      fb.querySelectorAll("[data-rtrole]").forEach((b) => { b.onclick = () => { roleFilter = b.dataset.rtrole; renderFiles(); }; });
      fb.querySelectorAll("[data-rtcat-toggle]").forEach((hdr) => {
        hdr.onclick = (ev) => {
          if (ev.target && ev.target.closest("[data-rtcat-sel]")) return;
          const c = hdr.dataset.rtcatToggle;
          if (collapsedCats.has(c)) collapsedCats.delete(c); else collapsedCats.add(c);
          renderFiles();
        };
      });
      fb.querySelectorAll("[data-rtcat-sel]").forEach((b) => {
        b.onclick = (ev) => {
          ev.stopPropagation();
          const c = b.dataset.rtcatSel;
          const matching = filteredEntries.filter(({ f }) => fileCategory(f) === c);
          const allSel = matching.every((it) => selectedFileIdxs.has(it.idx));
          matching.forEach((it) => { if (allSel) selectedFileIdxs.delete(it.idx); else selectedFileIdxs.add(it.idx); });
          renderFiles();
        };
      });
      const ff = fb.querySelector("#rtFilesFilter");
      if (ff) {
        const applyFileFilter = debounce((val) => {
          fileFilterText = val;
          renderFiles();
          const curFf = fb.querySelector("#rtFilesFilter");
          if (curFf) { curFf.focus(); curFf.setSelectionRange(val.length, val.length); }
        }, 120);
        ff.oninput = (e) => applyFileFilter(e.target.value);
      }
      fb.querySelectorAll("[data-rtf]").forEach((cb) => {
        cb.onchange = () => {
          const idx = Number(cb.dataset.rtf);
          if (cb.checked) selectedFileIdxs.add(idx); else selectedFileIdxs.delete(idx);
        };
      });
      fb.querySelectorAll("[data-rtf-slot]").forEach((sel) => {
        sel.onchange = () => { fileSlotMap[Number(sel.dataset.rtfSlot)] = Number(sel.value); };
      });
      fb.querySelectorAll("[data-rtslot-col]").forEach((b) => {
        b.onclick = () => {
          const sl = gameSlots[Number(b.dataset.rtslotCol)];
          if (sl) { sl.collapsed = !sl.collapsed; renderFiles(); }
        };
      });
      fb.querySelectorAll("[data-rtslot-en]").forEach((cb) => { cb.onchange = () => { gameSlots[Number(cb.dataset.rtslotEn)].enabled = cb.checked; }; });
      fb.querySelectorAll("[data-rtslot-dlc]").forEach((cb) => { cb.onchange = () => { gameSlots[Number(cb.dataset.rtslotDlc)].stitchDlcUnlocker = cb.checked; }; });
      fb.querySelectorAll("[data-rtslot-tags]").forEach((cb) => { cb.onchange = () => { gameSlots[Number(cb.dataset.rtslotTags)].appendAutoTags = cb.checked; }; });
      fb.querySelectorAll("[data-rtslot-x]").forEach((inp) => {
        inp.oninput = () => {
          const [siStr, kind] = inp.dataset.rtslotX.split(":");
          const sl = gameSlots[Number(siStr)];
          if (!sl) return;
          if (!sl.extraLinksMap) sl.extraLinksMap = { update: "", dlc: "", mod: "", rus: "" };
          sl.extraLinksMap[kind] = inp.value;
        };
      });
      fb.querySelectorAll("[data-rtslot-title]").forEach((inp) => { inp.oninput = () => { userModifiedSlots = true; const sl = gameSlots[Number(inp.dataset.rtslotTitle)]; sl.title = inp.value; sl.titleEn = inp.value; }; });
      fb.querySelectorAll("[data-rtslot-outname]").forEach((inp) => {
        inp.oninput = () => {
          userModifiedSlots = true;
          const clean = String(inp.value || "").replace(/[\r\n]+/g, " ");
          if (clean !== inp.value) inp.value = clean;
          gameSlots[Number(inp.dataset.rtslotOutname)].outputFilename = clean;
        };
      });
      fb.querySelectorAll("[data-rtslot-fmt]").forEach((sel) => { sel.onchange = () => { gameSlots[Number(sel.dataset.rtslotFmt)].format = sel.value; }; });
      fb.querySelectorAll("[data-rtslot-del]").forEach((btn) => {
        btn.onclick = () => {
          if (gameSlots.length <= 1) return;
          userModifiedSlots = true;
          const delIdx = Number(btn.dataset.rtslotDel);
          gameSlots.splice(delIdx, 1);
          gameSlots.forEach((sl, idx) => { sl.slotIndex = idx + 1; });
          const nextMap = {};
          Object.keys(fileSlotMap).forEach((k) => {
            const v = Number(fileSlotMap[k]);
            if (v === delIdx) nextMap[k] = 0;
            else if (v > delIdx) nextMap[k] = v - 1;
            else nextMap[k] = v;
          });
          fileSlotMap = nextMap;
          renderFiles();
        };
      });
      fb.querySelectorAll("[data-rtslot-cover]").forEach((imgEl) => {
        imgEl.onclick = (ev) => {
          ev.stopPropagation();
          const sl = gameSlots[Number(imgEl.dataset.rtslotCover)];
          if (!sl || !sl.iconUrl) return;
          const safeName = String(sl.title || (selectedTopic && selectedTopic.game_name) || "cover").replace(/[^a-zA-Z0-9_-]/g, "_").slice(0, 60) || "cover";
          openFullscreenGallery([sl.iconUrl], 0, `${safeName}.png`);
        };
      });
      fb.querySelectorAll("[data-rtslot-studio]").forEach((b) => {
        b.onclick = () => {
          const si = Number(b.dataset.rtslotStudio);
          const sl = gameSlots[si];
          if (!sl) return;
          const old = fb.querySelector("#rtSlotStudioBox");
          if (old) old.remove();
          const box = document.createElement("div");
          box.id = "rtSlotStudioBox";
          box.className = "rt-slot-studio-box";
          box.innerHTML = `
            <div style="grid-column:1/-1;display:flex;align-items:center;justify-content:space-between;font-weight:800;font-size:12px">
              <span>${app.esc(app.t("rt_slot_prefix"))} #${si + 1} - ${app.esc(app.t("tool_studio"))}</span>
              <button class="btn-3d btn-sm btn-ghost" id="rssClose" type="button">${app.esc(app.t("btn_close"))}</button>
            </div>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">${app.esc(app.t("lbl_title_en"))}<input class="storm-input" id="rssEn" value="${app.esc(sl.titleEn || sl.title || "")}"/></label>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">${app.esc(app.t("lbl_title_ru"))}<input class="storm-input" id="rssRu" value="${app.esc(sl.titleRu || "")}"/></label>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">${app.esc(app.t("lbl_publisher"))}<input class="storm-input" id="rssPub" value="${app.esc(sl.publisher || "")}"/></label>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">${app.esc(app.t("cs_badge"))}<select class="storm-select compact" id="rssBadge">
              ${["", "RUS", "RUS+MOD", "60FPS", "HD", "FULL", "UPD", "DLC"].map((bg) => `<option value="${bg}" ${(sl.badgePreset || "") === bg ? "selected" : ""}>${bg || "-"}</option>`).join("")}
            </select></label>
            <div class="rss-icon-drop" style="grid-column:1/-1" id="rssIconDrop" data-drop-role="icon_file" data-target-input="rssIcon" role="button" tabindex="0">
              <div class="rss-icon-thumb" id="rssIconThumb">${ico("image")}</div>
              <div style="flex:1;min-width:0;font-size:11.4px;display:flex;flex-direction:column;gap:2px">
                <strong>${app.esc(app.t("cs_icon"))}</strong>
                <span id="rssIconHint" style="color:var(--muted);overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${app.esc(sl.iconPath ? sl.iconPath.split(/[\\/]/).pop() : tr("rt_icon_drop_hint", "Нажмите или перетащите PNG / JPG / WEBP", "Click or drop PNG / JPG / WEBP"))}</span>
              </div>
              <button class="btn-3d btn-sm btn-ghost" id="rssPickIcon" type="button">${ico("image")}<span>${app.esc(app.t("btn_browse"))}</span></button>
              <button class="btn-3d btn-sm btn-ghost" id="rssClearIcon" type="button" title="${app.esc(app.t("btn_clear"))}">${ico("trash")}</button>
            </div>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">${app.esc(tr("lbl_icon_path", "Путь к иконке", "Icon path"))}<input class="storm-input" id="rssIcon" data-drop-role="icon_file" data-target-input="rssIcon" value="${app.esc(sl.iconPath || "")}" placeholder="icon.png / jpg"/></label>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">${app.esc(app.t("cs_audio"))}<div class="field-row"><input class="storm-input" id="rssAudio" data-drop-role="audio_file" data-target-input="rssAudio" value="${app.esc(sl.audioPath || "")}" placeholder="audio.wav / bcwav"/><button class="btn-3d btn-sm btn-ghost" id="rssPickAudio" type="button" title="${app.esc(app.t("btn_browse"))}">${ico("audio")}</button><button class="btn-3d btn-sm btn-ghost" id="rssClearAudio" type="button" title="${app.esc(app.t("btn_clear"))}">${ico("trash")}</button></div></label>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">${app.esc(tr("cs_mod_romfs", "Имя мода RomFS", "Mod name (RomFS)"))}<input class="storm-input" id="rssModRomFs" value="${app.esc(sl.modNameRomFs || "")}" placeholder="${app.esc(tr("cs_mod_romfs_ph", "Например: Russian Mod", "e.g. Russian Mod"))}"/></label>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">${app.esc(tr("cs_mod_exefs", "Имя мода ExeFS", "Mod name (ExeFS)"))}<input class="storm-input" id="rssModExeFs" value="${app.esc(sl.modNameExeFs || "")}" placeholder="${app.esc(tr("cs_mod_exefs_ph", "Например: 60FPS Patch", "e.g. 60FPS Patch"))}"/></label>
            <div style="grid-column:1/-1;display:flex;justify-content:flex-end;gap:6px">
              <button class="btn-3d btn-sm btn-primary" id="rssSave" type="button">${app.esc(app.t("btn_save"))}</button>
            </div>`;
          fb.prepend(box);
          window.StormUI.syncSelects(box);
          const rssIconInp = box.querySelector("#rssIcon");
          const rssAudioInp = box.querySelector("#rssAudio");
          const rssIconDrop = box.querySelector("#rssIconDrop");
          const rssIconHint = box.querySelector("#rssIconHint");
          const rssIconThumb = box.querySelector("#rssIconThumb");
          const syncRssIconLabel = () => {
            const v = rssIconInp.value.trim();
            if (rssIconHint) rssIconHint.textContent = v ? v.split(/[\\/]/).pop() : tr("rt_icon_drop_hint", "Нажмите или перетащите PNG / JPG / WEBP", "Click or drop PNG / JPG / WEBP");
            if (!v && rssIconThumb) rssIconThumb.innerHTML = ico("image");
          };
          rssIconInp.addEventListener("input", syncRssIconLabel);
          rssIconInp.addEventListener("change", syncRssIconLabel);
          rssIconDrop.addEventListener("click", (ev) => {
            if (ev.target && ev.target.closest("#rssClearIcon")) return;
            app.ipc("pick_files", { mode: "rt_slot_icon" });
          });
          rssIconDrop.addEventListener("keydown", (ev) => {
            if (ev.key === "Enter" || ev.key === " ") { ev.preventDefault(); app.ipc("pick_files", { mode: "rt_slot_icon" }); }
          });
          box.querySelector("#rssPickIcon").onclick = (ev) => { ev.stopPropagation(); app.ipc("pick_files", { mode: "rt_slot_icon" }); };
          box.querySelector("#rssClearIcon").onclick = (ev) => { ev.stopPropagation(); rssIconInp.value = ""; syncRssIconLabel(); };
          box.querySelector("#rssPickAudio").onclick = () => app.ipc("pick_files", { mode: "rt_slot_audio" });
          box.querySelector("#rssClearAudio").onclick = () => { rssAudioInp.value = ""; };
          const showThumb = (dataUrl) => {
            if (!rssIconThumb) return;
            if (typeof dataUrl !== "string" || !/^data:image\/(png|jpeg|jpg|webp|bmp);base64,/i.test(dataUrl)) {
              return;
            }
            rssIconThumb.textContent = "";
            const im = document.createElement("img");
            im.src = dataUrl;
            im.alt = "";
            rssIconThumb.appendChild(im);
          };
          bindMediaDropZone(rssIconDrop, rssIconInp, ["png", "jpg", "jpeg", "webp", "bmp"], showThumb);
          bindMediaDropZone(rssIconInp, rssIconInp, ["png", "jpg", "jpeg", "webp", "bmp"], showThumb);
          bindMediaDropZone(rssAudioInp, rssAudioInp, ["wav", "bcwav"], null);
          box.querySelector("#rssClose").onclick = () => box.remove();
          box.querySelector("#rssSave").onclick = () => {
            userModifiedSlots = true;
            sl.titleEn = box.querySelector("#rssEn").value.trim();
            sl.title = sl.titleEn || sl.title;
            sl.titleRu = box.querySelector("#rssRu").value.trim();
            sl.publisher = box.querySelector("#rssPub").value.trim();
            sl.badgePreset = box.querySelector("#rssBadge").value;
            sl.iconPath = rssIconInp.value.trim();
            sl.audioPath = rssAudioInp.value.trim();
            sl.modNameRomFs = box.querySelector("#rssModRomFs").value.trim();
            sl.modNameExeFs = box.querySelector("#rssModExeFs").value.trim();
            box.remove();
            renderFiles();
            app.toast("ok", app.t("btn_saved"));
          };
        };
      });
      fb.querySelectorAll("[data-rmlocal]").forEach((b) => {
        b.onclick = () => { localFilesAdded.splice(Number(b.dataset.rmlocal), 1); renderFiles(); };
      });
    }

    function renderCloud() {
      const pWrap = body.querySelector("#rtPosterWrap");
      if (posterUrl) {
        pWrap.classList.remove("hidden");
        pWrap.innerHTML = `<img src="${app.esc(posterUrl)}" alt="${app.esc(app.t("rt_poster"))}"/>`;
      } else {
        pWrap.classList.add("hidden");
        pWrap.innerHTML = "";
      }
      const box = body.querySelector("#rtCloudLinks");
      if (!inspectedCloud.length) {
        box.innerHTML = `<div style="color:var(--muted);font-size:11px;padding:2px 6px;text-align:center">${app.esc(app.t("rt_no_cloud_links"))}</div>`;
        return;
      }
      box.innerHTML = inspectedCloud.map((cl, idx) => `
        <div style="display:flex;align-items:center;gap:6px;padding:7px 9px;border-radius:8px;border:1px solid var(--border);background:var(--surface-2)">
          <span class="badge info">${app.esc(cl.provider || "CLOUD")}</span>
          <span style="flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:11.6px" title="${app.esc(cl.url)}">${app.esc(cl.label || cl.url)}</span>
          <button class="btn-3d btn-sm btn-primary" data-rtcl="${idx}" type="button">${ico("download")}</button>
        </div>
      `).join("");
      box.querySelectorAll("[data-rtcl]").forEach((b) => {
        b.onclick = async () => {
          const cl = inspectedCloud[Number(b.dataset.rtcl)];
          const r = await app.ipc("rutracker_download", {
            cloudUrl: cl.url,
            title: cl.label || (selectedTopic && selectedTopic.game_name) || "cloud",
            autoBuild: body.querySelector("#rtAutoBuild").checked,
            deleteSource: body.querySelector("#rtDelSrc").checked
          });
          if (r.ok) app.toast("ok", app.t("st_downloading"));
          else app.toast("err", r.error || "Error");
        };
      });
    }

    async function doSearch(live) {
      const q = body.querySelector("#rtQuery").value.trim();
      const cat = body.querySelector("#rtCat").value;
      const list = body.querySelector("#rtTopicsList");
      if (list && !hits.length) {
        list.innerHTML = `<div class="rt-err-box"><span class="storm-spin"></span><span>${app.esc(tr("cat_media_loading", "Загрузка...", "Loading..."))}</span></div>`;
      }
      const cmd = live ? "rutracker_live_search" : "rutracker_search";
      let r = await app.ipc(cmd, { query: q, category: cat }, 45000);
      if (!r || !r.ok) {
        await new Promise((res) => setTimeout(res, 350));
        r = await app.ipc(cmd, { query: q, category: cat }, 45000);
      }
      if (r && r.ok && r.data) {
        hits = r.data.hits || [];
        renderTopics(true);
        if (live && r.data.fallbackReason) app.toast("warn", r.data.fallbackReason);
        return;
      }
      const errMsg = (r && r.error) || tr("err_server", "Ошибка связи с сервером", "Server communication error");
      if (list) {
        list.innerHTML = `<div class="rt-err-box"><div style="color:var(--rose);font-weight:700">${app.esc(errMsg)}</div><button class="btn-3d btn-sm btn-primary" id="rtRetryBtn" type="button">${ico("retry")}<span>${app.esc(tr("rt_retry", "Повторить", "Retry"))}</span></button></div>`;
        const rb = list.querySelector("#rtRetryBtn");
        if (rb) rb.onclick = () => doSearch(live);
      }
      app.toast("err", errMsg);
    }

    activePickerCallback = async (mode, paths) => {
      if (mode === "torrent" && paths[0]) {
        const r = await app.ipc("rutracker_import_torrent", { path: paths[0] });
        if (r.ok && r.data) {
          selectedTopic = {
            topic_id: "local_" + Date.now(),
            info_hash: r.data.infoHash || "",
            torrent_path: paths[0],
            title: r.data.name || paths[0],
            game_name: r.data.name || paths[0],
            size_bytes: r.data.totalSize || 0,
            seeds: 0,
            files: r.data.files || [],
            cloud_links: []
          };
          selectedFileIdxs = new Set(selectedTopic.files.map((_, i) => i));
          gameSlots = [normalizeSlot({ slotIndex: 1, title: selectedTopic.game_name, format: "NSZ", fileIndices: Array.from(selectedFileIdxs), enabled: true }, 0)];
          renderFiles();
        } else {
          app.toast("err", r.error || "Invalid torrent");
        }
      } else if (mode === "rt_local" && paths.length) {
        paths.forEach((p) => { if (!localFilesAdded.includes(p)) localFilesAdded.push(p); });
        renderFiles();
      } else if (mode === "rt_slot_icon" && paths[0]) {
        const inp = body.querySelector("#rssIcon");
        if (inp) {
          inp.value = paths[0];
          inp.dispatchEvent(new Event("input", { bubbles: true }));
          inp.dispatchEvent(new Event("change", { bubbles: true }));
        }
      } else if (mode === "rt_slot_audio" && paths[0]) {
        const inp = body.querySelector("#rssAudio");
        if (inp) {
          inp.value = paths[0];
          inp.dispatchEvent(new Event("input", { bubbles: true }));
          inp.dispatchEvent(new Event("change", { bubbles: true }));
        }
      }
    };
    activeRtLocalDrop = (paths) => {
      if (!Array.isArray(paths) || !paths.length) return false;
      paths.forEach((p) => { if (p && !localFilesAdded.includes(p)) localFilesAdded.push(p); });
      renderFiles();
      return true;
    };

    body.querySelectorAll("[data-rttab]").forEach((b) => {
      b.onclick = () => {
        activeTab = b.dataset.rttab;
        body.querySelectorAll("[data-rttab]").forEach((x) => x.classList.toggle("active", x === b));
        applyTabLayout();
      };
    });
    const openNetSettings = () => {
      closeModal();
      app.settingsTab = "net";
      app.openSettingsModal();
    };
    const btnNet1 = body.querySelector("#rtOpenNetSettings");
    if (btnNet1) btnNet1.onclick = openNetSettings;
    body.querySelector("#rtCfCheck").onclick = () => app.ipc("open_turnstile", { url: (s.RuTrackerMirror || "https://rutracker.org").trim() });
    body.querySelector("#rtImportTorrent").onclick = () => app.ipc("pick_files", { mode: "torrent" });
    body.querySelector("#rtAddSlot").onclick = () => {
      userModifiedSlots = true;
      gameSlots.push(normalizeSlot({ slotIndex: gameSlots.length + 1, title: `${app.t("rt_slot_prefix")} #${gameSlots.length + 1}`, format: "NSZ", fileIndices: [], enabled: true }, gameSlots.length));
      renderFiles();
    };
    body.querySelector("#rtAutoSplit").onclick = async () => {
      if (!selectedTopic) return;
      const r = await app.ipc("rt_auto_split_slots", {
        topicTitle: selectedTopic.title || selectedTopic.game_name || "",
        files: selectedTopic.files || []
      });
      if (r.ok && r.data && Array.isArray(r.data.slots) && r.data.slots.length) {
        allSlotsCollapsed = false;
        userModifiedSlots = true;
        gameSlots = r.data.slots.map((sl, si) => normalizeSlot(sl, si));
        fileSlotMap = buildSlotMapFromSlots(gameSlots, selectedTopic.files || []);
        renderFiles();
        app.toast("ok", `${tr("rt_slots_split_ok", "Слотов создано", "Slots created")}: ${gameSlots.length}`);
      } else {
        app.toast("err", (r && r.error) || tr("rt_no_matches", "Нет совпадений", "No matches"));
      }
    };
    body.querySelector("#rtToggleSlots").onclick = () => {
      allSlotsCollapsed = !allSlotsCollapsed;
      gameSlots.forEach((sl) => { sl.collapsed = allSlotsCollapsed; });
      renderFiles();
    };
    body.querySelector("#rtViewToggle").onclick = () => {
      fileViewMode = fileViewMode === "tree" ? "flat" : "tree";
      renderFiles();
    };
    body.querySelector("#rtDelSrc").onchange = async (e) => {
      const checked = !!e.target.checked;
      const ns = Object.assign({}, app.state.settings, { RuTrackerDeleteSourceOnSuccess: checked });
      app.state.settings = ns;
      await app.ipc("save_settings", ns);
    };
    body.querySelector("#rtDefaultStitchDlc").onchange = (e) => {
      defaultStitchDlc = !!e.target.checked;
      gameSlots.forEach((sl) => { sl.stitchDlcUnlocker = defaultStitchDlc; });
      renderFiles();
    };
    body.querySelector("#rtDefaultAutoTags").onchange = (e) => {
      defaultAppendTags = !!e.target.checked;
      gameSlots.forEach((sl) => { sl.appendAutoTags = defaultAppendTags; });
      renderFiles();
    };
    body.querySelector("#rtKeepSeeding").onclick = async () => {
      const r = await app.ipc("rt_keep_all_seeding", {});
      if (r.ok && r.data) {
        if (app.state.settings) app.state.settings.RuTrackerAutoSeed = !!r.data.autoSeed;
        app.toast("ok", `${tr("rt_keep_seed_ok", "Оставлено на раздаче", "Kept for seeding")}: ${r.data.count || 0}`);
      } else {
        app.toast("err", (r && r.error) || "Error");
      }
    };
    body.querySelector("#rtAddPc").onclick = () => app.ipc("pick_files", { mode: "rt_local" });
    body.querySelector("#rtTopicsFilter").oninput = debounce((e) => { topicFilterText = e.target.value; renderTopics(true); }, 120);
    body.querySelector("#rtBtnSearch").onclick = () => doSearch(false);
    body.querySelector("#rtBtnLive").onclick = () => doSearch(true);
    body.querySelector("#rtQuery").addEventListener("keydown", (e) => { if (e.key === "Enter") doSearch(false); });
    body.querySelector("#rtCat").onchange = () => doSearch(false);
    body.querySelector("#rtSort").onchange = (e) => { sortMode = e.target.value; renderTopics(true); };
    body.querySelectorAll("[data-rtchip]").forEach((b) => {
      b.onclick = () => { body.querySelector("#rtQuery").value = b.dataset.rtchip; doSearch(false); };
    });
    body.querySelector("#rtSelAll").onclick = () => {
      if (!selectedTopic) return;
      selectedFileIdxs = new Set((selectedTopic.files || []).map((_, i) => i));
      renderFiles();
    };
    body.querySelector("#rtSelNone").onclick = () => { selectedFileIdxs.clear(); renderFiles(); };
    body.querySelector("#rtSelMods").onclick = () => {
      if (!selectedTopic) return;
      selectedFileIdxs = new Set();
      (selectedTopic.files || []).forEach((f, i) => { if (f.kind !== "BASE") selectedFileIdxs.add(i); });
      renderFiles();
    };
    body.querySelector("#rtResolveCloud").onclick = async () => {
      const u = body.querySelector("#rtManualCloud").value.trim();
      if (!u) return;
      const r = await app.ipc("resolve_cloud", { url: u });
      body.querySelector("#rtCloudResult").textContent = r.ok ? (r.data.directUrl || "") : (r.error || "");
    };
    body.querySelector("#rtDlCloud").onclick = async () => {
      const u = body.querySelector("#rtManualCloud").value.trim();
      if (!u) return;
      const r = await app.ipc("rutracker_download", {
        cloudUrl: u,
        title: (selectedTopic && selectedTopic.game_name) || "cloud",
        autoBuild: body.querySelector("#rtAutoBuild").checked,
        deleteSource: body.querySelector("#rtDelSrc").checked
      });
      if (r.ok) app.toast("ok", app.t("st_downloading"));
      else app.toast("err", r.error || "Error");
    };
    body.querySelector("#rtPauseAll").onclick = () => app.ipc("rutracker_queue_action", { action: "pause_all" });
    body.querySelector("#rtResumeAll").onclick = () => app.ipc("rutracker_queue_action", { action: "resume_all" });
    body.querySelector("#rtClearDone").onclick = () => app.ipc("rutracker_queue_action", { action: "clear_done" });
    const rtSpeedModeEl = body.querySelector("#rtSpeedMode");
    const rtSpeedManualWrap = body.querySelector("#rtSpeedManualWrap");
    const rtSpeedManualEl = body.querySelector("#rtSpeedManualMb");
    const rtSpeedBannerBadge = body.querySelector("#rtSpeedBannerBadge");
    const syncRtSpeedUi = () => {
      const m = rtSpeedModeEl ? rtSpeedModeEl.value : "AutoHeadroom";
      const isMan = m === "Manual" || m === "Custom";
      if (rtSpeedManualWrap) rtSpeedManualWrap.classList.toggle("hidden", !isMan);
      const mb = rtSpeedManualEl ? Math.max(0, Number(rtSpeedManualEl.value || 0)) : 0;
      if (rtSpeedBannerBadge) {
        rtSpeedBannerBadge.textContent = isMan && mb > 0
          ? `${app.t("rt_speed_manual")}: ${mb} ${app.t("rt_speed_mb_unit")}`
          : (m === "Unlimited" ? app.t("rt_speed_unlim") : (isMan ? app.t("rt_speed_manual") : app.t("rt_speed_auto")));
      }
      if (window.StormUI && window.StormUI.syncSelects) window.StormUI.syncSelects(body);
    };
    const saveRtSpeedLimit = async () => {
      if (!app.state.settings) return;
      const m = rtSpeedModeEl ? rtSpeedModeEl.value : "AutoHeadroom";
      const rawMb = rtSpeedManualEl ? Number(rtSpeedManualEl.value || 0) : 0;
      const mb = Number.isFinite(rawMb) && rawMb > 0 ? Math.min(10000, rawMb) : 0;
      app.state.settings.RuTrackerSpeedLimitMode = m;
      app.state.settings.RuTrackerGlobalSpeedLimitMbPerSec = mb;
      syncRtSpeedUi();
      const res = await app.ipc("save_settings", app.state.settings);
      if (res && !res.ok) app.toast("err", res.error || "Failed to save speed limit");
    };
    if (rtSpeedModeEl) rtSpeedModeEl.addEventListener("change", saveRtSpeedLimit);
    if (rtSpeedManualEl) {
      rtSpeedManualEl.addEventListener("change", saveRtSpeedLimit);
      rtSpeedManualEl.addEventListener("blur", saveRtSpeedLimit);
      rtSpeedManualEl.addEventListener("keydown", (ev) => {
        if (ev.key === "Enter") { ev.preventDefault(); saveRtSpeedLimit(); }
      });
    }
    syncRtSpeedUi();

    document.getElementById("rtFootClose").onclick = closeModal;
    document.getElementById("rtFootOpen").onclick = () => {
      if (!selectedTopic) return;
      app.ipc("open_external", { url: `${s.RuTrackerMirror || "https://rutracker.org"}/forum/viewtopic.php?t=${selectedTopic.topic_id}` });
    };
    document.getElementById("rtFootMods").onclick = async () => {
      const u = body.querySelector("#rtManualCloud").value.trim() || (inspectedCloud[0] && inspectedCloud[0].url);
      if (u) {
        const r = await app.ipc("rutracker_download", {
          cloudUrl: u, title: (selectedTopic && selectedTopic.game_name) || "mod",
          autoBuild: false, deleteSource: body.querySelector("#rtDelSrc").checked
        });
        if (r.ok) app.toast("ok", app.t("rt_dl_mods_bind"));
        else app.toast("err", r.error || "Error");
      } else if (selectedTopic) {
        const modIdxs = (selectedTopic.files || []).map((f, i) => f.kind === "MOD" || f.kind === "UPDATE" ? i : -1).filter((i) => i >= 0);
        const r = await app.ipc("rutracker_download", {
          infoHash: selectedTopic.info_hash, torrentPath: selectedTopic.torrent_path || "",
          title: selectedTopic.title, onlyFiles: modIdxs.length ? modIdxs : null,
          autoBuild: false, deleteSource: body.querySelector("#rtDelSrc").checked
        });
        if (r.ok) app.toast("ok", app.t("rt_dl_mods_bind"));
        else app.toast("err", r.error || "Error");
      }
    };
    document.getElementById("rtFootBuild").onclick = async () => {
      if (!selectedTopic) return;
      const files = selectedTopic.files || [];
      const only = selectedFileIdxs.size && selectedFileIdxs.size < files.length ? Array.from(selectedFileIdxs) : null;
      const firstFmt = (gameSlots[0] && gameSlots[0].format) || "NSZ";
      const slotMapObj = {};
      const putMap = (k, v) => {
        slotMapObj[String(k)] = Number(v);
        const fobj = files[Number(k)];
        if (fobj && fobj.path) {
          const base = String(fobj.path).split(/[\\/]/).pop();
          if (base) slotMapObj[base] = Number(v);
          slotMapObj[fobj.path] = Number(v);
        }
      };
      if (fileSlotMap && fileSlotMap.forEach) { fileSlotMap.forEach((v, k) => putMap(k, v)); }
      else if (fileSlotMap && typeof fileSlotMap === "object") { Object.keys(fileSlotMap).forEach((k) => putMap(k, fileSlotMap[k])); }
      const r = await app.ipc("rutracker_download", {
        infoHash: selectedTopic.info_hash,
        torrentPath: selectedTopic.torrent_path || "",
        title: selectedTopic.title,
        onlyFiles: only,
        autoBuild: true,
        targetFormat: firstFmt.toLowerCase(),
        slots: gameSlots.slice(0, 10).map((sl, si) => ({
          index: si,
          enabled: sl.enabled !== false,
          title: sl.title || "",
          outputFilename: sl.outputFilename || "",
          titleEn: sl.titleEn || "",
          titleRu: sl.titleRu || "",
          publisher: sl.publisher || "",
          titleId: sl.titleId || "",
          displayVersion: sl.displayVersion || "",
          format: sl.format || "NSZ",
          iconPath: sl.iconPath || "",
          badgePreset: sl.badgePreset || "",
          badgeText: sl.badgeText || "",
          audioPath: sl.audioPath || "",
          modNameRomFs: sl.modNameRomFs || "",
          modNameExeFs: sl.modNameExeFs || "",
          extraLinks: serializeExtraLinks(sl),
          stitchDlcUnlocker: !!sl.stitchDlcUnlocker,
          appendAutoTags: sl.appendAutoTags !== false
        })),
        fileSlotMap: slotMapObj,
        localPaths: localFilesAdded,
        deleteSource: body.querySelector("#rtDelSrc").checked
      });
      if (r.ok) app.toast("ok", app.t("rt_dl_build_tasks"));
      else app.toast("err", r.error || "Download failed");
    };

    renderCloud();
    await doSearch(false);
    if (initialTopicId) {
      const match = hits.find((t) => String(t.topic_id) === initialTopicId) || {
        topic_id: initialTopicId,
        info_hash: "",
        title: initialQuery || initialTopicId,
        game_name: initialQuery || initialTopicId,
        files: [],
        cloud_links: []
      };
      if (!hits.some((t) => String(t.topic_id) === initialTopicId)) {
        hits.unshift(match);
      }
      await selectAndInspectTopic(match);
    }
  }

  // ==================== 2. VIRTUAL ROMFS AND EXEFS INSPECTOR ====================
  function openInspector(initialPath) {
    const app = window.STORM_APP;
    let treeData = null;
    let activeEntry = "";
    let activeInner = "";
    let destDir = "";
    let activeSection = "ALL";
    let pendingExtractMode = "single";

    const body = openModal(
      app.t("tool_inspector"),
      `<div style="display:flex;flex-direction:column;gap:10px;height:100%;min-height:0">
        <div class="field-row" style="flex-wrap:wrap">
          <input class="storm-input grow" id="inspPath" value="${app.esc(initialPath || "")}" placeholder="${app.esc(app.t("insp_ph"))}"/>
          <button class="btn-3d btn-ghost" id="inspPick" type="button">${ico("folder")}<span>${app.esc(app.t("btn_browse"))}</span></button>
          <button class="btn-3d btn-primary" id="inspGo" type="button">${ico("inspector")}<span>${app.esc(app.t("insp_go"))}</span></button>
          <button class="btn-3d btn-amber" id="inspDec3ds" type="button">${ico("unlock")}<span>${app.esc(app.t("btn_dec_3ds") || "Decrypt 3DS")}</span></button>
        </div>
        <div class="field-row" style="flex-wrap:wrap;gap:6px">
          <div class="pill-bar" id="inspSectionPills">
            ${[
              ["ALL", app.t("flt_all")],
              ["Control", "Control"],
              ["Container", "Container"],
              ["RomFS", "RomFS"],
              ["ExeFS", "ExeFS"]
            ].map(([val, lbl]) => `<button class="filter-pill ${val === "ALL" ? "active" : ""}" data-insp-sec="${val}" type="button">${app.esc(lbl)}</button>`).join("")}
          </div>
          <input class="storm-input grow" id="inspFilter" placeholder="${app.esc(app.t("search_ph"))}" style="min-width:140px"/>
          <button class="btn-3d btn-sm btn-emerald" id="inspExtractFiltered" type="button" disabled>${ico("download")}<span>${app.esc(tr("insp_extract_filtered", "Извлечь всё по фильтру", "Extract all filtered"))}</span></button>
          <span class="badge accent" id="inspMeta">NSP / XCI / NUP / 3DS</span>
        </div>
        <div id="inspDestRow" class="hidden" style="display:flex;align-items:center;gap:6px;flex-wrap:wrap">
          <span class="badge info mono" id="inspDestPill" style="max-width:100%;overflow:hidden;text-overflow:ellipsis"></span>
          <button class="btn-3d btn-sm btn-ghost" id="inspClearDest" type="button">${app.esc(app.t("btn_clear"))}</button>
        </div>
        <div class="insp-grid">
          <div class="insp-tree" id="inspTree"><div class="empty-state" style="padding:46px 18px">${ico("inspector")}<div>${app.esc(app.t("insp_ph"))}</div></div></div>
          <div class="insp-preview">
            <div style="display:flex;align-items:center;gap:6px">
              <strong style="font-size:12px;flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap" id="inspSelName">${app.esc(app.t("insp_preview"))}</strong>
              <button class="btn-3d btn-sm btn-emerald hidden" id="inspExtract" type="button">${ico("download")}<span>${app.esc(app.t("insp_extract"))}</span></button>
            </div>
            <div id="inspPreviewBox" style="flex:1;overflow:auto;display:flex;flex-direction:column;justify-content:center"><div class="empty-state">${ico("image")}<div>${app.esc(app.t("insp_preview"))}</div></div></div>
          </div>
        </div>
      </div>`,
      "modal-xl",
      null,
      "inspector"
    );

    const updateDestUi = () => {
      const row = body.querySelector("#inspDestRow");
      const pill = body.querySelector("#inspDestPill");
      if (!row || !pill) return;
      if (destDir) {
        row.classList.remove("hidden");
        pill.textContent = destDir;
        pill.title = destDir;
      } else {
        row.classList.add("hidden");
        pill.textContent = "";
      }
    };

    activePickerCallback = (mode, paths) => {
      if (mode === "inspector" && paths[0]) {
        body.querySelector("#inspPath").value = paths[0];
        inspect();
      } else if (mode === "extract_dest" && paths[0]) {
        destDir = paths[0];
        updateDestUi();
        if (pendingExtractMode === "filtered") doExtractFiltered();
        else doExtract();
      }
    };

    const decBtn = body.querySelector("#inspDec3ds");
    if (decBtn) decBtn.onclick = async () => {
      const fp = body.querySelector("#inspPath").value.trim();
      if (!fp) return;
      const r = await app.ipc("decrypt_3ds_file", { path: fp });
      app.toast(r.ok ? "ok" : "err", r.ok ? (r.data.outputPath || "OK") : r.error);
    };
    async function doExtract() {
      const fp = body.querySelector("#inspPath").value.trim();
      const r = await app.ipc("extract_virtual_file", { path: fp, entry: activeEntry, innerPath: activeInner, destDir });
      if (r.ok) app.toast("ok", r.data.saved || destDir);
      else app.toast("err", r.error || "Error");
    }
    async function doExtractFiltered() {
      const fp = body.querySelector("#inspPath").value.trim();
      if (!fp || !destDir) return;
      const query = body.querySelector("#inspFilter").value.trim();
      const section = activeSection === "ALL" ? "" : activeSection;
      const r = await app.ipc("extract_filtered_virtual_files", { path: fp, destDir, section, query });
      if (r.ok && r.data) {
        const cnt = Number(r.data.extractedCount || 0);
        const errs = Array.isArray(r.data.errors) ? r.data.errors : [];
        app.toast(cnt > 0 || !errs.length ? "ok" : "warn", `${tr("insp_extracted_cnt", "Извлечено файлов", "Extracted files")}: ${cnt} -> ${r.data.destDir || destDir}`);
        if (errs.length) app.toast("warn", `${tr("insp_extract_errs", "Ошибок при извлечении", "Extraction errors")}: ${errs.length} (${errs[0]})`);
      } else {
        app.toast("err", (r && r.error) || "Error");
      }
    }

    function renderTree() {
      const wrap = body.querySelector("#inspTree");
      if (!treeData) return;
      const q = body.querySelector("#inspFilter").value.toLowerCase();
      const sec = activeSection;
      const rows = [];
      (treeData.entries || []).forEach((e) => {
        if ((!q || String(e.name || "").toLowerCase().includes(q)) && (sec === "ALL" || sec === "Container")) {
          rows.push(`<div class="insp-item ${activeEntry === e.name && !activeInner ? "active" : ""}" data-en="${app.esc(e.name)}" data-in="">
            <span class="mono" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${ico("chip")} ${app.esc(e.name)}</span>
            <span class="badge info">${app.esc(e.type || "Container")} | ${fmtBytes(e.size)}</span>
          </div>`);
        }
        (e.files || []).forEach((f) => {
          if (sec !== "ALL" && String(f.section || "").toLowerCase() !== sec.toLowerCase()) return;
          if (q && !String(f.path || "").toLowerCase().includes(q)) return;
          rows.push(`<div class="insp-item ${activeEntry === e.name && activeInner === f.path ? "active" : ""}" style="padding-left:22px" data-en="${app.esc(e.name)}" data-in="${app.esc(f.path)}">
            <span class="mono" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${app.esc(f.path)}</span>
            <span class="tabular" style="font-size:10.5px;color:var(--text)">${app.esc(f.section)} | ${fmtBytes(f.size)}</span>
          </div>`);
        });
      });
      wrap.innerHTML = rows.join("") || `<div style="color:var(--muted);padding:12px">${app.esc(app.t("rt_no_matches"))}</div>`;
      wrap.querySelectorAll(".insp-item").forEach((el) => {
        el.onclick = async () => {
          activeEntry = el.dataset.en;
          activeInner = el.dataset.in;
          renderTree();
          body.querySelector("#inspSelName").textContent = activeInner || activeEntry;
          body.querySelector("#inspExtract").classList.remove("hidden");
          const pbox = body.querySelector("#inspPreviewBox");
          pbox.innerHTML = `<div style="color:var(--muted);padding:10px">...</div>`;
          const r = await app.ipc("inspect_file_preview", {
            path: body.querySelector("#inspPath").value.trim(),
            entry: activeEntry,
            innerPath: activeInner
          });
          if (!r.ok) {
            pbox.innerHTML = `<div style="color:var(--rose)">${app.esc(r.error || "Error")}</div>`;
          } else if (r.data.kind === "image") {
            pbox.innerHTML = `<img src="${r.data.dataUrl}" alt="preview"/>`;
          } else {
            pbox.innerHTML = `<pre class="log-view" style="flex:1">${app.esc(r.data.text || "")}</pre>`;
          }
        };
      });
    }

    async function inspect() {
      const fp = body.querySelector("#inspPath").value.trim();
      if (!fp) return;
      const r = await app.ipc("inspect_romfs", { path: fp });
      if (!r.ok) { app.toast("err", r.error || "Error"); return; }
      treeData = r.data;
      body.querySelector("#inspMeta").textContent = `${treeData.container || ""} | ${(treeData.entries || []).length}`;
      body.querySelector("#inspExtractFiltered").disabled = false;
      renderTree();
    }

    body.querySelector("#inspPick").onclick = () => app.ipc("pick_files", { mode: "inspector" });
    body.querySelector("#inspGo").onclick = inspect;
    body.querySelector("#inspFilter").oninput = renderTree;
    body.querySelectorAll("[data-insp-sec]").forEach((b) => {
      b.onclick = () => {
        activeSection = b.dataset.inspSec;
        body.querySelectorAll("[data-insp-sec]").forEach((x) => x.classList.toggle("active", x === b));
        renderTree();
      };
    });
    body.querySelector("#inspExtract").onclick = () => {
      pendingExtractMode = "single";
      if (destDir) doExtract();
      else app.ipc("pick_folder", { target: "extract_dest" });
    };
    body.querySelector("#inspExtractFiltered").onclick = () => {
      if (!treeData) return;
      pendingExtractMode = "filtered";
      if (destDir) doExtractFiltered();
      else app.ipc("pick_folder", { target: "extract_dest" });
    };
    body.querySelector("#inspClearDest").onclick = () => { destDir = ""; updateDestUi(); };
    if (initialPath) inspect();
  }

  // ==================== 3. NACP / SMDH AND VISUAL ICON BADGE STUDIO ====================
  function openControlStudio(initialPath, initialEn, initialRu, initialPub, initialOpts) {
    const app = window.STORM_APP;
    const initModRomFs = (initialOpts && initialOpts.modNameRomFs) || "";
    const initModExeFs = (initialOpts && initialOpts.modNameExeFs) || "";
    const MULTI_BADGES = ["RUS", "MOD", "60FPS", "UPD", "DLC", "CHEATS"];
    const badgeColor = (lbl) => {
      const t = String(lbl || "").toUpperCase();
      if (t.includes("RUS") || t === "RU") return "rgba(22, 163, 74, 0.92)";
      if (t.includes("60") || t.includes("FPS")) return "rgba(14, 165, 233, 0.92)";
      if (t.includes("DLC")) return "rgba(139, 92, 246, 0.92)";
      if (t.includes("UPD")) return "rgba(20, 184, 166, 0.92)";
      if (t.includes("CHEAT")) return "rgba(236, 72, 153, 0.92)";
      if (t.includes("MOD")) return "rgba(245, 158, 11, 0.92)";
      if (t.includes("EXEFS") || t.includes("PATCH") || t.includes("HD") || t.includes("4K")) return "rgba(99, 102, 241, 0.92)";
      return "rgba(245, 158, 11, 0.92)";
    };
    const isCornerToken = (tok) => ["tl", "tr", "bl", "br", "bottom"].includes(String(tok || "").toLowerCase());

    const body = openModal(
      app.t("tool_studio"),
      `<div class="cs-bento">
        <div class="cs-section-card" style="align-items:center">
          <div id="csPreviewBox" data-drop-role="icon_file" data-target-input="csIcon" style="width:192px;height:192px;border-radius:8px;border:1px solid var(--border-strong);background:var(--bg-2);display:flex;align-items:center;justify-content:center;position:relative;overflow:hidden;cursor:pointer">
            <canvas id="csPreviewCanvas" width="256" height="256" style="width:192px;height:192px;display:block"></canvas>
            <img id="csPreviewImg" src="" alt="" style="display:none"/>
          </div>
          <div id="csMetaInfo" class="mono" style="font-size:11px;color:var(--muted);text-align:center;word-break:break-all"></div>
          <div class="inline-op-status hidden" id="csStatusBox" style="width:100%"><span class="storm-spin"></span><span id="csStatusText">${app.esc(tr("op_applying", "Применяю изменения без пересборки...", "Applying changes in-place..."))}</span></div>
        </div>
        <div class="cs-form-stack">
          <div class="cs-section-card">
            <div class="cat-det-card-head"><span class="cat-det-card-head-title">${ico("folder")}<span>${app.esc(tr("cat_blk_info", "Файлы и названия", "Files and titles"))}</span></span></div>
            <div class="field-block">
              <label class="field-label">${app.esc(app.t("cs_in"))}</label>
              <div class="field-row"><input class="storm-input mono" id="csIn" value="${app.esc(initialPath || "")}"/><button class="btn-3d btn-sm btn-ghost" id="csPickIn" type="button">${app.esc(app.t("btn_browse"))}</button><button class="btn-3d btn-sm btn-ghost" id="csReadMeta" type="button">${ico("retry")}</button></div>
            </div>
            <div class="field-block">
              <label class="field-label">${app.esc(app.t("cs_out"))}</label>
              <input class="storm-input mono" id="csOut" value="${app.esc(initialPath || "")}"/>
            </div>
            <div class="cs-grid-2">
              <div class="field-block">
                <label class="field-label">${app.esc(app.t("lbl_title_en"))}</label>
                <input class="storm-input" id="csEn" value="${app.esc(initialEn || "")}"/>
              </div>
              <div class="field-block">
                <label class="field-label">${app.esc(app.t("lbl_title_ru"))}</label>
                <input class="storm-input" id="csRu" value="${app.esc(initialRu || "")}"/>
              </div>
            </div>
            <div class="field-block">
              <label class="field-label">${app.esc(app.t("lbl_publisher"))}</label>
              <input class="storm-input" id="csPub" value="${app.esc(initialPub || "")}"/>
            </div>
          </div>
          <div class="cs-section-card">
            <div class="cat-det-card-head"><span class="cat-det-card-head-title">${ico("image")}<span>${app.esc(tr("cs_multi_badges", "Комбинируемые бейджи на иконке", "Combinable icon badges"))}</span></span></div>
            <div class="cs-grid-2">
              <div class="field-block">
                <label class="field-label">${app.esc(tr("cs_mod_romfs", "Имя мода RomFS", "Mod name (RomFS)"))}</label>
                <input class="storm-input" id="csModRomFs" value="${app.esc(initModRomFs)}" placeholder="${app.esc(tr("cs_mod_romfs_ph", "Например: Russian Mod", "e.g. Russian Mod"))}"/>
              </div>
              <div class="field-block">
                <label class="field-label">${app.esc(tr("cs_mod_exefs", "Имя мода ExeFS", "Mod name (ExeFS)"))}</label>
                <input class="storm-input" id="csModExeFs" value="${app.esc(initModExeFs)}" placeholder="${app.esc(tr("cs_mod_exefs_ph", "Например: 60FPS Patch", "e.g. 60FPS Patch"))}"/>
              </div>
              <div class="field-block">
                <label class="field-label">${app.esc(app.t("cs_icon"))}</label>
                <div class="field-row"><input class="storm-input" id="csIcon" data-drop-role="icon_file" data-target-input="csIcon"/><button class="btn-3d btn-sm btn-ghost" id="csPickIcon" type="button">${ico("image")}</button><button class="btn-3d btn-sm btn-ghost" id="csClearIcon" type="button" title="${app.esc(app.t("btn_clear"))}">${ico("trash")}</button></div>
              </div>
              <div class="field-block">
                <label class="field-label">${app.esc(app.t("cs_audio"))}</label>
                <div class="field-row"><input class="storm-input" id="csAudio" data-drop-role="audio_file" data-target-input="csAudio"/><button class="btn-3d btn-sm btn-ghost" id="csPickAudio" type="button">${ico("audio")}</button><button class="btn-3d btn-sm btn-ghost" id="csClearAudio" type="button" title="${app.esc(app.t("btn_clear"))}">${ico("trash")}</button></div>
              </div>
            </div>
            <div class="badge-multi-grid" id="csBadgeGrid">
              ${MULTI_BADGES.map((b) => `<label class="badge-chk-pill"><input class="storm-check cs-badge-chk" type="checkbox" value="${b}"/><span>${b}</span></label>`).join("")}
            </div>
            <div class="cs-grid-2">
              <div class="field-block">
                <label class="field-label">${app.esc(app.t("cs_badge"))}</label>
                <input class="storm-input" id="csBadge" placeholder="${app.esc(tr("cs_badge_custom_ph", "Свой текст: HD, 4K, ENG", "Custom text: HD, 4K, ENG"))}"/>
              </div>
              <div class="field-block">
                <label class="field-label">${app.esc(app.t("cs_badge_pos"))}</label>
                <select class="storm-select" id="csBadgePos">
                  <option value="bottom">${app.esc(app.t("pos_bottom"))}</option>
                  <option value="tr">${app.esc(app.t("pos_tr"))}</option>
                  <option value="tl">${app.esc(app.t("pos_tl"))}</option>
                  <option value="br">${app.esc(app.t("pos_br"))}</option>
                  <option value="bl">${app.esc(app.t("pos_bl"))}</option>
                </select>
              </div>
            </div>
          </div>
        </div>
      </div>`,
      "modal-lg",
      `<button class="btn-3d btn-primary" id="csApply" type="button">${ico("check")}<span>${app.esc(app.t("cs_apply"))}</span></button>
       <button class="btn-3d btn-ghost" id="csClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "studio"
    );

    const canvas = body.querySelector("#csPreviewCanvas");
    const img = body.querySelector("#csPreviewImg");

    const collectBadges = () => {
      const seen = new Set();
      const labels = [];
      const addTok = (tok) => {
        const clean = String(tok || "").trim();
        if (!clean) return;
        if (isCornerToken(clean) || clean.toLowerCase() === "none") return;
        const up = clean.toUpperCase();
        if (!seen.has(up)) { seen.add(up); labels.push(up); }
      };
      body.querySelectorAll(".cs-badge-chk:checked").forEach((c) => addTok(c.value));
      String(body.querySelector("#csBadge").value || "").split(/[,;]/).forEach(addTok);
      const mr = (body.querySelector("#csModRomFs").value || "").trim();
      const me = (body.querySelector("#csModExeFs").value || "").trim();
      if (mr) addTok("MOD");
      if (me) addTok(me.toLowerCase().includes("60") ? "60FPS" : "EXEFS");
      return labels;
    };

    const renderBadgePreview = () => {
      if (!canvas) return;
      const ctx = canvas.getContext("2d");
      if (!ctx) return;
      const W = canvas.width;
      const H = canvas.height;
      ctx.clearRect(0, 0, W, H);
      if (img && img.complete && img.naturalWidth > 0) {
        ctx.drawImage(img, 0, 0, W, H);
      } else {
        const grad = ctx.createLinearGradient(0, 0, W, H);
        grad.addColorStop(0, "#1e293b");
        grad.addColorStop(1, "#0f172a");
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, W, H);
        ctx.strokeStyle = "rgba(148, 163, 184, 0.35)";
        ctx.lineWidth = 4;
        ctx.strokeRect(18, 18, W - 36, H - 36);
        ctx.fillStyle = "rgba(148, 163, 184, 0.65)";
        ctx.font = "700 22px sans-serif";
        ctx.textAlign = "center";
        ctx.textBaseline = "middle";
        ctx.fillText("ICON", W / 2, H / 2);
      }
      const labels = collectBadges();
      if (!labels.length) return;
      const pos = body.querySelector("#csBadgePos").value || "bottom";
      const pad = 10;
      const gap = 6;
      const pillH = labels.length > 6 ? 26 : 30;
      const fontSize = labels.length > 6 ? 14 : 16;
      ctx.font = `800 ${fontSize}px sans-serif`;
      const items = labels.map((lbl) => ({
        lbl,
        w: Math.max(44, Math.min(W - pad * 2, Math.ceil(ctx.measureText(lbl).width) + 18))
      }));

      // Wrap badges into rows matching icon width
      const rows = [];
      let curRow = [];
      let curW = 0;
      items.forEach((it) => {
        const nextW = curRow.length ? curW + gap + it.w : it.w;
        if (curRow.length && nextW > W - pad * 2) {
          rows.push({ items: curRow, w: curW });
          curRow = [it];
          curW = it.w;
        } else {
          curRow.push(it);
          curW = nextW;
        }
      });
      if (curRow.length) rows.push({ items: curRow, w: curW });

      const isTop = pos.startsWith("t");
      rows.forEach((row, rIdx) => {
        const by = isTop
          ? pad + rIdx * (pillH + gap)
          : H - pad - pillH - (rows.length - 1 - rIdx) * (pillH + gap);
        let bx = pos === "bottom"
          ? Math.round((W - row.w) / 2)
          : (pos.endsWith("l") ? pad : W - pad - row.w);
        row.items.forEach((it) => {
          const rx = bx;
          const ry = by;
          const rw = it.w;
          const rh = pillH;
          ctx.fillStyle = badgeColor(it.lbl);
          ctx.beginPath();
          if (ctx.roundRect) ctx.roundRect(rx, ry, rw, rh, 6);
          else ctx.rect(rx, ry, rw, rh);
          ctx.fill();
          ctx.strokeStyle = "rgba(255, 255, 255, 0.88)";
          ctx.lineWidth = 2;
          ctx.stroke();
          ctx.fillStyle = "#ffffff";
          ctx.font = `800 ${fontSize}px sans-serif`;
          ctx.textAlign = "center";
          ctx.textBaseline = "middle";
          ctx.fillText(it.lbl, rx + rw / 2, ry + rh / 2 + 1);
          bx += rw + gap;
        });
      });
    };

    const loadMeta = async (fp) => {
      if (!fp) return;
      const r = await app.ipc("read_control_metadata", { path: fp });
      if (r.ok && r.data) {
        const d = r.data;
        if (!body.querySelector("#csEn").value && d.titleEn) body.querySelector("#csEn").value = d.titleEn;
        if (!body.querySelector("#csRu").value && d.titleRu) body.querySelector("#csRu").value = d.titleRu;
        if (!body.querySelector("#csPub").value && d.publisher) body.querySelector("#csPub").value = d.publisher;
        if (d.iconDataUrl) {
          img.onload = renderBadgePreview;
          img.src = d.iconDataUrl;
        }
        body.querySelector("#csMetaInfo").textContent = `${d.format || ""} ${d.titleId || ""} ${d.displayVersion || ""}`.trim();
        renderBadgePreview();
      }
    };

    body.querySelectorAll(".cs-badge-chk").forEach((chk) => {
      chk.addEventListener("change", () => {
        const pill = chk.closest(".badge-chk-pill");
        if (pill) pill.classList.toggle("active", chk.checked);
        renderBadgePreview();
      });
    });
    body.querySelector("#csBadge").addEventListener("input", renderBadgePreview);
    body.querySelector("#csBadgePos").addEventListener("change", renderBadgePreview);
    body.querySelector("#csModRomFs").addEventListener("input", renderBadgePreview);
    body.querySelector("#csModExeFs").addEventListener("input", renderBadgePreview);
    body.querySelector("#csReadMeta").onclick = () => {
      body.querySelector("#csEn").value = "";
      body.querySelector("#csRu").value = "";
      body.querySelector("#csPub").value = "";
      loadMeta(body.querySelector("#csIn").value.trim());
    };
    renderBadgePreview();
    if (initialPath) setTimeout(() => loadMeta(initialPath), 50);

    activePickerCallback = (mode, paths) => {
      if (mode === "control_in" && paths[0]) { body.querySelector("#csIn").value = paths[0]; body.querySelector("#csOut").value = paths[0]; }
      if (mode === "icon" && paths[0]) body.querySelector("#csIcon").value = paths[0];
      if (mode === "audio" && paths[0]) body.querySelector("#csAudio").value = paths[0];
    };
    body.querySelector("#csPickIn").onclick = () => app.ipc("pick_files", { mode: "control_in" });
    body.querySelector("#csPickIcon").onclick = () => app.ipc("pick_files", { mode: "icon" });
    body.querySelector("#csPickAudio").onclick = () => app.ipc("pick_files", { mode: "audio" });
    const csIconInp = body.querySelector("#csIcon");
    const csAudioInp = body.querySelector("#csAudio");
    const csPreviewBox = body.querySelector("#csPreviewBox");
    body.querySelector("#csClearIcon").onclick = () => { csIconInp.value = ""; img.src = ""; renderBadgePreview(); };
    body.querySelector("#csClearAudio").onclick = () => { csAudioInp.value = ""; };
    csPreviewBox.addEventListener("click", () => app.ipc("pick_files", { mode: "icon" }));
    const onCsPreview = (dataUrl) => { img.src = dataUrl; img.onload = () => renderBadgePreview(); };
    bindMediaDropZone(csPreviewBox, csIconInp, ["png", "jpg", "jpeg", "webp", "bmp"], onCsPreview);
    bindMediaDropZone(csIconInp, csIconInp, ["png", "jpg", "jpeg", "webp", "bmp"], onCsPreview);
    bindMediaDropZone(csAudioInp, csAudioInp, ["wav", "bcwav"], null);
    document.getElementById("csClose").onclick = closeModal;
    const csApplyBtn = document.getElementById("csApply");
    const csStatusBox = body.querySelector("#csStatusBox");
    let csBusy = false;
    csApplyBtn.onclick = async () => {
      if (csBusy) return;
      csBusy = true;
      csApplyBtn.disabled = true;
      if (csStatusBox) csStatusBox.classList.remove("hidden");
      try {
        const checkedBadges = Array.from(body.querySelectorAll(".cs-badge-chk:checked")).map((c) => c.value);
        const customBadge = body.querySelector("#csBadge").value.trim();
        const badgePos = body.querySelector("#csBadgePos").value || "bottom";
        const badgesCsv = checkedBadges.join(",");
        const badgesWithPos = checkedBadges.length && badgePos !== "br" ? `${badgePos},${badgesCsv}` : badgesCsv;
        const badgePreset = checkedBadges.length ? `${badgePos},${badgesCsv}` : badgePos;
        const modNameRomFs = body.querySelector("#csModRomFs").value.trim();
        const modNameExeFs = body.querySelector("#csModExeFs").value.trim();
        const r = await app.ipc("patch_control_inplace", {
          inputPath: body.querySelector("#csIn").value.trim(),
          outputPath: body.querySelector("#csOut").value.trim(),
          titleEn: body.querySelector("#csEn").value.trim(),
          titleRu: body.querySelector("#csRu").value.trim(),
          publisher: body.querySelector("#csPub").value.trim(),
          iconPath: body.querySelector("#csIcon").value.trim(),
          badges: badgesWithPos,
          badgePreset,
          badgeText: customBadge,
          badgePos,
          modNameRomFs,
          modNameExeFs,
          bannerAudioPath: body.querySelector("#csAudio").value.trim(),
        }, 600000);
        if (r && r.ok) { app.toast("ok", app.t("cs_ok")); closeModal(); }
        else app.toast("err", (r && r.error) || "Patch failed");
      } finally {
        csBusy = false;
        if (csApplyBtn) csApplyBtn.disabled = false;
        if (csStatusBox) csStatusBox.classList.add("hidden");
      }
    };
  }

  // ==================== 4. DIRECT CONSOLE SENDER (HTTP / QR / FTP + LAN SCAN) ====================
  function openSender(initialPaths) {
    const app = window.STORM_APP;
    const body = openModal(
      app.t("tool_sender"),
      `<div class="sender-grid">
        <div style="display:flex;flex-direction:column;gap:8px">
          <div class="field-block">
            <label class="field-label">${app.esc(app.t("mc_inputs"))}</label>
            <textarea class="storm-textarea mono" id="sndPaths" rows="5">${app.esc((initialPaths || []).join("\n"))}</textarea>
          </div>
          <div class="field-row">
            <button class="btn-3d btn-sm btn-ghost" id="sndPick" type="button">${ico("add_file")}<span>${app.esc(app.t("btn_add_files"))}</span></button>
            <input class="storm-input tabular" id="sndPort" value="8765" style="max-width:95px"/>
            <button class="btn-3d btn-sm btn-primary" id="sndStart" type="button">${ico("qr")}<span>${app.esc(app.t("snd_start"))}</span></button>
            <button class="btn-3d btn-sm btn-danger" id="sndStop" type="button">${ico("stop")}<span>${app.esc(app.t("snd_stop"))}</span></button>
            <select class="storm-select compact desktop-only" id="sndDbiTarget" style="width:142px"><option value="microsd">5: MicroSD</option><option value="nand">6: NAND</option></select>
            <button class="btn-3d btn-sm btn-amber desktop-only" id="sndUsb" type="button">${ico("chip")}<span>DBI USB</span></button>
            <button class="btn-3d btn-sm btn-emerald" id="sndSdCopy" type="button">${ico("folder")}<span>SD / USB</span></button>
          </div>
          <div class="cat-progress-bar hidden" id="sndCopyProgWrap">
            <span id="sndCopyProgText" class="tabular" style="font-size:11.5px;font-weight:700"></span>
            <div class="prog-track grow"><div class="prog-fill info" id="sndCopyProgFill" style="width:0%"></div></div>
          </div>
          <div class="setting-section">
            <div style="display:flex;align-items:center;justify-content:space-between">
              <h4>${ico("sender")}<span>${app.esc(app.t("snd_ftp"))}</span></h4>
              <button class="btn-3d btn-sm btn-ghost" id="sndScanLan" type="button">${ico("search")}<span>${app.esc(app.t("snd_scan"))}</span></button>
            </div>
            <div id="sndLanList" style="display:flex;flex-wrap:wrap;gap:6px"></div>
            <div class="field-row">
              <input class="storm-input" id="ftpHost" placeholder="192.168.1.50"/>
              <input class="storm-input tabular" id="ftpPort" value="5000" style="max-width:85px"/>
            </div>
            <div class="field-row">
              <input class="storm-input" id="ftpRemote" value="/sdmc/switch/install/"/>
              <button class="btn-3d btn-sm btn-emerald" id="ftpSend" type="button">${ico("upload")}<span>${app.esc(app.t("snd_upload"))}</span></button>
            </div>
          </div>
        </div>
        <div class="setting-section" style="align-items:center;justify-content:center;text-align:center">
          <div id="sndQr" style="background:#fff;padding:10px;border-radius:8px;min-width:200px;min-height:200px;display:flex;align-items:center;justify-content:center"></div>
          <div class="mono selectable" id="sndUrl" style="font-size:11.5px;color:var(--cyan);word-break:break-all"></div>
        </div>
      </div>`,
      "modal-lg",
      `<button class="btn-3d btn-ghost" id="sndClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "sender"
    );

    activePickerCallback = async (mode, paths) => {
      if (mode === "sender") {
        const cur = body.querySelector("#sndPaths").value.trim();
        body.querySelector("#sndPaths").value = (cur ? cur + "\n" : "") + paths.join("\n");
      } else if (mode === "extract_dest" && paths[0]) {
        const fp = body.querySelector("#sndPaths").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
        if (!fp.length) return;
        const rr = await app.ipc("copy_to_sd_usb", { paths: fp, destDir: paths[0] });
        app.toast(rr.ok ? "ok" : "err", rr.ok ? `${rr.data.copied.length} -> ${paths[0]}` : rr.error);
      }
    };
    body.querySelector("#sndSdCopy").onclick = () => app.ipc("pick_folder", { target: "extract_dest" });
    body.querySelector("#sndPick").onclick = () => app.ipc("pick_files", { mode: "sender" });
    body.querySelector("#sndStart").onclick = async () => {
      const paths = body.querySelector("#sndPaths").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
      const androidBridge = window.StormAndroid || window.AndroidBridge;
      const localIp = (androidBridge && typeof androidBridge.getLocalIp === "function")
        ? String(androidBridge.getLocalIp() || "").trim()
        : "";
      const r = await app.ipc("start_console_sender", { paths, port: Number(body.querySelector("#sndPort").value || 8765), localIp });
      if (r.ok && r.data) {
        body.querySelector("#sndQr").innerHTML = r.data.qrSvg || "";
        body.querySelector("#sndUrl").textContent = (r.data.files && r.data.files[0] && r.data.files[0].url) || `http://${r.data.ip}:${r.data.port}/`;
      } else {
        app.toast("err", r.error || "Error");
      }
    };
    body.querySelector("#sndStop").onclick = async () => {
      await app.ipc("stop_console_sender");
      body.querySelector("#sndQr").innerHTML = "";
      body.querySelector("#sndUrl").textContent = "";
    };
    body.querySelector("#sndUsb").onclick = async () => {
      const paths = body.querySelector("#sndPaths").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
      if (!paths.length) return;
      const tgt = (body.querySelector("#sndDbiTarget") && body.querySelector("#sndDbiTarget").value) || "microsd";
      const r = await app.ipc("dbi_usb_install", { paths, target: tgt });
      app.toast(r.ok ? "ok" : "err", r.ok ? (r.data.device || "OK") : (r.error || "DBI USB error"));
    };
    body.querySelector("#sndScanLan").onclick = async () => {
      const r = await app.ipc("scan_lan_consoles");
      const wrap = body.querySelector("#sndLanList");
      const list = (r.ok && r.data) || [];
      wrap.innerHTML = list.map((c) => {
        const host = c.host || c.ip || "";
        return `<button class="filter-pill" data-lan="${app.esc(host)}" data-lport="${c.port}" type="button">${app.esc(host)}:${c.port}</button>`;
      }).join("") || `<span style="color:var(--muted);font-size:11.5px">${app.esc(app.t("rt_no_matches"))}</span>`;
      wrap.querySelectorAll("[data-lan]").forEach((b) => {
        b.onclick = () => {
          body.querySelector("#ftpHost").value = b.dataset.lan;
          body.querySelector("#ftpPort").value = b.dataset.lport;
        };
      });
    };
    body.querySelector("#ftpSend").onclick = async () => {
      const paths = body.querySelector("#sndPaths").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
      if (!paths.length) return;
      const host = body.querySelector("#ftpHost").value.trim();
      const port = Number(body.querySelector("#ftpPort").value || 5000);
      const baseRemote = body.querySelector("#ftpRemote").value.trim();
      let sent = 0;
      for (const lp of paths) {
        const fname = lp.split(/[\\/]/).pop() || "game.nsp";
        const remotePath = baseRemote.endsWith("/") ? `${baseRemote}${fname}` : (paths.length > 1 ? `${baseRemote}/${fname}` : baseRemote);
        const r = await app.ipc("ftp_upload", { host, port, remotePath, localPath: lp });
        if (!r.ok) { app.toast("err", r.error || "FTP error"); return; }
        sent += 1;
      }
      app.toast("ok", `${app.t("st_completed")} (${sent})`);
    };
    document.getElementById("sndClose").onclick = closeModal;
  }

  // ==================== 5. LIBRARY AUDITOR ====================
  async function openAuditor() {
    const app = window.STORM_APP;
    let auditFolder = "";
    let findings = [];
    let lastQuickSummary = null;

    const body = openModal(
      app.t("tool_auditor"),
      `<div id="audShell" style="display:flex;flex-direction:column;gap:10px;min-height:260px">
        <div class="field-row" style="flex-wrap:wrap;gap:6px;align-items:center">
          <button class="btn-3d btn-sm btn-ghost" id="audBrowseFolder" type="button">${ico("folder")}<span>${app.esc(tr("aud_browse_folder", "Выбрать папку", "Browse folder"))}</span></button>
          <span class="badge info mono hidden" id="audFolderPill" style="max-width:340px;overflow:hidden;text-overflow:ellipsis"></span>
          <button class="btn-3d btn-sm btn-ghost hidden" id="audClearFolder" type="button">${app.esc(app.t("btn_clear"))}</button>
          <div class="grow"></div>
          <button class="btn-3d btn-sm btn-amber" id="audQuickTrim" type="button">${ico("bolt")}<span>${app.esc(tr("aud_quick_trim", "Быстрый Trim и расшифровка", "Quick Trim and Decrypt"))}</span></button>
          <button class="btn-3d btn-sm btn-ghost" id="audRescan" type="button">${ico("refresh")}<span>${app.esc(tr("aud_rescan", "Повторить скан", "Rescan"))}</span></button>
        </div>
        <div id="audQuickBanner" class="hidden"></div>
        <div id="audBody" style="display:flex;flex-direction:column;gap:10px;min-height:180px">
          <div style="color:var(--muted);padding:20px;text-align:center">${app.esc(app.t("aud_scanning"))}</div>
        </div>
      </div>`,
      "modal-xl",
      `<button class="btn-3d btn-primary" id="audEnqueue" type="button">${ico("play")}<span>${app.esc(app.t("aud_enqueue"))}</span></button>
       <button class="btn-3d btn-danger" id="audDelOld" type="button">${ico("trash")}<span>${app.esc(app.t("aud_del_old") || "Delete old patches")}</span></button>
       <button class="btn-3d btn-ghost" id="audExport" type="button">${ico("download")}<span>${app.esc(app.t("aud_export"))}</span></button>
       <button class="btn-3d btn-ghost" id="audClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "auditor"
    );
    document.getElementById("audClose").onclick = closeModal;

    const catMap = {
      Encrypted3ds: "aud_enc_3ds",
      UntrimmedCartridge: "aud_untrimmed",
      UncompressedContainer: "aud_uncomp",
      SupersededUpdate: "aud_old_upd",
      UnmergedSet: "aud_unmerged",
    };

    const updateFolderPill = () => {
      const pill = body.querySelector("#audFolderPill");
      const clr = body.querySelector("#audClearFolder");
      if (auditFolder) {
        pill.textContent = auditFolder;
        pill.title = auditFolder;
        pill.classList.remove("hidden");
        clr.classList.remove("hidden");
      } else {
        pill.textContent = "";
        pill.classList.add("hidden");
        clr.classList.add("hidden");
      }
    };

    const renderQuickBanner = () => {
      const bn = body.querySelector("#audQuickBanner");
      if (!lastQuickSummary) { bn.classList.add("hidden"); bn.innerHTML = ""; return; }
      const d = lastQuickSummary;
      const errs = Array.isArray(d.errors) ? d.errors : [];
      bn.classList.remove("hidden");
      bn.innerHTML = `<div class="setting-section" style="border-color:${d.failed ? "var(--amber)" : "var(--emerald)"}">
        <div style="display:flex;flex-wrap:wrap;gap:8px;align-items:center">
          <span class="badge ok">${app.esc(tr("aud_trimmed_lbl", "Обрезано", "Trimmed"))}: ${Number(d.trimmed || 0)}</span>
          <span class="badge info">${app.esc(tr("aud_decrypted_lbl", "Расшифровано", "Decrypted"))}: ${Number(d.decrypted || 0)}</span>
          <span class="badge ${d.failed ? "err" : ""}">${app.esc(tr("aud_failed_lbl", "Ошибок", "Failed"))}: ${Number(d.failed || 0)}</span>
        </div>
        ${errs.length ? `<div class="mono" style="font-size:11px;color:var(--rose);margin-top:4px;word-break:break-all">${errs.slice(0, 4).map((e) => app.esc(e)).join("<br/>")}${errs.length > 4 ? `<br/>+${errs.length - 4}` : ""}</div>` : ""}
      </div>`;
    };

    async function runAudit() {
      const wrap = body.querySelector("#audBody");
      wrap.innerHTML = `<div style="color:var(--muted);padding:20px;text-align:center">${app.esc(app.t("aud_scanning"))}</div>`;
      const payload = auditFolder ? { folder: auditFolder } : {};
      const r = await app.ipc("audit_library", payload);
      findings = (r.ok && Array.isArray(r.data)) ? r.data : [];
      const totalSave = findings.reduce((s, f) => s + (f.est_savings || 0), 0);
      wrap.innerHTML = `
        <div class="stats-grid">
          <div class="stat-card"><div class="stat-icon">${ico("auditor")}</div><div><div class="stat-val">${findings.length}</div><div class="stat-lbl">${app.esc(app.t("aud_cat"))}</div></div></div>
          <div class="stat-card"><div class="stat-icon">${ico("bolt")}</div><div><div class="stat-val">${fmtBytes(totalSave)}</div><div class="stat-lbl">${app.esc(app.t("aud_save"))}</div></div></div>
        </div>
        <div class="storm-table-wrap">
          <table class="storm-table">
            <thead><tr><th></th><th>${app.esc(app.t("aud_cat"))}</th><th>${app.esc(app.t("col_task"))}</th><th>${app.esc(app.t("aud_detail"))}</th><th>${app.esc(app.t("aud_save"))}</th></tr></thead>
            <tbody>
              ${findings.length ? findings.map((f) => `
                <tr>
                  <td class="center" data-label="#"><input class="storm-check aud-cb" type="checkbox" data-ap="${app.esc(f.path)}" checked/></td>
                  <td data-label="${app.esc(app.t("aud_cat"))}"><span class="badge warn">${app.esc(catMap[f.category] ? app.t(catMap[f.category]) : f.category)}</span></td>
                  <td class="mono col-name" data-col="name" data-label="${app.esc(app.t("col_task"))}" style="max-width:340px;overflow:hidden;text-overflow:ellipsis">${app.esc(f.path)}</td>
                  <td data-label="${app.esc(app.t("aud_detail"))}">${app.esc(f.detail)}</td>
                  <td class="num" data-label="${app.esc(app.t("aud_save"))}">${fmtBytes(f.est_savings)}</td>
                </tr>
              `).join("") : `<tr><td colspan="5" class="center" style="padding:24px;color:var(--text)">${app.esc(app.t("aud_none"))}</td></tr>`}
            </tbody>
          </table>
        </div>`;
    }

    activePickerCallback = (mode, paths) => {
      if (mode === "audit_folder" && paths[0]) {
        auditFolder = paths[0];
        updateFolderPill();
        lastQuickSummary = null;
        renderQuickBanner();
        runAudit();
      }
    };
    body.querySelector("#audBrowseFolder").onclick = () => app.ipc("pick_folder", { target: "audit_folder" });
    body.querySelector("#audClearFolder").onclick = () => {
      auditFolder = "";
      updateFolderPill();
      lastQuickSummary = null;
      renderQuickBanner();
      runAudit();
    };
    body.querySelector("#audRescan").onclick = runAudit;
    body.querySelector("#audQuickTrim").onclick = async () => {
      const checked = Array.from(body.querySelectorAll(".aud-cb:checked")).map((c) => c.dataset.ap);
      const totalCbs = body.querySelectorAll(".aud-cb").length;
      const args = (checked.length && checked.length < totalCbs) ? { paths: checked } : {};
      const btn = body.querySelector("#audQuickTrim");
      btn.disabled = true;
      const rr = await app.ipc("quick_trim_and_decrypt", args);
      btn.disabled = false;
      if (rr.ok && rr.data) {
        lastQuickSummary = rr.data;
        renderQuickBanner();
        const msg = `${tr("aud_trimmed_lbl", "Обрезано", "Trimmed")}: ${rr.data.trimmed || 0}, ${tr("aud_decrypted_lbl", "Расшифровано", "Decrypted")}: ${rr.data.decrypted || 0}, ${tr("aud_failed_lbl", "Ошибок", "Failed")}: ${rr.data.failed || 0}`;
        app.toast(rr.data.failed ? "warn" : "ok", msg);
        await runAudit();
      } else {
        app.toast("err", (rr && rr.error) || "Error");
      }
    };
    document.getElementById("audEnqueue").onclick = async () => {
      const paths = Array.from(body.querySelectorAll(".aud-cb:checked")).map((c) => c.dataset.ap);
      if (!paths.length) return;
      const rr = await app.ipc("enqueue_audit_fixes", { paths });
      if (rr.ok) { app.toast("ok", `${rr.data.added || paths.length}`); closeModal(); }
    };
    document.getElementById("audDelOld").onclick = async () => {
      const oldPaths = findings.filter((f) => f.category === "SupersededUpdate").map((f) => f.path);
      if (!oldPaths.length) { app.toast("info", app.t("aud_none")); return; }
      const ok = await styledConfirm(app.t("aud_del_old") || "Delete old patches", `${oldPaths.length} file(s)?`);
      if (!ok) return;
      const rr = await app.ipc("delete_superseded_patches", { paths: oldPaths });
      if (rr.ok) { app.toast("ok", `${rr.data.deleted} (${fmtBytes(rr.data.freedBytes)})`); await runAudit(); }
      else app.toast("err", rr.error);
    };
    document.getElementById("audExport").onclick = async () => {
      const rr = await app.ipc("export_audit_report");
      if (rr.ok) app.toast("ok", rr.data.path || "OK");
    };
    await runAudit();
  }

  // ==================== 6. MULTI-CARTRIDGE XCI / XCZ ====================
  function openMultiCart() {
    const app = window.STORM_APP;
    let mcFormat = "xci";
    const isAndroid = document.documentElement.classList.contains("is-android");
    const mcPh = (ext) => isAndroid ? `MultiCart.${ext}` : `C:\\Games\\MultiCart.${ext}`;
    const body = openModal(
      app.t("tool_multicart"),
      `<div style="display:flex;flex-direction:column;gap:10px">
        <div class="field-block"><label class="field-label">${app.esc(app.t("mc_inputs"))}</label><textarea class="storm-textarea mono" id="mcPaths" rows="6"></textarea></div>
        <div class="field-row" style="flex-wrap:wrap;gap:6px;align-items:center">
          <button class="btn-3d btn-sm btn-ghost" id="mcPick" type="button">${ico("add_file")}<span>${app.esc(app.t("btn_add_files"))}</span></button>
          <button class="btn-3d btn-sm btn-ghost" id="mcClear" type="button">${ico("trash")}<span>${app.esc(tr("btn_clear", "Очистить файлы", "Clear files"))}</span></button>
          <div class="grow"></div>
          <div class="pill-bar" id="mcFmtBar">
            <button class="filter-pill active" data-mcfmt="xci" type="button">XCI</button>
            <button class="filter-pill" data-mcfmt="xcz" type="button">XCZ</button>
          </div>
        </div>
        <div class="field-block">
          <label class="field-label">${app.esc(app.t("lbl_output"))}</label>
          <div class="field-row">
            <input class="storm-input grow" id="mcOut" placeholder="${app.esc(mcPh("xci"))}"/>
            <button class="btn-3d btn-sm btn-ghost" id="mcPickOut" type="button">${ico("folder")}<span>${app.esc(tr("mc_browse_out", "Папка вывода", "Browse output folder"))}</span></button>
          </div>
        </div>
      </div>`,
      "",
      `<button class="btn-3d btn-primary" id="mcBuild" type="button">${ico("multicart")}<span>${app.esc(app.t("mc_build"))}</span></button>
       <button class="btn-3d btn-ghost" id="mcClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "multicart"
    );

    const setFormat = (fmt) => {
      mcFormat = fmt === "xcz" ? "xcz" : "xci";
      body.querySelectorAll("[data-mcfmt]").forEach((b) => b.classList.toggle("active", b.dataset.mcfmt === mcFormat));
      const outEl = body.querySelector("#mcOut");
      outEl.placeholder = mcPh(mcFormat);
      const cur = outEl.value.trim();
      if (cur) {
        if (/\.(xci|xcz)$/i.test(cur)) outEl.value = cur.replace(/\.(xci|xcz)$/i, `.${mcFormat}`);
        else outEl.value = `${cur}.${mcFormat}`;
      }
    };

    activePickerCallback = (mode, paths) => {
      if (mode === "multicart") {
        const cur = body.querySelector("#mcPaths").value.trim();
        body.querySelector("#mcPaths").value = (cur ? cur + "\n" : "") + paths.join("\n");
      } else if (mode === "multicart_out" && paths[0]) {
        const folder = paths[0].replace(/[\\/]+$/, "");
        const sep = folder.includes("\\") ? "\\" : "/";
        const cur = body.querySelector("#mcOut").value.trim();
        const curName = cur ? cur.split(/[\\/]/).pop().replace(/\.(xci|xcz)$/i, "") : "";
        const stem = curName || "MultiCart";
        body.querySelector("#mcOut").value = `${folder}${sep}${stem}.${mcFormat}`;
      }
    };
    body.querySelectorAll("[data-mcfmt]").forEach((b) => { b.onclick = () => setFormat(b.dataset.mcfmt); });
    body.querySelector("#mcPick").onclick = () => app.ipc("pick_files", { mode: "multicart" });
    body.querySelector("#mcClear").onclick = () => { body.querySelector("#mcPaths").value = ""; };
    body.querySelector("#mcPickOut").onclick = () => app.ipc("pick_folder", { target: "multicart_out" });
    document.getElementById("mcClose").onclick = closeModal;
    document.getElementById("mcBuild").onclick = async () => {
      const paths = body.querySelector("#mcPaths").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
      const outputPath = body.querySelector("#mcOut").value.trim();
      const r = await app.ipc("build_multicart", { paths, outputPath, format: mcFormat });
      if (r.ok) { app.toast("ok", `${r.data.entries} entries (${String(r.data.format || mcFormat).toUpperCase()})`); closeModal(); }
      else app.toast("err", r.error || "Error");
    };
  }

  // ==================== 7. ERROR CODES (LOCALIZED) ====================
  async function openErrorCodes(initialQ) {
    const app = window.STORM_APP;
    let activeCat = "";
    const cats = [
      ["", tr("flt_all", "Все", "All")],
      ["fs", "FS"],
      ["crash", "Crash"],
      ["keys", "Keys"],
      ["net", tr("ec_cat_net", "Сеть", "Network")],
      ["3ds", "3DS"],
    ];
    const body = openModal(
      app.t("tool_errors"),
      `<div style="display:flex;flex-direction:column;gap:10px;height:100%;min-height:0">
        <div class="field-row" style="gap:6px">
          <input class="storm-input grow" id="ecQuery" value="${app.esc(initialQ || "")}" placeholder="2002-0001"/>
          <button class="btn-3d btn-sm btn-ghost" id="ecReset" type="button">${ico("refresh")}<span>${app.esc(tr("btn_reset", "Сбросить", "Reset"))}</span></button>
        </div>
        <div class="ec-cat-strip" id="ecCatStrip">
          ${cats.map(([val, lbl]) => `<button class="ec-cat-chip ${val === "" ? "active" : ""}" data-eccat="${val}" type="button">${app.esc(lbl)}</button>`).join("")}
        </div>
        <div id="ecList" style="flex:1;overflow-y:auto;display:flex;flex-direction:column;gap:7px"></div>
      </div>`,
      "modal-lg",
      `<button class="btn-3d btn-ghost" id="ecClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "errors"
    );
    document.getElementById("ecClose").onclick = closeModal;
    async function load() {
      const q = body.querySelector("#ecQuery").value.trim();
      const r = await app.ipc("error_codes", { query: q || activeCat });
      let items = (r.ok && Array.isArray(r.data)) ? r.data : [];
      if (q && activeCat) {
        items = items.filter((e) => {
          const g = String(e.group || "").toLowerCase();
          const c = String(e.category || "").toLowerCase();
          return g === activeCat || c.includes(activeCat);
        });
      }
      body.querySelector("#ecList").innerHTML = items.length ? items.map((e) => {
        const cause = e.causeKey ? app.t(e.causeKey) : e.cause;
        const fix = e.fixKey ? app.t(e.fixKey) : e.fix;
        return `<div class="setting-section">
          <div style="display:flex;align-items:center;gap:8px">
            <span class="badge warn mono">${app.esc(e.code)}</span>
            <span class="badge info">${app.esc(e.category || e.group || "")}</span>
            <div class="grow"></div>
            <button class="storm-sq-btn storm-sq-xs" data-eccopy="${app.esc(e.code + " - " + cause + " | " + fix)}" title="${app.esc(app.t("btn_copy"))}">${ico("copy")}</button>
          </div>
          <div style="font-size:12.4px"><strong>${app.esc(app.t("ec_cause"))}:</strong> ${app.esc(cause)}</div>
          <div style="font-size:12.2px;color:var(--muted)"><strong>${app.esc(app.t("ec_fix"))}:</strong> ${app.esc(fix)}</div>
        </div>`;
      }).join("") : `<div style="color:var(--muted);text-align:center;padding:24px">${app.esc(tr("rt_no_matches", "Нет совпадений", "No matching codes"))}</div>`;
      body.querySelectorAll("[data-eccopy]").forEach((b) => {
        b.onclick = () => { app.ipc("copy_text", { text: b.dataset.eccopy }); app.toast("ok", app.t("btn_copied")); };
      });
    }
    body.querySelectorAll("[data-eccat]").forEach((b) => {
      b.onclick = () => {
        activeCat = b.dataset.eccat;
        body.querySelectorAll("[data-eccat]").forEach((x) => x.classList.toggle("active", x === b));
        load();
      };
    });
    body.querySelector("#ecReset").onclick = () => {
      activeCat = "";
      body.querySelector("#ecQuery").value = "";
      body.querySelectorAll("[data-eccat]").forEach((x) => x.classList.toggle("active", x.dataset.eccat === ""));
      load();
    };
    body.querySelector("#ecQuery").oninput = load;
    load();
  }

  // ==================== 8. NRO FORWARDER BUILDER ====================
  function openNroForwarder() {
    const app = window.STORM_APP;
    const body = openModal(
      app.t("tool_nro"),
      `<div class="params-grid">
        <div class="field-block span-2"><label class="field-label">NRO</label><div class="field-row"><input class="storm-input" id="nroIn" placeholder="/switch/retroarch/retroarch_switch.nro"/><button class="btn-3d btn-sm btn-ghost" id="nroPick" type="button">${app.esc(app.t("btn_browse"))}</button></div></div>
        <div class="field-block"><label class="field-label">${app.esc(app.t("lbl_title_en"))}</label><input class="storm-input" id="nroEn"/></div>
        <div class="field-block"><label class="field-label">${app.esc(app.t("lbl_title_ru"))}</label><input class="storm-input" id="nroRu"/></div>
        <div class="field-block span-2"><label class="field-label">${app.esc(app.t("lbl_publisher"))}</label><input class="storm-input" id="nroPub" value="STORM TEAM"/></div>
      </div>`,
      "",
      `<button class="btn-3d btn-primary" id="nroCreate" type="button">${ico("homebrew")}<span>${app.esc(app.t("btn_apply"))}</span></button>
       <button class="btn-3d btn-ghost" id="nroClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "homebrew"
    );
    activePickerCallback = (mode, paths) => { if (paths[0]) body.querySelector("#nroIn").value = paths[0]; };
    body.querySelector("#nroPick").onclick = () => app.ipc("pick_files", { mode: "mod" });
    document.getElementById("nroClose").onclick = closeModal;
    document.getElementById("nroCreate").onclick = async () => {
      const p = body.querySelector("#nroIn").value.trim();
      if (!p) return;
      const titleEn = body.querySelector("#nroEn").value.trim();
      const titleRu = body.querySelector("#nroRu").value.trim();
      const publisher = body.querySelector("#nroPub").value.trim();
      await app.ipc("add_tasks", { paths: [p], operation: "homebrew", targetFormat: "nsp", platform: "switch", titleEn, titleRu, publisher });
      app.toast("ok", app.t("st_pending"));
      closeModal();
    };
  }


  function openMultiSelectMenu(title, options, selectedArr, onApply) {
    const app = window.STORM_APP;
    const prevActive = document.activeElement;
    closeSelectMenu();
    _lastSelectTrigger = (prevActive && prevActive !== document.body && document.contains(prevActive)) ? prevActive : null;
    const selSet = new Set(selectedArr || []);
    const portal = document.createElement("div");
    portal.id = "stormSelectPortal";
    portal.className = "ss-portal";
    const card = document.createElement("div");
    card.id = "msPortal";
    card.className = "ss-menu";
    card.setAttribute("role", "dialog");
    card.setAttribute("aria-modal", "true");
    card.setAttribute("aria-label", title);
    card.style.minWidth = "290px";
    card.innerHTML = `<div class="ss-head"><span class="ss-head-title">${app.esc(title)}</span><button type="button" class="storm-sq-btn storm-sq-sm storm-sq-close" id="msClose" aria-label="${app.esc(app.t("btn_close"))}">${ico("close")}</button></div>
      <div style="padding:8px 10px">
        <input class="storm-input ms-portal-search" id="msSearch" placeholder="${app.esc(app.t("search_ph"))}"/>
        <div class="ss-list" id="msList" style="max-height:280px;overflow:auto"></div>
        <div class="ms-actions">
          <button class="btn-3d btn-sm btn-ghost" id="msAll" type="button">${app.esc(app.t("flt_all") || "All")}</button>
          <button class="btn-3d btn-sm btn-ghost" id="msClear" type="button">${app.esc(app.t("btn_clear"))}</button>
          <div class="grow"></div>
          <button class="btn-3d btn-sm btn-primary" id="msApply" type="button">${app.esc(app.t("btn_apply"))}</button>
        </div>
      </div>`;
    portal.appendChild(card);
    document.body.appendChild(portal);
    StormFocusTrap.attach(portal);
    StormEscStack.push("selectPortal", closeSelectMenu);
    const listEl = card.querySelector("#msList");
    const renderList = (q) => {
      const ql = (q || "").toLowerCase();
      const filtered = (options || []).filter((o) => !ql || String(o).toLowerCase().includes(ql)).slice(0, 200);
      listEl.innerHTML = filtered.map((o) => `<label class="ms-row check-row"><input class="storm-check" type="checkbox" value="${app.esc(o)}" ${selSet.has(o) ? "checked" : ""}/><span>${app.esc(o)}</span></label>`).join("") || `<div style="padding:12px;color:var(--text);text-align:center">-</div>`;
      listEl.querySelectorAll("input[type=checkbox]").forEach((cb) => {
        cb.onchange = () => { if (cb.checked) selSet.add(cb.value); else selSet.delete(cb.value); };
      });
    };
    renderList("");
    card.querySelector("#msSearch").oninput = (e) => renderList(e.target.value);
    card.querySelector("#msAll").onclick = () => { (options || []).forEach((o) => selSet.add(o)); renderList(card.querySelector("#msSearch").value); };
    card.querySelector("#msClear").onclick = () => { selSet.clear(); renderList(card.querySelector("#msSearch").value); };
    card.querySelector("#msClose").onclick = closeSelectMenu;
    card.querySelector("#msApply").onclick = () => { closeSelectMenu(); onApply(Array.from(selSet)); };
    portal.addEventListener("click", (ev) => { if (ev.target === portal) closeSelectMenu(); });
  }

  function openFullscreenGallery(urls, startIdx, saveBaseName) {
    const ov = document.getElementById("fsImgOverlay");
    const img = document.getElementById("fsImgEl");
    const cnt = document.getElementById("fsImgCounter");
    if (!ov || !img || !Array.isArray(urls) || !urls.length) return;
    let idx = Math.max(0, Math.min(urls.length - 1, startIdx || 0));
    const paint = () => {
      img.src = urls[idx];
      cnt.textContent = `${idx + 1} / ${urls.length}`;
    };
    paint();
    ov.classList.remove("hidden");
    StormFocusTrap.attach(ov);
    const close = () => {
      StormFocusTrap.detach(ov);
      ov.classList.add("hidden");
      document.removeEventListener("keydown", onKey);
      StormEscStack.pop("fsGallery");
    };
    const onKey = (e) => {
      if (e.key === "ArrowRight") { idx = (idx + 1) % urls.length; paint(); }
      else if (e.key === "ArrowLeft") { idx = (idx - 1 + urls.length) % urls.length; paint(); }
    };
    document.addEventListener("keydown", onKey);
    StormEscStack.push("fsGallery", close);
    document.getElementById("fsImgPrev").onclick = () => { idx = (idx - 1 + urls.length) % urls.length; paint(); };
    document.getElementById("fsImgNext").onclick = () => { idx = (idx + 1) % urls.length; paint(); };
    document.getElementById("fsImgClose").onclick = close;
    document.getElementById("fsImgSave").onclick = async () => {
      const app = window.STORM_APP;
      const fname = saveBaseName
        ? (urls.length === 1 ? saveBaseName : `${saveBaseName.replace(/\.png$/i, "")}_${idx + 1}.png`)
        : `screenshot_${idx + 1}.png`;
      const r = await app.ipc("save_cover_image", { url: urls[idx], fileName: fname });
      app.toast(r.ok ? "ok" : "err", r.ok ? r.data.path : r.error);
    };
  }

  function open3dsFormatGuide() {
    const app = window.STORM_APP;
    const fmtHdr = tr("dsg_col_format", "Формат", "Format");
    const descHdr = tr("dsg_col_desc", "Описание", "Description");
    const whereHdr = tr("dsg_col_where", "Применение", "Used in");
    const rows = [
      ["3DS", tr("dsg_3ds_desc", "Стандартный образ картриджа Nintendo 3DS (CCI)", "Standard Nintendo 3DS cartridge image (CCI)"), tr("dsg_3ds_where", "Azahar, Citra, Lime3DS, флешкарты", "Azahar, Citra, Lime3DS, flashcards")],
      ["CCI", tr("dsg_cci_desc", "Образ картриджа (рекомендуемое расширение для Azahar)", "Cartridge format (recommended extension for Azahar)"), tr("dsg_cci_where", "Azahar, Citra, Lime3DS", "Azahar, Citra, Lime3DS")],
      ["CIA", tr("dsg_cia_desc", "Установочный пакет Nintendo 3DS (игры, обновления, DLC)", "Installable Nintendo 3DS archive (games, updates, DLC)"), tr("dsg_cia_where", "Консоль 3DS через FBI, Azahar/Citra", "Real 3DS via FBI, Azahar/Citra install")],
      ["CXI", tr("dsg_cxi_desc", "Исполняемый раздел NCCH0 (удобен для модов)", "Single decrypted executable partition (NCCH0)"), tr("dsg_cxi_where", "Моддинг, RomFS/ExeFS, Citra", "Modding, RomFS/ExeFS extraction, Citra")],
      ["Z3DS", tr("dsg_z3ds_desc", "Сжатый Zstandard образ картриджа .3ds (Z3DS v1)", "Zstandard-compressed .3ds cartridge image"), tr("dsg_z3ds_where", "Azahar, Lime3DS, Mandarine", "Azahar, Lime3DS, Mandarine")],
      ["ZCCI", tr("dsg_zcci_desc", "Сжатый Zstandard образ .cci (лучшее сжатие без потерь)", "Zstandard-compressed .cci cartridge image (best lossless compression)"), tr("dsg_zcci_where", "Azahar, Lime3DS, Mandarine", "Azahar, Lime3DS, Mandarine")],
      ["ZCIA", tr("dsg_zcia_desc", "Сжатый Zstandard пакет .cia", "Zstandard-compressed .cia archive"), tr("dsg_zcia_where", "Azahar, архивное хранение", "Azahar, archiving")],
      ["ZCXI", tr("dsg_zcxi_desc", "Сжатый Zstandard раздел .cxi", "Zstandard-compressed .cxi executable partition"), tr("dsg_zcxi_where", "Azahar, компактное хранение", "Azahar, compact storage")],
      ["BCCI / BCIA / BCXI", tr("dsg_bcci_desc", "Единый бандл (база, обновление и DLC в одном архиве)", "Combined .bcci/.bcia/.bcxi bundle with base, update and DLC"), tr("dsg_bcci_where", "STORM SWITCH BOX хранение и распаковка", "STORM SWITCH BOX unified storage and unpacking")],
    ];
    openModal(
      tr("tip_3ds_guide", "Справочник форматов Nintendo 3DS", "Nintendo 3DS Format Guide"),
      `<div class="storm-table-wrap"><table class="storm-table"><thead><tr><th>${app.esc(fmtHdr)}</th><th>${app.esc(descHdr)}</th><th>${app.esc(whereHdr)}</th></tr></thead><tbody>
        ${rows.map(([f, d, w]) => `<tr><td class="mono" data-label="${app.esc(fmtHdr)}"><strong>${app.esc(f)}</strong></td><td data-label="${app.esc(descHdr)}">${app.esc(d)}</td><td data-label="${app.esc(whereHdr)}">${app.esc(w)}</td></tr>`).join("")}
      </tbody></table></div>
      <div style="margin-top:10px;color:var(--text);font-size:12px">${app.esc(tr("dsg_note", "Совет: для Azahar и современных эмуляторов оптимален ZCCI. Для реальной консоли Nintendo 3DS через FBI используйте CIA.", "Tip: For Azahar and modern 3DS emulators, ZCCI offers the best balance of speed and compression. For real Nintendo 3DS hardware via FBI, use CIA."))}</div>`,
      "modal-lg",
      `<button class="btn-3d btn-ghost" id="fgClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "3ds_guide"
    );
    document.getElementById("fgClose").onclick = closeModal;
  }

  window.StormContextMenu = { open: openCtxMenu, close: closeCtxMenu };
  window.StormUI = {
    openSelectMenu, openMultiSelectMenu, closeSelectMenu, syncSelects, syncRange, syncRanges,
    openCtxMenu, closeCtxMenu, openModal, closeModal,
    escStack: StormEscStack, focusTrap: StormFocusTrap,
    confirm: styledConfirm, prompt: styledPrompt,
    playChime, fmtBytes, fmtSpeed
  };
  function handleRuTrackerLocalDrop(paths) {
    if (typeof activeRtLocalDrop === "function") {
      return !!activeRtLocalDrop(paths);
    }
    return false;
  }

  window.StormModals = {
    openRuTracker, openInspector, openControlStudio, openSender, openAuditor,
    openMultiCart, openErrorCodes, openNroForwarder, open3dsFormatGuide, openFullscreenGallery,
    handlePicked, handleRuTrackerLocalDrop, updateTransfers, closeModal
  };
})();
