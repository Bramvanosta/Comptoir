import i18next from "i18next";
import { beforeAll, describe, expect, it } from "vitest";
import { aShownChange, aSystemActor } from "../testing/journal-change-builder.ts";
import { catalog } from "../texts/catalog.ts";
import { type ShownJournalChange, saidActor, saidObject, saidVerb } from "./said-change.ts";

// CPT-12.8 AC4: the changes of the venue and its settings each said by the sentence of their kind,
// their object named; the system that made the venue said in French. An example venue, unnamed.

const texts = i18next.createInstance();

beforeAll(async () => {
  await texts.init({
    lng: "fr",
    resources: { fr: { translation: catalog } },
    interpolation: { escapeValue: false },
  });
});

function said(change: ShownJournalChange): string {
  return `${saidVerb(texts.t, change)} ${saidObject(change)}`;
}

describe("a change of the venue and its settings", () => {
  it("CPT-12.8 AC4: is said by the sentence of its kind, its object named", () => {
    const sentences = [
      aShownChange().saying("venue", "changed", { name: "Salon exemple" }),
      aShownChange().saying("fixedCharge", "created", { name: "Entretien des machines" }),
      aShownChange().saying("fixedChargeAmount", "created", { charge: "Entretien des machines" }),
      aShownChange().saying("fixedChargeAmount", "deleted", { charge: "Entretien des machines" }),
      aShownChange().saying("targetHourlyRate", "created", { name: "1er nov. 2026" }),
      aShownChange().saying("productionHours", "changed", { name: "1er sept. 2026" }),
    ].map((change) => said(change.build()));

    expect(sentences).toEqual([
      "a modifié l'établissement Salon exemple",
      "a créé la charge fixe Entretien des machines",
      "a ajouté un montant à la charge fixe Entretien des machines",
      "a retiré un montant de la charge fixe Entretien des machines",
      "a fixé le taux horaire cible à partir du 1er nov. 2026",
      "a corrigé les heures de production du 1er sept. 2026",
    ]);
  });

  it("CPT-11.8: an appliance and a price of the kWh are said by the sentences of their kinds", () => {
    const sentences = [
      aShownChange().saying("appliance", "created", { name: "Four ventilé" }),
      aShownChange().saying("appliance", "changed", { name: "Four ventilé" }),
      aShownChange().saying("kwhPrice", "created", { name: "1er août 2026" }),
      aShownChange().saying("kwhPrice", "changed", { name: "1er août 2026" }),
      aShownChange().saying("kwhPrice", "deleted", { name: "1er août 2026" }),
    ].map((change) => said(change.build()));

    expect(sentences).toEqual([
      "a créé l'appareil Four ventilé",
      "a modifié l'appareil Four ventilé",
      "a fixé le prix du kWh à partir du 1er août 2026",
      "a corrigé le prix du kWh du 1er août 2026",
      "a retiré le prix du kWh du 1er août 2026",
    ]);
  });

  it("CPT-13.8 AC3: a channel, a sale and a packaging are said with the product and the channel", () => {
    const sale = { channel: "Commande", product: "Limonade exemple" };
    const sentences = [
      aShownChange().saying("channel", "created", { name: "Traiteur" }),
      aShownChange().saying("sale", "created", sale),
      aShownChange().saying("sale", "deleted", sale),
      aShownChange().saying("salePackaging", "created", { ...sale, article: "Gobelet exemple" }),
    ].map((change) => said(change.build()));

    expect(sentences).toEqual([
      "a créé le canal Traiteur",
      "a mis en vente Limonade exemple sur le canal Commande",
      "a arrêté la vente de Limonade exemple sur le canal Commande",
      "a ajouté l'emballage Gobelet exemple à Limonade exemple sur le canal Commande",
    ]);
  });

  it("CPT-16.9 AC2: an undo says it undid a change of its object, whatever its action", () => {
    const undo = aShownChange()
      .saying("purchasePrice", "deleted", { article: "Beurre doux 82 %" })
      .undoing("5f0c2a4e-0000-4000-8000-000000000001")
      .build();

    expect(said(undo)).toBe("a annulé un changement de Beurre doux 82 %");
  });

  it("CPT-29.17 AC3: the recording of an invoice is said by its number", () => {
    const recording = aShownChange().saying("invoice", "changed", { name: "EX-2041" }).build();

    expect(said(recording)).toBe("a enregistré la facture EX-2041");
  });

  it("CPT-27.21 AC4: a sale of the forecast deleted is said by its name, the forecast by nothing", () => {
    const deleted = aShownChange()
      .saying("forecastSale", "deleted", { name: "Marché du samedi" })
      .build();
    const started = aShownChange().saying("forecast", "created", { name: "2027-01" }).build();

    expect(said(deleted)).toBe("a supprimé la vente Marché du samedi");
    expect(saidVerb(texts.t, started)).toBe("a commencé le prévisionnel");
    expect(saidObject(started)).toBe("");
  });

  it("CPT-27.22: a charge and a person of the staff of the forecast are said by their names", () => {
    const charge = aShownChange().saying("forecastCharge", "deleted", { name: "Loyer" }).build();
    const member = aShownChange()
      .saying("forecastStaffMember", "created", { name: "Renfort d'été" })
      .build();

    expect(said(charge)).toBe("a supprimé la charge Loyer");
    expect(said(member)).toBe("a ajouté la personne Renfort d'été");
  });

  it("CPT-27.32: an investment and a loan or an aid of the forecast are said by their names", () => {
    const investment = aShownChange()
      .saying("forecastInvestment", "changed", { name: "Machine à café, d'occasion" })
      .build();
    const aid = aShownChange()
      .saying("forecastFinancing", "deleted", { name: "Aide à la création" })
      .build();

    expect(said(investment)).toBe("a modifié l'investissement Machine à café, d'occasion");
    expect(said(aid)).toBe("a supprimé le financement Aide à la création");
  });

  it("CPT-27.24 AC4: a scenario of the forecast is said by its name", () => {
    const scenario = aShownChange()
      .saying("forecastScenario", "created", { name: "Sans marché" })
      .build();

    expect(said(scenario)).toBe("a ajouté le scénario Sans marché");
  });

  it("CPT-12.8 AC4: made at the opening, says the system by its French name", () => {
    expect(saidActor(aSystemActor("opening", "Ouverture"))).toBe("Ouverture");
  });
});
