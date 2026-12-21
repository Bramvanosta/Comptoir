import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonSize,
  ButtonVariant,
  Field,
  hueOfIcon,
  iconOfKey,
  PackageIcon,
  Select,
  Tag,
  TagTone,
} from "@comptoir/ui";
import { type ReactElement, type ReactNode, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  ProposedArticle,
  ProposedCreation,
  ProposedOfferShown,
  VariantOfALinkGiven,
} from "../api/bindings.ts";
import { InterpretedMark } from "../photo/draft-step.tsx";
import { LONGEST_NAME } from "../typed-lengths.ts";

/** The value of the menu of the variant that names the new variant the reading proposes. */
const NEW_VARIANT = "new";

/** What "Relier" of the card gives the core: the variant of the line, none without variants. */
export type LinkOfTheCard = VariantOfALinkGiven | null;

/**
 * A line of the card: what it is on the left, its value, and on the right what Relier does of it
 * ("existe" outlined, "nouvelle" on green), as the mockup of CPT-20 draws it.
 */
function CardRow({
  name,
  status,
  children,
}: {
  readonly name: ReactNode;
  readonly status?: ReactNode;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <div className="invoice-card-row">
      <span className="invoice-card-key">{name}</span>
      <div className="invoice-card-value">{children}</div>
      {status ?? <span />}
    </div>
  );
}

/** What Relier keeps, outlined, or creates, on green. */
function Chip({ isNew }: { readonly isNew: boolean }): ReactElement {
  const { t } = useTranslation();
  return isNew ? (
    <Tag tone={TagTone.Good}>{t("purchasing.invoice.isNew")}</Tag>
  ) : (
    <Tag tone={TagTone.Outline}>{t("purchasing.invoice.variantExists")}</Tag>
  );
}

/** The offer the line gives: its supplier, its pack and its price, each on its line. */
function OfferRow({ offer }: { readonly offer: ProposedOfferShown }): ReactElement {
  const { t } = useTranslation();
  return (
    <CardRow name={t("purchasing.invoice.offer")} status={<Chip isNew />}>
      <span className="invoice-card-first">
        {offer.supplier ?? t("purchasing.invoice.supplierToChoose")}
      </span>
      {offer.pack === null ? null : <span className="invoice-card-more">{offer.pack}</span>}
      {offer.price === null ? null : <span className="invoice-card-more">{offer.price}</span>}
    </CardRow>
  );
}

/** The details of the offer read from the line, each a tag, the mark of the reading on the key. */
function DetailsRow({ details }: { readonly details: readonly string[] }): ReactElement | null {
  const { t } = useTranslation();
  if (details.length === 0) {
    return null;
  }
  return (
    <CardRow
      name={
        <>
          <span>{t("purchasing.invoice.details")}</span>
          <InterpretedMark />
        </>
      }
    >
      <span className="invoice-card-tags">
        {details.map((detail) => (
          <span key={detail} className="invoice-card-tag">
            {detail}
          </span>
        ))}
      </span>
    </CardRow>
  );
}

/** The head of the card: the badge of the article, its name and what is said under it. */
function CardHead({
  icon,
  name,
  subtitle,
}: {
  readonly icon: string | null;
  readonly name: string;
  readonly subtitle: string;
}): ReactElement {
  return (
    <div className="invoice-card-head">
      <Badge
        colour={icon === null ? BadgeColour.Slate : hueOfIcon(icon, BadgeColour.Slate)}
        icon={icon === null ? PackageIcon : iconOfKey(icon, PackageIcon)}
        size={BadgeSize.Line}
      />
      <div>
        <b>{name}</b>
        <small>{subtitle}</small>
      </div>
    </div>
  );
}

/** A choice of the card drawn as an option: its radio, its title and what it says. */
function Option({
  name,
  value,
  chosen,
  onChoose,
  title,
  badge,
  children,
  more,
}: {
  readonly name: string;
  readonly value: string;
  readonly chosen: string | null;
  readonly onChoose: (value: string) => void;
  readonly title: string;
  readonly badge?: ReactNode;
  readonly children: ReactNode;
  readonly more?: ReactNode;
}): ReactElement {
  const isChosen = chosen === value;
  return (
    <div className="invoice-option" data-chosen={isChosen ? "" : undefined}>
      <label className="invoice-option-choice">
        <input
          type="radio"
          name={name}
          value={value}
          checked={isChosen}
          onChange={() => onChoose(value)}
        />
        <span className="invoice-radio" aria-hidden="true" />
        {badge}
        <span className="invoice-option-body">
          <b>{title}</b>
          {children}
        </span>
      </label>
      {more === undefined ? null : <div className="invoice-option-more">{more}</div>}
    </div>
  );
}

/** The variant of an article that has some, or gains one: a menu of its variants and the new one. */
function VariantRow({
  article,
  chosen,
  onChoose,
}: {
  readonly article: ProposedArticle;
  readonly chosen: string;
  readonly onChoose: (value: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const proposed = article.variant;
  const newName = proposed.kind === "new" ? proposed.name : null;
  const options = [
    ...article.variants.map((variant) => ({ value: variant.variantId, label: variant.name })),
    ...(newName === null
      ? []
      : [{ value: NEW_VARIANT, label: t("purchasing.invoice.newVariant", { name: newName }) }]),
  ];
  return (
    <div className="invoice-card-variant">
      <div className="invoice-card-variant-head">
        <span className="invoice-card-key">{t("purchasing.invoice.variant")}</span>
        {chosen === "" ? null : <Chip isNew={chosen === NEW_VARIANT} />}
      </div>
      <div className="invoice-card-variant-menu">
        <Select
          label={t("purchasing.invoice.variant")}
          isLabelHidden
          options={options}
          value={chosen}
          placeholder={t("purchasing.invoice.chooseVariant")}
          onValueChange={onChoose}
        />
        <InterpretedMark />
      </div>
    </div>
  );
}

/** The variant the reading proposes, as the menu first shows it: the one found, else the new one. */
function variantChosenFirst(article: ProposedArticle): string {
  const proposed = article.variant;
  if (proposed.kind === "existing") {
    return proposed.variantId;
  }
  if (proposed.kind === "new" && proposed.name !== null) {
    return NEW_VARIANT;
  }
  return "";
}

/**
 * The article of the station the reading is sure of, on top of "Relier à un article" (CPT-20 of
 * the acceptance of 0.3.0-rc.2): its variant, chosen in a menu of its variants and the new one the
 * line names; or, for an article without variants the line gives one, its first variants, the
 * one of its offers read from their details, and the choice to keep it without variants; then the
 * offer the line gives and its details, and "Relier".
 */
export function ProposedArticleCard({
  article,
  isSending,
  onLink,
}: {
  readonly article: ProposedArticle;
  readonly isSending: boolean;
  readonly onLink: (variant: LinkOfTheCard) => void;
}): ReactElement {
  const { t } = useTranslation();
  const group = useId();
  const [chosen, setChosen] = useState(() => variantChosenFirst(article));
  const [firstVariants, setFirstVariants] = useState<string | null>("create");
  const first = article.variant.kind === "first_variants" ? article.variant : null;
  const [ofItsOffers, setOfItsOffers] = useState(first?.ofItsOffers ?? "");
  const hasAVariantRow =
    article.variants.length > 0 ||
    (article.variant.kind === "new" && article.variant.name !== null);
  const isCreatingVariants = first !== null && firstVariants === "create";
  const variantOfTheLink = (): LinkOfTheCard => {
    if (first !== null) {
      return isCreatingVariants
        ? { kind: "first_variants", ofItsOffers, ofTheLine: first.ofTheLine }
        : null;
    }
    if (chosen === NEW_VARIANT && article.variant.kind === "new" && article.variant.name !== null) {
      return { kind: "new", name: article.variant.name };
    }
    return chosen === "" ? null : { kind: "existing", variantId: chosen };
  };
  const isWaiting = hasAVariantRow && chosen === "";
  return (
    <>
      <div className="invoice-card">
        <CardHead icon={article.icon} name={article.name} subtitle={article.subtitle} />
        {hasAVariantRow && first === null ? (
          <VariantRow article={article} chosen={chosen} onChoose={setChosen} />
        ) : null}
        {first === null ? null : (
          <div className="invoice-card-choices">
            <p className="invoice-interpreted">
              <InterpretedMark />
              <span>{first.lineSaid}</span>
            </p>
            <Option
              name={group}
              value="create"
              chosen={firstVariants}
              onChoose={setFirstVariants}
              title={t("purchasing.invoice.createVariants")}
              more={
                <>
                  <div className="invoice-option-field">
                    <Field
                      label={t("purchasing.invoice.variantOfItsOffers")}
                      isLabelHidden
                      value={ofItsOffers}
                      maxLength={LONGEST_NAME}
                      onValueChange={setOfItsOffers}
                    />
                    {ofItsOffers === first.ofItsOffers ? <InterpretedMark /> : null}
                  </div>
                  <span className="invoice-option-said">{first.readSaid}</span>
                </>
              }
            >
              <span className="invoice-option-said">{first.offersSaid}</span>
            </Option>
            <Option
              name={group}
              value="keep"
              chosen={firstVariants}
              onChoose={setFirstVariants}
              title={t("purchasing.invoice.keepWithoutVariant")}
            >
              <span className="invoice-option-said">{first.keptSaid}</span>
            </Option>
          </div>
        )}
        <OfferRow offer={article.offer} />
        <DetailsRow details={article.details} />
        <div className="invoice-card-actions">
          <Button
            size={ButtonSize.Small}
            variant={ButtonVariant.Primary}
            disabled={isSending || isWaiting || (isCreatingVariants && ofItsOffers.trim() === "")}
            {...(isCreatingVariants
              ? {}
              : { "aria-label": t("purchasing.invoice.linkNamed", { article: article.name }) })}
            onClick={() => onLink(variantOfTheLink())}
          >
            {isCreatingVariants
              ? t("purchasing.invoice.createVariantsAndLink")
              : t("purchasing.invoice.link")}
          </Button>
        </div>
      </div>
      {article.said === "" ? null : <p className="invoice-hint">{article.said}</p>}
    </>
  );
}

/**
 * The article another line creates, on top of "Relier à un article": the variant this line gives
 * it, new, its offer and its details, and "Relier", which marks the line to create it too.
 */
export function ProposedCreationCard({
  creation,
  isSending,
  onLink,
}: {
  readonly creation: ProposedCreation;
  readonly isSending: boolean;
  readonly onLink: () => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <>
      <div className="invoice-card">
        <CardHead icon={null} name={creation.name} subtitle={creation.subtitle} />
        {creation.variant === null ? null : (
          <div className="invoice-card-variant">
            <div className="invoice-card-variant-head">
              <span className="invoice-card-key">{t("purchasing.invoice.variant")}</span>
              <Chip isNew />
            </div>
            <div className="invoice-card-variant-menu">
              <Select
                label={t("purchasing.invoice.variant")}
                isLabelHidden
                options={[
                  {
                    value: NEW_VARIANT,
                    label: t("purchasing.invoice.newVariant", { name: creation.variant }),
                  },
                ]}
                value={NEW_VARIANT}
              />
              <InterpretedMark />
            </div>
          </div>
        )}
        <OfferRow offer={creation.offer} />
        <DetailsRow details={creation.details} />
        <div className="invoice-card-actions">
          <Button
            size={ButtonSize.Small}
            variant={ButtonVariant.Primary}
            disabled={isSending}
            aria-label={t("purchasing.invoice.linkNamed", { article: creation.name })}
            onClick={onLink}
          >
            {t("purchasing.invoice.link")}
          </Button>
        </div>
      </div>
      <p className="invoice-hint">{creation.said}</p>
    </>
  );
}

/**
 * The reading hesitates between an article of the station and a new one: two options, neither
 * chosen; "Relier" waits for the choice, links to the article or creates the new one from the form
 * below.
 */
export function HesitationChoice({
  article,
  isSending,
  onLink,
  onCreate,
}: {
  readonly article: ProposedArticle;
  readonly isSending: boolean;
  readonly onLink: () => void;
  readonly onCreate: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const group = useId();
  const [chosen, setChosen] = useState<string | null>(null);
  const badge = (
    <Badge
      colour={hueOfIcon(article.icon, BadgeColour.Slate)}
      icon={iconOfKey(article.icon, PackageIcon)}
      size={BadgeSize.Line}
    />
  );
  return (
    <div className="invoice-hesitation">
      <p className="invoice-interpreted">
        <InterpretedMark />
        <span>{t("purchasing.invoice.hesitates")}</span>
      </p>
      <div className="invoice-card-choices">
        <Option
          name={group}
          value="existing"
          chosen={chosen}
          onChoose={setChosen}
          title={article.name}
          badge={badge}
        >
          <span className="invoice-option-said">{article.optionSaid}</span>
        </Option>
        <Option
          name={group}
          value="new"
          chosen={chosen}
          onChoose={setChosen}
          title={t("purchasing.invoice.aNewArticle")}
          badge={badge}
        >
          <span className="invoice-option-said">{article.newSaid}</span>
        </Option>
      </div>
      <div className="article-inspector-actions">
        <Button
          variant={ButtonVariant.Primary}
          disabled={isSending || chosen === null}
          onClick={chosen === "new" ? onCreate : onLink}
        >
          {t("purchasing.invoice.link")}
        </Button>
      </div>
      {chosen === null ? <p className="invoice-hint">{t("purchasing.invoice.linkWaits")}</p> : null}
    </div>
  );
}
