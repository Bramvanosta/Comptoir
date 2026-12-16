import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonType,
  ButtonVariant,
  ChefHatIcon,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  hueOfIcon,
  iconOfKey,
  Line,
  Lines,
  PackageIcon,
  Popover,
  type Proposal,
  ProposalField,
  type RowBadge,
  Select,
} from "@comptoir/ui";
import {
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
  type SubmitEvent,
  useEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type {
  CountedParts,
  ProductKind,
  ProductProposal,
  ProductProposals,
  VatRateChoice,
} from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { failureOf, priceRefusalOf } from "./channel-product-cells.tsx";
import { keyOfCountedParts } from "./station-preferences.tsx";

/** The most characters the search takes: the longest search the core reads. */
const LONGEST_SEARCH = 200;

/** What the core answers a search too short to propose anything. */
const NOT_SEARCHED = "notSearched";

/** The badge of a product without an icon this version draws: a recipe's toque, an article's box. */
export const BADGE_OF_A_KIND: Readonly<Record<ProductKind, RowBadge>> = {
  recipe: { colour: BadgeColour.Gold, icon: ChefHatIcon },
  article: { colour: BadgeColour.Blue, icon: PackageIcon },
};

/** The badge of a product: its own icon in the hue the catalogue gives it, or that of its kind. */
export function badgeOfProduct(icon: string, kind: ProductKind): RowBadge {
  const fallback = BADGE_OF_A_KIND[kind];
  return { colour: hueOfIcon(icon, fallback.colour), icon: iconOfKey(icon, fallback.icon) };
}

const keyOf = ({ product }: ProductProposal): string => `${product.kind}-${product.id}`;

/** The proposals of the text typed, the core's search; nothing while it is too short to search. */
function useProductProposals(channelId: string, countedParts: CountedParts, typed: string) {
  const search = typed.trim();
  const skip = search === "";
  const asked = useAskedListing<ProductProposals | typeof NOT_SEARCHED>(
    async () => {
      const answered = await answerOrError(
        desktopApi.listProductsToSell(channelId, search, countedParts),
      );
      if (answered.error === undefined) {
        return answered.data;
      }
      const { error } = answered;
      return error.kind === "invalid_input" && refusedArgument(error.data) === "search"
        ? NOT_SEARCHED
        : undefined;
    },
    { atOnce: `${channelId} ${keyOfCountedParts(countedParts)}`, resting: search, skip },
  );
  const answer = asked.listed === NOT_SEARCHED ? undefined : asked.listed;
  const isOfTheText = !skip && asked.answeredFor === search && !asked.isAsking;
  return {
    proposals: skip || asked.hasFailed ? [] : (answer?.proposals ?? []),
    status: isOfTheText && answer !== undefined ? answer.proposalsShown : "",
    hasFailed: !skip && asked.hasFailed,
    isNone: isOfTheText && asked.listed !== NOT_SEARCHED && answer?.proposals.length === 0,
  };
}

type Refused = { readonly price?: string; readonly vat?: string; readonly form?: string };

/**
 * What sells the product chosen on the channel (`Rentabilite-canal-article`): the product as the
 * search proposed it, highlighted, then "Prix de vente TTC" focused and the pop-up of VAT the core
 * answers, the channel's first; the full cost it would have there and what it is made of; "Annuler"
 * and the button that sells, which sends the price as typed. A refusal is said on its field. At a
 * venue not subject to VAT, the price alone (Q-1103).
 */
function SellingForm({
  channelId,
  channelName,
  subjectToVat,
  proposal,
  onSold,
  onCancel,
}: {
  readonly channelId: string;
  readonly channelName: string;
  readonly subjectToVat: boolean;
  readonly proposal: ProductProposal;
  readonly onSold: () => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [price, setPrice] = useState("");
  const [choices, setChoices] = useState<readonly VatRateChoice[]>([]);
  const [vat, setVat] = useState<string | undefined>(undefined);
  const [refused, setRefused] = useState<Refused>({});
  const [isSending, setIsSending] = useState(false);
  const priceInput = useRef<HTMLElement>(null);
  const { product } = proposal;

  useEffect(() => {
    if (!subjectToVat) {
      return;
    }
    let isCurrent = true;
    void sent(() => answerOrError(desktopApi.listVatRateChoices(channelId, product))).then(
      (answered) => {
        if (isCurrent && "data" in answered) {
          setChoices(answered.data);
          const chosen = answered.data.findIndex((choice) => choice.isChosen);
          setVat(chosen === -1 ? undefined : String(chosen));
        }
      },
    );
    return () => {
      isCurrent = false;
    };
  }, [channelId, product, subjectToVat]);

  async function sell(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isSending) {
      return;
    }
    setIsSending(true);
    const vatRate = vat === undefined ? "" : (choices[Number(vat)]?.vatRate ?? "");
    const done = await sent(() =>
      answerOrError(desktopApi.sellProduct(channelId, { product, price, vatRate, packaging: [] })),
    );
    setIsSending(false);
    if ("data" in done) {
      onSold();
      return;
    }
    if ("failure" in done && done.failure.kind === "invalid_input") {
      const field = refusedArgument(done.failure.data);
      if (field === "price") {
        setRefused({ price: priceRefusalOf(t, done) });
        priceInput.current?.focus();
        return;
      }
      if (field === "vatRate") {
        setRefused({ vat: failureOf(t, done) });
        return;
      }
    }
    setRefused({ form: failureOf(t, done) });
  }

  const badge = badgeOfProduct(proposal.icon, product.kind);
  return (
    <form className="channel-selling" noValidate onSubmit={sell}>
      <p className="channel-selling-title" aria-hidden="true">
        {t("profitability.channels.selling.title", { name: channelName })}
      </p>
      <div className="channel-selling-product">
        <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Line} />
        <span className="ui-row-text">
          <b>{proposal.name}</b>
          <small>{proposal.subtitleShown}</small>
        </span>
      </div>
      <div className="channel-selling-fields">
        <FieldGrid columns={subjectToVat ? FieldGridColumns.Two : FieldGridColumns.One}>
          <span className="channel-selling-price">
            <Field
              label={t(
                subjectToVat
                  ? "profitability.channels.selling.sellingPrice"
                  : "profitability.channels.selling.sellingPriceWithoutVat",
              )}
              type={FieldType.Decimal}
              value={price}
              onValueChange={(typed) => {
                setPrice(typed);
                setRefused({});
              }}
              ref={(input) => {
                priceInput.current = input;
              }}
              {...(refused.price === undefined ? {} : { error: refused.price })}
            />
          </span>
          {subjectToVat ? (
            <Select
              label={t("profitability.channels.selling.vat")}
              options={choices.map((choice, index) => ({
                value: String(index),
                label: choice.labelShown,
              }))}
              {...(vat === undefined ? {} : { value: vat })}
              onValueChange={setVat}
              {...(refused.vat === undefined ? {} : { error: refused.vat })}
            />
          ) : null}
        </FieldGrid>
        <Lines>
          <Line
            label={t("profitability.channels.selling.fullCost")}
            detail={proposal.fullCostDetailShown}
            value={proposal.fullCostShown}
            isTight
          />
        </Lines>
        {refused.form === undefined ? null : (
          <p className="channel-selling-refusal" role="alert">
            {refused.form}
          </p>
        )}
        <div className="channel-selling-actions">
          <Button onClick={onCancel}>{t("profitability.channels.selling.cancel")}</Button>
          <Button
            type={ButtonType.Submit}
            variant={ButtonVariant.Primary}
            busy={isSending ? t("profitability.channels.selling.sending") : undefined}
          >
            {t("profitability.channels.selling.sell", { name: channelName })}
          </Button>
        </div>
      </div>
    </form>
  );
}

/** What the field proposes: each product with its badge, its subtitle and its full cost there. */
function proposalsShown(proposals: readonly ProductProposal[]): readonly Proposal[] {
  return proposals.map((proposal) => ({
    key: keyOf(proposal),
    label: proposal.name,
    detail: proposal.subtitleShown,
    value: proposal.fullCostShown,
    badge: badgeOfProduct(proposal.icon, proposal.product.kind),
  }));
}

/**
 * The search typed in the row under the table, in place of its invitation: the core proposes what
 * the channel may still sell whose name holds the text (CPT-13.11), and a proposal chosen opens the
 * popover that sells it, placed against the row. Escape on the field left empty, or the focus
 * leaving it empty while nothing is chosen, puts the row back at rest.
 */
export function ProductSearch({
  channelId,
  channelName,
  countedParts,
  subjectToVat,
  onSold,
  onLeft,
}: {
  readonly channelId: string;
  readonly channelName: string;
  readonly countedParts: CountedParts;
  readonly subjectToVat: boolean;
  readonly onSold: () => void;
  readonly onLeft: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState("");
  const [chosen, setChosen] = useState<ProductProposal | undefined>(undefined);
  const input = useRef<HTMLInputElement | null>(null);
  // The row the popover is placed against: the one the field is typed in.
  const row: RefObject<HTMLElement | null> = useRef<HTMLElement | null>(null);
  const asked = useProductProposals(channelId, countedParts, typed);

  useEffect(() => {
    input.current?.focus();
  }, []);

  function choose(key: string): void {
    const proposal = asked.proposals.find((one) => keyOf(one) === key);
    if (proposal !== undefined) {
      row.current = input.current?.closest<HTMLElement>(".ui-row-add") ?? null;
      setChosen(proposal);
    }
  }

  function leaveOnEscape(event: KeyboardEvent<HTMLSpanElement>): void {
    if (event.key === "Escape" && !event.defaultPrevented && typed === "") {
      event.preventDefault();
      onLeft();
    }
  }

  function backToTheSearch(): void {
    setChosen(undefined);
    input.current?.focus();
  }

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: the field it holds takes the keys.
    <span
      className="channel-product-search"
      onKeyDown={leaveOnEscape}
      onBlur={(event) => {
        const goneTo = event.relatedTarget;
        const isStillIn = goneTo instanceof Node && event.currentTarget.contains(goneTo);
        if (!isStillIn && typed === "" && chosen === undefined) {
          onLeft();
        }
      }}
    >
      <ProposalField
        ref={(element) => {
          input.current = element;
        }}
        label={t("profitability.channels.sell")}
        listLabel={t("profitability.channels.search.proposals")}
        value={typed}
        onValueChange={setTyped}
        maxLength={LONGEST_SEARCH}
        proposals={proposalsShown(asked.proposals)}
        onChoose={choose}
        status={asked.status}
        isBare
        {...(asked.hasFailed ? { notice: t("profitability.channels.search.failed") } : {})}
        {...(asked.isNone ? { heading: t("profitability.channels.search.none") } : {})}
      />
      <Popover
        anchor={row}
        isUnderTheAnchor
        label={t("profitability.channels.selling.title", { name: channelName })}
        open={chosen !== undefined}
        onOpenChange={(isOpen) => {
          if (!isOpen) {
            backToTheSearch();
          }
        }}
      >
        {chosen === undefined ? null : (
          <SellingForm
            channelId={channelId}
            channelName={channelName}
            subjectToVat={subjectToVat}
            proposal={chosen}
            onSold={() => {
              setChosen(undefined);
              setTyped("");
              onSold();
            }}
            onCancel={backToTheSearch}
          />
        )}
      </Popover>
    </span>
  );
}
