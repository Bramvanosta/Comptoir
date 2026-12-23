// Mockups being redrawn with Bram, on the canvas page "En cours" while it holds one: each block is a set of
// screens that will replace those of a milestone once Bram confirms it. Rows: [file, title, build, note].
import { EXAMPLE, forecast } from "./screens-m4.mjs";

export const IN_PROGRESS = [
  {
    id: "projet",
    title: "Le projet, sous « Ta présentation » (CPT-27.16)",
    intro: "Choix 23 de « The choices of the tickets of M4 » (écart G-27.16-2) : la page 2 du dossier, « Le projet », donne l'activité, le lieu, l'ouverture et le statut, qu'aucun écran ne tient. La feuille d'export, onglet « Dossier PDF », les prend en quatre champs courts sous « Ta présentation ». Le reste de la feuille ne change pas.",
    rows: forecast(EXAMPLE).projectFacts,
  },
];
