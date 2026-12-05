import type { OfferWithItsUnitPrice, Quantity } from "../api/bindings.ts";
import { quantityOf } from "./quantities.ts";
import { noDetails } from "./shown-offer-builder.ts";

type Dimension = "mass" | "volume" | "piece";

/** The unit price an offer gives its article, before the offer and its price are known. */
type UnitPriceGiven =
  | { readonly cents: number; readonly per: Quantity["unit"] }
  | Exclude<OfferWithItsUnitPrice["unitPrice"], { readonly outcome: "priced" }>;

/**
 * An example offer as the command `listOffersOfArticle` answers it, valid as it is: the preferred
 * offer of the butter of the mockup, a plaque of 1 kg from the dairy at 9,40 € from 12 November
 * 2026, which is 9,40 € per kilogram.
 * `anOffer().from("Grossiste exemple").inAPack(quantityOf(10, "kilogram"), "carton").build()`.
 */
export function anOffer(): OfferBuilder {
  return new OfferBuilder();
}

class OfferBuilder {
  #offer: Omit<OfferWithItsUnitPrice, "unitPrice"> = {
    id: "00000000-0000-4000-8000-0000000007b1",
    supplier: { id: "00000000-0000-4000-8000-0000000007f1", name: "Laiterie exemple" },
    packSize: quantityOf(1, "kilogram"),
    packName: "plaque",
    isPreferred: true,
    currentPrice: { date: "2026-11-12", amount: { numerator: "47", denominator: "5" } },
    details: noDetails(),
    variantId: null,
    isPreferredInVariant: false,
  };
  #unitPrice: UnitPriceGiven = { cents: 940, per: "kilogram" };

  withId(id: string): this {
    this.#offer = { ...this.#offer, id };
    return this;
  }

  /** The supplier, by its name; its identifier stays the example one. */
  from(name: string): this {
    this.#offer = { ...this.#offer, supplier: { id: this.#offer.supplier.id, name } };
    return this;
  }

  fromSupplier(supplier: OfferWithItsUnitPrice["supplier"]): this {
    this.#offer = { ...this.#offer, supplier };
    return this;
  }

  inAPack(packSize: Quantity, packName: string | null): this {
    this.#offer = { ...this.#offer, packSize, packName };
    return this;
  }

  /** The current price: the amount of the pack in cents, from the day given. */
  pricedAt(cents: number, date: string): this {
    this.#offer = {
      ...this.#offer,
      currentPrice: { date, amount: { numerator: `${cents}`, denominator: "100" } },
    };
    return this;
  }

  /** The unit price the core computes from the pack and its current price: cents for one of the unit. */
  unitPricedAt(cents: number, per: Quantity["unit"]): this {
    this.#unitPrice = { cents, per };
    return this;
  }

  /** No current price, so no unit price. */
  withoutAPrice(): this {
    this.#offer = { ...this.#offer, currentPrice: null };
    this.#unitPrice = { outcome: "not_priced", reason: "no_price" };
    return this;
  }

  /** No unit price: the pack does not convert to the unit of the article. */
  lackingAConversion(from: Dimension, to: Dimension): this {
    this.#unitPrice = {
      outcome: "not_priced",
      reason: "pack_does_not_convert",
      missingConversion: { from, to },
    };
    return this;
  }

  notPreferred(): this {
    this.#offer = { ...this.#offer, isPreferred: false };
    return this;
  }

  build(): OfferWithItsUnitPrice {
    const given = this.#unitPrice;
    if (!("cents" in given)) {
      return { ...this.#offer, unitPrice: given };
    }
    return {
      ...this.#offer,
      unitPrice: {
        outcome: "priced",
        amount: { numerator: `${given.cents}`, denominator: "100" },
        per: quantityOf(1, given.per),
        offerId: this.#offer.id,
        priceDate: this.#offer.currentPrice?.date ?? "2026-11-12",
      },
    };
  }
}
