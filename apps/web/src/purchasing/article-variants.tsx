import {
  Button,
  ButtonSize,
  ButtonVariant,
  EllipsisIcon,
  Menu,
  type MenuItem,
  MenuItemTone,
  PlusIcon,
  Popover,
  Rate,
  RateTone,
} from "@comptoir/ui";
import {
  type ReactElement,
  type ReactNode,
  type Ref,
  type RefObject,
  useCallback,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { ConversionsForm } from "./article-conversions.tsx";
import type { Article, Offer, Variant } from "./article-page.ts";
import { VariantForm, weightOfANewVariant, weightTyped } from "./variant-forms.tsx";

/** The entries of the menu "…" of a variant. */
const Action = {
  Rename: "rename",
  Choose: "choose",
  Weights: "weights",
  AddOffer: "add-offer",
  Delete: "delete",
} as const;

/** What a popover of a variant holds: its new name, or its weights. */
const Opened = { Name: "name", Weights: "weights" } as const;
type Opened = (typeof Opened)[keyof typeof Opened];

export type VariantHeadProps = {
  readonly article: Article;
  readonly variant: Variant;
  /** The head, which takes the focus back once a popover of it closes. */
  readonly ref?: Ref<HTMLDivElement>;
  /** Makes the variant the one for the article. */
  readonly onChoose: () => void;
  /** Opens the form of a new offer of the variant. */
  readonly onAddOffer: () => void;
  /** Hides the variant behind the banner that brings it back. */
  readonly onDelete: () => void;
  /** The variant was renamed or weighed: the article as the core answered it, and what to say. */
  readonly onChanged: (article: Article, said: string) => void;
};

/**
 * The head of a variant in the inspector of its article (mockup Variante-article): its name, how
 * many offers it has as the core writes it, "Pour l'article" on the variant whose preferred offer
 * is the article's, and its menu "…": "Renommer la variante…" and "Poids d'un litre ou d'une
 * pièce…", which open their form in a popover beside the head, "Retenir pour l'article", greyed on
 * the variant for the article and on one without offer, "Ajouter une offre" for a variant that has
 * offers already, and "Supprimer la variante", behind the banner that brings it back.
 */
export function VariantHead({
  article,
  variant,
  ref,
  onChoose,
  onAddOffer,
  onDelete,
  onChanged,
}: VariantHeadProps): ReactElement {
  const { t } = useTranslation();
  const head = useRef<HTMLDivElement | null>(null);
  // The head is held by a callback that never changes, so that React never detaches it while a
  // popover is placed against it; the ref of the owner is the latest one given.
  const owners = useRef(ref);
  useLayoutEffect(() => {
    owners.current = ref;
  });
  const holdTheHead = useCallback((element: HTMLDivElement | null) => {
    head.current = element;
    const owner = owners.current;
    if (typeof owner === "function") {
      owner(element);
    } else if (owner !== undefined && owner !== null) {
      owner.current = element;
    }
  }, []);
  const [opened, setOpened] = useState<Opened | undefined>(undefined);
  const items: readonly MenuItem[] = [
    { value: Action.Rename, label: t("purchasing.article.variants.rename") },
    {
      value: Action.Choose,
      label: t("purchasing.article.variants.chooseForTheArticle"),
      isDisabled: variant.isForTheArticle || variant.offerCount === 0,
    },
    { value: Action.Weights, label: t("purchasing.article.variants.weights") },
    ...(variant.offerCount === 0
      ? []
      : [{ value: Action.AddOffer, label: t("purchasing.article.variants.addOffer") }]),
    {
      value: Action.Delete,
      label: t("purchasing.article.variants.delete"),
      tone: MenuItemTone.Danger,
    },
  ];
  const close = (): void => setOpened(undefined);
  const popover = (
    which: Opened,
    label: string,
    content: (closed: (article: Article | undefined, said: string) => void) => ReactNode,
  ) => (
    <Popover
      anchor={head}
      label={label}
      open={opened === which}
      onOpenChange={(isOpen) => setOpened(isOpen ? which : undefined)}
    >
      {content((changed, said) => {
        close();
        if (changed !== undefined) {
          onChanged(changed, said);
        }
      })}
    </Popover>
  );
  return (
    <div className="article-variant-head" tabIndex={-1} ref={holdTheHead}>
      <h3 className="article-variant-name">{variant.name}</h3>
      <span className="article-variant-said">{variant.offersShown}</span>
      {variant.isForTheArticle ? (
        <Rate tone={RateTone.Good}>{t("purchasing.article.variants.forTheArticle")}</Rate>
      ) : null}
      <Menu
        trigger={{
          label: t("purchasing.article.variants.actions", { name: variant.name }),
          icon: EllipsisIcon,
          isLabelHidden: true,
          variant: ButtonVariant.Plain,
          size: ButtonSize.Small,
        }}
        items={items}
        onChoose={(value) => {
          if (value === Action.Rename) {
            setOpened(Opened.Name);
          } else if (value === Action.Weights) {
            setOpened(Opened.Weights);
          } else if (value === Action.Choose) {
            onChoose();
          } else if (value === Action.AddOffer) {
            onAddOffer();
          } else {
            onDelete();
          }
        }}
      />
      {popover(
        Opened.Name,
        t("purchasing.article.variants.renaming.title", { name: variant.name }),
        (closed) => (
          <VariantForm
            article={article}
            title={t("purchasing.article.variants.renaming.title", { name: variant.name })}
            name={{ label: t("purchasing.article.variants.renaming.name"), value: variant.name }}
            submit={{ label: t("purchasing.article.save"), busy: t("purchasing.article.saving") }}
            send={(typed) =>
              sent(() => answerOrError(desktopApi.changeVariant(variant.id, { name: typed.name })))
            }
            onDone={(changed, typed) =>
              closed(changed, t("purchasing.article.variants.renamed", { name: typed.name }))
            }
            onCancel={close}
          />
        ),
      )}
      {popover(
        Opened.Weights,
        t("purchasing.article.variants.weighing.title", { name: variant.name }),
        (closed) => (
          <>
            <p className="article-popover-title" aria-hidden="true">
              {t("purchasing.article.variants.weighing.title", { name: variant.name })}
            </p>
            <ConversionsForm
              article={article}
              held={variant}
              placeholder={t("purchasing.article.variants.likeTheArticle")}
              send={(change) =>
                sent(() => answerOrError(desktopApi.changeVariant(variant.id, change)))
              }
              onChanged={(changed) =>
                closed(
                  changed === article ? undefined : changed,
                  t("purchasing.article.variants.weightsSaved", { name: variant.name }),
                )
              }
              onCancel={close}
            />
          </>
        ),
      )}
    </div>
  );
}

/** The kind of variant a popover of the end of the offers creates. */
export const NewVariant = {
  /** The first two variants of an article that has none, its offers going into the first. */
  First: "first",
  /** One more variant of an article that has variants. */
  Another: "another",
} as const;
export type NewVariant = (typeof NewVariant)[keyof typeof NewVariant];

/** What the form of a new variant takes: the article, its offers, and the kind of variant. */
type VariantAdditionProps = {
  readonly article: Article;
  /** The offers of the article, which go into the first of its first variants. */
  readonly offers: readonly Offer[];
  readonly kind: NewVariant;
  /** The article as the core answered it, and what to say. */
  readonly onAdded: (article: Article, said: string) => void;
};

/**
 * "Ajouter une variante", at the end of the variants of an article that has some, and the form it
 * opens in a popover beside it.
 */
export function VariantAddition(props: VariantAdditionProps): ReactElement {
  const { t } = useTranslation();
  const button = useRef<HTMLButtonElement | null>(null);
  const [isOpen, setIsOpen] = useState(false);
  return (
    <>
      <Button size={ButtonSize.Small} ref={button} onClick={() => setIsOpen(true)}>
        <PlusIcon />
        {t("purchasing.article.variants.add")}
      </Button>
      <VariantAdditionPopover {...props} anchor={button} isOpen={isOpen} onOpenChange={setIsOpen} />
    </>
  );
}

/**
 * The form of a new variant in a popover beside what opened it, "Ajouter une variante" or the
 * menu + of the offers (mockup Variante-premiere, CPT-7 of the acceptance of 0.3.0-rc.1): for an
 * article without variants, the variant its current offers go into, named by the supplier of the
 * offer when it is one, the other one and the weight it holds of its own, sent together, each
 * name with an example; for an article that has variants, the new one and its weight.
 */
export function VariantAdditionPopover({
  article,
  offers,
  kind,
  anchor,
  isOpen,
  onOpenChange,
  onAdded,
}: VariantAdditionProps & {
  /** What the popover is placed against, which takes the focus back once it closes. */
  readonly anchor: RefObject<HTMLElement | null>;
  readonly isOpen: boolean;
  readonly onOpenChange: (isOpen: boolean) => void;
}): ReactElement {
  const { t } = useTranslation();
  const isFirst = kind === NewVariant.First;
  const title = isFirst
    ? t("purchasing.article.variants.first.title", { name: article.name })
    : t("purchasing.article.variants.addition.title", { name: article.name });
  // The supplier of the offer that goes into the first variant, when it is one.
  const supplierOfTheOffer = offers[0]?.supplier.name ?? "";
  const weight = weightOfANewVariant(article);
  return (
    <Popover anchor={anchor} label={title} open={isOpen} onOpenChange={onOpenChange}>
      <VariantForm
        article={article}
        title={title}
        {...(isFirst
          ? {
              text: t("purchasing.article.variants.first.text", {
                count: offers.length,
                supplier: supplierOfTheOffer,
                name: article.name,
              }),
              firstName: {
                label:
                  offers.length === 1
                    ? t("purchasing.article.variants.first.ofTheOffer", {
                        supplier: supplierOfTheOffer,
                      })
                    : t("purchasing.article.variants.first.ofTheOffers"),
                placeholder: t("purchasing.article.variants.first.firstPlaceholder"),
              },
            }
          : {})}
        name={
          isFirst
            ? {
                label: t("purchasing.article.variants.first.name"),
                placeholder: t("purchasing.article.variants.first.namePlaceholder"),
              }
            : { label: t("purchasing.article.variants.addition.name") }
        }
        hasWeight
        submit={
          isFirst
            ? {
                label: t("purchasing.article.variants.first.create"),
                busy: t("purchasing.article.variants.first.creating"),
              }
            : {
                label: t("purchasing.article.variants.addition.add"),
                busy: t("purchasing.article.variants.addition.adding"),
              }
        }
        send={(typed) => {
          const typedWeight = weightTyped(typed);
          const weighed =
            typedWeight === undefined || weight === undefined ? {} : { [weight]: typedWeight };
          return sent(() =>
            answerOrError(
              isFirst
                ? desktopApi.createVariants(article.id, {
                    firstName: typed.firstName,
                    name: typed.name,
                    ...weighed,
                  })
                : desktopApi.addVariant(article.id, { name: typed.name, ...weighed }),
            ),
          );
        }}
        onDone={(added, typed) => {
          onOpenChange(false);
          if (added !== undefined) {
            onAdded(
              added,
              isFirst
                ? t("purchasing.article.variants.created", { name: article.name })
                : t("purchasing.article.variants.added", { name: typed.name }),
            );
          }
        }}
        onCancel={() => onOpenChange(false)}
      />
    </Popover>
  );
}
