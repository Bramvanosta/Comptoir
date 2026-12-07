import {
  Button,
  ButtonSize,
  ButtonVariant,
  Callout,
  Menu,
  Section,
  SectionHeader,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ApplianceOnItsPage, ShownNameWithoutAnAppliance } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useWrite } from "./appliance-writes.ts";

/**
 * A name the steps hold without an appliance (`Appareils`, `Rentabilite-appareil-relier`): the name
 * quoted, each of its steps said by the core, "Relier à un appareil", the menu of the appliances
 * with their power, and "Créer cet appareil". A link sent reads the screen again; one not done is
 * said under the name. The name asked from the cost of a recipe takes the focus once shown, in
 * view.
 */
function NameWithoutAnAppliance({
  shown,
  appliances,
  isAsked,
  onLinked,
  onCreate,
}: {
  readonly shown: ShownNameWithoutAnAppliance;
  readonly appliances: readonly ApplianceOnItsPage[];
  readonly isAsked: boolean;
  readonly onLinked: () => void;
  readonly onCreate: (name: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { send } = useWrite();
  const [hasFailed, setHasFailed] = useState(false);
  const name = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (isAsked) {
      name.current?.scrollIntoView({ block: "nearest" });
      name.current?.focus();
    }
  }, [isAsked]);

  async function link(applianceId: string): Promise<void> {
    const done = await send(() =>
      desktopApi.linkNameToAppliance({ name: shown.name, applianceId }),
    );
    if (done === undefined) {
      return;
    }
    setHasFailed(!("data" in done));
    if ("data" in done) {
      onLinked();
    }
  }

  return (
    // biome-ignore lint/a11y/useSemanticElements: a fieldset draws its legend apart, which the row of a name does not.
    <div
      className="appliance-name"
      ref={name}
      role="group"
      aria-label={shown.nameShown}
      tabIndex={isAsked ? -1 : undefined}
    >
      <span className="ui-row-text">
        <b>{shown.nameShown}</b>
        {shown.steps.map((step) => (
          <small key={step.stepId}>{step.said}</small>
        ))}
      </span>
      {appliances.length === 0 ? null : (
        <Menu
          trigger={{
            label: t("profitability.appliances.link"),
            size: ButtonSize.Small,
          }}
          isAlignedOnTheStart
          items={appliances.map(({ appliance }) => ({
            value: appliance.id,
            label: appliance.name,
            figure: appliance.power,
          }))}
          onChoose={(id) => void link(id)}
        />
      )}
      <Button
        size={ButtonSize.Small}
        variant={ButtonVariant.Primary}
        onClick={() => onCreate(shown.name)}
      >
        {t("profitability.appliances.create")}
      </Button>
      {hasFailed ? (
        <p className="appliance-refusal" role="alert">
          {t("profitability.appliances.linkFailed", {
            name: shown.nameShown,
            why: t("profitability.appliances.changeFailed"),
          })}
        </p>
      ) : null}
    </div>
  );
}

/**
 * "Nommés dans des étapes, sans appareil" (`Appareils`), absent when there is none: their count as
 * the core writes it, each name in the callout, then what a name without an appliance does.
 */
export function NamesWithoutAnAppliance({
  names,
  countShown,
  appliances,
  nameToLink,
  onLinked,
  onCreate,
}: {
  readonly names: readonly ShownNameWithoutAnAppliance[];
  readonly countShown: string;
  readonly appliances: readonly ApplianceOnItsPage[];
  /** The name the cost of a recipe asked to link, which takes the focus. */
  readonly nameToLink: string | undefined;
  readonly onLinked: () => void;
  readonly onCreate: (name: string) => void;
}): ReactElement | null {
  const { t } = useTranslation();
  if (names.length === 0) {
    return null;
  }
  return (
    <Section>
      <SectionHeader title={t("profitability.appliances.namesWithout")} meta={countShown} />
      <Callout>
        {names.map((shown) => (
          <NameWithoutAnAppliance
            key={shown.name}
            shown={shown}
            appliances={appliances}
            isAsked={shown.name === nameToLink}
            onLinked={onLinked}
            onCreate={onCreate}
          />
        ))}
        <p className="appliance-names-said">{t("profitability.appliances.namesWithoutSaid")}</p>
      </Callout>
    </Section>
  );
}
