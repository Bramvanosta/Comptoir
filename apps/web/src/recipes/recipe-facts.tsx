import {
  BadgeColour,
  BadgeSize,
  Button,
  ButtonSize,
  ButtonVariant,
  ChefHatIcon,
  ColumnAlign,
  iconOfKey,
  Line,
  Lines,
  List,
  ListRow,
  Rate,
  type RowBadge,
  RowTone,
  Section,
  SectionHeader,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  Swatch,
  Table,
  Tag,
  TagTone,
  TriangleAlertIcon,
} from "@comptoir/ui";
import {
  type ReactElement,
  type ReactNode,
  type RefObject,
  useCallback,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type {
  AllergenBrought,
  AllergenTag,
  ArticleOnItsPage,
  ComponentAllergensShown,
  ComponentValuesShown,
  ErrorDto,
  FactsTone,
  RecipeAllergensShown,
  RecipeValuesShown,
  SheetAllergens,
  SheetValues,
  ToType,
  ToTypeIn,
  ValuesTable,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { useDataChanged } from "../data/data-changed.ts";
import { ArticleAllergensSheet } from "../purchasing/article-allergens-sheet.tsx";
import { badgeOfArticle } from "../purchasing/article-types.ts";
import { Path } from "../routes/paths.ts";
import { CATEGORY_COLOUR } from "./category-shown.ts";
import type { Category } from "./listed-recipes.ts";
import type { SheetShown } from "./recipe-sheet.ts";
import { YIELD_ASKED } from "./yield-asked.ts";
import "./recipe-facts.css";

/** The two details of the column, each a sheet over the technical sheet. */
const Detail = { Allergens: "allergens", Values: "values" } as const;
type Detail = (typeof Detail)[keyof typeof Detail];

/** What "Saisir" asks for, and the detail it was pressed in, which comes back once it is done. */
type TypeIn = (opens: ToTypeIn, from?: Detail) => void;

/** The icon of the details of the allergens, as `AL-detail-allergenes` draws it. */
const ShieldCheckIcon = iconOfKey("shield-check", TriangleAlertIcon);

/** An allergen in a tag, with its icon: contained, or a trace outlined. */
export function AllergenTagShown({
  tag,
  tone = TagTone.Quiet,
}: {
  readonly tag: AllergenTag;
  readonly tone?: TagTone;
}): ReactElement {
  return (
    <Tag tone={tone} icon={iconOfKey(tag.icon, TriangleAlertIcon)}>
      {tag.shown}
    </Tag>
  );
}

/** Tags one after the other, wrapping, 6 points apart. */
export function Tags({ children }: { readonly children: ReactNode }): ReactElement {
  return <div className="recipe-facts-tags">{children}</div>;
}

/** "Saisir", small, which opens what is to type. */
function TypeInButton({ onPress }: { readonly onPress: () => void }): ReactElement {
  const { t } = useTranslation();
  return (
    <Button size={ButtonSize.Small} onClick={onPress}>
      {t("recipes.sheet.facts.toType")}
    </Button>
  );
}

/** Each thing to type, a line in the warn tone, what it misses under it, with "Saisir". */
export function ToTypeLines({
  toType,
  onTypeIn,
}: {
  readonly toType: readonly ToType[];
  readonly onTypeIn: (opens: ToTypeIn) => void;
}): ReactElement | null {
  if (toType.length === 0) {
    return null;
  }
  return (
    <Lines>
      {toType.map((line) => (
        <Line key={line.label} swatch={Swatch.Warn} label={line.label} detail={line.detail}>
          <TypeInButton onPress={() => onTypeIn(line.opens)} />
        </Line>
      ))}
    </Lines>
  );
}

/** "Détail", small, at the end of the heading of its part, which opens its sheet. */
function DetailButton({
  opener,
  onPress,
}: {
  readonly opener: RefObject<HTMLButtonElement | null>;
  readonly onPress: () => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Button ref={opener} size={ButtonSize.Small} onClick={onPress}>
      {t("recipes.sheet.facts.detail")}
    </Button>
  );
}

/**
 * "Allergènes" in the column: its count, the tags of what it contains, each with its cereals or
 * its nuts, then "Peut contenir" and the outlined tags of its traces, or what none means; then each
 * article whose allergens are not typed, with "Saisir".
 */
function AllergensPart({
  allergens,
  opener,
  onDetail,
  onTypeIn,
}: {
  readonly allergens: SheetAllergens;
  readonly opener: RefObject<HTMLButtonElement | null>;
  readonly onDetail: () => void;
  readonly onTypeIn: TypeIn;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Section>
      <SectionHeader
        title={t("recipes.sheet.facts.allergens")}
        meta={allergens.countShown}
        actions={<DetailButton opener={opener} onPress={onDetail} />}
      />
      <div className="recipe-facts-body">
        {allergens.contained.length === 0 ? null : (
          <Tags>
            {allergens.contained.map((tag) => (
              <AllergenTagShown key={tag.key} tag={tag} />
            ))}
          </Tags>
        )}
        {allergens.traces.length === 0 ? null : (
          <Tags>
            <span className="recipe-facts-may-contain">{t("recipes.sheet.facts.mayContain")}</span>
            {allergens.traces.map((tag) => (
              <AllergenTagShown key={tag.key} tag={tag} tone={TagTone.Outline} />
            ))}
          </Tags>
        )}
        {allergens.noneShown === null ? null : (
          <p className="recipe-facts-none">{allergens.noneShown}</p>
        )}
        <ToTypeLines toType={allergens.toType} onTypeIn={onTypeIn} />
      </div>
    </Section>
  );
}

/**
 * "Valeurs" in the column: what its four lines are of, the energy, the fat, the sugars and the
 * salt, then what is to type for them, with "Saisir"; or `aucune`.
 */
function ValuesPart({
  values,
  opener,
  onDetail,
  onTypeIn,
}: {
  readonly values: SheetValues;
  readonly opener: RefObject<HTMLButtonElement | null>;
  readonly onDetail: () => void;
  readonly onTypeIn: TypeIn;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Section>
      <SectionHeader
        title={t("recipes.sheet.facts.values")}
        meta={values.state === "none" ? values.shown : values.givenFor}
        actions={<DetailButton opener={opener} onPress={onDetail} />}
      />
      {values.state === "none" ? null : (
        <div className="recipe-facts-body">
          <Lines>
            {values.lines.map((line) => (
              <Line key={line.label} label={line.label} value={line.values[0]} />
            ))}
          </Lines>
          <ToTypeLines toType={values.toType} onTypeIn={onTypeIn} />
        </div>
      )}
    </Section>
  );
}

/** The badge of a component of the sheet, its own icon: a base in the hue of its category. */
function badgeOfAComponent(shown: SheetShown, id: string): RowBadge {
  const { sheet, categories } = shown;
  const base = sheet.bases.find((one) => one.id === id);
  if (base !== undefined) {
    const category = base.categoryId === null ? undefined : categories.get(base.categoryId);
    return {
      colour: category === undefined ? BadgeColour.Grey : CATEGORY_COLOUR[category.colour],
      icon: iconOfKey(base.icon, ChefHatIcon),
      size: BadgeSize.Line,
    };
  }
  const ingredient = sheet.ingredients.find((one) => one.id === id);
  if (ingredient !== undefined) {
    return { ...badgeOfArticle(ingredient), size: BadgeSize.Line };
  }
  return { colour: BadgeColour.Grey, icon: ChefHatIcon, size: BadgeSize.Line };
}

/** An allergen and what brings it, in the hue of what it contains or, a trace, in grey. */
export function BroughtRow({
  brought,
  colour,
}: {
  readonly brought: AllergenBrought;
  readonly colour: BadgeColour;
}): ReactElement {
  return (
    <ListRow
      badge={{
        colour,
        icon: iconOfKey(brought.tag.icon, TriangleAlertIcon),
        size: BadgeSize.Line,
      }}
      title={brought.tag.shown}
      subtitle={brought.broughtBy}
      isWrapped
    />
  );
}

/** A column of a detail: its label, then what it holds, 8 points under it. */
function DetailColumn({ children }: { readonly children: ReactNode }): ReactElement {
  return <div className="recipe-facts-column">{children}</div>;
}

/** The label of a part of a detail, Prune A's `pa-label`. */
function DetailLabel({
  id,
  isApart = false,
  children,
}: {
  readonly id?: string;
  readonly isApart?: boolean;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <span id={id} className="ui-label recipe-facts-label" data-apart={isApart ? "" : undefined}>
      {children}
    </span>
  );
}

/** A component in the detail of the allergens: what it is, its tags, or "Saisir" while to complete. */
function ComponentAllergensRow({
  component,
  shown,
  onTypeIn,
}: {
  readonly component: ComponentAllergensShown;
  readonly shown: SheetShown;
  readonly onTypeIn: TypeIn;
}): ReactElement {
  const { toType } = component;
  return (
    <ListRow
      badge={badgeOfAComponent(shown, component.id)}
      title={component.name}
      subtitle={component.kindShown}
      subtitleTone={toType === null ? RowTone.Plain : RowTone.Warn}
      isFlagged={toType !== null}
    >
      <span className="recipe-facts-component-tags">
        {component.contained.map((tag) => (
          <AllergenTagShown key={tag.key} tag={tag} />
        ))}
        {component.traces.map((tag) => (
          <AllergenTagShown key={`traces ${tag.key}`} tag={tag} tone={TagTone.Outline} />
        ))}
        {component.noneShown === null ? null : <Rate>{component.noneShown}</Rate>}
        {toType === null ? null : (
          <TypeInButton onPress={() => onTypeIn(toType, Detail.Allergens)} />
        )}
      </span>
    </ListRow>
  );
}

/**
 * The detail of the allergens (`AL-detail-allergenes`, `AL-M4-detail`): "Contient" and what
 * brings each, "Peut contenir" and what brings each trace, "Ne contient pas" and its outlined tags,
 * under what is to complete; beside them, each component with its own.
 */
function AllergensDetail({
  detail,
  shown,
  onTypeIn,
}: {
  readonly detail: RecipeAllergensShown;
  readonly shown: SheetShown;
  readonly onTypeIn: TypeIn;
}): ReactElement {
  return (
    <SheetPart>
      <div className="recipe-facts-detail">
        <DetailColumn>
          <DetailLabel>{detail.containedShown}</DetailLabel>
          {detail.contained.length === 0 ? null : (
            <List label={detail.containedShown}>
              {detail.contained.map((brought) => (
                <BroughtRow key={brought.tag.key} brought={brought} colour={BadgeColour.Amber} />
              ))}
            </List>
          )}
          {detail.tracesShown === null ? null : (
            <>
              <DetailLabel isApart>{detail.tracesShown}</DetailLabel>
              <List label={detail.tracesShown}>
                {detail.traces.map((brought) => (
                  <BroughtRow key={brought.tag.key} brought={brought} colour={BadgeColour.Grey} />
                ))}
              </List>
            </>
          )}
          <DetailLabel isApart>
            {detail.notContainedShown}
            {detail.reservation === null ? null : (
              <span className="recipe-facts-reservation"> {detail.reservation}</span>
            )}
          </DetailLabel>
          <Tags>
            {detail.notContained.map((tag) => (
              <AllergenTagShown key={tag.key} tag={tag} tone={TagTone.Outline} />
            ))}
          </Tags>
        </DetailColumn>
        <DetailColumn>
          <DetailLabel>{detail.componentsShown}</DetailLabel>
          <List label={detail.componentsShown}>
            {detail.components.map((component) => (
              <ComponentAllergensRow
                key={component.id}
                component={component}
                shown={shown}
                onTypeIn={onTypeIn}
              />
            ))}
          </List>
        </DetailColumn>
      </div>
    </SheetPart>
  );
}

/** A label of the table muted, a "dont" line (AL, call 12 of the missing mockups). */
function RowLabel({ label, muted }: { readonly label: string; readonly muted: boolean }) {
  return muted ? <span className="recipe-facts-muted">{label}</span> : <>{label}</>;
}

/** The tone of a component's quantity in the detail of the values, as the core says it. */
const TONE_OF: Readonly<Record<FactsTone, RowTone>> = {
  plain: RowTone.Plain,
  muted: RowTone.Muted,
  warn: RowTone.Warn,
};

/** The values table, its seven rows, the columns the core gives (`Pour 100 g`, `Une pièce`). */
export function ValuesTableShown({ table }: { readonly table: ValuesTable }): ReactElement {
  const { t } = useTranslation();
  return (
    <Table
      label={t("recipes.sheet.facts.valuesTitle")}
      columns={[
        { label: t("recipes.sheet.facts.values"), isHeadEmpty: true },
        ...table.columns.map((label) => ({ label, align: ColumnAlign.End })),
      ]}
      rows={table.rows.map((row) => ({
        id: row.label,
        cells: [<RowLabel key="label" label={row.label} muted={row.muted} />, ...row.values],
      }))}
    />
  );
}

/** A component in the detail of the values: what it puts into a batch and its energy, or "Saisir". */
function ComponentValuesRow({
  component,
  shown,
  onTypeIn,
}: {
  readonly component: ComponentValuesShown;
  readonly shown: SheetShown;
  readonly onTypeIn: TypeIn;
}): ReactElement {
  const { t } = useTranslation();
  const { toType, whyShown, energyShown } = component;
  const quantity =
    whyShown === null
      ? component.quantityShown
      : t("recipes.sheet.facts.quantityAndWhy", {
          quantity: component.quantityShown,
          why: whyShown,
        });
  return (
    <ListRow
      badge={badgeOfAComponent(shown, component.id)}
      title={component.name}
      subtitle={quantity}
      subtitleTone={TONE_OF[component.tone]}
      isFlagged={component.tone === "warn"}
    >
      {energyShown === null ? null : <Rate>{energyShown}</Rate>}
      {toType === null ? null : <TypeInButton onPress={() => onTypeIn(toType, Detail.Values)} />}
    </ListRow>
  );
}

/**
 * The detail of the values (`AL-detail-valeurs`): the table per 100 g and per piece, and beside
 * it what each component brings to a batch; for a recipe without values, what that means alone.
 */
function ValuesDetail({
  detail,
  shown,
  onTypeIn,
}: {
  readonly detail: Extract<RecipeValuesShown, { state: "drawn" }>;
  readonly shown: SheetShown;
  readonly onTypeIn: TypeIn;
}): ReactElement {
  return (
    <SheetPart>
      <div className="recipe-facts-detail">
        <ValuesTableShown table={detail.table} />
        <DetailColumn>
          <DetailLabel>{detail.componentsShown}</DetailLabel>
          <List label={detail.componentsShown}>
            {detail.components.map((component) => (
              <ComponentValuesRow
                key={component.id}
                component={component}
                shown={shown}
                onTypeIn={onTypeIn}
              />
            ))}
          </List>
        </DetailColumn>
      </div>
    </SheetPart>
  );
}

/** What a detail holds once the core has answered, the one open. */
type DetailRead =
  | { readonly detail: typeof Detail.Allergens; readonly shown: RecipeAllergensShown }
  | { readonly detail: typeof Detail.Values; readonly shown: RecipeValuesShown };

/** Reads a detail of the recipe. */
async function readDetail(id: string, detail: Detail): Promise<Sent<DetailRead, ErrorDto>> {
  if (detail === Detail.Allergens) {
    const read = await sent(() => answerOrError(desktopApi.readRecipeAllergens(id)));
    return "data" in read ? { data: { detail, shown: read.data } } : read;
  }
  const read = await sent(() => answerOrError(desktopApi.readRecipeValues(id)));
  return "data" in read ? { data: { detail, shown: read.data } } : read;
}

/**
 * The detail open, read when it opens and again when what the database holds changed: none until
 * the core has answered, so that the sheet opens on what it says.
 */
function useDetail(id: string): {
  readonly open: DetailRead | undefined;
  readonly show: (detail: Detail) => void;
  readonly close: () => void;
} {
  const [open, setOpen] = useState<DetailRead | undefined>(undefined);
  const asked = useRef<Detail | undefined>(undefined);
  const show = useCallback(
    (detail: Detail) => {
      asked.current = detail;
      void readDetail(id, detail).then((read) => {
        if (asked.current === detail && "data" in read) {
          setOpen(read.data);
        }
      });
    },
    [id],
  );
  const close = useCallback(() => {
    asked.current = undefined;
    setOpen(undefined);
  }, []);
  useDataChanged(() => {
    if (asked.current !== undefined && open !== undefined) {
      show(asked.current);
    }
  });
  return { open, show, close };
}

/** The article whose sheet "Modifier" is open over the recipe, and where it was opened from. */
type Editing<From> = { readonly article: ArticleOnItsPage; readonly from: From | undefined };

/**
 * What "Saisir" opens, for a screen of a recipe: the sheet "Modifier" of an article over the
 * recipe, once the core has read it; a base on its tab Étiquette (AL, choice 21); the yield's
 * form in Édition for the weight after baking (choice 13). `leave` runs before an article's sheet
 * opens, `comeBack` once it closes with where it was opened from, `onSaved` once it is saved.
 */
export function useTypeIn<From>({
  recipeId,
  onSaved,
  leave,
  comeBack,
}: {
  readonly recipeId: string;
  readonly onSaved: () => void;
  readonly leave?: () => void;
  readonly comeBack?: (from: From) => void;
}): {
  readonly typeIn: (opens: ToTypeIn, from?: From) => void;
  readonly articleSheet: ReactElement | null;
} {
  const navigate = useNavigate();
  const [editing, setEditing] = useState<Editing<From> | undefined>(undefined);
  const typeIn = (opens: ToTypeIn, from?: From): void => {
    switch (opens.kind) {
      case "article":
        leave?.();
        void sent(() => answerOrError(desktopApi.readArticle(opens.articleId))).then((read) => {
          if ("data" in read && read.data.facts !== null) {
            setEditing({ article: read.data, from });
          } else if (from !== undefined) {
            comeBack?.(from);
          }
        });
        return;
      case "base":
        void navigate(generatePath(Path.RecipeLabel, { id: opens.recipeId }));
        return;
      case "yield":
        void navigate(generatePath(Path.Recipe, { id: recipeId }), { state: YIELD_ASKED });
        return;
    }
  };
  const closeTheArticle = (): void => {
    const from = editing?.from;
    setEditing(undefined);
    if (from !== undefined) {
      comeBack?.(from);
    }
  };
  const articleSheet =
    editing === undefined || editing.article.facts === null ? null : (
      <ArticleAllergensSheet
        article={editing.article}
        facts={editing.article.facts}
        isOpen
        onOpenChange={(isOpen) => (isOpen ? undefined : closeTheArticle())}
        onSaved={onSaved}
      />
    );
  return { typeIn, articleSheet };
}

/**
 * The allergens and the values of a recipe in the narrow column of its technical sheet, under "À
 * peser" (CPT-26.7, `AL-fiche`, M1, M4 and M5 of `SCREENS_AL`), each with "Détail", which opens its
 * sheet over the technical sheet, closed by "Fermer". "Saisir" opens the sheet "Modifier" of an
 * article over the recipe, a detail it was pressed in giving way to it and coming back once it
 * closes; a base opens on its tab Étiquette; the weight after baking opens the yield's form in
 * Édition (AL, choices 13 and 21). Once an
 * article is saved, the column and the detail are read again. Every word, figure and tone is the
 * core's.
 */
export function RecipeFacts({
  shown,
  onChanged,
}: {
  readonly shown: SheetShown;
  /** Reads the sheet again, once the facts of one of its articles are saved. */
  readonly onChanged: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { sheet } = shown;
  const allergensOpener = useRef<HTMLButtonElement | null>(null);
  const valuesOpener = useRef<HTMLButtonElement | null>(null);
  const { open, show, close } = useDetail(sheet.id);
  const { typeIn, articleSheet } = useTypeIn<Detail>({
    recipeId: sheet.id,
    onSaved: onChanged,
    leave: close,
    comeBack: show,
  });

  const actions = (
    <SheetActions>
      <Button variant={ButtonVariant.Primary} onClick={close}>
        {t("recipes.sheet.facts.close")}
      </Button>
    </SheetActions>
  );
  const recipeBadge = badgeOfTheRecipe(shown);
  return (
    <>
      <AllergensPart
        allergens={sheet.allergens}
        opener={allergensOpener}
        onDetail={() => show(Detail.Allergens)}
        onTypeIn={typeIn}
      />
      <ValuesPart
        values={sheet.values}
        opener={valuesOpener}
        onDetail={() => show(Detail.Values)}
        onTypeIn={typeIn}
      />
      <Sheet
        opener={allergensOpener}
        title={t("recipes.sheet.facts.allergensTitle")}
        {...(open?.detail === Detail.Allergens ? { text: open.shown.text } : {})}
        badge={{ colour: BadgeColour.Lavender, icon: ShieldCheckIcon }}
        width={SheetWidth.Wide}
        open={open?.detail === Detail.Allergens}
        onOpenChange={(isOpen) => (isOpen ? undefined : close())}
      >
        {open?.detail === Detail.Allergens ? (
          <AllergensDetail detail={open.shown} shown={shown} onTypeIn={typeIn} />
        ) : null}
        {actions}
      </Sheet>
      <Sheet
        opener={valuesOpener}
        title={t("recipes.sheet.facts.valuesTitle")}
        {...(open?.detail === Detail.Values ? { text: open.shown.text } : {})}
        badge={recipeBadge}
        width={SheetWidth.Wide}
        open={open?.detail === Detail.Values}
        onOpenChange={(isOpen) => (isOpen ? undefined : close())}
      >
        {open?.detail === Detail.Values && open.shown.state === "drawn" ? (
          <ValuesDetail detail={open.shown} shown={shown} onTypeIn={typeIn} />
        ) : null}
        {actions}
      </Sheet>
      {articleSheet}
    </>
  );
}

/** The recipe's own badge, in the hue of its category, as its toolbar draws it. */
function badgeOfTheRecipe({ sheet, categories }: SheetShown): RowBadge {
  const category: Category | undefined =
    sheet.categoryId === null ? undefined : categories.get(sheet.categoryId);
  return {
    colour: category === undefined ? BadgeColour.Grey : CATEGORY_COLOUR[category.colour],
    icon: iconOfKey(sheet.icon, ChefHatIcon),
  };
}
