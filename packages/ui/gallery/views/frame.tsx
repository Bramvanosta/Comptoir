import {
  BadgeColour,
  BookOpenIcon,
  Button,
  ButtonVariant,
  CitrusIcon,
  Content,
  EllipsisIcon,
  HistoryIcon,
  IconButton,
  Inspector,
  Main,
  PlusIcon,
  ShoppingBasketIcon,
  Sidebar,
  type SidebarEntry,
  SlidersHorizontalIcon,
  Split,
  Toolbar,
  ToolbarSeparator,
  TrendingUpIcon,
  Window,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const FRAME = { component: "frame", isFixture: false, interaction: Interaction.None } as const;

const nothing = () => undefined;

// The areas of the application, the categories of an example under Recettes.
const ENTRIES: readonly SidebarEntry[] = [
  {
    id: "recipes",
    label: "Recettes",
    href: "#recettes",
    icon: BookOpenIcon,
    subEntries: [
      { id: "incomplete", label: "À compléter", href: "#a-completer", count: "2", hue: "signal" },
      { id: "tarts", label: "Tartes et flans", href: "#tartes", count: "4", hue: "gold" },
      { id: "biscuits", label: "Biscuits", href: "#biscuits", count: "4", hue: "amber" },
    ],
  },
  { id: "purchasing", label: "Achats", href: "#achats", icon: ShoppingBasketIcon },
  { id: "activity", label: "Activité", href: "#activite", icon: HistoryIcon, pill: "1" },
  {
    id: "settings",
    label: "Réglages",
    href: "#reglages",
    icon: SlidersHorizontalIcon,
    isAtFoot: true,
  },
];

const aWindow = (currentSubEntry?: string) => () => (
  <div className="frame">
    <Window>
      <Sidebar
        label="Navigation"
        name="Comptoir"
        entries={ENTRIES}
        current="recipes"
        {...(currentSubEntry === undefined ? {} : { currentSubEntry })}
      />
      <Main isLandmark={false}>
        <Toolbar title="Recettes" subtitle="11 recettes, 2 à compléter">
          <Button variant={ButtonVariant.Primary}>
            <PlusIcon />
            Nouvelle recette
          </Button>
        </Toolbar>
        <Content>
          <p className="frame-text">Le contenu de l'écran, sur la ligne du titre.</p>
        </Content>
      </Main>
    </Window>
  </div>
);

// The areas of the mockup of Établissement: Rentabilité open on its entries.
const OF_THE_VENUE: readonly SidebarEntry[] = [
  { id: "recipes", label: "Recettes", href: "#recettes", icon: BookOpenIcon },
  { id: "purchasing", label: "Achats", href: "#achats", icon: ShoppingBasketIcon },
  {
    id: "profitability",
    label: "Rentabilité",
    href: "#canaux",
    icon: TrendingUpIcon,
    subEntries: [
      { id: "channels", label: "Canaux", href: "#canaux", count: "4" },
      { id: "venue", label: "Établissement", href: "#etablissement" },
      { id: "appliances", label: "Appareils", href: "#appareils", count: "4" },
    ],
  },
  { id: "activity", label: "Activité", href: "#activite", icon: HistoryIcon },
];

export const FRAME_VIEWS: readonly View[] = [
  { ...FRAME, state: "window", render: aWindow() },
  { ...FRAME, state: "sub-entry", render: aWindow("tarts") },
  {
    ...FRAME,
    state: "venue",
    holdsNoControl: true,
    render: () => (
      <div className="frame">
        <Window>
          <Sidebar
            label="Navigation"
            name="Comptoir"
            venue="Pâtisserie exemple"
            entries={OF_THE_VENUE}
            current="profitability"
            currentSubEntry="venue"
          />
          <Main isLandmark={false}>
            <Toolbar
              title="Établissement"
              subtitle="Ce que coûtent une heure de travail et une heure d'atelier"
            />
            <Content>
              <p className="frame-text">Le contenu de l'écran, sur la ligne du titre.</p>
            </Content>
          </Main>
        </Window>
      </div>
    ),
  },
  {
    ...FRAME,
    state: "history",
    render: () => (
      <div className="frame is-short">
        <Window>
          <Sidebar label="Navigation" name="Comptoir" entries={ENTRIES} current="purchasing" />
          <Main isLandmark={false}>
            <Toolbar
              title="Citron jaune"
              subtitle="Ingrédient, 2 offres"
              badge={{ colour: BadgeColour.Green, icon: CitrusIcon }}
              history={{
                back: { label: "Précédent", onPress: nothing },
                forward: { label: "Suivant", onPress: nothing, isEnabled: false },
              }}
            >
              <Button>Nouvelle offre</Button>
              <ToolbarSeparator />
              <IconButton icon={EllipsisIcon} label="Plus" />
            </Toolbar>
            <Split>
              <Content>
                <p className="frame-text">Les offres de l'article.</p>
              </Content>
              <Inspector label="Inspecteur">
                <p className="frame-text">L'offre retenue.</p>
              </Inspector>
            </Split>
          </Main>
        </Window>
      </div>
    ),
  },
];
