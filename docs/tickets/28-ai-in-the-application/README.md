# 28 AI in the application

The uses of AI inside Comptoir after the recipe from a photo (epic 24): steps from a text, steps rewritten, a recipe reviewed, a recipe from a text, the palette that reads a sentence, the panel "Demander", allergens proposed and a product's label read ([`../../product/analyses/2026-12-03-ai-in-app.md`](../../product/analyses/2026-12-03-ai-in-app.md); [`../../decisions.md`](../../decisions.md), "AI in the application, choices B to F", "What leaves the Mac when a recipe's cost is asked about", "Where the AI settings live").

Milestone: IA, AI in the application.

## Notes

The screens are mocked up on the Prune A canvas, page "IA", built from the `AI_SCREENS` of [`../../design/prune-a/build/screens.mjs`](../../design/prune-a/build/screens.mjs); Bram validated them on 2026-12-04 (choice F); the tickets are written in full when IA approaches (Q-603). Epic 24 brings what every use stands on: the port of the AI in the core and its adapter for Anthropic's API, the tab Assistant of the Réglages with the key in the Keychain, the month's count and its cap, and the source of an entry of the journal. Every use here is off until the AI is turned on, sends nothing without a gesture of the person, says what leaves the Mac and what it costs, and writes only through the commands a person uses by hand, journaled under "Ce poste" with its source (choice E). The model computes no figure: every cost, margin and rate shown is the core's.

The tickets, only titled until IA approaches:

- **CPT-28.1 Steps from a text.** A text typed fast or dictated becomes steps with their times; a time not said stays to add, never invented, and an appliance not known stays to link. Mockup `IA-etapes`.
- **CPT-28.2 Steps rewritten.** The steps typed fast, rewritten as sentences of a technical sheet, the old text struck through below; times, appliances and rests unchanged, and ⌘Z brings the old text back. Mockup `IA-reecrire`.
- **CPT-28.3 A recipe reviewed.** "Relire" in the menu of a recipe: points, not rewrites (a step or a rest without a time, a loss that seems forgotten, a spelling mistake), each with its fix by the usual command, or ignored. It judges neither the cost nor the margin. Mockup `IA-relire`.
- **CPT-28.4 A recipe from a text.** A recipe pasted from a mail, a note or a site becomes a draft, as from a photo: name, yield, components linked to the articles by the core, the others to create, and steps with their times. Reuses the draft of CPT-24.4 and CPT-24.9. Mockups `IA-recette-texte`, `IA-nouvelle-recette-menu`.
- **CPT-28.5 The palette reads a sentence.** ⌘K, a sentence: the first line says in full what will be done, ⏎ does it through the same command as by hand, ⌘Z undoes it; the usual search stays below and works offline. Mockup `IA-palette-action`.
- **CPT-28.6 The palette answers with a list.** A question becomes a filter that the core runs: the model translates the sentence and never reads the margins. Mockup `IA-palette-question`.
- **CPT-28.7 The panel "Demander".** On a recipe, in place of the cost: a question, a short answer and a proposal, each with its gesture (replace an ingredient or make a variant, retain a cheaper offer, try another yield as a variant). Only that recipe's cost breakdown and the other offers of its articles leave the Mac, and the Réglages say so. Mockups `IA-demander-remplacer`, `IA-demander-cout`.
- **CPT-28.8 Allergens proposed.** From Articles, for the articles with no allergens typed: a proposal among the fourteen of the regulation, never a truth, "À vérifier" where the product varies with the brand; the recipes inherit them through the core. Depends on CPT-26.1. Mockup `IA-allergenes`.
- **CPT-28.9 A product's label read.** "Lire l'étiquette…" on an article: a photo of the label fills, once reviewed, the composition, the allergens and traces, the brand, the net weight and the values per 100 g, the label kept as the source cited. Depends on CPT-26.1 and CPT-26.2. Mockup `IA-etiquette`.
- **CPT-28.10 The source of each use in the journal.** The detail of an entry says where its content came from (a text, a label, the palette, the panel), as CPT-24.5 does for a photo. Mockup `IA-activite`.

The order: the uses on a recipe's text first (CPT-28.1 to CPT-28.4), then the palette (CPT-28.5, CPT-28.6), the panel (CPT-28.7), and the uses on articles once milestone AL is done (CPT-28.8, CPT-28.9); CPT-28.10 goes with the first of them.

Left out of IA: the invoice read into dated prices (milestone M5, mockup `IA-facture`), and the settings and the recipe from a photo (epic 24, milestone IA1).
