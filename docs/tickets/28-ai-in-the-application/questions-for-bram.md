# Questions for Bram on the tickets of IA

Written on 2026-12-23 with the tickets of milestone IA (epic 28, and the AI in the forecast of epic 27), and corrected the same day after a review of the tickets and against milestone AL as written (epic 26). Each point below was left open by the decisions and by the mockups validated on 2026-12-04. **Answered by Bram on 2026-12-23: "Oui, tes recos", the recommendation of every question ([`../../decisions.md`](../../decisions.md), "Bram's answers on the tickets of IA").** No label of the questions ends with an ellipsis (decisions.md, "The labels without an ellipsis"). Each question gives two or three options, the recommendation first. The tickets were written on the recommendations, which are now decided.

The facts about Anthropic's API were read on Anthropic's pages on 2026-12-23: Pricing (https://platform.claude.com/docs/en/about-claude/pricing), Structured outputs (https://platform.claude.com/docs/en/build-with-claude/structured-outputs), Effort (https://platform.claude.com/docs/en/build-with-claude/effort), Vision (https://platform.claude.com/docs/en/build-with-claude/vision) and SDKs, CLI, and libraries (https://platform.claude.com/docs/en/api/client-sdks); those about the crates on docs.rs the same day.

## The frame

**Q1. Where the AI tickets of the forecast live.** CPT-27.18, titled in epic 27, holds four uses, too many for one ticket, and the rule of `../README.md` gives a ticket the milestone of its epic, epic 27 being M4.
- **A (recommended, chosen by Bram on 2026-12-23).** The four uses are written in this epic as CPT-28.22 to CPT-28.30, milestone IA; the titled CPT-27.18 is replaced by a note of the README of epic 27 that names them, as no file of it existed. The seven tickets of epic 27 that name CPT-27.18 in their out of scope stay as they were, the note of the README saying where it went.
- B. They stay in epic 27 as CPT-27.18 and CPT-27.36 to CPT-27.43, their front matter saying `milestone: IA`, an exception to the rule stated in the README of epic 27.

**Q2. The model of each use.** Decision B: "its larger model for photos and PDFs, its small one for short texts". The analysis of 2026-12-03 priced the panel "Demander" on the middle model (Sonnet), which B does not name. On Anthropic's page Pricing, read on 2026-12-23: Claude Haiku 5.5 (`claude-haiku-5-5`) at $0.10 per million tokens in and $0.50 out for a prompt up to 100 000 tokens; a request whose prompt is over it, its cache reads and writes counted, pays $0.50 and $2.50 on the whole request, not on what is over. Claude Sonnet 5.5 and Sonnet 5.6 at $2 and $10; Claude Opus 5.5, the model of the photo since IA1, and Opus 5.6 at $4 and $20. Structured outputs take them all. On the page Effort, Haiku 5.5 thinks by default at `medium`; the tickets ask `low`, advised for short and simple requests, and the live runs measure it (CPT-28.12).
- **A (recommended, chosen by Bram on 2026-12-23).** The small model for every text (steps, rewriting, review, a recipe from a text, the palette, "Demander", allergens proposed, the presentation, the review of the forecast), the larger one for the label (a photo) and the workbook (a long document), as B reads. Each model is one constant of one adapter: Bram's live runs measure the answers, and a use that answers badly moves up by a ticket.
- B. As A, but "Demander" and the review of the forecast on the middle model, as the analysis priced them (which one, Q26).
- C. The larger model everywhere.

**Q3. Anthropic's Rust SDK.** No longer a question: Claude's call, written in decisions.md, "Anthropic's Rust SDK in beta". `claude-api` stays on `reqwest` and the SDK, listed as "Rust (beta)", is weighed again when it leaves beta.

**Q4. The cost said on the sheets.** The mockups of IA write a cost on their sheets ("Environ 5 centimes", "Environ 2 centimes", "Moins d'un centime", "une fraction de centime" in the notes). At the acceptance of 0.3.0-rc.2 the cost left the screen of an invoice for Réglages ("The note of the file of an invoice", G-rc3-23).
- **A (recommended, chosen by Bram on 2026-12-23).** No cost on a sheet: each sheet says in one line what leaves the Mac, and the cost stays in Réglages, Assistant, "Dépenses de lecture par IA" (CPT-38), as for an invoice.
- B. The cost estimated before the message in the words of Réglages ("environ 0,02 $").
- C. As the mockups draw it.

**Q5. A use while the AI is off.** IA1 shows "Depuis une photo" only while the reading is on; the note of `IA-reglages` says "Sans clé ou sans réseau, les boutons d'IA restent grisés, avec une phrase qui dit pourquoi".
- **A (recommended, chosen by Bram on 2026-12-23).** A use is not shown while the AI is off (no key), as IA1 built it; while it is on and the cap is reached (Q6), its control is greyed with the core's sentence of why; without the network, the press fails with the core's sentence and "Réessayer", as a reading does today, since the core cannot know the network is gone before it asks.
- B. Every use always shown, greyed with its sentence while the AI is off.

**Q6. The month's cap.** "Where the AI settings live" puts "the month's count and its cap" in Réglages, and `IA-reglages` draws "Plafond du mois" "10,00 $"; no decision says what the cap does. IA1 built the count alone, which CPT-38 made "Dépenses de lecture par IA", month by month; the month is the station's (`StationTime`).
- **A (recommended, chosen by Bram on 2026-12-23).** No cap until one is typed. Once the spending of the station's month, as "Dépenses de lecture par IA" counts it, reaches the cap, every use is refused before anything is sent (`cap_reached`), its control greyed with "Le plafond du mois est atteint (10,00 $). Change-le dans les Réglages." (example); a reading of an invoice waiting for the network waits as for the network.
- B. As A, with 10,00 $ typed by default.
- C. The cap warns without refusing: a sheet says it is reached and lets the person go on.

**Q7. The sources in the journal and their words.** The journal's source is a closed list of two words, `photo` ("Depuis une photo.") and `invoice` ("Depuis une facture.", the invoice's number not carried), kept in one column of the entry; `IA-activite` draws "Depuis la facture EX-2041.", which the entry does not say. Carrying a file's name needs a new column of the journal, with its migration and its export (CPT-28.10).
- **A (recommended, chosen by Bram on 2026-12-23).** One source per use, said before the detail of the entry: `text` "Depuis un texte." (a recipe or steps from a text), `document` "Depuis un PDF." (a recipe from a PDF, Q10), `rewriting` "Réécrit par l'IA.", `review` "Depuis la relecture.", `palette` "Depuis une phrase de la palette.", `ask` "Depuis Demander.", `allergens_proposed` "Depuis les allergènes proposés.", `label` "Depuis une étiquette.", `workbook` "Depuis le classeur previsionnel-exemple.xlsx." (example), `presentation` "Proposé par l'IA."; the journal gains a detail beside the source for the workbook's file alone, the invoice and the photo staying as built.
- B. As A, without the file's name: `workbook` "Depuis un classeur.", the journal unchanged but for its words.
- C. One source for every use, `ai`, "Proposé par l'IA.", the photo and the invoice kept as they are.

## The uses on a recipe

**Q8. Where "Mettre en étapes" and "Réécrire les étapes" are offered.** The mockups draw their sheets, not where they open; the analysis says "under the steps".
- **A (recommended, chosen by Bram on 2026-12-23).** In editing, two items of the menu "…" of the recipe and of the menu Recette of the menu bar, after "Relire" (CPT-28.14).
- B. A button under the list of the steps, beside "Ajouter une étape".
- C. Both.

**Q9. A value the text does not hold, proposed by "Relire".** `IA-relire` draws "Ajouter Travail 5 min" for a step without a working time, and "Passer à 90 %" for a loss; neither is written in the recipe, while CPT-28.1 never invents a time ("L'IA n'invente pas de durée").
- **A (recommended, chosen by Bram on 2026-12-23).** As drawn: the value is on the button, never applied without a press; "Tout appliquer" applies every point, the person having read them.
- B. A point whose value no words of the recipe hold says "Ajouter un temps" or "Ajouter une perte" and opens the field empty; "Tout appliquer" leaves it.

**Q10. A recipe from a PDF.** `IA-nouvelle-recette-menu` draws "Depuis une photo ou un PDF" with ⇧⌘N; since UI, ⇧⌘N is "Nouvel article" and the recipe from a photo takes ⌥⌘N, in the list's menu and in the menu Fichier (decisions.md, "The menus and the right click"), and no label ends with an ellipsis (CPT-5). IA1 left the PDF out, and M5 gave `claude-api` the message about a PDF.
- **A (recommended, chosen by Bram on 2026-12-23).** A PDF of one recipe, of at most four pages, is read as a photo is, sent as a document, in CPT-28.4; the menu of the list says "Depuis une photo ou un PDF" ⌥⌘N, and the menu Fichier "Nouvelle recette depuis une photo ou un PDF" ⌥⌘N.
- B. As A, the menu Fichier keeping "Nouvelle recette depuis une photo", the PDF offered in the list's menu alone.
- C. No PDF: the menus keep "Depuis une photo", as built.

## The palette

**Q11. When a sentence leaves the Mac.** Decision D: "nothing is sent without a gesture of the person". `IA-palette-action` draws the line "Ce que j'ai compris" already there as the sentence is typed. The palette needs a sign that what is typed is a sentence and not a name searched: the tickets take three words or more, a name of the station rarely holding more.
- **A (recommended, chosen by Bram on 2026-12-23).** While the person types, the palette's search runs offline as today, and once three words or more are typed a first line "Comprendre" followed by the sentence typed between « » waits; ⏎ on it sends the sentence, then the line becomes what the core understood, which a second ⏎ does.
- B. The sentence is sent after a pause of typing of a second, once it holds three words or more: typing in the palette is the gesture.
- C. ⇧⏎ sends the sentence, ⏎ keeps opening the search's first result.

**Q12. The writes the palette understands.** The mockup draws a new price; the analysis adds nothing more.
- **A (recommended, chosen by Bram on 2026-12-23).** Three writes a person does most by hand: a new price of an offer from a day ("le beurre passe à 9,60 chez laiterie exemple"), the selling price of a product on a channel, and the quantity of a component of a recipe. Any other sentence says "Je ne sais pas encore faire ça depuis la palette." (example).
- B. Every write of the local MCP server's tools.
- C. The new price alone.

**Q13. The questions the palette answers.** The mockup draws the recipes under a margin rate on a channel.
- **A (recommended, chosen by Bram on 2026-12-23).** A filter of the recipes the core runs, on four fields: a channel and a margin rate under or over a value, a category, an incomplete cost, an article used. Any other question says "Je ne sais pas encore répondre à ça." (example).
- B. Any list the core can read, the articles and the suppliers included.

## The panel "Demander"

**Q14. One question or a conversation.** `IA-demander-cout` draws suggestions under the answer ("Qu'est-ce qui me coûte cher ?", "Et au marché ?").
- **A (recommended, chosen by Bram on 2026-12-23).** Each question is one message, with the recipe; a suggestion is a question the model proposes, sent as a new one; the panel keeps the last answer alone.
- B. The panel keeps its exchange while the recipe is open and sends it with each question.

**Q15. A figure the core did not send.** The answers of "Demander" ("1 h 12 par fournée fait 2,90 € des 3,74 €") and the presentation of the dossier ("59 678 € la première année") hold figures, which the model must not compute.
- **A (recommended, chosen by Bram on 2026-12-23).** The core finds every number of the text the model answered, in figures or in words ("deux", "une demi-heure", read as their figure), and keeps the answer only if each is one of the figures it sent, written as the core writes it; otherwise the use fails with "La réponse citait un chiffre que Comptoir n'a pas. Repose la question." (example), the message kept as a reading by AI.
- B. The text is shown, each number not sent struck through.
- C. The model writes no number: its text holds marks that the core fills with its own figures.

## The articles

**Q16. Allergens proposed by the AI, on paper.** `IA-allergenes` writes the allergens proposed once "Enregistrer" is pressed; AL prints them on the poster and the labels of a recipe (CPT-26.10 to CPT-26.12), where a reader takes them as checked. An allergen a model guessed from a name, never read on a label, would reach paper as a fact.
- **A (recommended, chosen by Bram on 2026-12-23).** An article written from a proposal holds the mark "Proposé par l'IA" beside its allergens, in Articles and its inspector, until a person saves its allergens from "Modifier"; printing a recipe one of whose articles holds it warns and names them, and lets the person print (CPT-28.8, CPT-28.19).
- B. As A, but printing is refused until no article of the recipe holds the mark.
- C. No mark: once saved, the allergens proposed are the article's as any.

**Q17. What "à vérifier" keeps.** `IA-allergenes` draws "à vérifier" beside the allergens of the chocolate, where the product varies with the brand.
- **A (recommended, chosen by Bram on 2026-12-23).** "Enregistrer" writes them, and "à vérifier" stays beside the mark of Q16 until the allergens are saved from "Modifier" (CPT-26.4).
- B. An article "à vérifier" is left out of "Enregistrer": its allergens stay to type.

**Q18. What a label leaves on the article.** `IA-etiquette` reads "Composition", "Marque" and "Poids net", and its note says "l'étiquette reste la source citée dans « D'après »". AL, as written, keeps on an article its name on the label (`label_name`, the composition with its words to emphasise), its allergens, its traces and its values, and the source of its values with the day and the preferred offer's supplier and pack, "Étiquette du fournisseur", said by "D'après" (decisions.md, "The choices of the tickets of AL", choice 6); it keeps no brand, no net weight and no photo.
- **A (recommended, chosen by Bram on 2026-12-23).** A label fills AL's fields and nothing more: the composition becomes the name on the label, "D'après" says "Étiquette du fournisseur" with the supplier, the pack and the day, and the brand, the net weight and the photo are not kept, the offer saying where the product comes from.
- B. As A, and the photo of the label kept as the file of an invoice is (a BLOB of a table of its own, carried by the export), opened from "D'après".
- C. As B, and the article gains a brand and a net weight.

## The forecast

**Q19. The files of a workbook.** `Previsionnel-ia-import` says "un classeur Excel ou Numbers".
- **A (recommended, chosen by Bram on 2026-12-23).** An Excel workbook (`.xlsx`), an OpenDocument one (`.ods`) and a CSV are read by the core; a Numbers file (`.numbers`), whose format is not published, is refused with "Exporte-le d'abord en Excel depuis Numbers (Fichier, Exporter vers, Excel)." (example).
- B. Numbers read too, through a package of the community, after checking it.

**Q20. The source of a value read from a workbook.** The note says "Chaque valeur garde sa cellule comme source"; the glossary's sources are measured, contract, quote, survey, estimated and to estimate. A new source touches the forecast's tables and their migration, the export, the menus of the sources, the page of the sources of the dossier, the Excel workbook and the assistant's server (CPT-28.29).
- **A (recommended, chosen by Bram on 2026-12-23).** A seventh source, "Classeur", whose detail names the sheet and the cell ("Classeur, Hypothèses B5", example); the person changes it to another source as any (where it shows, Q24).
- B. The source "Estimé", the cell written in the note.

**Q21. A rise of the years without a note.** `Previsionnel-ia-relire` draws "Ventes +8 % en 2028" "Sans note : le lecteur du dossier demandera pourquoi" "Ajouter une note"; the change of the second and the third year holds no note in the forecast (CPT-27.1).
- **A (recommended, chosen by Bram on 2026-12-23).** The review keeps the three other kinds of remark; this one waits for a note on the change of the years, a ticket of its own if Bram wants it.
- B. CPT-28.23 gives the change of each year a note, beside its percentage, shown on "Sur 3 ans" and in the dossier, and the remark.

**Q22. A point of a workbook the forecast cannot hold as written.** The mockup's × on each point keeps "la valeur du classeur"; a loan's payment and a total are computed by the core and cannot be typed.
- **A (recommended, chosen by Bram on 2026-12-23).** The × on such a point keeps the workbook's figure in the note of its item ("190 € dans le classeur", example), the core's figure counted.
- B. Such a point has no ×: its gesture is the only way.

## Across the uses

**Q23. ⌘Z after a use.** The mockups write "⌘Z pour l'annuler" under the palette and "⌘Z remet l'ancien" for the steps rewritten; ⌘Z is today the native "Annuler" of the menu Édition, which undoes typing in a field, and a write is undone by the "Annuler" of its banner or from Activité.
- **A (recommended, chosen by Bram on 2026-12-23).** While the banner of a write made by the palette or a sheet of IA shows and no field has the focus, ⌘Z undoes that write as the banner's "Annuler" does; otherwise ⌘Z stays the native one.
- B. The banner's "Annuler" alone; the mockups' "⌘Z" becomes "Annuler dans le bandeau".

**Q24. Where the source "Classeur" shows.** Only if Q20 is A. The menus of the sources on Ventes, Charges and Financement offer the six sources.
- **A (recommended, chosen by Bram on 2026-12-23).** Wherever a source is said (the inspector, the page of the sources of the dossier, the Excel workbook, the assistant's server), never offered by a menu: a value changed by hand takes the source chosen and loses its cell (CPT-28.29).
- B. Offered by the menus too, its cell typed by hand.

**Q25. The sheets of a workbook sent.** A workbook of a forecast may hold sheets that are not the forecast (pay by person, a bank's statement); reading it sends every cell of every sheet.
- **A (recommended, chosen by Bram on 2026-12-23).** Before the reading, the sheet lists the workbook's sheets with their count of cells, each chosen, all by default; only the sheets chosen leave the Mac (CPT-28.28, CPT-28.30).
- B. Every sheet sent, the sheet saying so in its line of what leaves.

**Q26. Which larger and middle model.** Opus 5.5 and Opus 5.6 cost the same ($4 and $20), as Sonnet 5.5 and Sonnet 5.6 ($2 and $10); both Opus take a photo up to 2 576 pixels on its longer side (page Vision). IA1 measured its trial on Opus 5.5.
- **A (recommended, chosen by Bram on 2026-12-23).** Opus 5.5 for the label and the workbook, the model IA1 measured, so that every photo reads on one model; the live runs of CPT-28.9 and CPT-28.30 compare it with Opus 5.6, and a change is a ticket. If Q2 is B, Sonnet 5.6 for the middle model.
- B. Opus 5.6 for the new uses, the photo of IA1 staying on Opus 5.5.
- C. Opus 5.6 for every photo, IA1's included.

## Missing mockups

**Drawn on 2026-12-23 after Bram's answers, waiting for his validation.** Each state below is drawn in [`../../design/prune-a/build/screens-ia-missing.mjs`](../../design/prune-a/build/screens-ia-missing.mjs), shown with its note on the canvas page "En cours" through `in-progress.mjs`, and captured into `assets/28.N/` beside the ticket that uses it, which links it. Until Bram validates them, nothing new is drawn by the tickets without saying so: each ticket names its gap in `gaps.md` and builds the state with the components and the words of its neighbours.

1. Where "Mettre en étapes" and "Réécrire les étapes" open (Q8), and the sheet "Mettre en étapes" before its reading, with the field where the text is typed or pasted (CPT-28.14). Drawn: `IA-recette-menu-plus`, `IA-etapes-texte`.
2. The sheet "Nouvelle recette depuis un texte" before its reading, the text field empty (CPT-28.16). Drawn: `IA-recette-texte-champ`.
3. "Relire" in the menu "…" of a recipe, and a review with no point (CPT-28.15). Drawn: `IA-recette-menu-plus`, `IA-relire-rien`.
4. A use under way and a use failed (a key refused, no network, the cap reached, an answer refused) on each sheet, the palette and the panel; IA1 had them for the photo, IA has none (CPT-28.14 to CPT-28.20, CPT-28.22, CPT-28.24, CPT-28.28). Drawn: `IA-etapes-lecture`, `IA-etapes-echec`, `IA-recette-texte-lecture`, `IA-relire-echec`, `IA-palette-lecture`, `IA-palette-echec`, `IA-demander-lecture`, `IA-demander-echec`, `IA-allergenes-lecture`, `IA-allergenes-echec`, `IA-etiquette-lecture`, `IA-etiquette-echec`, `IA-presentation-lecture`, `IA-presentation-echec`, `IA-relire-previsionnel-echec`, `IA-classeur-lecture`, `IA-classeur-numbers`.
5. The palette before its sentence is understood (Q11) and a sentence not understood (CPT-28.17). Drawn: `IA-palette-comprendre`, `IA-palette-pas-compris`.
6. The panel "Demander" before a question, and whether it shows on "Fiche technique" as on "Édition" (CPT-28.18). Drawn: `IA-demander-fiche`.
7. Where "Allergènes proposés" opens in Articles, and the sheet with no article to propose (CPT-28.19). Drawn: `IA-allergenes-menu`, `IA-allergenes-menu-rien`.
8. The mark "Proposé par l'IA" in the table of Articles and its inspector, and the warning before printing a recipe that holds it (Q16, CPT-28.8, CPT-28.19). Drawn: `IA-articles-propose`, `IA-imprimer-propose`.
9. Where "Lire l'étiquette" opens on an article, the photo chosen or dropped, and the sheet with AL's fields ("Nom sur l'étiquette", no brand nor net weight, Q18) (CPT-28.20). Drawn: `IA-etiquette-menu`, `IA-etiquette-photo`, `IA-etiquette-champs`.
10. The cap reached, in Réglages and on a control (CPT-28.13). Drawn: `IA-plafond-reglages`, `IA-plafond-controles`.
11. The detail of an entry of Activité for the sources other than a photo and an invoice (CPT-28.10). Drawn: `IA-activite-sources`.
12. The workbook chosen or dropped on the empty forecast, and its sheets chosen before its reading (Q25, CPT-28.28), and a review of the forecast with no remark (CPT-28.24). Drawn: `IA-classeur-depose`, `IA-classeur-feuilles`, `IA-relire-previsionnel-rien`.
13. The source "Classeur" in the inspector of a value of the forecast (Q24, CPT-28.29). Drawn: `IA-source-classeur`.
