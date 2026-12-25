import { PRODUCT_NAME } from "../product-name.ts";

/**
 * Every text of the interface, in French. A component reads a text by its key, through
 * `useTranslation` of react-i18next: a key this catalog does not hold fails the type check. A text
 * that counts has one key per plural form of French (`_one` for 0 and 1, `_other` above), which
 * `t` chooses from its `count`. A colon keeps the narrow space of French typography before it,
 * one that never breaks (`\u202f`), so that no line starts with the colon.
 */
export const catalog = {
  productName: PRODUCT_NAME,
  navigation: {
    name: "Navigation",
    skipToContent: "Aller au contenu",
    back: "Précédent",
    forward: "Suivant",
    recipes: "Recettes",
    purchasing: "Achats",
    profitability: "Rentabilité",
    forecast: "Prévisionnel",
    activity: "Activité",
  },
  // "Aller à" (⌘K), its palette over the content (CPT-25.25).
  goTo: {
    label: "Aller à",
    field: "Chercher une recette, une catégorie, un article ou une commande",
    close: "Échap",
    open: "Ouvrir",
    choose: "↑ ↓ pour choisir",
    opens: "⏎ pour ouvrir",
    found_one: "{{count}} résultat",
    found_other: "{{count}} résultats",
    none: "Aucun résultat",
    failed: "La recherche n'a pas pu se faire. Réessaie dans un instant.",
    settingsFailed: "Les réglages n'ont pas pu s'ouvrir. Réessaie dans un instant.",
    exportFailed: "L'export n'a pas pu commencer. Réessaie dans un instant.",
    importFailed: "L'import n'a pas pu commencer. Réessaie dans un instant.",
  },
  notFound: {
    title: "Page introuvable",
    home: "Revenir à l'accueil",
  },
  // The grid of the catalogue a badge opens, which changes the icon of a recipe or an article
  // (CPT-25.24).
  icons: {
    ofTheRecipe: "Icône de la recette",
    ofTheArticle: "Icône de l'article",
    ofTheAppliance: "Icône de l'appareil",
    // The name of the badge, which shows the icon alone: `Icône : Tartelette`.
    badge: "Icône\u202f: {{name}}",
    search: "Chercher une icône",
    grid: "Icônes",
    // The bar under the grid, the icon of each group of the catalogue, which goes to it.
    groups: "Groupes d'icônes",
    nothingFound: "Aucune icône ne correspond.",
  },
  // The banner of a removal, written at once, whose "Annuler" brings the thing back from the
  // change journal (CPT-07.12, decisions.md, "A deletion written at once, undone from the
  // journal"), and what is said when it could not come back: the reason is the core's sentence.
  removal: {
    undo: "Annuler",
    close: "Fermer",
    notBack: "La suppression n'a pas été annulée. {{why}}",
    unreachable: `${PRODUCT_NAME} ne répond pas. Réessaie dans un instant.`,
    failed: "Ce n'est pas de ton fait.",
    // The sheet of a deletion refused closes with it.
    ok: "OK",
  },
  listing: {
    retry: "Réessayer",
  },
  articleType: {
    ingredient: "Ingrédient",
    packaging: "Emballage",
    resold_as_it_is: "Revendu tel quel",
  },
  // The unit a unit price is an amount of.
  perUnit: {
    gram: "{{amount}} / g",
    kilogram: "{{amount}} / kg",
    millilitre: "{{amount}} / ml",
    litre: "{{amount}} / l",
    piece: "{{amount}} / pièce",
  },
  recipes: {
    title: "Recettes",
    list: {
      // The subtitle of the toolbar with no recipe at all.
      none: "Aucune recette",
      withoutCategory: "Sans catégorie",
      // The group of the recipes to look at on the channel shown, first (CPT-14.4).
      toLookAt: "À regarder",
      // The pop-up of the channel the margins are on, and its name for assistive technology.
      marginOn: "Marge sur",
      marginOnChannel: "Marge sur {{name}}",
      // The table under the cards of a category whose recipes all yield one cup (CPT-14.14).
      cups: {
        title: "Ce qu'il y a dans une tasse",
        drink: "Boisson",
        material: "Matière",
        work: "Travail",
        fullCost: "Coût complet",
        price: "Prix TTC",
        rate: "Taux de marque",
      },
      // A station without a channel (Q-1104).
      noChannel:
        "Pas encore de canal de vente\u202f: les marges s'affichent dès qu'une recette a un prix sur un canal.",
      createAChannel: "Créer un canal",
      loadFailed: "Les recettes n'ont pas pu être chargées.",
      notLoaded: "Les recettes n'ont pas pu être chargées",
      search: "Chercher une recette",
      noMatch: "Aucune recette ne correspond.",
      // The right click on a card, "Changer de catégorie", when the change did not go through.
      notMoved: "La recette «\u202f{{name}}\u202f» n'a pas changé de catégorie. {{why}}",
      newRecipe: "Nouvelle recette",
      // The menu of Nouvelle recette, while the reading of a photo is on (CPT-24.8, CPT-25.23).
      emptyRecipe: "Recette vide",
      fromAPhoto: "Depuis une photo",
      // The first launch, with no recipe at all.
      empty: {
        title: "Pas encore de recette",
        text: "Une recette prend son coût dans les prix des articles que tu achètes. Le plus simple est de commencer par eux, ou de reprendre les données d'un autre poste.",
        import: "Importer des données",
        importFailed: "L'import n'a pas pu commencer. Réessaie dans un instant.",
        steps: "Par où commencer",
        venue: "Le nom de ton établissement",
        venueWhere: "Réglages, Établissement",
        openSettings: "Ouvrir les Réglages",
        settingsNotOpened: "Réglages n'a pas pu s'ouvrir. Réessaie dans un instant.",
        articles: "Les articles et leurs prix",
        articlesWhere: "Achats, Articles",
        start: "Commencer",
      },
    },
    // A new recipe from the photo of its sheet (CPT-24.8).
    photo: {
      title: "Nouvelle recette depuis une photo",
      cancel: "Annuler",
      drop: "Dépose la photo de la fiche",
      dropHint: "Ou colle-la avec ⌘V. Une page par photo, en JPEG, PNG, HEIC ou WebP.",
      choose: "Choisir une photo",
      airDrop: "Prise avec l'iPhone\u202f: envoie-la au Mac par AirDrop, puis dépose-la ici.",
      leaves: `La photo et les noms de tes articles partent chez Anthropic pour la lecture. ${PRODUCT_NAME} ne garde pas la photo.`,
      photo: "La photo de la fiche",
      pasted: "Photo collée",
      reading: "Lecture de la fiche",
      readingHint:
        "Une demi-minute environ. Tu peux continuer ailleurs, le brouillon t'attend ici.",
      retry: "Réessayer",
      another: "Choisir une autre photo",
      unreachable: `${PRODUCT_NAME} ne répond pas. Réessaie dans un instant.`,
      changePhoto: "Changer de photo",
      // The draft of the recipe read, which the person checks before it is created (CPT-24.9).
      draft: {
        subtitle: "Relis avant de créer.",
        create: "Créer la recette",
        creating: "Création en cours",
        // The count of the lines to review, written by the core, ended as a sentence.
        toReviewLeft: "{{left}}.",
        toReviewHint: "Corrige-les ou laisse-les\u202f: une ligne laissée n'est pas ajoutée.",
        name: "Nom",
        category: "Catégorie",
        noCategory: "Sans catégorie",
        // The labels of the parts of the draft, with how many lines and steps it holds.
        components: "Composants, {{count}}",
        // After the name of a line, its note as it was read: `Beurre doux, fondu`.
        note: ", {{note}}",
        newArticle: "à créer",
        // The category the reading proposes when the station has none of its name.
        newCategory: "à créer",
        // The name of the mark before what the reading proposed in the place of what the sheet
        // writes, for assistive technology.
        interpreted: "Interprété par l'IA",
        illegible: "Ligne illisible",
        change: "Changer l'article de la ligne {{name}}",
        search: "Article ou recette de la ligne",
        quantity: "Quantité de {{name}}",
        leaveLine: "Laisser la ligne {{name}}",
        takeBack: "Reprendre",
        takeBackLine: "Reprendre la ligne {{name}}",
        left: "Laissée\u202f: pas ajoutée.",
        steps: "Étapes, {{count}}",
        // Between the times of a step, a time of work and one of an appliance.
        timesSeparator: ", ",
        noTime: "Aucun temps",
        // The appliance of a step the venue does not have (CPT-11.11), and the menu its name opens.
        noApplianceOfThatName: "aucun appareil de ce nom",
        applianceOfTheStep: "Appareil de l'étape\u202f: {{appliance}}",
        createAppliance: "Créer l'appareil «\u202f{{name}}\u202f»",
        keepName: "Garder «\u202f{{name}}\u202f» sans appareil",
        appliancesSaid:
          "Les appareils lus sont ceux de l'établissement. Un nom qu'il n'a pas reste sur l'étape\u202f: son énergie ne sera pas comptée tant qu'il n'est relié à aucun appareil.",
        // The unit after the quantity of a line, as the mockup writes it.
        unit: {
          gram: "g",
          kilogram: "kg",
          millilitre: "ml",
          litre: "l",
          piece: "pièces",
        },
        quantityMissing: "Tape la quantité, comme 250 ou 1,5.",
        quantityRefused: "Tape une quantité au-dessus de zéro, comme 250 ou 1,5.",
        contentRefused: "Choisis l'article ou la recette de cette ligne.",
        noteRefused:
          "La note lue sur cette ligne est trop longue\u202f: laisse la ligne, puis ajoute-la sur la page de la recette.",
        stepRefused:
          "Une étape lue n'est pas acceptée\u202f: crée la recette à la main, ou réessaie avec une autre photo.",
      },
    },
    creation: {
      title: "Nouvelle recette",
      text: "Son nom et ce qu'elle donne.",
      name: "Nom",
      create: "Créer la recette",
      creating: "Création en cours",
      cancel: "Annuler",
      nameMissing: "Écris le nom de la recette.",
      nameRefused: "Écris un nom d'une ligne, de 120 caractères au plus.",
      nameUsed: "Ce nom est déjà celui de la recette «\u202f{{name}}\u202f».",
      nameUsedByAnother: "Ce nom est déjà celui d'une autre recette.",
      unreachable: `${PRODUCT_NAME} ne répond pas. Vérifie ta connexion à Internet, puis réessaie.`,
      unexpected:
        "La création n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
    },
    // The yield of a recipe, typed when it is created and changed on its page.
    yield: {
      quantity: "Rendement",
      unit: "Unité",
      noun: "Nom d'une pièce",
      nounHint: "Au pluriel, comme parts ou entremets.",
      // What a piece of a new recipe is called until the person writes another noun.
      firstNoun: "pièces",
      quantityMissing: "Écris ce que donne la recette, comme 12 ou 1,5.",
      quantityRefused: "Écris un nombre plus grand que zéro, comme 12 ou 1,5.",
      nounMissing: "Écris comment s'appelle une pièce, comme parts.",
      nounRefused: "Écris un nom d'une ligne, de 40 caractères au plus.",
      // What a piece weighs after baking, typed for a yield in pieces (CPT-26.23, mockup M1), in
      // the unit its field holds it in.
      weightAfterBaking: "Poids d'une pièce après cuisson",
      weightAfterBakingHint:
        "Pèse une pièce cuite, une fois. Les valeurs pour 100 g en ont besoin.",
      weightAfterBakingRefused:
        "Écris un poids plus grand que zéro, comme 70 ou 1,5, ou vide le champ.",
      gram: "g",
      kilogram: "kg",
      // The mark of a recipe without nutrition values (CPT-26.23, mockup M13).
      withoutValues: "Sans valeurs nutritionnelles",
      withoutValuesHint:
        "Pour une infusion, dont les valeurs ne se tirent pas des feuilles : ses allergènes seuls, sur l'onglet Étiquette et les étiquettes.",
    },
    // The steps of a recipe on its page in editing (CPT-07.9), their numbers, their times and the
    // totals of the heading written by the core.
    steps: {
      title: "Étapes",
      none: "Aucune étape pour l'instant.",
      list: "Étapes de la recette",
      text: "Texte de l'étape {{number}}",
      move: "Déplacer l'étape {{number}}",
      moveHint: "Flèche haut ou bas pour la déplacer d'une place.",
      // Said once a step moved, its number the core's: `Étape déplacée, c'est maintenant l'étape 1.`
      moved: "Étape déplacée, c'est maintenant l'étape {{number}}.",
      alreadyFirst: "C'est déjà la première étape.",
      alreadyLast: "C'est déjà la dernière étape.",
      remove: "Supprimer l'étape {{number}}",
      // The banner of a step removed, its number the core's, and what is said when the removal did
      // not go through.
      removed: "Étape {{number}} supprimée.",
      notRemoved: "L'étape {{number}} n'a pas été supprimée. {{why}}",
      add: "Ajouter une étape",
      // The keys of "Ajouter une étape" in the menus (P-4).
      addKeys: "⇧⌘E",
      // Before the pills of the times of a step, unseen: what the button that changes them says.
      timesOf: "Temps de l'étape {{number}}\u202f:",
      addTime: "Ajouter un temps",
      // The pills of a step: `Travail 15 min`, `Four 25 min`, `Repos 2 h`.
      working: "Travail {{time}}",
      appliance: "{{name}} {{time}}",
      resting: "Repos {{time}}",
      timesTitle: "Temps de l'étape {{number}}",
      workingTime: "Travail",
      applianceAndTime: "Appareil et durée",
      applianceTime: "Durée de l'appareil",
      restingTime: "Repos",
      // What a time is counted in, after its minutes, as the mockup writes it.
      minutes: "min",
      timesHint: "Laisse un temps vide pour le retirer, la durée de l'appareil avec lui.",
      // The pop-up of the appliance of a step (CPT-11.7), and the popover it opens.
      applianceOf: "Appareil de l'étape {{number}}\u202f: {{name}}",
      noAppliance: "Aucun appareil",
      chooser: "Appareil de l'étape {{number}}",
      search: "Chercher ou créer un appareil",
      appliances: "Appareils de l'établissement",
      // An appliance of the venue in the list, its power and its utilisation as the core writes them.
      applianceDetail: "{{power}}, {{utilisation}} d'utilisation",
      chosen: "choisi",
      create: "Créer l'appareil «\u202f{{name}}\u202f»",
      createDetail: "Aucun appareil de ce nom",
      chooseHint: "↑ ↓ pour choisir",
      keepHint: "⏎ pour retenir",
      // How many appliances the list holds, said as it changes.
      found_zero: "Aucun appareil de ce nom.",
      found_one: "1 appareil.",
      found_other: "{{count}} appareils.",
      // The callout of a step whose appliance is a name the venue does not have.
      chooseAppliance: "Choisir l'appareil",
      save: "Enregistrer",
      saving: "Enregistrement en cours",
      cancel: "Annuler",
      textMissing: "Écris le texte de l'étape.",
      textRefused: "Écris un texte de 2\u202f000 caractères au plus, sans tabulation.",
      timeRefused: "Écris un nombre entier de minutes, de 1 à 43\u202f200, comme 15 ou 120.",
      applianceMissing: "Choisis l'appareil de cette durée.",
      applianceTimeMissing: "Écris le temps de l'appareil, en minutes.",
      applianceRefused: "Écris un nom d'une ligne, de 120 caractères au plus.",
      unknown: "Cette étape n'existe plus. Recharge la page pour la voir à jour.",
    },
    // The two modes of the page of a recipe (CPT-07.7): its technical sheet, to read and to print,
    // and its editing.
    mode: {
      name: "Mode de la recette",
      sheet: "Fiche technique",
      editing: "Édition",
      label: "Étiquette",
    },
    // The technical sheet of a recipe and its printed page (CPT-07.7), every count, quantity,
    // time and day written by the core.
    sheet: {
      print: "Imprimer",
      bases: "Bases à préparer",
      ingredients: "À peser",
      method: "Déroulé",
      seeItsSheet: "Voir sa fiche",
      // The subtitle of the toolbar, the category then the batch: `Tartes et flans, 12 pièces par
      // fournée`; a recipe in no category says its batch alone (`recipes.page.batch`).
      subtitle: "{{category}}, {{batch}} par fournée",
      noComponent: "Aucun composant pour l'instant.",
      noStep: "Aucune étape pour l'instant.",
      // The foot of the printed page, the day written by the core: `Fiche du 30 nov. 2026`.
      printedOn: "Fiche du {{day}}",
      printedOnAt: "{{venue}}, fiche du {{day}}",
      // The allergens and the values in the narrow column, and their two details (CPT-26.7,
      // `AL-fiche`, `AL-detail-allergenes`, `AL-detail-valeurs`): every count, tag, figure and
      // sentence is the core's.
      facts: {
        allergens: "Allergènes",
        values: "Valeurs",
        detail: "Détail",
        mayContain: "Peut contenir",
        toType: "Saisir",
        close: "Fermer",
        allergensTitle: "Allergènes",
        valuesTitle: "Valeurs nutritionnelles",
        // The quantity of a component that counts for nothing, then why: `1 pièce, valeurs pas
        // saisies`.
        quantityAndWhy: "{{quantity}}, {{why}}",
      },
    },
    // The tab Étiquette of a recipe (CPT-26.9): every count, figure and sentence written by the
    // core, the headings here.
    label: {
      allergens: "Allergènes",
      mayContain: "Peut contenir",
      values: "Valeurs",
      valuesTitle: "Valeurs nutritionnelles",
      // Opens the yield's form in Édition, where a recipe is marked without nutrition values.
      modify: "Modifier",
      inspector: "Inspecteur de l'étiquette",
      productLabel: "Étiquette produit",
      incomplete: "Incomplet",
      notContained: "Ne contient pas",
    },
    // The sheet "Imprimer" of the tab Étiquette (CPT-26.10): the poster of the allergens, its page
    // and what it prints of the recipe written by the core.
    print: {
      open: "Imprimer",
      title: "Imprimer",
      format: "Format",
      poster: "Affiche",
      preview: "Aperçu de l'affiche de {{name}}",
      previewMissing: "L'aperçu de la page n'a pas pu être dessiné.",
      printer: "Imprimante",
      noPrinter: "Aucune imprimante n'est installée sur ce Mac.",
      copies: "Copies",
      copiesShown: "{{count}}",
      fewerCopies: "Une copie de moins",
      moreCopies: "Une copie de plus",
      colour: "Couleur",
      inColour: "Couleur",
      blackAndWhite: "Noir et blanc",
      cancel: "Annuler",
      save: "Enregistrer en PDF",
      saving: "Enregistrement…",
      print: "Imprimer",
      printing: "Impression…",
      loadFailed: "L'affiche n'a pas pu être écrite.",
      printFailed: "L'affiche n'a pas pu être imprimée.",
      saveFailed: "L'affiche n'a pas pu être enregistrée.",
      // The format "Étiquettes vitrine" (CPT-26.11): its count, its sheets and what its labels
      // print of a recipe incomplete written by the core.
      windowLabels: "Étiquettes vitrine",
      labelsPreview: "Aperçu de la feuille {{sheet}} des étiquettes vitrine",
      sheetAt: "Feuille {{sheet}} sur {{sheets}}",
      previousSheet: "Feuille précédente",
      nextSheet: "Feuille suivante",
      onTheSheet: "Sur la feuille",
      // The stepper of a recipe on the sheet: `Étiquettes de Flan vanille`.
      labelsOf: "Étiquettes de {{name}}",
      labelsShown: "{{count}}",
      fewerLabels: "Une étiquette de moins",
      moreLabels: "Une étiquette de plus",
      addRecipe: "Ajouter une recette",
      searchRecipe: "Chercher une recette",
      recipesFound: "Recettes",
      recipesFailed: "Les recettes n'ont pas pu être lues.",
      sheets: "Feuilles",
      fewerSheets: "Une feuille de moins",
      moreSheets: "Une feuille de plus",
      labelsLoadFailed: "Les étiquettes n'ont pas pu être écrites.",
      labelsPrintFailed: "Les étiquettes n'ont pas pu être imprimées.",
      labelsSaveFailed: "Les étiquettes n'ont pas pu être enregistrées.",
      // The format "Étiquettes produit" (CPT-26.12): the day the batch was made, and the sheet
      // drawn, what the core writes of each recipe beside it.
      productLabels: "Étiquettes produit",
      productLabelsPreview: "Aperçu de la feuille {{sheet}} des étiquettes produit",
      made: "Fait le",
      madeMissing: "Écris le jour où les produits ont été faits.",
      madeUnread: "Écris le jour comme 30 nov. 2026, 30/11/2026 ou 30/11.",
    },
    // The format "Fiche technique" of the sheet "Imprimer", from the technical sheet (CPT-26.13).
    printedSheet: {
      format: "Fiche technique",
      preview: "Aperçu de la fiche technique de {{name}}",
      loadFailed: "La fiche technique n'a pas pu être écrite.",
      printFailed: "La fiche technique n'a pas pu être imprimée.",
      saveFailed: "La fiche technique n'a pas pu être enregistrée.",
    },
    // The chip of the category of a recipe and its popover: the choice of a category.
    category: {
      title: "Catégorie de la recette",
      // The name of the chip, which shows the category alone: `Catégorie : Tartes et flans`.
      chip: "Catégorie\u202f: {{name}}",
      list: "Catégories",
      move: "Déplacer {{name}}",
      moveHint: "Flèche haut ou bas pour la déplacer d'une place.",
      // Said once a category moved: `Biscuits, place 1 sur 3`.
      moved: "{{name}}, place {{position}} sur {{count}}",
      alreadyFirst: "{{name}} est déjà la première.",
      alreadyLast: "{{name}} est déjà la dernière.",
      createdNotChosen:
        "La catégorie «\u202f{{name}}\u202f» est créée, mais la recette n'a pas pu y être mise. Choisis-la dans la liste pour réessayer.",
      rename: "Renommer {{name}}",
      name: "Nouveau nom de {{name}}",
      new: "Nouvelle catégorie",
      nameLabel: "Nom",
      colour: "Couleur",
      icon: "Icône",
      // The last of the icons offered, which opens the whole catalogue under them.
      everyIcon: "Toutes les icônes",
      iconsOfTheName: "Proposées d'après le nom.",
      create: "Créer",
      creating: "Création en cours",
      nameMissing: "Écris le nom de la catégorie.",
      nameRefused: "Écris un nom d'une ligne, de 120 caractères au plus.",
      nameUsed: "Ce nom est déjà celui de la catégorie «\u202f{{name}}\u202f».",
      nameUsedByAnother: "Ce nom est déjà celui d'une autre catégorie.",
      colours: {
        amber: "Ambre",
        gold: "Or",
        copper: "Cuivre",
        rose: "Rose",
        lavender: "Lavande",
        green: "Vert",
        blue: "Bleu",
        slate: "Ardoise",
      },
      unknown: "Cette catégorie n'existe plus\u202f: recharge la page pour voir les autres.",
    },
    page: {
      name: "Nom de la recette",
      // After the batch on the technical sheet: `12 pièces par fournée`.
      perBatch: "par fournée",
      // The yield in the subtitle, which opens its form: `12 pièces par fournée`.
      batch: "{{batch}} par fournée",
      batchName: "Rendement\u202f: {{batch}} par fournée",
      inspector: "Inspecteur de la recette",
      yieldTitle: "Rendement de la recette",
      // The dimension the yield of a recipe keeps while other recipes hold it.
      yieldKeeps: {
        gram: "Cette recette est dans {{uses}}\u202f: son rendement reste une masse, en grammes ou en kilogrammes.",
        kilogram:
          "Cette recette est dans {{uses}}\u202f: son rendement reste une masse, en grammes ou en kilogrammes.",
        millilitre:
          "Cette recette est dans {{uses}}\u202f: son rendement reste un volume, en millilitres ou en litres.",
        litre:
          "Cette recette est dans {{uses}}\u202f: son rendement reste un volume, en millilitres ou en litres.",
        piece: "Cette recette est dans {{uses}}\u202f: son rendement reste en pièces.",
      },
      save: "Enregistrer",
      cancel: "Annuler",
      saving: "Enregistrement en cours",
      loadFailed: "La recette n'a pas pu être chargée.",
      unknown: "Recette introuvable",
      unknownExplanation: "Cette recette n'existe pas, ou plus.",
      backToRecipes: "Revenir aux recettes",
      components: "Composants",
      // After the count of the components, those pinned on an offer: `5, dont 2 sur une offre
      // choisie`. The words stay the same whatever the count.
      pinnedOnAnOffer: ", dont {{count}} sur une offre choisie",
      // After the count of the components, those that hold a price grown old.
      withAnOldPrice: ", dont {{count}} avec un prix ancien",
      // At the end of the heading of the components, the total weight of their ingredients as the
      // core writes it: `Poids total 1,24 kg`, `Poids total 850 g, sans 1 composant`.
      ingredientsWeight: "Poids total {{weight}}",
      // On the line of an ingredient whose price grew old, and of a recipe that holds some:
      // `Ingrédient, prix du 28 juil.`, `Recette, Bases, 1 prix ancien`.
      priceOf: "prix du {{day}}",
      afterTheBatch: ", {{said}}",
      oldPrices_one: "{{count}} prix ancien",
      oldPrices_other: "{{count}} prix anciens",
      noComponent: "Aucun composant pour l'instant.",
      nestedRecipe: "Recette",
      // A nested recipe in a category: `Recette, Bases`.
      nestedRecipeIn: "Recette, {{category}}",
      note: "Note de {{name}}",
      notePlaceholder: "ajouter une note",
      // Between the name of a line and its note: `Beurre doux, pour les moules`.
      noteSeparator: ",",
      noteRefused: "Écris une note d'une ligne, de 120 caractères au plus.",
      quantity: "Quantité de {{name}}",
      quantityRefused: "Écris un nombre plus grand que zéro, comme 20 ou 1,5.",
      less: "Diminuer la quantité de {{name}}",
      more: "Augmenter la quantité de {{name}}",
      // The loss of an ingredient, in the line of what it is: `Ingrédient, 60 % de perte`.
      loss: "Perte de {{name}}, en pourcentage",
      lossBefore: ", ",
      lossAfter: "% de perte",
      lossPlaceholder: "0",
      lossRefused: "Écris un pourcentage d'au moins 0 et de moins de 100, comme 20.",
      offerRefused: "Cette offre n'est plus une offre de l'article. Choisis-en une autre.",
      onDemandRefused: "Ce choix n'a pas été gardé. Réessaie depuis le menu de la ligne.",
      // The offer a line is costed at, in the line of what it is: `Ingrédient, offre retenue`.
      offer: {
        before: ", ",
        preferredShort: "offre retenue",
        chosen: "offre choisie",
        supplierWithoutPrice: "{{supplier}}, sans prix",
        name: "Offre de {{name}} : {{offer}}",
        preferred: "L'offre retenue de l'article",
        today: "{{supplier}} aujourd'hui",
        named: "{{supplier}}, {{pack}}",
        withoutPrice: "sans prix",
      },
      // What a line of an article with variants asks for (J of the acceptance of 0.1.0-rc.5): any
      // variant, a variant, or an offer of one, in a popover from its subtitle.
      variant: {
        any: "toute variante",
        // A variant asked for whose preferred offer has no price, or that has no offer.
        withoutPrice: "{{variant}}, sans prix",
        withoutOffer: "{{variant}}, aucune offre",
        name: "Variante de {{name}}\u202f: {{asked}}",
        title: "{{name}} de cette ligne",
        variant: "Variante",
        offer: "Offre",
        // The pop-ups, named with what they show: `Variante : 70 %`.
        variantChosen: "Variante\u202f: {{chosen}}",
        offerChosen: "Offre\u202f: {{chosen}}",
        anyVariant: "Toute variante",
        anyDetail: "l'offre retenue de l'article",
        noOffer: "aucune offre",
        preferredOfTheVariant: "La retenue de la variante",
        preferredOfTheArticle: "La retenue de l'article",
        // What any variant costs: `Toute variante : l'offre retenue de l'article, aujourd'hui 64 %
        // chez Supermarché exemple, 13,95 € / kg.`.
        anyToday:
          "Toute variante\u202f: l'offre retenue de l'article, aujourd'hui {{variant}} chez {{supplier}}, {{price}}.",
        apply: "Appliquer",
        cancel: "Annuler",
      },
      remove: "Retirer {{name}} de la recette",
      // The banner of a component removed, and what is said when the removal did not go through.
      removed: "{{name}} retiré de la recette",
      notRemoved: "Le composant «\u202f{{name}}\u202f» n'a pas été retiré. {{why}}",
      // The menu "…" of the recipe (CPT-07.12).
      actions: "Autres actions",
      duplicate: "Dupliquer",
      delete: "Supprimer la recette",
      // The recipes that hold it, joined by the core: `« Tarte exemple » et « Flan exemple »`.
      inUse: "Cette recette ne peut pas être supprimée tant qu'elle est utilisée dans {{uses}}.",
      deleted: "Recette supprimée\u202f: {{name}}.",
      notDeleted: "La recette «\u202f{{name}}\u202f» n'a pas été supprimée. {{why}}",
      usedNow: "Elle est utilisée dans {{uses}}.",
      // The cost of a line without a price, as Prune A's row says it (G-rc5-8, CPT-14.3).
      withoutPrice: "manque",
      withoutConversion: "Sans conversion",
      // What "Sans conversion" opens: the conversions of the article, the weight of a litre of
      // water suggested, to be checked.
      missingWeight: {
        name: "Sans conversion, donner le poids de {{name}}",
        title: "Conversions de {{name}}",
        usualLitre: "1000 pour l'eau, à vérifier",
      },
      // "Par canal" (CPT-14.7): every figure and sentence of a margin is the core's; these are
      // the names of its lines, its buttons and the sheet that sells the recipe on a channel.
      channels: {
        title: "Par canal",
        grid: "Canaux de la recette",
        sellingPrice: "Prix de vente TTC",
        sellingPriceWithoutVat: "Prix de vente",
        vat: "TVA",
        vatMissing: "manquante",
        priceExcludingTax: "Prix hors taxes",
        recipeCost: "Coût de la recette",
        packaging: "Emballage",
        flatAmount: "Forfait du canal",
        fullCost: "Coût complet",
        margin: "Marge",
        rate: "Taux de marque",
        // What the bar says to assistive technology: `Taux de marque 40,3 %, objectif 40 %`.
        bar: "Taux de marque {{rate}}",
        barWithTarget: "Taux de marque {{rate}}, {{target}}",
        // The carousel of the channels the recipe is sold on, two cards at once (CPT-43): where it
        // stands, `1 et 2 sur 3`, and its arrows.
        shownAt: "{{first}} et {{second}} sur {{count}}",
        previous: "Canaux précédents",
        next: "Canaux suivants",
        // The channels it is not sold on, on one line under the cards: `Pas vendue en Événement.`,
        // the names joined as French joins them: `Commande, Marché et Événement`.
        unsold: "Pas vendue en {{channels}}.",
        namesAnd: "{{names}} et {{last}}",
        namesComma: "{{names}}, {{next}}",
        givePrice: "Lui donner un prix",
        givePriceOn: "Lui donner un prix en {{name}}",
        change: "Changer la vente sur {{name}}",
        sheetTitle: "Vendre sur {{name}}",
        // Under the title of the sheet: `Tartelette exemple, objectif 40 %`.
        sheetText: "{{name}}, {{target}}",
        perPiece: "Par pièce",
        quantityRefused: "Écris un nombre plus grand que zéro, comme 1 ou 2.",
        cancel: "Annuler",
        sell: "Vendre sur {{name}}",
        save: "Enregistrer",
        sending: "Enregistrement",
      },
      // The full cost beside the components (CPT-14.3): its figures and its sentences are the
      // core's; these are its headings and its buttons.
      cost: {
        title: "Coût de revient complet",
        // The title of an incomplete cost, and what follows it.
        incompleteTitle: "Coût de revient",
        incomplete: "incomplet",
        // The parts an incomplete cost already counts.
        counted: "Ce qui est déjà compté",
        // Under the total, what opens the parts the cost leaves out.
        leftOut_one: "{{count}} partie hors du coût",
        leftOut_other: "{{count}} parties hors du coût",
        missing: "Ce qui manque au coût",
        // On the line of each article the cost misses, which opens its page.
        givePrice: "Donner un prix",
        givePriceTo: "Donner un prix à {{name}}",
        // On the line of a step whose appliance is a name the venue does not have.
        link: "Relier",
        linkName: "Relier {{name}} à un appareil",
        // On the line of a setting of the venue missing.
        typeSetting: "Le saisir",
        typeSettingNamed: "Le saisir : {{name}}",
        // The prices the cost is costed at that grew old, each opening its article.
        oldPrices: "Prix anciens",
        oldPriceThrough: "{{name}}, dans {{through}}",
        oldPriceAge_one: "du {{day}}, il y a {{count}} jour",
        oldPriceAge_other: "du {{day}}, il y a {{count}} jours",
        takePrice: "Relever",
        takePriceOf: "Relever le prix de {{name}}",
        oldPricesCounted_one:
          "Le coût les compte tels quels. Un prix devient ancien après {{count}} jour, réglable dans Réglages.",
        oldPricesCounted_other:
          "Le coût les compte tels quels. Un prix devient ancien après {{count}} jours, réglable dans Réglages.",
        times: "Les temps",
        noTime: "Aucune étape n'a de temps pour l'instant.",
      },
      // The field under the components that adds one, and its proposals.
      adding: {
        field: "Ajouter un article ou une recette",
        proposals: "Propositions",
        kinds: "Type de composant",
        all: "Tout",
        ingredients: "Ingrédients",
        recipes: "Mes recettes",
        // Between the parts of what a proposal is: `Ingrédient, 3,20 € / kg, déjà dans la recette`.
        separator: ", ",
        withoutPrice: "sans prix",
        inTheRecipe: "déjà dans la recette",
        create: "Créer l'article «\u202f{{name}}\u202f»",
        newIngredient: "Un nouvel ingrédient",
        // What its creation says it is: an ingredient dosed in grams until another unit is chosen.
        newIngredientInGrams: "Un nouvel ingrédient, en grammes",
        // Above the creation of the name typed, when the core proposes nothing for it.
        none: "Aucune proposition",
        // The keys of the adder, shown before the menu that binds them (P-4).
        keys: "⇧⌘A",
        // The key that chooses the creation when it is alone.
        chooseKeys: "⏎",
        hintWalk: "↑ ↓ pour choisir",
        hintDose: "⏎ pour doser",
        hintKinds: "⇥ pour les types",
        // Said politely when the list shows, the proposals counted by the core (`3 propositions`):
        // the chips that filter it come after the field.
        count: "{{proposals}}. Tab mène aux types, pour filtrer.",
        failed: "Les propositions n'ont pas pu être chargées.",
        dosing: "Ajouter {{name}}",
        quantity: "Quantité de {{name}} à ajouter",
        unit: "Unité de {{name}}",
        add: "Ajouter",
        adding: "Ajout en cours",
        cancel: "Annuler",
        quantityMissing: "Écris la quantité, comme 20 ou 1,5.",
        nameRefused: "Écris un nom d'une ligne, de 120 caractères au plus.",
        nameUsed: "Un article porte déjà ce nom\u202f: choisis-le parmi les propositions.",
      },
      costStale: "Le coût n'a pas pu être recalculé. Recharge la page pour le voir à jour.",
      recipeStale: "La recette n'a pas pu être relue. Recharge la page pour la voir à jour.",
      unreachable: `${PRODUCT_NAME} ne répond pas. Vérifie ta connexion à Internet, puis réessaie.`,
      changeFailed:
        "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
      // The banner of a recipe just created from a photo, its articles created named by the core.
      createdFromAPhoto: {
        articles: "Voir les articles",
        close: "Fermer",
      },
    },
  },
  profitability: {
    // The entries of Rentabilité in the sidebar, each saying what it will hold until its screen.
    entries: {
      channels: {
        title: "Canaux",
      },
      venue: {
        title: "Établissement",
      },
      appliances: {
        title: "Appareils",
      },
    },
    // Canaux: the channels, the settings of the one chosen and its products (CPT-13.5).
    channels: {
      loadFailed: "Les canaux n'ont pas pu être chargés.",
      productsLoadFailed: "Les produits du canal n'ont pas pu être chargés.",
      unreachable: `${PRODUCT_NAME} ne répond pas. Réessaie dans un instant.`,
      changeFailed:
        "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
      channel: "Canal",
      newChannel: "Nouveau canal",
      // A station without a channel (acceptance of 0.3.0-rc.2, CPT-14).
      empty: {
        title: "Pas encore de canal de vente",
        text: "Un canal est un endroit où tu vends, comme le salon de thé, la vente à emporter ou un marché\u202f: chaque recette y prend son prix et sa marge.",
      },
      // The menu "…" of the channel shown (CPT-16.22), its deletion behind its banner, and the
      // sheet of a deletion the core refused, under its sentence.
      actions: "Autres actions, le canal {{name}}",
      actionsWithoutChannel: "Autres actions",
      rename: "Renommer le canal",
      delete: "Supprimer le canal",
      deleted: "Canal {{name}} supprimé",
      cannotBeDeleted: "{{name}} ne peut pas être supprimé",
      notDeleted: "Le canal {{name}} n'a pas été supprimé. {{why}}",
      // The sheet of a new channel.
      creation: {
        name: "Nom",
        cancel: "Annuler",
        create: "Créer le canal",
        creating: "Création du canal",
      },
      settings: "Réglages du canal {{name}}",
      name: "Nom",
      nameMissing: "Écris le nom du canal.",
      nameRefused: "Écris un nom d'une ligne, de 200 caractères au plus.",
      nameUsed: "Un autre canal porte déjà ce nom.",
      defaultVatRate: "TVA par défaut",
      flatAmountPerPiece: "Forfait par pièce",
      targetMarginRate: "Objectif de taux de marque",
      ratePlaceholder: "%",
      amountPlaceholder: "0,00 €",
      rateNotANumber: "Écris un taux en pour cent, comme 5,5 %.",
      rateBelowZero: "Écris un taux de 0 % ou plus.",
      rateNotBelowAHundred: "Écris un taux sous 100 %.",
      amountNotANumber: "Écris un montant en euros, comme 0,15 €.",
      amountBelowZero: "Écris un montant de 0,00 € ou plus.",
      // The products sold on the channel.
      products: "Produits vendus sur ce canal",
      productsOf: "Produits vendus sur {{name}}",
      product: "Produit",
      priceIncludingTax: "Prix TTC",
      price: "Prix",
      vat: "TVA",
      packaging: "Emballage",
      fullCost: "Coût complet",
      margin: "Marge",
      marginRate: "Taux de marque",
      sell: "Vendre une recette ou un article revendu sur ce canal",
      // A product changed in its row (CPT-13.10): its price in place, its VAT and its packaging in
      // their pop-ups; its price emptied takes it off the channel behind the banner.
      priceOf: "Prix de {{name}}",
      vatOf: "TVA de {{name}}\u202f: {{rate}}",
      packagingOf: "Emballage de {{name}}\u202f: {{packaging}}",
      priceNotAboveZero: "Écris un prix au-dessus de 0,00 €.",
      priceNotANumber: "Écris un prix en euros, comme 3,50 €.",
      removed: "Retiré de {{channel}}\u202f: {{name}}.",
      notRemoved: "«\u202f{{name}}\u202f» n'a pas été retiré de {{channel}}. {{why}}",
      // The row under the table searches what the channel may still sell, and the popover sells it.
      search: {
        proposals: "Ce qui peut être vendu sur ce canal",
        failed: "Les propositions n'ont pas pu être chargées.",
        none: "Aucune proposition",
      },
      selling: {
        title: "Vendre sur {{name}}",
        sellingPrice: "Prix de vente TTC",
        sellingPriceWithoutVat: "Prix de vente",
        vat: "TVA",
        fullCost: "Coût complet",
        cancel: "Annuler",
        sell: "Vendre sur {{name}}",
        sending: "Mise en vente",
      },
    },
    // Établissement: the hourly cost of the workshop with the settings summed up, and the fixed
    // charges (CPT-12.4, CPT-12.9, acceptance of 0.3.0-rc.2, CPT-35).
    venue: {
      subtitle: "Ce que coûtent une heure de travail et une heure d'atelier",
      // With charges: their count and their total, as the core writes it.
      chargesSubtitle_one: "{{count}} charge fixe, {{total}}",
      chargesSubtitle_other: "{{count}} charges fixes, {{total}}",
      loadFailed: "L'établissement n'a pas pu être chargé.",
      unreachable: `${PRODUCT_NAME} ne répond pas. Réessaie dans un instant.`,
      changeFailed:
        "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
      perHour: "de l'heure",
      // The settings summed up in one line under the cost, and the button that opens Réglages.
      summary: {
        line: "{{rate}}, {{hours}}, {{vat}}",
        // Neither the rate nor the hours given: what is missing, then the VAT.
        lineMissing: "{{missing}}, {{vat}}",
        rate: "{{amount}} de l'heure",
        hours: "{{hours}} par mois",
        subjectToVat: "assujettie à la TVA",
        notSubjectToVat: "sans TVA",
        // What is left to give, in the warning colour.
        rateMissing: "Taux horaire cible à donner",
        hoursMissing: "heures de production à donner",
        bothMissing: "Taux horaire cible et heures de production à donner",
        // The nearest value to come, its days as the core writes them.
        rateComing: "Le taux horaire passe à {{amount}} {{held}}.",
        hoursComing: "Les heures de production passent à {{hours}} {{held}}.",
        toSettings: "Modifier dans les Réglages",
        notOpened: "Réglages n'a pas pu s'ouvrir. Réessaie dans un instant.",
      },
      // The inspector: the charge selected, or the new one.
      inspector: "Charge fixe",
      // The head: the hourly cost of the workshop.
      workshop: "Coût horaire de l'atelier",
      // The day the cost holds on, as the core writes it: `au 1er déc. 2026`.
      workshopOn: "au {{day}}",
      // The core's sentence of the cost, then what it is for.
      workshopSaid: "{{explanation}}. Chaque recette en porte sa part pour son temps de travail.",
      charges: {
        title: "Charges fixes",
        add: "Ajouter une charge",
        newCharge: "Nouvelle charge",
        // The columns of the table, and what a row says under the name of its charge.
        charge: "Charge",
        amountColumn: "Montant",
        perMonthColumn: "Part par mois",
        since: "Depuis le",
        before: "{{line}} avant",
        // A station without a charge.
        empty: "Pas encore de charge fixe",
        emptyText:
          "Le loyer, l'assurance, l'expert-comptable : ce que tu paies chaque mois ou chaque année, que tu produises ou non. Chaque recette en porte sa part pour son temps de travail.",
        // The charge selected in the inspector: its amount of today and its days.
        held: "{{line}} {{held}}",
        theCharge: "La charge",
        name: "Nom",
        amount: "Montant",
        period: "Période",
        perMonth: "par mois",
        perYear: "par an",
        from: "À partir du",
        cancel: "Annuler",
        create: "Ajouter la charge",
        creating: "Ajout en cours",
        amounts: "Montants",
        newAmount: "Changer à partir d'une date",
        fromSaid: "Les mois d'avant gardent leur montant.",
        addAmount: "Ajouter le montant",
        addingAmount: "Ajout en cours",
        // The buttons of a line of the amounts, named with the line: `Corriger 576,00 € par an`.
        correct: "Corriger {{line}}",
        remove: "Retirer {{line}}",
        correction: "Correction de {{line}}",
        saveCorrection: "Corriger",
        correcting: "Correction en cours",
        delete: "Supprimer la charge",
        removed: "Charge fixe supprimée\u202f: {{name}}.",
        notDeleted: "La charge fixe «\u202f{{name}}\u202f» n'a pas été supprimée. {{why}}",
        nameMissing: "Écris le nom de la charge.",
        nameRefused: "Écris un nom d'une ligne, de 120 caractères au plus.",
        nameTaken: "Une autre charge porte déjà ce nom.",
        amountMissing: "Écris le montant, comme 680,00 €.",
        amountAmbiguous: "Une virgule avant les centimes, comme 680,00 €.",
        amountRefused: "Écris un montant de zéro ou plus, comme 680,00 €.",
        dateMissing: "Choisis le jour à partir duquel le montant compte.",
        dateUnread: "Écris le jour comme 30 nov. 2026, 30/11/2026 ou 30/11.",
        dateTaken: "Le {{day}} a déjà un montant : corrige-le dans les montants.",
        withoutAmount:
          "Une charge garde au moins un montant. Pour l'arrêter, ajoute 0 € à partir du jour où elle s'arrête ; pour l'effacer, supprime la charge.",
        gone: "Cette charge n'est plus dans la liste.",
      },
    },
    // Appareils: the names without an appliance, the appliances and the price of the kWh (CPT-11.6).
    appliances: {
      loadFailed: "Les appareils n'ont pas pu être chargés.",
      unreachable: `${PRODUCT_NAME} ne répond pas. Réessaie dans un instant.`,
      changeFailed:
        "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
      newAppliance: "Nouvel appareil",
      // The names the steps hold that match no appliance.
      namesWithout: "Nommés dans des étapes, sans appareil",
      namesWithoutSaid:
        "Une étape nomme son appareil librement. Un nom qui ne correspond à aucun appareil rend la recette incomplète jusqu'à ce qu'il soit relié ou créé.",
      link: "Relier à un appareil",
      create: "Créer cet appareil",
      linkFailed: "{{name}} n'a pas été relié. {{why}}",
      // The table of the appliances (acceptance of 0.3.0-rc.3, CPT-39), or its empty state.
      title: "Appareils",
      meta: "la puissance de la plaque signalétique",
      applianceColumn: "Appareil",
      servesIn: "Sert dans",
      addAppliance: "Ajouter un appareil",
      empty: "Pas encore d'appareil",
      emptyText:
        "Le four, la plaque, le batteur\u202f: ce qui tire de l'électricité le temps d'une étape. Chaque recette en paie l'énergie\u202f: puissance × durée de l'étape × utilisation × prix du kWh.",
      // The bar of a row, said with the core's figure: `Utilisation 60 %`.
      utilisationBar: "Utilisation {{utilisation}}",
      // Its deletion behind its banner (CPT-16.22), and the sheet of a deletion the core refused,
      // under its sentence.
      delete: "Supprimer l'appareil",
      deleted: "Appareil {{name}} supprimé",
      cannotBeDeleted: "{{name}} ne peut pas être supprimé",
      notDeleted: "L'appareil {{name}} n'a pas été supprimé. {{why}}",
      // The appliance selected in the inspector, each field saved once left, and the new one.
      inspector: "Appareil",
      theAppliance: "L'appareil",
      name: "Nom",
      power: "Puissance",
      powerPlaceholder: "kW",
      powerHint: "Celle de sa plaque signalétique.",
      utilisation: "Utilisation",
      utilisationHint: "La part du temps où il tire sa pleine puissance.",
      // The utilisation of a new appliance until another is typed, as the core writes 100 %.
      utilisationGiven: "100\u00a0%",
      addTheAppliance: "Ajouter l'appareil",
      adding: "Ajout en cours",
      cancel: "Annuler",
      nameMissing: "Écris le nom de l'appareil.",
      nameRefused: "Écris un nom d'une ligne, de 120 caractères au plus.",
      nameTaken: "Un autre appareil porte déjà ce nom.",
      powerMissing: "Écris la puissance, comme 6 kW.",
      powerAmbiguous: "Une virgule avant les décimales, comme 3,5 kW.",
      powerRefused: "Écris une puissance au-dessus de zéro, comme 6 kW.",
      utilisationAmbiguous: "Une virgule avant les décimales, comme 62,5 %.",
      utilisationRefused: "Écris une utilisation au-dessus de 0 et de 100 % au plus, comme 60 %.",
      gone: "Cet appareil n'est plus dans la liste.",
      // The head: the price of the kWh of today summed up, set in Réglages (CPT-35).
      kwhPrice: "Prix du kWh\u202f: {{amount}}, hors taxes",
      kwhHeld: "{{held}}, dans Réglages, Établissement",
      kwhMissing: "Prix du kWh à donner, dans Réglages, Établissement",
      kwhMissingSaid: "Sans lui, l'énergie des étapes n'est pas comptée.",
    },
    // The popover that creates the appliance of a name a step holds, its power and its
    // utilisation: from the reading of a photo (CPT-11.11) and from a step (CPT-11.7).
    applianceCreation: {
      title: "Créer l'appareil «\u202f{{name}}\u202f»",
      none: "Aucun appareil de ce nom",
      cancel: "Annuler",
      create: "Créer",
      creating: "Création en cours",
    },
  },
  purchasing: {
    title: "Achats",
    // The details of an offer on one line, as a menu says it under the offer: its brand, range and
    // label, then its note quoted.
    offerDetails: {
      tagsAndNote: "{{tags}}. «\u202f{{note}}\u202f»",
      note: "«\u202f{{note}}\u202f»",
    },
    tabs: {
      articles: "Articles",
      suppliers: "Fournisseurs",
      invoices: "Factures",
      report: "Rapport",
    },
    // An invoice just recorded, its banner on Articles (CPT-29.8): its undo refused.
    recorded: {
      notUndone: "L'enregistrement de la facture n'a pas été annulé. {{why}}",
    },
    // Factures (CPT-29.6): every word of an invoice and of its state is the core's, but for the
    // titles of the screen and its columns, what reads files and the veil of files dragged over it.
    invoices: {
      title: "Factures",
      allSuppliers: "Tous les fournisseurs",
      allSuppliersNamed: "Factures de tous les fournisseurs",
      supplierNamed: "Factures de {{supplier}}",
      search: "Chercher une facture",
      read: "Lire une facture",
      loadFailed: "Les factures n'ont pas pu être chargées.",
      notRead: "Les fichiers n'ont pas pu être lus.",
      invoice: "Facture",
      date: "Date",
      lines: "Lignes",
      state: "État",
      // Under the title of an invoice whose file is not read yet, in the place of its supplier.
      notReadYet: "Pas encore lue",
      retry: "Réessayer",
      retryNamed: "Réessayer la lecture de {{title}}",
      // A station without an invoice, and a supplier or a search that keeps none (acceptance of
      // 0.3.0-rc.2, CPT-29).
      empty: {
        title: "Pas encore de facture",
        text: "Lis une facture en PDF ou en photo, ou dépose-la sur cette fenêtre\u202f: ses prix vont sur tes articles.",
      },
      noMatch: "Aucune facture ne correspond.",
      // The veil of files dragged over the screen (`M5-deposer`), without the cost the mockup
      // estimates (decided by Bram on 2026-12-18, "The choices of the tickets of M5", 16).
      drop: {
        title_one: "Dépose pour lire la facture",
        title_other: "Dépose pour lire {{count}} factures",
        kinds: "PDF ou photo",
        leaves_one:
          "Elle part chez Anthropic pour être lue, avec les noms de tes articles et de tes fournisseurs.",
        leaves_other:
          "Elles partent chez Anthropic pour être lues, avec les noms de tes articles et de tes fournisseurs.",
      },
    },
    // The screen of one invoice (CPT-29.7): every figure and sentence of the invoice, its lines and
    // its file is the core's, a refusal the core's sentence; these are the titles of its parts, its
    // fields and its actions.
    invoice: {
      loadFailed: "La facture n'a pas pu être chargée.",
      actions: "Plus",
      openInPreview: "Ouvrir dans Aperçu",
      discard: "Supprimer la facture",
      discardAsked: "Supprimer cette facture ?",
      discardSaid: "Son fichier et ce qui a été relu sont supprimés. Aucun prix ne change.",
      discardConfirm: "Supprimer",
      cancel: "Annuler",
      // Said when the core did not answer a change, a link or the recording.
      unreachable: `${PRODUCT_NAME} ne répond pas. Réessaie dans un instant.`,
      // What the screen says of a refusal of the core, on the field it names or above the invoice.
      refused: {
        number: "Écris un numéro d'une ligne, de 200 caractères au plus.",
        date: "Écris un jour passé ou aujourd'hui, comme 28/11/2026.",
        amount: "Écris un montant de zéro ou plus, comme 126,10.",
        quantity: "Écris une quantité plus grande que zéro, comme 4 ou 2,5.",
        unitPrice: "Écris un prix, comme 3,40.",
        vatRate: "Écris un taux de 0 à moins de 100\u00a0%, comme 5,5.",
        packDoesNotConvert:
          "Ce format ne se compte pas dans l'unité de l'article. Choisis une autre unité.",
        // What a pack lacks to convert, by the unit of its article (CPT-6, 2026-12-23).
        packMissesPieceWeight:
          "Ce format ne se compte pas dans l'unité de l'article\u202f: il lui manque le poids d'une pièce. Donne-le sur sa fiche, ou choisis un format dans son unité.",
        packMissesLitreWeight:
          "Ce format ne se compte pas dans l'unité de l'article\u202f: il lui manque le poids d'un litre. Donne-le sur sa fiche, ou choisis un format dans son unité.",
        supplierMissing: "Choisis d'abord le fournisseur de la facture.",
        offerOfAnotherSupplier: "Cette offre est celle d'un autre fournisseur.",
        unknownInvoice: "Cette facture n'existe plus.",
        unknownLine: "Cette ligne n'est plus sur la facture.",
        unknownArticle: "Cet article n'existe plus. Choisis-en un autre.",
        recorded: "Cette facture est déjà enregistrée.",
        toRead: "Cette facture n'est pas encore lue.",
        alreadyRecorded: "Une facture de ce numéro et de ce fournisseur est déjà enregistrée.",
        linesToLink: "Relie ou laisse chaque ligne avant d'enregistrer.",
        linePriceMissing: "Une ligne n'a pas de prix. Écris son prix unitaire avant d'enregistrer.",
        vatRateMissing: "Une ligne n'a pas de taux de TVA. Écris-le avant d'enregistrer.",
        offerGivenTwice: "Deux lignes donnent le prix d'une même offre. Relie-en une autrement.",
        datePriced:
          "Une autre facture enregistrée donne déjà un autre prix à ce jour pour une de ces offres.",
        other: `${PRODUCT_NAME} n'a pas pu faire ce changement.`,
      },
      fields: "La facture",
      supplier: "Fournisseur",
      supplierNamed: "Fournisseur, {{supplier}}",
      // The pop-up of an invoice whose supplier is still to choose: the core's own words for it.
      chooseSupplier: "Fournisseur à choisir",
      // The supplier the reading read, which the station does not have: the sheet of a new supplier
      // opens on its name, to keep or to change.
      createSupplierRead: "Créer « {{supplier}} »",
      newSupplier: "Nouveau fournisseur",
      number: "Numéro",
      date: "Prix valables à partir du",
      lines: "Lignes",
      // An invoice whose reading gave no line (acceptance of 0.3.0-rc.2, CPT-29).
      noLine: "Aucune ligne n'a été lue sur ce fichier.",
      // The control of a row to link, which selects it: what links it is in the inspector.
      toLink: "Relier",
      inspector: "Inspecteur de la facture",
      file: "Le fichier",
      pictureOf: "Page {{page}} de {{name}}",
      previousPage: "Page précédente",
      nextPage: "Page suivante",
      // The page shown of the file's pages, under its picture: "1/3".
      pageAt: "{{page}}/{{pages}}",
      pageAtSaid: "Page {{page}} sur {{pages}}",
      pictureFailed: "L'aperçu du fichier n'a pas pu être fait.",
      // When the AI last read the file, then its pages: "Analysée par l'IA aujourd'hui à 11:02, 2 pages".
      readAndPages: "{{read}}, {{pages}}",
      line: "Ligne {{number}}",
      quantity: "Quantité",
      unitPrice: "Prix unitaire HT",
      vatRate: "TVA",
      linkTo: "Relier à un article",
      searchArticle: "Chercher un article",
      noArticle: "Aucun article de ce nom.",
      orCreate: "Ou le créer",
      firstOffer: "Première offre",
      createAndLink: "Créer et relier",
      createdAndLinked: "{{name}} sera créé à l'enregistrement, la ligne y est reliée.",
      leave: "Laisser la ligne",
      // CPT-2 of the acceptance of 0.3.0-rc.1: "Ou le créer" seeded from the reading of the line.
      interpretedFromTheLine: "Interprété par l'IA depuis la ligne, à relire",
      offerNote: "Note de l'offre",
      packNamePlaceholder: "sac, pot",
      chooseType: "Choisis un type avant «\u202fCréer et relier\u202f».",
      chooseUnit: "Choisis comment il se dose avant «\u202fCréer et relier\u202f».",
      looksLikeCharges: "Ressemble à des frais : laisse la ligne.",
      alreadyAnArticle: "Déjà dans tes articles",
      createdByLine: "Créé par la ligne {{number}}",
      // CPT-20 of the acceptance of 0.3.0-rc.2: the card of what the reading proposes, its
      // variant, its offer and its details; "Ou le créer" folded while an article is found.
      proposal: "Ce que la lecture propose",
      variant: "Variante",
      chooseVariant: "Choisir une variante",
      newVariant: "Nouvelle variante : {{name}}",
      variantExists: "existe",
      isNew: "nouvelle",
      offer: "Offre",
      supplierToChoose: "Fournisseur à choisir",
      details: "Détails",
      createVariants: "Créer des variantes",
      keepWithoutVariant: "Garder sans variante",
      variantOfItsOffers: "Variante de tes offres",
      createVariantsAndLink: "Créer les variantes et relier",
      hesitates: "La lecture hésite. Choisis ce que dit la ligne.",
      aNewArticle: "Un nouvel article",
      linkWaits: "Relier attend ton choix.",
      createAnother: "Créer un autre article",
      formOpensSeeded: "Le formulaire s'ouvre prérempli depuis la ligne.",
      nothingResembles: "Aucun de tes articles ne ressemble à cette ligne.",
      searchAnother: "Chercher un autre article",
      articleName: "Nom de l'article",
      articleNameHint: "Le produit, sans marque ni taille.",
      variantNone: "aucune",
      variantHint: "Ce qui change l'usage : une taille, un pourcentage, un type.",
      variantHintNone: "Rien sur la ligne ne change l'usage.",
      firstOfferAt: "Première offre, chez {{supplier}}",
      offerDetails: "Détails de l'offre",
      brand: "Marque",
      range: "Gamme",
      label: "Label",
      note: "Note",
      optional: "facultatif",
      labelPlaceholder: "bio, AOP",
      // The details as "Détails de l'offre" sums them up closed: "Gamme : kraft ; note : 12 x 25 cm".
      detailSaid: "{{what}} : {{value}}",
      firstOfferPrice: "Prix de la première offre",
      link: "Relier",
      linkNamed: "Relier à {{article}}",
      newPrice: "Le nouveau prix",
      before: "Prix précédent",
      changes: "Ce que ça change",
      cheaper: "Moins cher ailleurs",
      see: "Voir",
      seeNamed: "Voir l'offre de {{supplier}}",
    },
    // The supplier report (CPT-15.3): every figure, day and sentence is the core's, but for the
    // titles of the screen, its sections and its columns.
    report: {
      title: "Rapport fournisseur",
      since: "Depuis",
      sinceNamed: "Depuis {{day}}",
      search: "Chercher un article",
      loadFailed: "Le rapport n'a pas pu être chargé.",
      // A station without a supplier (acceptance of 0.3.0-rc.2, CPT-29).
      empty: {
        title: "Pas encore de fournisseur",
        text: "Le rapport dit ce que tu achètes chez chaque fournisseur, ses prix et ce qui est moins cher ailleurs.",
        suppliers: "Voir les fournisseurs",
      },
      bought: {
        title: "Ce qui s'achète chez chaque fournisseur",
        supplier: "Fournisseur",
        preferredOffers: "Offres retenues",
        otherOffers: "Autres offres",
        changedPrices: "Prix changés",
        latestPrice: "Dernier prix",
      },
      cheaperElsewhere: "Moins cher ailleurs",
      // The button of an article cheaper elsewhere, which opens the comparison of its offers.
      compare: "Comparer les offres",
      compareNamed: "Comparer les offres de {{name}}",
      changed: {
        title: "Prix changés",
        article: "Article",
        supplier: "Fournisseur",
        price: "Prix",
        change: "Écart",
        recipes: "Recettes",
      },
      // The page of one supplier in the report (CPT-15.12).
      supplier: {
        loadFailed: "Les achats de ce fournisseur n'ont pas pu être chargés.",
        untitled: "Un fournisseur",
        change: "Modifier",
        bought: {
          title: "Ce qui s'achète ici",
          none: "Aucune offre chez ce fournisseur pour l'instant.",
          article: "Article",
          offer: "Offre",
          price: "Prix",
          since: "Depuis {{day}}",
          recipes: "Recettes",
        },
        evolution: {
          title: "Évolution des prix",
          meta: "depuis {{day}}",
        },
      },
    },
    // The comparison of the offers of an article (CPT-15.1).
    comparison: {
      untitled: "Un article",
      loadFailed: "La comparaison des offres n'a pas pu être chargée.",
      addOffer: "Ajouter une offre",
      offers: {
        title: "Offres",
        none: "Aucune offre pour l'instant.",
        supplier: "Fournisseur",
        offer: "Offre",
        price: "Prix",
        difference: "Écart",
      },
      // The columns of the recipes it changes: the rate on the channel shown, or on none.
      recipes: {
        recipe: "Recette",
        cost: "Coût",
        onNoChannel: "Marge",
      },
      inspector: "Offre choisie",
      ifChosen: "En la retenant",
      choose: "Retenir cette offre",
      choosing: "Choix en cours",
      price: "Son prix",
      chart: "Les prix de cette offre dans le temps",
      pricesFailed: "Les prix de l'offre n'ont pas pu être chargés.",
    },
    suppliers: {
      title: "Fournisseurs",
      loadFailed: "Les fournisseurs n'ont pas pu être chargés.",
      newSupplier: "Nouveau fournisseur",
      none: "Aucun fournisseur",
      empty: {
        title: "Pas encore de fournisseur",
        text: "Son nom, et une note si tu veux.",
      },
      withoutNote: "Sans note",
      inspector: "Fournisseur choisi",
      theSupplier: "Le fournisseur",
      name: "Nom",
      nameOfTheSupplier: "Nom du fournisseur",
      note: "Note",
      noteOfTheSupplier: "Note du fournisseur",
      noNote: "Aucune note",
      optionalNote: "Facultative",
      create: "Créer le fournisseur",
      creating: "Création en cours",
      cancel: "Annuler",
      created: "Le fournisseur «\u202f{{name}}\u202f» est créé.",
      nameMissing: "Écris le nom du fournisseur.",
      nameRefused: "Écris un nom d'une ligne, de 120 caractères au plus.",
      nameUsed: "Ce nom est déjà celui du fournisseur «\u202f{{name}}\u202f».",
      nameUsedByAnother: "Ce nom est déjà celui d'un autre fournisseur.",
      noteRefused: "Écris une note de 2000 caractères au plus, sans tabulation.",
      unreachable: `${PRODUCT_NAME} ne répond pas. Vérifie ta connexion à Internet, puis réessaie.`,
      unexpected:
        "La création n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
      changeFailed:
        "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
      deleteSupplier: "Supprimer le fournisseur",
      // The banner of a supplier deleted, and what it says when the core kept the supplier.
      removed: "Fournisseur supprimé\u202f: {{name}}.",
      notDeleted: "Le fournisseur «\u202f{{name}}\u202f» n'a pas été supprimé. {{why}}",
      opened: "Le fournisseur «\u202f{{name}}\u202f» est ouvert.",
      // Its offers counted, and what to do of them agreeing with their number, as the core
      // writes them: `2 offres`, `Supprime-les d'abord depuis la page de leur article`.
      inUse: "Ce fournisseur ne peut pas être supprimé tant qu'il a {{offers}}. {{removal}}\u202f:",
      // An offer of the supplier as the line of its article says it: `Beurre doux 82 %, plaque de 1 kg`.
      offer: "{{article}}, {{pack}}",
      // The menu "…" of the inspector once the spending shows, and the sheets it opens.
      actions: "Actions de {{name}}",
      rename: "Renommer",
      changeNote: "Modifier la note",
      delete: "Supprimer",
      renaming: "Renommer {{name}}",
      noting: "Note de {{name}}",
      save: "Enregistrer",
      saving: "Enregistrement en cours",
      cannotBeDeleted: "{{name}} ne peut pas être supprimé",
      // The spending of the suppliers: every other word of it is the core's.
      spending: {
        period: "Période",
        // The first way of "Période", which opens the months: `Mois : Novembre`.
        month: "Mois : {{month}}",
        // The bar of a supplier's share, for assistive technology: `Part des achats : 55,3 %`.
        share: "Part des achats : {{share}}",
        loadFailed: "Les achats n'ont pas pu être chargés.",
      },
    },
    articles: {
      summaryWithoutPrice: "{{summary}}, {{withoutPrice}} sans prix",
      // After the count, those whose allergens or values are not typed (CPT-26.3):
      // `17 articles, 1 sans prix, 1 à compléter`.
      summaryToComplete: "{{summary}}, {{toComplete}} à compléter",
      // After the count of the articles, those whose price grew old: `15 articles, 2 anciens`.
      summaryOld_one: "{{summary}}, {{count}} ancien",
      summaryOld_other: "{{summary}}, {{count}} anciens",
      column: {
        article: "Article",
        preferredOffer: "Offre retenue",
        price: "Prix",
        allergens: "Allergènes",
        per100Grams: "Pour 100 g",
      },
      // A unit price grown old, under it in the table: `ancien, du 28 juil.`.
      sinceOld: "ancien, du {{day}}",
      typeAndOffers: "{{type}}, {{offers}}",
      // An article the invoice just recorded created, after its type (CPT-29.8):
      // `Ingrédient, nouveau`.
      kindAndNew: "{{kind}}, nouveau",
      offer: "{{supplier}}, {{pack}}",
      // The pack of the preferred offer of an article with variants, after the name of its
      // variant: `64 %, sachet de 1 kg`.
      ofItsVariant: "{{variant}}, {{pack}}",
      namedPack: "{{name}} de {{size}}",
      noOffer: "Aucune offre",
      noPrice: "Aucun prix",
      missingPieceWeight: "Poids d'une pièce manquant",
      missingLitreWeight: "Poids d'un litre manquant",
      // A missing weight in the table of the articles, its whole text under the pointer and to
      // assistive technology (acceptance of 0.3.0-rc.3, CPT-45).
      missingWeight: "Poids manquant",
      packDoesNotConvert: "Conditionnement non convertible",
      loadFailed: "Les articles n'ont pas pu être chargés.",
      search: "Chercher un article",
      typeFilter: "Type d'article",
      allTypes: "Tous les types",
      ofType: {
        ingredient: "Ingrédients",
        packaging: "Emballages",
        resold_as_it_is: "Revendus tels quels",
      },
      newArticle: "Nouvel article",
      noMatch: "Aucun article ne correspond.",
      // The subtitle of the toolbar while there is no article.
      none: "Aucun article",
      empty: {
        title: "Pas encore d'article",
        text: "Un ingrédient, un emballage ou un article revendu tel quel.",
        import: "Importer des données",
        importFailed: "L'import n'a pas pu commencer. Réessaie dans un instant.",
      },
      inspector: "Inspecteur de l'article",
    },
    creation: {
      title: "Nouvel article",
      text: "Un ingrédient, un emballage ou un article revendu tel quel. Sa première offre peut attendre.",
      name: "Nom",
      type: "Type",
      unit: "Se dose en",
      dosedIn: {
        gram: "Grammes",
        piece: "Pièces",
        litre: "Litres",
      },
      firstOffer: "Première offre, facultative",
      // The supplier of no first offer, chosen until another is.
      noSupplier: "Aucun",
      amount: "Prix HT",
      create: "Créer l'article",
      creating: "Création en cours",
      cancel: "Annuler",
      nameMissing: "Écris le nom de l'article.",
      nameRefused: "Écris un nom d'une ligne, de 120 caractères au plus.",
      nameUsed: "Ce nom est déjà celui de l'article «\u202f{{name}}\u202f».",
      nameUsedByAnother: "Ce nom est déjà celui d'un autre article.",
      unreachable: `${PRODUCT_NAME} ne répond pas. Vérifie ta connexion à Internet, puis réessaie.`,
      unexpected:
        "La création n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
    },
    article: {
      name: "Nom de l'article",
      loadFailed: "L'article n'a pas pu être chargé.",
      unknown: "Article introuvable",
      backToArticles: "Revenir aux articles",
      unreachable: `${PRODUCT_NAME} ne répond pas. Vérifie ta connexion à Internet, puis réessaie.`,
      changeFailed:
        "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
      typeTitle: "Type de l'article",
      changing: "Modification en cours",
      // `recipes` is what the core says of them: `la recette « … » l'utilise`.
      usedAsAnIngredient:
        "Cet article ne peut pas devenir un emballage : {{recipes}} comme ingrédient.",
      // The chip of the unit the article is dosed in.
      dosedIn: {
        gram: "En grammes",
        kilogram: "En kilogrammes",
        millilitre: "En millilitres",
        litre: "En litres",
        piece: "En pièces",
      },
      conversionsTitle: "Conversions de l'article",
      // What the article is dosed in, on top of its conversions, and the sheet "Doser … en …"
      // that a choice of another unit opens (CPT-6); its titles and its rows are the core's.
      dose: {
        label: "Se dose en",
        hint: "Une autre unité montre d'abord ce qui change dans ses offres et ses recettes.",
        units: {
          gram: "Grammes",
          piece: "Pièces",
          litre: "Litres",
        },
        title: "Doser {{name}}",
        offers: "Offres",
        recipes: "Recettes",
        packaging: "Emballages",
        // The invoices still to review that hold the article (CPT-6, 2026-12-23).
        invoices: "Factures à relire",
        open: "Ouvrir",
        changes: "Ce que ça change",
        so: "soit",
        valueOf: "Valeur en {{unit}}, {{title}}",
        unknown: "inconnu",
        dosing: "Changement en cours",
        notUndone: "Le changement de dosage n'a pas été annulé. {{why}}",
      },
      pieceWeight: "Poids d'une pièce",
      litreWeight: "Poids d'un litre",
      pieceWeightUnit: "Unité du poids d'une pièce",
      litreWeightUnit: "Unité du poids d'un litre",
      gram: "g",
      kilogram: "kg",
      optional: "facultatif",
      weightRefused: "Écris un poids plus grand que zéro, comme 60 ou 1,5, ou vide le champ.",
      save: "Enregistrer",
      saving: "Enregistrement en cours",
      readAgainFailed: "Les offres n'ont pas pu être relues. Recharge la page.",
      offers: "Offres",
      noOffer: "Aucune offre pour l'instant.",
      // The pack of an offer and its current price: `Plaque de 1 kg à 9,40 €`.
      packAt: "{{pack}} à {{price}}",
      // The difference of the unit price of an offer to the one of the preferred offer, on its own
      // line under its pack and its price: `0,19 € de plus par kg (8,5 %)`.
      difference: {
        less: "{{amount}} de moins {{per}} ({{percent}} %)",
        more: "{{amount}} de plus {{per}} ({{percent}} %)",
        same: "Au même prix",
      },
      preferred: "Retenue",
      choose: "Retenir",
      chooseNamed: "Retenir l'offre {{offer}}",
      choosing: "Choix en cours",
      chosen: "L'offre {{offer}} est retenue.",
      deleteOfferNamed: "Supprimer l'offre {{offer}}",
      // The menu "…" of an offer, its entries, the link of its card, and its form in a popover.
      offerActions: "Autres actions, l'offre {{offer}}",
      deleteOffer: "Supprimer l'offre",
      openProductPage: "Ouvrir la page du produit",
      productPage: "Page du produit",
      pageNotOpened: "La page du produit n'a pas pu être ouverte.",
      offerChanged: "L'offre de {{supplier}} est enregistrée.",
      // The price of an offer grown old, under its pack: `Prix du 28 juil. 2026, ancien`.
      priceOld: "Prix du {{day}}, ancien",
      offerEdit: {
        open: "Modifier l'offre",
        title: "Offre de {{supplier}}",
        brand: "Marque",
        range: "Gamme",
        label: "Label",
        labelHint: "Bio, Label Rouge, AOP… Un texte libre.",
        link: "Page du produit",
        note: "Note",
        refused: {
          brand: "Écris une marque d'une ligne, de 60 caractères au plus.",
          range: "Écris une gamme d'une ligne, de 60 caractères au plus.",
          label: "Écris un label d'une ligne, de 60 caractères au plus.",
          link: "Écris l'adresse d'une page, comme https://exemple.fr/produit.",
          note: "Écris une note d'une ligne, de 120 caractères au plus.",
        },
      },
      offerIsPreferred:
        "L'offre retenue ne peut pas être supprimée tant que l'article a d'autres offres : retiens-en d'abord une autre.",
      // The recipes an ingredient of is costed at the offer, as the core writes them.
      offerInUse:
        "Cette offre ne peut pas être supprimée tant qu'une recette est calculée à son prix : {{uses}}.",
      // The banner of an offer deleted, and what it says when the core kept the offer.
      offerRemoved: "Offre supprimée\u202f: {{offer}}.",
      offerNotDeleted: "L'offre {{offer}} n'a pas été supprimée. {{why}}",
      added: "L'offre {{offer}} est ajoutée.",
      // An offer added whose pack the core has not written yet, its offers not read again.
      addedOfSupplier: "L'offre de {{supplier}} est ajoutée.",
      conversionsSaved: "Les conversions de l'article sont enregistrées.",
      cancel: "Annuler",
      addOffer: "Ajouter une offre",
      // The menu + under the offers, which holds "Ajouter une offre" and "Ajouter une variante".
      additions: "Ajouter",
      // Opens the comparison of the offers of an article with two offers or more (CPT-15.1).
      compareOffers: "Comparer les offres",
      // The choice of an article in the sheets of a move and of a merge (CPT-15.13): its pop-up,
      // and the popover of the articles with their search.
      choice: {
        none: "Choisis un article",
        named: "{{label}} : {{chosen}}",
        popover: "{{label}}, les articles",
        search: "Chercher un article",
        articles: "Articles",
        chosen: "choisi",
      },
      // The move of an offer to another article, from its menu "…", and its sheet, titled before
      // the core previews the move as the core then titles it.
      move: {
        open: "Déplacer vers un autre article",
        title: "Déplacer l'offre de {{supplier}}",
        text: "{{pack}}. Elle part avec son prix vers l'article que tu choisis.",
        textWithoutAPrice: "{{pack}}, sans prix. Elle part vers l'article que tu choisis.",
        to: "Vers l'article",
        changes: "Ce qui change",
        move: "Déplacer",
        moving: "Déplacement en cours",
        moved: "L'offre {{offer}} est déplacée vers {{article}}.",
      },
      // The merge of the article into another, from its menu "…", its sheet, titled before the core
      // previews the merge as the core then titles it, and the banner of the article merged.
      merge: {
        open: "Fusionner avec un autre article",
        title: "Fusionner {{name}}",
        text: "{{name}} disparaît : ses recettes et ses offres passent à l'article que tu gardes.",
        keep: "Garder",
        preferredOffer: "Offre retenue",
        changes: "Ce que la fusion change",
        merge: "Fusionner",
        merging: "Fusion en cours",
        merged: "Article fusionné dans {{kept}} : {{name}}.",
      },
      supplier: "Fournisseur",
      supplierPlaceholder: "Choisis un fournisseur",
      newOffer: "Nouvelle offre",
      // The pack of an offer, wherever it is typed (decisions.md, 2026-12-18): its format, the
      // size and its unit, then its container, the name of the pack.
      packSize: "Format",
      packUnit: "Unité du format",
      packName: "Contenant",
      packNamePlaceholder: "sachet, plaque, carton",
      // The first price of a new offer, optional, its amount before tax and its day.
      price: "Prix HT",
      priceSince: "Depuis le",
      // The unit of a pack, in its pop-up, as the mockup writes it.
      unitShort: {
        gram: "g",
        kilogram: "kg",
        millilitre: "ml",
        litre: "l",
        piece: "pièce",
      },
      supplierMissing: "Choisis le fournisseur de l'offre.",
      supplierUnknown: "Ce fournisseur n'existe plus. Choisis-en un autre.",
      sizeMissing: "Écris le format, comme 10 ou 2,5.",
      sizeRefused: "Écris un format plus grand que zéro, comme 10 ou 2,5.",
      packNameRefused: "Écris un nom d'une ligne, de 60 caractères au plus.",
      suppliersFailed: "Les fournisseurs n'ont pas pu être chargés.",
      noSupplier: "Aucun fournisseur pour l'instant.",
      add: "Ajouter l'offre",
      adding: "Ajout en cours",
      deleteArticle: "Supprimer l'article",
      articleInUse:
        "Cet article ne peut pas être supprimé tant que quelque chose l'utilise : {{uses}}.",
      // The menu "…" of the inspector, and what its deletion says (P-16).
      actions: "Autres actions",
      deleted: "Article supprimé\u202f: {{name}}.",
      notDeleted: "L'article «\u202f{{name}}\u202f» n'a pas été supprimé. {{why}}",
      // The sheet of a deletion refused: `Beurre doux 82 % ne peut pas être supprimé`, then the
      // recipes that use it as the core counts them and what to do (CPT-9), `Ces 6 recettes
      // l'utilisent. Retire-le de ces recettes, ou remplace-le, puis supprime-le.`.
      cannotBeDeleted: "{{name}} ne peut pas être supprimé",
      recipesUseIt_one:
        "Cette recette l'utilise. Retire-le de cette recette, ou remplace-le, puis supprime-le.",
      recipesUseIt_other:
        "Ces {{recipes}} l'utilisent. Retire-le de ces recettes, ou remplace-le, puis supprime-le.",
      // The sheet that asks before an article goes with its offers (CPT-10), their count the
      // core's: `Ses 2 offres seront supprimées aussi.`.
      deletionAsked: "Supprimer {{name}}\u202f?",
      offersGoToo_one: "Son offre sera supprimée aussi.",
      offersGoToo_other: "Ses {{offers}} seront supprimées aussi.",
      cancelDeletion: "Annuler",
      confirmDeletion: "Supprimer",
      // The tag of the variants of an article, in its head: `3 variantes`.
      variantsTag_one: "{{count}} variante",
      variantsTag_other: "{{count}} variantes",
      // The variants of an article (J of the acceptance of 0.1.0-rc.5), in its inspector.
      variants: {
        title: "Variantes",
        forTheArticle: "Pour l'article",
        // The menu "…" of a variant and its entries.
        actions: "Autres actions, la variante {{name}}",
        addOffer: "Ajouter une offre",
        rename: "Renommer la variante",
        chooseForTheArticle: "Retenir pour l'article",
        weights: "Poids d'un litre ou d'une pièce",
        delete: "Supprimer la variante",
        noOffer: "Pas encore de prix pour cette variante.",
        addOfferTo: "Ajouter une offre à la variante {{name}}",
        // The offers of a variant, and the form of a new one in it.
        offersOf: "Offres de la variante {{name}}",
        add: "Ajouter une variante",
        // The first variants of an article that had none.
        first: {
          title: "Des variantes pour {{name}}",
          // What happens, in one sentence (decisions.md, 2026-12-18): the current offers go
          // into the first variant, named by the supplier of the offer when it is one.
          text_one:
            "L'offre de {{supplier}} passe dans la première variante, l'autre commence sans offre, et les recettes qui demandent {{name}} gardent leur prix.",
          text_other:
            "Les {{count}} offres actuelles passent dans la première variante, l'autre commence sans offre, et les recettes qui demandent {{name}} gardent leur prix.",
          ofTheOffer: "Variante de l'offre de {{supplier}}",
          ofTheOffers: "Variante des offres actuelles",
          // Examples of names, in the fields.
          firstPlaceholder: "En sachet",
          name: "Autre variante",
          namePlaceholder: "En vrac",
          create: "Créer les variantes",
          creating: "Création en cours",
        },
        // A variant added to an article that has variants.
        addition: {
          title: "Nouvelle variante de {{name}}",
          name: "Nom",
          add: "Ajouter la variante",
          adding: "Ajout en cours",
        },
        renaming: {
          title: "Renommer la variante {{name}}",
          name: "Nom",
        },
        weighing: {
          title: "Poids de la variante {{name}}",
        },
        // The weight of a variant that weighs as its article: its field left empty.
        likeTheArticle: "comme l'article",
        weightHint: "Seulement si la variante pèse autrement.",
        gram: "g",
        nameMissing: "Écris le nom de la variante.",
        nameRefused: "Écris un nom d'une ligne, de 120 caractères au plus.",
        nameUsed: "Une autre variante de l'article a déjà ce nom.",
        withoutOffer: "Cette variante n'a pas encore d'offre\u202f: ajoute-en une d'abord.",
        // What the status region says once a change is made.
        created: "Les variantes de {{name}} sont créées.",
        added: "La variante {{name}} est ajoutée.",
        renamed: "La variante s'appelle maintenant {{name}}.",
        weightsSaved: "Les poids de la variante {{name}} sont enregistrés.",
        chosen: "La variante {{name}} est retenue pour l'article.",
        // The banner of a variant deleted, and what it says when the core kept the variant.
        removed: "Variante supprimée\u202f: {{name}}.",
        notDeleted: "La variante «\u202f{{name}}\u202f» n'a pas été supprimée. {{why}}",
        hasOffers:
          "Cette variante ne peut pas être supprimée tant qu'elle a des offres\u202f: supprime-les d'abord.",
        // The recipes that ask for the variant, as the core writes them.
        inUse:
          "Cette variante ne peut pas être supprimée tant qu'une recette la demande\u202f: {{uses}}.",
      },
      // Where the current price of the preferred offer came from (CPT-29.8): the invoice whose
      // recording wrote it, and who recorded it and when, `Ce poste, aujourd'hui à 14:12`, as
      // the core writes them.
      source: {
        title: "D'où vient ce prix",
        recordedBy: "Enregistré par",
        byAndWhen: "{{by}}, {{when}}",
      },
      // The prices of the preferred offer, beside the offers (CPT-06.8).
      prices: {
        title: "Prix de l'offre retenue",
        // The unit price after the figure of the price: `/ kg`.
        per: "/ {{unit}}",
        // An amount in the unit of the figure, with it: `4,36 € / l`.
        inTheUnit: "{{amount}} / {{unit}}",
        // The supplier, the pack and the price of the pack under the figure:
        // `Grossiste exemple, plaquette de 250 g à 2,23 € HT`.
        source: "{{supplier}}, {{pack}} à {{amount}} HT",
        // The same for an article with variants, after the variant of the offer, then the line it
        // prices: `64 %, Supermarché exemple, sachet de 1 kg à 13,95 € HT. Le prix d'une ligne
        // qui demande Chocolat noir, sans variante.`.
        sourceOfVariant: "{{variant}}, {{supplier}}, {{pack}} à {{amount}} HT",
        anyVariant: "{{since}}. Le prix d'une ligne qui demande {{name}}, sans variante.",
        // How the current price moved (recette rc.5, entry 32): unchanged since its day, or its
        // change from the price before, which opens it: `▼ -0,18 € (-4,1 %)`, `depuis le
        // 2 déc., avant 4,36 € / l`.
        unchangedSince: "Prix inchangé depuis le {{day}}",
        change: {
          both: "{{arrow}} {{amount}} ({{percent}})",
          amount: "{{arrow}} {{amount}}",
        },
        arrow: { more: "▲", less: "▼", same: "=" },
        changedOn: "depuis le {{day}}, ",
        before: "avant {{amount}}",
        // The chart of a history of three prices or more, in the unit of the figure, and the
        // periods of a long one.
        evolution: "Évolution, en € / {{unit}} HT",
        evolutionOfThePack: "Évolution, en € HT",
        period: {
          label: "Période de la courbe",
          sixMonths: "6 mois",
          oneYear: "1 an",
          all: "Tout",
        },
        // The labels of the lowest and the highest price on the curve, and what a click on a
        // point does, under its day and its amount in its tooltip.
        lowest: "min",
        highest: "max",
        tipHint: "Cliquer pour corriger",
        // The last prices of a long history, from the latest, each with its change.
        last: "Derniers prix",
        all: "Voir tout ({{total}})",
        fewer: "Voir moins",
        lastChange: {
          both: "{{amount}} ({{percent}})",
          amount: "{{amount}}",
        },
        noCurrent: "Aucun prix actuel",
        // The current price grown old, older than the days the station sets.
        old: {
          title: "Prix de plus de {{days}} jours",
          text: "Relevé il y a {{count}} jours. Saisis le prix du jour, même s'il n'a pas changé\u202f: les recettes cesseront de le signaler.",
        },
        // Saves the current amount again from today, as the price of the day.
        unchanged: "Le prix n'a pas changé",
        // The menu "…" of an offer opens the form of a new price in its card (CPT-8 of the
        // acceptance of 0.3.0-rc.1), named by the offer.
        changeThePrice: "Changer le prix",
        changeThePriceOf: "Changer le prix de l'offre {{offer}}",
        // A price dated tomorrow, which waits until its day.
        waiting: "Puis {{amount}} à partir du {{day}}.",
        none: "Aucun prix pour cette offre pour l'instant.",
        loadFailed: "Les prix de l'offre n'ont pas pu être chargés.",
        curve: "Courbe des prix de l'offre retenue",
        chart: "Les prix de l'offre retenue dans le temps",
        points: "Les points de la courbe, chacun ouvre son prix",
        listed: "Les prix de l'offre retenue, du plus ancien au plus récent :",
        // A price, as a point of the curve and its text alternative name it.
        point: {
          past: "{{amount}} le {{day}}",
          current: "{{amount}} le {{day}}, prix actuel",
          waiting: "{{amount}} le {{day}}, en attente",
        },
        // The form that saves a dated price.
        date: "À partir du",
        amount: "Nouveau prix HT",
        amountPlaceholder: "0,00 €",
        save: "Enregistrer",
        saving: "Enregistrement en cours",
        dateMissing: "Choisis le jour à partir duquel le prix compte.",
        dateRefused:
          "Choisis un jour entre le 1 janv. 2000 et demain : un prix s'enregistre le jour où il compte, ou la veille.",
        dateUnread: "Écris le jour comme 30 nov. 2026, 30/11/2026 ou 30/11.",
        dateAlreadyPriced: "Le {{day}} a déjà un prix : corrige-le depuis son point sur la courbe.",
        amountMissing: "Écris le montant du prix, comme 9,40.",
        amountRefused:
          "Écris un montant de zéro ou plus, avec une virgule avant les centimes, comme 9,40.",
        amountAmbiguous: "Une virgule avant les centimes, comme 9,40.",
        saved: "Le prix de {{amount}} du {{day}} est enregistré.",
        // A point of the curve opened: its amount corrected in place, or the price removed.
        // What a point opens: `Prix du 2 oct. 2026`, its amount, and what saves it.
        pointTitle: "Prix du {{day}}",
        correction: "Montant HT",
        euro: "€",
        corrected: "Le prix du {{day}} est maintenant de {{amount}}.",
        remove: "Supprimer ce prix",
        // The banner of a price removed, and what it says when the core kept the price.
        removedLater: "Prix du {{day}} supprimé.",
        notRemoved: "Le prix du {{day}} n'a pas été supprimé. {{why}}",
        // A price corrected after it was removed elsewhere, in another tab or by another person.
        gone: "Le prix du {{day}} n'existe plus\u202f: il a été supprimé entre-temps.",
        readAgainFailed: "Les prix n'ont pas pu être relus. Recharge la page.",
      },
      // The allergens and the values per 100 g of an ingredient or a product resold (CPT-26.3):
      // every other word of them is the core's.
      facts: {
        allergens: "Allergènes",
        values: "Valeurs pour 100 g",
        source: "D'après",
        // The button that opens the sheet of the facts (CPT-26.4): no ellipsis (G-26.3-1).
        modify: "Modifier",
      },
      // The sheet "Modifier" of the facts of an article for its label (CPT-26.4): its name on the
      // label, its allergens with the kinds of its gluten and its nuts, its traces, the source of
      // its values and its seven values per 100 g. The core writes the line "Sur l'étiquette".
      factsSheet: {
        text: "Le nom sur l'étiquette, les allergènes et les valeurs pour 100 g.",
        labelName: "Nom sur l'étiquette",
        labelNameHint:
          "Mets entre astérisques les mots à mettre en gras, les allergènes. Un article fait de plusieurs ingrédients recopie la liste que son fournisseur imprime.",
        labelNameEmptyHint:
          "Mets entre astérisques les mots à mettre en gras, les allergènes. Un article fait de plusieurs ingrédients recopie la liste que son fournisseur imprime. Vide, l'étiquette dit son nom.",
        onTheLabel: "Sur l'étiquette",
        allergens: "Allergènes",
        notTypedHint:
          "Aucun allumé à l'enregistrement\u202f: il n'en contient aucun. Tant qu'il n'est pas enregistré, il est à compléter.",
        cereals: "Céréales du gluten",
        cerealsHint:
          "Avec le gluten, au moins une céréale, comme l'annexe II les nomme. Partout où ses allergènes se disent, l'article et ses recettes disent «\u202fGluten (blé)\u202f»\u202f; les fruits à coque disent les leurs de la même façon.",
        nuts: "Fruits à coque",
        nutsHint:
          "Avec les fruits à coque, au moins un, comme l'annexe II les nomme. Partout où ses allergènes se disent, l'article et ses recettes les disent entre parenthèses, comme «\u202fFruits à coque (noisettes)\u202f».",
        traces: "Traces possibles",
        addTrace: "Ajouter",
        source: "D'après",
        values: "Valeurs pour 100 g",
        energy: "Énergie",
        fat: "Matières grasses",
        saturates: "dont saturées",
        carbohydrate: "Glucides",
        sugars: "dont sucres",
        protein: "Protéines",
        salt: "Sel",
        kcal: "kcal",
        grams: "g",
        valuesHint: "Les sept ensemble, ou aucune. 0 est une valeur.",
        cancel: "Annuler",
        save: "Enregistrer",
        saving: "Enregistrement…",
        // What the core refused, said on the field it names.
        refused: {
          labelName:
            "Mets les mots à mettre en gras entre deux astérisques, comme farine de *blé*, sur une ligne de 500 caractères au plus.",
          cereals: "Avec le gluten, choisis au moins une céréale.",
          nutKinds: "Avec les fruits à coque, choisis au moins l'un d'eux.",
          traces:
            "Un allergène qu'il contient n'est pas aussi une trace\u202f: retire-le des allergènes ou des traces.",
          incomplete: "Les sept valeurs se donnent ensemble\u202f: celle-ci manque.",
          belowZero: "Une valeur de 0 ou plus.",
          saturates:
            "Une valeur de 0 ou plus, et pas plus que les matières grasses, dont elles font partie.",
          sugars: "Une valeur de 0 ou plus, et pas plus que les glucides, dont ils font partie.",
          notANumber: "Écris un nombre, comme 8,1 ou 0,02.",
          source: "Choisis d'où viennent les valeurs.",
          notAFood: "Un emballage n'a ni allergènes, ni valeurs, ni nom sur l'étiquette.",
          failed:
            "Les allergènes et les valeurs n'ont pas pu être enregistrés. Réessaie dans un instant.",
        },
      },
      // The recipes the article is a component of.
      uses: {
        title: "Sert dans",
        none: "Aucune recette ne l'utilise.",
        loadFailed: "Les recettes qui l'utilisent n'ont pas pu être chargées.",
        noCategory: "Sans catégorie",
      },
      // What the last change of the price of the preferred offer did (CPT-15.2): the core writes
      // the rest.
      priceChange: {
        loadFailed: "Ce que le dernier changement de prix a fait n'a pas pu être chargé.",
      },
    },
  },
  // The journal of changes, read on the screen Activité.
  // The Réglages of this station, its tab Assistant (CPT-24.2, ia1.html views 1 and 1 bis).
  // The window Réglages (CPT-25.28): its panes as the tabs of its toolbar.
  settings: {
    panes: "Réglages",
    // The pane Établissement: the venue, its work and its energy (acceptance of 0.3.0-rc.2, CPT-35).
    venue: {
      tab: "Établissement",
      loadFailed: "Les réglages de l'établissement n'ont pas pu être lus.",
      unreachable: `${PRODUCT_NAME} ne répond pas. Réessaie dans un instant.`,
      changeFailed:
        "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
      name: "Nom",
      nameSaid: "Dans la barre latérale et en tête des fiches imprimées.",
      namePlaceholder: "Le nom de ton établissement",
      nameMissing: "Écris le nom de l'établissement.",
      nameRefused: "Écris un nom d'une ligne, de 120 caractères au plus.",
      // The logo and the colour of the venue (CPT-27.25), and the popover "Changer" opens.
      logo: "Logo et couleur",
      logoSaid:
        "En tête du dossier PDF : sa couverture, un filet sur chaque page et ses graphiques",
      changeLogo: "Changer",
      colour: "Couleur",
      colourSaid:
        "Foncée, pour le blanc du logo ; imprimée en noir et blanc, elle reste un gris foncé.",
      logoRefused: "Choisis une icône du catalogue.",
      colourRefused: "Choisis une des couleurs proposées.",
      timeZone: "Fuseau horaire",
      timeZoneHint: "Il dit quel jour on est : un prix daté de demain attend minuit pour compter.",
      timeZoneRefused: "Choisis un fuseau horaire de la liste.",
      vat: "TVA",
      subjectToVat: "Assujettie à la TVA",
      notSubjectToVat: "Sans TVA",
      changeFromADate: "Changer à partir d'une date",
      // The history under a setting, named with it, and a value that waits for its day.
      history: "Historique : {{name}}",
      coming: "à venir",
      // The work: the target hourly rate.
      work: "Le travail",
      rate: "Taux horaire cible",
      perHour: "de l'heure",
      rateSaid:
        "Ce que vaut une heure de ton travail : chaque minute d'une étape le coûte à la recette.",
      // The production hours.
      productionHours: "Les heures de production",
      hours: "Heures de production",
      perMonth: "par mois",
      // The energy: the price of the kWh.
      energy: "L'énergie",
      kwhPrice: "Prix du kWh",
      kwh: "le kWh",
      kwhSaid: "Hors taxes, celui de ton contrat. L'énergie de chaque étape le compte.",
      kwhMissing: "Saisis le prix du kWh pour compter l'énergie des étapes.",
      // A line of the history of the price: `0,25 € le kWh`.
      kwhLine: "{{amount}} le kWh",
      // The sheet of a setting changed from a date, and its history.
      sheet: {
        rateTitle: "Changer le taux horaire cible",
        rateText: "Les jours d'avant gardent leur taux.",
        hoursTitle: "Changer les heures de production",
        hoursText: "Les jours d'avant gardent leurs heures.",
        kwhTitle: "Changer le prix du kWh",
        kwhText: "Les jours d'avant gardent leur prix.",
        from: "À partir du",
        amount: "Taux horaire",
        kwhPrice: "Prix du kWh",
        hoursPerWeek: "Heures par semaine",
        weeksPerYear: "Semaines par an",
        history: "Historique",
        // The buttons of a line of the history, named with the line: `Corriger 20,00 € de l'heure`.
        correct: "Corriger {{line}}",
        remove: "Retirer {{line}}",
        correction: "Correction de {{line}}",
        cancel: "Annuler",
        save: "Enregistrer",
        saving: "Enregistrement en cours",
        saveCorrection: "Corriger",
        correcting: "Correction en cours",
        dateMissing: "Choisis le jour à partir duquel la valeur compte.",
        dateUnread: "Écris le jour comme 30 nov. 2026, 30/11/2026 ou 30/11.",
        dateTaken: "Le {{day}} a déjà une valeur : corrige-la dans l'historique.",
        amountMissing: "Écris le taux horaire, comme 20,00 €.",
        amountAmbiguous: "Une virgule avant les centimes, comme 20,00 €.",
        amountRefused: "Écris un taux au-dessus de zéro, comme 20,00 €.",
        kwhPriceMissing: "Écris le prix du kWh, comme 0,25 €.",
        kwhPriceAmbiguous: "Une virgule avant les centimes, comme 0,25 €.",
        kwhPriceRefused: "Écris un prix au-dessus de zéro, comme 0,25 €.",
        hoursPerWeekMissing: "Écris les heures par semaine, comme 30.",
        hoursPerWeekRefused: "Écris des heures au-dessus de zéro, 168 au plus, comme 30.",
        weeksPerYearMissing: "Écris les semaines par an, comme 46.",
        weeksPerYearRefused: "Écris un nombre entier de semaines, de 1 à 52, comme 46.",
        gone: "Cette valeur n'est plus dans l'historique.",
      },
    },
    general: {
      tab: "Général",
      appearance: "Apparence",
      appearances: {
        automatic: "Automatique",
        light: "Clair",
        dark: "Sombre",
      },
      notChoosable: `Ce Mac reste en clair\u202f: son macOS n'a pas d'apparence sombre.`,
      loadFailed: "L'apparence n'a pas pu être lue.",
      // When a price grows old, a number of days typed beside "jours".
      oldPrice: "Un prix devient ancien après",
      oldPriceHint:
        "Les articles, leurs offres et les recettes le signalent ensuite, jusqu'au prochain prix relevé.",
      oldPriceDays: "Nombre de jours après lequel un prix devient ancien",
      oldPriceAfter: "jours",
      oldPriceRefused: "Écris un nombre entier de jours, de 1 à 3650.",
      oldPriceLoadFailed: "Le nombre de jours n'a pas pu être lu.",
      // The parts the costs, the margins and the markup rates count, chosen for the station.
      counted: {
        title: "Ce que comptent les coûts",
        material: "Matière",
        materialSaid: "Toujours comptée, au prix des offres retenues.",
        labour: "Main d'oeuvre",
        labourSaid: "Le temps de travail des étapes, au taux horaire cible de l'établissement.",
        energy: "Énergie",
        energySaid: "Ce que consomment les appareils des étapes, au prix du kWh.",
        workshop: "Part de l'atelier",
        workshopSaid:
          "Les charges fixes, portées par le temps de travail au coût horaire de l'atelier.",
        loadFailed: "Ce que comptent les coûts n'a pas pu être lu.",
      },
    },
    data: {
      tab: "Données",
      folder: "Dossier des données",
      showInFinder: "Afficher dans le Finder",
      lastExport: "Dernier export",
      lastExportShown: "{{day}}, {{file}}",
      noExport: "Aucun export depuis ce poste",
      export: "Exporter",
      import: "Importer",
      importSaid: "Remplace les données de ce poste",
      importButton: "Importer",
      loadFailed: "Les données de ce poste n'ont pas pu être lues.",
    },
    assistant: {
      tab: "Assistant",
      lastChange: "Dernière modification\u202f: {{day}}, {{time}}",
      noAssistant: "Aucun assistant",
      names: "Noms des assistants",
      nameOf: "Nom de {{declared}}",
      declared: "Se déclare {{declared}}",
      namesHint: `Le nom que ${PRODUCT_NAME} dit de chaque assistant. Vide, il reprend son nom par défaut.`,
      noChange: `Aucun assistant n'a encore modifié les données de ${PRODUCT_NAME}.`,
      connect: "Brancher un assistant",
      install: "Installer dans Claude",
      installSaid: "Claude affiche alors son écran d'installation : clique sur Installer.",
      installOpened: `Claude est ouvert sur l'installation de ${PRODUCT_NAME} : clique sur Installer.`,
      installFailed: "Claude n'a pas pu s'ouvrir. Installe Claude pour Mac, puis réessaie.",
      other: "Autre assistant",
      copy: "Copier",
      entryWhere: "Dans la configuration de l'assistant, sous mcpServers.",
      copied: "Copiée. Colle-la dans la configuration de l'assistant, sous mcpServers.",
      inComptoir: `IA dans ${PRODUCT_NAME}`,
      reading: "Lecture par IA",
      key: "Clé API Anthropic",
      save: "Enregistrer la clé",
      checking: "Vérification de la clé",
      keptWhere: `Gardée dans le trousseau de ce Mac, jamais dans les données de ${PRODUCT_NAME} ni dans un export.`,
      makeAKey: "Créer une clé",
      keptEnding: "Dans le trousseau de ce Mac, se termine par {{ending}}",
      replace: "Remplacer",
      remove: "Retirer",
      removing: "Retrait de la clé",
      spending: "Dépenses de lecture par IA",
      showMonths: "Afficher les 12 derniers mois",
      hideMonths: "Masquer les mois",
      months: "Dépenses de lecture par IA, mois par mois",
      monthSaid: "{{month}}\u202f: {{said}}",
      leaves: `À chaque lecture que tu demandes, ${PRODUCT_NAME} envoie à Anthropic le fichier à lire et les noms de tes articles et de tes recettes. Jamais tes prix, tes coûts ni ton journal.`,
      keyEmpty: "Colle la clé que te donne Anthropic.",
      keyTooLong: "Cette clé est trop longue\u202f: colle-la de nouveau, sans rien autour.",
      keyNotOneWord:
        "Une clé est d'un seul tenant\u202f: colle-la de nouveau, sans espace ni retour à la ligne.",
      keyRefused: "Clé refusée par Anthropic. Vérifie-la et colle-la de nouveau.",
      providerUnreachable: "Anthropic n'a pas pu être joint. Vérifie la connexion et réessaie.",
      loadFailed: "Les réglages de l'assistant n'ont pas pu être lus.",
    },
    // The pane Mises à jour (CPT-25.29).
    updates: {
      tab: "Mises à jour",
      running: `${PRODUCT_NAME} {{version}}`,
      available: `${PRODUCT_NAME} {{version}} est disponible`,
      notChecked: "Pas encore vérifié",
      checking: "Recherche en cours",
      upToDate: "À jour, vérifié {{checked}}",
      youHave: "Tu as la {{running}}, vérifié {{checked}}",
      failed: "{{reason}} Dernière recherche {{checked}}.",
      checkNow: "Rechercher maintenant",
      install: "Installer et redémarrer",
      installing: "Installation en cours",
      notes: "Nouveautés",
      automatic: "Rechercher automatiquement",
      automaticSaid: "Une fois par jour, au démarrage",
      loadFailed: "Les mises à jour n'ont pas pu être lues.",
    },
    notAnswered: `${PRODUCT_NAME} n'a pas pu répondre à cette demande.`,
  },
  // The updates in the background (CPT-25.29): the card at the foot of the sidebar and the window
  // of the notes.
  updates: {
    ready: `${PRODUCT_NAME} {{version}} est prêt`,
    readySaid: `Il s'installe quand tu quittes ${PRODUCT_NAME}.`,
    restart: "Redémarrer",
    news: "Nouveautés",
    available: `${PRODUCT_NAME} {{version}} est disponible`,
    youHave: "Tu as la version {{running}}. Tes données restent sur ce Mac.",
    checking: "Recherche des mises à jour",
    checkingSaid: "Tu as la version {{running}}.",
    upToDate: `${PRODUCT_NAME} est à jour`,
    upToDateSaid: "Tu as la version {{running}}, la plus récente.",
    failed: "La mise à jour n'a pas pu être installée.",
    failedSaid: `{{reason}} ${PRODUCT_NAME} et tes données n'ont pas changé.`,
    later: "Plus tard",
    install: "Installer et redémarrer",
    installing: "Installation en cours",
    ok: "OK",
    loadFailed: "Les mises à jour n'ont pas pu être lues.",
  },
  // Prévisionnel (CPT-27.10): its entries, the toolbar every screen of it shares, what it needs
  // before it starts and its summary. Every figure and sentence of the forecast is the core's.
  forecast: {
    entries: {
      summary: "Synthèse",
      sales: "Ventes",
      year: "L'année",
      charges: "Charges",
      investments: "Investissements",
      financing: "Financement",
      cash: "Trésorerie",
      threeYears: "Sur 3 ans",
      scenarios: "Scénarios",
    },
    toolbar: {
      scenario: "Scénario",
      base: "Base",
      scenarioNamed: "Scénario\u202f: {{scenario}}",
    },
    export: {
      open: "Exporter",
      title: "Exporter le prévisionnel",
      text: "Un classeur Excel, une feuille par partie, pour ton comptable.",
      format: "Format",
      workbook: "Classeur Excel",
      parts: "Les parties",
      scenarios: "Les scénarios",
      cancel: "Annuler",
      export: "Exporter",
      exporting: "Export en cours",
      loadFailed: "Ce qu'il y a à exporter n'a pas pu être lu.",
      failed: "Le classeur n'a pas pu être exporté. Réessaie dans un instant.",
      // The tab "Dossier PDF" (CPT-27.16, `Previsionnel-export-pdf`).
      dossier: "Dossier PDF",
      dossierText:
        "Un dossier PDF en A4 paysage, pour une banque, une mairie ou un partenaire\u202f: les chiffres et les hypothèses écrites.",
      head: "L'en-tête",
      headSaid: "Le logo et la couleur de ta fiche Établissement",
      venueWithoutName: "Ton établissement",
      presentation: "Ta présentation",
      presentationHint: "Ce que tu fais, pour qui, où, et pourquoi ça marchera.",
      presentationSaid: "Reprise en page 2 du dossier.",
      facts: {
        activity: "Activité",
        place: "Lieu",
        opening: "Ouverture",
        status: "Statut",
      },
      placeHint: "Où, en quelques mots\u202f: un local, un quartier, un marché",
      statusHint: "Ta forme juridique et ton régime",
      notKept: "Ce texte n'a pas pu être gardé. Réessaie dans un instant.",
      pages: "Les pages",
      dossierFailed: "Le dossier n'a pas pu être exporté. Réessaie dans un instant.",
    },
    empty: {
      needs: "Ce qu'il faut avant de commencer",
      starting: "Démarrage en cours",
      startFailed: "Le prévisionnel n'a pas pu commencer. Réessaie dans un instant.",
    },
    summary: {
      loadFailed: "Le prévisionnel n'a pas pu être lu.",
      inspector: "Ce qui te reste",
      missingNamed: "{{action}}\u202f: {{missing}}",
      sales: {
        sale: "Vente",
        turnover: "Chiffre d'affaires",
        variableCosts: "Coûts variables",
        margin: "Marge",
      },
    },
    // Ventes (CPT-27.11): the words of its frame; every figure and sentence of a sale is the core's.
    sales: {
      loadFailed: "Les ventes n'ont pas pu être lues.",
      inspector: "Vente",
      list: {
        title: "Ce que tu penses vendre",
        meta: "chacune à sa façon",
        add: "Ajouter une vente",
      },
      visitors: {
        title: "Clients par jour ouvert",
        winter: "Hiver",
        summer: "Été",
      },
      basket: {
        title: "Le panier type",
        meta: "des produits de la carte",
        change: "Changer le panier",
        sheetTitle: "Le panier type de {{name}}",
        sheetText: "Ce qu'un client prend en moyenne, parmi les produits du canal {{channel}}.",
        products: "Produits du canal",
        quantity: "Quantité de {{name}}",
        loadFailed: "Les produits du canal n'ont pas pu être lus.",
      },
      amount: {
        title: "Sur l'année",
        spread: "Réparti par mois",
        spreadMeta: "en % de l'année",
      },
      // The market (CPT-27.27, `Previsionnel-ventes-volumes`, `Previsionnel-ventes-volumes-montant`).
      market: {
        title: "Par marché",
        meta: "aux prix du canal {{channel}}",
        oneAmountMeta: "ce que rapporte le stand",
        how: "Comment",
        ways: {
          product_by_product: "Produit par produit",
          one_amount: "Montant par marché",
        },
        pieces: "Pièces de {{name}}",
        add: "Ajouter un produit",
        oneAmount: "Montant par marché",
        costRate: "Coûts variables",
        ofTheChannel: "ceux du canal",
        markets: "Marchés",
        perMonth: "par mois",
      },
      // The gathering (CPT-27.27, `Previsionnel-ventes-rdv`).
      gathering: {
        title: "Chaque date",
        meta: "le prix par personne, les participants",
        price: "Prix",
        winter: "Hiver",
        summer: "Été",
        formula: "Formule",
        hours: "Travail par date",
        dates: "Les dates",
        perMonth: "par mois",
        helper: "L'extra",
        eachDate: "à chaque date",
        costPerDate: "Coût par date",
        helperNamed: "Extra, {{sale}}",
      },
      cost: {
        title: "Son coût",
        incomplete: "incomplet",
        givePrice: "Donner un prix",
      },
      source: {
        title: "D'où ça vient",
        label: "Source",
        named: "Source\u202f: {{source}}",
        measured: "Mesuré",
        contract: "Contrat",
        quote: "Devis",
        survey: "Sondage",
        estimated: "Estimé",
        to_estimate: "À estimer",
        note: "Note",
        notePlaceholder:
          "D'où vient ce chiffre, ce qui pourrait le faire bouger, ce qu'il reste à vérifier.",
        inTheExport: "Reprise dans l'export, avec l'hypothèse.",
      },
      creation: {
        text: "Elle se prévoit comme elle se vend.",
        name: "Nom",
        channel: "Canal",
        chosen: "{{label}}\u202f: {{value}}",
        how: "Comment elle se prévoit",
        ways: {
          visitors_and_basket: {
            title: "Fréquentation × panier",
            text: "des clients par jour, un panier type",
          },
          by_market: {
            title: "Par marché",
            text: "produit par produit, ou un montant par marché",
          },
          gathering: { title: "Rendez-vous", text: "des dates, des participants, un prix" },
          amount_over_the_year: { title: "Montant sur l'année", text: "réparti par mois" },
        },
        winter: "Clients par jour l'hiver",
        summer: "Clients par jour l'été",
        markets: "Marchés par mois",
        placement: "Emplacement",
        formula: "Formule",
        price: "Prix par personne",
        dates: "Dates par mois",
        people: "Participants",
        amount: "Sur l'année",
        cancel: "Annuler",
        add: "Ajouter",
        adding: "Ajout en cours",
      },
      menu: {
        actions: "Actions de {{name}}",
        rename: "Renommer",
        delete: "Supprimer",
        renamingTitle: "Renommer {{name}}",
        renaming: "Enregistrement en cours",
        save: "Enregistrer",
        deleted: "Vente supprimée\u202f: {{name}}.",
        notDeleted: "La vente «\u202f{{name}}\u202f» n'a pas été supprimée. {{why}}",
        failed: "Réessaie dans un instant.",
      },
      // What the screen says of a refusal of the core, by its kind, on the field it names.
      refused: {
        belowZero: "Écris une valeur de 0 ou plus.",
        valueMissing: "Écris une valeur.",
        notANumber: "Écris un nombre, comme 12 ou 0,5.",
        sharesNotWhole: "Les mois font 100\u00a0% en tout, chacun 0\u00a0% ou plus.",
        nameMissing: "Écris le nom de la vente.",
        nameRefused: "Écris un nom d'une ligne, de 120 caractères au plus.",
        nameTaken: "Une autre vente porte déjà ce nom.",
        noteRefused: "Cette note ne peut pas être gardée.",
        listedTwice: "Un produit est compté deux fois.",
        notOnTheChannel: "Un produit n'est pas vendu sur ce canal.",
        channelGone: "Ce canal n'existe plus.",
        formulaGone: "Cette recette n'existe plus.",
        saleGone: "Cette vente n'existe plus.",
        unreachable: `${PRODUCT_NAME} ne répond pas. Réessaie dans un instant.`,
        failed: "La vente n'a pas été modifiée. Réessaie dans un instant.",
      },
    },
    // L'année (CPT-27.12): the words of its frame and of its calendar; every figure and line of
    // the year is the core's.
    year: {
      loadFailed: "L'année n'a pas pu être lue.",
      days: "Jours ouverts",
      daysOf: "Jours ouverts en {{month}}",
      season: "Saison",
      seasonDetail: "hiver ou été",
      seasonOf: "Saison en {{month}}\u202f: {{season}}",
      seasons: { winter: "Hiver", summer: "Été", closed: "\u2013" },
      // What the screen says of a refusal of the core, on the field of the month.
      refused: {
        days: "Écris de 0 aux jours du mois, entiers ou demis, comme 22 ou 22,5.",
        valueMissing: "Écris un nombre de jours.",
        notANumber: "Écris un nombre, comme 22 ou 22,5.",
        unreachable: `${PRODUCT_NAME} ne répond pas. Réessaie dans un instant.`,
        failed: "Le mois n'a pas été modifié. Réessaie dans un instant.",
      },
    },
    // Trésorerie and Sur 3 ans (CPT-27.29): every figure, row and sentence is the core's.
    cash: {
      loadFailed: "La trésorerie n'a pas pu être lue.",
    },
    threeYears: {
      loadFailed: "Les trois années n'ont pas pu être lues.",
    },
    // Scénarios (CPT-27.14): the words of its frame and of its sheets; every figure, tone and
    // sentence of a scenario is the core's.
    scenarios: {
      loadFailed: "Les scénarios n'ont pas pu être lus.",
      new: "Nouveau scénario",
      newText: "Une copie de la base, sans changement, que tu changes ensuite.",
      name: "Nom",
      create: "Créer",
      creating: "Création en cours",
      cancel: "Annuler",
      addChange: "Ajouter un changement",
      removeChange: "Retirer le changement\u202f: {{title}}",
      changeRemoved: "Changement retiré\u202f: {{title}}.",
      changeNotRemoved: "Le changement «\u202f{{title}}\u202f» n'a pas été retiré. {{why}}",
      deleted: "Scénario supprimé\u202f: {{name}}.",
      change: {
        text: "Ce que le scénario change, à côté de sa valeur dans la base.",
        subject: "Ce qui change",
        value: "Valeur",
        newValue: "Nouvelle valeur",
        aMonth: "Par mois ouvert",
        inTheBase: "Dans la base\u202f: {{value}}",
        inTheBaseOverTheYear: "Dans la base\u202f: {{value}} sur l'année",
        add: "Ajouter",
        adding: "Ajout en cours",
        loadFailed: "Ce que le scénario peut changer n'a pas pu être lu.",
      },
    },
    // Charges (CPT-27.28): the words of its frame and of the fields of its inspectors; every
    // figure, row and sentence of a charge is the core's.
    charges: {
      loadFailed: "Les charges n'ont pas pu être lues.",
      inspector: "Charge",
      table: { charge: "Charge", range: "Fourchette", kept: "Retenu", note: "Note" },
      add: {
        charge: "Ajouter une charge",
        member: "Ajouter une personne",
        // What a charge added to each section is (gap G-27.28-3).
        text: {
          eachMonth: "Une charge de chaque mois, à estimer.",
          eachYear: "Une charge de chaque année, payée dans son mois, à estimer.",
          sharesOfSales: "Une charge en part des ventes, à estimer.",
          start: "Une charge du démarrage, à estimer.",
          staff: "Une personne payée à l'heure, cotisations comprises.",
        },
      },
      amount: {
        title: "Le montant",
        perMonth: "par mois",
        perYear: "par an",
        low: "Basse",
        high: "Haute",
        kept: "Retenu",
      },
      vat: "TVA",
      changes: {
        title: "Dans le temps",
        meta: "si le montant change",
        from: "À partir de",
        amount: "Montant",
        remove: "Retirer le changement de {{from}}",
        cancel: "Retirer ce changement",
        add: "Ajouter un changement",
      },
      year: {
        title: "Dans l'année",
        month: "Payée en",
        nature: "Nature",
        charge: "Une charge",
        tax: "Un impôt ou une taxe",
      },
      share: {
        title: "La part",
        meta: "des ventes",
        rate: "Taux",
        on: "Sur quelles ventes",
        which: "Ventes",
        every: "Toutes les ventes",
        named: "Celles choisies",
        yes: "Comptée",
        no: "Pas comptée",
      },
      start: {
        amount: "Montant",
        counted: "Compté",
        cash: "Trésorerie seulement",
        charge: "Charge de l'année 1",
      },
      staff: {
        cost: "Le coût",
        costMeta: "cotisations comprises",
        hourly: "De l'heure",
        hours: "Les heures",
        hoursMeta: "par mois",
      },
      you: {
        rate: "Taux",
        base: "Sur",
        onTurnover: "Le chiffre d'affaires",
        onResult: "Le résultat",
        pay: "Net par mois",
        eachMonth: "Chaque mois",
        eachQuarter: "Chaque trimestre",
      },
      note: { title: "Note" },
      menu: {
        name: "Nom",
        description: "Description",
        deleted: "Charge supprimée\u202f: {{name}}.",
        memberDeleted: "Personne supprimée\u202f: {{name}}.",
        notDeleted: "«\u202f{{name}}\u202f» n'a pas été supprimé. {{why}}",
      },
      // What the screen says of a refusal of the core, by its kind, on the field it names.
      refused: {
        belowZero: "Écris une valeur de 0 ou plus.",
        range: "La basse ne dépasse pas la haute.",
        rate: "Écris un taux de 0 à 100\u00a0%.",
        monthChanged: "Ce mois a déjà son changement.",
        description: "Écris une description d'une ligne, de 120 caractères au plus.",
        valueMissing: "Écris une valeur.",
        notANumber: "Écris un nombre, comme 180 ou 17,50.",
        nameMissing: "Écris un nom.",
        nameRefused: "Écris un nom d'une ligne, de 120 caractères au plus.",
        nameTaken: "Ce nom est déjà pris.",
        noteRefused: "Cette note ne peut pas être gardée.",
        listedTwice: "Une vente est comptée deux fois.",
        saleGone: "Cette vente n'existe plus.",
        changeGone: "Ce changement n'existe plus.",
        chargeGone: "Cette charge n'existe plus.",
        memberGone: "Cette personne n'existe plus.",
        depreciation: "Écris un nombre d'années de 1 ou plus, ou laisse vide.",
        wholeNumber: "Écris un nombre entier, comme 5.",
        months: "Écris une durée de 1 à 360 mois.",
        deferral: "Écris un différé de 0 à 24 mois.",
        yearlyRate: "Écris un taux de 0\u00a0% ou plus.",
        month: "Choisis un mois des trois années.",
        change: "Écris une évolution de \u2212100\u00a0% ou plus, comme 8 ou \u22125.",
        firstMonthDays:
          "Un mois aurait plus de jours ouverts qu'il n'a de jours\u202f: change d'abord ses jours dans L'année.",
        investmentGone: "Cet investissement n'existe plus.",
        financingGone: "Ce prêt ou cette aide n'existe plus.",
        alreadyChanged: "Le scénario change déjà cette valeur.",
        nothingToChange: "Il n'y a plus rien à changer ici.",
        scenarioGone: "Ce scénario n'existe plus.",
        unreachable: `${PRODUCT_NAME} ne répond pas. Réessaie dans un instant.`,
        failed: "Rien n'a été modifié. Réessaie dans un instant.",
      },
    },
    // Investissements (CPT-27.13): the words of its frame; every figure and sentence of an
    // investment is the core's.
    investments: {
      loadFailed: "Les investissements n'ont pas pu être lus.",
      inspector: "Investissement",
      table: { item: "Poste", range: "Fourchette", kept: "Retenu", depreciation: "Amorti" },
      add: "Ajouter un investissement",
      addText: "Un investissement à estimer, que tu complètes ensuite.",
      depreciation: {
        title: "Amortissement",
        over: "Sur",
        years: "ans",
        perYear: "Par an",
        text: "Compté dans le résultat, pas dans la trésorerie. Laisse vide pour ne pas l'amortir.",
      },
      category: {
        label: "Catégorie",
        new: "Nouvelle catégorie",
        name: "Nom de la catégorie",
      },
      deleted: "Investissement supprimé\u202f: {{name}}.",
    },
    // Financement (CPT-27.13): the words of its frame; every figure and sentence of the financing
    // is the core's.
    financing: {
      loadFailed: "Le financement n'a pas pu être lu.",
      inspector: "Financement",
      add: "Ajouter un prêt ou une aide",
      addLoan: "Un prêt",
      addAid: "Une aide",
      addLoanTitle: "Ajouter un prêt",
      addAidTitle: "Ajouter une aide",
      addLoanText: "Un prêt à estimer, que tu complètes ensuite.",
      addAidText: "Une aide à estimer, versée dans son mois, que tu complètes ensuite.",
      amount: "Montant",
      loan: {
        title: "Le prêt",
        rate: "Taux",
        months: "Durée",
        deferral: "Différé",
        monthsAfter: "mois",
        cost: "Ce qu'il coûte",
        costText:
          "Le capital remboursé sort du compte sans être une charge\u202f; seuls les intérêts entrent dans le résultat.",
      },
      aid: { title: "L'aide", month: "Versée en" },
      own: {
        kind: "Ce que tu mets toi-même",
        title: "Le montant",
        text: "Il paie le départ avec les prêts.",
      },
      loanDeleted: "Prêt supprimé\u202f: {{name}}.",
      aidDeleted: "Aide supprimée\u202f: {{name}}.",
    },
  },
  activity: {
    title: "Activité",
    // The subtitle when no request waits: changes listed, or none (CPT-16.4); with requests
    // waiting, their count as the core writes it.
    subtitle: "Ce qui a changé, du plus récent au plus ancien",
    noneSubtitle: "Aucune modification",
    who: "Qui",
    all: "Tout",
    search: "Chercher",
    noMatch: "Aucune modification ne correspond.",
    none: "Rien n'a encore changé",
    noneExplanation:
      "Chaque création, modification ou suppression s'écrira ici, avec son auteur et l'heure.",
    loadFailed: "L'activité n'a pas pu être chargée.",
    more: "Voir les modifications plus anciennes",
    loadingMore: "Chargement en cours",
    moreFailed: "Les modifications suivantes n'ont pas pu être chargées. Réessaie.",
    // The requests of an assistant to validate, on top of the journal (CPT-16.4): every word of a
    // request and its count are the core's.
    requests: {
      title: "À valider",
      refuse: "Refuser",
      accept: "Valider",
      refusing: "Refus en cours",
      accepting: "Validation en cours",
      notSent: "La réponse n'a pas pu être envoyée. Réessaie.",
      loadFailed: "Les demandes à valider n'ont pas pu être chargées.",
      // The inspector of the request selected (CPT-16.21): every word of a request is the core's.
      inspector: "Inspecteur de la demande",
      readFailed: "La demande n'a pas pu être lue.",
    },
    // The inspector of a change selected, its sheet and its banner (CPT-16.13): every word of the
    // change, the sentence of the sheet and the banner's are the core's.
    change: {
      inspector: "Inspecteur du changement",
      readFailed: "Le changement n'a pas pu être lu.",
      theChange: "Le changement",
      whatItChanges: "Ce que ça change",
      undo: "Annuler ce changement",
      restore: "Rétablir le changement",
      restoring: "Rétablissement en cours",
      undoing: "Annulation en cours",
      noLongerUndoes: "Ne s'annule plus",
      ask: "Annuler ce changement ?",
      keep: "Garder",
      confirm: "Annuler le changement",
      bannerAction: "Rétablir",
      notUndone: "Le changement n'a pas été annulé. {{why}}",
      notRestored: "Le changement n'a pas été rétabli. {{why}}",
    },
    // The tag of a change an undo undid, while that undo is in effect.
    undone: "Annulé",
    // What an actor is, said by its badge on the line of a change.
    actorKind: {
      person: "Poste",
      assistant: "Assistant",
      system: "Système",
    },
    // What an undo did, after its actor's name and before the name of its object, whatever its
    // kind and its action (CPT-16.9).
    undid: "a annulé un changement de",
    // What an actor did, after its name and before the name of its object, by kind of object and
    // action (`said-change.ts` gives the object).
    said: {
      article: {
        created: "a créé l'article",
        changed: "a modifié l'article",
        deleted: "a supprimé l'article",
      },
      supplier: {
        created: "a créé le fournisseur",
        changed: "a modifié le fournisseur",
        deleted: "a supprimé le fournisseur",
      },
      variant: {
        created: "a ajouté une variante à",
        changed: "a modifié une variante de",
        deleted: "a supprimé une variante de",
      },
      offer: {
        created: "a ajouté une offre de {{supplier}} à",
        changed: "a modifié l'offre de {{supplier}} pour",
        deleted: "a supprimé l'offre de {{supplier}} pour",
      },
      purchasePrice: {
        created: "a ajouté un prix à",
        changed: "a corrigé un prix de",
        deleted: "a supprimé un prix de",
      },
      recipe: {
        created: "a créé la recette",
        changed: "a modifié la recette",
        deleted: "a supprimé la recette",
      },
      component: {
        created: "a ajouté {{component}} à",
        changed: "a modifié",
        deleted: "a retiré {{component}} de",
      },
      step: {
        created: "a ajouté une étape à",
        changed: "a modifié une étape de",
        deleted: "a supprimé une étape de",
      },
      category: {
        created: "a créé la catégorie",
        changed: "a modifié la catégorie",
        deleted: "a supprimé la catégorie",
      },
      venue: {
        created: "a créé l'établissement",
        changed: "a modifié l'établissement",
        deleted: "a supprimé l'établissement",
      },
      fixedCharge: {
        created: "a créé la charge fixe",
        changed: "a modifié la charge fixe",
        deleted: "a supprimé la charge fixe",
      },
      fixedChargeAmount: {
        created: "a ajouté un montant à la charge fixe",
        changed: "a corrigé un montant de la charge fixe",
        deleted: "a retiré un montant de la charge fixe",
      },
      targetHourlyRate: {
        created: "a fixé le taux horaire cible à partir du",
        changed: "a corrigé le taux horaire cible du",
        deleted: "a retiré le taux horaire cible du",
      },
      productionHours: {
        created: "a fixé les heures de production à partir du",
        changed: "a corrigé les heures de production du",
        deleted: "a retiré les heures de production du",
      },
      appliance: {
        created: "a créé l'appareil",
        changed: "a modifié l'appareil",
        deleted: "a supprimé l'appareil",
      },
      kwhPrice: {
        created: "a fixé le prix du kWh à partir du",
        changed: "a corrigé le prix du kWh du",
        deleted: "a retiré le prix du kWh du",
      },
      channel: {
        created: "a créé le canal",
        changed: "a modifié le canal",
        deleted: "a supprimé le canal",
      },
      sale: {
        created: "a mis en vente {{product}} sur le canal",
        changed: "a modifié la vente de {{product}} sur le canal",
        deleted: "a arrêté la vente de {{product}} sur le canal",
      },
      salePackaging: {
        created: "a ajouté l'emballage {{article}} à {{product}} sur le canal",
        changed: "a modifié l'emballage {{article}} de {{product}} sur le canal",
        deleted: "a retiré l'emballage {{article}} de {{product}} sur le canal",
      },
      invoice: {
        created: "a ajouté la facture",
        changed: "a enregistré la facture",
        deleted: "a supprimé la facture",
      },
      forecast: {
        created: "a commencé le prévisionnel",
        changed: "a modifié le prévisionnel",
        deleted: "a supprimé le prévisionnel",
      },
      forecastSale: {
        created: "a ajouté la vente",
        changed: "a modifié la vente",
        deleted: "a supprimé la vente",
      },
      forecastCharge: {
        created: "a ajouté la charge",
        changed: "a modifié la charge",
        deleted: "a supprimé la charge",
      },
      forecastStaffMember: {
        created: "a ajouté la personne",
        changed: "a modifié la personne",
        deleted: "a supprimé la personne",
      },
      forecastInvestment: {
        created: "a ajouté l'investissement",
        changed: "a modifié l'investissement",
        deleted: "a supprimé l'investissement",
      },
      forecastFinancing: {
        created: "a ajouté le financement",
        changed: "a modifié le financement",
        deleted: "a supprimé le financement",
      },
      forecastScenario: {
        created: "a ajouté le scénario",
        changed: "a modifié le scénario",
        deleted: "a supprimé le scénario",
      },
      other: {
        created: "a créé un objet",
        changed: "a modifié un objet",
        deleted: "a supprimé un objet",
      },
    },
  },
  unit: {
    gram: "Gramme",
    kilogram: "Kilogramme",
    millilitre: "Millilitre",
    litre: "Litre",
    piece: "Pièce",
  },
} as const;
