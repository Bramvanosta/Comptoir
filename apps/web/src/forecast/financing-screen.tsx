import {
  Button,
  ButtonType,
  ButtonVariant,
  Content,
  Field,
  Inspector,
  Lines,
  List,
  ListRow,
  Menu,
  Panel,
  PlusIcon,
  RowTone,
  Section,
  SectionHeader,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  Split,
  TriggerLook,
} from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  FinancingRow,
  LoanWritten,
  ScenarioTab,
  ShownFinancing,
  ShownLoan,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import "../creation/creation.css";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { useReadAfterARemoval } from "../removal/pending-removal.tsx";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { ChargeMenu } from "./charge-menu.tsx";
import { useChargeWrite } from "./charge-writes.ts";
import { AidInspector, LoanInspector, OwnContributionInspector } from "./financing-inspectors.tsx";
import { ForecastEntry, useForecastInTheSidebar } from "./forecast-entries.tsx";
import { ForecastToolbar } from "./forecast-toolbar.tsx";
import { badgeOfAFinancing } from "./investment-badge.ts";
import { SaleLine } from "./sale-fields.tsx";
import { scenarioToRead, useScenarioChosen } from "./scenario-chosen.tsx";
import { useWritten } from "./written.ts";
import "./forecast.css";

/** What Financement reads: the scenarios, then the financing of one. */
type FinancingRead = {
  readonly scenarios: readonly ScenarioTab[];
  readonly scenario: string | null;
  readonly financing: ShownFinancing;
};

/** The scenarios, then the financing of the one chosen, or of the base. */
async function readTheFinancing(chosen: string | null): Promise<FinancingRead> {
  const { scenarios } = await desktopApi.listScenarios();
  const scenario = scenarioToRead(chosen, scenarios);
  const financing = await desktopApi.readFinancing(scenario);
  return { scenarios, scenario, financing };
}

/** What "Ajouter un prêt ou une aide" adds. */
const Added = { Loan: "loan", Aid: "aid" } as const;
type Added = (typeof Added)[keyof typeof Added];

/** The row of the own contribution, named apart from the loans and the aids, which have an identifier. */
const OWN_CONTRIBUTION = "apport";

/** The key of a row: its identifier, or the own contribution's. */
function keyOf(row: FinancingRow): string {
  return row.id ?? OWN_CONTRIBUTION;
}

/**
 * The form of "Ajouter un prêt" or "Ajouter une aide", mounted as the sheet opens: its name; sent
 * once as typed, then filled in from the inspector (gap G-27.13-3). A loan starts at 0 € and 0 %
 * over 60 months without deferral, an aid at 0 € in the first month, both to estimate.
 */
function AdditionForm({
  added,
  firstMonth,
  onLoan,
  onAid,
  onCancel,
}: {
  readonly added: Added;
  readonly firstMonth: string;
  readonly onLoan: (written: LoanWritten) => void;
  readonly onAid: (financing: ShownFinancing, name: string) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [name, setName] = useState("");
  const { isSending, refusal, write } = useChargeWrite<
    { readonly loan: LoanWritten } | { readonly aid: ShownFinancing }
  >((written) => {
    if ("loan" in written) {
      onLoan(written.loan);
    } else {
      onAid(written.aid, name);
    }
  });

  function submit(event: SubmitEvent<HTMLFormElement>): void {
    event.preventDefault();
    if (added === Added.Loan) {
      void write(async () => ({
        loan: await desktopApi.addLoan({
          name,
          amount: "0",
          yearlyRate: "0",
          months: 60,
          deferral: 0,
          source: "to_estimate",
          note: null,
        }),
      }));
      return;
    }
    void write(async () => ({
      aid: await desktopApi.addAid({
        name,
        amount: "0",
        month: firstMonth,
        source: "to_estimate",
        note: null,
      }),
    }));
  }

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <Field
          label={t("forecast.charges.menu.name")}
          value={name}
          maxLength={LONGEST_NAME}
          onValueChange={setName}
          required
          {...(refusal === undefined ? {} : { error: refusal.said })}
        />
      </SheetPart>
      <SheetActions>
        <Button onClick={onCancel}>{t("forecast.sales.creation.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("forecast.sales.creation.adding") : undefined}
        >
          {t("forecast.sales.creation.add")}
        </Button>
      </SheetActions>
    </form>
  );
}

/**
 * "Ajouter un prêt ou une aide", the last row of the list, as Prune A's `ListAddRow` draws it: a
 * menu of "Un prêt" and "Une aide".
 */
function AddRow({ onAdd }: { readonly onAdd: (added: Added) => void }): ReactElement {
  const { t } = useTranslation();
  return (
    <li className="ui-row forecast-add-menu" data-add="">
      <Menu
        trigger={{
          look: TriggerLook.Text,
          label: t("forecast.financing.add"),
          icon: PlusIcon,
        }}
        isAlignedOnTheStart
        items={[
          { value: Added.Loan, label: t("forecast.financing.addLoan") },
          { value: Added.Aid, label: t("forecast.financing.addAid") },
        ]}
        onChoose={(value) => onAdd(value === Added.Aid ? Added.Aid : Added.Loan)}
      />
    </li>
  );
}

/**
 * Financement, the sixth entry of Prévisionnel (CPT-27.13, `Previsionnel-financement`): the
 * toolbar and the needs at the start; "Ce qui le paie", the own contribution, the loans and the
 * aids, the first selected, with "Ajouter un prêt ou une aide"; "Au départ", what is left on the
 * account and the aids in their months; the inspector of the row selected. Every figure, tone and
 * sentence is the core's, of the scenario chosen; a write is the base's.
 */
export function ForecastFinancingScreen(): ReactElement {
  const { t } = useTranslation();
  const { scenario: chosen } = useScenarioChosen();
  useForecastInTheSidebar(ForecastEntry.Financing);
  const asked = useAskedListing(() => readTheFinancing(chosen), { atOnce: chosen ?? "" });
  const written = useWritten(asked.listed?.financing);
  const financing = written.shown;
  const [selectedKey, setSelectedKey] = useState<string | undefined>(undefined);
  const [adding, setAdding] = useState<Added | undefined>(undefined);
  // Why a deletion did not go through, said over the list.
  const [said, setSaid] = useState<string | undefined>(undefined);
  const rows = financing?.whatPays.rows ?? [];
  const selected = rows.find((row) => keyOf(row) === selectedKey) ?? rows[0];
  const scenario = asked.listed?.scenario ?? null;
  const loanId = selected?.of === "loan" ? (selected.id ?? undefined) : undefined;
  const loan = useAskedListing(
    () =>
      loanId === undefined ? Promise.resolve(undefined) : desktopApi.readLoan(loanId, scenario),
    { atOnce: `${loanId ?? ""} ${scenario ?? ""}`, skip: loanId === undefined },
  );
  const inspected = useWritten<ShownLoan>(loan.listed);
  const shownLoan = inspected.shown?.id === loanId ? inspected.shown : undefined;
  const aid =
    selected?.of === "aid" ? financing?.aids.find(({ id }) => id === selected.id) : undefined;

  // A loan or an aid brought back from its banner, or its deletion closed, reads them again.
  useReadAfterARemoval(asked.readAgain);

  // A row selected that the screen no longer has leaves the first one selected.
  useEffect(() => {
    if (
      financing !== undefined &&
      selectedKey !== undefined &&
      !financing.whatPays.rows.some((row) => keyOf(row) === selectedKey)
    ) {
      setSelectedKey(undefined);
    }
  }, [financing, selectedKey]);

  /** What a write answered: the financing of the base, read again in a scenario. */
  function onFinancing(answered: ShownFinancing): void {
    if (scenario !== null) {
      asked.readAgain();
      return;
    }
    written.keep(answered);
  }

  /** What a write of a loan answered: the financing and the loan, read again in a scenario. */
  function onLoan(answered: LoanWritten): void {
    if (scenario !== null) {
      asked.readAgain();
      loan.readAgain();
      return;
    }
    written.keep(answered.financing);
    inspected.keep(answered.loan);
  }

  /** A loan or an aid deleted: what is left, the first row selected. */
  function onDeleted(left: ShownFinancing | undefined): void {
    setSelectedKey(undefined);
    if (left === undefined || scenario !== null) {
      asked.readAgain();
      return;
    }
    written.keep(left);
  }

  const read = asked.listed;
  const toolbar = (
    <ForecastToolbar
      title={t("forecast.entries.financing")}
      {...(financing === undefined ? {} : { subtitle: financing.toolbarSubtitle })}
      {...(read === undefined ? {} : { scenarios: read.scenarios })}
    />
  );
  if (read === undefined || financing === undefined) {
    return (
      <>
        {toolbar}
        <Content>
          {asked.hasFailed ? (
            <ListingFailure
              message={t("forecast.financing.loadFailed")}
              onRetry={asked.readAgain}
            />
          ) : null}
        </Content>
      </>
    );
  }
  const { whatPays, start } = financing;
  const badge =
    selected === undefined ? undefined : badgeOfAFinancing(selected.of, selected.interestFree);
  const menuOf = (id: string, name: string, isAnAid: boolean): ReactElement => (
    <ChargeMenu<LoanWritten | ShownFinancing, ShownFinancing>
      named={{
        id,
        name,
        rename: (renamed) =>
          isAnAid
            ? desktopApi.changeAid(id, { name: renamed })
            : desktopApi.changeLoan(id, { name: renamed }),
        remove: () => (isAnAid ? desktopApi.deleteAid(id) : desktopApi.deleteLoan(id)),
        undo: { kind: "forecast_financing", id },
        deletedSaid: t(
          isAnAid ? "forecast.financing.aidDeleted" : "forecast.financing.loanDeleted",
          {
            name,
          },
        ),
      }}
      onRenamed={(renamed) => {
        if ("loan" in renamed) {
          onLoan(renamed);
        } else {
          onFinancing(renamed);
        }
      }}
      onDeleted={onDeleted}
      onSaid={setSaid}
    />
  );
  return (
    <>
      {toolbar}
      <Split>
        <Content>
          {said === undefined ? null : (
            <p className="forecast-sale-refusal" role="alert">
              {said}
            </p>
          )}
          <Section>
            <SectionHeader title={whatPays.title} meta={whatPays.subtitle} />
            <List label={whatPays.title}>
              {whatPays.rows.map((row) => (
                <ListRow
                  key={keyOf(row)}
                  badge={badgeOfAFinancing(row.of, row.interestFree)}
                  title={row.title}
                  subtitle={row.subtitle}
                  isSelected={selected !== undefined && keyOf(row) === keyOf(selected)}
                  onSelect={() => setSelectedKey(keyOf(row))}
                >
                  <span className="forecast-sale-turnover">{row.value}</span>
                </ListRow>
              ))}
              <AddRow onAdd={setAdding} />
            </List>
          </Section>
          <Section>
            <SectionHeader title={start.title} />
            <Panel>
              <Lines>
                {start.lines.map((line) => (
                  <SaleLine key={line.label} line={line} />
                ))}
                <SaleLine
                  line={start.left}
                  isTotal
                  {...(start.leftBelowZero ? { valueTone: RowTone.Bad } : {})}
                />
                {start.aids.map((line) => (
                  <SaleLine key={line.label} line={line} />
                ))}
              </Lines>
            </Panel>
          </Section>
          <Sheet
            title={t(
              adding === Added.Aid
                ? "forecast.financing.addAidTitle"
                : "forecast.financing.addLoanTitle",
            )}
            text={t(
              adding === Added.Aid
                ? "forecast.financing.addAidText"
                : "forecast.financing.addLoanText",
            )}
            width={SheetWidth.Confirmation}
            open={adding !== undefined}
            onOpenChange={(open) => {
              if (!open) {
                setAdding(undefined);
              }
            }}
          >
            {adding === undefined ? null : (
              <AdditionForm
                added={adding}
                firstMonth={financing.monthChoices[0]?.month ?? ""}
                onLoan={(answered) => {
                  setAdding(undefined);
                  setSelectedKey(answered.loan.id);
                  onLoan(answered);
                }}
                onAid={(answered, name) => {
                  setAdding(undefined);
                  const before = financing.aids.map(({ id }) => id);
                  const added =
                    answered.aids.find(({ id }) => !before.includes(id)) ??
                    answered.aids.find((one) => one.name === name.trim());
                  if (added !== undefined) {
                    setSelectedKey(added.id);
                  }
                  onFinancing(answered);
                }}
                onCancel={() => setAdding(undefined)}
              />
            )}
          </Sheet>
        </Content>
        <Inspector label={selected?.title ?? t("forecast.financing.inspector")}>
          {selected?.of === "own_contribution" && badge !== undefined ? (
            <OwnContributionInspector
              row={selected}
              amount={financing.ownContribution}
              badge={badge}
              onAnswered={onFinancing}
            />
          ) : null}
          {shownLoan !== undefined && badge !== undefined ? (
            <LoanInspector
              key={shownLoan.id}
              loan={shownLoan}
              badge={badge}
              menu={menuOf(shownLoan.id, shownLoan.name, false)}
              onAnswered={onLoan}
            />
          ) : null}
          {aid !== undefined && badge !== undefined ? (
            <AidInspector
              key={aid.id}
              aid={aid}
              months={financing.monthChoices}
              badge={badge}
              menu={menuOf(aid.id, aid.name, true)}
              onAnswered={onFinancing}
            />
          ) : null}
        </Inspector>
      </Split>
    </>
  );
}
