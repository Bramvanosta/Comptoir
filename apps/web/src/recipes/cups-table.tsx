import {
  type BadgeColour,
  ChefHatIcon,
  ColumnAlign,
  FigureCell,
  iconOfKey,
  NameCell,
  Section,
  SectionHeader,
  Table,
  TextCell,
} from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type { ShownCup } from "../api/bindings.ts";
import { RATE_TONE } from "./recipe-card.tsx";

/**
 * "Ce qu'il y a dans une tasse", under the cards of a category whose recipes all yield one cup
 * (CPT-14.14): each drink in the order of its card, its icon in the hue of its category, what is in
 * it, its material, its working time, its full cost, its price including tax on the channel shown
 * and its margin rate there in the tone of its state, every figure and every line as the core
 * writes them.
 */
export function CupsTable({
  cups,
  colour,
}: {
  readonly cups: readonly ShownCup[];
  /** The hue of the category the drinks are in. */
  readonly colour: BadgeColour;
}): ReactElement {
  const { t } = useTranslation();
  const title = t("recipes.list.cups.title");
  return (
    <Section>
      <SectionHeader title={title} />
      <Table
        label={title}
        columns={[
          { label: t("recipes.list.cups.drink") },
          { label: t("recipes.list.cups.material"), align: ColumnAlign.End },
          { label: t("recipes.list.cups.work"), align: ColumnAlign.End },
          { label: t("recipes.list.cups.fullCost"), align: ColumnAlign.End },
          { label: t("recipes.list.cups.price"), align: ColumnAlign.End },
          { label: t("recipes.list.cups.rate"), align: ColumnAlign.End },
        ]}
        rows={cups.map((cup) => ({
          id: cup.recipeId,
          cells: [
            <NameCell
              key="name"
              badge={{ colour, icon: iconOfKey(cup.icon, ChefHatIcon) }}
              title={cup.name}
              subtitle={cup.inItShown}
            />,
            <TextCell key="material" text={cup.materialShown} />,
            <TextCell key="work" text={cup.workingTimeShown} isMuted />,
            <TextCell key="full-cost" text={cup.fullCostShown} />,
            <TextCell key="price" text={cup.priceShown} />,
            cup.rate === null ? null : (
              <FigureCell key="rate" figure={cup.rate.rateShown} tone={RATE_TONE[cup.rate.state]} />
            ),
          ],
        }))}
      />
    </Section>
  );
}
