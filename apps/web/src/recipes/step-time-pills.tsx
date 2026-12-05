import { FlameIcon, HandIcon, type Icon, SnowflakeIcon, type StepTime, Tag } from "@comptoir/ui";
import type { TFunction } from "i18next";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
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

/**
 * The times of a step as Prune A's tags of a `StepRow`, each as the core wrote it: `Travail 15 min`,
 * `Four 25 min`, `Repos 2 h`; nothing for a step without a time. The page in editing shows them.
 */
export function StepTimeTags({ step }: { readonly step: Step }): ReactElement {
  const { t } = useTranslation();
  const { workingTime, appliance, restingTime } = step;
  return (
    <>
      {workingTime === null ? null : (
        <Tag icon={HandIcon}>{t("recipes.steps.working", { time: workingTime.shown })}</Tag>
      )}
      {appliance === null ? null : (
        <Tag icon={FlameIcon}>
          {t("recipes.steps.appliance", { name: appliance.name, time: appliance.time.shown })}
        </Tag>
      )}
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
