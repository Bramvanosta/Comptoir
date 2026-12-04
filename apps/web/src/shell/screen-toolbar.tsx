import { type BadgeColour, type Icon, Toolbar } from "@comptoir/ui";
import type { ReactElement, ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useScreenHistory } from "./screen-history.tsx";

export type ScreenToolbarProps = {
  readonly title: ReactNode;
  readonly subtitle?: ReactNode;
  /** A page reached from a list, a recipe or an article: back and forward before its title. */
  readonly isReachedFromAList?: boolean;
  /** The object's badge, or the control drawn as it that changes its icon. */
  readonly badge?: { readonly colour: BadgeColour; readonly icon: Icon } | ReactElement;
  /** The actions of the screen, from the least to the most important. */
  readonly children?: ReactNode;
};

/**
 * The toolbar of a screen of the application: its title and subtitle, its actions, and back and
 * forward on the history of the window, before the title of a page reached from a list and of a
 * screen gone back to while forward leads somewhere, as on the list a page was left for.
 */
export function ScreenToolbar({
  title,
  subtitle,
  isReachedFromAList = false,
  badge,
  children,
}: ScreenToolbarProps): ReactElement {
  const { t } = useTranslation();
  const history = useScreenHistory();
  const hasHistory = history !== undefined && (isReachedFromAList || history.canGoForward);
  return (
    <Toolbar
      title={title}
      subtitle={subtitle}
      {...(badge === undefined ? {} : { badge })}
      {...(hasHistory
        ? {
            history: {
              back: {
                label: t("navigation.back"),
                onPress: history.back,
                isEnabled: history.canGoBack,
              },
              forward: {
                label: t("navigation.forward"),
                onPress: history.forward,
                isEnabled: history.canGoForward,
              },
            },
          }
        : {})}
    >
      {children}
    </Toolbar>
  );
}
