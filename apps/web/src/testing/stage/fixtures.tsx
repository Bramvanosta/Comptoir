import { Button } from "@comptoir/ui";
import { type ReactElement, useEffect, useState } from "react";
import { Link } from "react-router";
import { CoreFailure, desktopApi } from "../../api/desktop-client.ts";
import {
  keyOfCountedParts,
  useStationPreferences,
} from "../../profitability/station-preferences.tsx";
import { Area } from "../../routes/areas.ts";
import type { ApplicationScreen } from "../../routes/screens.tsx";
import { ScreenToolbar } from "../../shell/screen-toolbar.tsx";
import {
  AreaFixturePath,
  BARE_FIXTURE_PATH,
  FIXTURE_RECIPE_ID,
  FIXTURE_SUPPLIER,
  FixturePath,
  LABOUR_COST_FIXTURE_PATH,
  PAGE_FIXTURE_PATH,
} from "./fixture-paths.ts";

// An example of a text, in a fixture: nothing of the catalog.
const EXAMPLE_TEXT = "Tarte au citron";

/** What a call of the core met, as the fixtures show it: the kind and the message of its failure. */
function shownFailure(failure: unknown): string {
  return failure instanceof CoreFailure
    ? `${failure.error.kind}: ${failure.message}`
    : "Un échec qui n'est pas celui du client.";
}

/**
 * Calls the command `createSupplier` once it shows, with the name of the supplier then its note,
 * and shows the name the core answered, or the kind and the message of the failure it met.
 * Nothing of the catalog: an example.
 */
function CommandWithArguments(): ReactElement {
  const [shown, setShown] = useState<string>();
  useEffect(() => {
    desktopApi.createSupplier({ name: FIXTURE_SUPPLIER.name, note: FIXTURE_SUPPLIER.note }).then(
      (supplier) => setShown(`Créé : ${supplier.name}`),
      (failure: unknown) => setShown(shownFailure(failure)),
    );
  }, []);
  return (
    <main>
      <h1>{EXAMPLE_TEXT}</h1>
      {shown === undefined ? null : <p>{shown}</p>}
    </main>
  );
}

/**
 * Calls the command `about` once it shows, and shows what the core answered, or the kind and the
 * message of the failure it met, as the client gives them. Nothing of the catalog: an example.
 */
function CommandCalled(): ReactElement {
  const [shown, setShown] = useState<string>();
  useEffect(() => {
    desktopApi.about().then(
      (about) => setShown(`Version ${about.version}, poste ${about.station}`),
      (failure: unknown) => setShown(shownFailure(failure)),
    );
  }, []);
  return (
    <main>
      <h1>{EXAMPLE_TEXT}</h1>
      {shown === undefined ? null : <p>{shown}</p>}
    </main>
  );
}

// The places of the calls of `CommandsInTurn`, each the key of what it shows.
const CALLS_IN_TURN = [0, 1, 2] as const;

/**
 * Calls the command `about` twice, then `listSuppliers`, in this order, once it shows,
 * without waiting for an answer between them, and shows what each one answered or the failure it
 * met, in the order of the calls. Nothing of the catalog: an example.
 */
function CommandsInTurn(): ReactElement {
  const [shown, setShown] = useState<Readonly<Record<number, string>>>({});
  useEffect(() => {
    const calls: readonly (() => Promise<string>)[] = [
      () => desktopApi.about().then(({ version }) => `Version ${version}`),
      () => desktopApi.about().then(({ version }) => `Version ${version}`),
      () =>
        desktopApi.listSuppliers().then(({ suppliers }) => `Fournisseurs : ${suppliers.length}`),
    ];
    calls.forEach((call, place) => {
      call().then(
        (said) => setShown((before) => ({ ...before, [place]: said })),
        (failure: unknown) => setShown((before) => ({ ...before, [place]: shownFailure(failure) })),
      );
    });
  }, []);
  return (
    <main>
      <h1>{EXAMPLE_TEXT}</h1>
      <ol>
        {CALLS_IN_TURN.map((call) => (
          <li key={call}>{shown[call] ?? ""}</li>
        ))}
      </ol>
    </main>
  );
}

const FIXTURES: Readonly<Record<FixturePath, () => ReactElement>> = {
  [FixturePath.PlantedViolation]: () => (
    <main>
      <h1>{EXAMPLE_TEXT}</h1>
      <button type="button" id="planted-violation" />
    </main>
  ),
  [FixturePath.PlantedInlineStyle]: () => (
    <main>
      <h1>{EXAMPLE_TEXT}</h1>
      <p ref={(text) => text?.setAttribute("style", "margin: 0")}>{EXAMPLE_TEXT}</p>
    </main>
  ),
  [FixturePath.CommandCalled]: () => <CommandCalled />,
  [FixturePath.CommandWithArguments]: () => <CommandWithArguments />,
  [FixturePath.CommandsInTurn]: () => <CommandsInTurn />,
};

/** The fixture screen the stage shows at a path, or nothing at a path of the application. */
export function fixtureAt(path: string): ReactElement | undefined {
  return Object.entries(FIXTURES).find(([fixturePath]) => fixturePath === path)?.[1]();
}

/**
 * The full cost of an example recipe of the parts the station counts, asked again each time
 * Réglages changes them: what a screen that shows a cost does with the parts the station counts.
 * Nothing of the catalog: an example.
 */
function CostWithTheLabourOfTheStation(): ReactElement {
  const counted = useStationPreferences()?.preferences?.countedParts;
  const countedKey = counted === undefined ? undefined : keyOfCountedParts(counted);
  const [shown, setShown] = useState<string>();
  // biome-ignore lint/correctness/useExhaustiveDependencies: the parts counted by their key are what asks again.
  useEffect(() => {
    if (counted === undefined) {
      return;
    }
    let isShown = true;
    desktopApi.readFullCost(FIXTURE_RECIPE_ID, counted).then(
      (cost) => {
        if (isShown) {
          setShown(`${cost.costShown} ${cost.perShown}`);
        }
      },
      (failure: unknown) => {
        if (isShown) {
          setShown(shownFailure(failure));
        }
      },
    );
    return () => {
      isShown = false;
    };
  }, [countedKey]);
  return (
    <>
      <ScreenToolbar title="Exemple de coût" />
      <p>{shown ?? ""}</p>
    </>
  );
}

// Enough lines of an example for the screen of Activity to be longer than the window of a phone,
// whose last one shows above the bar of the navigation once the window is scrolled to the end;
// each a control, so that the keyboard reaches one that the bar covers.
const LINE_COUNT = 40;
const LINES = Array.from({ length: LINE_COUNT }, (_, index) => `Exemple de ligne ${index + 1}`);

/**
 * A screen of each area, which the stage adds to those of the application: the navigation of the
 * stage shows every entry, and the one of the area of the screen as current. Never shipped; the
 * titles are examples, nothing of the catalog.
 */
export const AREA_FIXTURES: readonly ApplicationScreen[] = [
  {
    path: AreaFixturePath.Recipes,
    area: Area.Recipes,
    element: (
      <>
        <ScreenToolbar title="Exemple de recettes" subtitle="Exemple de sous-titre" />
        <p>{"Exemple de contenu"}</p>
      </>
    ),
  },
  {
    path: LABOUR_COST_FIXTURE_PATH,
    area: Area.Recipes,
    element: <CostWithTheLabourOfTheStation />,
  },
  {
    path: AreaFixturePath.Purchasing,
    area: Area.Purchasing,
    element: (
      <>
        <ScreenToolbar title="Exemple d'achats" />
        <Link to={PAGE_FIXTURE_PATH}>{"Exemple d'article"}</Link>
      </>
    ),
  },
  {
    path: PAGE_FIXTURE_PATH,
    area: Area.Purchasing,
    element: <ScreenToolbar title="Exemple d'article" isReachedFromAList />,
  },
  {
    path: AreaFixturePath.Activity,
    area: Area.Activity,
    element: (
      <>
        <ScreenToolbar title="Exemple d'activité" />
        <ol>
          {LINES.map((line) => (
            <li key={line}>
              <Button>{line}</Button>
            </li>
          ))}
        </ol>
      </>
    ),
  },
];

/** A bare screen, which the stage adds too: no frame, its own `main`. */
export const BARE_FIXTURE: ApplicationScreen = {
  path: BARE_FIXTURE_PATH,
  isBare: true,
  element: (
    <main>
      <h1>{"Exemple d'écran sans cadre"}</h1>
    </main>
  ),
};
