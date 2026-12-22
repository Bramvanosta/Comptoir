import { CATALOGUE } from "@comptoir/icons";
import { type ReactElement, useState } from "react";
import {
  BadgeColour,
  BotIcon,
  Button,
  ButtonSize,
  ButtonVariant,
  CalendarIcon,
  Callout,
  CalloutTone,
  CardFootTone,
  CardGrid,
  ChannelCard,
  ChannelGrid,
  type ChannelSold,
  ChannelTone,
  CircleCheckIcon,
  CoffeeIcon,
  ColumnAlign,
  CroissantIcon,
  EggIcon,
  EmptyState,
  EventRow,
  Field,
  FieldGrid,
  FieldGridColumns,
  FigureCell,
  FlameIcon,
  HandIcon,
  type IconChoice,
  IconGrid,
  IconSearch,
  IconTile,
  LayersIcon,
  Line,
  Lines,
  List,
  ListAddRow,
  ListFormRow,
  ListRow,
  MarginBar,
  MarginBarScale,
  MarginBarTone,
  MilkIcon,
  NameCell,
  OfferCell,
  PackageIcon,
  Popover,
  PriceCell,
  PriceChart,
  ProposalField,
  Rate,
  RateTone,
  RecipeCard,
  RequestRow,
  RowTone,
  SearchIcon,
  Section,
  SectionHeader,
  ShoppingBagIcon,
  SnowflakeIcon,
  StepRow,
  StoreIcon,
  Swatch,
  Table,
  Text,
  TextCell,
  TextSize,
  TextTone,
  TriangleAlertIcon,
  TriggerLook,
  TruckIcon,
  WheatIcon,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const SHOWN = { isFixture: false, interaction: Interaction.None } as const;
const MARKS = { ...SHOWN, holdsNoControl: true } as const;

// Examples: the fictional tart on three channels, as the core writes its figures.
const TEA_ROOM: ChannelSold = {
  priceLabel: "Prix de vente TTC",
  price: "6,90 €",
  lines: [
    { label: "TVA", value: "10 %" },
    { label: "Prix hors taxes", value: "6,27 €" },
    { label: "Coût de la recette", value: "3,74 €" },
    { label: "Emballage", value: "aucun" },
    { label: "Forfait du canal", value: "aucun" },
  ],
  total: { label: "Coût complet", value: "3,74 €" },
  margin: { label: "Marge", value: "2,53 €" },
  rate: { label: "Taux de marque", value: "40,3 %" },
  rateDrawn: "40.31",
  targetDrawn: "40",
  barLabel: "Taux de marque 40,3 %, objectif 40 %",
  tone: ChannelTone.Good,
  note: "À l'objectif de 40 % dès 6,87 € TTC.",
};

const ORDER: ChannelSold = {
  ...TEA_ROOM,
  price: "5,50 €",
  lines: [
    { label: "TVA", value: "5,5 %" },
    { label: "Prix hors taxes", value: "5,21 €" },
    { label: "Coût de la recette", value: "3,74 €" },
    { label: "Emballage", value: "0,28 €" },
    { label: "Forfait du canal", value: "aucun" },
  ],
  total: { label: "Coût complet", value: "4,02 €" },
  margin: { label: "Marge", value: "1,19 €" },
  rate: { label: "Taux de marque", value: "22,8 %" },
  rateDrawn: "22.81",
  targetDrawn: "35",
  barLabel: "Taux de marque 22,8 %, objectif 35 %",
  tone: ChannelTone.Bad,
  note: "Il faudrait 6,54 € TTC pour atteindre 35 %.",
};

const MARKET_AT_MOST: ChannelSold = {
  ...TEA_ROOM,
  price: "5,00 €",
  lines: [
    { label: "TVA", value: "5,5 %" },
    { label: "Prix hors taxes", value: "4,74 €" },
    { label: "Coût de la recette", value: "au moins 3,70 €" },
    { label: "Emballage", value: "0,28 €" },
    { label: "Forfait du canal", value: "0,15 €" },
  ],
  total: { label: "Coût complet", value: "au moins 4,13 €" },
  margin: { label: "Marge", value: "0,61 €" },
  rate: { label: "Taux de marque", value: "12,9 %" },
  rateDrawn: "12.86",
  targetDrawn: "35",
  barLabel: "Taux de marque au plus 12,9 %, objectif 35 %",
  tone: ChannelTone.Warn,
  note: "Marge au plus : le coût est incomplet.",
};

/**
 * A history of five prices whose points each open their price, the first under the pointer once
 * the view is visited: its tooltip says its day and its value.
 */
function PricesToCorrect(): ReactElement {
  const prices = [
    { day: 20, value: 9.1, text: "9,10 €", date: "2 mars 2026" },
    { day: 70, value: 8.6, text: "8,60 €", date: "21 avr. 2026" },
    { day: 130, value: 9.4, text: "9,40 €", date: "20 juin 2026" },
    { day: 200, value: 9.0, text: "9,00 €", date: "29 août 2026" },
    { day: 260, value: 9.2, text: "9,20 €", date: "28 oct. 2026" },
  ];
  return (
    <PriceChart
      label="Prix du beurre doux depuis février"
      actionsLabel="Les points de la courbe, chacun ouvre son prix"
      tipHint="Cliquer pour corriger"
      days={300}
      ticks={[
        { day: 59, text: "avr. 2026" },
        { day: 150, text: "juil." },
        { day: 242, text: "oct." },
      ]}
      points={[
        { day: 0, value: 8.9, text: "8,90 €", isCarried: true },
        ...prices.map((price) => ({
          ...price,
          tip: (
            <>
              {`${price.date}, `}
              <b>{price.text}</b>
              {" / kg"}
            </>
          ),
          action: (
            <Popover
              trigger={{ look: TriggerLook.Point, label: `${price.text} le ${price.date}` }}
              label={`Prix du ${price.date}`}
            >
              <p>{price.text}</p>
            </Popover>
          ),
        })),
      ]}
    />
  );
}
const nothing = (): void => {};

// Examples, on a fictional case: a tea room, its recipes, its articles and its suppliers.
const BUTTER = { colour: BadgeColour.Green, icon: MilkIcon };
const FLOUR = { colour: BadgeColour.Green, icon: WheatIcon };
const EGGS = { colour: BadgeColour.Green, icon: EggIcon };
const BOX = { colour: BadgeColour.Blue, icon: PackageIcon };

const OFFERS_COLUMNS = [
  { label: "Article" },
  { label: "Fournisseur" },
  { label: "Prix", align: ColumnAlign.End },
  { label: "Taux", align: ColumnAlign.End },
] as const;

const offerRows = [
  {
    id: "butter",
    cells: [
      <NameCell key="name" badge={BUTTER} title="Beurre doux" subtitle="Plaque de 1 kg" />,
      "Laiterie exemple",
      <PriceCell key="price" price="8,90 €" unit="kg" since="depuis le 12 sept." />,
      <Rate key="rate" tone={RateTone.Good}>
        72 %
      </Rate>,
    ],
  },
  {
    id: "flour",
    cells: [
      <NameCell key="name" badge={FLOUR} title="Farine T55" subtitle="Sac de 25 kg" />,
      "Grossiste exemple",
      <PriceCell key="price" price="0,98 €" unit="kg" />,
      <Rate key="rate">64 %</Rate>,
    ],
  },
  {
    id: "eggs",
    isFlagged: true,
    cells: [
      <NameCell key="name" badge={EGGS} title="Œufs plein air" subtitle="Plateau de 30" />,
      "Ferme exemple",
      <PriceCell key="price" price="0,32 €" unit="pièce" />,
      <Rate key="rate" tone={RateTone.Bad}>
        48 %
      </Rate>,
    ],
  },
];

const MARGIN_COLUMNS = [
  { label: "Produit" },
  { label: "TVA", align: ColumnAlign.End },
  { label: "Emballage" },
  { label: "Taux de marque", align: ColumnAlign.End },
] as const;

/** A row under its target, its rate bad; one at it, good; one at most, warn; one with none. */
const marginRows = [
  {
    id: "under",
    isFlagged: true,
    cells: [
      <NameCell key="name" badge={EGGS} title="Tartelette exemple" subtitle="Tartes et flans" />,
      <TextCell key="vat" text="5,5 %" isMuted />,
      <TextCell key="packaging" text="Boîte exemple" extra="0,28 €" />,
      <FigureCell key="rate" figure="11,9 %" tone={RateTone.Bad} />,
    ],
  },
  {
    id: "reached",
    cells: [
      <NameCell key="name" badge={FLOUR} title="Flan exemple" subtitle="Tartes et flans" />,
      <TextCell key="vat" text="5,5 %" isMuted />,
      <TextCell key="packaging" text="aucun" isMuted />,
      <FigureCell key="rate" figure="42,4 %" tone={RateTone.Good} />,
    ],
  },
  {
    id: "at-most",
    isFlagged: true,
    cells: [
      <NameCell key="name" badge={BUTTER} title="Entremets exemple" subtitle="Entremets" />,
      <TextCell key="vat" text="5,5 %" isMuted />,
      <TextCell key="packaging" text="aucun" isMuted />,
      <FigureCell key="rate" figure="au plus 50,3 %" tone={RateTone.Warn} />,
    ],
  },
  {
    id: "no-target",
    cells: [
      <NameCell key="name" badge={BOX} title="Limonade exemple" subtitle="Revendu tel quel" />,
      <TextCell key="vat" text="5,5 %" isMuted />,
      <TextCell key="packaging" text="aucun" isMuted />,
      <FigureCell key="rate" figure="56,0 %" />,
    ],
  },
];

const CHANGED_COLUMNS = [
  { label: "Article" },
  { label: "Fournisseur" },
  { label: "Offre" },
] as const;

/** An offer named alone, as the prices changed name their supplier; and an offer with its detail. */
const offerCellRows = [
  {
    id: "alone",
    cells: [
      <NameCell key="name" badge={BUTTER} title="Beurre doux" subtitle="plaque de 1 kg" />,
      <OfferCell key="supplier" offer="Laiterie exemple" />,
      <OfferCell key="offer" offer="Plaque de 1 kg" detail="retenue, plaque de 1 kg à 9,40 €" />,
    ],
  },
];

const PRICE_COLUMNS = [{ label: "Article" }, { label: "Prix", align: ColumnAlign.End }] as const;

/**
 * A price with its unit as its owner writes it after a price (`per`), the price before under it;
 * and the price of a pack that does not convert, without a unit.
 */
const priceCellRows = [
  {
    id: "per",
    cells: [
      <NameCell key="name" badge={BUTTER} title="Beurre doux" subtitle="plaque de 1 kg" />,
      <PriceCell key="price" price="9,40 €" per="/ kg" since="8,95 € avant le 12 nov." />,
    ],
  },
  {
    id: "pack",
    cells: [
      <NameCell key="name" badge={BOX} title="Gobelet exemple" subtitle="lot de 100 pièces" />,
      <PriceCell key="price" price="12,00 €" since="11,00 € avant le 3 nov." />,
    ],
  },
];

/** The table whose selection its owner keeps, for the test of its keyboard. */
function SelectedTable(): ReactElement {
  const [selected, setSelected] = useState("flour");
  const [asked, setAsked] = useState<readonly string[]>([]);
  return (
    <div className="content">
      <Table
        label="Offres"
        columns={OFFERS_COLUMNS}
        rows={offerRows}
        selected={selected}
        onSelect={(id) => {
          setSelected(id);
          setAsked((before) => [...before, id]);
        }}
      />
      <p className="asked" role="status">
        {asked.join(" ")}
      </p>
    </div>
  );
}

/** The table whose rows open their page, the one opened last selected, for the test of its keyboard. */
function OpenedTable(): ReactElement {
  const [opened, setOpened] = useState<readonly string[]>([]);
  return (
    <div className="content">
      <Table
        label="Offres"
        columns={OFFERS_COLUMNS}
        rows={offerRows}
        selected={opened[opened.length - 1] ?? "flour"}
        onOpen={(id) => setOpened((before) => [...before, id])}
      />
      <p className="asked" role="status">
        {opened.join(" ")}
      </p>
    </div>
  );
}

/**
 * The table whose rows open their page, the flour's row holding a button in its last cell, for the
 * test of the keys pressed on a control of a row (CPT-29.6).
 */
function TableWithAControl(): ReactElement {
  const [said, setSaid] = useState<readonly string[]>([]);
  const rows = offerRows.map((row) =>
    row.id === "flour"
      ? {
          ...row,
          cells: [
            ...row.cells.slice(0, -1),
            <Button
              key="retry"
              size={ButtonSize.Small}
              onClick={(event) => {
                event.stopPropagation();
                setSaid((before) => [...before, "pressed"]);
              }}
            >
              Réessayer
            </Button>,
          ],
        }
      : row,
  );
  return (
    <div className="content">
      <Table
        label="Offres"
        columns={OFFERS_COLUMNS}
        rows={rows}
        onOpen={(id) => setSaid((before) => [...before, id])}
      />
      <p className="asked" role="status">
        {said.join(" ")}
      </p>
    </div>
  );
}

/** The steps whose grip asks to move, for the test of its keyboard. */
function MovedSteps(): ReactElement {
  const [asked, setAsked] = useState<readonly string[]>([]);
  return (
    <div className="content">
      <List label="Étapes">
        <StepRow
          number="1"
          text="Sabler le beurre et la farine."
          moveLabel="Déplacer l'étape 1"
          onMove={(move) => setAsked((before) => [...before, `1 ${move}`])}
          deleteLabel="Supprimer l'étape 1"
          onDelete={nothing}
          addTimeLabel="Ajouter un temps"
        />
        <StepRow
          number="2"
          text="Ajouter les œufs, fraser."
          moveLabel="Déplacer l'étape 2"
          onMove={(move) => setAsked((before) => [...before, `2 ${move}`])}
          onDrop={() => setAsked((before) => [...before, "2 dropped"])}
          deleteLabel="Supprimer l'étape 2"
          onDelete={nothing}
          addTimeLabel="Ajouter un temps"
        />
      </List>
      <p className="asked" role="status">
        {asked.join(", ")}
      </p>
    </div>
  );
}

// The search of the gallery: the icons whose words start with a word typed, as the core's lexicon
// will answer them (CPT-25.7). Nothing typed answers the first eight.
const ICON_CHOICES: readonly IconChoice[] = CATALOGUE.map(({ key, name, hue }) => ({
  key,
  name,
  hue,
}));
function searchIcons(typed: string): Promise<readonly IconChoice[]> {
  const words = typed.toLowerCase().split(/\s+/u).filter(Boolean);
  if (words.length === 0) {
    return Promise.resolve(ICON_CHOICES.slice(0, 8));
  }
  return Promise.resolve(
    CATALOGUE.filter((entry) =>
      words.every((word) => entry.keywords.some((keyword) => keyword.startsWith(word))),
    ).map(({ key, name, hue }) => ({ key, name, hue })),
  );
}

/** The grid of icons searched, which says the icon chosen, for the test of its keyboard. */
function SearchedIcons(): ReactElement {
  const [chosen, setChosen] = useState("");
  return (
    <div className="content is-wide">
      <IconSearch
        label="Chercher une icône"
        gridLabel="Icônes"
        search={searchIcons}
        onChoose={setChosen}
        nothingFound="Aucune icône ne correspond."
      />
      <p className="asked" role="status">
        {chosen}
      </p>
    </div>
  );
}

const STEPS_FORM = (
  <FieldGrid columns={FieldGridColumns.Three}>
    <Field label="Travail (min)" defaultValue="10" />
    <Field label="Four (min)" defaultValue="18" />
    <Field label="Repos (min)" defaultValue="" />
  </FieldGrid>
);

export const CONTENT_VIEWS: readonly View[] = [
  {
    ...SHOWN,
    component: "section",
    state: "header",
    render: () => (
      <div className="content">
        <Section>
          <SectionHeader
            title="Tartes"
            meta="4 recettes"
            badge={{ colour: BadgeColour.Gold, icon: CroissantIcon }}
            actions={<Button size={ButtonSize.Small}>Nouvelle recette</Button>}
          />
          <Text tone={TextTone.Muted}>Les tartes de la vitrine.</Text>
        </Section>
        <Section>
          <SectionHeader title="Viennoiseries" meta="Aucune recette" />
        </Section>
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "list",
    state: "rows",
    render: () => (
      <div className="content">
        <List label="Ingrédients">
          <ListRow badge={BUTTER} title="Beurre doux" subtitle="Laiterie exemple" value="1,07 €" />
          <ListRow
            badge={FLOUR}
            title="Farine T55"
            subtitle="Grossiste exemple"
            value="0,25 €"
            isSelected
          />
          <ListRow
            badge={EGGS}
            title="Œufs plein air"
            subtitle="Aucun prix"
            subtitleTone={RowTone.Warn}
            value="à fixer"
            valueTone={RowTone.Warn}
            isFlagged
          />
          <ListRow badge={BOX} title="Boîte à tarte" subtitle="Emballage" value="0,40 €">
            <Rate>1 pièce</Rate>
          </ListRow>
          <ListAddRow onAdd={nothing} icon={SearchIcon} shortcut="⌘I">
            Ajouter un ingrédient
          </ListAddRow>
        </List>
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "list",
    state: "icons",
    render: () => (
      <div className="content">
        <List label="Ce qu'il faut">
          <ListRow
            icon={TriangleAlertIcon}
            title="Recettes au coût complet"
            subtitle="14 sur 15"
            subtitleTone={RowTone.Warn}
          >
            <Button size={ButtonSize.Small}>Voir la recette incomplète</Button>
          </ListRow>
          <ListRow icon={CircleCheckIcon} title="Charges fixes" subtitle="1 035 € par mois">
            <Rate tone={RateTone.Good}>prêt</Rate>
          </ListRow>
        </List>
      </div>
    ),
  },
  {
    ...MARKS,
    component: "list",
    state: "sheet",
    render: () => (
      <div className="content">
        <List label="Pesées">
          <ListRow number="1" title="Beurre doux" subtitle="Froid, en dés" value="250 g" isFigure />
          <ListRow number="2" title="Farine T55" value="500 g" isFigure />
        </List>
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "list",
    state: "accent",
    render: () => (
      <div className="content">
        <List label="À valider" isAccent>
          <ListRow
            badge={{ colour: BadgeColour.Blue, icon: BotIcon }}
            title="L'assistant propose un prix"
            subtitle="Beurre doux, 9,20 € le kg"
          >
            <Button size={ButtonSize.Small} variant={ButtonVariant.Primary}>
              Valider
            </Button>
          </ListRow>
        </List>
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "list",
    state: "form-row",
    render: () => (
      <div className="content">
        <List label="Offres">
          <ListRow
            badge={BUTTER}
            title="Laiterie exemple"
            subtitle="Plaque de 1 kg"
            value="8,90 €"
          />
          <ListFormRow>
            <FieldGrid columns={FieldGridColumns.WithAction}>
              <Field label="Fournisseur" defaultValue="Grossiste exemple" />
              <Field label="Prix" defaultValue="9,40 €" />
              <Button variant={ButtonVariant.Primary}>Ajouter</Button>
            </FieldGrid>
          </ListFormRow>
        </List>
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "list",
    state: "selects",
    render: () => (
      <div className="content">
        <List label="Fournisseurs">
          <ListRow
            badge={{ colour: BadgeColour.Slate, icon: TruckIcon }}
            title="Grossiste exemple"
            subtitle="Livraison le mardi et le vendredi"
            isSelected
            onSelect={nothing}
          >
            <Rate>6 offres</Rate>
          </ListRow>
          <ListRow
            badge={{ colour: BadgeColour.Slate, icon: TruckIcon }}
            title="Laiterie exemple"
            subtitle={"Minimum de commande : 60 €\nCommande avant midi la veille"}
            isWrapped
            onSelect={nothing}
          >
            <Rate>3 offres</Rate>
          </ListRow>
        </List>
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "list",
    state: "add-focus",
    interaction: Interaction.Focus,
    render: () => (
      <div className="content">
        <List label="Ingrédients">
          <ListAddRow onAdd={nothing}>Ajouter un ingrédient</ListAddRow>
        </List>
      </div>
    ),
  },
  {
    ...MARKS,
    component: "event-row",
    state: "rows",
    render: () => (
      <div className="content">
        <List label="Activité">
          <EventRow
            badge={{ colour: BadgeColour.Blue, icon: BotIcon }}
            actor="L'assistant"
            verb="a lu"
            object="la fiche Tarte exemple"
            detail="12 ingrédients, 4 étapes"
            time="09:14"
          />
          <EventRow
            badge={{ colour: BadgeColour.Slate, icon: TruckIcon }}
            actor="Laiterie exemple"
            verb="a changé le prix de"
            object="Beurre doux"
            detail="8,90 € le kg, depuis le 12 sept."
            time="11:02"
            isSelected
          />
        </List>
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "request-row",
    state: "rows",
    render: () => (
      <div className="content">
        <List label="À valider" isAccent>
          <RequestRow
            badge={{ colour: BadgeColour.Blue, icon: BotIcon }}
            actor="Assistant exemple"
            verb="demande de supprimer la recette"
            object="Tarte fine aux pommes"
            detail="8 parts par fournée, vendue sur 2 canaux. Demandé à 15:40."
            refuse={{ label: "Refuser", onPress: nothing }}
            accept={{ label: "Valider", onPress: nothing }}
          />
          <RequestRow
            badge={{ colour: BadgeColour.Blue, icon: BotIcon }}
            actor="Assistant exemple"
            verb="propose de changer 6 prix de"
            object="Grossiste exemple"
            detail="Sucre semoule, oeufs entiers liquides, poudre d'amande et 3 autres, à partir du 1er déc. Demandé à 15:52."
            refusal="Sucre semoule a changé depuis, à 15:58. La demande ne peut plus qu'être refusée."
            refuse={{ label: "Refuser", onPress: nothing }}
            accept={{ label: "Valider", onPress: nothing }}
          />
        </List>
      </div>
    ),
  },
  {
    ...MARKS,
    component: "lines",
    state: "total",
    render: () => (
      <div className="content">
        <Lines>
          <Line label="Ingrédients" detail="12 articles" value="6,10 €" />
          <Line label="Main d'œuvre" detail="45 min" value="2,40 €" />
          <Line label="Énergie" detail="Four, 18 min" detailTone={RowTone.Good} value="0,22 €" />
          <Line label="Beurre doux" before="8,60 €" value="8,90 €" valueTone={RowTone.Warn} />
          <Line label="Coût complet" value="9,20 €" isTotal />
        </Lines>
      </div>
    ),
  },
  {
    // The parts of a full cost, each with the swatch of its colour, labour left out struck through,
    // and what a cost misses with its button.
    ...SHOWN,
    component: "lines",
    state: "full-cost",
    render: () => (
      <div className="content">
        <Lines>
          <Line
            swatch={Swatch.Material}
            label="Matière"
            detail="9,60 € la fournée, au prix des offres retenues"
            value="0,80 €"
          />
          <Line
            swatch={Swatch.Labour}
            label="Main d'oeuvre"
            detail="1 h 12 de travail, hors du coût"
            value="2,00 €"
            isStruck
          />
          <Line swatch={Swatch.Warn} label="Prix du kWh" detail="réglage, non saisi">
            <Button size={ButtonSize.Small}>Le saisir</Button>
          </Line>
          <Line label="Par pièce" value="1,74 €" isTotal />
        </Lines>
      </div>
    ),
  },
  {
    // The history of a setting under its figure: the value of today, then one of the past, muted.
    ...MARKS,
    component: "lines",
    state: "history",
    render: () => (
      <div className="content">
        <Lines>
          <Line label="20,00 € de l'heure" value="depuis le 1er nov. 2026" />
          <Line
            label="18,00 € de l'heure"
            value="du 1er sept. au 31 oct."
            valueTone={RowTone.Muted}
          />
        </Lines>
      </div>
    ),
  },
  {
    ...MARKS,
    component: "lines",
    state: "tight",
    render: () => (
      <div className="column">
        <Lines>
          <Line label="Ingrédients" value="6,10 €" isTight />
          <Line label="Charges" value="1,05 €" isTight />
          <Line label="Coût complet" value="7,15 €" isTight isTotal />
        </Lines>
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "callout",
    state: "warn",
    render: () => (
      <div className="content">
        <Callout title="Il manque un prix">
          <p>Le coût de la tarte attend le prix des œufs plein air.</p>
          <Button size={ButtonSize.Small}>Donner un prix</Button>
        </Callout>
      </div>
    ),
  },
  {
    ...MARKS,
    component: "callout",
    state: "info",
    render: () => (
      <div className="content">
        <Callout tone={CalloutTone.Info} isCompact>
          <p>Le coût complet compte les ingrédients, la main d'œuvre, l'énergie et les charges.</p>
        </Callout>
      </div>
    ),
  },
  {
    ...MARKS,
    component: "text",
    state: "tones",
    render: () => (
      <div className="column">
        <Text>Une recette est une liste d'ingrédients et d'étapes.</Text>
        <Text tone={TextTone.Muted}>Le prix du jour de chaque article.</Text>
        <Text size={TextSize.Small} tone={TextTone.Muted}>
          Calculé le 12 sept.
        </Text>
      </div>
    ),
  },
  {
    ...MARKS,
    component: "table",
    state: "selected",
    render: () => (
      <div className="content">
        <Table label="Offres" columns={OFFERS_COLUMNS} rows={offerRows} selected="flour" />
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "table",
    state: "add",
    render: () => (
      <div className="content">
        <Table
          label="Offres"
          columns={OFFERS_COLUMNS}
          rows={offerRows.slice(0, 2)}
          add={{ label: "Ajouter une offre", onAdd: nothing }}
        />
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "table",
    state: "search",
    render: () => (
      <div className="content">
        <Table
          label="Produits"
          columns={OFFERS_COLUMNS}
          rows={offerRows.slice(0, 2)}
          add={{
            label: "Vendre une recette ou un article",
            icon: SearchIcon,
            onAdd: nothing,
            search: (
              <ProposalField
                label="Vendre une recette ou un article"
                listLabel="Propositions"
                value="lim"
                onValueChange={nothing}
                proposals={[]}
                onChoose={nothing}
                status=""
                isBare
              />
            ),
          }}
        />
      </div>
    ),
  },
  {
    isFixture: true,
    interaction: Interaction.None,
    component: "table",
    state: "answered",
    render: () => <SelectedTable />,
  },
  {
    isFixture: true,
    interaction: Interaction.None,
    component: "table",
    state: "opened",
    render: () => <OpenedTable />,
  },
  {
    isFixture: true,
    interaction: Interaction.None,
    component: "table",
    state: "with-a-control",
    render: () => <TableWithAControl />,
  },
  {
    ...MARKS,
    component: "table",
    state: "figures",
    render: () => (
      <div className="content">
        <Table label="Produits" columns={MARGIN_COLUMNS} rows={marginRows} />
      </div>
    ),
  },
  {
    ...MARKS,
    component: "table",
    state: "offer",
    render: () => (
      <div className="content">
        <Table label="Prix changés" columns={CHANGED_COLUMNS} rows={offerCellRows} />
      </div>
    ),
  },
  {
    ...MARKS,
    component: "table",
    state: "prices",
    render: () => (
      <div className="content">
        <Table label="Prix" columns={PRICE_COLUMNS} rows={priceCellRows} />
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "step-row",
    state: "rows",
    render: () => (
      <div className="content">
        <List label="Étapes">
          <StepRow
            number="1"
            text="Sabler le beurre et la farine du bout des doigts."
            times={[{ label: "10 min", icon: HandIcon }]}
            moveLabel="Déplacer l'étape 1"
            onMove={nothing}
            deleteLabel="Supprimer l'étape 1"
            onDelete={nothing}
            addTimeLabel="Ajouter un temps"
          />
          <StepRow
            number="2"
            text="Cuire à blanc."
            times={[
              { label: "18 min", icon: FlameIcon },
              { label: "30 min", icon: SnowflakeIcon },
            ]}
            isSelected
            moveLabel="Déplacer l'étape 2"
            onMove={nothing}
            deleteLabel="Supprimer l'étape 2"
            onDelete={nothing}
            addTimeLabel="Ajouter un temps"
          >
            {STEPS_FORM}
          </StepRow>
          <StepRow
            number="3"
            text="Garnir et servir."
            moveLabel="Déplacer l'étape 3"
            onMove={nothing}
            deleteLabel="Supprimer l'étape 3"
            onDelete={nothing}
            addTimeLabel="Ajouter un temps"
          />
        </List>
      </div>
    ),
  },
  {
    ...MARKS,
    component: "step-row",
    state: "reading",
    render: () => (
      <div className="content">
        <List label="Étapes">
          <StepRow
            number="1"
            text="Sabler le beurre et la farine du bout des doigts."
            times={[{ label: "10 min", icon: HandIcon }]}
            isReading
          />
          <StepRow number="2" text="Cuire à blanc." isReading />
        </List>
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "step-row",
    state: "grip-focus",
    interaction: Interaction.Focus,
    render: () => (
      <div className="content">
        <List label="Étapes">
          <StepRow
            number="1"
            text="Sabler le beurre et la farine."
            moveLabel="Déplacer l'étape 1"
            onMove={nothing}
            deleteLabel="Supprimer l'étape 1"
            onDelete={nothing}
            addTimeLabel="Ajouter un temps"
          />
        </List>
      </div>
    ),
  },
  {
    isFixture: true,
    interaction: Interaction.None,
    component: "step-row",
    state: "asked",
    render: () => <MovedSteps />,
  },
  {
    ...MARKS,
    component: "price-chart",
    state: "steps",
    render: () => (
      <PriceChart
        label="Prix du beurre doux depuis juin"
        days={90}
        ticks={[
          { day: 29, text: "juil." },
          { day: 60, text: "août" },
        ]}
        points={[
          { day: 0, value: 8.2, text: "8,20 €" },
          { day: 34, value: 8.6, text: "8,60 €" },
          { day: 71, value: 8.9, text: "8,90 €" },
        ]}
      />
    ),
  },
  {
    ...SHOWN,
    interaction: Interaction.Hover,
    component: "price-chart",
    state: "tooltip",
    render: () => <PricesToCorrect />,
  },
  {
    ...SHOWN,
    component: "empty-state",
    state: "first-launch",
    render: () => (
      <div className="content">
        <EmptyState
          marks={[
            { colour: BadgeColour.Gold, icon: CroissantIcon },
            { colour: BadgeColour.Green, icon: WheatIcon },
            { colour: BadgeColour.Lavender, icon: LayersIcon },
          ]}
          title="Vos recettes"
          text="Commencez par une recette que vous faites souvent : son coût se calcule à mesure que vous l'écrivez."
        >
          <Button variant={ButtonVariant.Primary}>Nouvelle recette</Button>
        </EmptyState>
      </div>
    ),
  },
  {
    ...MARKS,
    component: "recipe-card",
    state: "grid",
    render: () => (
      <div className="content is-wide">
        <CardGrid label="Tartes">
          <RecipeCard
            colour={BadgeColour.Gold}
            icon={CroissantIcon}
            name="Tarte exemple aux pommes"
            batch="8 parts"
            rate="72 %"
            rateTone={RateTone.Good}
            cost="0,94 €"
            per="/ part"
            foot="Vendue en salle"
          />
          <RecipeCard
            colour={BadgeColour.Gold}
            name="Flan exemple"
            batch="10 parts"
            rate="61 %"
            rateTone={RateTone.Warn}
            cost="0,62 €"
            per="/ part"
          />
          <RecipeCard
            colour={BadgeColour.Lavender}
            icon={LayersIcon}
            name="Pâte sucrée"
            batch="1,2 kg"
            cost="4,10 €"
            per="/ kg"
            foot="Utilisée dans 3 recettes"
          />
          <RecipeCard
            colour={BadgeColour.Rose}
            name="Tartelette exemple au citron et à la meringue italienne"
            batch="12 pièces"
            cost="à fixer"
            per="/ pièce"
            foot="Il manque le prix des œufs"
            footTone={CardFootTone.Warn}
          />
        </CardGrid>
      </div>
    ),
  },
  {
    // The tiles of the list of recipes on a channel (CPT-14.4): a rate at its target and its bar
    // past the tick, one under it, a cost incomplete, a recipe not sold there, and a base. Examples.
    ...MARKS,
    component: "recipe-card",
    state: "margins",
    render: () => (
      <div className="content is-wide">
        <CardGrid label="Tartes">
          <RecipeCard
            colour={BadgeColour.Gold}
            icon={CroissantIcon}
            name="Tarte exemple aux pommes"
            batch="12 pièces"
            rate="40,3 %"
            rateTone={RateTone.Good}
            cost="3,74 €"
            per="/ pièce"
            bar={
              <MarginBar
                drawn="40.31"
                target="40"
                tone={MarginBarTone.Good}
                scale={MarginBarScale.Seventy}
                label="Taux de marque 40,3 %, objectif 40 %"
              />
            }
          />
          <RecipeCard
            colour={BadgeColour.Copper}
            name="Chou exemple"
            batch="10 pièces"
            rate="11,9 %"
            rateTone={RateTone.Bad}
            cost="4,17 €"
            per="/ pièce"
            bar={
              <MarginBar
                drawn="11.93"
                target="35"
                tone={MarginBarTone.Bad}
                scale={MarginBarScale.Seventy}
                label="Taux de marque 11,9 %, objectif 35 %"
              />
            }
          />
          <RecipeCard
            colour={BadgeColour.Rose}
            name="Entremets exemple"
            batch="2 entremets"
            rate="incomplet"
            rateTone={RateTone.Warn}
            cost="21,40 €"
            per="/ pièce"
            foot="Au moins : Purée exemple, aucune offre"
            footTone={CardFootTone.Warn}
          />
          <RecipeCard
            colour={BadgeColour.Gold}
            name="Flan exemple"
            batch="8 parts"
            cost="1,92 €"
            per="/ pièce"
            foot="Pas vendue ici"
          />
          <RecipeCard
            colour={BadgeColour.Lavender}
            icon={LayersIcon}
            name="Pâte sucrée"
            batch="1,2 kg"
            cost="12,67 €"
            per="/ kg"
          />
        </CardGrid>
      </div>
    ),
  },
  {
    // The fictional tart on the tea room, its target reached, and on the event, not sold there.
    ...SHOWN,
    component: "channel-card",
    state: "sold-and-not",
    render: () => (
      <div className="content">
        <ChannelGrid label="Canaux">
          <ChannelCard
            colour={BadgeColour.Copper}
            icon={CoffeeIcon}
            name="Salon de thé"
            target="Objectif 40 %"
            sold={TEA_ROOM}
            label="Changer la vente sur Salon de thé"
            onOpen={nothing}
          />
          <ChannelCard
            colour={BadgeColour.Lavender}
            icon={CalendarIcon}
            name="Événement"
            target="Objectif 40 %"
            empty={{ said: "Pas vendue sur ce canal.", action: "Lui donner un prix" }}
            label="Lui donner un prix sur Événement"
            onOpen={nothing}
          />
        </ChannelGrid>
      </div>
    ),
  },
  {
    // Under the target on the order, and a ceiling on the market, its cost incomplete.
    ...SHOWN,
    component: "channel-card",
    state: "under-and-at-most",
    render: () => (
      <div className="content">
        <ChannelGrid label="Canaux">
          <ChannelCard
            colour={BadgeColour.Blue}
            icon={ShoppingBagIcon}
            name="Commande"
            target="Objectif 35 %"
            sold={ORDER}
            label="Changer la vente sur Commande"
            onOpen={nothing}
          />
          <ChannelCard
            colour={BadgeColour.Green}
            icon={StoreIcon}
            name="Marché"
            target="Objectif 35 %"
            sold={MARKET_AT_MOST}
            label="Changer la vente sur Marché"
            onOpen={nothing}
          />
        </ChannelGrid>
      </div>
    ),
  },
  {
    ...MARKS,
    component: "icon-grid",
    state: "tiles",
    render: () => (
      <div className="content is-wide">
        <IconGrid>
          {ICON_CHOICES.slice(0, 8).map((icon) => (
            <IconTile key={icon.key} icon={icon} />
          ))}
        </IconGrid>
      </div>
    ),
  },
  {
    ...SHOWN,
    component: "icon-grid",
    state: "searched",
    render: () => (
      <div className="content is-wide">
        <IconSearch
          label="Chercher une icône"
          gridLabel="Icônes"
          search={searchIcons}
          onChoose={nothing}
          current="tarte"
          nothingFound="Aucune icône ne correspond."
        />
      </div>
    ),
  },
  {
    isFixture: true,
    interaction: Interaction.None,
    component: "icon-grid",
    state: "chosen",
    render: () => <SearchedIcons />,
  },
];
