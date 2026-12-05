import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import { Path } from "../routes/paths.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";

/** What the application shows at a path it does not know, with the way back to the home page. */
export function NotFoundScreen(): ReactElement {
  const { t } = useTranslation();
  return (
    <>
      <ScreenToolbar title={t("notFound.title")} />
      <p>
        <Link to={Path.Home}>{t("notFound.home")}</Link>
      </p>
    </>
  );
}
