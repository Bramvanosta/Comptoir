import type { ReactElement } from "react";
import { useRoutes } from "react-router";
import { NotFoundScreen } from "./not-found/not-found-screen.tsx";
import { PendingRemovalsProvider } from "./removal/pending-removal.tsx";
import type { ApplicationScreen } from "./routes/screens.tsx";
import { Shell } from "./shell/shell.tsx";

// Every path the application does not name.
const ANY_OTHER_PATH = "*";

export type AppProps = {
  /**
   * The screens of the application (`APPLICATION_SCREENS`), which the stage completes with its
   * fixtures.
   */
  readonly screens: readonly ApplicationScreen[];
};

/**
 * The routes of the application: each screen at its path, in the frame of the application but a
 * bare one, and a path the application does not know in the frame too.
 */
export function App({ screens }: AppProps): ReactElement {
  const screen = useRoutes([
    {
      element: <Shell screens={screens} />,
      children: [
        ...screens
          .filter((screen) => screen.isBare !== true)
          .map(({ path, element }) => ({ path, element })),
        { path: ANY_OTHER_PATH, element: <NotFoundScreen /> },
      ],
    },
    ...screens
      .filter((screen) => screen.isBare === true)
      .map(({ path, element }) => ({ path, element })),
  ]);
  // The router decodes a path before it looks for its route, and the pattern it builds for `*`
  // stops at a line break or a line separator (`/%0a`): such a path matches no route at all, and
  // is a path the application does not know like any other.
  // The removals not sent yet lie above every route, so that one asked in the frame outlives it.
  return (
    <PendingRemovalsProvider>
      {screen ?? (
        <Shell screens={screens}>
          <NotFoundScreen />
        </Shell>
      )}
    </PendingRemovalsProvider>
  );
}
