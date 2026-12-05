// A proposal of M2, to discuss with Bram: the photo reading is given the names of the venue's appliances,
// so a step's appliance is one of the venue's when the photo names it, and says so when it names none.
// Built on the draft of the acceptance of 0.1.0-rc.5 (the step's appliance and time on the right). Example data only.
import { X, T, B, label, field, tf, scrRec, APP } from "./screens.mjs";

const SHEET_X = 232 + 34, SHEET_W = 980;
const paper = (name, lines) => T("div", { style: { display: "flex", flexDirection: "column", gap: 8 } },
  T("div", { style: { padding: 20, borderRadius: 10, border: "1px solid var(--line)", background: "var(--surface-sunken)", fontFamily: "'Bradley Hand', 'Noteworthy', cursive", fontSize: 15, lineHeight: "26px", color: "var(--fg)", transform: "rotate(-0.6deg)" } },
    lines.map((l) => T("div", {}, l))),
  T("div", { style: { display: "flex", justifyContent: "space-between" } }, label(name), B("Changer de photo", { size: "small" })));
const comp = (hue, icon, title, sub, qty, create) => X("ListRow", { hue, icon, badgeSize: 28, title, subtitle: sub, value: qty }, create ? X("Tag", { tone: "warn" }, "à créer") : null);

// the step of an appliance the venue does not have: the name stays, the tag says it, a click links it
const unknown = (on) => T("span", { style: { display: "inline-flex", alignItems: "center", gap: 8 } },
  X("Tag", { tone: "warn" }, "aucun appareil de ce nom"),
  T("span", { className: "pa-num", style: on ? { boxShadow: "inset 0 0 0 2px var(--focus)", borderRadius: 4, padding: "0 4px" } : {} }, "Four à sole 20 min"));
const draft = (on) => X("Sheet", { x: SHEET_X, width: SHEET_W, hue: "lavender", icon: "camera", title: "Nouvelle recette depuis une photo", text: "Relis avant de créer." },
  X("SheetPart", {}, T("div", { style: { display: "grid", gridTemplateColumns: "260px minmax(0, 1fr)", gap: 28, alignItems: "start" } },
    paper("fiche-brioche.jpg", ["Brioche (2 moules)", "500 g farine", "250 g lait", "100 g beurre", "", "petrir 5 min + sel", "laisser pousser 1h à 1h15", "façonner", "cuire 20 min four à sole 180"]),
    T("div", { style: { display: "flex", flexDirection: "column", gap: 16 } },
      X("FieldGrid", { columns: "2fr 1fr" }, field("Nom", tf("Brioche")), field("Catégorie", X("PopUpButton", { fill: true, value: "Viennoiseries" }))),
      T("div", {}, T("div", { className: "pa-label", style: { marginBottom: 8 } }, "Composants, 3"), X("List", {},
        comp("slate", "farine", "Farine T55", "Lu « 500 g farine »", "500 g"),
        comp("blue", "milk", "Lait", "Lu « 250 g lait »", "250 g", true),
        comp("gold", "beurre", "Beurre doux", "Lu « 100 g beurre »", "100 g"))),
      T("div", {}, T("div", { className: "pa-label", style: { marginBottom: 8 } }, "Étapes, 4"), X("Lines", {},
        X("Line", { label: "Pétrir 5 min, puis ajouter le sel.", detail: "Lu « petrir 5 min + sel », au batteur mélangeur de l'établissement", value: "Batteur mélangeur 5 min" }),
        X("Line", { label: "Laisser pousser 1 h à 1 h 15.", detail: "Lu « laisser pousser 1h à 1h15 »", value: "Repos 1 h 15" }),
        X("Line", { label: "Façonner.", value: "Travail 10 min" }),
        X("Line", { label: "Cuire 20 min à 180 °C.", detail: "Lu « cuire 20 min four à sole 180 »", detailTone: "warn" }, unknown(on)))),
      X("Text", { tone: "muted", size: "small" }, "Les appareils lus sont ceux de l'établissement. Un nom qu'il n'a pas reste sur l'étape : son énergie ne sera pas comptée tant qu'il n'est relié à aucun appareil.")))),
  X("Actions", {}, B("Annuler"), B("Créer la recette", { variant: "primary" })));

const linkMenu = X("ContextMenu", { x: 1004, y: 428, items: [
  ...APP.map((a, i) => ({ label: a[1], shortcut: a[3], ...(i === 0 ? { highlighted: true } : {}) })),
  "-", { label: "Créer l'appareil « Four à sole »…" }, { label: "Garder « Four à sole » sans appareil" }] });

const scrDraft = () => scrRec(draft(false));
const scrLink = () => scrRec([draft(true), linkMenu]);

// rows as PROPOSALS: [file, title, build, note, width, height]
export const APPLIANCE_PROPOSALS = [
  ["Photo-appareils", "Les appareils de l'établissement dans la lecture d'une photo", scrDraft, "La lecture reçoit les noms des appareils de l'établissement, comme elle reçoit déjà ceux des articles : « petrir » devient le Batteur mélangeur, et non un « Pétrin » qui n'existe pas.\n\nQuand la photo nomme un appareil que l'établissement n'a pas, le nom reste sur l'étape, en orange, comme un article « à créer ». La recette se crée quand même ; le coût complet dira ensuite que l'énergie de cette étape manque.\n\nCe qui part en plus : les noms des appareils, jamais leur puissance.", 1280, 800],
  ["Photo-appareil-relier", "Relier l'appareil inconnu, sans quitter le brouillon", scrLink, "Un clic sur l'appareil inconnu ouvre un menu : les appareils de l'établissement avec leur puissance, créer l'appareil (le même popover que dans une étape : puissance et utilisation), ou garder le nom sans appareil.\n\nLe cœur rapproche le nom lu d'un appareil par son nom sans accents ni majuscules ; c'est le modèle qui choisit parmi les noms reçus, jamais le cœur qui devine.", 1280, 800],
];
