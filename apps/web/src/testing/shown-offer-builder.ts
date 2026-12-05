import type {
  Named,
  NoUnitPriceKind,
  OfferDetails,
  OfferDifference,
  ShownOffer,
} from "../api/bindings.ts";
import { pricedUnit } from "./shown-article-builder.ts";

/**
 * An example offer as the command `listOffersOfArticle` answers it, each value written by the
 * core, valid as it is: the preferred offer of the butter of the mockup, a plaque of 1 kg from the
 * dairy at 9,40 € from 12 November 2026, which is 9,40 € per kilogram.
 * `aShownOffer().from("Grossiste exemple").inAPack("carton de 10 kg", "Carton de 10 kg").build()`.
 */
export function aShownOffer(): ShownOfferBuilder {
  return new ShownOfferBuilder();
}

/** The details of an offer that has none. */
export const noDetails = (): OfferDetails => ({
  brand: null,
  range: null,
  label: null,
  link: null,
  note: null,
});

/**
 * An example difference to the preferred offer, its percentage and its amount per kilogram
 * written: `less("5,3", "0,50 €")`.
 */
export const less = (percent: string, amount: string): OfferDifference => ({
  way: "less",
  percent,
  amount,
  per: "par kg",
});
export const more = (percent: string, amount: string): OfferDifference => ({
  way: "more",
  percent,
  amount,
  per: "par kg",
});
/** A difference written `0,0`, which the core says is the same price. */
export const same = (): OfferDifference => ({
  way: "same",
  percent: "0,0",
  amount: "0,00 €",
  per: "par kg",
});

class ShownOfferBuilder {
  #offer: ShownOffer = {
    id: "00000000-0000-4000-8000-0000000007b1",
    supplier: { id: "00000000-0000-4000-8000-0000000007f1", name: "Laiterie exemple" },
    isPreferred: true,
    pack: "plaque de 1 kg",
    packSizeHeld: { value: "1", unit: "kilogram" },
    packName: "plaque",
    packStartingASentence: "Plaque de 1 kg",
    currentPrice: "9,40 €",
    unitPrice: pricedUnit("9,40 € / kg", "12 nov. 2026"),
    difference: null,
    details: noDetails(),
    variantId: null,
    isPreferredInVariant: false,
  };

  withId(id: string): this {
    this.#offer = { ...this.#offer, id };
    return this;
  }

  /** The supplier, by its name; its identifier stays the example one. */
  from(name: string): this {
    this.#offer = { ...this.#offer, supplier: { id: this.#offer.supplier.id, name } };
    return this;
  }

  fromSupplier(supplier: Named): this {
    this.#offer = { ...this.#offer, supplier };
    return this;
  }

  /** The pack as the core writes it, and as it writes it at the start of a sentence. */
  inAPack(pack: string, packStartingASentence: string): this {
    this.#offer = { ...this.#offer, pack, packStartingASentence };
    return this;
  }

  /** The size of its pack and its name as the fields of its change hold them: `heldAs("3", "kilogram", "seau")`. */
  heldAs(value: string, unit: ShownOffer["packSizeHeld"]["unit"], packName: string | null): this {
    this.#offer = { ...this.#offer, packSizeHeld: { value, unit }, packName };
    return this;
  }

  /** The current price of the pack, written: `89,00 €`. */
  pricedAt(currentPrice: string): this {
    this.#offer = { ...this.#offer, currentPrice };
    return this;
  }

  /**
   * The unit price for the reference quantity and the day of its price, written, and how many
   * days before today that day is.
   */
  unitPricedAt(shown: string, since: string, daysOld?: number): this {
    this.#offer = { ...this.#offer, unitPrice: pricedUnit(shown, since, daysOld) };
    return this;
  }

  /** No current price, so no unit price. */
  withoutAPrice(): this {
    this.#offer = {
      ...this.#offer,
      currentPrice: null,
      unitPrice: { outcome: "not_priced", reason: "no_price" },
    };
    return this;
  }

  /** No unit price, for the reason the core gives. */
  notPriced(reason: NoUnitPriceKind): this {
    this.#offer = { ...this.#offer, unitPrice: { outcome: "not_priced", reason } };
    return this;
  }

  /** The difference to the preferred offer the core answers. */
  differing(difference: OfferDifference): this {
    this.#offer = { ...this.#offer, difference };
    return this;
  }

  /**
   * Its details, those not given none:
   * `detailed({ brand: "Marque exemple", note: "Épuisé en décembre" })`.
   */
  detailed(details: Partial<OfferDetails>): this {
    this.#offer = { ...this.#offer, details: { ...noDetails(), ...details } };
    return this;
  }

  notPreferred(): this {
    this.#offer = { ...this.#offer, isPreferred: false };
    return this;
  }

  /**
   * The variant of its article it belongs to, and whether it is the preferred offer of that
   * variant: `ofVariant(SIXTY_FOUR.id, true)`.
   */
  ofVariant(variantId: string, isPreferredInVariant = false): this {
    this.#offer = { ...this.#offer, variantId, isPreferredInVariant };
    return this;
  }

  build(): ShownOffer {
    return this.#offer;
  }
}
