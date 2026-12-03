import { Button, ButtonType, ButtonVariant, Field, Panel, Select } from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import "../creation/creation.css";
import { ARTICLE_TYPES, ARTICLE_UNITS, type ArticleType, TYPE_SHOWN } from "./article-types.ts";
import { type ArticleCreation, useArticleCreation } from "./use-article-creation.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";

type Unit = ArticleCreation["unit"];

// What a new article is unless the person chooses otherwise: the most common, an ingredient
// weighed in grams.
const FIRST_CHOICE: Pick<ArticleCreation, "type" | "unit"> = { type: "ingredient", unit: "gram" };

const isType = (value: string): value is ArticleType =>
  ARTICLE_TYPES.some((type) => type === value);
const isUnit = (value: string): value is Unit => ARTICLE_UNITS.some((unit) => unit === value);

/**
 * The form that creates an article by its name, its type and its unit, the focus on its name
 * when it opens. The name is sent as typed: one the core refuses, empty, no name, or another
 * article's, is said on the field, which takes the focus; any other failure is said under the
 * form. Once created, the page of the article opens.
 */
export function ArticleCreationForm({ onCancel }: { readonly onCancel: () => void }): ReactElement {
  const { t } = useTranslation();
  const { refusal, isCreating, create } = useArticleCreation();
  const [name, setName] = useState("");
  const [choice, setChoice] = useState(FIRST_CHOICE);
  const nameInput = useRef<HTMLElement>(null);

  useEffect(() => {
    nameInput.current?.focus();
  }, []);

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const refused = await create({ name, ...choice });
    if (refused.name !== undefined) {
      nameInput.current?.focus();
    }
  }

  return (
    <Panel title={t("purchasing.creation.title")}>
      <form className="creation-form" noValidate onSubmit={submit}>
        <Field
          label={t("purchasing.creation.name")}
          value={name}
          maxLength={LONGEST_NAME}
          onValueChange={setName}
          required
          ref={nameInput}
          {...(refusal.name === undefined ? {} : { error: refusal.name })}
        />
        <Select
          label={t("purchasing.creation.type")}
          options={ARTICLE_TYPES.map((type) => ({ value: type, label: t(TYPE_SHOWN[type].label) }))}
          value={choice.type}
          onValueChange={(type) => isType(type) && setChoice({ ...choice, type })}
          required
        />
        <Select
          label={t("purchasing.creation.unit")}
          options={ARTICLE_UNITS.map((unit) => ({ value: unit, label: t(`unit.${unit}`) }))}
          value={choice.unit}
          onValueChange={(unit) => isUnit(unit) && setChoice({ ...choice, unit })}
          required
        />
        {refusal.form === undefined ? null : (
          <p className="creation-form-refusal" role="alert">
            {refusal.form}
          </p>
        )}
        <div className="creation-form-actions">
          <Button
            type={ButtonType.Submit}
            variant={ButtonVariant.Primary}
            busy={isCreating ? t("purchasing.creation.creating") : undefined}
          >
            {t("purchasing.creation.create")}
          </Button>
          <Button onClick={onCancel}>{t("purchasing.creation.cancel")}</Button>
        </div>
      </form>
    </Panel>
  );
}
