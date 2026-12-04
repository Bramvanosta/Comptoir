/* Comptoir, Prune A: the components, one classic script that assigns window.Prune. It reads React from
   window.React and draws with the classes of bundle.css; the icons are Lucide's, as the application. */
(function () {
  var React = window.React, h = React.createElement, F = React.Fragment;
  var ICONS = __ICONS__;
  /* the motion each icon makes when what holds it is hovered: hop, sway, tilt, shake or pop */
  var MOTION = __MOTION__;
  function cx() { return Array.prototype.filter.call(arguments, Boolean).join(" "); }
  function list(v) { return Array.isArray(v) ? v : v == null || v === "" ? [] : [v]; }
  /* attributes of a canvas arrive as text: numbers and switches are read back here */
  function num(v, d) { return v == null || v === "" ? d : +v; }
  function yes(v) { return v === true || v === "true" || v === ""; }

  /* ---------- marks ---------- */
  function Icon(p) {
    var node = ICONS[p.name] || [], s = num(p.size, 16);
    return h("svg", { className: cx("pa-icon", p.className), "data-motion": p.motion || MOTION[p.name], width: s, height: s, viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", strokeWidth: num(p.strokeWidth, 1.75), strokeLinecap: "round", strokeLinejoin: "round", "aria-hidden": p.label ? undefined : "true", role: p.label ? "img" : undefined, "aria-label": p.label, style: p.style },
      node.map(function (n, i) { return h(n[0], Object.assign({ key: i }, n[1])); }));
  }
  function Badge(p) {
    var s = num(p.size, 32);
    return h("span", { className: cx("pa-badge", "pa-hue-" + (p.hue || "slate")), style: { width: s, height: s, borderRadius: yes(p.round) ? s / 2 : Math.round(s * 0.28) }, role: p.label ? "img" : undefined, "aria-label": p.label },
      h(Icon, { name: p.icon || "package", size: Math.round(s * 0.56) }));
  }
  function Kbd(p) { return h("kbd", { className: "pa-kbd" }, p.children); }
  function Tag(p) {
    return h("span", { className: cx("pa-tag", p.tone && p.tone !== "neutral" && "is-" + p.tone) }, p.icon ? h(Icon, { name: p.icon, size: 12 }) : null, p.children);
  }
  function Rate(p) { return h("span", { className: cx("pa-rate", p.tone && "is-" + p.tone) }, p.children); }
  function MarginBar(p) {
    var max = num(p.max, 70), v = Math.max(0, Math.min(num(p.value, 0) / max, 1)) * 100;
    return h("div", { className: cx("pa-mbar", p.tone && "is-" + p.tone), role: "img", "aria-label": p.label },
      h("i", { style: { width: v + "%" } }),
      p.target != null && p.target !== "" ? h("b", { style: { left: (num(p.target, 0) / max) * 100 + "%" } }) : null);
  }
  function CostStack(p) {
    return h("div", { className: "pa-stack", "aria-hidden": "true" }, list(p.parts).map(function (x, i) {
      return h("i", { key: i, style: { flex: x.share, background: "var(--" + x.colour + ")" } });
    }));
  }
  function Figure(p) {
    return h("div", { className: cx("pa-figure", p.size === "medium" && "is-medium") }, h("b", null, p.value), p.unit ? h("span", null, p.unit) : null);
  }

  /* ---------- controls ---------- */
  function Button(p) {
    return h("button", { type: "button", className: cx("pa-btn", p.variant && p.variant !== "default" && "is-" + p.variant, p.size === "small" && "is-small", yes(p.pressed) && "is-pressed"), "aria-pressed": yes(p.pressed) ? "true" : undefined, onClick: p.onClick, disabled: yes(p.disabled) },
      p.icon ? h(Icon, { name: p.icon, size: p.size === "small" ? 14 : 15 }) : null, p.children);
  }
  function IconButton(p) {
    return h("button", { type: "button", className: cx("pa-btn", "is-icon", p.variant === "default" ? null : "is-plain", p.size === "small" && "is-small", yes(p.dim) && "is-dim"), "aria-label": p.label, title: p.label, onClick: p.onClick },
      h(Icon, { name: p.icon, size: p.size === "small" ? 14 : 16 }));
  }
  function Segmented(p) {
    var items = list(p.items);
    return h("div", { className: cx("pa-seg", p.size === "small" && "is-small"), role: "group", "aria-label": p.label },
      items.map(function (it, i) {
        var o = typeof it === "string" ? { label: it } : it, on = i === num(p.selected, 0);
        return h("button", { key: i, type: "button", className: on ? "is-on" : undefined, "aria-pressed": on ? "true" : "false" }, o.icon ? h(Icon, { name: o.icon, size: 14 }) : null, o.label);
      }));
  }
  function ToolbarSeparator() { return h("span", { className: "pa-tsep", "aria-hidden": "true" }); }
  function SearchField(p) {
    return h("div", { className: "pa-search", role: "searchbox", "aria-label": p.placeholder, style: { width: p.width || 220 } },
      h(Icon, { name: "search", size: 15 }), h("span", null, p.value || p.placeholder), p.shortcut ? h(Kbd, null, p.shortcut) : null);
  }
  function PopUpButton(p) {
    return h("button", { type: "button", className: cx("pa-pop", yes(p.fill) && "is-fill"), style: p.width ? { width: p.width } : undefined, "aria-haspopup": "listbox" },
      h("span", null, p.icon ? h(Icon, { name: p.icon, size: 15 }) : null, p.label ? h("em", null, p.label) : null, p.value),
      h(Icon, { name: "chevrons-up-down", size: 13 }));
  }
  function TextField(p) {
    return h("div", { className: cx("pa-field", p.align === "end" && "is-end", !p.value && "is-placeholder", yes(p.focused) && "is-focused", yes(p.numeric) && "pa-num"), style: p.width ? { width: p.width } : undefined, role: "textbox", "aria-label": p.label || p.placeholder },
      p.value || p.placeholder);
  }
  function Field(p) {
    return h("div", { className: "pa-labelled", style: p.span ? { gridColumn: "span " + p.span } : undefined },
      p.label ? h("span", { className: "pa-label" }, p.label) : null, p.children, p.hint ? h("span", { className: "pa-hint" }, p.hint) : null);
  }
  function FieldGrid(p) {
    return h("div", { className: "pa-grid", style: { gridTemplateColumns: p.columns || "minmax(0, 1fr)", alignItems: p.align || undefined } }, p.children);
  }
  function Stepper(p) {
    return h("span", { className: "pa-stepper", role: "spinbutton", "aria-valuetext": p.value },
      h("i", null, h(Icon, { name: "minus", size: 12 })), h("span", null, p.value), h("i", null, h(Icon, { name: "plus", size: 12 })));
  }
  function Chip(p) {
    return h("button", { type: "button", className: cx("pa-chip", p.hue && "has-badge", yes(p.selected) && "is-on"), "aria-pressed": yes(p.selected) ? "true" : "false" },
      p.hue ? h(Badge, { hue: p.hue, icon: p.icon, size: 22, round: true }) : null, p.children, p.count != null ? h("small", null, p.count) : null);
  }

  /* ---------- the window ---------- */
  function Window(p) {
    return h("div", { className: "pa pa-window", "data-theme": p.theme || undefined, style: { width: num(p.width, 1280), height: num(p.height, 800) } },
      h("div", { className: "pa-lights", "aria-hidden": "true" }, h("i"), h("i"), h("i")), p.children);
  }
  function Sidebar(p) {
    var groups = list(p.nav);
    return h("nav", { className: "pa-sidebar", "aria-label": "Navigation" },
      h("div", { className: "pa-brand" }, h("b", null, p.app || "Comptoir"), h("small", null, p.venue)),
      h("div", { className: "pa-nav" }, groups.map(function (g, i) {
        var current = g.id === p.current, open = current && list(g.items).length;
        return h("div", { key: i, className: "pa-nav-group" },
          h("div", { className: cx("pa-nav-item", current && !p.currentItem && "is-current"), "aria-current": current && !p.currentItem ? "page" : undefined },
            h(Icon, { name: g.icon, size: 18 }), h("span", null, g.label), g.pill ? h("span", { className: "pa-nav-pill" }, g.pill) : null),
          open ? list(g.items).map(function (s, j) {
            var on = s.id === p.currentItem;
            return h("div", { key: j, className: cx("pa-nav-item", "is-sub", on && "is-current"), "aria-current": on ? "page" : undefined },
              s.hue ? h("span", { className: cx("pa-nav-dot", "pa-hue-" + s.hue), style: { background: "var(--h)" } }) : null,
              h("span", null, s.label), s.count != null ? h("span", { className: "pa-nav-count" }, s.count) : null);
          }) : null);
      })),
      p.status ? h("div", { className: "pa-side-foot" }, h("i"), h("span", null, p.status, p.statusDetail ? h("small", null, p.statusDetail) : null)) : null);
  }
  function Main(p) { return h("div", { className: "pa-main" }, p.children); }
  function Toolbar(p) {
    return h("header", { className: cx("pa-toolbar", yes(p.history) && "has-history") },
      yes(p.history) ? h("div", { className: "pa-history" }, h(IconButton, { icon: "chevron-left", label: "Précédent" }), h(IconButton, { icon: "chevron-right", label: "Suivant", dim: !yes(p.forward) })) : null,
      p.icon ? h(Badge, { hue: p.hue || "slate", icon: p.icon, size: 32 }) : null,
      h("div", { className: cx("pa-title", p.hue && "pa-hue-" + p.hue, p.icon && "has-badge") }, h("b", null, p.title), p.subtitle ? h("span", null, p.hue && !p.icon ? h("i") : null, p.subtitle) : null),
      h("span", { className: "pa-spacer" }), p.children);
  }
  function Split(p) { return h("div", { className: "pa-split" }, p.children); }
  function Content(p) { return h("main", { className: "pa-content", style: p.padding ? { padding: p.padding } : undefined }, p.children); }
  function Inspector(p) { return h("aside", { className: "pa-inspector", "aria-label": p.label || "Inspecteur" }, p.children); }
  function InspectorSection(p) {
    return h("section", { className: "pa-isec" }, p.title ? h(SectionHeader, { title: p.title, meta: p.meta }, p.actions) : null, p.children);
  }
  function InspectorHeader(p) {
    return h("div", { className: "pa-ihead" }, h(Badge, { hue: p.hue, icon: p.icon, size: num(p.badgeSize, 48) }),
      h("div", { style: { minWidth: 0 } }, h("b", null, p.title), p.subtitle ? h("small", null, p.subtitle) : null,
        list(p.tags).length ? h("div", { className: "pa-tags" }, list(p.tags).map(function (t, i) { return h(Tag, { key: i }, t); })) : null));
  }
  function Actions(p) { return h("div", { className: cx("pa-actions", p.align === "start" && "is-start") }, p.children); }

  /* ---------- sections, lists, cards ---------- */
  function SectionHeader(p) {
    return h("div", { className: "pa-head" }, p.hue ? h(Badge, { hue: p.hue, icon: p.icon, size: 24 }) : null, h("b", null, p.title), p.meta ? h("span", null, p.meta) : null,
      p.children ? h("div", { className: "pa-head-actions" }, p.children) : null);
  }
  function Section(p) { return h("section", { className: "pa-section" }, p.children); }
  function List(p) { return h("div", { className: "pa-list", style: yes(p.accent) ? { borderColor: "var(--raspberry)" } : undefined }, p.children); }
  function ListRow(p) {
    return h("div", { className: cx("pa-row", yes(p.selected) && "is-selected", yes(p.flagged) && "is-flagged", yes(p.top) && "is-top", yes(p.sunken) && "is-sunken") },
      p.number != null && p.number !== "" ? h("span", { className: "pa-step-n is-soft" }, p.number) : p.hue ? h(Badge, { hue: p.hue, icon: p.icon, size: num(p.badgeSize, 32) }) : p.icon ? h(Icon, { name: p.icon, size: 16 }) : null,
      h("div", { className: "pa-row-text" }, h("b", null, p.title), p.subtitle ? h("small", { className: p.subtitleTone ? "is-" + p.subtitleTone : undefined }, p.subtitle) : null),
      p.children ? h("div", { className: "pa-row-end" }, p.children) : null,
      p.value ? h("span", { className: cx(yes(p.figure) ? "pa-row-figure" : "pa-row-value", p.valueTone && "is-" + p.valueTone) }, p.value) : null);
  }
  function ListFormRow(p) { return h("div", { className: "pa-row is-sunken" }, p.children); }
  function RequestRow(p) {
    return h("div", { className: "pa-row is-top", style: { paddingTop: 16, paddingBottom: 16 } }, h(Badge, { hue: p.hue, icon: p.icon }),
      h("div", { className: "pa-row-text is-wrap" }, h("b", null, p.actor, h("em", null, " " + p.verb + " "), p.object), h("small", null, p.detail),
        p.children ? h("div", { className: "pa-actions is-start" }, p.children) : null));
  }
  function Change(p) {
    return h("span", { className: "pa-change" }, h("s", { className: "pa-num" }, p.before), h(Icon, { name: "arrow-right", size: 13, className: "pa-arrow" }), h("b", { className: cx("pa-num", p.tone && "pa-" + p.tone) }, p.after));
  }
  function Panel(p) { return h("div", { className: "pa-list pa-panel" }, p.children); }
  function Text(p) { return h("p", { className: cx("pa-text", p.tone === "muted" && "pa-muted", p.size === "small" && "is-small") }, p.children); }
  function ListAddRow(p) {
    return h("div", { className: "pa-row is-add" }, h(Icon, { name: p.icon || "plus", size: 16 }), h("span", { style: { flex: 1 } }, p.children), p.shortcut ? h(Kbd, null, p.shortcut) : null);
  }
  function EventRow(p) {
    return h("div", { className: cx("pa-row", yes(p.selected) && "is-selected") }, h(Badge, { hue: p.hue, icon: p.icon }),
      h("div", { className: "pa-row-text" }, h("b", null, p.actor, h("em", null, " " + p.verb + " "), p.object), h("small", null, p.detail)),
      p.children, h("span", { className: "pa-row-time" }, p.time));
  }
  function RecipeCard(p) {
    return h("article", { className: cx("pa-card", "pa-hue-" + p.hue) },
      h("div", { className: cx("pa-card-name", p.icon && "has-badge") }, p.icon ? h(Badge, { hue: p.hue, icon: p.icon, size: 28 }) : null, h("span", null, p.name)),
      h("div", { className: "pa-card-meta" }, h("span", null, p.batch), p.rate ? h(Rate, { tone: p.tone }, p.rate) : null),
      h("div", { className: "pa-card-cost" }, h("b", null, p.cost), h("span", null, "/ " + p.unit)),
      p.margin != null ? h(MarginBar, { value: p.margin, target: p.target, tone: p.tone, label: "Taux de marque " + p.rate + ", objectif " + p.target + " %" })
        : h("div", { className: cx("pa-card-foot", p.footTone && "is-" + p.footTone) }, p.foot));
  }
  function IconTile(p) {
    return h("div", { className: "pa-icon-tile" }, h(Badge, { hue: p.hue || "slate", icon: p.icon, size: num(p.size, 48) }), h("b", null, p.label), h("small", null, p.icon));
  }
  function IconGrid(p) { return h("div", { className: "pa-icon-grid", style: p.columns ? { gridTemplateColumns: "repeat(" + p.columns + ", minmax(0, 1fr))" } : undefined }, p.children); }
  function CardGrid(p) { return h("div", { className: "pa-cards", style: p.columns ? { gridTemplateColumns: "repeat(" + p.columns + ", minmax(0, 1fr))" } : undefined }, p.children); }
  function ChannelGrid(p) { return h("div", { className: "pa-channels" }, p.children); }
  function ChannelCard(p) {
    if (p.empty) return h("article", { className: "pa-channel is-empty" },
      h("div", { className: "pa-channel-head" }, h(Badge, { hue: p.hue, icon: p.icon }), h("div", null, h("b", null, p.name), h("small", null, p.target))),
      h("p", { className: "pa-channel-empty" }, p.empty), h("div", null, h(Button, { size: "small", icon: "plus" }, p.action)));
    return h("article", { className: "pa-channel" },
      h("div", { className: "pa-channel-head" }, h(Badge, { hue: p.hue, icon: p.icon }), h("div", null, h("b", null, p.name), h("small", null, p.target))),
      h("div", { className: "pa-channel-price" }, h("span", null, "Prix de vente TTC"), h("b", null, p.price)),
      h("div", { className: "pa-lines" }, list(p.lines).map(function (l, i) { return h(Line, { key: i, label: l[0], value: l[1], tight: true }); }),
        h(Line, { label: "Coût complet", value: p.total, total: true, tight: true })),
      h("div", { className: cx("pa-margin", "is-" + p.tone) },
        h("div", { className: "pa-margin-top" }, h("span", null, h("small", null, "Marge"), h("b", null, p.margin)),
          h("span", { style: { textAlign: "right" } }, h("small", null, "Taux de marque"), h("span", { className: cx("pa-display", "pa-" + p.tone) }, p.rate))),
        h(MarginBar, { value: p.rateValue, target: p.targetValue, max: "60", tone: p.tone, label: "Taux de marque " + p.rate }),
        h("p", { className: "pa-" + p.tone }, p.note)));
  }
  function Lines(p) { return h("div", { className: "pa-lines" }, p.children); }
  function Line(p) {
    return h("div", { className: cx("pa-line", yes(p.total) && "is-total", yes(p.tight) && "is-tight") },
      p.swatch ? h("span", { className: "pa-line-swatch", style: { background: "var(--" + p.swatch + ")" } }) : null,
      h("span", { className: "pa-line-key" }, p.label, p.detail ? h("small", { className: p.detailTone ? "is-" + p.detailTone : undefined }, p.detail) : null),
      p.children,
      p.before ? h(F, null, h("s", { className: "pa-num" }, p.before), h(Icon, { name: "arrow-right", size: 13, className: "pa-arrow" })) : null,
      p.value != null ? h(p.before ? "b" : "span", { className: cx("pa-num", p.valueTone && "pa-" + p.valueTone) }, p.value) : null);
  }
  function Callout(p) {
    return h("div", { className: cx("pa-callout", p.tone === "info" && "is-info", yes(p.compact) && "is-compact"), role: p.tone === "info" ? "note" : "status" },
      p.title ? h("div", { className: "pa-callout-title" }, h(Icon, { name: p.icon || "triangle-alert", size: 18 }), p.title) : null,
      h("div", { className: "pa-callout-body" }, p.children));
  }

  /* ---------- tables: rows as data, so that nothing but rows stands inside the table ---------- */
  function Cell(c) {
    if (c == null || c === "") return null;
    if (typeof c === "string") return c;
    if (c.name) return h("span", { className: "pa-cell-name" }, h(Badge, { hue: c.name.hue, icon: c.name.icon }), h("span", { className: "pa-row-text" }, h("b", null, c.name.title), c.name.subtitle ? h("small", null, c.name.subtitle) : null));
    if (c.rate) return h(Rate, { tone: c.tone }, c.rate);
    if (c.price) return h(F, null, h("b", { className: "pa-num" }, c.price), " ", h("span", { className: "pa-muted" }, "/ " + c.unit), c.since ? h("div", { className: "pa-muted pa-num", style: { fontSize: 12, marginTop: 2 } }, c.since) : null);
    if (c.offer) return h("span", { className: "pa-row-text" }, h("b", { style: { fontWeight: 500 } }, c.offer), c.detail ? h("small", null, c.detail) : null);
    if (c.figure) return h("b", { className: cx("pa-display", "pa-num", c.tone && "pa-" + c.tone), style: { fontSize: 17 } }, c.figure);
    return h("span", { className: cx(c.tone && "pa-" + c.tone, c.numeric !== false && "pa-num") }, c.text, c.extra ? h("span", { className: "pa-muted pa-num", style: { fontSize: 12, marginLeft: 6 } }, c.extra) : null);
  }
  function Table(p) {
    var cols = list(p.columns).map(function (c) { return typeof c === "string" ? { label: c } : c; });
    return h("div", { className: "pa-list" }, h("table", { className: "pa-table" },
      h("thead", null, h("tr", null, cols.map(function (o, i) { return h("th", { key: i, className: o.align === "end" ? "is-end" : undefined, style: o.width ? { width: o.width } : undefined }, o.label); }))),
      h("tbody", null, list(p.rows).map(function (r, i) {
        return h("tr", { key: i, className: cx(r.selected && "is-selected", r.flagged && "is-flagged") }, list(r.cells).map(function (c, j) {
          return h("td", { key: j, className: cols[j] && cols[j].align === "end" ? "is-end" : undefined }, Cell(c));
        }));
      }))),
      p.add ? h("div", { className: "pa-row is-add", style: { borderTop: "1px solid var(--line)" } }, h(Icon, { name: p.addIcon || "plus", size: 16 }), h("span", null, p.add)) : null);
  }

  /* ---------- steps ---------- */
  function StepRow(p) {
    var tags = list(p.tags), reading = yes(p.reading);
    return h("div", { className: cx("pa-row", "is-top", yes(p.selected) && "is-selected"), style: { paddingTop: 14, paddingBottom: 14 } },
      reading ? null : h("span", { className: "pa-step-grip" }, h(Icon, { name: "grip-vertical", size: 14 })),
      h("span", { className: cx("pa-step-n", reading && "is-large") }, p.number),
      h("div", { className: "pa-step-body" }, h("div", { className: cx("pa-step-text", reading && "is-reading") }, p.text),
        p.children ? p.children : tags.length ? h("div", { className: "pa-tags" }, tags.map(function (t, i) { return h(Tag, { key: i, icon: t.icon, tone: t.tone }, t.label); }))
          : reading ? null : h("div", { className: "pa-tags" }, h(Tag, { tone: "outline" }, "Ajouter un temps"))),
      reading ? null : h(IconButton, { icon: "trash-2", label: "Supprimer l'étape" }));
  }

  /* ---------- the price chart ---------- */
  function PriceChart(p) {
    var w = num(p.width, 300), hh = num(p.height, 132), pts = list(p.points), L = 4, R = 40, lo = num(p.min, 0), hi = num(p.max, 1), span = num(p.days, 87);
    var X = function (d) { return L + (d / span) * (w - L - R); }, Y = function (v) { return hh - 30 - ((v - lo) / (hi - lo)) * (hh - 64); };
    var d = "M" + X(0) + " " + Y(pts[0].value);
    pts.slice(1).forEach(function (q) { d += " H" + X(q.day) + " V" + Y(q.value); });
    d += " H" + X(span);
    return h("svg", { className: "pa-chart", width: w, height: hh, role: "img", "aria-label": p.label },
      h("line", { x1: L, x2: w - R + 24, y1: hh - 24, y2: hh - 24 }), h("path", { d: d }),
      pts.map(function (q, i) { return h(F, { key: i }, h("text", { className: "is-value", x: X(q.day), y: Y(q.value) - 9 }, q.text), h("text", { x: X(q.day), y: hh - 8 }, q.date)); }),
      h("circle", { cx: X(span), cy: Y(pts[pts.length - 1].value), r: 4.5 }));
  }

  /* ---------- the empty state ---------- */
  function EmptyState(p) {
    return h("div", { className: "pa-empty" },
      h("div", { className: "pa-empty-marks", "aria-hidden": "true" }, list(p.marks).map(function (m, i) { return h(Badge, { key: i, hue: m.hue, icon: m.icon, size: 44 }); })),
      h("h2", null, p.title), h("p", null, p.text), p.children);
  }

  /* ---------- overlays ---------- */
  function ContextMenu(p) {
    return h("div", { className: "pa-menu", role: "menu", style: { left: num(p.x, 0), top: num(p.y, 0) } }, list(p.items).map(function (it, i) {
      if (it === "-" || it.separator) return h("hr", { key: i });
      return h("div", { key: i, role: "menuitem", className: cx("pa-menu-item", it.highlighted && "is-on") }, it.label, it.shortcut ? h("span", null, it.shortcut) : null);
    }));
  }
  function CommandPalette(p) {
    return h("div", { className: "pa-palette", role: "dialog", "aria-label": "Aller à" },
      h("div", { className: "pa-palette-query" }, h(Icon, { name: "search", size: 20 }), h("span", null, p.query), h("em"), h("span", { className: "pa-spacer" }), h(Kbd, null, "Échap")),
      list(p.groups).map(function (g, i) {
        return h(F, { key: i }, h("h6", null, g.title), list(g.items).map(function (it, j) {
          return h("div", { key: j, className: cx("pa-palette-item", it.highlighted && "is-on") },
            it.hue ? h(Badge, { hue: it.hue, icon: it.icon, size: 28 }) : h(Icon, { name: it.icon, size: 18 }),
            h("span", null, it.label), h("small", null, it.detail, it.shortcut ? h(Kbd, null, it.shortcut) : null));
        }));
      }),
      h("div", { className: "pa-palette-foot" }, list(p.hints).map(function (t, i) { return h("span", { key: i }, t); })));
  }
  function Sheet(p) {
    return h("div", { className: "pa-sheet", role: "dialog", "aria-label": p.title, style: { left: num(p.x, 0), width: num(p.width, 480) } },
      h("div", { className: "pa-sheet-head" }, p.hue ? h(Badge, { hue: p.hue, icon: p.icon, size: 44 }) : null,
        h("div", null, h("h3", null, p.title), p.text ? h("p", null, p.text) : null)),
      p.children);
  }
  function SheetPart(p) { return h("div", { className: yes(p.divided) ? "pa-sheet-part" : "pa-sheet-body" }, p.label ? h("div", { className: "pa-label", style: { marginBottom: 10 } }, p.label) : null, p.children); }
  function UndoBanner(p) {
    return h("div", { className: "pa-undo", role: "status" }, h(Icon, { name: p.icon || "trash-2", size: 16 }), h("span", null, p.children), h(Button, null, p.action || "Annuler"), h(Kbd, null, p.shortcut || "⌘Z"));
  }

  var Prune = { Icon: Icon, Badge: Badge, Kbd: Kbd, Tag: Tag, Rate: Rate, MarginBar: MarginBar, CostStack: CostStack, Figure: Figure,
    Button: Button, IconButton: IconButton, Segmented: Segmented, ToolbarSeparator: ToolbarSeparator, SearchField: SearchField, PopUpButton: PopUpButton,
    TextField: TextField, Field: Field, FieldGrid: FieldGrid, Stepper: Stepper, Chip: Chip,
    Window: Window, Sidebar: Sidebar, Main: Main, Toolbar: Toolbar, Split: Split, Content: Content, Inspector: Inspector, InspectorSection: InspectorSection, InspectorHeader: InspectorHeader, Actions: Actions,
    Section: Section, SectionHeader: SectionHeader, List: List, ListRow: ListRow, ListAddRow: ListAddRow, ListFormRow: ListFormRow, EventRow: EventRow, RequestRow: RequestRow, Change: Change, Panel: Panel, Text: Text, RecipeCard: RecipeCard, CardGrid: CardGrid,
    ChannelGrid: ChannelGrid, ChannelCard: ChannelCard, Lines: Lines, Line: Line, Callout: Callout, Table: Table,
    StepRow: StepRow, IconTile: IconTile, IconGrid: IconGrid, PriceChart: PriceChart, EmptyState: EmptyState, ContextMenu: ContextMenu, CommandPalette: CommandPalette, Sheet: Sheet, SheetPart: SheetPart, UndoBanner: UndoBanner,
    iconNames: Object.keys(ICONS) };
  window.Prune = Object.assign(window.Prune || {}, Prune);
})();
