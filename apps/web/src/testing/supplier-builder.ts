import type { ShownSupplier } from "../api/bindings.ts";

/**
 * An example supplier as the command `listSuppliers` lists it, valid as it is: the wholesaler of the
 * mockup, without a note, with one offer, written as the core writes it.
 * `aSupplier().named("Laiterie exemple").noted("Minimum de commande : 60 €").offering(4).build()`.
 */
export function aSupplier(): SupplierBuilder {
  return new SupplierBuilder();
}

class SupplierBuilder {
  #supplier: ShownSupplier = {
    id: "00000000-0000-4000-8000-0000000007f1",
    name: "Grossiste exemple",
    note: null,
    offersShown: "1 offre",
    hasOffers: true,
  };

  withId(id: string): this {
    this.#supplier = { ...this.#supplier, id };
    return this;
  }

  named(name: string): this {
    this.#supplier = { ...this.#supplier, name };
    return this;
  }

  noted(note: string): this {
    this.#supplier = { ...this.#supplier, note };
    return this;
  }

  /** How many offers the supplier has, written as the core writes them (`4 offres`). */
  offering(offerCount: number): this {
    const offersShown = `${offerCount} ${offerCount >= 2 ? "offres" : "offre"}`;
    this.#supplier = { ...this.#supplier, offersShown, hasOffers: offerCount > 0 };
    return this;
  }

  build(): ShownSupplier {
    return this.#supplier;
  }
}
