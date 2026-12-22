import {
  Button,
  ButtonSize,
  Callout,
  CalloutTone,
  ColumnAlign,
  Figure,
  FigureCell,
  FigureSize,
  Line,
  Lines,
  MarginBar,
  MarginBarTone,
  NameCell,
  Panel,
  Rate,
  RateTone,
  RowTone,
  Section,
  SectionHeader,
  Swatch,
  Table,
  Text,
  TextCell,
  TextSize,
  TextTone,
} from "@comptoir/ui";
import type { ReactElement, ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type {
  BreakEvenShown,
  BusiestMonthShown,
  FigureLine,
  FigureLines,
  FigureTone,
  IncompleteCallout,
  MissingShown,
  SalesOfTheYearShown,
  StatementPart,
  WhatIsLeftShown,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { Path } from "../routes/paths.ts";
import { BreakEvenRuler } from "./break-even-ruler.tsx";
import { BADGE_OF_THE_WAY } from "./sale-badge.ts";

/**
 * What opens what each thing missing needs: its article on Articles, its recipe, Réglages on
 * Établissement, or the sales.
 */
export function useWhatGivesTheMissing(): (missing: MissingShown) => void {
  const navigate = useNavigate();
  return (missing) => {
    switch (missing.opens) {
      case "article":
        if (missing.id !== null) {
          void navigate(generatePath(Path.Article, { id: missing.id }));
        }
        return;
      case "recipe":
        if (missing.id !== null) {
          void navigate(generatePath(Path.Recipe, { id: missing.id }));
        }
        return;
      case "settings":
        desktopApi.openSettings("venue").catch(() => undefined);
        return;
      case "sale":
        void navigate(Path.ForecastSales);
        return;
    }
  };
}

/** A tone of the core as a row says it. */
const ROW_TONE: Readonly<Record<FigureTone, RowTone>> = {
  plain: RowTone.Plain,
  good: RowTone.Good,
  warn: RowTone.Warn,
  bad: RowTone.Bad,
  muted: RowTone.Muted,
};

/** A tone of the core as a rate says it, a muted one as it is. */
const RATE_TONE: Readonly<Record<FigureTone, RateTone>> = {
  plain: RateTone.Plain,
  good: RateTone.Good,
  warn: RateTone.Warn,
  bad: RateTone.Bad,
  muted: RateTone.Plain,
};

/**
 * The swatch of what a line of the statement counts, as `Previsionnel-synthese` draws it: the
 * material in the colour of the material of a full cost, the costs of the channels in that of the
 * energy, the charges in that of the workshop, the contributions in that of the labour.
 */
const SWATCH_OF: Readonly<Record<StatementPart, Swatch>> = {
  material: Swatch.Material,
  channel_fees: Swatch.Energy,
  charges: Swatch.Workshop,
  contributions: Swatch.Labour,
};

/** A line of figures as the core writes it: its swatch, its label, its detail, its value. */
function FigureLineShown({ line }: { readonly line: FigureLine }): ReactElement {
  return (
    <Line
      label={line.label}
      {...(line.detail === null ? {} : { detail: line.detail })}
      value={line.value}
      valueTone={ROW_TONE[line.tone]}
      isTotal={line.total}
      {...(line.part === null ? {} : { swatch: SWATCH_OF[line.part] })}
    />
  );
}

/** What gives something missing: its action, named with what it gives (`Donner un prix : …`). */
function MissingAction({
  missing,
  onMissing,
}: {
  readonly missing: MissingShown;
  readonly onMissing: (missing: MissingShown) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Button
      size={ButtonSize.Small}
      aria-label={t("forecast.summary.missingNamed", {
        action: missing.action,
        missing: missing.label,
      })}
      onClick={() => onMissing(missing)}
    >
      {missing.action}
    </Button>
  );
}

/**
 * The callout of a cost missing, first in the content (`Previsionnel-incomplet`): what is left at
 * most, then why, beside what gives each thing missing.
 */
export function IncompleteCalloutShown({
  callout,
  onMissing,
}: {
  readonly callout: IncompleteCallout;
  readonly onMissing: (missing: MissingShown) => void;
}): ReactElement {
  return (
    <Callout tone={CalloutTone.Warn} title={callout.title} isCompact>
      <div className="forecast-callout">
        <p>{callout.text}</p>
        <div className="forecast-callout-actions">
          {callout.missing.map((missing) => (
            <MissingAction
              key={`${missing.label} ${missing.detail}`}
              missing={missing}
              onMissing={onMissing}
            />
          ))}
        </div>
      </div>
    </Callout>
  );
}

/** "La première année": the statement, from the turnover to what is left. */
export function StatementShown({ statement }: { readonly statement: FigureLines }): ReactElement {
  return (
    <Section>
      <SectionHeader
        title={statement.title}
        {...(statement.subtitle === null ? {} : { meta: statement.subtitle })}
      />
      <Panel>
        <Lines>
          {statement.lines.map((line) => (
            <FigureLineShown key={line.label} line={line} />
          ))}
        </Lines>
      </Panel>
    </Section>
  );
}

/** "Seuil de rentabilité": the turnover on its ruler with the break-evens, and what it says. */
export function BreakEvenShownPart({
  breakEven,
}: {
  readonly breakEven: BreakEvenShown;
}): ReactElement {
  return (
    <Section>
      <SectionHeader title={breakEven.title} meta={breakEven.subtitle} />
      <Panel>
        <BreakEvenRuler
          label={[breakEven.value, ...breakEven.marks.map(({ label }) => label)].join(", ")}
          value={breakEven.value}
          tone={breakEven.tone}
          fill={breakEven.fill}
          marks={breakEven.marks}
        />
        <Text tone={TextTone.Muted} size={TextSize.Small}>
          {breakEven.said}
        </Text>
      </Panel>
    </Section>
  );
}

/** "Par vente": each sale, its turnover, its variable costs and its margin rate in its tone. */
export function SalesShown({ sales }: { readonly sales: SalesOfTheYearShown }): ReactElement {
  const { t } = useTranslation();
  const end = ColumnAlign.End;
  return (
    <Section>
      <SectionHeader title={sales.title} />
      <Table
        label={sales.title}
        columns={[
          { label: t("forecast.summary.sales.sale") },
          { label: t("forecast.summary.sales.turnover"), align: end },
          { label: t("forecast.summary.sales.variableCosts"), align: end },
          { label: t("forecast.summary.sales.margin"), align: end },
        ]}
        rows={sales.rows.map((sale) => ({
          id: sale.id,
          cells: [
            <NameCell
              key="name"
              badge={BADGE_OF_THE_WAY[sale.way]}
              title={sale.name}
              subtitle={sale.wayShown}
            />,
            <TextCell key="turnover" text={sale.turnover} />,
            <TextCell key="costs" text={sale.variableCosts} />,
            <FigureCell key="margin" figure={sale.marginRate} tone={RATE_TONE[sale.marginTone]} />,
          ],
        }))}
      />
    </Section>
  );
}

/** Prune A's `InspectorSection`: a hairline above it but for the first, its header, what it holds. */
export function InspectorSection({
  title,
  meta,
  children,
}: {
  readonly title: string;
  readonly meta: string | null;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <section className="forecast-isec">
      <SectionHeader title={title} {...(meta === null ? {} : { meta })} />
      {children}
    </section>
  );
}

/**
 * "Ce qui te reste" in the inspector: what is left a month, its bound with a cost missing; against
 * the pay aimed for, or what is missing with what gives it; the hourly figure and what it says.
 */
export function WhatIsLeftPart({
  left,
  onMissing,
}: {
  readonly left: WhatIsLeftShown;
  readonly onMissing: (missing: MissingShown) => void;
}): ReactElement {
  const said = left.hourly === null ? left.text : `${left.hourly} ${left.text}`;
  return (
    <InspectorSection title={left.title} meta={left.subtitle}>
      <Figure value={left.value} {...(left.bound === null ? {} : { unit: left.bound })} />
      {left.againstTheAim === null ? null : (
        <div className="forecast-aim">
          <Rate tone={RATE_TONE[left.againstTheAim.tone]}>{left.againstTheAim.said}</Rate>
          <Text tone={TextTone.Muted} size={TextSize.Small}>
            {left.againstTheAim.aim}
          </Text>
        </div>
      )}
      {left.missing.length === 0 ? null : (
        <div className="forecast-missing">
          <Lines>
            {left.missing.map((missing) => (
              <Line
                key={`${missing.label} ${missing.detail}`}
                swatch={Swatch.Warn}
                label={missing.label}
                detail={missing.detail}
              >
                <MissingAction missing={missing} onMissing={onMissing} />
              </Line>
            ))}
          </Lines>
        </div>
      )}
      <p className="forecast-isec-text">{said}</p>
    </InspectorSection>
  );
}

/** "Le temps de travail": the busiest month against the person's hours of that month. */
export function BusiestMonthPart({
  busiest,
}: {
  readonly busiest: BusiestMonthShown;
}): ReactElement {
  return (
    <InspectorSection title={busiest.title} meta={busiest.subtitle}>
      <Figure value={busiest.value} unit={busiest.unit} size={FigureSize.Medium} />
      <div className="forecast-hours">
        <MarginBar drawn={busiest.fill} tone={MarginBarTone.Signal} label={busiest.barLabel} />
      </div>
      <Text tone={TextTone.Muted} size={TextSize.Small}>
        {busiest.text}
      </Text>
    </InspectorSection>
  );
}

/** "Sur quoi il repose": the costs, the status, what is measured, what is firm, the days open. */
export function RestsOnPart({ restsOn }: { readonly restsOn: FigureLines }): ReactElement {
  return (
    <InspectorSection title={restsOn.title} meta={restsOn.subtitle}>
      <Lines>
        {restsOn.lines.map((line) => (
          <FigureLineShown key={line.label} line={line} />
        ))}
      </Lines>
    </InspectorSection>
  );
}
