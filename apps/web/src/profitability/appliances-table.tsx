import {
  BadgeColour,
  Button,
  ButtonVariant,
  ColumnAlign,
  EmptyState,
  iconOfKey,
  LeafIcon,
  MarginBar,
  MarginBarTone,
  NameCell,
  Panel,
  PlusIcon,
  Section,
  SectionHeader,
  Table,
  type TableRow,
  TextCell,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type { ApplianceOnItsPage } from "../api/bindings.ts";
import { badgeOfAppliance } from "./appliance-inspector.tsx";

/** The marks of the empty state: an oven, a hob, a mixer. */
const EMPTY_MARKS = ["four", "plaque-cuisson", "batteur"].map((key) => ({
  colour: BadgeColour.Signal,
  icon: iconOfKey(key, LeafIcon),
}));

/** An appliance as its row writes it: its badge and its name, its power, its utilisation drawn
 * and written, and the recipes it serves in, muted for none. */
function rowOf(t: TFunction, shown: ApplianceOnItsPage): TableRow {
  const { appliance } = shown;
  return {
    id: appliance.id,
    cells: [
      <NameCell key="name" badge={badgeOfAppliance(appliance.icon)} title={appliance.name} />,
      <TextCell key="power" text={appliance.power} />,
      <span key="utilisation" className="appliance-utilisation-cell">
        <span className="appliance-bar">
          <MarginBar
            drawn={shown.utilisationDrawn}
            tone={MarginBarTone.Signal}
            label={t("profitability.appliances.utilisationBar", {
              utilisation: appliance.utilisation,
            })}
          />
        </span>
        <span className="appliance-utilisation" aria-hidden="true">
          {appliance.utilisation}
        </span>
      </span>,
      <TextCell key="uses" text={shown.recipesShown} isMuted={shown.usesMeta === null} />,
    ],
  };
}

/**
 * "Appareils" (`Appareils-table`): the table of the appliances, each its badge with its icon and
 * its name, its power, its utilisation with its bar and the recipes it serves in; the appliance
 * selected is the one of the inspector, the arrows moving the selection, and "Ajouter un appareil"
 * under them, drawn as selected while the new appliance is written. Without an appliance, the empty
 * state and its "Ajouter un appareil" (`Appareils-vide`). Every figure and sentence is the core's.
 */
export function AppliancesTable({
  shown,
  selected,
  isAdding,
  onSelect,
  onAdd,
}: {
  /** The appliances shown: those of the core but those hidden behind the banner of a deletion. */
  readonly shown: readonly ApplianceOnItsPage[];
  readonly selected: string | undefined;
  readonly isAdding: boolean;
  readonly onSelect: (id: string) => void;
  readonly onAdd: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const title = t("profitability.appliances.title");
  if (shown.length === 0) {
    return (
      <Section>
        <SectionHeader title={title} />
        <Panel>
          <EmptyState
            marks={EMPTY_MARKS}
            title={t("profitability.appliances.empty")}
            text={t("profitability.appliances.emptyText")}
          >
            <div className="venue-empty-actions">
              <Button variant={ButtonVariant.Primary} onClick={onAdd}>
                <PlusIcon />
                {t("profitability.appliances.addAppliance")}
              </Button>
            </div>
          </EmptyState>
        </Panel>
      </Section>
    );
  }
  return (
    <Section>
      <SectionHeader title={title} meta={t("profitability.appliances.meta")} />
      <Table
        label={title}
        columns={[
          { label: t("profitability.appliances.applianceColumn") },
          { label: t("profitability.appliances.power"), align: ColumnAlign.End },
          { label: t("profitability.appliances.utilisation") },
          { label: t("profitability.appliances.servesIn") },
        ]}
        rows={shown.map((row) => rowOf(t, row))}
        {...(selected === undefined ? {} : { selected })}
        onSelect={onSelect}
        add={{ label: t("profitability.appliances.addAppliance"), onAdd, isActive: isAdding }}
      />
    </Section>
  );
}
