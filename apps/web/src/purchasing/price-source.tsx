import { ChevronRightIcon, Line, Lines } from "@comptoir/ui";
import { type ReactElement, useId } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link } from "react-router";
import type { ShownPriceSource } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";

/**
 * "D'où vient ce prix" in the inspector of an article (CPT-29.8, `M5-prix-enregistres`), under the
 * prices of its preferred offer, for a current price an invoice recorded wrote or corrected: the
 * invoice as its screen titles it, with its supplier and its day, a line that opens it; then who
 * recorded it and when, as the journal says them, for an invoice recorded at a station. Every word
 * of the source is the core's.
 */
export function PriceSource({ source }: { readonly source: ShownPriceSource }): ReactElement {
  const { t } = useTranslation();
  const headingId = useId();
  const { recordedBy, recordedWhen } = source;
  return (
    <section className="article-inspector-section price-source" aria-labelledby={headingId}>
      <h2 id={headingId} className="article-inspector-heading">
        {t("purchasing.article.source.title")}
      </h2>
      <Lines>
        <div className="price-source-invoice">
          <Line
            label={
              <Link
                className="price-source-link"
                to={generatePath(Path.Invoice, { id: source.invoiceId })}
              >
                {source.title}
              </Link>
            }
            detail={source.detail}
            value={<ChevronRightIcon className="price-source-chevron" aria-hidden />}
          />
        </div>
        {recordedBy === null ? null : (
          <Line
            label={t("purchasing.article.source.recordedBy")}
            value={
              recordedWhen === null
                ? recordedBy
                : t("purchasing.article.source.byAndWhen", { by: recordedBy, when: recordedWhen })
            }
          />
        )}
      </Lines>
    </section>
  );
}
