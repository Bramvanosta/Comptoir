import {
  Button,
  ButtonSize,
  ButtonVariant,
  CircleCheckIcon,
  EmptyState,
  List,
  ListRow,
  PlusIcon,
  Rate,
  RateTone,
  RowTone,
  TriangleAlertIcon,
} from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type { ForecastNeed, ForecastNotStarted } from "../api/bindings.ts";
import { BADGE_OF_THE_WAY, WAYS_OF_THE_EMPTY_STATE } from "./sale-badge.ts";

const MARKS = WAYS_OF_THE_EMPTY_STATE.map((way) => ({ id: way, ...BADGE_OF_THE_WAY[way] }));

/** A need of the forecast: its state, "prêt" when given, else the button that gives it. */
function NeedRow({
  need,
  isStarting,
  onAct,
}: {
  readonly need: ForecastNeed;
  readonly isStarting: boolean;
  readonly onAct: (need: ForecastNeed) => void;
}): ReactElement {
  return (
    <ListRow
      icon={need.ready ? CircleCheckIcon : TriangleAlertIcon}
      title={need.title}
      subtitle={need.said}
      {...(need.ready ? {} : { subtitleTone: RowTone.Warn })}
    >
      {need.action === null ? (
        need.readyShown === null ? null : (
          <Rate tone={RateTone.Good}>{need.readyShown}</Rate>
        )
      ) : (
        <Button
          size={ButtonSize.Small}
          {...(isStarting && need.key === "contributions" ? { disabled: true } : {})}
          onClick={() => onAct(need)}
        >
          {need.action}
        </Button>
      )}
    </ListRow>
  );
}

/**
 * Prévisionnel before the forecast is started (`Previsionnel-vide`): the badges of the four ways
 * to sell, what the forecast is, its start with the year of the first month proposed, and each
 * need with its state, "prêt" or the button that gives it, every word the core's. "Depuis un
 * classeur" is the AI's, with milestone IA (gap G-27.10-1). A start that fails is said under it.
 */
export function ForecastEmpty({
  forecast,
  isStarting,
  hasFailed,
  onStart,
  onAct,
}: {
  readonly forecast: ForecastNotStarted;
  readonly isStarting: boolean;
  readonly hasFailed: boolean;
  readonly onStart: () => void;
  readonly onAct: (need: ForecastNeed) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <EmptyState marks={MARKS} title={forecast.title} text={forecast.text}>
      <div className="forecast-empty-actions">
        <Button
          variant={ButtonVariant.Primary}
          {...(isStarting ? { busy: t("forecast.empty.starting") } : {})}
          onClick={onStart}
        >
          <PlusIcon />
          {forecast.startLabel}
        </Button>
        {hasFailed ? (
          <p className="forecast-empty-failure" role="alert">
            {t("forecast.empty.startFailed")}
          </p>
        ) : null}
      </div>
      <div className="forecast-needs">
        <List label={t("forecast.empty.needs")}>
          {forecast.needs.map((need) => (
            <NeedRow key={need.key} need={need} isStarting={isStarting} onAct={onAct} />
          ))}
        </List>
      </div>
    </EmptyState>
  );
}
