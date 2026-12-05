import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { iconOf } from "../icons.tsx";
import { Badge, BadgeColour } from "./badge.tsx";

const TriangleAlertIcon = iconOf("triangle-alert");

it("a badge without a label is hidden from assistive technology, icon included", () => {
  const markup = renderToStaticMarkup(
    <Badge colour={BadgeColour.Incomplete} icon={TriangleAlertIcon} />,
  );

  expect(markup).toMatch(/^<span aria-hidden="true" class="ui-badge"/u);
  expect(markup).not.toMatch(/role=|aria-label=/u);
});

it("a badge with a label is an image of that name, whose icon says nothing more", () => {
  const markup = renderToStaticMarkup(
    <Badge colour={BadgeColour.Incomplete} icon={TriangleAlertIcon} label="Sans prix : beurre" />,
  );

  expect(markup).toMatch(/^<span role="img" aria-label="Sans prix : beurre" class="ui-badge"/u);
  expect(markup).toMatch(/<svg[^>]* aria-hidden="true"/u);
});
