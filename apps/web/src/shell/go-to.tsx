import {
  BadgeColour,
  ChefHatIcon,
  CommandPalette,
  hueOfIcon,
  iconOfKey,
  LayersIcon,
  PackageIcon,
  type PaletteGroup,
  type PaletteResult,
  PlusIcon,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, type NavigateFunction, useNavigate } from "react-router";
import type { PaletteAction, SearchResult, SearchResults } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { Created, creationAsked } from "../creation/creation-asked.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { CATEGORY_COLOUR } from "../recipes/category-shown.ts";
import { CREATES_A_RECIPE } from "../recipes/creates-a-recipe.ts";
import { HomeParameter, Path } from "../routes/paths.ts";

/**
 * The commands of the core that the interface has no screen to run from anywhere yet: the palette
 * leaves them out. A category is created from the category of a recipe alone.
 */
const NOT_RUN_HERE: ReadonlySet<PaletteAction> = new Set(["new_category"]);

/** What a result opens or runs, as the key the palette gives back when it is chosen. */
function keyOf({ found }: SearchResult): string {
  return found.kind === "action" ? `action:${found.action}` : `${found.kind}:${found.id}`;
}

/** A result as the palette draws it: its badge in the hue of its category or of its icon. */
function resultOf(result: SearchResult, open: string): PaletteResult {
  const { found, name, detail, colour, icon } = result;
  const key = keyOf(result);
  const said = detail === null ? {} : { detail };
  switch (found.kind) {
    case "action":
      return {
        key,
        label: name,
        icon: iconOfKey(icon, PlusIcon),
        ...(found.keysShown === null ? {} : { keys: found.keysShown }),
      };
    case "article":
      return {
        key,
        label: name,
        ...said,
        action: open,
        badge: { colour: hueOfIcon(icon, BadgeColour.Grey), icon: iconOfKey(icon, PackageIcon) },
      };
    case "recipe":
    case "category":
      return {
        key,
        label: name,
        ...said,
        action: open,
        badge: {
          colour: colour === null ? BadgeColour.Grey : CATEGORY_COLOUR[colour],
          icon: iconOfKey(icon, found.kind === "recipe" ? ChefHatIcon : LayersIcon),
        },
      };
  }
}

/** The groups of the core as the palette shows them, the commands it does not run left out. */
function groupsOf(answered: SearchResults | undefined, open: string): readonly PaletteGroup[] {
  return (answered?.groups ?? [])
    .map((group) => ({
      key: group.group,
      title: group.title,
      results: group.results
        .filter(({ found }) => found.kind !== "action" || !NOT_RUN_HERE.has(found.action))
        .map((result) => resultOf(result, open)),
    }))
    .filter((group) => group.results.length > 0);
}

/** The result chosen, by its key, among those the core answered. */
function foundBy(answered: SearchResults | undefined, key: string): SearchResult | undefined {
  return answered?.groups.flatMap((group) => group.results).find((result) => keyOf(result) === key);
}

/** Opens the page of what was found, or runs the command found; a command that failed is said. */
async function goTo(
  { found }: SearchResult,
  navigate: NavigateFunction,
): Promise<"done" | "exportFailed" | "importFailed"> {
  switch (found.kind) {
    case "recipe":
      await navigate(generatePath(Path.Recipe, { id: found.id }));
      return "done";
    case "article":
      await navigate(generatePath(Path.Article, { id: found.id }));
      return "done";
    case "category":
      await navigate(`${Path.Home}?${new URLSearchParams({ [HomeParameter.Category]: found.id })}`);
      return "done";
    case "action":
      return run(found.action, navigate);
  }
}

async function run(
  action: PaletteAction,
  navigate: NavigateFunction,
): Promise<"done" | "exportFailed" | "importFailed"> {
  switch (action) {
    case "new_recipe":
      await navigate(Path.Home, { state: CREATES_A_RECIPE });
      return "done";
    case "new_article":
      await navigate(Path.Purchasing, { state: creationAsked(Created.Article) });
      return "done";
    case "new_supplier":
      await navigate(Path.Suppliers, { state: creationAsked(Created.Supplier) });
      return "done";
    case "settings":
      await navigate(Path.Settings);
      return "done";
    case "export":
      return desktopApi.startExport().then(
        () => "done",
        () => "exportFailed",
      );
    case "import":
      return desktopApi.startImport().then(
        () => "done",
        () => "importFailed",
      );
    case "new_category":
      return "done";
  }
}

/**
 * The palette open: the core searched for the text typed, at once for the empty text and once
 * the typing rests after, and its results shown as it groups them. A result chosen opens its page
 * or runs its command, and the palette closes; a command that does not start keeps it open and
 * says so.
 */
function GoToPalette({ onClose }: { readonly onClose: () => void }): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const [text, setText] = useState("");
  const [failure, setFailure] = useState<"exportFailed" | "importFailed" | undefined>(undefined);
  const { listed, hasFailed, answeredFor } = useAskedListing(
    () => desktopApi.searchEverything(text),
    { resting: text },
  );
  const groups = groupsOf(listed, t("goTo.open"));
  const count = groups.reduce((sum, group) => sum + group.results.length, 0);
  const isNoneFound = !hasFailed && answeredFor === text && listed?.groups.length === 0;
  const notice = hasFailed
    ? t("goTo.failed")
    : failure === undefined
      ? undefined
      : t(`goTo.${failure}`);

  async function choose(key: string): Promise<void> {
    const chosen = foundBy(listed, key);
    if (chosen === undefined) {
      return;
    }
    const gone = await goTo(chosen, navigate);
    if (gone === "done") {
      onClose();
    } else {
      setFailure(gone);
    }
  }

  return (
    <CommandPalette
      label={t("goTo.label")}
      fieldLabel={t("goTo.field")}
      value={text}
      onValueChange={(typed) => {
        setFailure(undefined);
        setText(typed);
      }}
      groups={groups}
      onChoose={(key) => void choose(key)}
      onClose={onClose}
      closeKey={t("goTo.close")}
      hints={[t("goTo.choose"), t("goTo.opens")]}
      status={t("goTo.found", { count })}
      {...(isNoneFound ? { none: t("goTo.none") } : {})}
      {...(notice === undefined ? {} : { notice })}
    />
  );
}

/** Whether the keys pressed are ⌘K, and ⌘K alone. */
function isGoToKey(event: KeyboardEvent): boolean {
  return (
    event.key.toLowerCase() === "k" &&
    event.metaKey &&
    !event.shiftKey &&
    !event.altKey &&
    !event.ctrlKey
  );
}

/**
 * "Aller à…": ⌘K, from any screen of the frame, opens the palette over the content, searched by
 * the core; Escape, a press beside it, or a result chosen closes it. It opens on an empty text.
 */
export function GoTo(): ReactElement | null {
  const [isOpen, setIsOpen] = useState(false);
  useEffect(() => {
    const onKey = (event: KeyboardEvent): void => {
      if (isGoToKey(event) && !event.defaultPrevented) {
        event.preventDefault();
        setIsOpen(true);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  return isOpen ? <GoToPalette onClose={() => setIsOpen(false)} /> : null;
}
