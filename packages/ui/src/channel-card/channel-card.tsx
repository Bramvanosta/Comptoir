import { type ReactElement, type ReactNode, type RefObject, useId } from "react";
import { Badge, type BadgeColour, BadgeSize } from "../badge/badge.tsx";
import { Button, ButtonSize } from "../button/button.tsx";
import { type Icon, PlusIcon } from "../icons.tsx";
import { Line, Lines } from "../list/list.tsx";
import { MarginBar, MarginBarScale, MarginBarTone } from "../marks/marks.tsx";

/** The tone of the margin of a channel: its target reached, missed, a ceiling, or without one. */
export const ChannelTone = {
  Plain: "plain",
  Good: "good",
  Warn: "warn",
  Bad: "bad",
} as const;
export type ChannelTone = (typeof ChannelTone)[keyof typeof ChannelTone];

const BAR_TONE: Readonly<Record<ChannelTone, MarginBarTone>> = {
  plain: MarginBarTone.Plain,
  good: MarginBarTone.Good,
  warn: MarginBarTone.Warn,
  bad: MarginBarTone.Bad,
};

/** A line of the card, as the core writes it: "TVA", "10 %". */
export type ChannelLine = { readonly label: string; readonly value: string };

/** What the card of a channel shows where the product is sold, every figure as the core writes it. */
export type ChannelSold = {
  /** "Prix de vente TTC", and the price: "6,90 €". */
  readonly priceLabel: string;
  readonly price: string;
  /** The lines down to the full cost: the VAT, the price excluding tax, the cost, the packaging. */
  readonly lines: readonly ChannelLine[];
  /** "Coût complet", and the full cost: "3,74 €", "au moins 3,98 €". */
  readonly total: ChannelLine;
  /** "Marge" and the margin, none without a VAT rate. */
  readonly margin: ChannelLine;
  /** "Taux de marque" and the rate, none without a VAT rate. */
  readonly rate: ChannelLine;
  /** Where the rate and the target are drawn on a bar of 100, as the core draws them. */
  readonly rateDrawn?: string;
  readonly targetDrawn?: string;
  /** What the bar says to assistive technology: "Taux de marque 40,3 %, objectif 40 %". */
  readonly barLabel: string;
  readonly tone: ChannelTone;
  /** The one sentence that says what to do: "À l'objectif de 40 % dès 6,87 € TTC.". */
  readonly note?: string;
};

export type ChannelCardProps = {
  readonly colour: BadgeColour;
  readonly icon: Icon;
  readonly name: string;
  /** The target of the channel: "Objectif 40 %". */
  readonly target?: string;
  /** The product sold on the channel; none for a channel it is not sold on, which `empty` says. */
  readonly sold?: ChannelSold;
  /** A channel the product is not sold on: the sentence and the text of its button. */
  readonly empty?: { readonly said: string; readonly action: string };
  /**
   * What opens the change of the sale: the name of a card sold, a button over the whole card,
   * named by `label` ("Changer la vente sur Commande"); the button of an empty card.
   */
  readonly onOpen: () => void;
  readonly label: string;
  /** Given the button that opens, which takes the focus back once what it opened closes. */
  readonly opener?: RefObject<HTMLElement | null>;
};

function MarginOfTheChannel({ sold }: { readonly sold: ChannelSold }): ReactElement {
  return (
    <span className="ui-channel-margin" data-tone={sold.tone}>
      <span className="ui-channel-margin-top">
        <span>
          <small>{sold.margin.label}</small>
          <b>{sold.margin.value}</b>
        </span>
        <span className="ui-channel-rate">
          <small>{sold.rate.label}</small>
          <span className="ui-channel-rate-value">{sold.rate.value}</span>
        </span>
      </span>
      {sold.rateDrawn === undefined ? null : (
        <MarginBar
          drawn={sold.rateDrawn}
          tone={BAR_TONE[sold.tone]}
          label={sold.barLabel}
          scale={MarginBarScale.Sixty}
          {...(sold.targetDrawn === undefined ? {} : { target: sold.targetDrawn })}
        />
      )}
      {sold.note === undefined ? null : <span className="ui-channel-note">{sold.note}</span>}
    </span>
  );
}

/**
 * Prune A's `ChannelCard`: a product on one channel, the channel's badge, its name and its
 * target; the price including tax, the lines down to the full cost, and the margin in the tone of
 * its state with its bar against the target and one sentence that says what to do. A channel the
 * product is not sold on is dashed, with its sentence and its button. The name of a card sold is
 * a button that covers the card. Hovering the card moves its icon.
 */
export function ChannelCard({
  colour,
  icon,
  name,
  target,
  sold,
  empty,
  onOpen,
  label,
  opener,
}: ChannelCardProps): ReactElement {
  const nameId = useId();
  const keep = (element: HTMLElement | null): void => {
    if (opener !== undefined) {
      opener.current = element;
    }
  };
  const head = (title: ReactNode) => (
    <span className="ui-channel-head">
      <Badge colour={colour} icon={icon} size={BadgeSize.Medium} />
      <span className="ui-channel-title">
        {title}
        {target === undefined ? null : <small>{target}</small>}
      </span>
    </span>
  );
  if (sold === undefined) {
    return (
      <li className="ui-channel" data-empty="" data-icon-holder="">
        {head(<b id={nameId}>{name}</b>)}
        <span className="ui-channel-empty">{empty?.said}</span>
        <span className="ui-channel-action">
          <Button size={ButtonSize.Small} onClick={onOpen} aria-describedby={nameId} ref={keep}>
            <PlusIcon />
            {empty?.action}
          </Button>
        </span>
      </li>
    );
  }
  return (
    <li className="ui-channel" data-icon-holder="">
      {head(
        <button
          ref={keep}
          type="button"
          className="ui-channel-open"
          aria-label={label}
          aria-haspopup="dialog"
          onClick={onOpen}
        >
          {name}
        </button>,
      )}
      <span className="ui-channel-price">
        <span>{sold.priceLabel}</span>
        <b>{sold.price}</b>
      </span>
      <Lines>
        {sold.lines.map((line) => (
          <Line key={line.label} label={line.label} value={line.value} isTight />
        ))}
        <Line label={sold.total.label} value={sold.total.value} isTotal isTight />
      </Lines>
      <MarginOfTheChannel sold={sold} />
    </li>
  );
}

export type ChannelGridProps = {
  /** What the grid holds, for assistive technology: "Canaux de la recette". */
  readonly label?: string;
  readonly children: ReactNode;
};

/** Prune A's `ChannelGrid`: `ChannelCard`s two to a row, 16 points apart. */
export function ChannelGrid({ label, children }: ChannelGridProps): ReactElement {
  return (
    <ul className="ui-channels" aria-label={label}>
      {children}
    </ul>
  );
}
