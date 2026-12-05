import { type ReactElement, useRef, useState } from "react";
import {
  Badge,
  BadgeColour,
  type BannerClosing,
  Button,
  ButtonVariant,
  Field,
  FieldType,
  FilterChips,
  InlineField,
  Menu,
  OverlayLayer,
  Select,
  Sheet,
  SheetPart,
  TabList,
  TabPanel,
  Tabs,
  TwoWaySwitch,
  UndoBanner,
  iconOf,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";
import { DeletionOfARecipe } from "./confirmation-dialog.tsx";
import { CATEGORIES } from "./filter-chips.tsx";
import { KeyedMenuOfARecipe, MenuOfARecipe } from "./menu.tsx";
import { NewSupplier } from "./sheet.tsx";
import { CategoryOfARecipe } from "./popover.tsx";
import { KindOfArticle } from "./select.tsx";
import { Purchasing } from "./tabs.tsx";
import { MODES } from "./two-way-switch.tsx";

const FIXTURE = { isFixture: true, interaction: Interaction.None } as const;

// What the keyboard tests reach a control from and leave it for.
const KEYBOARD = { ...FIXTURE, component: "keyboard" } as const;
const next = <Button>Suivant</Button>;

/** A button that counts the times it was activated, for a test to read. */
function CountingButton(): ReactElement {
  const [times, setTimes] = useState(0);
  return (
    <>
      <Button onClick={() => setTimes(times + 1)}>Ajouter une part</Button>
      <output>{times}</output>
    </>
  );
}

/** A button whose action stays under way once it is pressed, and the times it was pressed. */
function ButtonBusyOncePressed(): ReactElement {
  const [times, setTimes] = useState(0);
  return (
    <div className="row">
      <Button
        variant={ButtonVariant.Primary}
        onClick={() => setTimes(times + 1)}
        busy={times > 0 ? "Enregistrement en cours…" : undefined}
      >
        Enregistrer
      </Button>
      <output>{times}</output>
    </div>
  );
}

const EMAIL_MISSING = "Écris ton e-mail.";
const LONGEST_EMAIL = 20;

/**
 * A form as a screen writes one: a required field and a required select with nothing chosen, a
 * button that refuses the form and brings the focus to its first field, another that brings it to
 * the select, and the number of times the field was left.
 */
function ExampleForm(): ReactElement {
  const [error, setError] = useState<string>();
  const [timesLeft, setTimesLeft] = useState(0);
  const email = useRef<HTMLElement>(null);
  const kind = useRef<HTMLButtonElement>(null);
  return (
    <div className="column">
      <Field
        label="E-mail"
        type={FieldType.Email}
        name="email"
        required
        maxLength={LONGEST_EMAIL}
        ref={email}
        {...(error === undefined ? {} : { error })}
        onBlur={() => setTimesLeft(timesLeft + 1)}
      />
      <Select
        label="Type d'article"
        options={[
          { value: "ingredients", label: "Ingrédients" },
          { value: "emballages", label: "Emballages" },
        ]}
        placeholder="Choisis un type"
        required
        ref={kind}
      />
      <Button
        onClick={() => {
          setError(EMAIL_MISSING);
          email.current?.focus();
        }}
      >
        Se connecter
      </Button>
      <Button onClick={() => kind.current?.focus()}>Aller au type</Button>
      <output>{timesLeft}</output>
    </div>
  );
}

const PRICE_REFUSED = "Écris un montant, comme 9,40.";
const KIND_REFUSED = "Choisis le type de cet article.";

/**
 * A field and a select, each with a hint, and a button that gives each its error or takes it
 * back, as a screen does when what was typed is refused, then corrected.
 */
function DescribedFields(): ReactElement {
  const [isRefused, setIsRefused] = useState(false);
  return (
    <div className="column">
      <Field
        label="Nouveau prix"
        type={FieldType.Decimal}
        hint="Le prix d'un colis, taxes comprises."
        {...(isRefused ? { error: PRICE_REFUSED } : {})}
      />
      <Select
        label="Type d'article"
        options={[
          { value: "ingredients", label: "Ingrédients" },
          { value: "emballages", label: "Emballages" },
        ]}
        hint="Ce qui range l'article dans les listes."
        {...(isRefused ? { error: KIND_REFUSED } : {})}
      />
      <Button aria-pressed={isRefused} onClick={() => setIsRefused(!isRefused)}>
        Refuser
      </Button>
    </div>
  );
}

/** The filter of the recipes by category, which says what it last told its owner. */
function ToldCategories(): ReactElement {
  const [told, setTold] = useState("");
  return (
    <div className="column">
      <FilterChips
        label="Catégorie"
        chips={CATEGORIES}
        defaultValue="toutes"
        onValueChange={setTold}
      />
      <output>{told}</output>
    </div>
  );
}

/** The tabs of Purchasing, which say what they last told their owner. */
function ToldPurchasing(): ReactElement {
  const [told, setTold] = useState("");
  return (
    <div className="column">
      <Purchasing chosen="articles" onValueChange={setTold} />
      <output>{told}</output>
    </div>
  );
}

/** The mode switch of a recipe, which says what it last told its owner. */
function ToldMode(): ReactElement {
  const [told, setTold] = useState("");
  return (
    <div className="column">
      <TwoWaySwitch label="Mode" options={MODES} defaultValue="fiche" onValueChange={setTold} />
      <output>{told}</output>
    </div>
  );
}

/** The menu of a recipe, which says what it last told its owner. */
function ToldMenu(): ReactElement {
  const [told, setTold] = useState("");
  return (
    <div className="room-for-a-popup at-the-end">
      <MenuOfARecipe onChoose={setTold} />
      <output>{told}</output>
    </div>
  );
}

/** The creation of a supplier in a sheet, which says the name it last created. */
function ToldSupplier(): ReactElement {
  const [told, setTold] = useState("");
  return (
    <div className="room-for-a-dialog">
      <NewSupplier onCreate={setTold} />
      <output>{told}</output>
    </div>
  );
}

/** A sheet that holds a select, whose list opens from inside it: an example. */
function SheetWithASelect(): ReactElement {
  return (
    <div className="room-for-a-dialog">
      <Sheet trigger={{ label: "Nouvelle recette" }} title="Nouvelle recette">
        <SheetPart>
          <KindOfArticle />
        </SheetPart>
      </Sheet>
    </div>
  );
}

/**
 * "Nouvelle recette" as a menu of the ways of creating one, the second after a separator, whose
 * first entry opens a sheet with no trigger of its own: an example.
 */
function MenuThatOpensASheet(): ReactElement {
  const [isOpen, setIsOpen] = useState(false);
  const opener = useRef<HTMLElement>(null);
  return (
    <div className="room-for-a-popup at-the-end">
      <Menu
        trigger={{ label: "Nouvelle recette" }}
        items={[
          { value: "vide", label: "Recette vide", shortcut: "⌘N" },
          { value: "photo", label: "Depuis une photo…", shortcut: "⇧⌘N", isSeparated: true },
        ]}
        onChoose={(way) => setIsOpen(way === "vide")}
        triggerRef={opener}
      />
      <Sheet opener={opener} title="Nouvelle recette" open={isOpen} onOpenChange={setIsOpen}>
        <SheetPart>
          <Field label="Nom" />
        </SheetPart>
      </Sheet>
    </div>
  );
}

/** The menu of a recipe with its keys, which says what it last told its owner. */
function ToldKeyedMenu(): ReactElement {
  const [told, setTold] = useState("");
  return (
    <div className="room-for-a-popup at-the-end">
      <KeyedMenuOfARecipe onChoose={setTold} />
      <output>{told}</output>
    </div>
  );
}

/**
 * A menu of four actions on a recipe, two of which start with the same letter, which says what it
 * last told its owner: an example.
 */
function ToldMenuOfFour(): ReactElement {
  const [told, setTold] = useState("");
  return (
    <div className="room-for-a-popup at-the-end">
      <Menu
        trigger={{ label: "Actions de la recette" }}
        items={[
          { value: "dupliquer", label: "Dupliquer" },
          { value: "deplacer", label: "Déplacer" },
          { value: "imprimer", label: "Imprimer" },
          { value: "supprimer", label: "Supprimer la recette" },
        ]}
        onChoose={setTold}
      />
      <output>{told}</output>
      {next}
    </div>
  );
}

/** The deletion of a recipe, which says how many times it was confirmed. */
function ConfirmedDeletion(): ReactElement {
  const [times, setTimes] = useState(0);
  return (
    <div className="room-for-a-dialog">
      <DeletionOfARecipe onConfirm={() => setTimes(times + 1)} />
      <output>{times}</output>
    </div>
  );
}

/**
 * The deletion of a recipe at the end of a page taller than the window, which scrolls, and the
 * times it was confirmed: an example.
 */
function DeletionOnALongPage(): ReactElement {
  const [times, setTimes] = useState(0);
  return (
    <div className="column">
      <p className="taller-than-the-window">Une page plus haute que la fenêtre.</p>
      <DeletionOfARecipe onConfirm={() => setTimes((before) => before + 1)} />
      <output>{times}</output>
    </div>
  );
}

/**
 * A removal that shows a banner each time it is pressed, as a screen does, and says everything the
 * banners told it, in order. A banner that closes with the focus inside gives it to the removal,
 * an element the owner chose.
 */
function ToldBanner(): ReactElement {
  const [removals, setRemovals] = useState(0);
  const [told, setTold] = useState<readonly BannerClosing[]>([]);
  const removal = useRef<HTMLElement>(null);
  return (
    <div className="column">
      <Button ref={removal} onClick={() => setRemovals(removals + 1)}>
        Supprimer la tarte au citron
      </Button>
      {removals > 0 ? (
        <UndoBanner
          key={removals}
          message="Tarte au citron supprimée."
          action="Annuler"
          closeLabel="Fermer"
          onClose={(closing, { hadFocus }) => {
            setTold((before) => [...before, closing]);
            if (hadFocus) {
              removal.current?.focus();
            }
          }}
        />
      ) : null}
      <output>{told.join(" ")}</output>
    </div>
  );
}

const NOTE_REFUSED = "La note n'a pas été enregistrée.";

/**
 * The note of a supplier, of several lines (an example), whose owner keeps what is committed or
 * refuses it while the test asks it to, and tells every commit in its output, as JSON.
 */
function ToldNote(): ReactElement {
  const [value, setValue] = useState("Livraison le mardi.");
  const [error, setError] = useState<string>();
  const [commits, setCommits] = useState<readonly string[]>([]);
  const [isRefusing, setIsRefusing] = useState(false);
  const commit = (typed: string): Promise<boolean> => {
    setCommits((before) => [...before, typed]);
    if (isRefusing) {
      setError(NOTE_REFUSED);
      return Promise.resolve(false);
    }
    setError(undefined);
    setValue(typed);
    return Promise.resolve(true);
  };
  return (
    <div className="column">
      <InlineField
        label="Note du fournisseur"
        value={value}
        isMultiline
        onCommit={commit}
        onRevert={() => setError(undefined)}
        {...(error === undefined ? {} : { error })}
      />
      <Button aria-pressed={isRefusing} onClick={() => setIsRefusing(!isRefusing)}>
        Refuser les envois
      </Button>
      <output>{JSON.stringify(commits)}</output>
    </div>
  );
}

// An icon of the catalogue whose parts move on their own: the beaters of a hand mixer.
const HandMixerIcon = iconOf("batteur");

export const FIXTURE_VIEWS: readonly View[] = [
  {
    // A badge holding an icon of the catalogue, beside a text to move the pointer to: what the
    // test of the motions hovers.
    ...FIXTURE,
    component: "badge",
    state: "motion",
    render: () => (
      <div className="row">
        <Badge colour={BadgeColour.CatAmber} icon={HandMixerIcon} />
        <p>Batteur</p>
      </div>
    ),
  },
  {
    // A button without a name, which a person who does not see the page cannot tell from another:
    // what the test of the accessibility check opens.
    ...FIXTURE,
    component: "fixture",
    state: "planted-violation",
    render: () => <button type="button" id="planted-violation" />,
  },
  {
    // An inline style written in the page, which its policy refuses: what the test of the policy opens.
    ...FIXTURE,
    component: "fixture",
    state: "planted-inline-style",
    render: () => <p ref={(text) => text?.setAttribute("style", "margin: 0")}>Tarte au citron</p>,
  },
  { ...FIXTURE, component: "form", state: "example", render: () => <ExampleForm /> },
  { ...FIXTURE, component: "form", state: "described", render: () => <DescribedFields /> },
  { ...FIXTURE, component: "editing", state: "note", render: () => <ToldNote /> },
  { ...FIXTURE, component: "choices", state: "filter-chips", render: () => <ToldCategories /> },
  { ...FIXTURE, component: "choices", state: "tabs", render: () => <ToldPurchasing /> },
  { ...FIXTURE, component: "choices", state: "two-way-switch", render: () => <ToldMode /> },
  { ...FIXTURE, component: "overlays", state: "menu", render: () => <ToldMenu /> },
  { ...FIXTURE, component: "overlays", state: "context-menu", render: () => <ToldKeyedMenu /> },
  { ...FIXTURE, component: "sheet", state: "created", render: () => <ToldSupplier /> },
  { ...FIXTURE, component: "sheet", state: "with-a-select", render: () => <SheetWithASelect /> },
  { ...FIXTURE, component: "sheet", state: "from-a-menu", render: () => <MenuThatOpensASheet /> },
  {
    ...FIXTURE,
    component: "overlays",
    state: "popover",
    render: () => (
      <div className="room-for-a-popup">
        <CategoryOfARecipe />
      </div>
    ),
  },
  { ...FIXTURE, component: "overlays", state: "dialog", render: () => <ConfirmedDeletion /> },
  {
    ...FIXTURE,
    component: "overlays",
    state: "dialog-on-a-long-page",
    render: () => <DeletionOnALongPage />,
  },
  {
    // The chip of the category at the end of a page taller than the window, in an overlay layer
    // of its own, and a button after it, which Tab out of the popover reaches.
    ...FIXTURE,
    component: "overlays",
    state: "popover-on-a-long-page",
    render: () => (
      <div className="column">
        <p className="taller-than-the-window">Une page plus haute que la fenêtre.</p>
        <OverlayLayer>
          <CategoryOfARecipe />
        </OverlayLayer>
        <Button>Suivant</Button>
      </div>
    ),
  },
  {
    // The chip of the category in the bottom right corner of the window, where the popover has no
    // room under it, a text at the top to press beside it.
    ...FIXTURE,
    component: "overlays",
    state: "popover-at-the-edge",
    render: () => (
      <div className="room-for-a-dialog at-the-bottom-end">
        <p>Une note à côté de la catégorie.</p>
        <CategoryOfARecipe />
      </div>
    ),
  },
  { ...FIXTURE, component: "banner", state: "told", render: () => <ToldBanner /> },
  { ...FIXTURE, component: "busy", state: "once-pressed", render: () => <ButtonBusyOncePressed /> },
  {
    ...KEYBOARD,
    state: "button",
    render: () => (
      <div className="row">
        <CountingButton />
        {next}
      </div>
    ),
  },
  {
    // Three tabs and their panels, the middle one chosen: an example.
    ...KEYBOARD,
    state: "tabs",
    render: () => (
      <Tabs defaultValue="semaine">
        <div className="column">
          <TabList
            label="Période"
            tabs={[
              { value: "jour", label: "Jour" },
              { value: "semaine", label: "Semaine" },
              { value: "mois", label: "Mois" },
            ]}
          />
          <TabPanel value="jour">Les ventes du jour.</TabPanel>
          <TabPanel value="semaine">Les ventes de la semaine.</TabPanel>
          <TabPanel value="mois">Les ventes du mois.</TabPanel>
          {next}
        </div>
      </Tabs>
    ),
  },
  {
    ...KEYBOARD,
    state: "field",
    render: () => (
      <div className="column">
        <Field label="Nom" />
        {next}
      </div>
    ),
  },
  { ...KEYBOARD, state: "menu", render: () => <ToldMenuOfFour /> },
  {
    // A select with nothing chosen, two options starting with A and one with an accent: an example.
    ...KEYBOARD,
    state: "select-letters",
    render: () => (
      <div className="column">
        <Select
          label="Ingrédient"
          placeholder="Choisis un ingrédient"
          options={[
            { value: "ail", label: "Ail" },
            { value: "amande", label: "Amande" },
            { value: "beurre", label: "Beurre" },
            { value: "emince", label: "Émincé de volaille" },
          ]}
        />
        {next}
      </div>
    ),
  },
  {
    ...KEYBOARD,
    state: "select",
    render: () => (
      <div className="column">
        <KindOfArticle />
        {next}
      </div>
    ),
  },
];
