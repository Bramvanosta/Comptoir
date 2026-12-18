import { Button, ButtonType, ButtonVariant, Field, FieldType } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type SubmitEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto, TypedQuantity } from "../api/bindings.ts";
import { refusedArgument } from "../api/desktop-client.ts";
import type { Sent } from "../api/sent.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";
import type { Article } from "./article-page.ts";

/** The fields of the forms of a variant, as the arguments of their commands name them. */
type VariantField = "firstName" | "name" | "weight";

/** What a person typed in a form of a variant. */
export type TypedVariant = {
  readonly firstName: string;
  readonly name: string;
  /** The weight typed, in grams, empty for none: the variant then weighs as its article. */
  readonly weight: string;
};

/**
 * The weight a new variant may hold of its own, as its form asks for it: the weight of a litre
 * unless the article holds none (an article dosed in pieces), then the weight of a piece; none for
 * an article that holds neither.
 */
export function weightOfANewVariant(article: Article): "litreWeight" | "pieceWeight" | undefined {
  if (article.conversions.includes("litreWeight")) {
    return "litreWeight";
  }
  return article.conversions.includes("pieceWeight") ? "pieceWeight" : undefined;
}

/** The weight typed, in grams, as a command takes it; nothing when none was typed. */
export function weightTyped(typed: TypedVariant): TypedQuantity | undefined {
  return typed.weight.trim() === "" ? undefined : { value: typed.weight, unit: "gram" };
}

/** The refusal of the form: beside the field the core refused, or for the whole form. */
type Refusal = Partial<Record<VariantField | "form", string>>;

/** What is said when the core refused what was sent, on a field or for the form. */
function refusalOf(t: TFunction, failed: Exclude<Sent<Article, ErrorDto>, { data: Article }>) {
  if ("isUnreachable" in failed) {
    return { form: t("purchasing.article.unreachable") };
  }
  const { failure } = failed;
  if (failure.kind === "variant_name_already_used") {
    return { name: t("purchasing.article.variants.nameUsed") };
  }
  if (failure.kind === "invalid_input") {
    const field = refusedArgument(failure.data);
    if (field === "firstName" || field === "name") {
      return {
        [field]: t(
          failure.data.reason === "empty"
            ? "purchasing.article.variants.nameMissing"
            : "purchasing.article.variants.nameRefused",
        ),
      };
    }
    if (field === "pieceWeight" || field === "litreWeight") {
      return { weight: t("purchasing.article.weightRefused") };
    }
  }
  return { form: t("purchasing.article.changeFailed") };
}

/** The first field refused, in the order of the form, which takes the focus. */
const FIELDS: readonly VariantField[] = ["firstName", "name", "weight"];

export type VariantFormProps = {
  readonly article: Article;
  /** The title of the popover, `Des variantes pour Farine`. */
  readonly title: string;
  /** A text under the title, if any. */
  readonly text?: string;
  /**
   * The label of the field of the variant the current offers go into, for the first variants
   * alone, and the example of a name it shows while empty.
   */
  readonly firstName?: { readonly label: string; readonly placeholder: string };
  /** The label of the field of the name, the name it first holds, and an example of one. */
  readonly name: { readonly label: string; readonly value?: string; readonly placeholder?: string };
  /** Whether the form asks for the weight a new variant holds of its own. */
  readonly hasWeight?: boolean;
  /** The button that sends the form, and what it says while the core answers. */
  readonly submit: { readonly label: string; readonly busy: string };
  readonly send: (typed: TypedVariant) => Promise<Sent<Article, ErrorDto>>;
  /**
   * The article as the core answered it, nothing when nothing differed and nothing was sent, and
   * what was typed.
   */
  readonly onDone: (article: Article | undefined, typed: TypedVariant) => void;
  readonly onCancel: () => void;
};

/**
 * A form of the variants of an article in its popover, each label on the left of its field, in the
 * style of the form of an offer (mockups Variante-premiere, Variante-article): the variant the
 * current offer goes into, for the first variants, the name of a variant, and the weight of a litre
 * or of a piece a new variant holds when it weighs otherwise than its article, empty for none.
 * What is typed is sent as typed; what the core refuses is said beside its field, which takes the
 * focus.
 */
export function VariantForm({
  article,
  title,
  text,
  firstName,
  name,
  hasWeight = false,
  submit,
  send,
  onDone,
  onCancel,
}: VariantFormProps): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState<TypedVariant>({
    firstName: "",
    name: name.value ?? "",
    weight: "",
  });
  const [refusal, setRefusal] = useState<Refusal>({});
  const [isSending, setIsSending] = useState(false);
  const isUnderWay = useRef(false);
  const inputs = useRef<Partial<Record<VariantField, HTMLElement | null>>>({});
  const weight = hasWeight ? weightOfANewVariant(article) : undefined;

  async function sendTheForm(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (name.value !== undefined && typed.name === name.value) {
      onDone(undefined, typed);
      return;
    }
    if (isUnderWay.current) {
      return;
    }
    isUnderWay.current = true;
    setRefusal({});
    setIsSending(true);
    const sentForm = await send(typed);
    isUnderWay.current = false;
    setIsSending(false);
    if ("data" in sentForm) {
      onDone(sentForm.data, typed);
      return;
    }
    const refused: Refusal = refusalOf(t, sentForm);
    setRefusal(refused);
    const first = FIELDS.find((field) => refused[field] !== undefined);
    if (first !== undefined) {
      inputs.current[first]?.focus();
    }
  }

  const set = (field: VariantField) => (value: string) => setTyped({ ...typed, [field]: value });
  const held = (field: VariantField) => (input: HTMLElement | null) => {
    inputs.current[field] = input;
  };
  const errorOf = (field: VariantField) =>
    refusal[field] === undefined ? {} : { error: refusal[field] };
  return (
    <form
      className="variant-form ui-fields-beside"
      data-first={firstName === undefined ? undefined : ""}
      noValidate
      onSubmit={sendTheForm}
    >
      <p className="variant-form-title" aria-hidden="true">
        {title}
      </p>
      {text === undefined ? null : <p className="variant-form-text">{text}</p>}
      {firstName === undefined ? null : (
        <Field
          label={firstName.label}
          placeholder={firstName.placeholder}
          value={typed.firstName}
          onValueChange={set("firstName")}
          maxLength={LONGEST_NAME}
          required
          ref={held("firstName")}
          {...errorOf("firstName")}
        />
      )}
      <Field
        label={name.label}
        {...(name.placeholder === undefined ? {} : { placeholder: name.placeholder })}
        value={typed.name}
        onValueChange={set("name")}
        maxLength={LONGEST_NAME}
        required
        ref={held("name")}
        {...errorOf("name")}
      />
      {weight === undefined ? null : (
        <div className="variant-form-weight">
          <Field
            label={t(`purchasing.article.${weight}`)}
            type={FieldType.Decimal}
            value={typed.weight}
            onValueChange={set("weight")}
            placeholder={t("purchasing.article.variants.likeTheArticle")}
            after={t("purchasing.article.variants.gram")}
            hint={t("purchasing.article.variants.weightHint")}
            ref={held("weight")}
            {...errorOf("weight")}
          />
        </div>
      )}
      {refusal.form === undefined ? null : (
        <p className="article-page-refusal" role="alert">
          {refusal.form}
        </p>
      )}
      <div className="offer-edit-actions">
        <Button onClick={onCancel}>{t("purchasing.article.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? submit.busy : undefined}
        >
          {submit.label}
        </Button>
      </div>
    </form>
  );
}
