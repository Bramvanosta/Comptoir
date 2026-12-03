import { useEffect, useState } from "react";

/** Where a list a screen asked the API or the core for is. */
export const ListingStatus = {
  Loading: "loading",
  Listed: "listed",
  Failed: "failed",
} as const;
export type ListingStatus = (typeof ListingStatus)[keyof typeof ListingStatus];

export type Listing<Listed> =
  | { readonly status: typeof ListingStatus.Loading }
  | { readonly status: typeof ListingStatus.Failed }
  | { readonly status: typeof ListingStatus.Listed; readonly listed: Listed };

/**
 * What `ask` lists once the API or the core has answered; or that it failed (`ask` gives
 * nothing) or was not reached (`ask` is rejected). It asks once: a screen asks again by mounting the component
 * that uses it again. `ask` is a function declared once, outside any component.
 */
export function useListing<Listed>(ask: () => Promise<Listed | undefined>): Listing<Listed> {
  const [listing, setListing] = useState<Listing<Listed>>({ status: ListingStatus.Loading });
  useEffect(() => {
    let isCurrent = true;
    const settle = (settled: Listing<Listed>) => {
      if (isCurrent) {
        setListing(settled);
      }
    };
    ask().then(
      (listed) =>
        settle(
          listed === undefined
            ? { status: ListingStatus.Failed }
            : { status: ListingStatus.Listed, listed },
        ),
      () => settle({ status: ListingStatus.Failed }),
    );
    return () => {
      isCurrent = false;
    };
  }, [ask]);
  return listing;
}
