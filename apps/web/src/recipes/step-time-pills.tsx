import {
  FlameIcon,
  HandIcon,
  type Icon,
  SnowflakeIcon,
  type StepTime,
  Tag,
  TagTone,
  TriangleAlertIcon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type { ShownCostOfAStep, StepCostOnItsPage } from "../api/bindings.ts";
import type { Step } from "./recipe-steps.ts";
import "./recipe-steps.css";

/** A pill of a time of a step: its icon and what the catalog says of the time the core wrote. */
function Pill({ icon: PillIcon, said }: { readonly icon: Icon; readonly said: string }) {
  return (
    <span className="recipe-step-pill">
      <PillIcon aria-hidden />
      {said}
    </span>
  );
}

/**
 * The pills of the times a step has, each as the core wrote it: `Travail 15 min`, `Four 25 min`,
 * `Repos 2 h`; nothing for a step without a time. The page in editing and the technical sheet
 * show the same.
 */
export function StepTimePills({ step }: { readonly step: Step }): ReactElement {
  const { t } = useTranslation();
  const { workingTime, appliance, restingTime } = step;
  return (
    <>
      {workingTime === null ? null : (
        <Pill icon={HandIcon} said={t("recipes.steps.working", { time: workingTime.shown })} />
      )}
      {appliance === null ? null : (
        <Pill
          icon={FlameIcon}
          said={t("recipes.steps.appliance", { name: appliance.name, time: appliance.time.shown })}
        />
      )}
      {restingTime === null ? null : (
        <Pill icon={SnowflakeIcon} said={t("recipes.steps.resting", { time: restingTime.shown })} />
      )}
    </>
  );
}

/** A cost of a step as its tag shows it, in the warning when the setting it needs is missing. */
function CostTag({ cost }: { readonly cost: ShownCostOfAStep | null }): ReactElement | null {
  if (cost === null) {
    return null;
  }
  return <Tag {...(cost.isMissing ? { tone: TagTone.Warn } : {})}>{cost.shown}</Tag>;
}

/**
 * The times of a step as Prune A's tags of a `StepRow`, each as the core wrote it, and each followed
 * by what it costs as the core writes it (CPT-11.7): `Travail 15 min` then `Main d'oeuvre 5,00 €`,
 * `Four ventilé 25 min` then `Énergie 0,38 €`, `Repos 2 h`; nothing for a step without a time. An
 * appliance that is a name the venue does not have is in the warning, with its triangle. The page
 * in editing shows them; the technical sheet stays without costs.
 */
export function StepTimeTags({
  step,
  cost,
}: {
  readonly step: Step;
  /** What the step costs, once the core answered it. */
  readonly cost?: StepCostOnItsPage | undefined;
}): ReactElement {
  const { t } = useTranslation();
  const { workingTime, appliance, restingTime } = step;
  const isUnknown = cost?.unknownAppliance != null;
  return (
    <>
      {workingTime === null ? null : (
        <Tag icon={HandIcon}>{t("recipes.steps.working", { time: workingTime.shown })}</Tag>
      )}
      <CostTag cost={cost?.labour ?? null} />
      {appliance === null ? null : (
        <Tag
          icon={isUnknown ? TriangleAlertIcon : FlameIcon}
          {...(isUnknown ? { tone: TagTone.Warn } : {})}
        >
          {t("recipes.steps.appliance", { name: appliance.name, time: appliance.time.shown })}
        </Tag>
      )}
      <CostTag cost={cost?.energy ?? null} />
      {restingTime === null ? null : (
        <Tag icon={SnowflakeIcon}>{t("recipes.steps.resting", { time: restingTime.shown })}</Tag>
      )}
    </>
  );
}

/**
 * The times of a step as a `StepRow` of the technical sheet takes them, each as the core wrote it:
 * `Travail 15 min`, `Four 25 min`, `Repos 2 h`; none for a step without a time.
 */
export function timesOfAStep(t: TFunction, step: Step): readonly StepTime[] {
  const { workingTime, appliance, restingTime } = step;
  return [
    ...(workingTime === null
      ? []
      : [{ icon: HandIcon, label: t("recipes.steps.working", { time: workingTime.shown }) }]),
    ...(appliance === null
      ? []
      : [
          {
            icon: FlameIcon,
            label: t("recipes.steps.appliance", {
              name: appliance.name,
              time: appliance.time.shown,
            }),
          },
        ]),
    ...(restingTime === null
      ? []
      : [{ icon: SnowflakeIcon, label: t("recipes.steps.resting", { time: restingTime.shown }) }]),
  ];
}

/** Whether a step has a time, which its pills show. */
export function hasATime({ workingTime, appliance, restingTime }: Step): boolean {
  return workingTime !== null || appliance !== null || restingTime !== null;
}
