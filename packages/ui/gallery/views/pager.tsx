import { type ReactElement, useState } from "react";
import { Pager, PagerKind } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const PAGER = { component: "pager", isFixture: false, interaction: Interaction.None } as const;

/** Three cards of channels, two shown at once, the carousel at its start. */
function ChannelsCarousel(): ReactElement {
  const [first, setFirst] = useState(0);
  return (
    <Pager
      kind={PagerKind.Carousel}
      at={`${first + 1} et ${first + 2} sur 3`}
      previousLabel="Canaux précédents"
      nextLabel="Canaux suivants"
      hasPrevious={first > 0}
      hasNext={first < 1}
      onPrevious={() => setFirst(first - 1)}
      onNext={() => setFirst(first + 1)}
    />
  );
}

/** A file of three pages, at its last. */
function PagesOfAFile(): ReactElement {
  const [page, setPage] = useState(3);
  return (
    <Pager
      kind={PagerKind.Pages}
      at={`${page}/3`}
      atSaid={`Page ${page} sur 3`}
      previousLabel="Page précédente"
      nextLabel="Page suivante"
      hasPrevious={page > 1}
      hasNext={page < 3}
      onPrevious={() => setPage(page - 1)}
      onNext={() => setPage(page + 1)}
    />
  );
}

export const PAGER_VIEWS: readonly View[] = [
  {
    // At the end of the title line of "Par canal", its first arrow dimmed (CPT-43).
    ...PAGER,
    state: "carousel-start",
    render: () => <ChannelsCarousel />,
  },
  {
    // Under the picture of an invoice of three pages, its last arrow dimmed.
    ...PAGER,
    state: "pages-end",
    render: () => (
      <div className="content">
        <PagesOfAFile />
      </div>
    ),
  },
];
