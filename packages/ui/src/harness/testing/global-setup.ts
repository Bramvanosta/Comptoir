import { readdir, rm } from "node:fs/promises";
import { join } from "node:path";
import { nameOfReference, Theme } from "../../../gallery/view.ts";
import { VIEWS } from "../../../gallery/views.tsx";
import { REFERENCES_FOLDER, ReferencesUse, referencesUse } from "../../../component-references.ts";

/**
 * A reference whose view is gone is removed by a run that updates the references and fails a run
 * that compares them, with its name: a file nothing compares would stay for ever.
 */
async function settleReferencesWithoutView(): Promise<void> {
  const use = referencesUse();
  if (use === ReferencesUse.None) {
    return;
  }
  const expected = new Set(
    VIEWS.filter((view) => !view.isFixture).flatMap((view) =>
      Object.values(Theme).map((theme) => nameOfReference({ ...view, theme })),
    ),
  );
  const kept = await readdir(REFERENCES_FOLDER).catch(() => []);
  const withoutView = kept.filter((file) => !expected.has(file));
  if (use === ReferencesUse.Update) {
    await Promise.all(withoutView.map((file) => rm(join(REFERENCES_FOLDER, file))));
  } else if (withoutView.length > 0) {
    throw new Error(
      `These references of ${REFERENCES_FOLDER} have no view of the gallery: ${withoutView.join(", ")}. Run \`pnpm component:update\`.`,
    );
  }
}

/**
 * Run once by Playwright before the component tests: settles the references that have no view.
 * The gallery itself is served by each process that runs tests (see gallery.ts).
 */
export default settleReferencesWithoutView;
