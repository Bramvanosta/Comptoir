# M1: the checks by hand

One checklist for Bram, at the acceptance of D0 and M1, once a signed build exists. It gathers what the tickets of D0 and M1 leave to a person (their `human_test`, the "Left to Bram" sections of their evidence, the human tests of [`milestones.md`](milestones.md)), so no evidence file needs opening. Each line says what to do, what should happen, and the ticket and criterion in brackets. All names are examples.

Not here: the tickets of epics 04, 10 (OAuth and endpoint) and 17, and CPT-18.11, which are canceled or dropped.

## What to install

- The signed DMG of the release (D0, CPT-18.6), installed in Applications.
- The Intel Mac on High Sierra with Safari 13.1.2 for the section "The Intel Mac", and Claude Desktop for the last section.
- For the checks marked "debug": a checkout of the repository with `pnpm install` done, to run `pnpm tauri dev`.

## Never the real data

Every check runs on a throwaway data folder. Two ways.

**A. The installed signed app, on a fresh macOS user account.** Create a standard user in System Settings, Users & Groups, log in as that user, install and open the app there. A release build always opens its own folder, `~/Library/Application Support/com.bramvanosta.comptoir/` of the logged-in user, and ignores `COMPTOIR_DATA_FOLDER` (`src-tauri/src/startup.rs`, `Build::Release`). So the fresh account is what keeps your real data out of reach. The station starts empty: the example data loader never ships, so everything is typed in, or imported from an export. Delete the account after the checks.

**B. A debug build on a folder of its own.**

```sh
export COMPTOIR_DATA_FOLDER="$(mktemp -d)"; echo "$COMPTOIR_DATA_FOLDER"; pnpm tauri dev
```

`COMPTOIR_DATA_FOLDER` is read only by a build with `debug_assertions` (`pnpm tauri dev`, `pnpm tauri build --debug`) and must be an absolute path: a relative one stops the application at start. Without the variable a debug build still avoids the real folder and takes `com.bramvanosta.comptoir.dev`, but always name a folder.

- To start with the example data (a fictional pastry shop), run this before the launch: `pnpm example-data "$COMPTOIR_DATA_FOLDER"`.
- One instance runs per Mac, for the installed app and a debug build alike: quit one before opening the other.
- At the end, quit the application, then `rm -rf "$COMPTOIR_DATA_FOLDER"`.
- "Quit and open again" below means the same folder (B) or the same account (A).

## 1. Install, first launch and menus

- [ ] Download the DMG of the release, install the app in Applications and open it. It opens without a warning from Gatekeeper, and `spctl -a -vv /Applications/Comptoir.app` says `source=Notarized Developer ID`. [CPT-18.6 human test, CPT-20.2 AC1]
- [ ] In the same release, find the update archive, its `.sig` file and the feed. [CPT-18.7 human test]
- [ ] Open the app on an empty station. The window opens on Recettes, with the invitation to create the first recipe. [CPT-07.24 AC2]
- [ ] Look at the Dock tile and the window. They show the name Comptoir and its icon, as concept 4 of `mockups/brand.html`. Take a screenshot. [CPT-18.2 evidence]
- [ ] Open each menu of the bar and take a screenshot of each. They read in French. Comptoir: À propos de Comptoir, Masquer Comptoir, Masquer les autres, Tout afficher, Quitter Comptoir. Fichier: Exporter les données…, Importer des données…, Fermer la fenêtre. Édition: Annuler, Rétablir, Couper, Copier, Coller, Tout sélectionner, with ⌘Z, ⇧⌘Z, ⌘X, ⌘C, ⌘V, ⌘A. Présentation: Plein écran. Fenêtre: Réduire, Zoom. Aide. Note the language of the items macOS adds itself. [CPT-18.10 AC2]
- [ ] In the name field of a new article (example: `Exemple`), type a word, select it with ⌘A, copy with ⌘C, paste twice with ⌘V, undo with ⌘Z. The field holds the word twice, then once. Do the same through the menu Édition. [CPT-18.10 AC2]
- [ ] Choose Fichier, Exporter les données…. The save dialog opens. Cancel it. [CPT-18.10 AC2]
- [ ] Debug only. In the window, right click, Inspect Element, Console: `await import("/src/api/desktop-client.ts").then(({ desktopApi }) => desktopApi.about())`. It answers `{ version, station }` with a UUID v7. The same station comes back at a second call and after quitting and opening again on the same folder. [CPT-18.3 AC1]
- [ ] Update. With `v0.1.0-rc.1` installed, push `v0.1.0-rc.2`, open the app the next day and answer "Installer et redémarrer". The app relaunches under its Dock tile at the new version, with its data intact (create an article before). [CPT-18.8 human test]

## 2. Articles, suppliers and prices

- [ ] Achats, tab Articles: create two articles. Tab Fournisseurs: create two suppliers. Both lists show them, and the head counts them. [CPT-06.18 AC3]
- [ ] Create one more supplier (example: `Fromagerie exemple`). It is listed and selected. Take the screenshot "before". [CPT-06.18 AC3]
- [ ] Quit and open again, Achats, Fournisseurs. The three suppliers are listed, `Fromagerie exemple` among them, and the tab Articles lists the two articles. Take the screenshot "after". [CPT-06.18 AC3]
- [ ] Create an article in grams (example: `Beurre doux exemple`) and open its page. Its title is the name of the article. [CPT-06.19 AC4]
- [ ] On that page add an offer of a supplier (example: a plaque of 1 kg). The offer is listed. [CPT-06.19 AC3]
- [ ] In the panel of the prices, save a price dated a day before today (example: 9,10 €), then a second one with the day the form gives (example: 9,40 €). The curve shows two points, the second is the current price, and the line of the offer says 9,40 € / kg. [CPT-06.19 AC3]
- [ ] Open the list of articles. The unit price of the article is 9,40 € / kg, of today. Take the screenshots before the price, the added price and after. [CPT-06.19 AC3]

## 3. Recipes, components and steps

- [ ] Recettes, create a recipe (example: `Chou vanille exemple`, a yield of 16 pieces named `choux`). The address becomes its page. [CPT-07.24 AC3]
- [ ] Quit and open again. The list shows the recipe under `Sans catégorie`, `16 choux`, `0,00 € / pièce`. [CPT-07.24 AC3]
- [ ] Create a recipe (example: `Financier exemple`, 12 pieces). In the field under the components type `Vanille exemple`, choose `Créer l'article « Vanille exemple »`, type 2 and press Enter. The line is added last with `Sans prix`, and the cost beside says it misses its offer. In Achats the article is listed. [CPT-07.26 AC2]
- [ ] Create a recipe (example: `Sablé exemple`, 10 pieces). Type `beurre` in the field, choose `Beurre doux exemple`, type 200 and press Enter. The line shows 1,82 € (200 g of an article whose current price is 9,10 € for 1 kg). If the price of section 2 is current, the figures follow it. [CPT-07.26 AC3]
- [ ] Change the quantity of the line to 250 and press Enter. The line and the cost beside follow (1,82 € to 2,28 € the batch). [CPT-07.25 AC3, CPT-07.26 AC3]
- [ ] Quit and open again, open the recipe. The quantity is 250 g and the cost 2,28 €. [CPT-07.25 AC3, CPT-07.26 AC3]
- [ ] Open a recipe from a tile of the list. Its title is the name of the recipe. [CPT-07.25 AC4]
- [ ] In the popover of the category chip, choose a category, create one, rename one and move one. Open the list of recipes. It shows the recipe under that category and the categories in the new order. [CPT-07.25 AC4]
- [ ] Create a recipe (example: `Tartelette exemple`, 12 tartelettes). In `Ajouter une étape` type a text and press Control+Enter, three times. Each step is added last, numbered 1, 2, 3. [CPT-07.9 AC1]
- [ ] Press `Ajouter un temps` under the first step, type 15 in `Travail, en minutes` and press `Enregistrer`. Under the second, `Four` and 25, and 90 in `Repos, en minutes`. The pills read `Travail 15 min`, `Four 25 min`, `Repos 1 h 30`, and the heading `15 min de travail, 25 min de Four, 1 h 30 de repos`. [CPT-07.9 AC2]
- [ ] Drag the third step by its handle onto the first. It is numbered 1 and the others follow. [CPT-07.9 AC3]
- [ ] Press the bin of a step with a time. It leaves, the totals of the heading follow, and the focus is on the bin of the step now at its place. [CPT-07.9 AC5]
- [ ] Quit and open again, open the recipe. The steps, their order and their times are kept. [CPT-07.9 AC1]

## 4. Material cost

Debug build with the example data loaded (the reference cases are those of the fictional pastry shop). [CPT-08.1 human test, CPT-08.4 human test]

- [ ] Open `src-tauri/crates/example-data/reference-cases.md`. Pick `Crème citron` and redo it with a calculator: 10 citrons jaunes with a loss of 50 % are 20 bought, 2 500 g at 3,20 € / kg is 8 €; with the other four lines the total is 15,375 € and 10,25 € per kg. [CPT-08.1 AC1, CPT-08.4]
- [ ] Open `Crème citron` in the application. It shows the same total and the same cost per unit, rounded to the cent. [CPT-08.4]
- [ ] Redo a nested one, `Flan vanille` (8 pieces): 4,973 € the batch, 0,62 € per piece. The application shows the same. [CPT-08.1 AC2, CPT-08.4]
- [ ] Open a recipe that holds an article without a price (section 3, `Financier exemple`). Its cost reads "au moins" and lists what is missing. [CPT-08.2]

## 5. Technical sheet and print

These lines follow the steps left to Bram in docs/tickets/07-recipes/evidence/07.7.md.

- [ ] Open a recipe that holds recipes and ingredients, then its sheet (the reading mode). The recipes show under "Bases à préparer", the ingredients under "À peser", quantities right-aligned, with the notes of the components. [CPT-07.7 AC1]
- [ ] Look at the sheet. No control changes the recipe and no cost shows. [CPT-07.7 AC2]
- [ ] Follow the link of a base. The sheet of that recipe opens. [CPT-07.7 AC3]
- [ ] Print the sheet from the window. The print dialog of macOS opens on the print layout: A4, no navigation, no cost, the date at the foot. Print it to a PDF and keep it. [CPT-07.7 AC4, AC5]
- [ ] Print a recipe of about 14 steps. Page 2 starts under a band with the name and category of the recipe, and each page ends with the foot and its date. [CPT-07.7 AC5]
- [ ] On the Intel Mac on High Sierra, open a sheet. It shows no `Imprimer`, since the system cannot print a webview before macOS 11. [CPT-07.7]
- [ ] On the Intel Mac on High Sierra, name a supplier and add a change whose note holds one very long word (an example: 70 letters). The word breaks inside its box on the supplier and Activité screens, and the page never scrolls sideways. [CPT-23.17 AC3]

## 6. Removal and undo

On a recipe with two components and two steps (section 3).

- [ ] "…", Dupliquer. The copy opens in editing, named by the core. [CPT-07.12 AC1]
- [ ] Press the bin of a component. It leaves and the banner shows at the bottom. Wait a minute, then press "Annuler". It is back at its place. Do the same with a step. [CPT-07.12 AC2]
- [ ] Press the bin of a component, then "Fermer". The count and the cost follow. [CPT-07.12 AC3]
- [ ] Press the bin of a step, then the entry Recettes, then open the recipe again. The step is gone. [CPT-07.12 AC3]
- [ ] Press the bin of a component, then the bin of a step. One banner shows, the step's. Open the page again: the component is gone too. [CPT-07.12 AC5]
- [ ] Add the copy as a component of another recipe. Open the copy, "…", Supprimer la recette. The message names the other recipe and nothing leaves. [CPT-07.12 AC4]
- [ ] On the other recipe, "…", Supprimer la recette. The list opens with the banner and the tile gone. "Annuler" brings it back. [CPT-07.12 AC4, AC2]
- [ ] Press the bin of a step and quit the application with the banner open. Open it again: the step is still there. [CPT-07.12 AC3]

## 7. Activity

- [ ] Create an article (example: `Beurre doux exemple`, an ingredient in grams), then open Activité. The first line, under Aujourd'hui, says `Ce poste a créé l'article Beurre doux exemple` with the badge of a person. The chips are `Tout` and `Ce poste`. Take the screenshot. [CPT-09.6 AC3]
- [ ] Change a time of a step, then read its line on Activité. Decide: should the journal say a duration (`1500 min`) as the steps do? [CPT-23.10 open point]

## 8. Export and import

- [ ] Open the menu Fichier. Its first item is "Exporter les données…". Take a screenshot of the open menu. [CPT-21.1 AC4]
- [ ] Choose it. The save dialog of macOS is titled "Exporter les données", offers the name `Comptoir <today>.comptoir` and the kind "Données de Comptoir". Take a screenshot. [CPT-21.1 AC4]
- [ ] Go to `/tmp` (⌘⇧G) and save. A dialog says "Les données sont exportées." and "Le fichier est enregistré :" with the path. Take a screenshot. [CPT-21.1 AC4]
- [ ] In a terminal: `ls -l /tmp/Comptoir\ *.comptoir`, then `sqlite3 -readonly /tmp/Comptoir\ *.comptoir "SELECT * FROM export; SELECT count(*) FROM _sqlx_migrations;"`, then `ls -a /tmp | grep partial`. The file is `-rw-------`, the table has one row `1|1|0.0.0|<time, UTC>|<station>`, the count of migrations shows, and no `.partial` file is left. [CPT-21.1 AC4]
- [ ] On an empty station (a new folder, or a new account), open Fichier: "Importer des données…" follows "Exporter les données…". Choose it. The open dialog is titled "Importer des données" and shows the `.comptoir` files. Take a screenshot. [CPT-21.2 AC5]
- [ ] Choose a text file renamed `.comptoir`. A dialog titled "Ce fichier n'a pas été importé." says why and "Tes données n'ont pas changé.". Take a screenshot. [CPT-21.2 AC5]
- [ ] Choose the export of the first station (an article and a recipe). The window reloads and shows its article, its recipe and its cost, and Activité shows its entries. Take a screenshot. Everything is as it was. [CPT-21.2 AC5, CPT-21.2 human test]
- [ ] On a station that has data (another article and a recipe), choose Fichier, Importer des données… and the same export. A dialog titled "Remplacer les données de ce poste ?" says "1 article, 1 recette et" the number of modifications Activité lists, with "Annuler" as the default button (accent colour) and "Remplacer" beside it. Take a screenshot. [CPT-21.3 AC]
- [ ] Press Return. Nothing changes, the window does not reload, and the data folder holds no `comptoir.db.bak-import-…`. Try Escape too and note whether it cancels. [CPT-21.3 AC]
- [ ] Import again and choose "Remplacer". The window reloads on the article of the export, and the data folder holds `comptoir.db.bak-import-<today>`, readable by its owner alone (`ls -l` on the folder). On the installed app the folder is `~/Library/Application Support/com.bramvanosta.comptoir/`. [CPT-21.3 AC]

## 9. Keyboard and VoiceOver

- [ ] System Settings, Keyboard, "Keyboard navigation" off (its default). In the application, Tab reaches every button. [CPT-23.14, CPT-23.11]
- [ ] In Safari, with the same setting, open the gallery (`pnpm gallery`). Tab reaches the buttons of the gallery. [CPT-23.11]
- [ ] System Settings, Appearance, "Show scroll bars: Always". Open a dialog on a long page. The page behind it neither moves nor scrolls. [CPT-23.12]
- [ ] VoiceOver on (⌘F5). On a recipe with three steps, Tab to the handle of the last step and press Arrow Up twice. It goes first, the numbers follow, VoiceOver says `Étape déplacée, c'est maintenant l'étape 1.`, and the focus stays on its handle. Press Arrow Down: it goes second and the focus is still on its handle. [CPT-07.9 AC4]
- [ ] VoiceOver on. Press a bin. VoiceOver says the message of the banner. [CPT-07.12 AC2]

## 10. The Intel Mac on High Sierra (CPT-23.18)

On the Intel Mac, macOS 10.13.

- [ ] Safari, About Safari: it is 13.1.2. Take a screenshot with About This Mac showing macOS 10.13. [CPT-23.18 AC4]
- [ ] Install the DMG of the release (or the universal `.app` from `pnpm tauri build --target universal-apple-darwin --bundles app`). It opens without a warning from Gatekeeper. [CPT-18.6 human test]
- [ ] Debug build (`pnpm tauri build --debug`) with a data folder of its own: read the user agent of the webview in the inspector. It is the WebKit of Safari 13.1.2. Write it down. [CPT-23.18 AC4]
- [ ] Open the About window of the application. It shows its version. Take a screenshot. [CPT-23.18 AC4]
- [ ] Go through each screen and take a screenshot of each: the articles, an article's page and its prices, the suppliers, the recipes, a recipe's page with its components and steps, the creation of an article and of a recipe, the Activité page. Each shows and works as on the Mac with Apple Silicon. [CPT-23.18 AC4]
- [ ] In a field that proposes (the adder of components), the menu, the select, a dialog and a popover: each opens, moves with the arrows, closes with Escape. [CPT-23.11 to CPT-23.14, CPT-23.18 AC4]
- [ ] Fichier, Exporter les données…. The export writes its file. [CPT-23.18 AC4]
- [ ] Update from the dialog of the application, as in section 1, on this Mac. The universal archive installs and the data is intact. [CPT-18.8 human test]

## 11. The assistant in Claude Desktop (CPT-20.2)

Last, on the installed app with its data (the example data cannot be loaded there: use the station of the earlier sections, or an import).

- [ ] Inspect the bundle: `Contents/MacOS/comptoir-mcp` is there, and `codesign --verify --strict --verbose` on it passes. [CPT-20.2 AC1]
- [ ] Add Comptoir to Claude Desktop as `docs/mcp-tools.md` says (the entry of `claude_desktop_config.json` with the path of the installed binary), then quit and open Claude Desktop again. The server is listed with its tools. [CPT-20.2 human test]
- [ ] Ask the assistant for the material cost of a recipe of the station and what is missing in it. The answer matches the screen. [CPT-20.2 human test]
- [ ] Have it create a recipe with two ingredients, a nested recipe and a step. [CPT-20.2 human test]
- [ ] Have it change a purchase price. [CPT-20.2 human test]
- [ ] In the application, find the recipe and the new cost. [CPT-20.2 human test]
- [ ] On Activité, find the changes under the name of the assistant, with the badge of an assistant. [CPT-20.2 human test]
- [ ] Remove the entry of the configuration, restart Claude Desktop. The assistant no longer reaches Comptoir. [CPT-20.2 AC2]
