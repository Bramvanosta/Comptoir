// Mockups being redrawn with Bram, on the canvas page "En cours" while it holds one: each block is a set of
// screens that will replace those of a milestone once Bram confirms it. Rows: [file, title, build, note].
// The screens of M3 that no mockup drew, decided on 2026-12-07 ("The choices of the tickets of M3"): moving an
// offer and merging two articles (CPT-15.13), "Comparer les offres" in the inspector of an article (CPT-15.1),
// the request of a merge (CPT-16.21), and deleting a channel or an appliance from its "…" menu (CPT-16.20).
import { X, T, B, isec, sec, field, tf, ART, TYP, AICON, ev } from "./screens.mjs";
import { scr, truck, actTb, today, decide } from "./screens-m3.mjs";

// ---------- Articles: the list, with "Beurre doux", an article read from a photo that is the butter again ----------
const ARTS = [...ART.slice(0, 2), ["Beurre doux", null, null, null, null, null, "ing", "photo"], ...ART.slice(2)];
const artRows = (selected) => X("Table", { columns: ["Article", "Offre retenue", { label: "Prix", align: "end" }], rows: ARTS.map((a) => {
  const t = TYP[a[6] || "ing"];
  const [icon, hue] = AICON[a[0]] || (a[0] === "Beurre doux" ? ["beurre", "gold"] : [t[2], t[1]]);
  const subtitle = t[0] + (a[0] === "Beurre doux 82 %" || a[0] === "Citron jaune" ? ", 2 offres" : a[7] ? ", lu sur une photo" : "");
  return { ...(a[0] === selected ? { selected: true } : {}), cells: [{ name: { hue, icon, title: a[0], subtitle } }, a[1] ? { offer: a[1], detail: a[2] } : { rate: "Aucune offre", tone: "warn" }, a[3] ? { price: a[3], unit: a[4], since: "depuis le " + a[5] } : ""] };
}) });
const artTb = X("Toolbar", { title: "Articles", subtitle: "16 articles, 2 sans prix" }, X("PopUpButton", { value: "Tous les types" }), X("SearchField", { placeholder: "Chercher un article", shortcut: "⌘F" }), B("Nouvel article", { variant: "primary", icon: "plus" }));
const articles = (selected, inspector, over) => scr({ nav: "ach", item: "art", toolbar: artTb, content: artRows(selected), inspector, over });

// the butter, its two offers and "Comparer les offres" under them
const butter = [
  X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux 82 %", tags: ["Ingrédient", "En grammes", "6 recettes"] }),
  isec("Prix de l'offre retenue", "",
    X("Figure", { value: "9,40 €", unit: "/ kg" }),
    T("p", { className: "pa-isec-text" }, "Laiterie exemple, la plaque de 1 kg, depuis le 12 nov. 2026")),
  isec("Offres", "2",
    X("List", {}, X("ListRow", { hue: "slate", icon: "truck", title: "Laiterie exemple", subtitle: "Plaque de 1 kg à 9,40 €", selected: true }, X("Rate", { tone: "good" }, "Retenue")),
      X("ListRow", { hue: "slate", icon: "truck", title: "Grossiste exemple", subtitle: "Carton de 10 kg, 5,3 % de moins" }, B("Retenir", { size: "small" }))),
    X("Actions", { align: "start" }, B("Ajouter une offre", { size: "small", icon: "plus" }), B("Comparer les offres", { size: "small", icon: "scale" }))),
  isec("Sert dans", "6 recettes", X("Lines", {}, ["Tartelette citron meringuée", "Financier noisette", "Pâte sucrée", "Crème citron", "Flan vanille", "Cookie chocolat noisette"]
    .map((n) => X("Line", { label: n }, X("Icon", { name: "chevron-right", size: 14 }))))),
];

// the lemon, with an offer of limes added to it by mistake
const lemon = [
  X("InspectorHeader", { hue: "gold", icon: "citron", title: "Citron jaune", tags: ["Ingrédient", "En grammes", "2 recettes"] }),
  isec("Prix de l'offre retenue", "",
    X("Figure", { value: "3,20 €", unit: "/ kg" }),
    T("p", { className: "pa-isec-text" }, "Primeur exemple, la cagette de 5 kg, depuis le 17 nov. 2026")),
  isec("Offres", "2",
    X("List", {}, X("ListRow", { hue: "slate", icon: "truck", title: "Primeur exemple", subtitle: "Cagette de 5 kg à 16,00 €" }, X("Rate", { tone: "good" }, "Retenue")),
      X("ListRow", { hue: "slate", icon: "truck", title: "Primeur exemple", subtitle: "Filet de citrons verts de 1 kg à 6,20 €", selected: true }, X("IconButton", { icon: "ellipsis", label: "Plus" }))),
    X("Actions", { align: "start" }, B("Ajouter une offre", { size: "small", icon: "plus" }), B("Comparer les offres", { size: "small", icon: "scale" }))),
  isec("Sert dans", "2 recettes", X("Lines", {}, ["Crème citron", "Tartelette citron meringuée"].map((n) => X("Line", { label: n }, X("Icon", { name: "chevron-right", size: 14 }))))),
];
const offerMenu = X("ContextMenu", { x: 996, y: 518, items: [{ label: "Retenir cette offre" }, { label: "Modifier l'offre…" }, "-", { label: "Déplacer vers un autre article…", highlighted: true }, "-", { label: "Supprimer l'offre…" }] });
const moveSheet = X("Sheet", { x: 436, width: 560, hue: "slate", icon: "truck", title: "Déplacer l'offre de Primeur exemple", text: "Filet de 1 kg à 6,20 €. Elle part avec son prix vers l'article que tu choisis." },
  X("SheetPart", {}, X("FieldGrid", {}, field("Vers l'article", X("PopUpButton", { fill: true, icon: "citron", value: "Citron vert" }), "Un article qui se dose en grammes, comme son filet de 1 kg."))),
  X("SheetPart", { divided: true, label: "Ce qui change" }, X("Lines", {},
    X("Line", { label: "Citron vert", detail: "sans offre jusqu'ici", value: "la retient, 6,20 € / kg" }),
    X("Line", { label: "Citron jaune", detail: "garde son offre retenue", value: "3,20 € / kg" }),
    X("Line", { label: "Tartelette citron meringuée", detail: "son zeste de citron vert", value: "a maintenant un coût" }))),
  X("Actions", {}, B("Annuler"), B("Déplacer", { variant: "primary" })));

// merging "Beurre doux" into "Beurre doux 82 %", from the menu of the article
const photoButter = [
  X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux", tags: ["Ingrédient", "En grammes", "1 recette"] }),
  isec("Prix de l'offre retenue", "", X("Callout", { tone: "warn", compact: true }, T("p", {}, "Aucune offre, donc aucun prix. Sablé breton a un coût incomplet."))),
  isec("Sert dans", "1 recette", X("Lines", {}, X("Line", { label: "Sablé breton" }, X("Icon", { name: "chevron-right", size: 14 })))),
];
const mergeSheet = X("Sheet", { x: 436, width: 600, hue: "gold", icon: "beurre", title: "Fusionner Beurre doux", text: "Beurre doux disparaît : ses recettes et ses offres passent à l'article que tu gardes." },
  X("SheetPart", {}, X("FieldGrid", {}, field("Garder", X("PopUpButton", { fill: true, icon: "beurre", value: "Beurre doux 82 %" }), "Du même type, Ingrédient. Ses offres et ses prix restent les siens."))),
  X("SheetPart", { divided: true, label: "Ce que la fusion change" }, X("Lines", {},
    X("Line", { label: "Sablé breton", detail: "Beurre doux devient Beurre doux 82 %", value: "0,38 € / pièce" }),
    X("Line", { label: "Offres reprises", value: "aucune" }),
    X("Line", { label: "Offre retenue", detail: "celle de Beurre doux 82 %", value: "Laiterie exemple" }))),
  X("SheetPart", {}, X("Text", { tone: "muted", size: "small" }, "Une recette qui contient les deux garde ses deux lignes. La fusion s'annule depuis Activité.")),
  X("Actions", {}, B("Annuler"), B("Fusionner", { variant: "primary" })));
const articleMenu = X("ContextMenu", { x: 470, y: 282, items: [{ label: "Renommer…" }, { label: "Changer l'icône…" }, "-", { label: "Fusionner avec un autre article…", highlighted: true }, "-", { label: "Supprimer l'article…", shortcut: "⌘⌫" }] });

// ---------- Activité: a merge asked by the assistant ----------
const mergeRow = (on) => {
  const row = X("RequestRow", { hue: "blue", icon: "bot", actor: "Assistant exemple", verb: "propose de fusionner", object: "Beurre doux", detail: "dans Beurre doux 82 %, 1 recette repointée. Demandé à 16:20." },
    B("Refuser", { size: "small" }), B("Valider", { size: "small", variant: "primary" }));
  return on ? T("div", { style: { background: "var(--selected)" } }, row) : row;
};
const scrMergeRequest = () => scr({ nav: "act", pill: 1, toolbar: actTb("1 demande à valider"),
  content: [sec("À valider", "1", X("List", { accent: true }, mergeRow(true))), today()],
  inspector: [
    X("InspectorHeader", { hue: "gold", icon: "beurre", title: "Beurre doux", subtitle: "Fusion demandée par Assistant exemple à 16:20" }),
    isec("Ce que la fusion change", "", X("Lines", {},
      X("Line", { label: "Devient", value: "Beurre doux 82 %" }),
      X("Line", { label: "Recettes repointées", detail: "Sablé breton", value: "1" }),
      X("Line", { label: "Offres reprises", value: "aucune" }),
      X("Line", { label: "Offre retenue", detail: "celle de Beurre doux 82 %", value: "Laiterie exemple" }))),
    isec("Coût", "", X("Lines", {}, X("Line", { label: "Sablé breton", detail: "par pièce", before: "au moins 0,31 €", value: "0,38 €" }))),
    isec("", "", X("Text", { tone: "muted", size: "small" }, "Validée, la fusion s'annule ici."),
      decide(B("Refuser"), B("Fusionner", { variant: "primary" }))),
  ] });

// ---------- Canaux and Appareils: deleting from the "…" menu ----------
const chanTb = (sel) => X("Toolbar", { title: "Canaux", subtitle: "4 canaux de vente" }, X("Segmented", { items: ["Salon de thé", "Commande", "Marché", "Événement"], selected: sel, label: "Canal" }), X("ToolbarSeparator"), B("Nouveau canal", { icon: "plus" }), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" }));
const chanSettings = (name, vat, flat, target) => sec(`Réglages du canal ${name}`, "", X("Panel", {},
  X("FieldGrid", { columns: "1.3fr 1fr 1fr 1fr" }, field("Nom", tf(name)), field("TVA par défaut", tf(vat, { numeric: true })), field("Forfait par pièce", tf(flat, { numeric: true })), field("Objectif de taux de marque", tf(target, { numeric: true })))));
const chanMenu = X("ContextMenu", { x: 1010, y: 46, items: [{ label: "Renommer le canal…" }, "-", { label: "Supprimer le canal…", shortcut: "⌘⌫", highlighted: true }] });
const emptyChannel = [chanSettings("Événement", "10 %", "", "30 %"),
  sec("Produits vendus sur ce canal", "aucun", X("EmptyState", { marks: [{ hue: "rose", icon: "party-popper" }], title: "Rien n'est vendu ici", text: "Vends une recette ou un article revendu tel quel sur ce canal pour voir sa marge." }))];
const scrChannelMenu = () => scr({ nav: "ren", item: "chan", toolbar: chanTb(3), content: emptyChannel, over: chanMenu });
const scrChannelDeleted = () => scr({ nav: "ren", item: "chan", toolbar: X("Toolbar", { title: "Canaux", subtitle: "3 canaux de vente" }, X("Segmented", { items: ["Salon de thé", "Commande", "Marché"], selected: 2, label: "Canal" }), X("ToolbarSeparator"), B("Nouveau canal", { icon: "plus" }), X("IconButton", { icon: "ellipsis", label: "Plus", variant: "default" })),
  content: [chanSettings("Marché", "5,5 %", "0,15 €", "35 %")],
  over: X("UndoBanner", { icon: "trash-2", action: "Annuler", shortcut: "⌘Z" }, "Canal Événement supprimé") });
const chanRefused = X("Sheet", { x: 526, width: 460, hue: "signal", icon: "triangle-alert", title: "Marché ne peut pas être supprimé", text: "Ces 5 produits y sont vendus. Retire-les du canal d'abord." },
  X("SheetPart", {}, X("Lines", {}, ["Tartelette citron meringuée", "Flan vanille", "Cookie chocolat noisette", "Financier noisette", "Limonade 33 cl"].map((n) => X("Line", { label: n, tight: true }, X("Icon", { name: "chevron-right", size: 14 }))))),
  X("Actions", {}, B("OK", { variant: "primary" })));
const scrChannelRefused = () => scr({ nav: "ren", item: "chan", toolbar: chanTb(2), content: [chanSettings("Marché", "5,5 %", "0,15 €", "35 %")], over: chanRefused });

const APPS = [["flame", "Four ventilé", "Sert dans 8 recettes", "6 kW", 60], ["cooking-pot", "Plaque à induction", "Sert dans 5 recettes", "3,5 kW", 100], ["blend", "Batteur mélangeur", "Sert dans 6 recettes", "0,8 kW", 100], ["snowflake", "Cellule de refroidissement", "Ne sert dans aucune recette", "1,2 kW", 100]];
const appMenu = X("ContextMenu", { x: 975, y: 338, items: [{ label: "Modifier l'appareil…" }, "-", { label: "Supprimer l'appareil…", shortcut: "⌘⌫", highlighted: true }] });
const scrApplianceMenu = () => scr({ nav: "ren", item: "app",
  toolbar: X("Toolbar", { title: "Appareils", subtitle: "4 appareils dont l'énergie se compte à l'étape" }, B("Nouvel appareil", { icon: "plus" })),
  content: [sec("Appareils", "la puissance de la plaque signalétique", X("List", {},
    APPS.map((a, i) => X("ListRow", { hue: "signal", icon: a[0], title: a[1], subtitle: a[2], ...(i === 3 ? { selected: true } : {}) },
      X("Rate", {}, a[3]),
      T("div", { style: { width: 112 } }, X("MarginBar", { value: a[4], max: 100, tone: "signal", label: `Utilisation ${a[4]} %` })),
      T("span", { className: "pa-num pa-muted", style: { width: 40, textAlign: "right" } }, `${a[4]} %`),
      X("IconButton", { icon: "ellipsis", label: "Plus" })))))],
  over: appMenu });

export const IN_PROGRESS = [{
  id: "m3",
  title: "M3, les écrans à valider",
  intro: "Les écrans de la M3 qu'aucune maquette ne dessinait, décidés le 7 déc. : déplacer une offre et fusionner deux articles (CPT-15.13), « Comparer les offres » dans l'inspecteur d'un article (CPT-15.1), la demande de fusion de l'assistant (CPT-16.21), supprimer un canal ou un appareil depuis son menu « … » (CPT-16.20). Une fois validés, ils rejoignent les écrans de la M3.",
  rows: [
    ["Article-comparer-bouton", "Article, « Comparer les offres »", () => articles("Beurre doux 82 %", butter),
      "Sous les offres d'un article qui en a au moins deux, « Comparer les offres » ouvre la comparaison (Article-comparer-offres). Un article d'une seule offre n'a pas le bouton."],
    ["Article-offre-menu", "Une offre, son menu « … »", () => articles("Citron jaune", lemon, offerMenu),
      "Chaque offre autre que la retenue a son menu « … » : la retenir, la modifier, la déplacer, la supprimer. Ici, un filet de citrons verts ajouté par erreur à Citron jaune.\n\nL'offre retenue d'un article qui en a d'autres ne se déplace pas : on en retient une autre d'abord."],
    ["Article-deplacer-offre", "Déplacer une offre vers un autre article", () => articles("Citron jaune", lemon, moveSheet),
      "La feuille dit ce qui part (l'offre et ses prix) et ce qui change avant d'écrire. Le choix de l'article est la liste des articles, avec sa recherche.\n\nRefusé, avec la phrase du cœur, quand l'unité de l'article ne prend pas le conditionnement, ou quand une ligne de recette est épinglée sur cette offre."],
    ["Article-fusionner", "Fusionner deux articles", () => articles("Beurre doux", photoButter, mergeSheet),
      "Depuis le menu « … » de l'article, « Fusionner avec un autre article… ». Ici, Beurre doux, lu sur une photo, est le beurre déjà connu.\n\nL'aperçu vient du cœur avant toute écriture. Refusée pour deux types différents, un article à variantes, ou un article vendu ou servant d'emballage sur un canal. Une recette qui contient les deux garde ses deux lignes."],
    ["Article-menu-fusion", "Le menu de l'article", () => articles("Beurre doux", photoButter, articleMenu),
      "Le menu contextuel de l'article, au clic droit sur sa ligne (la barre d'outils des articles n'a pas de bouton « … »). « Fusionner avec un autre article… » ouvre la feuille."],
    ["Activite-demande-fusion", "Demande de fusion de l'assistant", scrMergeRequest,
      "Une fusion demandée par l'assistant attend ici, comme une suppression. L'inspecteur reprend celui de la suppression, avec l'aperçu de la fusion et le coût des recettes repointées.\n\nValidée, elle est écrite au nom de ce poste et s'annule depuis Activité."],
    ["Canal-menu-supprimer", "Supprimer un canal", scrChannelMenu,
      "Le menu « … » de la barre d'outils porte « Supprimer le canal… » pour le canal affiché. Un canal où rien n'est vendu se supprime sans feuille, derrière son bandeau."],
    ["Canal-supprime", "Canal supprimé, son bandeau", scrChannelDeleted,
      "Comme toute suppression : écrite tout de suite, « Annuler » la remet depuis le journal."],
    ["Canal-suppression-refusee", "Un canal qui vend encore", scrChannelRefused,
      "Un canal où des produits sont vendus ne se supprime pas : la feuille les nomme, chacun ouvre son produit."],
    ["Appareil-menu-supprimer", "Supprimer un appareil", scrApplianceMenu,
      "Le menu « … » de chaque appareil. Un appareil qu'aucune étape n'utilise se supprime derrière son bandeau ; sinon la feuille nomme les étapes, comme pour un canal."],
  ],
}];
