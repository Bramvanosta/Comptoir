// The screens of the mobile application, drawn ahead of its tickets. Rows as in SCREENS: [key, area, title, build, milestone].
// Each scene is one 1280 by 800 artboard: the desk's wall holding three iPhones (390 by 844 points, scaled), each a
// screen of the same flow with its caption. The phones take the window's theme, as the desk does. Example data only.
// The phone is drawn as iOS draws it (2026-12-04, Bram: "plus natif Apple"): the system font, Liquid Glass for the
// tab bar, the navigation buttons, menus and the keyboard, capsule buttons, inset grouped lists. Comptoir keeps its
// colours, its badges and its rates; the chrome is Apple's.
import { X, T, WALL, desk, appIcon, COMP, STEPS } from "./screens.mjs";

// ---------- the phone ----------
const PW = 390, PH = 844, BEZEL = 11, K = 0.72;
// Liquid Glass: a translucent fill over a blur of what is behind, a light rim and a soft shadow
const RIM = "inset 0 0.5px 0 rgba(255, 255, 255, 0.75), inset 0 0 0 0.5px color-mix(in srgb, var(--fg) 12%, transparent)";
const GLASS = { background: "color-mix(in srgb, var(--surface) 58%, transparent)", backdropFilter: "blur(18px) saturate(180%)", boxShadow: RIM + ", 0 8px 24px rgba(30, 10, 40, 0.14)" };
const GLASS_DARK = { background: "rgba(60, 60, 64, 0.45)", backdropFilter: "blur(18px) saturate(180%)", boxShadow: "inset 0 0.5px 0 rgba(255, 255, 255, 0.35), 0 8px 24px rgba(0, 0, 0, 0.3)", color: "#fff" };
const SEP = "0.5px solid color-mix(in srgb, var(--fg) 14%, transparent)";
const FILL = "color-mix(in srgb, var(--fg) 7%, transparent)";
const svg = (w, h, ...kids) => T("svg", { width: w, height: h, fill: "currentColor", "aria-hidden": "true", style: { flex: "none" } }, ...kids);
const cellular = () => svg(18, 12, ...[[0, 8], [5, 5.5], [10, 3], [15, 0]].map(([x, y]) => T("rect", { x, y, width: 3, height: 12 - y, rx: 1 })));
const wifi = () => svg(17, 12, T("path", { d: "M8.5 2.2c2.6 0 5 1 6.8 2.7l1.2-1.2A11.3 11.3 0 0 0 8.5.5 11.3 11.3 0 0 0 .5 3.7l1.2 1.2a9.6 9.6 0 0 1 6.8-2.7Zm0 3.4c1.7 0 3.2.6 4.4 1.7l1.2-1.2a7.9 7.9 0 0 0-11.2 0l1.2 1.2a6.2 6.2 0 0 1 4.4-1.7Zm0 3.4c.8 0 1.5.3 2 .8L8.5 11.8 6.5 9.8c.5-.5 1.2-.8 2-.8Z" }));
const battery = () => svg(27, 13, T("rect", { x: 0.5, y: 0.5, width: 23, height: 12, rx: 3.8, fill: "none", stroke: "currentColor", strokeOpacity: 0.4 }),
  T("rect", { x: 2, y: 2, width: 18, height: 9, rx: 2.4 }), T("path", { d: "M25 4.5v4c.8-.3 1.3-1.1 1.3-2s-.5-1.7-1.3-2Z", fillOpacity: 0.45 }));
const statusBar = (offline, light) => {
  const bar = T("div", { style: { height: 54, flex: "none", position: "relative", display: "flex", alignItems: "center", justifyContent: "space-between", padding: "4px 30px 0 50px", fontSize: 17, fontWeight: 600, color: light ? "#fff" : "var(--fg)", zIndex: 3 } },
    T("span", { style: { fontVariantNumeric: "tabular-nums" } }, "9:41"),
    T("span", { style: { position: "absolute", left: "50%", top: 11, width: 124, height: 36, marginLeft: -62, borderRadius: 18, background: "#000" } }),
    T("span", { style: { display: "flex", alignItems: "center", gap: 6 } }, T("span", { style: { display: "flex", ...(offline ? { opacity: 0.3 } : {}) } }, cellular()),
      T("span", { style: { display: "flex", ...(offline ? { opacity: 0.3 } : {}) } }, wifi()), battery()));
  if (light) bar.light = true;
  return bar;
};
const home = (light) => T("span", { style: { position: "absolute", left: "50%", bottom: 8, width: 140, height: 5, marginLeft: -70, borderRadius: 3, background: light ? "#fff" : "var(--fg)", zIndex: 6 } });

// the tab bar floats over the content, a capsule of glass; the selected tab sits in a lighter capsule
const TABS = [["book-open", "Recettes"], ["shopping-basket", "Achats"], ["trending-up", "Rentabilité"], ["history", "Activité"]];
const tabBar = (on) => T("div", { style: { position: "absolute", left: 20, right: 20, bottom: 24, height: 62, borderRadius: 31, padding: 4, boxSizing: "border-box", display: "flex", zIndex: 4, ...GLASS } },
  ...TABS.map(([icon, lab], i) => T("div", { style: { flex: 1, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 2, fontSize: 10, fontWeight: 600, borderRadius: 27,
    color: i === on ? "var(--accent)" : "var(--fg)", ...(i === on ? { background: FILL } : {}) } }, X("Icon", { name: icon, size: 23, strokeWidth: i === on ? 2.3 : 1.9 }), lab)));
// a round glass button, or a tinted one for the action that confirms
const circle = (icon, tint, dark) => T("span", { style: { width: 44, height: 44, flex: "none", borderRadius: 22, display: "flex", alignItems: "center", justifyContent: "center",
  ...(tint ? { background: "var(--accent)", color: "var(--on-accent)", boxShadow: "inset 0 0.5px 0 rgba(255, 255, 255, 0.4), 0 6px 16px rgba(30, 10, 40, 0.2)" } : dark ? GLASS_DARK : { ...GLASS, color: "var(--fg)" }) } },
  X("Icon", { name: icon, size: 21, strokeWidth: 2.2 }));
const capsule = (...kids) => T("span", { style: { height: 44, padding: "0 16px", borderRadius: 22, display: "flex", alignItems: "center", gap: 6, fontSize: 17, fontWeight: 600, color: "var(--fg)", ...GLASS } }, ...kids);
// the navigation bar: a glass back button, the title in the middle, glass buttons at the end
const navBar = (title, trailing = [], { lead = "chevron-left", dark } = {}) => T("div", { style: { flex: "none", height: 54, display: "flex", alignItems: "center", gap: 10, padding: "0 16px", position: "relative", zIndex: 3 } },
  circle(lead, false, dark),
  T("b", { style: { position: "absolute", left: 90, right: 90, textAlign: "center", fontSize: 17, fontWeight: 600, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", color: dark ? "#fff" : "var(--fg)" } }, title),
  T("span", { style: { marginLeft: "auto", display: "flex", gap: 10 } }, ...trailing));
// the body of a screen, in points, as iOS sets them: 17 for a row, 34 for a large title
const SPACER = T("div", { style: { flex: 1 } });
const body = (...kids) => T("div", { style: { flex: 1, minHeight: 0, overflow: "hidden", padding: "0 16px", display: "flex", flexDirection: "column", gap: 20 } },
  ...kids.flat().filter(Boolean).map((k) => (k === SPACER || (k.props && k.props.style && k.props.style.flex === 1) ? k : T("div", { style: { flex: "none", display: "flex", flexDirection: "column" } }, k))));
const big = (title, sub) => T("div", { style: { padding: "2px 4px 0" } },
  T("div", { style: { fontSize: 34, lineHeight: "41px", fontWeight: 700, letterSpacing: "0.01em" } }, title), sub ? T("div", { style: { fontSize: 15, lineHeight: "20px", color: "var(--muted)", marginTop: 2 } }, sub) : null);
const zoom = (k) => T("span", { style: { zoom: 1.15, display: "flex", flex: "none" } }, k);

// an inset grouped list: its header, its cells on one rounded card, the separators from the text to the edge
const group = (header, cells, footer) => T("div", { style: { display: "flex", flexDirection: "column" } },
  header ? T("div", { style: { fontSize: 15, lineHeight: "20px", fontWeight: 600, padding: "0 16px 8px", display: "flex", justifyContent: "space-between" } },
    T("span", {}, header[0]), header[1] ? T("span", { style: { color: "var(--muted)", fontWeight: 400 } }, header[1]) : null) : null,
  T("div", { style: { background: "var(--surface)", borderRadius: 24, overflow: "hidden" } }, cells.map((c, i) => c(i === cells.length - 1))),
  footer ? T("div", { style: { fontSize: 13, lineHeight: "18px", color: "var(--muted)", padding: "8px 16px 0" } }, footer) : null);
const CHEV = () => T("span", { style: { display: "flex", color: "var(--muted)", opacity: 0.55 } }, X("Icon", { name: "chevron-right", size: 15, strokeWidth: 2.6 }));
const cell = ({ hue, icon, lead, title, subtitle, tone, value, strong, chev }, ...end) => (last) => T("div", { style: { display: "flex", alignItems: "center", gap: 12, paddingLeft: 16, minHeight: subtitle ? 62 : 50 } },
  lead || (hue ? X("Badge", { hue, icon, size: 32 }) : icon ? T("span", { style: { display: "flex", width: 32, justifyContent: "center", color: "var(--accent)" } }, X("Icon", { name: icon, size: 21, strokeWidth: 2 })) : null),
  T("div", { style: { flex: 1, minWidth: 0, alignSelf: "stretch", display: "flex", alignItems: "center", gap: 8, padding: "9px 16px 9px 0", ...(last ? {} : { borderBottom: SEP }) } },
    T("div", { style: { flex: 1, minWidth: 0, display: "flex", flexDirection: "column" } },
      T("span", { style: { fontSize: 17, lineHeight: "22px", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" } }, title),
      subtitle ? T("span", { style: { fontSize: 15, lineHeight: "20px", color: tone ? `var(--${tone})` : "var(--muted)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" } }, subtitle) : null),
    value ? T("span", { style: { fontSize: 17, fontVariantNumeric: "tabular-nums", whiteSpace: "nowrap", ...(strong ? { fontWeight: 600 } : { color: "var(--muted)" }) } }, value) : null,
    ...end, chev ? CHEV() : null));
// a capsule button, prominent (tinted) or glass
const button = (label, { prominent, icon } = {}) => T("div", { style: { height: 52, borderRadius: 26, display: "flex", alignItems: "center", justifyContent: "center", gap: 8, fontSize: 17, fontWeight: 600,
  ...(prominent ? { background: "var(--accent)", color: "var(--on-accent)", boxShadow: "inset 0 0.5px 0 rgba(255, 255, 255, 0.35), 0 8px 20px rgba(30, 10, 40, 0.18)" } : { ...GLASS, color: "var(--fg)" }) } },
  icon ? X("Icon", { name: icon, size: 19, strokeWidth: 2.2 }) : null, label);
// the segmented control: a capsule, as wide as its segments, the selected one a raised capsule
const segmented = (items, sel) => T("div", { style: { display: "flex" } }, T("div", { style: { display: "inline-flex", padding: 3, borderRadius: 20, background: FILL } },
  ...items.map((t, i) => T("span", { style: { height: 32, padding: "0 18px", borderRadius: 16, display: "flex", alignItems: "center", fontSize: 15, fontWeight: i === sel ? 600 : 500,
    ...(i === sel ? { background: "var(--surface)", boxShadow: "0 2px 8px rgba(30, 10, 40, 0.14)" } : {}) } }, t))));
const searchField = (placeholder, value) => T("div", { style: { height: 44, borderRadius: 22, display: "flex", alignItems: "center", gap: 8, padding: "0 14px", fontSize: 17, background: FILL } },
  T("span", { style: { display: "flex", color: "var(--muted)" } }, X("Icon", { name: "search", size: 18, strokeWidth: 2.2 })),
  value ? T("span", {}, value, T("span", { style: { display: "inline-block", width: 2, height: 21, background: "var(--accent)", verticalAlign: "-4px", marginLeft: 1 } })) : T("span", { style: { color: "var(--muted)" } }, placeholder));
// a menu, opened from a pull-down button: glass, rounded, the chosen item ticked
const menu = (style, items) => T("div", { style: { position: "absolute", zIndex: 5, width: 252, borderRadius: 26, padding: "6px 0", ...GLASS, background: "color-mix(in srgb, var(--surface) 80%, transparent)", boxShadow: RIM + ", 0 24px 60px rgba(30, 10, 40, 0.28)", ...style } },
  ...items.map(([label, sub, on], i) => T("div", { style: { display: "flex", alignItems: "center", gap: 10, padding: "9px 18px 9px 14px", ...(i ? { borderTop: SEP } : {}) } },
    T("span", { style: { width: 20, display: "flex", color: "var(--fg)" } }, on ? X("Icon", { name: "check", size: 17, strokeWidth: 2.6 }) : null),
    T("span", { style: { display: "flex", flexDirection: "column" } }, T("span", { style: { fontSize: 17, lineHeight: "22px" } }, label), sub ? T("span", { style: { fontSize: 13, lineHeight: "17px", color: "var(--muted)" } }, sub) : null))));
const notice = (icon, text, tone) => T("div", { style: { display: "flex", alignItems: "center", gap: 10, padding: "12px 16px", borderRadius: 20, fontSize: 15, lineHeight: "20px", fontWeight: 600, background: `var(--${tone}-soft)`, color: `var(--${tone})` } },
  X("Icon", { name: icon, size: 18, strokeWidth: 2.2 }), text);
const note = (title, text) => T("div", { style: { padding: "14px 16px", borderRadius: 24, background: "var(--warn-soft)", display: "flex", flexDirection: "column", gap: 4 } },
  T("b", { style: { fontSize: 17, fontWeight: 600, color: "var(--warn)", display: "flex", alignItems: "center", gap: 8 } }, X("Icon", { name: "triangle-alert", size: 18, strokeWidth: 2.2 }), title),
  T("span", { style: { fontSize: 15, lineHeight: "21px" } }, text));
const figure = (value, unit) => T("div", { style: { display: "flex", alignItems: "baseline", gap: 6 } },
  T("b", { style: { fontSize: 44, lineHeight: "50px", fontWeight: 700, letterSpacing: "-0.01em", fontVariantNumeric: "tabular-nums" } }, value), T("span", { style: { fontSize: 17, color: "var(--muted)" } }, unit));
const label = (t) => T("span", { style: { fontSize: 15, color: "var(--muted)" } }, t);
const heading = (hue, icon, title) => T("div", { style: { display: "flex", alignItems: "center", gap: 14, padding: "0 4px" } }, X("Badge", { hue, icon, size: 52 }),
  T("div", { style: { fontSize: 26, lineHeight: "31px", fontWeight: 700 } }, title));
// the iOS stepper: two halves of a capsule
const stepper = () => T("span", { style: { display: "flex", alignItems: "center", height: 34, borderRadius: 17, background: FILL, fontSize: 22 } },
  T("span", { style: { width: 46, textAlign: "center" } }, "−"), T("span", { style: { width: 1, height: 18, background: "var(--line-strong)" } }), T("span", { style: { width: 46, textAlign: "center" } }, "+"));
// the decimal keyboard, on its glass, its keys rounded
const keypad = () => T("div", { style: { flex: "none", margin: "0 5px 5px", borderRadius: "30px 30px 50px 50px", padding: "10px 8px 36px", display: "grid", gridTemplateColumns: "repeat(3, 1fr)", gap: 7, ...GLASS, background: "color-mix(in srgb, var(--surface-sunken) 80%, transparent)" } },
  ...["1", "2", "3", "4", "5", "6", "7", "8", "9", ",", "0", "⌫"].map((k) => T("div", { style: { height: 48, borderRadius: 12, display: "flex", alignItems: "center", justifyContent: "center", fontSize: 25, color: "var(--fg)",
    ...(k === "," || k === "⌫" ? {} : { background: "var(--surface)", boxShadow: "0 1px 0 rgba(30, 10, 40, 0.18)" }) } }, k)));
const phone = (caption, ...screenKids) => T("div", { style: { display: "flex", flexDirection: "column", alignItems: "center", gap: 18 } },
  T("div", { style: { width: (PW + 2 * BEZEL) * K, height: (PH + 2 * BEZEL) * K, position: "relative", flex: "none" } },
    T("div", { style: { position: "absolute", left: 0, top: 0, width: PW + 2 * BEZEL, height: PH + 2 * BEZEL, padding: BEZEL, boxSizing: "border-box", transform: `scale(${K})`, transformOrigin: "0 0", borderRadius: 66, background: "#141216", boxShadow: "inset 0 0 0 2px #3b3740, 0 40px 80px rgba(40, 10, 50, 0.32)" } },
      T("div", { className: "pa", style: { position: "relative", width: PW, height: PH, borderRadius: 55, overflow: "hidden", background: "var(--bg)", color: "var(--fg)", fontFamily: "var(--font-ui)", display: "flex", flexDirection: "column" } },
        ...screenKids, home(screenKids.some((k) => k && k.light))))),
  T("div", { style: { width: 280, height: 36, textAlign: "center", fontSize: 13, lineHeight: "18px", fontWeight: 600, color: "var(--fg)" } }, caption));
const scene = (...phones) => desk(T("div", { className: "pa", style: { position: "absolute", inset: 0, display: "flex", alignItems: "center", justifyContent: "center", gap: 64, paddingTop: 4, background: WALL } }, ...phones));
const tick = () => T("span", { style: { width: 30, height: 30, flex: "none", borderRadius: 15, display: "flex", alignItems: "center", justifyContent: "center", background: "var(--good)", color: "var(--surface)" } }, X("Icon", { name: "check", size: 17, strokeWidth: 3 }));
const BOTTOM = () => T("div", { style: { height: 96 } });
const bottomBar = (...kids) => T("div", { style: { position: "absolute", left: 16, right: 16, bottom: 34, zIndex: 4, display: "flex", gap: 10 } }, ...kids.map(([k, f]) => T("div", { style: { flex: f, display: "flex", flexDirection: "column" } }, k)));

// ---------- the technical sheet at the bench ----------
const R = [["Tartelette citron meringuée", "gold", "tartelette", "12 pièces"], ["Flan vanille", "gold", "flan", "8 parts"], ["Tarte fine aux pommes", "gold", "tarte", "8 parts"], ["Tarte au chocolat", "gold", "chocolat", "8 parts"]];
const B2 = [["Cookie chocolat noisette", "amber", "cookie", "24 pièces"], ["Financier noisette", "amber", "financier", "30 pièces"], ["Sablé breton", "amber", "sable", "40 pièces"]];
const recipes = () => [statusBar(), body(big("Recettes", "17 recettes"), searchField("Chercher une recette"),
  group(["Tartes et flans", "4"], R.map((r) => cell({ hue: r[1], icon: r[2], title: r[0], subtitle: r[3], chev: true }))),
  group(["Biscuits", "4"], B2.map((r) => cell({ hue: r[1], icon: r[2], title: r[0], subtitle: r[3], chev: true })))), tabBar(0)];
const sheet = () => [statusBar(), navBar("", [circle("ellipsis")]), body(
  heading("gold", "tartelette", "Tartelette citron meringuée"),
  segmented(["Fiche", "Coûts"], 0),
  group(null, [cell({ title: "Pour", value: "24 pièces", strong: true }, stepper())]),
  group(["À peser", "5"], COMP.map((c, i) => cell({ hue: c[2], icon: c[3], title: c[0].replace(", pour les moules", "").replace(", zestes", ""), subtitle: c[1].startsWith("Recette") ? "Base, voir sa fiche" : "Ingrédient", value: ["1,2 kg", "720 g", "600 g", "40 g", "2 pièces"][i], strong: true })))),
  bottomBar([button("Commencer les étapes", { prominent: true, icon: "list-ordered" }), 1])];
const step = (n, text, state, tags) => (last) => T("div", { style: { display: "flex", alignItems: "flex-start", gap: 14, padding: "14px 16px", ...(last ? {} : { borderBottom: SEP }), ...(state === "now" ? { background: "color-mix(in srgb, var(--accent) 7%, var(--surface))" } : {}) } },
  state === "done" ? tick() : T("span", { style: { width: 30, height: 30, flex: "none", borderRadius: 15, display: "flex", alignItems: "center", justifyContent: "center", fontSize: 16, fontWeight: 700,
    ...(state === "now" ? { background: "var(--accent)", color: "var(--on-accent)" } : { background: FILL }) } }, n),
  T("div", { style: { display: "flex", flexDirection: "column", gap: 10, minWidth: 0 } },
    T("div", { style: { fontSize: state === "now" ? 21 : 17, lineHeight: state === "now" ? "29px" : "23px", ...(state === "now" ? { fontWeight: 500 } : {}), ...(state === "done" ? { color: "var(--muted)", textDecoration: "line-through" } : {}) } }, text),
    tags ? T("div", { style: { display: "flex" } }, zoom(tags)) : null));
const steps = () => [statusBar(), navBar("Étape 2 sur 6", [circle("ellipsis")]), body(
  group(null, [
    step(1, "Abaisser la pâte sucrée à 2,5 mm, foncer les cercles de 8 cm, piquer.", "done"),
    step(2, STEPS[1][0], "now", X("Tag", { icon: "timer" }, "Four ventilé, reste 12:40")),
    step(3, STEPS[2][0], "next")])),
  bottomBar([button("Précédente"), 1], [button("Étape faite", { prominent: true, icon: "check" }), 1.6])];
const scnSheet = () => scene(phone("Chercher une recette", ...recipes()), phone("Ce qu'il faut peser, pour deux fournées", ...sheet()), phone("Les étapes en grand, cochées une à une", ...steps()));

// ---------- the margins on the go ----------
const M = [["Tartelette citron meringuée", "gold", "tartelette", "3,74 €", "40,3 %", "good"], ["Paris-brest individuel", "copper", "paris-brest", "2,88 €", "31,2 %", "bad"], ["Flan vanille", "gold", "flan", "1,92 €", "52,1 %", "good"], ["Éclair café", "copper", "eclair", "1,96 €", "44,1 %", "good"], ["Fraisier", "rose", "fraise", "14,70 €", "41,8 %", "good"], ["Entremets framboise pistache", "rose", "entremets", "au moins 21,40 €", "incomplet", "warn"]];
// the channel is chosen in a menu, from a pull-down button in the navigation bar
const margins = () => [statusBar(), T("div", { style: { flex: "none", height: 54, display: "flex", alignItems: "center", justifyContent: "flex-end", padding: "0 16px" } },
  capsule("Salon de thé", T("span", { style: { display: "flex", color: "var(--muted)" } }, X("Icon", { name: "chevron-down", size: 16, strokeWidth: 2.4 })))),
  menu({ right: 16, top: 112 }, [["Salon de thé", "objectif 40 %", true], ["Commande", "objectif 35 %"], ["Marché", "objectif 35 %"], ["Événement", "objectif 45 %"]]),
  body(big("Recettes", "Taux de marque, Salon de thé"),
    group(null, M.map((m) => cell({ hue: m[1], icon: m[2], title: m[0], subtitle: m[5] === "warn" ? m[3] : m[3] + " par pièce", ...(m[5] === "warn" ? { tone: "warn" } : {}) }, zoom(X("Rate", { tone: m[5] }, m[4])))))), tabBar(0)];
const costs = () => [statusBar(), navBar("", [circle("ellipsis")]), body(
  heading("gold", "tartelette", "Tartelette citron meringuée"),
  segmented(["Fiche", "Coûts"], 1),
  T("div", { style: { padding: "0 4px", display: "flex", flexDirection: "column", gap: 10 } }, label("Coût de revient complet"), figure("3,74 €", "par pièce"),
    X("CostStack", { parts: [{ share: 21.4, colour: "seg-1" }, { share: 53.5, colour: "seg-2" }, { share: 1.2, colour: "seg-3" }, { share: 24, colour: "seg-4" }] })),
  group(null, [["seg-1", "Matière", null, "0,80 €"], ["seg-2", "Main d'oeuvre", "6 min à 20,00 € de l'heure", "2,00 €"], ["seg-3", "Énergie", null, "0,04 €"], ["seg-4", "Part de l'atelier", "6 min à 9,00 € de l'heure", "0,90 €"]]
    .map(([sw, t, d, v]) => cell({ lead: T("span", { style: { width: 12, height: 12, borderRadius: 4, background: `var(--${sw})`, flex: "none" } }), title: t, subtitle: d, value: v, strong: true })))), tabBar(0)];
const perChannel = () => [statusBar(), navBar("Par canal"), body(
  group(null, [
    cell({ hue: "copper", icon: "coffee", title: "Salon de thé", subtitle: "6,90 €, objectif 40 %" }, zoom(X("Rate", { tone: "good" }, "40,3 %"))),
    cell({ hue: "blue", icon: "shopping-bag", title: "Commande", subtitle: "5,50 €, objectif 35 %" }, zoom(X("Rate", { tone: "bad" }, "22,8 %"))),
    cell({ hue: "green", icon: "store", title: "Marché", subtitle: "5,00 €, objectif 35 %" }, zoom(X("Rate", { tone: "bad" }, "11,9 %"))),
    cell({ hue: "lavender", icon: "calendar", title: "Événement", subtitle: "Pas vendue sur ce canal" })], "Prix TTC, taux de marque hors taxes."),
  note("Marché sous l'objectif", "Il faudrait 6,78 € TTC pour atteindre 35 %.")), tabBar(0)];
const scnMargins = () => scene(phone("Le taux de marque de chaque recette, canal par canal", ...margins()), phone("Ce que coûte une pièce", ...costs()), phone("Ce qu'elle laisse sur chaque canal", ...perChannel()));

// ---------- a price seen at the market ----------
const search = () => [statusBar(true), body(big("Achats", "15 articles"), searchField("", "citr"),
  group(null, [
    cell({ hue: "gold", icon: "citron", title: "Citron jaune", subtitle: "Primeur exemple, cagette de 5 kg", value: "3,20 €", chev: true }),
    cell({ hue: "green", icon: "citron", title: "Citron vert", subtitle: "Aucune offre", tone: "warn", chev: true })]),
  SPACER, notice("triangle-alert", "Hors réseau, tout reste sur ce téléphone", "warn"), BOTTOM()), tabBar(1)];
const typing = () => [statusBar(true), navBar("Nouveau prix", [circle("check", true)], { lead: "x" }), body(
  T("div", { style: { display: "flex", alignItems: "center", gap: 12, padding: "0 4px" } }, X("Badge", { hue: "gold", icon: "citron", size: 40 }),
    T("div", { style: { display: "flex", flexDirection: "column" } }, T("b", { style: { fontSize: 17, fontWeight: 600 } }, "Citron jaune"), label("Primeur exemple, cagette de 5 kg"))),
  T("div", { style: { padding: "16px 18px", borderRadius: 24, background: "var(--surface)", display: "flex", flexDirection: "column", gap: 2 } },
    label("Prix HT, le kg"),
    T("div", { style: { display: "flex", alignItems: "center", gap: 4 } }, T("b", { style: { fontSize: 44, lineHeight: "52px", fontWeight: 700, fontVariantNumeric: "tabular-nums" } }, "3,60 €"), T("span", { style: { width: 2.5, height: 40, background: "var(--accent)", borderRadius: 1 } })),
    T("span", { style: { fontSize: 13, color: "var(--muted)" } }, "Avant : 3,20 € depuis le 17 nov.")),
  group(null, [cell({ title: "À partir du", value: "aujourd'hui, 3 déc." })])), keypad()];
const changed = () => [statusBar(true), navBar("Citron jaune"), body(
  notice("circle-check", "Prix enregistré sur ce téléphone", "good"),
  T("div", { style: { padding: "0 4px", display: "flex", flexDirection: "column", gap: 2 } }, label("Prix de l'offre retenue"), figure("3,60 €", "/ kg")),
  group(["Ce que ça change"], [["Crème citron", "le kg", "10,25 €", "10,41 €"], ["Tartelette", "coût complet", "3,74 €", "3,75 €"], ["Marché", "taux de la tartelette", "11,9 %", "11,8 %", "bad"]]
    .map(([t, d, a, b, tone]) => cell({ title: t, subtitle: d }, T("span", { style: { fontSize: 15, color: "var(--muted)", textDecoration: "line-through" } }, a),
      T("span", { style: { fontSize: 17, fontWeight: 600, fontVariantNumeric: "tabular-nums", ...(tone ? { color: `var(--${tone})` } : {}) } }, b)))),
  SPACER, notice("clock", "Envoyé au Mac dès que le réseau revient", "warn"), BOTTOM()), tabBar(1)];
const scnPrice = () => scene(phone("Au marché, l'article retrouvé", ...search()), phone("Le prix vu, tapé tout de suite", ...typing()), phone("Ce qu'il change, même hors réseau", ...changed()));

// ---------- synchronisation and offline ----------
// on the phone an event names its object, the group above it says who
const ev = (hue, icon, obj, detail, time) => cell({ hue, icon, title: obj, subtitle: detail }, T("span", { style: { fontSize: 15, color: "var(--muted)", alignSelf: "flex-start", paddingTop: 2 } }, time));
const pending = () => [statusBar(true), body(big("Activité", "3 modifications en attente"),
  notice("clock", "Hors réseau depuis 14:05", "warn"),
  group(["Ce téléphone, à envoyer", "3"], [
    ev("gold", "citron", "Citron jaune", "3,20 € devient 3,60 € le kg", "14:12"),
    ev("rose", "framboise", "Framboise surgelée", "8,40 € devient 8,90 € le kg", "14:15"),
    ev("amber", "miel", "Miel de fleurs", "nouvelle offre, Primeur exemple", "14:20")])), tabBar(3)];
const syncState = () => [statusBar(), navBar("Synchronisation"), body(
  T("div", { style: { display: "flex", flexDirection: "column", alignItems: "center", gap: 6, padding: "10px 0 0" } },
    T("span", { style: { width: 64, height: 64, borderRadius: 32, display: "flex", alignItems: "center", justifyContent: "center", background: "var(--good-soft)", color: "var(--good)" } }, X("Icon", { name: "check", size: 32, strokeWidth: 2.5 })),
    T("div", { style: { fontSize: 28, lineHeight: "34px", fontWeight: 700, marginTop: 6 } }, "À jour"),
    label("Synchronisé à 16:42")),
  group(null, [cell({ icon: "arrow-right", title: "3 envoyées", subtitle: "les prix et l'offre de cet après-midi" }), cell({ icon: "download", title: "2 reçues", subtitle: "du Mac de l'atelier" })]),
  group(["Ce téléphone"], [cell({ hue: "slate", icon: "house", title: "Serveur exemple", subtitle: "relié depuis le 1er déc.", chev: true }), cell({ hue: "slate", icon: "key-round", title: "Données sur ce téléphone", subtitle: "17 recettes, 15 articles, 4 canaux" })])), tabBar(3)];
const received = () => [statusBar(), body(big("Activité", "Aujourd'hui"),
  group(["Mac de l'atelier", "2"], [
    ev("gold", "tartelette", "Tartelette citron", "crème citron : 550 g devient 600 g", "16:30"),
    ev("gold", "beurre", "Beurre doux 82 %", "9,10 € devient 9,40 € le kg", "15:02")]),
  note("Changé des deux côtés", "Framboise surgelée : 8,90 € ici à 14:15, 8,70 € sur le Mac à 15:40. Le plus récent reste, 8,70 €."),
  group(["Ce téléphone", "plus tôt"], [ev("gold", "citron", "Citron jaune", "3,20 € devient 3,60 € le kg", "14:12")])), tabBar(3)];
const scnSync = () => scene(phone("Hors réseau, ce qui attend", ...pending()), phone("Le réseau revenu, tout est parti", ...syncState()), phone("Ce que le Mac a changé, le plus récent gagne", ...received()));

// ---------- the first launch: linking the phone ----------
const welcome = () => [statusBar(), body(
  T("div", { style: { flex: 1, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: 12, textAlign: "center" } },
    appIcon(84),
    T("div", { style: { fontSize: 34, lineHeight: "41px", fontWeight: 700, marginTop: 10 } }, "Comptoir"),
    T("div", { style: { fontSize: 17, lineHeight: "23px", color: "var(--muted)", maxWidth: 270 } }, "Relie ce téléphone aux données de ton Mac.")),
  T("div", { style: { display: "flex", flexDirection: "column", gap: 12, paddingBottom: 40 } },
    button("Scanner le code du Mac", { prominent: true, icon: "camera" }), button("Saisir l'adresse du serveur")))];
// the camera fills the screen, the glass floats over it
const scan = () => [T("div", { style: { position: "absolute", inset: 0, background: "#0e0b10", display: "flex", alignItems: "center", justifyContent: "center" } },
    T("div", { style: { width: 230, height: 230, position: "relative" } },
      ...[[0, 0, "Top", "Left"], [0, 1, "Top", "Right"], [1, 0, "Bottom", "Left"], [1, 1, "Bottom", "Right"]].map(([b, r, v, h]) => T("i", { style: { position: "absolute", [b ? "bottom" : "top"]: 0, [r ? "right" : "left"]: 0, width: 44, height: 44, ["border" + v]: "4px solid #fff", ["border" + h]: "4px solid #fff", [`border${v}${h}Radius`]: 22 } })),
      T("div", { style: { position: "absolute", inset: 46, display: "grid", gridTemplateColumns: "repeat(7, 1fr)", gap: 4, opacity: 0.9 } },
        ...Array.from({ length: 49 }, (_, i) => T("i", { style: { background: [0, 1, 2, 5, 7, 9, 12, 14, 16, 18, 19, 22, 24, 27, 29, 31, 33, 35, 36, 38, 40, 41, 44, 46, 47, 48].includes(i) ? "#fff" : "transparent", borderRadius: 2 } }))))),
  statusBar(false, true), navBar("Scanner", [], { lead: "x", dark: true }),
  T("div", { style: { position: "absolute", left: 24, right: 24, bottom: 56, padding: "14px 18px", borderRadius: 24, fontSize: 15, lineHeight: "21px", textAlign: "center", ...GLASS_DARK } },
    "Sur le Mac : Réglages, Données, Relier un téléphone.")];
const linked = () => [statusBar(), body(
  T("div", { style: { flex: 1, display: "flex", flexDirection: "column", justifyContent: "center", gap: 22 } },
    T("div", { style: { display: "flex", flexDirection: "column", alignItems: "center", gap: 8, textAlign: "center" } },
      T("span", { style: { width: 64, height: 64, borderRadius: 32, display: "flex", alignItems: "center", justifyContent: "center", background: "var(--good-soft)", color: "var(--good)" } }, X("Icon", { name: "check", size: 32, strokeWidth: 2.5 })),
      T("div", { style: { fontSize: 28, lineHeight: "34px", fontWeight: 700, marginTop: 6 } }, "Pâtisserie exemple"),
      T("div", { style: { fontSize: 15, lineHeight: "20px", color: "var(--muted)" } }, "Tout est sur ce téléphone, même sans réseau.")),
    group(null, [
      cell({ hue: "gold", icon: "book-open", title: "17 recettes", subtitle: "fiches et coûts" }),
      cell({ hue: "green", icon: "shopping-basket", title: "15 articles", subtitle: "6 fournisseurs" }),
      cell({ hue: "blue", icon: "store", title: "4 canaux", subtitle: "prix et objectifs" })])),
  T("div", { style: { paddingBottom: 40, display: "flex", flexDirection: "column" } }, button("Commencer", { prominent: true })))];
const scnLink = () => scene(phone("Le premier lancement", ...welcome()), phone("Le code affiché par le Mac", ...scan()), phone("Les données reçues, gardées sur le téléphone", ...linked()));

export const SCREENS_MOBILE = [
  ["Mobile-premier-lancement", "Mobile", "Relier le téléphone, proposé", scnLink, "Mobile"],
  ["Mobile-fiche", "Mobile", "La fiche technique à l'établi, proposé", scnSheet, "Mobile"],
  ["Mobile-marges", "Mobile", "Les marges en déplacement, proposé", scnMargins, "Mobile"],
  ["Mobile-prix-marche", "Mobile", "Un prix vu au marché, proposé", scnPrice, "Mobile"],
  ["Mobile-synchronisation", "Mobile", "Hors réseau et synchronisation, proposé", scnSync, "Mobile"],
];
