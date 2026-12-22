import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { Button, ButtonVariant } from "./button.tsx";

it("a button gives its element what its properties name and nothing else", () => {
  // What a caller that escapes the types would pass: none of it is a property of a button.
  const unknown: Record<string, string> = {
    className: "example",
    id: "example",
    lang: "fr",
    dangerouslySetInnerHTML: "Exemple",
  };

  const markup = renderToStaticMarkup(
    <Button {...unknown} variant={ButtonVariant.Primary} name="action" aria-label="Enregistrer">
      Enregistrer
    </Button>,
  );

  expect(markup).toBe(
    '<button aria-label="Enregistrer" type="button" tabindex="0" class="ui-button" data-variant="primary" data-size="medium" name="action">Enregistrer</button>',
  );
});

it("a button that says it is disabled is drawn disabled and keeps its focus", () => {
  const markup = renderToStaticMarkup(
    <Button aria-disabled aria-label="Canaux suivants">
      Suivants
    </Button>,
  );

  expect(markup).toBe(
    '<button aria-disabled="true" aria-label="Canaux suivants" type="button" tabindex="0" class="ui-button" data-variant="secondary" data-size="medium" data-disabled="">Suivants</button>',
  );
});

// The properties of a button are a closed list: each of these lines must not compile.
// @ts-expect-error A button takes no style of its own.
<Button style={{ margin: 0 }}>Enregistrer</Button>;
// @ts-expect-error A button takes no class of its own.
<Button className="example">Enregistrer</Button>;
// @ts-expect-error A button is not rendered as another element.
<Button render={<a href="/exemple" />}>Enregistrer</Button>;
