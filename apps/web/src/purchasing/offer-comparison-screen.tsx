import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonVariant,
  ChefHatIcon,
  ColumnAlign,
  Content,
  Figure,
  FigureCell,
  Inspector,
  iconOfKey,
  NameCell,
  OfferCell,
  PlusIcon,
  PriceCell,
  Rate,
  Section,
  SectionHeader,
  Split,
  Table,
  TextCell,
  TruckIcon,
} from "@comptoir/ui";
import { type ReactElement, type ReactNode, useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate, useParams, useSearchParams } from "react-router";
import type {
  IfChosen,
  RecipeIfChosen,
  ShownComparedOffer,
  ShownOfferComparison,
  Toned,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { CATEGORY_COLOUR } from "../recipes/category-shown.ts";
import { ArticleParameter, ComparisonParameter, Path } from "../routes/paths.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { PageStatus } from "./article-page.ts";
import { currentOf, Movement } from "./article-prices.tsx";
import { useOfferPrices } from "./offer-prices.ts";
import { PricesDrawn } from "./price-curve.tsx";
import { CHART_HEIGHT, CHART_WIDTH, PRICES_DRAWN, PriceStanding } from "./price-curve.ts";
import { PurchasingSubEntry, usePurchasingInTheSidebar } from "./purchasing-in-the-sidebar.ts";
import { badgeOf, RATE_TONE_OF, SUPPLIER_BADGE, textOf } from "./supplier-report-cells.tsx";
import "./article-page.css";
import "./article-prices.css";
import "./offer-comparison.css";
import "./suppliers.css";

/** A figure of the core in its cell, in its tone, or its text muted when it says nothing is there. */
const figureOf = (toned: Toned): ReactNode =>
  toned.tone === "muted" ? (
    textOf(toned)
  ) : (
    <FigureCell figure={toned.shown} tone={RATE_TONE_OF[toned.tone]} />
  );

/** The difference of an offer with the preferred one: "Retenue" in its pill for the preferred one. */
const differenceOf = (offer: ShownComparedOffer): ReactNode => {
  if (offer.difference === null) {
    return null;
  }
  return offer.isPreferred ? (
    <Rate tone={RATE_TONE_OF[offer.difference.tone]}>{offer.difference.shown}</Rate>
  ) : (
    figureOf(offer.difference)
  );
};

/** The badge of a recipe: its own icon in the hue of its category, grey in none. */
const badgeOfRecipe = (recipe: RecipeIfChosen) => ({
  colour: recipe.category === null ? BadgeColour.Grey : CATEGORY_COLOUR[recipe.category.colour],
  icon: iconOfKey(recipe.icon, ChefHatIcon),
});

/** "Offres": the offers compared, the preferred one first; a row chosen selects its offer. */
function Offers({
  comparison,
  onSelect,
}: {
  readonly comparison: ShownOfferComparison;
  readonly onSelect: (offerId: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const end = ColumnAlign.End;
  const title = t("purchasing.comparison.offers.title");
  const selected = comparison.offers.find(({ isSelected }) => isSelected);
  return (
    <Section>
      <SectionHeader title={title} meta={comparison.offersShown} />
      <Table
        label={title}
        {...(selected === undefined ? {} : { selected: selected.offerId })}
        onSelect={onSelect}
        columns={[
          { label: t("purchasing.comparison.offers.supplier") },
          { label: t("purchasing.comparison.offers.offer") },
          { label: t("purchasing.comparison.offers.price"), align: end },
          { label: t("purchasing.comparison.offers.difference"), align: end },
        ]}
        rows={comparison.offers.map((offer) => ({
          id: offer.offerId,
          cells: [
            <NameCell
              key="supplier"
              badge={SUPPLIER_BADGE}
              title={offer.supplierName}
              subtitle={offer.supplierSaid}
            />,
            <OfferCell key="offer" offer={offer.pack} detail={offer.detail} />,
            offer.price === null ? null : (
              <PriceCell
                key="price"
                price={offer.price}
                {...(offer.per === null ? {} : { per: offer.per })}
                {...(offer.priceSince === null ? {} : { since: offer.priceSince })}
              />
            ),
            differenceOf(offer),
          ],
        }))}
      />
    </Section>
  );
}

/** "Si tu retiens …": the recipes whose cost the offer selected would change, with their rate. */
function RecipesIfChosen({ ifChosen }: { readonly ifChosen: IfChosen }): ReactElement {
  const { t } = useTranslation();
  const end = ColumnAlign.End;
  return (
    <Section>
      <SectionHeader title={ifChosen.title} meta={ifChosen.recipesShown} />
      {ifChosen.recipes.length === 0 ? null : (
        <Table
          label={ifChosen.title}
          columns={[
            { label: t("purchasing.comparison.recipes.recipe") },
            { label: t("purchasing.comparison.recipes.cost"), align: end },
            {
              label: ifChosen.channelName ?? t("purchasing.comparison.recipes.onNoChannel"),
              align: end,
            },
          ]}
          rows={ifChosen.recipes.map((recipe) => ({
            id: recipe.recipeId,
            cells: [
              <NameCell
                key="recipe"
                badge={badgeOfRecipe(recipe)}
                title={recipe.name}
                {...(recipe.category === null ? {} : { subtitle: recipe.category.name })}
              />,
              <TextCell key="cost" text={recipe.costShown} extra={recipe.beforeShown} />,
              figureOf(recipe.rate),
            ],
          }))}
        />
      )}
    </Section>
  );
}

/**
 * "Son prix": the prices of the offer selected, as the inspector of an article shows those of its
 * preferred offer (decided by Bram on 2026-12-05), read only: unchanged since its day, or its
 * change from the price before; a price that waits; from three prices the compact chart.
 */
function ItsPrice({ offerId }: { readonly offerId: string }): ReactElement {
  const { t } = useTranslation();
  const headingId = useId();
  const { read, retry } = useOfferPrices(offerId);
  const current = read.status === PageStatus.Shown ? currentOf(read) : undefined;
  const waiting =
    read.status === PageStatus.Shown
      ? read.prices.find(({ standing }) => standing === PriceStanding.Waiting)
      : undefined;
  return (
    <section className="article-inspector-section" aria-labelledby={headingId}>
      <h3 id={headingId} className="article-inspector-heading">
        {t("purchasing.comparison.price")}
      </h3>
      {read.status === PageStatus.Failed ? (
        <ListingFailure message={t("purchasing.comparison.pricesFailed")} onRetry={retry} />
      ) : null}
      {read.status === PageStatus.Shown ? (
        <>
          {read.prices.length === 0 ? (
            <p className="article-prices-none">{t("purchasing.article.prices.none")}</p>
          ) : current === undefined ? (
            <p className="article-prices-none">{t("purchasing.article.prices.noCurrent")}</p>
          ) : (
            <Movement read={read} current={current} />
          )}
          {waiting === undefined ? null : (
            <p className="article-prices-since">
              {t("purchasing.article.prices.waiting", {
                amount: waiting.amount,
                day: waiting.day,
              })}
            </p>
          )}
          {read.prices.length < PRICES_DRAWN ? null : (
            <PricesDrawn
              prices={read}
              label={t("purchasing.comparison.chart")}
              width={CHART_WIDTH}
              height={CHART_HEIGHT}
              className="offer-comparison-curve"
            />
          )}
        </>
      ) : null}
    </section>
  );
}

/**
 * The inspector of the offer selected: its supplier, its pack and its price per unit; for an offer
 * that is not the preferred one, "En la retenant", what it saves per unit, the sentence of the
 * recipes it changes and "Retenir cette offre"; then "Son prix".
 */
function SelectedOffer({
  comparison,
  selected,
  onChosen,
}: {
  readonly comparison: ShownOfferComparison;
  readonly selected: ShownComparedOffer;
  /** Reads the comparison again once the offer is the preferred one. */
  readonly onChosen: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const headingId = useId();
  const name = useRef<HTMLHeadingElement>(null);
  const [isChoosing, setIsChoosing] = useState(false);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  // What changed, said by the status region of the inspector (WCAG 4.1.3).
  const [said, setSaid] = useState("");
  const { ifChosen } = comparison;

  async function choose(): Promise<void> {
    setIsChoosing(true);
    setRefusal(undefined);
    const chosen = await sent(() =>
      answerOrError(
        desktopApi.choosePreferredOffer(comparison.articleId, { offerId: selected.offerId }),
      ),
    );
    setIsChoosing(false);
    if (!("data" in chosen)) {
      setRefusal(
        t(
          "isUnreachable" in chosen
            ? "purchasing.article.unreachable"
            : "purchasing.article.changeFailed",
        ),
      );
      return;
    }
    onChosen();
    setSaid(t("purchasing.article.chosen", { offer: selected.supplierName }));
    // The button leaves with "En la retenant": the focus goes to the name of the offer.
    name.current?.focus();
  }

  return (
    <div className="article-inspector">
      <div className="supplier-inspector-head">
        <Badge colour={SUPPLIER_BADGE.colour} icon={TruckIcon} size={BadgeSize.Large} />
        <div>
          <h2 className="supplier-inspector-name offer-comparison-name" ref={name} tabIndex={-1}>
            {selected.supplierName}
          </h2>
          <p className="supplier-inspector-note">{comparison.selectedSaid}</p>
        </div>
      </div>
      {ifChosen === null ? null : (
        <section className="article-inspector-section" aria-labelledby={headingId}>
          <h3 id={headingId} className="article-inspector-heading">
            {t("purchasing.comparison.ifChosen")}
          </h3>
          {ifChosen.figure === null ? null : (
            <Figure value={ifChosen.figure.value} unit={ifChosen.figure.unit} />
          )}
          <p className="offer-comparison-said">{ifChosen.said}</p>
          <div className="article-inspector-actions">
            <Button
              variant={ButtonVariant.Primary}
              busy={isChoosing ? t("purchasing.comparison.choosing") : undefined}
              onClick={() => void choose()}
            >
              {t("purchasing.comparison.choose")}
            </Button>
          </div>
          {refusal === undefined ? null : (
            <p className="article-page-refusal" role="alert">
              {refusal}
            </p>
          )}
        </section>
      )}
      <ItsPrice key={selected.offerId} offerId={selected.offerId} />
      <p className="visually-hidden" role="status">
        {said}
      </p>
    </div>
  );
}

/**
 * The offers of one article compared (`Article-comparer-offres`, CPT-15.1), which "Comparer les
 * offres" opens from a row of "Moins cher ailleurs" in the report and from the inspector of an
 * article, "Articles" staying current: back and forward before the article's badge, its name and
 * "Comparer les offres, N offres", and "Ajouter une offre", which opens the article in Articles on
 * the form of a new offer; the offers side by side at their price per unit, a row chosen selecting
 * its offer, which the address keeps; what making the offer selected the preferred one would
 * change, its recipes on the channel the station shows; and its inspector, with "Retenir cette
 * offre", after which the comparison reads again. Every figure, day and sentence is the core's,
 * read in one call, `compare_offers_of_article`, the offer selected the cheapest that is not the
 * preferred one when the address names none.
 */
export function OfferComparisonScreen(): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { id = "" } = useParams();
  const [parameters, setParameters] = useSearchParams();
  const offer = parameters.get(ComparisonParameter.Offer);
  const asked = useAskedListing(
    async () => {
      const answer = await answerOrError(desktopApi.compareOffersOfArticle(id, offer));
      if ("data" in answer) {
        return answer.data;
      }
      // An offer the article no longer has, from an address kept from before: the address forgets
      // it, and the core chooses the offer selected.
      if (offer !== null && answer.error.kind === "unknown_offer") {
        setParameters(
          (before) =>
            new URLSearchParams([...before].filter(([name]) => name !== ComparisonParameter.Offer)),
          { replace: true },
        );
      }
      return undefined;
    },
    { atOnce: `${id} ${offer ?? ""}` },
  );
  const comparison = asked.listed;
  const selectedByTheCore = comparison?.offers.find(({ isSelected }) => isSelected)?.offerId;
  // Opened without an offer, the core chooses one: the address keeps it, so that reading the
  // comparison again, once an offer is retained or the database changes, keeps it selected.
  // biome-ignore lint/correctness/useExhaustiveDependencies: the address is written, not read.
  useEffect(() => {
    if (offer === null && selectedByTheCore !== undefined) {
      setParameters({ [ComparisonParameter.Offer]: selectedByTheCore }, { replace: true });
    }
  }, [offer, selectedByTheCore]);
  usePurchasingInTheSidebar(PurchasingSubEntry.Articles, {
    isAsked: comparison !== undefined || asked.hasFailed,
    counted: "",
  });
  const failure = asked.hasFailed ? (
    <ListingFailure message={t("purchasing.comparison.loadFailed")} onRetry={asked.readAgain} />
  ) : null;
  // Until the core answers, or when it does not, the page has no article to be titled with: its
  // toolbar shows no title, and its heading is read to assistive technology alone.
  if (comparison === undefined) {
    return (
      <Content>
        <ScreenToolbar
          title={<span className="visually-hidden">{t("purchasing.comparison.untitled")}</span>}
          isReachedFromAList
        />
        {failure}
      </Content>
    );
  }
  const selected = comparison.offers.find(({ isSelected }) => isSelected);
  return (
    <Split>
      <ScreenToolbar
        title={comparison.name}
        subtitle={comparison.subtitle}
        badge={badgeOf(comparison.icon)}
        isReachedFromAList
      >
        <Button
          variant={ButtonVariant.Secondary}
          onClick={() => {
            // The new offer goes into the variant of the offers compared, if the article has
            // variants.
            const newOffer = new URLSearchParams({
              [ArticleParameter.NewOffer]: comparison.variantId ?? "",
            });
            void navigate(
              `${generatePath(Path.Article, { id: comparison.articleId })}?${newOffer}`,
            );
          }}
        >
          <PlusIcon aria-hidden />
          {t("purchasing.comparison.addOffer")}
        </Button>
      </ScreenToolbar>
      <Content>
        {failure}
        <Offers
          comparison={comparison}
          onSelect={(offerId) =>
            setParameters({ [ComparisonParameter.Offer]: offerId }, { replace: true })
          }
        />
        {comparison.ifChosen === null ? null : <RecipesIfChosen ifChosen={comparison.ifChosen} />}
      </Content>
      {selected === undefined ? null : (
        <Inspector label={t("purchasing.comparison.inspector")}>
          <SelectedOffer
            key={selected.offerId}
            comparison={comparison}
            selected={selected}
            onChosen={asked.readAgain}
          />
        </Inspector>
      )}
    </Split>
  );
}
