# Questions for Bram on the tickets of IA

Written on 2026-12-23 with the tickets of milestone IA (epic 28, and the AI in the forecast of epic 27). Each point below is left open by the decisions and by the mockups validated on 2026-12-04; nothing here is decided. Each question gives two or three options, the recommendation first. The tickets are written on the recommendations: where Bram chooses otherwise, the ticket named is rewritten before it starts.

The facts about Anthropic's API were read on Anthropic's pages on 2026-12-23: the page Pricing (https://platform.claude.com/docs/en/about-claude/pricing), the page Structured outputs (https://platform.claude.com/docs/en/build-with-claude/structured-outputs) and the page SDKs, CLI, and libraries (https://platform.claude.com/docs/en/api/client-sdks).

## The frame

**Q1. Where the AI tickets of the forecast live.** CPT-27.18, titled in epic 27, holds four uses, too many for one ticket, and the rule of `../README.md` gives a ticket the milestone of its epic, epic 27 being M4.
- **A (recommended).** The four uses are written in this epic as CPT-28.22 to CPT-28.28, milestone IA; the titled CPT-27.18 is replaced by a note of the README of epic 27 that names them, as no file of it existed. The seven tickets of epic 27 that name CPT-27.18 in their out of scope stay as they were, the note of the README saying where it went.
- B. They stay in epic 27 as CPT-27.18 and CPT-27.36 to CPT-27.41, their front matter saying `milestone: IA`, an exception to the rule stated in the README of epic 27.

**Q2. The model of each use.** Decision B: "its larger model for photos and PDFs, its small one for short texts". The analysis of 2026-12-03 priced the panel "Demander" on the middle model (Sonnet), which B does not name. On Anthropic's page Pricing, read on 2026-12-23: Claude Haiku 5.5 (`claude-haiku-5-5`) at $0.10 per million tokens in and $0.50 out for a prompt up to 100 000 tokens, $0.50 and $2.50 beyond; Claude Sonnet 5.5 at $2 and $10; Claude Opus 5.5, the model of the photo since IA1, at $4 and $20. Structured outputs take all three.
- **A (recommended).** The small model for every text (steps, rewriting, review, a recipe from a text, the palette, "Demander", allergens proposed, the presentation, the review of the forecast), the larger one for the label (a photo) and the workbook (a long document), as B reads. Each model is one constant of one adapter: Bram's live runs measure the answers, and a use that answers badly moves up by a ticket.
- B. As A, but "Demander" and the review of the forecast on Sonnet 5.5, as the analysis priced them.
- C. The larger model everywhere.

**Q3. Anthropic's Rust SDK.** IA1 wrote its own client, `claude-api`, because Anthropic had no Rust SDK (decisions.md, "IA1, a recipe from a photo"). The page SDKs, CLI, and libraries now lists a Rust SDK, "Rust (beta)".
- **A (recommended).** `claude-api` stays on `reqwest` and gains the message about a text (CPT-28.12); the SDK is weighed again when it leaves beta, in a ticket of its own.
- B. CPT-28.12 moves `claude-api` onto the SDK in beta.

**Q4. The cost said on the sheets.** The mockups of IA write a cost on their sheets ("Environ 5 centimes", "Environ 2 centimes", "Moins d'un centime", "une fraction de centime" in the notes). At the acceptance of 0.3.0-rc.2 the cost left the screen of an invoice for Réglages ("The note of the file of an invoice", G-rc3-23).
- **A (recommended).** No cost on a sheet: each sheet says in one line what leaves the Mac, and the cost stays in Réglages, Assistant, "Ce mois-ci", as for an invoice.
- B. The cost estimated before the message in the words of Réglages ("environ 0,02 $").
- C. As the mockups draw it.

**Q5. A use while the AI is off.** IA1 shows "Depuis une photo" only while the reading is on; the note of `IA-reglages` says "Sans clé ou sans réseau, les boutons d'IA restent grisés, avec une phrase qui dit pourquoi".
- **A (recommended).** A use is not shown while the AI is off (no key), as IA1 built it; while it is on and the cap is reached (Q6), its control is greyed with the core's sentence of why; without the network, the press fails with the core's sentence and "Réessayer", as a reading does today, since the core cannot know the network is gone before it asks.
- B. Every use always shown, greyed with its sentence while the AI is off.

**Q6. The month's cap.** "Where the AI settings live" puts "the month's count and its cap" in Réglages, and `IA-reglages` draws "Plafond du mois" "10,00 $"; no decision says what the cap does, and IA1 built the count alone.
- **A (recommended).** No cap until one is typed. Once the month's spending, as Réglages counts it, reaches the cap, every use is refused before anything is sent (`cap_reached`), its control greyed with "Le plafond du mois est atteint (10,00 $). Change-le dans les Réglages." (example); a reading of an invoice waiting for the network waits as for the network.
- B. As A, with 10,00 $ typed by default.
- C. The cap warns without refusing: a sheet says it is reached and lets the person go on.

**Q7. The sources in the journal and their words.** IA1 and M5 hold `photo` ("Depuis une photo.") and `invoice` ("Depuis la facture EX-2041."); `IA-activite` draws only those two.
- **A (recommended).** One source per use, said before the detail of the entry: `text` "Depuis un texte." (a recipe or steps from a text), `document` "Depuis un PDF." (a recipe from a PDF, Q10), `rewriting` "Réécrit par l'IA.", `review` "Depuis la relecture.", `palette` "Depuis une phrase de la palette.", `ask` "Depuis Demander.", `allergens_proposed` "Depuis les allergènes proposés.", `label` "Depuis l'étiquette etiquette-chocolat.jpg." (example), `workbook` "Depuis le classeur previsionnel-exemple.xlsx." (example), `presentation` "Proposé par l'IA.".
- B. One source for every use, `ai`, "Proposé par l'IA.", the photo and the invoice kept as they are.

## The uses on a recipe

**Q8. Where "Mettre en étapes" and "Réécrire les étapes" are offered.** The mockups draw their sheets, not where they open; the analysis says "under the steps".
- **A (recommended).** In editing, two items of the menu "…" of the recipe and of the menu Recette of the menu bar, after "Relire" (CPT-28.14).
- B. A button under the list of the steps, beside "Ajouter une étape".
- C. Both.

**Q9. A value the text does not hold, proposed by "Relire".** `IA-relire` draws "Ajouter Travail 5 min" for a step without a working time, and "Passer à 90 %" for a loss; neither is written in the recipe, while CPT-28.1 never invents a time ("L'IA n'invente pas de durée").
- **A (recommended).** As drawn: the value is on the button, never applied without a press; "Tout appliquer" applies every point, the person having read them.
- B. A point whose value no words of the recipe hold says "Ajouter un temps" or "Ajouter une perte" and opens the field empty; "Tout appliquer" leaves it.

**Q10. A recipe from a PDF.** `IA-nouvelle-recette-menu` draws "Depuis une photo ou un PDF…" ⇧⌘N; IA1 left the PDF out, and M5 gave `claude-api` the message about a PDF.
- **A (recommended).** A PDF of one recipe is read as a photo is, sent as a document, in CPT-28.4; the menu and the sheet say "photo ou PDF".
- B. The menu keeps "Depuis une photo…", as built.

## The palette

**Q11. When a sentence leaves the Mac.** Decision D: "nothing is sent without a gesture of the person". `IA-palette-action` draws the line "Ce que j'ai compris" already there as the sentence is typed.
- **A (recommended).** While the person types, the palette's search runs offline as today, and a first line "Comprendre « … »" waits; ⏎ on it sends the sentence, then the line becomes what the core understood, which a second ⏎ does.
- B. The sentence is sent after a pause of typing of a second, once it holds three words or more: typing in the palette is the gesture.
- C. ⇧⏎ sends the sentence, ⏎ keeps opening the search's first result.

**Q12. The writes the palette understands.** The mockup draws a new price; the analysis adds nothing more.
- **A (recommended).** Three writes a person does most by hand: a new price of an offer from a day ("le beurre passe à 9,60 chez laiterie exemple"), the selling price of a product on a channel, and the quantity of a component of a recipe. Any other sentence says "Je ne sais pas encore faire ça depuis la palette." (example).
- B. Every write of the local MCP server's tools.
- C. The new price alone.

**Q13. The questions the palette answers.** The mockup draws the recipes under a margin rate on a channel.
- **A (recommended).** A filter of the recipes the core runs, on four fields: a channel and a margin rate under or over a value, a category, an incomplete cost, an article used. Any other question says "Je ne sais pas encore répondre à ça." (example).
- B. Any list the core can read, the articles and the suppliers included.

## The panel "Demander"

**Q14. One question or a conversation.** `IA-demander-cout` draws suggestions under the answer ("Qu'est-ce qui me coûte cher ?", "Et au marché ?").
- **A (recommended).** Each question is one message, with the recipe; a suggestion is a question the model proposes, sent as a new one; the panel keeps the last answer alone.
- B. The panel keeps its exchange while the recipe is open and sends it with each question.

**Q15. A figure the core did not send.** The answers of "Demander" ("1 h 12 par fournée fait 2,90 € des 3,74 €") and the presentation of the dossier ("59 678 € la première année") hold figures, which the model must not compute.
- **A (recommended).** The core finds every number of the text the model answered and keeps the answer only if each is one of the figures it sent, written as the core writes it; otherwise the use fails with "La réponse citait un chiffre que Comptoir n'a pas. Repose la question." (example), the message kept as a reading by AI.
- B. The text is shown, each number not sent struck through.

## The articles

**Q16. What "à vérifier" keeps.** `IA-allergenes` draws "à vérifier" beside the allergens of the chocolate, where the product varies with the brand.
- **A (recommended).** "Enregistrer" writes the allergens proposed, and an article "à vérifier" keeps that mark beside its allergens in Articles until its allergens are saved from "Modifier…" (CPT-26.4); it needs a mark on the article, which CPT-28.8 adds beside what CPT-26.1 holds.
- B. An article "à vérifier" is left out of "Enregistrer": its allergens stay to type.
- C. Its allergens written without the mark.

**Q17. The brand and the net weight of a label.** `IA-etiquette` reads "Marque" and "Poids net"; an article holds neither, and its packs are its offers'.
- **A (recommended).** Both stay with the label kept as the source (Q18), shown under "D'après" in the inspector of the article; the article gains no field.
- B. The article gains a brand and a net weight.
- C. The brand goes into the note of the preferred offer and the net weight is checked against its pack.

**Q18. The label kept.** The note of `IA-etiquette` says "l'étiquette reste la source citée dans « D'après »".
- **A (recommended).** The photo of the label is kept in the database as the file of an invoice is (a BLOB of a table of its own, "The choices of the tickets of M5", 1), carried by the export, and opened from "D'après"; a new label replaces the old.
- B. Only the name of the file and the day it was read are kept.

## The forecast

**Q19. The files of a workbook.** `Previsionnel-ia-import` says "un classeur Excel ou Numbers".
- **A (recommended).** An Excel workbook (`.xlsx`), an OpenDocument one (`.ods`) and a CSV are read by the core; a Numbers file (`.numbers`), whose format is not published, is refused with "Exporte-le d'abord en Excel depuis Numbers (Fichier, Exporter vers, Excel)." (example).
- B. Numbers read too, through a package of the community, after checking it.

**Q20. The source of a value read from a workbook.** The note says "Chaque valeur garde sa cellule comme source"; the glossary's sources are measured, contract, quote, survey, estimated and to estimate.
- **A (recommended).** A seventh source, "Classeur", whose detail names the sheet and the cell ("Classeur, Hypothèses B4", example); the person changes it to another source as any.
- B. The source "Estimé", the cell written in the note.

**Q21. A rise of the years without a note.** `Previsionnel-ia-relire` draws "Ventes +8 % en 2028" "Sans note : le lecteur du dossier demandera pourquoi" "Ajouter une note"; the change of the second and the third year holds no note in the forecast (CPT-27.1).
- **A (recommended).** The review keeps the three other kinds of remark; this one waits for a note on the change of the years, a ticket of its own if Bram wants it.
- B. CPT-28.23 gives the change of each year a note, beside its percentage, shown on "Sur 3 ans" and in the dossier, and the remark.

**Q22. A point of a workbook the forecast cannot hold as written.** The mockup's × on each point keeps "la valeur du classeur"; a loan's payment and a total are computed by the core and cannot be typed.
- **A (recommended).** The × on such a point keeps the workbook's figure in the note of its item ("190 € dans le classeur", example), the core's figure counted.
- B. Such a point has no ×: its gesture is the only way.

## Across the uses

**Q23. ⌘Z after a use.** The mockups write "⌘Z pour l'annuler" under the palette and "⌘Z remet l'ancien" for the steps rewritten; ⌘Z is today the native "Annuler" of the menu Édition, which undoes typing in a field, and a write is undone by the "Annuler" of its banner or from Activité.
- **A (recommended).** While the banner of a write made by the palette or a sheet of IA shows and no field has the focus, ⌘Z undoes that write as the banner's "Annuler" does; otherwise ⌘Z stays the native one.
- B. The banner's "Annuler" alone; the mockups' "⌘Z" becomes "Annuler dans le bandeau".

## Missing mockups

No mockup is drawn for these, and nothing new is drawn by the tickets without saying so: each ticket names its gap in `gaps.md` and builds the state with the components and the words of its neighbours.

1. Where "Mettre en étapes" and "Réécrire les étapes" open (Q8), and the sheet "Mettre en étapes" before its reading, with the field where the text is typed or pasted (CPT-28.14).
2. The sheet "Nouvelle recette depuis un texte" before its reading, the text field empty (CPT-28.16).
3. "Relire" in the menu "…" of a recipe, and a review with no point (CPT-28.15).
4. A use under way and a use failed (a key refused, no network, the cap reached, an answer refused) on each sheet, the palette and the panel; IA1 had them for the photo, IA has none (CPT-28.14 to CPT-28.20, CPT-28.22, CPT-28.24, CPT-28.28).
5. The palette before its sentence is understood (Q11) and a sentence not understood (CPT-28.17).
6. The panel "Demander" before a question, and whether it shows on "Fiche technique" as on "Édition" (CPT-28.18).
7. Where "Allergènes proposés" opens in Articles, and the sheet with no article to propose (CPT-28.19).
8. Where "Lire l'étiquette…" opens on an article, the photo chosen or dropped, and "D'après" in the inspector once a label is kept (CPT-28.20).
9. The cap reached, in Réglages and on a control (CPT-28.13).
10. The detail of an entry of Activité for the sources other than a photo and an invoice (CPT-28.10).
11. The workbook chosen or dropped on the empty forecast before its reading (CPT-28.28), and a review of the forecast with no remark (CPT-28.24).
