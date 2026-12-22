import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { ColumnWidth, Table } from "../table/table.tsx";
import { Rate, RateTone } from "./marks.tsx";

// Examples, on a fictional case.

it("CPT-45: a pill shortened shows its short text to the eye alone, its whole text under the pointer and to assistive technology", () => {
  const markup = renderToStaticMarkup(
    <Rate tone={RateTone.Warn} whole="Poids d'un litre manquant">
      Poids manquant
    </Rate>,
  );

  expect(markup).toBe(
    '<span class="ui-rate" data-tone="warn" title="Poids d&#x27;un litre manquant"><span class="ui-rate-text" aria-hidden="true">Poids manquant</span><span class="ui-rate-whole">Poids d&#x27;un litre manquant</span></span>',
  );
});

it("CPT-45: a pill whose whole text is what it shows says it once, under the pointer too", () => {
  const markup = renderToStaticMarkup(
    <Rate tone={RateTone.Warn} whole="Aucun prix">
      Aucun prix
    </Rate>,
  );

  expect(markup).toBe(
    '<span class="ui-rate" data-tone="warn" title="Aucun prix"><span class="ui-rate-text">Aucun prix</span></span>',
  );
});

it("CPT-45: the cells and the head of a column of a table say how wide it may grow", () => {
  const markup = renderToStaticMarkup(
    <Table
      label="Articles"
      columns={[
        { label: "Article", width: ColumnWidth.Name },
        { label: "Prix", width: ColumnWidth.Bounded },
      ]}
      rows={[{ id: "example", cells: ["Farine exemple", "Poids manquant"] }]}
    />,
  );

  expect(markup).toContain('<th scope="col" data-width="name">Article</th>');
  expect(markup).toContain('<th scope="col" data-width="bounded">Prix</th>');
  expect(markup).toContain('<td data-width="name">Farine exemple</td>');
  expect(markup).toContain('<td data-width="bounded">Poids manquant</td>');
});
