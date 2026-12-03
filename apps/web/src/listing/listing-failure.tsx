import { Button, ButtonVariant } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import "./listing.css";

/** That a list could not be loaded, said at once, and the button that asks for it again. */
export function ListingFailure({
  message,
  onRetry,
}: {
  readonly message: string;
  readonly onRetry: () => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="listing-failure">
      <p role="alert">{message}</p>
      <Button variant={ButtonVariant.Primary} onClick={onRetry}>
        {t("listing.retry")}
      </Button>
    </div>
  );
}
