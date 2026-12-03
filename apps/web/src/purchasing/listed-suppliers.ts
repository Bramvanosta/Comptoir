import type { ShownSupplier, ShownSuppliers } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { type Listing, useListing } from "../listing/listing.ts";

/**
 * The suppliers as the core answers them, in the order of their names in French, the order the
 * list shows them in, each with the number of its offers written, and their number written.
 */
export function askForSuppliers(): Promise<ShownSuppliers> {
  return desktopApi.listSuppliers();
}

async function askForTheLines(): Promise<readonly ShownSupplier[]> {
  const { suppliers } = await askForSuppliers();
  return suppliers;
}

/**
 * The suppliers once the core has answered, in the order the list shows them; or that the core
 * failed or did not answer. One call whatever their number.
 */
export function useListedSuppliers(): Listing<readonly ShownSupplier[]> {
  return useListing(askForTheLines);
}
