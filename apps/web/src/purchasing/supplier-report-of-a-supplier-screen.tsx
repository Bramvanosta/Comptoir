import {
  Button,
  ButtonVariant,
  ColumnAlign,
  EmptyState,
  FigureCell,
  NameCell,
  OfferCell,
  Panel,
  PencilIcon,
  PriceChart,
  PriceCell,
  Section,
  SectionHeader,
  Table,
  TextCell,
} from "@comptoir/ui";
import type { ReactElement, ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate, useParams, useSearchParams } from "react-router";
import type {
  OfferBoughtShown,
  PriceCurve,
  ShownPurchasesOfSupplier,
  UnchangedPrices,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { Path, ReportParameter } from "../routes/paths.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { pointName } from "./price-curve.tsx";
import { chartOf, Period } from "./price-curve.ts";
import { PurchasingSubEntry, usePurchasingInTheSidebar } from "./purchasing-in-the-sidebar.ts";
import { badgeOf, RATE_TONE_OF, SUPPLIER_BADGE, textOf } from "./supplier-report-cells.tsx";
import "./supplier-report.css";

/** The width of a curve, a third of the content of the window less its gaps (mockup: 280). */
const CURVE_WIDTH = 280;
/** Its height (mockup: 132). */
const CURVE_HEIGHT = 132;

/** The change of an offer since the day: its figure in the core's tone, or `inchangé` muted. */
const changeOf = (offer: OfferBoughtShown): ReactNode =>
  offer.change.tone === "muted" ? (
    textOf(offer.change)
  ) : (
    <FigureCell figure={offer.change.shown} tone={RATE_TONE_OF[offer.change.tone]} />
  );

/** "Ce qui s'achète ici": each offer of the supplier, its article, its pack and its price. */
function Bought({ purchases }: { readonly purchases: ShownPurchasesOfSupplier }): ReactElement {
  const { t } = useTranslation();
  const end = ColumnAlign.End;
  const title = t("purchasing.report.supplier.bought.title");
  return (
    <Section>
      <SectionHeader title={title} meta={purchases.offersShown} />
      <Table
        label={title}
        columns={[
          { label: t("purchasing.report.supplier.bought.article") },
          { label: t("purchasing.report.supplier.bought.offer") },
          { label: t("purchasing.report.supplier.bought.price"), align: end },
          {
            label: t("purchasing.report.supplier.bought.since", { day: purchases.sinceShown }),
            align: end,
          },
          { label: t("purchasing.report.supplier.bought.recipes"), align: end },
        ]}
        rows={purchases.offers.map((offer) => ({
          id: offer.offerId,
          cells: [
            <NameCell
              key="name"
              badge={badgeOf(offer.icon)}
              title={offer.name}
              subtitle={offer.subtitle}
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
            changeOf(offer),
            <TextCell key="recipes" text={offer.recipesShown} />,
          ],
        }))}
      />
    </Section>
  );
}

/**
 * The curve of the prices of one offer since the day, in its panel under the name of its article:
 * the curve of the inspector of an article, as Bram decided it on 2026-12-05, which labels only
 * the current price, the lowest and the highest, the axis four days at most. The text alternative
 * lists every price, from the earliest.
 */
function Curve({ curve }: { readonly curve: PriceCurve }): ReactElement | null {
  const { t } = useTranslation();
  const chart = chartOf(curve.prices, Period.All, CURVE_WIDTH);
  if (chart === undefined) {
    return null;
  }
  const [first, ...others] = chart.points.map((point) => ({
    day: point.day,
    value: point.value,
    text: point.price.shown,
    isCarried: point.isCarried,
  }));
  if (first === undefined) {
    return null;
  }
  return (
    <Panel>
      <figure className="supplier-report-curve">
        <p className="ui-label" aria-hidden="true">
          {curve.name}
        </p>
        <PriceChart
          label={curve.label}
          lowestWord={t("purchasing.article.prices.lowest")}
          highestWord={t("purchasing.article.prices.highest")}
          points={[first, ...others]}
          current={chart.current}
          days={chart.days}
          today={chart.today}
          ticks={chart.ticks}
          width={CURVE_WIDTH}
          height={CURVE_HEIGHT}
        />
        <figcaption className="visually-hidden">
          <ul>
            {curve.prices.prices.map((price) => (
              <li key={price.id}>{pointName(t, price)}</li>
            ))}
          </ul>
        </figcaption>
      </figure>
    </Panel>
  );
}

/** What "Évolution des prix" says when no price moved: the badges of the articles bought here. */
function Unchanged({
  unchanged,
  offers,
}: {
  readonly unchanged: UnchangedPrices;
  readonly offers: readonly OfferBoughtShown[];
}): ReactElement {
  // A badge for each article, in its own icon: an article bought in several offers shows one.
  const articles = offers.filter(
    (offer, place) => offers.findIndex(({ articleId }) => articleId === offer.articleId) === place,
  );
  return (
    <EmptyState
      marks={articles.map((offer) => ({ id: offer.articleId, ...badgeOf(offer.icon) }))}
      title={unchanged.title}
      text={unchanged.text}
    />
  );
}

/** "Évolution des prix": a curve for each offer whose price changed since the day, or why none. */
function Evolution({ purchases }: { readonly purchases: ShownPurchasesOfSupplier }): ReactElement {
  const { t } = useTranslation();
  return (
    <Section>
      <SectionHeader
        title={t("purchasing.report.supplier.evolution.title")}
        meta={t("purchasing.report.supplier.evolution.meta", { day: purchases.sinceShown })}
      />
      {purchases.unchanged === null ? (
        <div className="supplier-report-curves">
          {purchases.curves.map((curve) => (
            <Curve key={curve.offerId} curve={curve} />
          ))}
        </div>
      ) : (
        <Unchanged unchanged={purchases.unchanged} offers={purchases.offers} />
      )}
    </Section>
  );
}

/**
 * The page of one supplier in the report (`Rapport-un-fournisseur`, `Rapport-prix-inchanges`,
 * CPT-15.12), which its row in the report opens, "Rapport" staying current, read since the day the
 * report was read: back and forward before the supplier's badge, its name and its subtitle, and
 * "Modifier", which opens it in Fournisseurs; what is bought here and how its prices moved. Every
 * figure, day, curve and sentence is the core's, read in one call, `read_purchases_of_supplier`,
 * and again once the database changed. The frame puts it in a `Content`.
 */
export function SupplierReportOfASupplierScreen(): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { id = "" } = useParams();
  const [parameters] = useSearchParams();
  const since = parameters.get(ReportParameter.Since);
  const asked = useAskedListing(() => desktopApi.readPurchasesOfSupplier(id, since), {
    atOnce: `${id} ${since ?? ""}`,
  });
  const purchases = asked.listed;
  usePurchasingInTheSidebar(PurchasingSubEntry.Report, {
    isAsked: purchases !== undefined || asked.hasFailed,
    counted: "",
  });
  const failure = asked.hasFailed ? (
    <ListingFailure
      message={t("purchasing.report.supplier.loadFailed")}
      onRetry={asked.readAgain}
    />
  ) : null;
  // Until the core answers, or when it does not, the page has no supplier to be titled with: its
  // toolbar shows no title, and its heading is read to assistive technology alone.
  if (purchases === undefined) {
    return (
      <>
        <ScreenToolbar
          title={
            <span className="visually-hidden">{t("purchasing.report.supplier.untitled")}</span>
          }
          isReachedFromAList
        />
        {failure}
      </>
    );
  }
  return (
    <>
      <ScreenToolbar
        title={purchases.name}
        subtitle={purchases.subtitle}
        badge={SUPPLIER_BADGE}
        isReachedFromAList
      >
        <Button
          variant={ButtonVariant.Secondary}
          onClick={() => void navigate(generatePath(Path.Supplier, { id: purchases.supplierId }))}
        >
          <PencilIcon aria-hidden />
          {t("purchasing.report.supplier.change")}
        </Button>
      </ScreenToolbar>
      {failure}
      <Bought purchases={purchases} />
      <Evolution purchases={purchases} />
    </>
  );
}
