import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonVariant,
  ChevronRightIcon,
  Figure,
  FigureSize,
  HistoryIcon,
  hueOfIcon,
  Inspector,
  iconOfKey,
  Line,
  Lines,
  List,
  ListRow,
  type RequestAnswer,
  RowTone,
  Tag,
  Text,
  TextSize,
  TextTone,
  TruckIcon,
  WheatIcon,
} from "@comptoir/ui";
import { type ReactElement, type RefObject, useEffect, useId, useRef } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type {
  RequestObjectOpened,
  RequestOpens,
  RequestSection,
  ShownRequestToDecide,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { Path } from "../routes/paths.ts";
import { AnsweredFrom, Decision, type Decisions } from "./requests-to-validate.tsx";

/**
 * The page each kind of object a request opens is shown on, its identifier in the path, or the
 * screen of Rentabilité or of Prévisionnel that lists it.
 */
const PATH_OF: Readonly<Record<RequestObjectOpened, string>> = {
  recipe: Path.Recipe,
  article: Path.Article,
  supplier: Path.Supplier,
  channels: Path.Channels,
  appliances: Path.Appliances,
  venue: Path.Venue,
  forecastSales: Path.ForecastSales,
  forecastCharges: Path.ForecastCharges,
  forecastInvestments: Path.ForecastInvestments,
  forecastFinancing: Path.ForecastFinancing,
  forecastScenarios: Path.ForecastScenarios,
};

/**
 * The badge of the object of a request: the icon the core gives, in the hue of the catalogue; the
 * prices of a supplier the badge of a supplier; anything else, an object gone, the badge of the
 * journal.
 */
function badgeOf(request: ShownRequestToDecide) {
  if (request.icon !== null) {
    return {
      colour: hueOfIcon(request.icon, BadgeColour.Grey),
      icon: iconOfKey(request.icon, HistoryIcon),
    };
  }
  return request.asks === "supplierPrices"
    ? { colour: BadgeColour.TypeFournisseur, icon: TruckIcon }
    : { colour: BadgeColour.Grey, icon: HistoryIcon };
}

/**
 * Prune A's `InspectorHeader` of a request: the badge of its object, its title, its subtitle, and
 * its tags under them.
 */
function RequestHeader({ request }: { readonly request: ShownRequestToDecide }): ReactElement {
  const { colour, icon } = badgeOf(request);
  return (
    <header className="request-inspector-head">
      <Badge colour={colour} icon={icon} size={BadgeSize.Large} />
      <div className="request-inspector-names">
        <h2 className="request-inspector-title">{request.title}</h2>
        <p className="request-inspector-subtitle">{request.subtitle}</p>
        {request.tags.length === 0 ? null : (
          <div className="request-inspector-tags">
            {request.tags.map((tag) => (
              <Tag key={tag}>{tag}</Tag>
            ))}
          </div>
        )}
      </div>
    </header>
  );
}

/**
 * A section of the request as the core writes it: its title and its meta, then its lines, those
 * that name what they show with an icon and say no value before (the components of a recipe) as
 * rows of a list, the others as figures one under the other, a size smaller when they are many or
 * have no value (the prices of a supplier, the steps of a recipe); then its figure and the
 * sentence under it.
 */
function SectionOfTheRequest({ section }: { readonly section: RequestSection }): ReactElement {
  const headingId = useId();
  const isARow =
    section.lines.length > 0 &&
    section.lines.every((line) => line.icon !== null && line.before === null);
  return (
    <section className="request-inspector-section" aria-labelledby={headingId}>
      <h3 id={headingId} className="request-inspector-heading">
        {section.title}
        {section.meta === null ? null : <small>{section.meta}</small>}
      </h3>
      {section.lines.length === 0 ? null : isARow ? (
        <List label={section.title}>
          {section.lines.map((line, at) => (
            <ListRow
              // Two lines may name the same article: their place tells them apart.
              // biome-ignore lint/suspicious/noArrayIndexKey: the lines of a section never move.
              key={at}
              badge={{
                colour: hueOfIcon(line.icon ?? "", BadgeColour.Grey),
                icon: iconOfKey(line.icon ?? "", WheatIcon),
                size: BadgeSize.Line,
              }}
              title={line.label}
              {...(line.detail === null ? {} : { subtitle: line.detail })}
              subtitleTone={line.warns ? RowTone.Warn : RowTone.Plain}
              {...(line.value === null ? {} : { value: line.value })}
            />
          ))}
        </List>
      ) : (
        <Lines>
          {section.lines.map((line, at) => (
            <Line
              // biome-ignore lint/suspicious/noArrayIndexKey: the lines of a section never move.
              key={at}
              label={line.label}
              {...(line.detail === null ? {} : { detail: line.detail })}
              {...(line.before === null ? {} : { before: line.before })}
              {...(line.value === null ? {} : { value: line.value })}
              detailTone={line.warns ? RowTone.Warn : RowTone.Plain}
              isTight={line.value === null || section.lines.length > 4}
            />
          ))}
        </Lines>
      )}
      {section.figure === null ? null : (
        <Figure value={section.figure.value} unit={section.figure.unit} size={FigureSize.Medium} />
      )}
      {section.note === null ? null : <p className="request-inspector-note">{section.note}</p>}
    </section>
  );
}

/** One answer of the inspector, a button of its own size, busy while the core decides. */
function AnswerButton({
  answer,
  variant,
  buttonRef,
}: {
  readonly answer: RequestAnswer;
  readonly variant: ButtonVariant;
  readonly buttonRef?: RefObject<HTMLElement | null>;
}): ReactElement {
  return (
    <Button
      {...(buttonRef === undefined ? {} : { ref: buttonRef })}
      variant={variant}
      busy={answer.busy}
      disabled={answer.isDisabled === true}
      onClick={answer.onPress}
    >
      {answer.label}
    </Button>
  );
}

/** The button that opens the object of a request refused, in its page. */
function OpenButton({ opens }: { readonly opens: RequestOpens }): ReactElement {
  const navigate = useNavigate();
  return (
    <Button
      onClick={() =>
        void navigate(generatePath(PATH_OF[opens.kind], opens.id === null ? {} : { id: opens.id }))
      }
    >
      <ChevronRightIcon />
      {opens.label}
    </Button>
  );
}

/**
 * The end of the inspector: the sentence under what the request changes, why it can only be
 * refused, why an answer given here was refused, then its answers while it waits ("Refuser",
 * then the acceptance the core words, or "Refuser" alone when it can only be refused), or what
 * opens its object once refused.
 */
function RequestEnd({
  request,
  decisions,
}: {
  readonly request: ShownRequestToDecide;
  readonly decisions: Decisions;
}): ReactElement | null {
  const { t } = useTranslation();
  const refusal = decisions.refusalOf(request.id, AnsweredFrom.Inspector);
  const isWaiting = request.state === "waiting";
  const refuse = useRef<HTMLElement>(null);
  // An acceptance the core refused takes its button away once the request is read again: the
  // focus it leaves goes to "Refuser", the answer that remains.
  // biome-ignore lint/correctness/useExhaustiveDependencies: the acceptance gone is what runs it again.
  useEffect(() => {
    const focused = document.activeElement;
    if (refusal !== undefined && (focused === null || focused === document.body)) {
      refuse.current?.focus();
    }
  }, [refusal, request.acceptShown]);
  if (request.footnote === null && !isWaiting && request.opens === null) {
    return null;
  }
  return (
    <div className="request-inspector-section">
      {request.footnote === null ? null : (
        <Text tone={TextTone.Muted} size={TextSize.Small}>
          {request.footnote}
        </Text>
      )}
      {/* Why it can only be refused, unless an answer given here was just refused for it. */}
      {request.notAccepted === null ||
      refusal?.startsWith(request.notAccepted.said) === true ? null : (
        <p className="request-inspector-refusal">{request.notAccepted.said}</p>
      )}
      {refusal === undefined ? null : (
        <p className="request-inspector-refusal" role="alert">
          {refusal}
        </p>
      )}
      {isWaiting ? (
        <div className="request-inspector-actions">
          <AnswerButton
            answer={decisions.answerOf(
              request.id,
              Decision.Refuse,
              AnsweredFrom.Inspector,
              t("activity.requests.refuse"),
            )}
            variant={ButtonVariant.Secondary}
            buttonRef={refuse}
          />
          {request.acceptShown === null ? null : (
            <AnswerButton
              answer={decisions.answerOf(
                request.id,
                Decision.Accept,
                AnsweredFrom.Inspector,
                request.acceptShown,
              )}
              variant={request.asks === "deletion" ? ButtonVariant.Danger : ButtonVariant.Primary}
            />
          )}
        </div>
      ) : null}
      {request.opens === null ? null : (
        <div className="request-inspector-actions" data-start="">
          <OpenButton opens={request.opens} />
        </div>
      )}
    </div>
  );
}

/**
 * The inspector of the request selected on Activité (CPT-16.21), as `read_request` answers it,
 * every word and figure the core's: its header, what it would change, section by section, and its
 * answers, which `decisions` sends as the rows send theirs, a refusal of the core said here; once
 * decided, who asked it and who decided it, and, refused, what opens its object. It is read again
 * when another request is selected, once an answer is given (`readAgain` changes), and once the
 * database changed.
 */
export function RequestInspector({
  id,
  readAgain,
  decisions,
}: {
  readonly id: string;
  /** A count that changes once the request may have changed, which reads it again. */
  readonly readAgain: number;
  readonly decisions: Decisions;
}): ReactElement {
  const { t } = useTranslation();
  const read = useAskedListing(() => desktopApi.readRequest(id), {
    atOnce: `${id} ${readAgain}`,
  });
  // The answer of another request, still shown while this one is read, is not this one's.
  const request = read.listed?.id === id ? read.listed : undefined;
  return (
    <Inspector label={t("activity.requests.inspector")} isFocusable>
      {request === undefined ? (
        read.hasFailed ? (
          <ListingFailure message={t("activity.requests.readFailed")} onRetry={read.readAgain} />
        ) : null
      ) : (
        <div className="request-inspector">
          <RequestHeader request={request} />
          {request.sections.map((section, at) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: the sections of a request never move.
            <SectionOfTheRequest key={at} section={section} />
          ))}
          <RequestEnd request={request} decisions={decisions} />
        </div>
      )}
    </Inspector>
  );
}
