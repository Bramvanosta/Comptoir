# Gaps of epic 29 from its mockups

The places where what is built differs from the mockups of M5 (`docs/design/prune-a/build/screens-m5.mjs`, validated by Bram on 2026-12-04), each decided by Bram, with the ticket that builds it.

- **G-29.6-1. The count beside "Factures".** The mockup `M5-factures` counts every invoice beside "Factures" in the sidebar ("11"); the application counts the invoices to read or to review, none showing when there is none. Decided by Bram on 2026-12-18 ([`../../decisions.md`](../../decisions.md), "The choices of the tickets of M5", 12). CPT-29.13, CPT-29.6.
- **G-29.6-2. The cost on the veil.** The mockup `M5-deposer` ends what leaves the Mac with "Environ 2 centimes la facture."; the veil says what leaves and no cost. Decided by Bram on 2026-12-18 ([`../../decisions.md`](../../decisions.md), "The choices of the tickets of M5", 16). CPT-29.6.
- **G-29.6-3. The width of "Chercher une facture".** The mockup `M5-factures` draws the search field 200 points wide; the screen keeps the width of every search field of a toolbar, 220, as Rapport and Fournisseurs do, the controls of the toolbar standing 20 points further left. Claude's call, 2026-12-19 ([`../../decisions.md`](../../decisions.md), "The screens of the invoices and their reading"); the orchestrator can reverse it by giving `SearchField` a width of 200. CPT-29.6.
- **G-29.7-1. The button with a line to link.** The mockups `M5-lecture`, `M5-ligne-inconnue` and `M5-hausse` draw "Enregistrer 2 prix" available while the mascarpone is to link; the button is unavailable while a line is to link, its count the core's ("Enregistrer 1 prix" for EX-2041 read), its help "1 ligne à relier avant d'enregistrer." under the pointer and for assistive technology. Decided by Bram on 2026-12-18 ([`../../decisions.md`](../../decisions.md), "The choices of the tickets of M5", 5). CPT-29.7.
- **G-29.7-2. The cost of the reading. Closed on 2026-12-21 by G-rc3-23: the inspector says no cost.** `M5-lecture` ends "Ce qui est parti" with "2 centimes"; the inspector says the core's "environ 0,02 $", in the words of Réglages. Decided by Bram on 2026-12-18 ([`../../decisions.md`](../../decisions.md), "The choices of the tickets of M5", 16). CPT-29.14, CPT-29.7.
- **G-29.7-3. The size of the pack of a line to create.** `M5-ligne-inconnue` gives "Ou le créer" a name, a type and what it is dosed in, then "Première offre" "Laiterie exemple, pot de 500 g" "6,80 € / kg", and "Quantité" "4 pots de 500 g" in the part of the line. The reading keeps the name of a line's pack ("pot") and no size, the core answers neither before the article is created, and `create_article_for_invoice_line` takes the size: "Ou le créer" adds "Format" (the size and its unit, as every offer types it) under "Première offre", which says the invoice's supplier and no price, the price per unit being the core's once the line is marked ("créé", "6,80 € / kg" on its row). The size typed also goes with a link to an article without an offer of that supplier, which the core would otherwise refuse `pack_size_missing`. Claude's call, 2026-12-19 ([`../../decisions.md`](../../decisions.md), "The screen of an invoice read"); the orchestrator can reverse it by having the reading or the core answer the size of a line's pack. CPT-29.7.
- **G-29.7-4. The part of a line.** `M5-ligne-inconnue` reads "Quantité" and "Prix unitaire HT" with "soit 6,80 € le kg" in "Ligne 4"; the part of every line selected holds its label as printed and its "Quantité", "Prix unitaire HT" and "TVA" to correct, as the ticket asks and no mockup draws, the price per kilogram left to the line once linked or created. A line is numbered in the core's order of the lines, the mascarpone "Ligne 3" of the four of EX-2041. Claude's call, 2026-12-19. CPT-29.7.
- **G-29.7-5. The head and the margins of a price that rises.** `M5-hausse` heads the butter "Laiterie exemple, plaque de 1 kg, l'offre retenue" and writes a margin as a line, "Tartelette au Marché" "objectif 35 %" "11,9 %" → "11,7 %"; the core answers no words for the head of a line nor a margin as figures: the head says the line's subtitle as the core writes it ("« BEURRE DX 82% PLQ 1KG », plaque de 1 kg") and the margins are the core's sentences in a compact callout under the recipes, as the inspector of an article says them (`Article-hausse`). Claude's call, 2026-12-19; the orchestrator can reverse it by giving `ShownInvoiceLineChange` a subtitle and the margins as lines. CPT-29.7.
- **G-29.7-6. The picture of the file.** `M5-lecture` draws the invoice as a card of its text, its line to link highlighted; the inspector shows the picture of the first page the core draws (`sips`), a page whole, without a highlight. Claude's call, 2026-12-19. CPT-29.7.
- **G-29.5-1. The lines left in the rest.** The mockup `M5-depenses` writes the rest of what is bought most "2 articles et la livraison"; the core gives no word of its own for a line left, and the rest names the lines left by their labels as printed, "2 articles et PARTICIPATION LIVRAISON" (Laiterie exemple's November: "Le reste" "PARTICIPATION LIVRAISON" "4,50 €"). The orchestrator's call, 2026-12-18 ([`../../decisions.md`](../../decisions.md), "The real spending per supplier"). CPT-29.5, CPT-29.15, CPT-29.9.
- **G-29.13-1. The title of a file not read yet. Closed on 2026-12-19 by the orchestrator's call ([`../../decisions.md`](../../decisions.md), "The reading of invoices on the commands"): an invoice keeps the time its file came (migration 0036), a photo not read yet is titled "Photo du 2 déc." and dated "2 déc. 2026", as the mockup draws it; a PDF keeps the name of its file.** As it was raised: the mockup `M5-factures` titles a photo not read yet by the day it came, "Photo du 2 déc.", with "2 déc. 2026" as its date; the core titles a file not read yet by the name of its file ("IMG_0412.HEIC", "EX-2041.pdf") and says no date until its reading gives one, since the list of the store keeps no day of arrival and the date of the column is the invoice's. A file dropped is found again by the name the person gave it. The orchestrator can reverse it by keeping the day a file is added and writing "Photo du 2 déc." for a photo. Claude's call, 2026-12-19 ([`../../decisions.md`](../../decisions.md), "The reading of invoices on the commands"). CPT-29.13, CPT-29.6.
- **G-29.9-1. The bar of a share.** The mockup `M5-depenses` draws the bar of a supplier's share on a maximum of 50 (`MarginBar`, `max: 50`); Fournisseurs draws it on 100, as the core gives it ("55.32" for 55,3 %), since a share above half, Laiterie exemple's 55,3 % of November, would overflow a bar of 50: the bars are half as long as the mockup's. Claude's call, 2026-12-19 ([`../../decisions.md`](../../decisions.md), "The spending per supplier on the commands"). CPT-29.15, CPT-29.9.
- **G-29.9-2. The first way of "Période" and the menu of the inspector.** The mockup `M5-depenses` draws "Novembre" as a plain way of the segmented control and no menu in the inspector's header; "Novembre" carries a chevron, since it opens the months that have invoices (decided by Bram, "The choices of the tickets of M5", 13, not drawn), and the header ends with the menu "…" of the supplier ("Renommer…", "Modifier la note…", "Supprimer…", 14, not drawn), which replaces the part "Le fournisseur" once the spending shows. Claude's call, 2026-12-19 ([`../../decisions.md`](../../decisions.md), "The screen of the spending per supplier"). CPT-29.9.
- **G-29.8-1. The line under the price of the butter.** The mockup `M5-prix-enregistres` writes "Laiterie exemple, la plaque de 1 kg, depuis le 28 nov. 2026" under "9,60 €" and nothing between it and the curve; the inspector keeps what it shows of every price since CPT-25.20 and the acceptance of 0.1.0-rc.5 (entry 32): "Laiterie exemple, plaque de 1 kg à 9,60 € HT", without the article whose gender is not known (G-25.20-3), then how the price moved, "▲ +0,20 € (+2,1 %) depuis le 28 nov., avant 9,40 € / kg", as the ticket's scope keeps the inspector a price has. AC2 is read with it. Claude's call, 2026-12-19 ([`../../decisions.md`](../../decisions.md), "The prices recorded on the articles"). CPT-29.8.
- **G-29.8-2. When the price was recorded.** `M5-prix-enregistres` writes "Enregistré par" "Ce poste, à 14:40"; the line says the actor and the time as the core writes them for every undo, "Ce poste, aujourd'hui à 14:12" (CPT-29.17). Claude's call, 2026-12-19; the orchestrator can reverse it by having the core write the time alone. CPT-29.8.
- **G-29.8-3. What the inspector holds beside the mockup.** `M5-prix-enregistres` draws the head of the butter, its price and its curve, then "D'où vient ce prix"; the inspector keeps the parts it had, the form of a new price under the curve, "Le nouveau prix" and what it changes (CPT-15.2), the offers and "Sert dans", "D'où vient ce prix" coming right after the part of the prices and its form. Claude's call, 2026-12-19. CPT-29.8.
- **G-29.8-4. The banner.** `M5-prix-enregistres` draws the banner as wide as its words, without a button to close it; it is the banner of every removal, up to 560 points wide, with "Fermer" after its keys, as decided for the deletions (CPT-16.13). Claude's call, 2026-12-19. CPT-29.8.
- **G-29.8-5. The invoice of every price in the table.** `M5-prix-enregistres` writes "facture EX-2041" under the three prices just recorded and the day alone under the others ("depuis le 3 nov."); every row says since when its price holds as the core writes it (`sinceShown`, CPT-29.17), with the invoice it came from whenever one did: on the example data, "depuis le 3 nov., facture MX-7702" under the flour, "depuis le 8 sept." under a price typed by hand. Claude's call, 2026-12-19 ([`../../decisions.md`](../../decisions.md), "The prices recorded on the articles"); the orchestrator can reverse it by having the core name the invoice of a price only while its recording is the one Articles opened with. CPT-29.8.

## Gaps from the tickets

- **G-29.1-1. A reading that never reached the provider. Closed on 2026-12-18 by the correction of CPT-29.1 AC2 and CPT-29.2 AC4 ([`../../decisions.md`](../../decisions.md), "Invoices in the core"): a reading failed `provider_unreachable` or `key_missing` adds no reading and leaves the cost.** As it was raised: CPT-29.1 AC2 keeps a reading failed `provider_unreachable` as a reading by AI with a cost, added to the invoice's. The glossary ("Reading by AI") and the client of the API say that a message that never reached Anthropic is no reading and costs nothing, so CPT-29.2's adapter will give none for that failure. The use case keeps whatever reading the port gives, none included; the test of AC2 gives the failed reading a cost as the criterion writes it. On the application, an invoice that waited for the network costs what its answered reading cost. Claude's call, 2026-12-18 ([`../../decisions.md`](../../decisions.md), "Invoices in the core"). CPT-29.1, CPT-29.2.
- **G-29.2-1. The errors of the API keep no reading. Closed on 2026-12-18 by the correction of CPT-29.2 AC4 ([`../../decisions.md`](../../decisions.md), "Reading an invoice behind the AI port"): a refused key, a missing credit and an overload are errors of the API, not billed, and keep no reading.** As it was raised: CPT-29.2 AC4 kept "each message answered" as a reading by AI of the invoice with its cost, naming `key_refused`, `no_credit` and `provider_busy` beside `not_an_invoice`, `provider_unreachable` alone left out. A refused key (401), a missing credit (400) and an overload (429, 529) are errors of the API, not messages: Anthropic bills none and gives no `usage`, and the client reads them so since Recette rc.5 K for a sheet. The adapter keeps no reading for them and leaves the cost; a message answered, a file that shows no invoice, an answer outside the schema, declined or cut, keeps one. Claude's call, 2026-12-18 ([`../../decisions.md`](../../decisions.md), "Reading an invoice behind the AI port"). CPT-29.2.
- **G-29.3-1. A line without an article proposed. Closed on 2026-12-18 by the correction of the scope of CPT-29.3 ([`../../decisions.md`](../../decisions.md), "The lines matched by the core"): a line the reading proposed no article for is to link, only a line below zero is left by the core.** As it was raised: the scope of CPT-29.3 left a line "when the reading proposed no article or when its amount is below zero". Its AC1 says "MASCARPONE 500G" is to link with no article proposed, and its AC5 that every line of an invoice without a supplier is to link: a line the reading proposed nothing for would be left, the mascarpone among them, and recorded without its price. The core leaves a line by the label confirmed of its supplier (the delivery) and a discount; any other line without a match waits for the person. Claude's call, 2026-12-18. CPT-29.3.

## Acceptance of 0.3.0-rc.1

### G-rc3-1
- Ticket: Recette 0.3.0-rc.1 CPT-12, a reading under way
- Gap: An invoice whose reading is asked, waiting its turn or under way, says "Lecture en cours" after the spinner of the kit in the column "État", and its screen says it under its title the same way; the mockup `M5-factures` draws no reading under way, and CPT-29.6 AC3 had such a row say "Pas encore lue" with nothing that moves. "Pas encore lue" stays under the title of the row, in the place of the supplier, as the mockup draws it for every file not read yet.
- Followed: A deliberate change decided by Bram at the acceptance of 0.3.0-rc.1 (decisions.md, "A reading under way"): nothing told the person that the reading was going on.
- Mockup: `M5-factures` (docs/design/prune-a/build/screens-m5.mjs)
- Built: the CI artifact `component-screenshots`, invoice-under-reading-light-1280.png

### G-rc3-2-1
- Ticket: Recette 0.3.0-rc.1 CPT-2, the article another line creates
- Gap: `Ligne-creee-par-une-autre` draws "Farine T65 exemple" (example) on top of "Relier à un article" with the icon of its type; the row shows the package icon in slate, since an article to create has no icon until the recording gives it one.
- Followed: Claude's call, 2026-12-20 (decisions.md, "The article a line proposes"): the core keeps no icon for a line to create, and guessing one on the screen would show another icon than the recording gives.
- Mockup: `Ligne-creee-par-une-autre` (docs/design/prune-a/build/proposals-rc3.mjs)
- Built: the CI artifact `component-screenshots`, invoice-line-created-by-another-light-1280.png

### G-rc3-2-2
- Ticket: Recette 0.3.0-rc.1 CPT-2, what the article is dosed in, not proposed
- Gap: The mockups draw "Se dose en" always chosen; when the reading proposes no unit and no pack, none is chosen, and "Créer et relier" asks it under the control, "Choisis comment il se dose avant « Créer et relier ».", as it asks the type.
- Followed: Claude's call, 2026-12-20, on Bram's decision for the type (decisions.md, "The article a line proposes"): a unit not read is not guessed either.
- Mockup: `Ligne-type-incertain` (docs/design/prune-a/build/proposals-rc3.mjs)
- Built: the CI artifact `component-screenshots`, invoice-line-type-unsure-light-1280.png

### G-rc3-2-3
- Ticket: Recette 0.3.0-rc.1 CPT-2, a line read before the proposals
- Gap: No mockup draws a line read before the proposals: its form starts empty but for the pack printed as a unit (`1 kg`, with "Se dose en" following it) and the container printed when it is no unit ("pot" in "Contenant"), neither marked, since the reading interpreted nothing.
- Followed: Claude's call, 2026-12-20 (decisions.md, "The article a line proposes"): what the line prints is not an interpretation.
- Mockup: none
- Built: no screen; `cpt_2_a_line_read_before_proposes_nothing_interpreted` (src-tauri/tests/invoices_operations.rs)

### G-rc3-12
- Ticket: Recette 0.3.0-rc.2 CPT-12 reopened, a reading under way shown on the page
- Gap: While its reading is under way, the screen of an invoice draws a band of light sweeping down the picture of its page, its edge in lavender, four rows of bars in place of its lines, without the count of the lines nor their total, and a bar under each label of "La facture" in place of its field (acceptance of 0.3.0-rc.3, CPT-12); no mockup draws an invoice under reading, `M5-lecture` drawing one read. For a person who asks for less motion, the page stays veiled and the rows stand still.
- Followed: A deliberate change decided by Bram at the acceptance of 0.3.0-rc.2 (decisions.md, "A reading under way, shown on the page"): the subtitle alone did not show that the invoice was being read.
- Mockup: `M5-lecture` (docs/design/prune-a/build/screens-m5.mjs)
- Built: the CI artifact `component-screenshots`, invoice-under-reading-light-1280.png, invoice-under-reading-fields-light-1280.png and invoice-under-reading-still-light-1280.png

### G-rc3-23
- Ticket: Recette 0.3.0-rc.2 CPT-23 and CPT-24, the note of the file of an invoice
- Gap: `M5-lecture` draws, under the picture of the file, "Lue" "par Anthropic, à ta demande" with its time, "Pages" and "Ce qui est parti" with its cost; the inspector says one muted line, "Analysée par l'IA aujourd'hui à 10:15, 1 page" (example), then "Ouvrir dans Aperçu", and no cost nor what left the Mac.
- Followed: A deliberate change decided by Bram at the acceptance of 0.3.0-rc.2 (decisions.md, "The note of the file of an invoice"): the cost stays in Réglages, Assistant, "Ce mois-ci".
- Mockup: `M5-lecture` (docs/design/prune-a/build/screens-m5.mjs)
- Built: the CI artifact `component-screenshots`, invoice-read-light-1280.png

### G-rc3-pages
- Ticket: Recette 0.3.0-rc.2, the pages of the preview of an invoice (asked by Bram beside CPT-23 and CPT-24)
- Gap: Under the picture of a file of several pages, "Page précédente", "1/3" (example) and "Page suivante", which no mockup draws; `M5-lecture` draws the invoice as a card of its text, of one page.
- Followed: A deliberate change decided by Bram at the acceptance of 0.3.0-rc.2 (decisions.md, "The pages of the preview of an invoice"): the preview showed the first page alone.
- Mockup: `M5-lecture` (docs/design/prune-a/build/screens-m5.mjs)
- Built: the CI artifact `component-screenshots`, invoice-three-pages-light-1280.png

## Acceptance of 0.3.0-rc.2

### G-rc3-27
- Ticket: Recette 0.3.0-rc.2 CPT-27, the article of a line on an invoice without a supplier
- Gap: `Ligne-deja-dans-tes-articles` draws the article proposed on an invoice whose supplier is chosen, "Une offre de plus : plaque de 1 kg, 9,20 € / kg." under it; without a supplier the hint says "Une offre de plus, une fois le fournisseur choisi : pot de 500 g, 6,80 € / kg." and "Relier" says "Choisis d'abord le fournisseur de la facture." under the search.
- Followed: Claude's call, 2026-12-21 (decisions.md, "The article of a line, matched without a supplier"): the offer cannot be added before its supplier is known.
- Mockup: `Ligne-deja-dans-tes-articles` (docs/design/prune-a/build/proposals-rc3.mjs)
- Built: the CI artifact `component-screenshots`, invoice-line-existing-without-supplier-light-1280.png

### G-rc3-28
- Ticket: Recette 0.3.0-rc.2 CPT-28, the supplier an invoice names and the station has not
- Gap: No mockup draws the pop-up of "Fournisseur" of an invoice whose supplier is not of the station; it offers first "Créer « Fromagerie exemple »" (example), the name read, set apart from the suppliers of the station by a separator, as "Nouveau fournisseur" of the other pop-ups is.
- Followed: Claude's call, 2026-12-21, on Bram's decision (decisions.md, "The supplier an invoice names").
- Mockup: none (`M5-lecture` draws the pop-up of a supplier the station has)
- Built: the CI artifact `component-screenshots`, invoice-supplier-read-light-1280.png

### G-rc3-21
- Ticket: Recette 0.3.0-rc.2 CPT-21, the note of an offer on several lines
- Gap: The mockups draw "Note de l'offre" one line high; it grows with its text, a line at a time, and keeps its width. `Lecture-formulaire` draws "Note" in half the width of "Détails de l'offre", beside Label; it takes the whole width of the details, under them (acceptance of 0.3.0-rc.3, CPT-21).
- Followed: Bram's decision, 2026-12-21 (decisions.md, "The note of an offer on several lines").
- Mockup: `Ligne-prefillee` (docs/design/prune-a/build/proposals-rc3.mjs), `Offre-modifier` (docs/design/prune-a/build/proposals-rc5.mjs), `Lecture-formulaire` (docs/design/prune-a/build/proposals-cpt20.mjs)
- Built: the CI artifact `component-screenshots`, invoice-line-note-wraps-light-1280.png; the gallery view field-wrapping

### G-rc3-22
- Ticket: Recette 0.3.0-rc.2 CPT-22, Créer et relier undone
- Gap: No mockup draws the banner after "Créer et relier"; it is the banner of the app's undo, a check, "Mascarpone sera créé à l'enregistrement, la ligne y est reliée." (example) and "Annuler" with ⌘Z, as after a recording.
- Followed: Bram's decision, 2026-12-21 (decisions.md, "Créer et relier, undone").
- Mockup: none (`M5-prix-enregistres` draws the banner of a recording)
- Built: the CI artifact `component-screenshots`, invoice-line-created-undo-light-1280.png

### G-rc3-20
- Ticket: Recette 0.3.0-rc.2 CPT-20, the reading fills the article, its variant and the offer
- Gap: The screens are drawn on EX-2041 of the stage (Laiterie exemple, its mascarpone line carrying each proposal of the mockups), not on the invoice GR-55210 of Grossiste exemple the mockups draw; the cards, the form and the list are as drawn.
- Gap: "Prix de la première offre" says the pack alone under it (`paquet de 50`), not the pack and the quantity times the unit price (`paquet de 50, 1 × 11,50 €`): the quantity and the unit price stand in the part of the line above.
- Gap: The hint of "Variante" says "Ce qui change l'usage : une taille, un pourcentage, un type." then what the core says of the other lines, "Les lignes 7 à 10 ajoutent les autres variantes." (example), not "les autres tailles"; without a variant it says "Rien sur la ligne ne change l'usage.", also for a bag whose size goes into the note ("Aucune : la taille d'un sac ne change pas son usage, elle va dans la note." in `Lecture-liste`): the core does not know why the reading gave no variant.
- Gap: Under the card of an article another line creates, the later lines are said with their variants whole, "Les lignes 8 à 10 ajoutent de même 22 x 8 cm, 24 x 8 cm et 26 x 8 cm." (example), not "22, 24 et 26 x 8 cm".
- Gap: The menu of the variant of an article another line creates offers its new variant alone; another variant is chosen by "Créer un autre article".
- Gap: "nouvelle" is a `Tag` on the tone of what is settled (`good`), as the tags of the app, the mockups' green hue being the same intent.
- Gap: The first offer's "Format" keeps the field of every pack (`PackFormat`), wider than the mockups' 64 points.
- Followed: Bram's decision, 2026-12-21 (decisions.md, "The reading fills the article, its variant and the offer"), and Claude's call on the details above.
- Mockup: `Lecture-offre-en-plus`, `Lecture-nouvelle-variante`, `Lecture-premieres-variantes`, `Lecture-nouvel-article`, `Lecture-variantes-d-une-facture`, `Lecture-hesite`, `Lecture-formulaire`, `Lecture-liste` (docs/design/prune-a/build/proposals-cpt20.mjs)
- Built: the CI artifact `component-screenshots`, invoice-cpt20-offre-en-plus, -nouvelle-variante, -premieres-variantes, -nouvel-article, -variantes-d-une-facture, -hesite, -formulaire and -liste, light-1280.png
