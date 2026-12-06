import { Badge, FlameIcon, HandIcon, type Icon, ScaleIcon, SnowflakeIcon } from "@comptoir/ui";
import {
  type ReactElement,
  type ReactNode,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { type PrintedPage, pagesOf } from "./printed-pages.ts";
import { badgeOfCategory, type Sheet, type SheetShown } from "./recipe-sheet.ts";
import { StepTimePills } from "./step-time-pills.tsx";

type Fact = Sheet["facts"][number];

/** The icon of each fact of the head: the batch, then the kinds of time. */
const FACT_ICON: Readonly<Record<Fact["kind"], Icon>> = {
  batch: ScaleIcon,
  working: HandIcon,
  appliance: FlameIcon,
  resting: SnowflakeIcon,
};

/** A unit of a column of the printed page, which a page holds whole: a line, or a step, under the
 * heading of its list when it opens it. */
type Unit = { readonly key: string; readonly heading?: string; readonly content: ReactNode };

/** The units of a list: each of its lines, the heading kept with the first. */
function unitsOf<T extends { readonly id: string }>(
  heading: string,
  lines: readonly T[],
  content: (line: T) => ReactNode,
): Unit[] {
  return lines.map((line, place) => ({
    key: line.id,
    ...(place === 0 ? { heading } : {}),
    content: content(line),
  }));
}

function QuantityLine({
  line,
}: {
  readonly line: { readonly nameShown: string; readonly quantityShown: string };
}): ReactElement {
  return (
    <div className="recipe-print-line">
      <b>{line.quantityShown}</b>
      <span>{line.nameShown}</span>
    </div>
  );
}

function StepLine({ step }: { readonly step: Sheet["steps"][number] }): ReactElement {
  return (
    <div className="recipe-print-step">
      <span className="recipe-print-step-number">{step.number}</span>
      <span className="recipe-print-step-text">
        {step.text} <StepTimePills step={step} />
      </span>
    </div>
  );
}

/** The units of the two columns: the bases then what to weigh, and the method. */
function useColumns(sheet: Sheet): { readonly left: Unit[]; readonly right: Unit[] } {
  const { t } = useTranslation();
  return {
    left: [
      ...unitsOf(t("recipes.sheet.bases"), sheet.bases, (line) => <QuantityLine line={line} />),
      ...unitsOf(t("recipes.sheet.ingredients"), sheet.ingredients, (line) => (
        <QuantityLine line={line} />
      )),
    ],
    right: unitsOf(t("recipes.sheet.method"), sheet.steps, (step) => <StepLine step={step} />),
  };
}

function PrintedUnit({ unit }: { readonly unit: Unit }): ReactElement {
  return (
    <div className="recipe-print-unit" data-opens={unit.heading === undefined ? undefined : ""}>
      {unit.heading === undefined ? null : <p className="recipe-print-heading">{unit.heading}</p>}
      {unit.content}
    </div>
  );
}

/** The head of the first page: the badge of the category, the name, the category, the facts. */
function PrintedHead({ shown }: { readonly shown: SheetShown }): ReactElement {
  const { sheet, categories } = shown;
  const category = sheet.categoryId === null ? undefined : categories.get(sheet.categoryId);
  const badge = badgeOfCategory(category);
  return (
    <div className="recipe-print-top">
      <div className="recipe-print-head">
        {badge === undefined ? null : <Badge colour={badge.colour} icon={badge.icon} />}
        <div>
          <p className="recipe-print-title">{sheet.name}</p>
          {category === undefined ? null : <p className="recipe-print-category">{category.name}</p>}
        </div>
      </div>
      <ul className="recipe-print-facts">
        {sheet.facts.map((fact) => {
          const FactIcon = FACT_ICON[fact.kind];
          return (
            <li key={`${fact.kind}-${fact.said}`}>
              <FactIcon aria-hidden />
              <b>{fact.value}</b> {fact.said}
            </li>
          );
        })}
      </ul>
    </div>
  );
}

/** The band at the top of each next page: the name of the recipe, and its category. */
function PrintedBand({ shown }: { readonly shown: SheetShown }): ReactElement {
  const { sheet, categories } = shown;
  const category = sheet.categoryId === null ? undefined : categories.get(sheet.categoryId);
  return (
    <div className="recipe-print-top recipe-print-band">
      <p className="recipe-print-band-title">{sheet.name}</p>
      {category === undefined ? null : <p className="recipe-print-category">{category.name}</p>}
    </div>
  );
}

/** A printed page: its top, the units of its columns, its foot at the bottom. */
function PrintedSheet({
  top,
  columns,
  methodOnly,
  shown,
}: {
  readonly top: ReactNode;
  readonly columns: { readonly left: readonly Unit[]; readonly right: readonly Unit[] };
  readonly methodOnly: boolean;
  readonly shown: SheetShown;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <section className="recipe-print-sheet">
      {top}
      <div className="recipe-print-columns" data-method-only={methodOnly ? "" : undefined}>
        {methodOnly ? null : (
          <div className="recipe-print-column" data-column="left">
            {columns.left.map((unit) => (
              <PrintedUnit key={unit.key} unit={unit} />
            ))}
          </div>
        )}
        <div className="recipe-print-column" data-column="right">
          {columns.right.map((unit) => (
            <PrintedUnit key={unit.key} unit={unit} />
          ))}
        </div>
      </div>
      <p className="recipe-print-foot">
        <strong>{t("productName")}</strong>
        <span>
          {shown.sheet.venueName === null
            ? t("recipes.sheet.printedOn", { day: shown.sheet.dayShown })
            : t("recipes.sheet.printedOnAt", {
                venue: shown.sheet.venueName,
                day: shown.sheet.dayShown,
              })}
        </span>
      </p>
    </section>
  );
}

const topOf = (element: Element | null | undefined): number =>
  element?.getBoundingClientRect().top ?? 0;

/** The heights the pages are made from, read on the two sheets drawn to measure them. */
function measured(frame: HTMLElement): Parameters<typeof pagesOf>[0] {
  const [first, next] = frame.querySelectorAll(".recipe-print-sheet");
  const footOfNext = topOf(next?.querySelector(".recipe-print-foot"));
  const heightsIn = (column: string) =>
    Array.from(
      first?.querySelectorAll(`[data-column="${column}"] > .recipe-print-unit`) ?? [],
      (unit) => unit.getBoundingClientRect().height,
    );
  return {
    firstRoom:
      footOfNext -
      topOf(next) -
      (topOf(first?.querySelector(".recipe-print-column")) - topOf(first)),
    nextRoom: footOfNext - topOf(next?.querySelector(".recipe-print-column")),
    left: heightsIn("left"),
    right: heightsIn("right"),
  };
}

/**
 * The printed page of a technical sheet (CPT-07.7), which only paper shows: A4 pages of narrow
 * margins and large type, without the navigation and without a cost. The first page starts with
 * the head and the facts, each next one with a band of the title, and each ends with the foot, the
 * day of the sheet. The pages are laid out here (`printed-pages.ts`): the sheet is first drawn
 * whole, out of sight, beside a next page left empty, to measure its units and the room of each
 * page, then in its pages; again once the fonts have loaded, which change the heights.
 */
export function RecipePrintedPage({ shown }: { readonly shown: SheetShown }): ReactElement {
  const columns = useColumns(shown.sheet);
  const methodOnly = columns.left.length === 0;
  const frame = useRef<HTMLDivElement>(null);
  const [pages, setPages] = useState<readonly PrintedPage[] | undefined>(undefined);
  const [fontsLoaded, setFontsLoaded] = useState(false);

  // biome-ignore lint/correctness/useExhaustiveDependencies(shown): another sheet is measured again.
  useLayoutEffect(() => {
    setPages(undefined);
  }, [shown]);

  useLayoutEffect(() => {
    if (pages === undefined && frame.current !== null) {
      setPages(pagesOf(measured(frame.current)));
    }
  }, [pages]);

  useEffect(() => {
    let isCurrent = true;
    document.fonts.ready.then(() => {
      if (isCurrent) {
        setFontsLoaded(true);
        setPages(undefined);
      }
    });
    return () => {
      isCurrent = false;
    };
  }, []);

  const pick = (units: readonly Unit[], places: readonly number[]) =>
    places.flatMap((place) => units[place] ?? []);
  return (
    <div
      ref={frame}
      className="recipe-print"
      data-paged={pages !== undefined && fontsLoaded ? "" : undefined}
    >
      {pages === undefined ? (
        <>
          <PrintedSheet
            top={<PrintedHead shown={shown} />}
            columns={columns}
            methodOnly={methodOnly}
            shown={shown}
          />
          <PrintedSheet
            top={<PrintedBand shown={shown} />}
            columns={{ left: [], right: [] }}
            methodOnly={methodOnly}
            shown={shown}
          />
        </>
      ) : (
        pages.map((page, number) => (
          <PrintedSheet
            // biome-ignore lint/suspicious/noArrayIndexKey: a page is its place in the sheet.
            key={number}
            top={number === 0 ? <PrintedHead shown={shown} /> : <PrintedBand shown={shown} />}
            columns={{
              left: pick(columns.left, page.left),
              right: pick(columns.right, page.right),
            }}
            methodOnly={methodOnly}
            shown={shown}
          />
        ))
      )}
    </div>
  );
}
