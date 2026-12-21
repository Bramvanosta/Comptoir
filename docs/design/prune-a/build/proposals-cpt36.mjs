// Proposals of the acceptance remark CPT-36: the title of a page and its subtitle sit too tight in the
// 52-point toolbar. Today the title is `title-window` (Bricolage Grotesque 800, 19 on 23) over a
// `caption` subtitle (12 on 16): 39 points of lines in the 51 inside the toolbar's border, 6 above and
// 6 below. Two ways out, drawn beside today:
//   A. the sizes of a native Mac toolbar, the toolbar kept at 52: the title 15 on 18, the subtitle 11
//      on 14, 32 points of lines, 10 above and 9 below; the traffic lights do not move.
//   B. the toolbar raised to 60, the sizes kept: 10 above and below; the traffic lights move down 4
//      to stay centred (`"trafficLightPosition": { "x": 20, "y": 30 }` in tauri.conf.json, today
//      26), and everything under the toolbar moves down 8.
// Each option is a class around the window; the screens are those of the reference. Example data only.
// B was chosen (docs/decisions.md, "The toolbar at 60 points"): the tokens are now its, so today and A
// pin the old height and the old place of the lights.
import { T, scrArt } from "./screens.mjs";
import { SCREENS_M2 } from "./screens-m2.mjs";
import { REFERENCE } from "./reference.mjs";

const OPTION_CSS = `
.cpt36 { width: 100%; height: 100%; }
.cpt36-now .pa-window, .cpt36-a .pa-window { --size-toolbar: 52px; }
.cpt36-now .pa-lights, .cpt36-a .pa-lights { top: 20px; }
.cpt36-a .pa-title b { font-size: 15px; line-height: 18px; font-weight: 800; letter-spacing: -0.01em; }
.cpt36-a .pa-title span { font-size: 11px; line-height: 14px; }
.cpt36-b .pa-window { --size-toolbar: 60px; }
.cpt36-b .pa-lights { top: 24px; }
`;
const style = () => T("style", { dangerouslySetInnerHTML: { __html: OPTION_CSS } });
const OPTIONS = { now: "cpt36-now", a: "cpt36-a", b: "cpt36-b" };
const wrap = (option, build) => () => T("div", { className: "cpt36 " + OPTIONS[option] }, style(), build());

// the screens: Recettes with its margin on a channel, as in the capture; Articles with its inspector;
// Recettes not loaded, whose toolbar has its title alone
const recettes = SCREENS_M2.find((r) => r[0] === "Recettes-marge-marche")[3];
const articles = () => scrArt();
const oneLine = REFERENCE.find((r) => r[0] === "Recettes-non-chargees")[3];

// the top left of the window, from the traffic lights to the first actions, at twice its size
const CROP_W = 640, CROP_H = 100;
const crop = (option, label) => T("div", { style: { marginBottom: 18 } },
  T("div", { style: { font: "600 13px/18px -apple-system, sans-serif", color: "#2b1a28", margin: "0 0 6px 2px" } }, label),
  T("div", { style: { width: CROP_W * 2, height: CROP_H * 2, overflow: "hidden", borderRadius: 8, boxShadow: "0 0 0 1px rgba(0,0,0,.12)" } },
    T("div", { style: { width: 1280, height: 800, transform: "scale(2)", transformOrigin: "0 0" } }, wrap(option, recettes)())));
const scrCrops = () => T("div", { style: { width: 1280, height: 800, boxSizing: "border-box", padding: "14px 0 0", background: "#f4efec" } },
  crop("now", "Aujourd'hui : barre de 52, titre 19 et sous-titre 12, 6 points au-dessus et au-dessous"),
  crop("a", "A : barre de 52, titre 15 et sous-titre 11, 10 points au-dessus et 9 au-dessous"),
  crop("b", "B : barre de 60, titre 19 et sous-titre 12, 10 points au-dessus et au-dessous, feux descendus de 4"));

const NOTE_NOW = "Aujourd'hui : le titre en 19 sur 23 et le sous-titre en 12 sur 16 font 39 points dans les 51 de la barre, 6 au-dessus et 6 au-dessous.";
const NOTE_A = "A : la barre garde 52 points. Le titre passe en 15 sur 18, le sous-titre en 11 sur 14, comme la barre d'une application du Mac : 32 points, 10 au-dessus et 9 au-dessous. Les feux ne bougent pas, le contenu non plus.";
const NOTE_B = "B : la barre monte à 60 points, le titre et le sous-titre gardent leur taille : 10 au-dessus et au-dessous. Les feux descendent de 4 pour rester centrés (trafficLightPosition y 30 au lieu de 26) ; la barre latérale, le contenu et l'inspecteur descendent de 8.";

const rows = [];
for (const [option, name, note] of [["now", "Aujourd-hui", NOTE_NOW], ["a", "A", NOTE_A], ["b", "B", NOTE_B]]) {
  rows.push(
    [`Barre-${name}-recettes`, `CPT-36. ${name === "Aujourd-hui" ? "Aujourd'hui" : "Option " + name}, Recettes`, wrap(option, recettes), note, 1280, 800],
    [`Barre-${name}-articles`, `CPT-36. ${name === "Aujourd-hui" ? "Aujourd'hui" : "Option " + name}, Articles et son inspecteur`, wrap(option, articles), note, 1280, 800],
    [`Barre-${name}-une-ligne`, `CPT-36. ${name === "Aujourd-hui" ? "Aujourd'hui" : "Option " + name}, un titre sans sous-titre`, wrap(option, oneLine), note, 1280, 800],
  );
}
rows.push(["Barre-zoom", "CPT-36. Le haut de la fenêtre, deux fois plus grand", scrCrops, "Le titre et son sous-titre dans chaque version, au double de leur taille, pour comparer l'air au-dessus et au-dessous.", 1280, 800]);

// rows as PROPOSALS: [file, title, build, note, width, height]
export const CPT36_PROPOSALS = rows;
