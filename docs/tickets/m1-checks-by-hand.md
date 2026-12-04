# M1: the checks by hand

One script for Bram, at the acceptance of D0, M1 and R1, on a signed build. It gathers what the tickets of D0 and M1 leave to a person (their `human_test`, the "Left to Bram" sections of their evidence, the human tests of [`milestones.md`](milestones.md)), so no evidence file needs opening.

Every step says what to type, word for word, and what the screen should show, figures included. The sections build on each other: run them in order, on one station. Each line ends with the ticket and criterion it proves, in brackets. All names, prices and recipes are fictional examples.

Not here: the tickets of epics 04, 10 (OAuth and endpoint) and 17, and CPT-18.11, which are canceled or dropped.

## Before you start

**What to install.** The DMG of the latest release (`Comptoir_<version>_universal.dmg` on the [Releases](https://github.com/Bramvanosta/Comptoir/releases) page), dragged into Applications. For section 10, the Intel Mac on High Sierra; for section 12, Claude Desktop.

**Never the real data.** A release build always opens the folder of the macOS user it runs as, `~/Library/Application Support/com.bramvanosta.comptoir/`, and starts empty: no article, no supplier, no category, the example data never ships. Two ways to keep the real station clean:

- **A test account (recommended).** System Settings, Users & Groups, add a standard user (example: `Recette`), log in as that user, install and run the app there. Delete the account at the end.
- **Your own account, then a clean start.** Run the script, then quit Comptoir and move `~/Library/Application Support/com.bramvanosta.comptoir/` to the Trash: the next start is an empty station again.

"Quit and open again" below means ⌘Q, then open Comptoir from the Dock or Applications.

**How to type.** Decimals with a comma: `9,40`, `0,5`. Never a point followed by three digits (`1.250` is refused as ambiguous). An inline field (dotted underline) saves on Enter or when you leave it; Escape restores it. A step's text saves on ⌘Enter. A button named "Créer le premier …" on an empty list is "Nouveau …" or "Nouvelle …" once the list holds something.

**The data of this script.** Four suppliers, six articles, four recipes:

| Article | Type | Unit | Supplier | Pack | Price | Unit price |
|---|---|---|---|---|---|---|
| Beurre doux exemple | Ingrédient | Gramme | Laiterie exemple | plaque de 1 kg | 9,10 € yesterday, 9,40 € today | 9,40 € / kg |
| Farine T55 exemple | Ingrédient | Gramme | Minoterie exemple | sac de 25 kg | 22,50 € | 0,90 € / kg |
| Sucre semoule exemple | Ingrédient | Gramme | Épicerie exemple | sac de 10 kg | 13,50 € | 1,35 € / kg |
| Oeufs exemple | Ingrédient | Pièce | Laiterie exemple | plateau de 30 pièces | 9,00 € | 0,30 € / pièce |
| Citron jaune exemple | Ingrédient | Pièce | Primeur exemple | filet de 1 kg | 3,20 € | 3,20 € / kg, a piece weighs 125 g |
| Vanille exemple | Ingrédient | Gramme | none | none | none | none |

| Recipe | Yield | Components | Material cost |
|---|---|---|---|
| Pâte sucrée exemple | 1,2 kg | 450 g beurre, 400 g sucre, 500 g farine, 2 oeufs | 5,82 € the batch, 4,85 € per kg |
| Crème citron exemple | 1 kg | 6 citrons with 50 % of loss, 300 g beurre, 200 g sucre, 4 oeufs | 9,09 € the batch, 9,09 € per kg |
| Tartelette citron exemple | 12 tartelettes | 360 g pâte sucrée, 600 g crème citron | 7,20 € the batch, 0,60 € per piece |
| Financier exemple | 12 financiers | 150 g beurre, 2 g vanille | at least 1,41 € the batch, at least 0,12 € per piece |

## 1. Install, first launch and menus

- [ ] Download the DMG, open it, drag Comptoir into Applications, eject the disk image, open Comptoir from Applications. It opens with no warning from Gatekeeper. In Terminal, `spctl -a -vv /Applications/Comptoir.app` says `accepted` and `source=Notarized Developer ID`. [CPT-18.6 human test, CPT-20.2 AC1]
- [ ] On the release page, find `Comptoir.app.tar.gz` and `Comptoir.app.tar.gz.sig`, and the release `update-feed` holding `rc.json`. [CPT-18.7 human test]
- [ ] On an empty station the window opens on Recettes: "Aucune recette pour l'instant." and the button "Créer la première recette". [CPT-07.24 AC2]
- [ ] The Dock tile and the window show the name Comptoir and its icon, concept 4 of `mockups/brand.html`. Take a screenshot. [CPT-18.2 evidence]
- [ ] Open each menu of the bar and take a screenshot of each. [CPT-18.10 AC2]
  - Comptoir: À propos de Comptoir, Masquer Comptoir, Masquer les autres, Tout afficher, Quitter Comptoir.
  - Fichier: Exporter les données…, Importer des données…, Fermer la fenêtre.
  - Édition: Annuler ⌘Z, Rétablir ⇧⌘Z, Couper ⌘X, Copier ⌘C, Coller ⌘V, Tout sélectionner ⌘A.
  - Présentation: Plein écran. Fenêtre: Réduire, Zoom. Aide.
  - Note the language of the items macOS adds itself.
- [ ] Achats, "Créer le premier article". In "Nom" type `Exemple`, ⌘A, ⌘C, then ⌘V twice: the field reads `ExempleExemple`. ⌘Z: it reads `Exemple`. Do the same through the menu Édition. Press "Annuler" to leave the form. [CPT-18.10 AC2]
- [ ] Fichier, Exporter les données…. The save dialog opens. Cancel it. [CPT-18.10 AC2]

## 2. Suppliers, articles and prices

- [ ] Achats, tab Fournisseurs, "Créer le premier fournisseur". Nom `Laiterie exemple`, Note `Livraison le mardi`, "Créer le fournisseur". It is listed with `Livraison le mardi` and the tag `0 offre`, and its panel opens on the right. [CPT-06.18 AC3]
- [ ] "Nouveau fournisseur" three more times, without a note: `Minoterie exemple`, `Épicerie exemple`, `Primeur exemple`. The tab lists four suppliers. Take the screenshot "before". [CPT-06.18 AC3]
- [ ] Quit and open again, Achats, Fournisseurs. The four suppliers are there, `Laiterie exemple` with its note. Take the screenshot "after". [CPT-06.18 AC3]
- [ ] Tab Articles, "Créer le premier article": Nom `Beurre doux exemple`, Type `Ingrédient`, Unité `Gramme`, "Créer l'article". The article's page opens, titled `Beurre doux exemple`, with the chips `Ingrédient` and `En grammes`. [CPT-06.19 AC4]
- [ ] Offres, "Ajouter une offre": Fournisseur `Laiterie exemple`, Taille du conditionnement `1`, Unité `Kilogramme` (the default), Nom du conditionnement `plaque`, "Ajouter l'offre". The line reads `Laiterie exemple` and `Plaque de 1 kg`, with the tag `Retenue`: the first offer is retained by itself. [CPT-06.19 AC3]
- [ ] In "Prix de l'offre retenue": Date, yesterday's date; Nouveau prix `9,10`; "Enregistrer". Then, Date left on today, Nouveau prix `9,40`, "Enregistrer". The large amount reads `9,40 €`, then `Plaque de 1 kg, depuis le <today>`; the curve shows two points; the offer's pill reads `9,40 € / kg`. [CPT-06.19 AC3]
- [ ] Save `9,50` on today's date again. It is refused: "Le <today> a déjà un prix : corrige-le depuis son point sur la courbe." [CPT-06.19 AC3]
- [ ] A second offer: Fournisseur `Épicerie exemple`, Taille `250`, Unité `Gramme`, Nom `plaquette`. Press "Retenir" on it, save the price `2,60` on today, then press "Retenir" on `Laiterie exemple` again. The Épicerie line reads `Plaquette de 250 g à 2,60 €, 10,6 % de plus`, and the price panel is back on the plaque at `9,40 €`. [CPT-06.19 AC3]
- [ ] Back to Achats, Articles. The line reads `Beurre doux exemple`, `Ingrédient, 2 offres`, Offre retenue `Laiterie exemple, plaque de 1 kg`, Prix `9,40 € / kg`, Depuis le `<today>`. Take the screenshots before the price, after the price and of the list. [CPT-06.19 AC3]
- [ ] Create the other articles, each with its offer and one price on today:
  - `Farine T55 exemple`, Gramme: Minoterie exemple, `25`, Kilogramme, `sac`, price `22,50`.
  - `Sucre semoule exemple`, Gramme: Épicerie exemple, `10`, Kilogramme, `sac`, price `13,50`.
  - `Oeufs exemple`, Pièce: Laiterie exemple, `30`, Pièce, `plateau`, price `9,00`.
  - `Citron jaune exemple`, Pièce: Primeur exemple, `1`, Kilogramme, `filet`, price `3,20`. Leave its piece weight empty for now.
- [ ] Achats, Articles: five articles. Prices: Farine `0,90 € / kg`, Sucre `1,35 € / kg`, Oeufs `0,30 € / pièce`. Note what the line of Citron jaune shows (a price, or the tag `Poids d'une pièce manquant`). [CPT-06.19 AC3]

## 3. Recipes, components and steps

- [ ] Recettes, "Créer la première recette": Nom `Pâte sucrée exemple`, Rendement `1,2`, Unité `Kilogramme`, "Créer la recette". The recipe's page opens in Édition. [CPT-07.24 AC3]
- [ ] In "Ajouter un article ou une recette" type `beurre`, choose `Beurre doux exemple` (it reads `Ingrédient, 9,40 € / kg`), Quantité `450`, Unité `Gramme`, Enter. The line reads `450 g` and `4,23 €`. [CPT-07.26 AC3]
- [ ] Add the same way `Sucre semoule exemple` `400` g (`0,54 €`), `Farine T55 exemple` `500` g (`0,45 €`), `Oeufs exemple` `2` Pièce (`0,60 €`). The card Coût matière reads `5,82 € la fournée` and `4,85 € par kg`. [CPT-07.26 AC3, CPT-08.4]
- [ ] Change the butter to `500` (click the number, type, Enter). The line reads `4,70 €`, the card `6,29 € la fournée` and `5,24 € par kg`. Put it back to `450`: `5,82 €` and `4,85 €` again. [CPT-07.25 AC3, CPT-07.26 AC3]
- [ ] Quit and open again, open Pâte sucrée exemple. The butter is `450 g`, the card `5,82 € la fournée`. [CPT-07.25 AC3, CPT-07.26 AC3]
- [ ] A loss and a missing conversion. Nouvelle recette: `Crème citron exemple`, Rendement `1`, Unité `Kilogramme`. Components: [CPT-08.2, CPT-07.26 AC3]
  - `Citron jaune exemple` `6` Pièce, then `50` in its "% de perte". The line shows `Sans conversion` instead of a cost.
  - `Beurre doux exemple` `300` g (`2,82 €`), `Sucre semoule exemple` `200` g (`0,27 €`), `Oeufs exemple` `4` Pièce (`1,20 €`).
  - The card reads `au moins 4,29 € la fournée` and `au moins 4,29 € par kg`, then "Incomplet, il manque :" and `Citron jaune exemple : poids d'une pièce manquant`.
- [ ] Follow the link `Citron jaune exemple`. On its page press the chip `À la pièce`, type `125` in "Poids d'une pièce", unit `g`, "Enregistrer". Back on Crème citron exemple: the lemons cost `4,80 €` (6 lemons with 50 % of loss are 12 bought, 1,5 kg at 3,20 € / kg), the card reads `9,09 € la fournée` and `9,09 € par kg`. [CPT-08.1 AC1, CPT-08.4]
- [ ] Bases in a recipe. Nouvelle recette: `Tartelette citron exemple`, Rendement `12`, Unité `Pièce`, Nom d'une pièce `tartelettes`. The chip reads `12 tartelettes par fournée`. Add `Pâte sucrée exemple` `360` g (`1,75 €`) and `Crème citron exemple` `600` g (`5,45 €`). The card reads `7,20 € la fournée` and `0,60 € par pièce`. [CPT-08.1 AC2, CPT-08.4]
- [ ] A missing price. Nouvelle recette: `Financier exemple`, Rendement `12`, Unité `Pièce`, Nom d'une pièce `financiers`. Add `Beurre doux exemple` `150` g (`1,41 €`). Then type `Vanille exemple`, choose `Créer l'article « Vanille exemple »`, Quantité `2`, Unité `Gramme`, Enter. The line is added last with `Sans prix`; the card reads `au moins 1,41 € la fournée` and `au moins 0,12 € par pièce`, and lists `Vanille exemple : aucune offre`. In Achats the article is listed with the tag `Aucune offre`. [CPT-07.26 AC2, CPT-08.2]
- [ ] Recettes: four tiles under `Sans catégorie`, the head reads `4 recettes, 1 à compléter`. Tartelette citron exemple reads `12 tartelettes` and `0,60 € / pièce`; Financier exemple reads `au moins 0,12 € / pièce`, with a warning and `1 ingrédient sans prix`. [CPT-07.24 AC3]
- [ ] Categories. [CPT-07.25 AC4]
  - Open Tartelette citron exemple from its tile: its title is `Tartelette citron exemple`. Press the chip `Sans catégorie`, in "Nouvelle catégorie" type `Tartes`, Couleur `Or`, any icon, "Créer".
  - On Pâte sucrée exemple create `Bases` the same way. On Crème citron exemple, open the chip and choose `Bases`.
  - In the chip's list, rename `Bases` to `Bases et crèmes` and move it above `Tartes`.
  - Recettes shows `Bases et crèmes` first with two recipes, then `Tartes`, then `Sans catégorie` with Financier exemple.
- [ ] Steps on Tartelette citron exemple. In "Ajouter une étape" type each text, then ⌘Enter. They are numbered 1, 2, 3. [CPT-07.9 AC1]
  1. `Foncer les cercles avec la pâte sucrée.`
  2. `Cuire à blanc.`
  3. `Garnir de crème citron et laisser prendre.`
- [ ] Times. "Ajouter un temps" under step 1: Travail `20`, "Enregistrer". Under step 2: Appareil `four`, Appareil en minutes `18`. Under step 3: Repos `60`. The pills read `Travail 20 min`, `four 18 min` and `Repos 1 h`; the heading `20 min de travail, 18 min de four, 1 h de repos`. [CPT-07.9 AC2]
- [ ] Drag step 3 by its handle onto step 1. It is numbered 1 and the others follow. Drag it back to the end. [CPT-07.9 AC3]
- [ ] Add a fourth step `Étape à retirer.` with Travail `5`: the heading reads `25 min de travail`. Press its bin: it leaves, the heading reads `20 min de travail` again, and the focus is on the bin of the step now last. [CPT-07.9 AC5]
- [ ] Quit and open again, open Tartelette citron exemple. Three steps, in order, with their times. [CPT-07.9 AC1]

## 4. Material cost against a calculator

- [ ] Redo Crème citron exemple with a calculator: 6 lemons ÷ (1 − 0,5) = 12 bought, × 125 g = 1,5 kg, × 3,20 € = 4,80 €; butter 0,3 × 9,40 = 2,82 €; sugar 0,2 × 1,35 = 0,27 €; eggs 4 × 0,30 = 1,20 €. Total 9,09 €, for 1 kg. The screen agrees. [CPT-08.1 AC1, CPT-08.4]
- [ ] Redo Tartelette citron exemple: Pâte sucrée 5,82 € ÷ 1,2 kg = 4,85 € / kg, × 0,36 kg = 1,746 €; Crème citron 9,09 € / kg × 0,6 kg = 5,454 €. Total 7,20 €, ÷ 12 = 0,60 € per piece. The screen agrees, rounded to the cent. [CPT-08.1 AC2, CPT-08.4]
- [ ] A new price runs through the bases. On Beurre doux exemple, open today's point of the curve and correct it to `10,00`. Pâte sucrée exemple reads `6,09 €`, Crème citron exemple `9,27 €`, Tartelette citron exemple `7,39 € la fournée` and `0,62 € par pièce`. Correct the price back to `9,40`: `7,20 €` again. [CPT-08.4]

## 5. Technical sheet and print

- [ ] Tartelette citron exemple, "Mode de la recette", `Fiche technique`. "Bases à préparer" lists Pâte sucrée exemple 360 g and Crème citron exemple 600 g, each with "Voir sa fiche"; "Déroulé" the three steps; `12 pièces par fournée`. On Pâte sucrée exemple's sheet, "À peser" lists its four articles, quantities right-aligned. [CPT-07.7 AC1]
- [ ] No control changes the recipe and no cost shows on a sheet. [CPT-07.7 AC2]
- [ ] Follow "Voir sa fiche" of Crème citron exemple. Its sheet opens. [CPT-07.7 AC3]
- [ ] On a sheet, "Imprimer". The print dialog of macOS opens on A4, with no navigation and no cost, `Fiche du <today>` at the foot. Save it as a PDF and keep it. [CPT-07.7 AC4, AC5]
- [ ] Give Financier exemple 14 steps (`Étape 1.` to `Étape 14.`) and print its sheet. Page 2 starts under a band with the name and the category, each page ends with the foot and its date. [CPT-07.7 AC5]

## 6. Removal and undo

- [ ] Tartelette citron exemple, "…", Dupliquer. The copy opens in Édition, named `Tartelette citron exemple (copie)`. The rest of this section works on the copy. [CPT-07.12 AC1]
- [ ] Press the bin of Crème citron exemple. It leaves, and the banner `Composant retiré : Crème citron exemple.` shows at the bottom. Wait a minute, press "Annuler": it is back at its place, the card at `7,20 €`. Do the same with step 2. [CPT-07.12 AC2]
- [ ] Press the bin of Crème citron exemple, then "Fermer". The count of components reads 1, the card `1,75 € la fournée`. [CPT-07.12 AC3]
- [ ] Press the bin of step 3, then Recettes, then open the copy again. The step is gone. [CPT-07.12 AC3]
- [ ] Press the bin of Pâte sucrée exemple, then the bin of step 1. One banner shows, the step's. Open the page again: the component is gone too. [CPT-07.12 AC5]
- [ ] Open Financier exemple and add `Tartelette citron exemple (copie)`, `1` Pièce. Open the copy, "…", Supprimer la recette: "Cette recette ne peut pas être supprimée tant qu'elle est utilisée dans « Financier exemple »." and nothing leaves. [CPT-07.12 AC4]
- [ ] On Financier exemple press the bin of the copy, then "Fermer". Open the copy, "…", Supprimer la recette. The list opens with the banner `Recette supprimée : Tartelette citron exemple (copie).` and the tile gone. "Annuler" brings it back. Delete it again and press "Fermer". [CPT-07.12 AC4, AC2]
- [ ] On Financier exemple press the bin of a step and quit with the banner open (⌘Q). Open again: the step is still there. [CPT-07.12 AC3]

## 7. Activity

- [ ] Activité, under Aujourd'hui: among the lines, `Ce poste a créé le fournisseur Laiterie exemple` and `Ce poste a créé l'article Beurre doux exemple`, each with the badge of a person. The chips are `Tout` and `Ce poste`. Take the screenshot. [CPT-09.6 AC3]
- [ ] Find the line of the time of step 2 of Tartelette citron exemple (`four 18 min`). Decide: should the journal write durations as the steps do? [CPT-23.10 open point]

## 8. Export and import

- [ ] Fichier: its first item is "Exporter les données…". Screenshot of the open menu. [CPT-21.1 AC4]
- [ ] Choose it. The dialog is titled "Exporter les données" and offers `Comptoir <yyyy-mm-dd>.comptoir`, kind "Données de Comptoir". Screenshot. [CPT-21.1 AC4]
- [ ] ⌘⇧G, `/tmp`, "Enregistrer". A dialog reads "Les données sont exportées." and "Le fichier est enregistré :" with the path. Screenshot. [CPT-21.1 AC4]
- [ ] In Terminal: [CPT-21.1 AC4]
  - `ls -l /tmp/Comptoir\ *.comptoir`: the file is `-rw-------`.
  - `sqlite3 -readonly /tmp/Comptoir\ *.comptoir "SELECT * FROM export; SELECT count(*) FROM _sqlx_migrations;"`: one row `1|1|<version>|<time, UTC>|<station>`, then a count.
  - `ls -a /tmp | grep partial`: nothing.
- [ ] A file that is not an export. In Terminal, `echo exemple > /tmp/faux.comptoir`. Fichier, Importer des données…, choose `faux.comptoir`. A dialog titled "Ce fichier n'a pas été importé." says why and "Tes données n'ont pas changé.". Screenshot. [CPT-21.2 AC5]
- [ ] Fichier, Importer des données…, choose the export. The dialog "Remplacer les données de ce poste ?" reads "Ce poste a déjà des données : 6 articles, 4 recettes et" the number of changes (one more article if the station had one before this script), with "Annuler" as the default button (accent colour) and "Remplacer" beside it. Screenshot. [CPT-21.3 AC]
- [ ] Press Return. Nothing changes, the window does not reload, and `ls ~/Library/Application\ Support/com.bramvanosta.comptoir/` shows no `comptoir.db.bak-import-…`. Try Escape too and note whether it cancels. [CPT-21.3 AC]
- [ ] Delete Financier exemple ("…", Supprimer la recette, "Fermer"). Import the export again and choose "Remplacer". The window reloads, Financier exemple is back, and `ls -l` on the folder shows `comptoir.db.bak-import-<today>` as `-rw-------`. [CPT-21.3 AC, CPT-21.2 human test]
- [ ] On an empty station (a second test account, or after moving the data folder to the Trash), Fichier, Importer des données…, the export. No dialog of replacement: the window reloads on the four suppliers, the six articles, the four recipes and their costs (`7,20 €` for Tartelette citron exemple), and Activité lists the changes. Screenshot. [CPT-21.2 AC5, CPT-21.2 human test]

## 9. Keyboard and VoiceOver

- [ ] System Settings, Keyboard, "Keyboard navigation" off (its default). In Comptoir, Tab reaches every button of a recipe's page. [CPT-23.14, CPT-23.11]
- [ ] System Settings, Appearance, "Show scroll bars: Always". On Tartelette citron exemple, open the category chip. The page behind neither moves nor scrolls. [CPT-23.12]
- [ ] VoiceOver on (⌘F5). On Tartelette citron exemple, Tab to the handle of step 3, Arrow Up twice. It goes first, the numbers follow, VoiceOver says `Étape déplacée, c'est maintenant l'étape 1.`, and the focus stays on its handle. Arrow Down: it goes second, the focus still on its handle. Put it back last. [CPT-07.9 AC4]
- [ ] VoiceOver on, press the bin of a step. VoiceOver reads the banner. Press "Annuler". [CPT-07.12 AC2]

## 10. The Intel Mac on High Sierra

- [ ] Safari, About Safari: 13.1.2. A screenshot with About This Mac showing macOS 10.13. [CPT-23.18 AC4]
- [ ] Install the same DMG. It opens with no warning from Gatekeeper. [CPT-18.6 human test]
- [ ] Comptoir, À propos de Comptoir: its version. Screenshot. [CPT-23.18 AC4]
- [ ] Import the export of section 8 (Fichier, Importer des données…), then go through each screen with a screenshot of each: Achats Articles, Beurre doux exemple's page and its curve, Fournisseurs, Recettes, Tartelette citron exemple in Édition and as a sheet, the form of a new article and of a new recipe, Activité. Each shows and works as on the Mac on Apple Silicon, with the same figures. [CPT-23.18 AC4]
- [ ] The adder of components (type `beurre`), the category chip, the select "Unité" of a new article, a dialog and a popover: each opens, moves with the arrows, closes with Escape. [CPT-23.11 to CPT-23.14, CPT-23.18 AC4]
- [ ] A sheet shows no `Imprimer`: the system cannot print a webview before macOS 11. [CPT-07.7]
- [ ] Fournisseurs, `Laiterie exemple`, Note: `Unmotdesoixantedixlettressansespacepourvoirsilacoupuresefaitbienicioui`. The word breaks inside its box on the supplier and on Activité, and the page never scrolls sideways. [CPT-23.17 AC3]
- [ ] Fichier, Exporter les données…, `/tmp`. The file is written. [CPT-23.18 AC4]
- [ ] The update, once a newer release is published: quit Comptoir, `rm ~/Library/Application\ Support/com.bramvanosta.comptoir/last-update-check`, open Comptoir. The dialog "Une mise à jour est disponible" shows; "Installer et redémarrer"; Comptoir comes back at the new version with its data. [CPT-18.8 human test]

## 11. The update on the Mac on Apple Silicon

Passed on 2026-12-04 from 0.1.0-rc.3 to 0.1.0-rc.4 ([`18-desktop-shell-release/evidence/18.8.md`](18-desktop-shell-release/evidence/18.8.md)). Left, at the next release:

- [ ] Quit Comptoir, `rm ~/Library/Application\ Support/com.bramvanosta.comptoir/last-update-check`, open it: the dialog "Une mise à jour est disponible", "Comptoir <version> est prêt à être installé. L'application redémarrera.", "Plus tard" (the default) and "Installer et redémarrer". Screenshot. Press "Plus tard": nothing is downloaded; quit and open again, no dialog that day. [CPT-18.8 human test]
- [ ] Remove `last-update-check` again, open the DMG and Comptoir from the disk image (not from Applications), "Installer et redémarrer": "La mise à jour n'a pas pu être installée." and "Pour être mis à jour, Comptoir doit être dans le dossier Applications.", and nothing changes. [CPT-18.8 human test]

## 12. The assistant in Claude Desktop

Last, on the station of the earlier sections.

- [ ] `codesign --verify --strict --verbose /Applications/Comptoir.app/Contents/MacOS/comptoir-mcp` passes. [CPT-20.2 AC1]
- [ ] Add Comptoir to Claude Desktop as [`docs/mcp-tools.md`](../mcp-tools.md) says (the entry of `claude_desktop_config.json` with the path `/Applications/Comptoir.app/Contents/MacOS/comptoir-mcp`), then quit and open Claude Desktop. The server is listed with its tools. [CPT-20.2 human test]
- [ ] Ask: `Quel est le coût matière de la Tartelette citron exemple, et que manque-t-il au Financier exemple ?` The answer gives 7,20 € the batch, 0,60 € per piece, and the vanilla without an offer. [CPT-20.2 human test]
- [ ] Ask: `Crée la recette Sablé exemple, 20 pièces nommées sablés, avec 250 g de Beurre doux exemple, 120 g de Sucre semoule exemple, 100 g de Pâte sucrée exemple et une étape « Abaisser et détailler. »` [CPT-20.2 human test]
- [ ] Ask: `Le prix de la Farine T55 exemple passe à 25,00 € le sac de 25 kg à partir d'aujourd'hui.` [CPT-20.2 human test]
- [ ] In Comptoir: Farine T55 exemple reads `1,00 € / kg`; Pâte sucrée exemple `5,87 € la fournée`; Sablé exemple shows its three components, its step, `3,00 € la fournée` and `0,15 € par pièce`. [CPT-20.2 human test]
- [ ] Activité: the recipe and the price, under the name of the assistant with the badge of an assistant. [CPT-20.2 human test]
- [ ] Remove the entry from the configuration, restart Claude Desktop. The assistant no longer reaches Comptoir. [CPT-20.2 AC2]
