import {
  Button,
  ButtonSize,
  ButtonVariant,
  iconOfKey,
  Line,
  Lines,
  Rate,
  RateTone,
  Tag,
  TagTone,
  Text,
  TextSize,
  TextTone,
  TriangleAlertIcon,
} from "@comptoir/ui";
import { type ReactElement, type ReactNode, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  AllergenTag,
  ArticleAllergensShown,
  ArticleFacts,
  ArticleOnItsPage,
  ArticleValuesShown,
} from "../api/bindings.ts";
import { ArticleAllergensSheet } from "./article-allergens-sheet.tsx";

/** A part of the inspector, Prune A's `.pa-isec`: its heading, its meta muted after it, and what it holds. */
function FactsSection({
  title,
  meta,
  children,
}: {
  readonly title: string;
  readonly meta?: string;
  readonly children: ReactNode;
}): ReactElement {
  const headingId = useId();
  return (
    <section className="article-inspector-section" aria-labelledby={headingId}>
      <h2 id={headingId} className="article-inspector-heading">
        {title}
        {meta === undefined ? null : <small> {meta}</small>}
      </h2>
      {children}
    </section>
  );
}

/** What is not typed yet, in the warn tone: `Pas saisis`. */
function NotTyped({ shown }: { readonly shown: string }): ReactElement {
  return (
    <div className="article-facts-not-typed">
      <Rate tone={RateTone.Warn}>{shown}</Rate>
    </div>
  );
}

/** An allergen in a tag, with its icon: contained, or a trace outlined. */
function AllergenTagShown({
  tag,
  tone,
}: {
  readonly tag: AllergenTag;
  readonly tone: TagTone;
}): ReactElement {
  return (
    <Tag tone={tone} icon={iconOfKey(tag.icon, TriangleAlertIcon)}>
      {tag.shown}
    </Tag>
  );
}

/**
 * "Allergènes": not typed, `Pas saisis` and what that means; or typed, with their count after the
 * heading, a tag for each allergen it contains, its cereals or its nuts in brackets, and an
 * outlined tag for each trace; or, with none, that it contains none.
 */
function AllergensShown({
  allergens,
}: {
  readonly allergens: ArticleAllergensShown;
}): ReactElement {
  const { t } = useTranslation();
  const title = t("purchasing.article.facts.allergens");
  if (allergens.state === "not_typed") {
    return (
      <FactsSection title={title}>
        <NotTyped shown={allergens.shown} />
        <div className="article-facts-note">
          <Text tone={TextTone.Muted} size={TextSize.Small}>
            {allergens.note}
          </Text>
        </div>
      </FactsSection>
    );
  }
  const { countShown, contained, traces, noneShown } = allergens;
  return (
    <FactsSection title={title} meta={countShown}>
      {contained.length + traces.length === 0 ? null : (
        <div className="article-facts-tags">
          {contained.map((tag) => (
            <AllergenTagShown key={tag.key} tag={tag} tone={TagTone.Quiet} />
          ))}
          {traces.map((tag) => (
            <AllergenTagShown key={`traces ${tag.key}`} tag={tag} tone={TagTone.Outline} />
          ))}
        </div>
      )}
      {noneShown === null ? null : (
        <Text tone={TextTone.Muted} size={TextSize.Small}>
          {noneShown}
        </Text>
      )}
    </FactsSection>
  );
}

/** "Valeurs pour 100 g": `Pas saisis`, or the five lines, the saturates and the sugars under theirs. */
function ValuesShown({ values }: { readonly values: ArticleValuesShown }): ReactElement {
  const { t } = useTranslation();
  const title = t("purchasing.article.facts.values");
  return (
    <FactsSection title={title}>
      {values.state === "not_typed" ? (
        <NotTyped shown={values.shown} />
      ) : (
        <Lines>
          {values.lines.map(({ label, value, detail }) => (
            <Line
              key={label}
              label={label}
              value={value}
              {...(detail === null ? {} : { detail })}
            />
          ))}
        </Lines>
      )}
    </FactsSection>
  );
}

/**
 * The allergens and the values per 100 g of an ingredient or a product resold, in its inspector
 * after its head, and where the values come from, "D'après": the source, the supplier and the pack
 * of the offer it names, and the day (CPT-26.3). An article not typed has no "D'après". Every word
 * and figure is the core's. "Modifier" opens the sheet of its facts (CPT-26.4): at the end of
 * "D'après", or as the primary button after the values while they are not typed.
 */
export function ArticleFactsShown({
  article,
  facts,
  onSaved,
}: {
  readonly article: ArticleOnItsPage;
  readonly facts: ArticleFacts;
  /** The article as the core answered it once the sheet saved its facts. */
  readonly onSaved: (article: ArticleOnItsPage) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [isEditing, setIsEditing] = useState(false);
  const opener = useRef<HTMLElement | null>(null);
  const { allergens, values } = facts;
  const isTyped = values.state === "typed";
  const modify = (
    <Button
      ref={opener}
      size={ButtonSize.Small}
      {...(isTyped ? {} : { variant: ButtonVariant.Primary })}
      onClick={() => setIsEditing(true)}
    >
      {t("purchasing.article.facts.modify")}
    </Button>
  );
  return (
    <>
      <AllergensShown allergens={allergens} />
      <ValuesShown values={values} />
      {values.state === "not_typed" ? (
        <div className="article-facts-modify">{modify}</div>
      ) : (
        <FactsSection title={t("purchasing.article.facts.source")}>
          <Lines>
            <Line
              label={values.source.source}
              value={values.source.day}
              {...(values.source.detail === null ? {} : { detail: values.source.detail })}
            />
          </Lines>
          <div className="article-facts-modify" data-end="">
            {modify}
          </div>
        </FactsSection>
      )}
      <ArticleAllergensSheet
        article={article}
        facts={facts}
        isOpen={isEditing}
        onOpenChange={setIsEditing}
        opener={opener}
        onSaved={onSaved}
      />
    </>
  );
}
