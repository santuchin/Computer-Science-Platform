(() => {
  const RADIX_PRESETS = [
    { id: "hex", label: "Hex (0-F)", symbols: "0123456789ABCDEF" },
    { id: "dec", label: "Dec (0-9)", symbols: "0123456789" },
    { id: "bin", label: "Bin (0-1)", symbols: "01" },
    { id: "oct", label: "Oct (0-7)", symbols: "01234567" },
  ];

  function defaultScalarRadix(symbols = "0123456789ABCDEF", truncate = false) {
    return { fn: "radix", symbols, truncate };
  }

  function defaultScalarFont(showControls = true) {
    return { fn: "font", show_controls: showControls };
  }

  function defaultByteSpec(fnName) {
    if (fnName === "bytes") {
      return { fn: "bytes", columns: 16, item: defaultScalarRadix("0123456789ABCDEF", false) };
    }
    if (fnName === "ascii") {
      return {
        fn: "ascii",
        show: defaultScalarFont(true),
        invalid: defaultScalarRadix("0123456789ABCDEF", false),
      };
    }
    if (fnName === "unicode") {
      return {
        fn: "unicode",
        encoding: "utf8",
        show: defaultScalarFont(true),
        showInvalidConfig: false,
        invalid: { fn: "bytes", columns: null, item: defaultScalarRadix("0123456789ABCDEF", false) },
      };
    }
    return {
      fn: "csv",
      column: ",",
      row: "\n",
      rowNumbers: false,
      cells: {
        fn: "unicode",
        encoding: "utf8",
        show: defaultScalarFont(true),
        showInvalidConfig: false,
        invalid: { fn: "bytes", columns: null, item: defaultScalarRadix("0123456789ABCDEF", false) },
      },
    };
  }

  function defaultRootSpec(rootFn = "content", byteFn = "bytes") {
    if (rootFn === "metadata") {
      return { fn: "metadata" };
    }
    return { fn: "content", view: defaultByteSpec(byteFn) };
  }

  let nextPaneId = 1;
  function createPane(rootFn = "content", byteFn = "bytes") {
    return {
      id: nextPaneId++,
      spec: defaultRootSpec(rootFn, byteFn),
      data: null,
      navIdx: 0,
      navRow: 0,
      navCol: 0,
      desiredCol: 0,
      el: null,
    };
  }

  const state = {
    activePaneIdx: 0,
    panes: [createPane("content", "bytes")],
    source: { loaded: false },
    selectedSpan: null, // { start, end }
  };

  const els = {
    workspace: document.getElementById("workspace"),
    sourceName: document.getElementById("source-name"),
    errorBanner: document.getElementById("error-banner"),
    dropOverlay: document.getElementById("drop-overlay"),
    helpModal: document.getElementById("help-modal"),
    fileInput: document.getElementById("file-input"),
  };

  function escapeSep(str) {
    return str
      .replace(/\r\n/g, "\\r\\n")
      .replace(/\n/g, "\\n")
      .replace(/\r/g, "\\r")
      .replace(/\t/g, "\\t");
  }

  function unescapeSep(str) {
    return str
      .replace(/\\r\\n/g, "\r\n")
      .replace(/\\n/g, "\n")
      .replace(/\\r/g, "\r")
      .replace(/\\t/g, "\t");
  }

  function escapeHtml(s) {
    return String(s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function showError(msg) {
    if (!msg) {
      els.errorBanner.classList.add("hidden");
      els.errorBanner.textContent = "";
    } else {
      els.errorBanner.textContent = msg;
      els.errorBanner.classList.remove("hidden");
    }
  }

  function setSelection(start, end) {
    if (start == null || end == null || end < start) {
      state.selectedSpan = null;
    } else {
      state.selectedSpan = { start, end };
    }
    applySelectionHighlights();
  }

  function inSelectedSpan(start, end) {
    if (!state.selectedSpan) return false;
    if (start === end && state.selectedSpan.start === state.selectedSpan.end) {
      return start === state.selectedSpan.start;
    }
    return start < state.selectedSpan.end && end > state.selectedSpan.start;
  }

  function applySelectionHighlights() {
    document.querySelectorAll("[data-bstart]").forEach((el) => {
      const s = Number(el.dataset.bstart);
      const e = Number(el.dataset.bend);
      el.classList.toggle("selected", inSelectedSpan(s, e));
    });
  }

  async function apiJson(url, opts) {
    const res = await fetch(url, opts);
    const data = await res.json();
    if (!res.ok) {
      throw new Error(data.error || `HTTP ${res.status}`);
    }
    return data;
  }

  function stripUiOnlyFields(spec) {
    if (!spec || typeof spec !== "object") return spec;
    const copy = { ...spec };
    delete copy.rowNumbers;
    delete copy.showInvalidConfig;
    if (copy.view) copy.view = stripUiOnlyFields(copy.view);
    if (copy.cells) copy.cells = stripUiOnlyFields(copy.cells);
    if (copy.invalid && typeof copy.invalid === "object" && copy.invalid.fn) {
      copy.invalid = stripUiOnlyFields(copy.invalid);
    }
    return copy;
  }

  async function refreshSourceAndAll() {
    showError(null);
    state.source = await apiJson("/api/source");
    state.panes.forEach((p) => {
      p.navIdx = 0;
      p.navRow = 0;
      p.navCol = 0;
      p.desiredCol = 0;
    });
    setSelection(null, null);

    if (!state.source || !state.source.loaded) {
      els.sourceName.textContent = "No file open";
      state.panes.forEach((_, i) => {
        state.panes[i].data = null;
        renderPaneBody(i);
      });
      return;
    }

    els.sourceName.textContent = state.source.name;
    await Promise.all(state.panes.map((_, i) => refreshPane(i)));
  }

  async function refreshPane(paneIdx) {
    const pane = state.panes[paneIdx];
    if (!pane) return;
    if (!state.source || !state.source.loaded) {
      renderPaneBody(paneIdx);
      return;
    }
    const bodyEl = pane.el ? pane.el.querySelector(".panel-body") : null;
    try {
      pane.data = await apiJson("/api/inspect", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ spec: stripUiOnlyFields(pane.spec) }),
      });
      showError(null);
      renderPaneBody(paneIdx);
    } catch (err) {
      showError(err.message);
      if (bodyEl) {
        bodyEl.innerHTML = `<div class="planned-box">${escapeHtml(err.message)}</div>`;
      }
    }
  }

  // ---------- Dynamic Composable Controls Builder ----------

  function buildScalarControls(scalarSpec, label, onChange) {
    const wrap = document.createElement("span");
    wrap.className = "ctrl-group";

    if (label) {
      const lbl = document.createElement("span");
      lbl.className = "inline-label";
      lbl.textContent = label;
      wrap.appendChild(lbl);
    }

    const fnSel = document.createElement("select");
    [
      { val: "font", text: "font" },
      { val: "radix", text: "radix" },
    ].forEach((opt) => {
      const o = document.createElement("option");
      o.value = opt.val;
      o.textContent = opt.text;
      o.selected = scalarSpec.fn === opt.val;
      fnSel.appendChild(o);
    });
    fnSel.addEventListener("change", () => {
      if (fnSel.value === "font") {
        onChange(defaultScalarFont(true), false);
      } else {
        onChange(defaultScalarRadix("0123456789ABCDEF", false), false);
      }
    });
    wrap.appendChild(fnSel);

    if (scalarSpec.fn === "font") {
      const ctrlLbl = document.createElement("label");
      ctrlLbl.className = "checkbox-label";
      const cb = document.createElement("input");
      cb.type = "checkbox";
      cb.checked = scalarSpec.show_controls !== false;
      cb.addEventListener("change", () => {
        scalarSpec.show_controls = cb.checked;
        onChange(scalarSpec, true);
      });
      ctrlLbl.appendChild(cb);
      ctrlLbl.appendChild(document.createTextNode("Controls"));
      wrap.appendChild(ctrlLbl);
    } else {
      const presetSel = document.createElement("select");
      const matched = RADIX_PRESETS.find((p) => p.symbols === scalarSpec.symbols);
      RADIX_PRESETS.forEach((p) => {
        const o = document.createElement("option");
        o.value = p.id;
        o.textContent = p.label;
        o.selected = matched && matched.id === p.id;
        presetSel.appendChild(o);
      });
      const customOpt = document.createElement("option");
      customOpt.value = "custom";
      customOpt.textContent = "Custom";
      customOpt.selected = !matched;
      presetSel.appendChild(customOpt);

      const symInput = document.createElement("input");
      symInput.type = "text";
      symInput.className = "symbols-input mono";
      symInput.value = scalarSpec.symbols;
      symInput.title = "Ordered unique numeral symbols (base = length)";

      presetSel.addEventListener("change", () => {
        const p = RADIX_PRESETS.find((x) => x.id === presetSel.value);
        if (p) {
          scalarSpec.symbols = p.symbols;
          symInput.value = p.symbols;
          onChange(scalarSpec, true);
        }
      });

      symInput.addEventListener("input", () => {
        scalarSpec.symbols = symInput.value;
        const m = RADIX_PRESETS.find((p) => p.symbols === symInput.value);
        presetSel.value = m ? m.id : "custom";
        onChange(scalarSpec, true);
      });

      const truncLbl = document.createElement("label");
      truncLbl.className = "checkbox-label";
      const truncCb = document.createElement("input");
      truncCb.type = "checkbox";
      truncCb.checked = !!scalarSpec.truncate;
      truncCb.title = "Strip leading zero symbols";
      truncCb.addEventListener("change", () => {
        scalarSpec.truncate = truncCb.checked;
        onChange(scalarSpec, true);
      });
      truncLbl.appendChild(truncCb);
      truncLbl.appendChild(document.createTextNode("Truncate"));

      wrap.appendChild(presetSel);
      wrap.appendChild(symInput);
      wrap.appendChild(truncLbl);
    }

    return wrap;
  }

  function buildByteSpecInlineControls(spec, container, paneIdx, isTopContentView) {
    if (spec.fn === "bytes") {
      const colLbl = document.createElement("label");
      colLbl.className = "inline-label";
      colLbl.textContent = "Cols ";
      const colSel = document.createElement("select");
      [
        { val: "flow", text: "Flow" },
        { val: "8", text: "8" },
        { val: "16", text: "16" },
        { val: "32", text: "32" },
      ].forEach((opt) => {
        const o = document.createElement("option");
        o.value = opt.val;
        o.textContent = opt.text;
        o.selected = (spec.columns == null ? "flow" : String(spec.columns)) === opt.val;
        colSel.appendChild(o);
      });
      colSel.addEventListener("change", () => {
        spec.columns = colSel.value === "flow" ? null : Number(colSel.value);
        refreshPane(paneIdx);
      });
      colLbl.appendChild(colSel);
      container.appendChild(colLbl);

      container.appendChild(
        buildScalarControls(spec.item, "Item", (newScalar, sameFn) => {
          spec.item = newScalar;
          if (!sameFn) renderPaneChrome(paneIdx);
          refreshPane(paneIdx);
        })
      );
    } else if (spec.fn === "ascii") {
      container.appendChild(
        buildScalarControls(spec.show, "Show", (newScalar, sameFn) => {
          spec.show = newScalar;
          if (!sameFn) renderPaneChrome(paneIdx);
          refreshPane(paneIdx);
        })
      );
      container.appendChild(
        buildScalarControls(spec.invalid, "Invalid", (newScalar, sameFn) => {
          spec.invalid = newScalar;
          if (!sameFn) renderPaneChrome(paneIdx);
          refreshPane(paneIdx);
        })
      );
    } else if (spec.fn === "unicode") {
      const encSel = document.createElement("select");
      [
        { val: "utf8", text: "UTF-8" },
        { val: "utf16le", text: "UTF-16 LE (Planned)" },
        { val: "utf16be", text: "UTF-16 BE (Planned)" },
        { val: "utf32le", text: "UTF-32 LE (Planned)" },
        { val: "utf32be", text: "UTF-32 BE (Planned)" },
      ].forEach((opt) => {
        const o = document.createElement("option");
        o.value = opt.val;
        o.textContent = opt.text;
        o.selected = spec.encoding === opt.val;
        encSel.appendChild(o);
      });
      encSel.addEventListener("change", () => {
        spec.encoding = encSel.value;
        refreshPane(paneIdx);
      });
      container.appendChild(encSel);

      container.appendChild(
        buildScalarControls(spec.show, "Show", (newScalar, sameFn) => {
          spec.show = newScalar;
          if (!sameFn) renderPaneChrome(paneIdx);
          refreshPane(paneIdx);
        })
      );

      const invBtn = document.createElement("button");
      invBtn.type = "button";
      invBtn.className = "btn btn-xs";
      invBtn.textContent = spec.showInvalidConfig ? "Invalid ▾" : "Invalid ▸";
      invBtn.title = "Configure &[u8] -> View handler for invalid UTF-8 byte sequences";
      invBtn.addEventListener("click", () => {
        spec.showInvalidConfig = !spec.showInvalidConfig;
        renderPaneChrome(paneIdx);
      });
      container.appendChild(invBtn);
    } else if (spec.fn === "csv") {
      const colLbl = document.createElement("label");
      colLbl.className = "inline-label";
      colLbl.textContent = "Column ";
      const colInp = document.createElement("input");
      colInp.type = "text";
      colInp.className = "sep-input mono";
      colInp.value = escapeSep(spec.column);
      colInp.title = "Column separator (supports \\t, \\n, \\r\\n)";
      colInp.addEventListener("input", () => {
        spec.column = unescapeSep(colInp.value);
        refreshPane(paneIdx);
      });
      colLbl.appendChild(colInp);
      container.appendChild(colLbl);

      const rowLbl = document.createElement("label");
      rowLbl.className = "inline-label";
      rowLbl.textContent = "Row ";
      const rowInp = document.createElement("input");
      rowInp.type = "text";
      rowInp.className = "sep-input mono";
      rowInp.value = escapeSep(spec.row);
      rowInp.title = "Row separator (supports \\t, \\n, \\r\\n)";
      rowInp.addEventListener("input", () => {
        spec.row = unescapeSep(rowInp.value);
        refreshPane(paneIdx);
      });
      rowLbl.appendChild(rowInp);
      container.appendChild(rowLbl);

      if (isTopContentView) {
        const rnLbl = document.createElement("label");
        rnLbl.className = "checkbox-label";
        const rnCb = document.createElement("input");
        rnCb.type = "checkbox";
        rnCb.checked = !!spec.rowNumbers;
        rnCb.addEventListener("change", () => {
          spec.rowNumbers = rnCb.checked;
          renderPaneBody(paneIdx);
        });
        rnLbl.appendChild(rnCb);
        rnLbl.appendChild(document.createTextNode("Row Numbers"));
        container.appendChild(rnLbl);
      }

      const cellsLbl = document.createElement("label");
      cellsLbl.className = "inline-label";
      cellsLbl.textContent = "Cells ";
      const cellsSel = document.createElement("select");
      ["unicode", "bytes", "ascii", "csv"].forEach((fn) => {
        const o = document.createElement("option");
        o.value = fn;
        o.textContent = fn;
        o.selected = spec.cells.fn === fn;
        cellsSel.appendChild(o);
      });
      cellsSel.addEventListener("change", () => {
        const next = defaultByteSpec(cellsSel.value);
        if (next.fn === "bytes") next.columns = null;
        spec.cells = next;
        renderPaneChrome(paneIdx);
        refreshPane(paneIdx);
      });
      cellsLbl.appendChild(cellsSel);
      container.appendChild(cellsLbl);
    }
  }

  function appendNestedLayerBars(byteSpec, paneEl, paneIdx, depth, isTopContentView) {
    if (!byteSpec) return;

    if (byteSpec.fn === "csv" && byteSpec.cells) {
      const nestedBar = document.createElement("div");
      nestedBar.className = "nested-bar";
      nestedBar.style.paddingLeft = `${10 + depth * 12}px`;

      const prefix = document.createElement("span");
      prefix.className = "nested-indent";
      prefix.textContent = `↳ cells (${byteSpec.cells.fn}):`;
      nestedBar.appendChild(prefix);

      buildByteSpecInlineControls(byteSpec.cells, nestedBar, paneIdx, false);
      paneEl.appendChild(nestedBar);

      appendNestedLayerBars(byteSpec.cells, paneEl, paneIdx, depth + 1, false);
    } else if (byteSpec.fn === "unicode" && byteSpec.showInvalidConfig && byteSpec.invalid) {
      const nestedBar = document.createElement("div");
      nestedBar.className = "nested-bar";
      nestedBar.style.paddingLeft = `${10 + depth * 12}px`;

      const prefix = document.createElement("span");
      prefix.className = "nested-indent";
      prefix.textContent = "↳ invalid:";
      nestedBar.appendChild(prefix);

      const invSel = document.createElement("select");
      ["bytes", "ascii", "unicode", "csv"].forEach((fn) => {
        const o = document.createElement("option");
        o.value = fn;
        o.textContent = fn;
        o.selected = byteSpec.invalid.fn === fn;
        invSel.appendChild(o);
      });
      invSel.addEventListener("change", () => {
        const next = defaultByteSpec(invSel.value);
        if (next.fn === "bytes") next.columns = null;
        byteSpec.invalid = next;
        renderPaneChrome(paneIdx);
        refreshPane(paneIdx);
      });
      nestedBar.appendChild(invSel);

      buildByteSpecInlineControls(byteSpec.invalid, nestedBar, paneIdx, false);
      paneEl.appendChild(nestedBar);

      appendNestedLayerBars(byteSpec.invalid, paneEl, paneIdx, depth + 1, false);
    }
    void isTopContentView;
  }

  function renderPaneChrome(paneIdx) {
    const pane = state.panes[paneIdx];
    const paneEl = pane.el;
    if (!paneEl) return;
    paneEl.innerHTML = "";

    // Layer 0: File layer (`content` | `metadata`)
    const header = document.createElement("div");
    header.className = "panel-header";

    const titleWrap = document.createElement("div");
    titleWrap.className = "panel-title";
    const rootSel = document.createElement("select");
    rootSel.className = "fn-select";
    rootSel.title = "Select top-level file layer";
    [
      { val: "content", text: "content" },
      { val: "metadata", text: "metadata" },
    ].forEach((opt) => {
      const o = document.createElement("option");
      o.value = opt.val;
      o.textContent = opt.text;
      o.selected = pane.spec.fn === opt.val;
      rootSel.appendChild(o);
    });
    rootSel.addEventListener("change", () => {
      pane.spec = defaultRootSpec(rootSel.value, "bytes");
      pane.navIdx = 0;
      pane.navRow = 0;
      pane.navCol = 0;
      pane.desiredCol = 0;
      renderPaneChrome(paneIdx);
      refreshPane(paneIdx);
    });
    titleWrap.appendChild(rootSel);
    header.appendChild(titleWrap);

    if (state.panes.length > 1) {
      const closeBtn = document.createElement("button");
      closeBtn.type = "button";
      closeBtn.className = "panel-close-btn";
      closeBtn.textContent = "×";
      closeBtn.title = "Close panel";
      closeBtn.addEventListener("click", (ev) => {
        ev.stopPropagation();
        removePane(paneIdx);
      });
      header.appendChild(closeBtn);
    }
    paneEl.appendChild(header);

    // Layer 1 (when `content`): &[u8] -> View module selector + inline controls
    if (pane.spec.fn === "content" && pane.spec.view) {
      const contentBar = document.createElement("div");
      contentBar.className = "nested-bar";
      contentBar.style.paddingLeft = "22px";

      const prefix = document.createElement("span");
      prefix.className = "nested-indent";
      prefix.textContent = "↳";
      contentBar.appendChild(prefix);

      const byteSel = document.createElement("select");
      byteSel.className = "fn-select";
      byteSel.title = "Select &[u8] -> View function for content";
      ["bytes", "ascii", "unicode", "csv"].forEach((fn) => {
        const o = document.createElement("option");
        o.value = fn;
        o.textContent = fn;
        o.selected = pane.spec.view.fn === fn;
        byteSel.appendChild(o);
      });
      byteSel.addEventListener("change", () => {
        pane.spec.view = defaultByteSpec(byteSel.value);
        pane.navIdx = 0;
        pane.navRow = 0;
        pane.navCol = 0;
        pane.desiredCol = 0;
        renderPaneChrome(paneIdx);
        refreshPane(paneIdx);
      });
      contentBar.appendChild(byteSel);

      buildByteSpecInlineControls(pane.spec.view, contentBar, paneIdx, true);
      paneEl.appendChild(contentBar);

      appendNestedLayerBars(pane.spec.view, paneEl, paneIdx, 2, true);
    }

    const subbar = document.createElement("div");
    subbar.className = "subbar hidden";
    paneEl.appendChild(subbar);

    const body = document.createElement("div");
    body.className = "panel-body";
    paneEl.appendChild(body);
  }

  function rebuildWorkspace() {
    els.workspace.innerHTML = "";
    state.panes.forEach((pane, idx) => {
      const sec = document.createElement("section");
      sec.className = "panel";
      sec.dataset.pane = String(idx);
      pane.el = sec;
      els.workspace.appendChild(sec);
      renderPaneChrome(idx);
      renderPaneBody(idx);
    });
    setFocusPane(Math.min(state.activePaneIdx, state.panes.length - 1));
  }

  function addPane() {
    const newPane = createPane("content", "bytes");
    state.panes.push(newPane);
    state.activePaneIdx = state.panes.length - 1;
    rebuildWorkspace();
    if (state.source && state.source.loaded) {
      refreshPane(state.activePaneIdx);
    }
  }

  function removePane(paneIdx) {
    if (state.panes.length <= 1) return;
    state.panes.splice(paneIdx, 1);
    if (state.activePaneIdx >= state.panes.length) {
      state.activePaneIdx = state.panes.length - 1;
    }
    rebuildWorkspace();
  }

  // ---------- Recursive ViewNode Renderer ----------

  function renderScalarItemHtml(item, idxAttr = "", compact = false) {
    const spanAttrs = compact ? "" : ` data-bstart="${item.byte_start}" data-bend="${item.byte_end}"`;
    if (item.kind === "font") {
      let display = escapeHtml(item.text);
      let ctrlCls = "";
      if (item.control) {
        if (item.text === "\n") {
          display = "␊\n";
          ctrlCls = " u-ctrl";
        } else if (item.text === "\r") {
          display = "␍";
          ctrlCls = " u-ctrl";
        } else if (item.text === "\t") {
          display = "␉\t";
          ctrlCls = " u-ctrl";
        } else {
          display = "·";
          ctrlCls = " u-ctrl";
        }
      }
      return `<span class="u-char${ctrlCls}"${idxAttr}${spanAttrs}>${display}</span>`;
    }
    return `<span class="cp-token"${idxAttr}${spanAttrs}>${escapeHtml(item.text)}</span>`;
  }

  function renderViewNode(node, opts = {}) {
    const compact = !!opts.compact;
    const rowNumbers = !!opts.rowNumbers;

    if (!node) return "";

    if (node.fn === "metadata") {
      const rowsHtml = (node.fields || [])
        .map(
          (f) =>
            `<tr><th>${escapeHtml(f.label)}</th><td>${escapeHtml(f.value)}</td></tr>`
        )
        .join("");
      return `<table class="meta-table"><tbody>${rowsHtml}</tbody></table>`;
    }

    if (node.fn === "bytes") {
      if (node.total_bytes === 0) {
        return compact ? "" : `<div class="planned-box">Empty artifact (0 bytes).</div>`;
      }
      if (!compact && node.columns != null) {
        const cols = node.columns;
        const rows = [];
        for (let i = 0; i < node.items.length; i += cols) {
          const chunk = node.items.slice(i, i + cols);
          const off = chunk[0].index.toString(16).toUpperCase().padStart(6, "0");
          const cellsHtml = chunk
            .map(
              (c, j) =>
                `<span class="raw-cell" data-nidx="${i + j}" data-bstart="${c.byte_start}" data-bend="${c.byte_end}" title="Byte ${c.index} (${c.value})">${escapeHtml(c.text)}</span>`
            )
            .join("");
          rows.push(`<div class="raw-row"><span class="raw-offset">0x${off}</span><div class="raw-cells">${cellsHtml}</div></div>`);
        }
        const trunc = node.truncated
          ? `<div class="trunc-note">Showing first ${node.limit} of ${node.total_bytes} bytes.</div>`
          : "";
        return rows.join("") + trunc;
      }

      const cls = compact ? "inline-stream" : "flow-stream";
      const tokens = node.items
        .map((c, idx) => {
          const spanAttrs = compact
            ? ""
            : ` data-nidx="${idx}" data-bstart="${c.byte_start}" data-bend="${c.byte_end}" title="Byte ${c.index} (${c.value})"`;
          return `<span class="raw-cell"${spanAttrs}>${escapeHtml(c.text)}</span>`;
        })
        .join("");
      return `<div class="${cls}">${tokens}</div>`;
    }

    if (node.fn === "ascii") {
      if (node.total_bytes === 0) {
        return compact ? "" : `<div class="planned-box">Empty artifact (0 bytes).</div>`;
      }
      const streamCls =
        !compact && node.show_kind === "font"
          ? "unicode-text-box"
          : compact
            ? "inline-stream"
            : "unicode-cp-stream";
      const html = node.items
        .map((item, idx) => {
          const idxAttr = compact ? "" : ` data-nidx="${idx}"`;
          if (!item.valid) {
            const spanAttrs = compact
              ? ""
              : ` data-bstart="${item.byte_start}" data-bend="${item.byte_end}" title="Non-ASCII byte ${item.value}"`;
            return `<span class="ascii-invalid"${idxAttr}${spanAttrs}>${escapeHtml(item.text)}</span>`;
          }
          return renderScalarItemHtml(item, idxAttr, compact);
        })
        .join("");
      return `<div class="${streamCls}">${html}</div>`;
    }

    if (node.fn === "unicode") {
      if (node.status === "planned") {
        return `<div class="planned-box">${escapeHtml(node.message)}</div>`;
      }
      if (node.total_bytes === 0) {
        return compact ? "" : `<div class="planned-box">Empty artifact (0 bytes).</div>`;
      }
      const boxCls =
        node.show_kind === "font"
          ? compact
            ? "inline-stream"
            : "unicode-text-box"
          : compact
            ? "inline-stream"
            : "unicode-cp-stream";
      const html = node.items
        .map((item, idx) => {
          const idxAttr = compact ? "" : ` data-nidx="${idx}"`;
          if (!item.valid) {
            const inner = item.invalid_view
              ? renderViewNode(item.invalid_view, { compact: true })
              : escapeHtml(item.text);
            const spanAttrs = compact
              ? ""
              : ` data-bstart="${item.byte_start}" data-bend="${item.byte_end}" title="Invalid UTF-8"`;
            return `<span class="inline-invalid"${idxAttr}${spanAttrs}>${inner}</span>`;
          }
          return renderScalarItemHtml(item, idxAttr, compact);
        })
        .join("");
      return `<div class="${boxCls}">${html}</div>`;
    }

    if (node.fn === "csv") {
      if (node.total_rows === 0) {
        return compact ? "" : `<div class="planned-box">No rows in artifact.</div>`;
      }
      const colCount = Math.max(1, node.max_columns);
      const showNums = !compact && rowNumbers;

      const tbody = node.rows
        .map((row, rIdx) => {
          let tds = showNums
            ? `<td class="csv-gutter" data-bstart="${row.byte_start}" data-bend="${row.byte_end}" title="Row ${row.row_index + 1}">${row.row_index + 1}</td>`
            : "";
          for (let c = 0; c < colCount; c++) {
            const firstCls = c === 0 ? " csv-first-data" : "";
            const cell = row.cells[c];
            if (!cell || cell.missing) {
              const remaining = colCount - c;
              tds += `<td class="csv-cell csv-missing${firstCls}" colspan="${remaining}" title="No data in remaining columns"></td>`;
              break;
            } else {
              const innerHtml = renderViewNode(cell.view, { compact: true });
              tds += `<td class="csv-cell${firstCls}" data-crow="${rIdx}" data-ccol="${c}" data-bstart="${cell.byte_start}" data-bend="${cell.byte_end}">${innerHtml}</td>`;
            }
          }
          return `<tr>${tds}</tr>`;
        })
        .join("");

      return `<table class="csv-table"><tbody>${tbody}</tbody></table>`;
    }

    return "";
  }

  function renderPaneBody(paneIdx) {
    const pane = state.panes[paneIdx];
    if (!pane || !pane.el) return;
    const subbar = pane.el.querySelector(".subbar");
    const bodyEl = pane.el.querySelector(".panel-body");
    if (!bodyEl) return;

    if (!state.source || !state.source.loaded) {
      subbar.classList.add("hidden");
      subbar.innerHTML = "";
      bodyEl.innerHTML = `<div class="planned-box">No file loaded. Click <strong>Open File</strong> or drag &amp; drop a file.</div>`;
      return;
    }

    const d = pane.data;
    if (!d) return;

    const hints = [];
    if (d.fn === "unicode" && d.status === "ok") {
      if (d.has_bom) hints.push(`<span class="badge badge-accent">UTF-8 BOM</span>`);
      if (!d.is_valid_utf8) {
        hints.push(`<span class="badge badge-warn">${d.invalid_count} invalid UTF-8 sequence(s)</span>`);
      }
    } else if (d.fn === "ascii" && d.invalid_count > 0) {
      hints.push(`<span class="badge badge-warn">${d.invalid_count} non-ASCII byte(s)</span>`);
    }

    subbar.classList.toggle("hidden", hints.length === 0);
    subbar.innerHTML = hints.join(" ");

    const rowNumbers =
      pane.spec.fn === "content" && pane.spec.view && pane.spec.view.fn === "csv"
        ? !!pane.spec.view.rowNumbers
        : false;

    bodyEl.innerHTML = renderViewNode(d, { compact: false, rowNumbers });
    applySelectionHighlights();
  }

  // ---------- Focus, Selection & Navigation ----------

  function setFocusPane(paneIdx) {
    if (paneIdx < 0 || paneIdx >= state.panes.length) return;
    state.activePaneIdx = paneIdx;
    state.panes.forEach((p, idx) => {
      if (p.el) p.el.classList.toggle("active-focus", idx === paneIdx);
    });
  }

  document.addEventListener("click", (ev) => {
    const target = ev.target.closest("[data-bstart]");
    if (target) {
      const s = Number(target.dataset.bstart);
      const e = Number(target.dataset.bend);
      setSelection(s, e);
      const panel = target.closest(".panel");
      if (panel) {
        const pIdx = Number(panel.dataset.pane);
        setFocusPane(pIdx);
        const pane = state.panes[pIdx];
        if (pane) {
          if (target.dataset.nidx != null) pane.navIdx = Number(target.dataset.nidx);
          const csvCellEl = target.closest("[data-crow][data-ccol]");
          if (csvCellEl) {
            pane.navRow = Number(csvCellEl.dataset.crow);
            pane.navCol = Number(csvCellEl.dataset.ccol);
            pane.desiredCol = pane.navCol;
          }
        }
      }
      return;
    }

    const panel = ev.target.closest(".panel");
    if (panel) {
      setFocusPane(Number(panel.dataset.pane));
    }
  });

  // Source actions: native OS Open File Dialog first, browser file input fallback if unsupported
  document.getElementById("open-file-btn").addEventListener("click", async () => {
    try {
      const res = await fetch("/api/source/open-dialog", { method: "POST" });
      if (res.status === 501) {
        els.fileInput.click();
        return;
      }
      const data = await res.json();
      if (!res.ok) {
        throw new Error(data.error || `HTTP ${res.status}`);
      }
      if (!data.cancelled) {
        await refreshSourceAndAll();
      }
    } catch (err) {
      showError(err.message);
    }
  });

  els.fileInput.addEventListener("change", async (ev) => {
    const file = ev.target.files[0];
    if (!file) return;
    await uploadFile(file);
    ev.target.value = "";
  });

  async function uploadFile(file) {
    try {
      const buf = await file.arrayBuffer();
      const headers = { "X-Filename": encodeURIComponent(file.name) };
      if (typeof file.lastModified === "number" && file.lastModified > 0) {
        headers["X-File-Last-Modified"] = String(file.lastModified);
      }
      await apiJson("/api/source/upload", {
        method: "POST",
        headers,
        body: buf,
      });
      await refreshSourceAndAll();
    } catch (err) {
      showError(err.message);
    }
  }

  let dragDepth = 0;
  window.addEventListener("dragenter", (e) => {
    e.preventDefault();
    dragDepth++;
    els.dropOverlay.classList.remove("hidden");
  });
  window.addEventListener("dragleave", () => {
    dragDepth = Math.max(0, dragDepth - 1);
    if (dragDepth === 0) els.dropOverlay.classList.add("hidden");
  });
  window.addEventListener("dragover", (e) => e.preventDefault());
  window.addEventListener("drop", async (e) => {
    e.preventDefault();
    dragDepth = 0;
    els.dropOverlay.classList.add("hidden");
    if (e.dataTransfer.files.length > 0) {
      await uploadFile(e.dataTransfer.files[0]);
    }
  });

  document.getElementById("add-panel-btn").addEventListener("click", addPane);
  document.getElementById("help-btn").addEventListener("click", () => els.helpModal.classList.toggle("hidden"));
  document.getElementById("close-help-btn").addEventListener("click", () => els.helpModal.classList.add("hidden"));

  function existingColCount(row) {
    if (!row || !row.cells) return 0;
    return row.cells.filter((cell) => cell && !cell.missing).length;
  }

  function isExistingCell(rows, r, c) {
    return (
      r >= 0 &&
      r < rows.length &&
      c >= 0 &&
      c < rows[r].cells.length &&
      rows[r].cells[c] &&
      !rows[r].cells[c].missing
    );
  }

  function moveActiveSelection(dir) {
    const pane = state.panes[state.activePaneIdx];
    if (!pane || !pane.data) return;
    const d = pane.data;

    if (d.fn === "csv" && d.rows && d.rows.length > 0) {
      const rows = d.rows;
      let r = Math.max(0, Math.min(pane.navRow, rows.length - 1));
      let c = Math.max(0, pane.navCol);

      if (!isExistingCell(rows, r, c)) {
        const firstValidRow = rows.findIndex((row) => existingColCount(row) > 0);
        if (firstValidRow === -1) return;
        r = firstValidRow;
        c = 0;
        pane.desiredCol = 0;
      } else if (dir === "left") {
        if (c > 0) c -= 1;
        pane.desiredCol = c;
      } else if (dir === "right") {
        const maxC = existingColCount(rows[r]) - 1;
        if (c < maxC) c += 1;
        pane.desiredCol = c;
      } else if (dir === "down") {
        for (let nextR = r + 1; nextR < rows.length; nextR++) {
          const cols = existingColCount(rows[nextR]);
          if (cols > 0) {
            r = nextR;
            c = Math.min(pane.desiredCol, cols - 1);
            break;
          }
        }
      } else if (dir === "up") {
        for (let prevR = r - 1; prevR >= 0; prevR--) {
          const cols = existingColCount(rows[prevR]);
          if (cols > 0) {
            r = prevR;
            c = Math.min(pane.desiredCol, cols - 1);
            break;
          }
        }
      }

      pane.navRow = r;
      pane.navCol = c;
      const cell = rows[r].cells[c];
      if (cell && !cell.missing) {
        setSelection(cell.byte_start, cell.byte_end);
        if (pane.el) {
          const td = pane.el.querySelector(`td[data-crow="${r}"][data-ccol="${c}"]`);
          if (td) td.scrollIntoView({ block: "nearest", inline: "nearest" });
        }
      }
      return;
    }

    if (d.items && d.items.length > 0) {
      const stride = d.fn === "bytes" && d.columns ? d.columns : 16;
      let idx = Math.max(0, Math.min(d.items.length - 1, pane.navIdx));
      if (dir === "right") idx = Math.min(d.items.length - 1, idx + 1);
      if (dir === "left") idx = Math.max(0, idx - 1);
      if (dir === "down") idx = Math.min(d.items.length - 1, idx + stride);
      if (dir === "up") idx = Math.max(0, idx - stride);
      pane.navIdx = idx;
      const item = d.items[idx];
      setSelection(item.byte_start, item.byte_end);
    }
  }

  document.addEventListener("keydown", (ev) => {
    const tag = document.activeElement ? document.activeElement.tagName : "";
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") {
      if (ev.key === "Escape") document.activeElement.blur();
      return;
    }

    const k = ev.key.toLowerCase();
    if (ev.key === "ArrowUp" || k === "w") {
      ev.preventDefault();
      moveActiveSelection("up");
    } else if (ev.key === "ArrowLeft" || k === "a") {
      ev.preventDefault();
      moveActiveSelection("left");
    } else if (ev.key === "ArrowDown" || k === "s") {
      ev.preventDefault();
      moveActiveSelection("down");
    } else if (ev.key === "ArrowRight" || k === "d") {
      ev.preventDefault();
      moveActiveSelection("right");
    } else if (/^[1-9]$/.test(ev.key)) {
      setFocusPane(Number(ev.key) - 1);
    } else if (ev.key === "?") {
      els.helpModal.classList.toggle("hidden");
    } else if (ev.key === "Escape") {
      if (!els.helpModal.classList.contains("hidden")) {
        els.helpModal.classList.add("hidden");
      } else {
        setSelection(null, null);
      }
    }
  });

  // Boot with 1 panel
  rebuildWorkspace();
  refreshSourceAndAll();
})();
