import type { ShownPurchasePrices } from "../api/bindings.ts";
import { anArticle } from "./article-builder.ts";
import type { ArticleHeld } from "./article-page-answered.ts";
import { aChange, aMark, aShownPrice, thePricesOfAnOffer } from "./offer-prices-builder.ts";
import { aShownOffer } from "./shown-offer-builder.ts";

// The histories of the mockup of the price history (recette rc.5, entry 32), on fictional
// articles read on 5 December 2026: one price, two and three prices, and thirty over two years,
// each written as the core writes it (its pack, its amount in the unit of the figure, its change).

/** An article of the mockup and the prices of its preferred offer. */
type HistoryHeld = ArticleHeld & { readonly prices: ShownPurchasePrices };

/** The prices of an offer of the mockup, how many they are and the marks of its axis, read on
 * 5 December 2026. */
function read(
  prices: Parameters<ReturnType<typeof thePricesOfAnOffer>["listing"]>[0],
  countShown: string,
  marks: Parameters<ReturnType<typeof thePricesOfAnOffer>["marking"]>[0],
  per: string,
): ShownPurchasePrices {
  return thePricesOfAnOffer()
    .listing(prices, countShown)
    .per(per)
    .marking(marks)
    .on("2026-12-05", 20_792, "5 déc. 2026")
    .build();
}

/** The butter of the mockup, a plaquette of 250 g of the wholesaler at 2,23 €, one price. */
export const ONE_PRICE: HistoryHeld = {
  article: anArticle().build(),
  offers: [
    aShownOffer()
      .from("Grossiste exemple")
      .inAPack("plaquette de 250 g", "Plaquette de 250 g")
      .pricedAt("2,23\u00a0€")
      .unitPricedAt("8,92\u00a0€ / kg", "5 déc. 2026")
      .build(),
  ],
  prices: read(
    [
      aShownPrice(
        "00000000-0000-4000-8000-000000000000",
        "current",
        ["2,23\u00a0€", "2,23"],
        ["5 déc. 2026", "5 déc."],
        [20792, 89200],
        { shown: "8,92\u00a0€", dayBeside: "5 déc." },
      ),
    ],
    "1",
    [],
    "kg",
  ),
};

/** The cream of the mockup, a brique of 50 cl of the dairy: a fall from 2,18 € to 2,09 €. */
const CREAM = anArticle().named("Crème liquide 35 %").dosedIn("millilitre").build();
const CREAM_OFFER = aShownOffer()
  .from("Laiterie exemple")
  .inAPack("brique de 50 cl", "Brique de 50 cl")
  .pricedAt("2,09\u00a0€")
  .unitPricedAt("4,18\u00a0€ / l", "2 déc. 2026")
  .build();

export const TWO_PRICES: HistoryHeld = {
  article: CREAM,
  offers: [CREAM_OFFER],
  prices: read(
    [
      aShownPrice(
        "00000000-0000-4000-8000-000000000000",
        "past",
        ["2,18\u00a0€", "2,18"],
        ["14 sept. 2026", "14 sept."],
        [20710, 43600],
        { shown: "4,36\u00a0€", dayBeside: "14 sept." },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000001",
        "current",
        ["2,09\u00a0€", "2,09"],
        ["2 déc. 2026", "2 déc."],
        [20789, 41800],
        {
          shown: "4,18\u00a0€",
          dayBeside: "2 déc.",
          change: aChange("less", "-0,18\u00a0€", "-4,1\u00a0%"),
        },
      ),
    ],
    "2",
    [
      aMark(20711, ["15 sept.", "sept.", "sept. 2026"], [false, 2026]),
      aMark(20727, ["1 oct.", "oct.", "oct. 2026"], [true, 2026]),
      aMark(20741, ["15 oct.", "oct.", "oct. 2026"], [false, 2026]),
      aMark(20758, ["1 nov.", "nov.", "nov. 2026"], [true, 2026]),
      aMark(20772, ["15 nov.", "nov.", "nov. 2026"], [false, 2026]),
      aMark(20788, ["1 déc.", "déc.", "déc. 2026"], [true, 2026]),
    ],
    "l",
  ),
};

/** The same cream with a rise to 2,26 € on 19 October between them. */
export const THREE_PRICES: HistoryHeld = {
  article: CREAM,
  offers: [CREAM_OFFER],
  prices: read(
    [
      aShownPrice(
        "00000000-0000-4000-8000-000000000000",
        "past",
        ["2,18\u00a0€", "2,18"],
        ["14 sept. 2026", "14 sept."],
        [20710, 43600],
        { shown: "4,36\u00a0€", dayBeside: "14 sept." },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000001",
        "past",
        ["2,26\u00a0€", "2,26"],
        ["19 oct. 2026", "19 oct."],
        [20745, 45200],
        {
          shown: "4,52\u00a0€",
          dayBeside: "19 oct.",
          change: aChange("more", "+0,16\u00a0€", "+3,7\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000002",
        "current",
        ["2,09\u00a0€", "2,09"],
        ["2 déc. 2026", "2 déc."],
        [20789, 41800],
        {
          shown: "4,18\u00a0€",
          dayBeside: "2 déc.",
          change: aChange("less", "-0,34\u00a0€", "-7,5\u00a0%"),
        },
      ),
    ],
    "3",
    [
      aMark(20711, ["15 sept.", "sept.", "sept. 2026"], [false, 2026]),
      aMark(20727, ["1 oct.", "oct.", "oct. 2026"], [true, 2026]),
      aMark(20741, ["15 oct.", "oct.", "oct. 2026"], [false, 2026]),
      aMark(20758, ["1 nov.", "nov.", "nov. 2026"], [true, 2026]),
      aMark(20772, ["15 nov.", "nov.", "nov. 2026"], [false, 2026]),
      aMark(20788, ["1 déc.", "déc.", "déc. 2026"], [true, 2026]),
    ],
    "l",
  ),
};

/** The tea of the mockup, a sachet of 500 g: thirty prices since 9 December 2024. */
export const THIRTY_PRICES: HistoryHeld = {
  article: anArticle().named("Thé noir exemple").build(),
  offers: [
    aShownOffer()
      .from("Maison de thé exemple")
      .inAPack("sachet de 500 g", "Sachet de 500 g")
      .pricedAt("27,65\u00a0€")
      .unitPricedAt("55,30\u00a0€ / kg", "2 déc. 2026")
      .build(),
  ],
  prices: read(
    [
      aShownPrice(
        "00000000-0000-4000-8000-000000000000",
        "past",
        ["29,40\u00a0€", "29,40"],
        ["9 déc. 2024", "9 déc."],
        [20066, 588000],
        { shown: "58,80\u00a0€", dayBeside: "9 déc. 2024" },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000001",
        "past",
        ["30,00\u00a0€", "30,00"],
        ["2 janv. 2025", "2 janv."],
        [20090, 600000],
        {
          shown: "60,00\u00a0€",
          dayBeside: "2 janv. 2025",
          change: aChange("more", "+1,20\u00a0€", "+2,0\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000002",
        "past",
        ["30,80\u00a0€", "30,80"],
        ["28 janv. 2025", "28 janv."],
        [20116, 616000],
        {
          shown: "61,60\u00a0€",
          dayBeside: "28 janv. 2025",
          change: aChange("more", "+1,60\u00a0€", "+2,7\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000003",
        "past",
        ["29,70\u00a0€", "29,70"],
        ["12 févr. 2025", "12 févr."],
        [20131, 594000],
        {
          shown: "59,40\u00a0€",
          dayBeside: "12 févr. 2025",
          change: aChange("less", "-2,20\u00a0€", "-3,6\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000004",
        "past",
        ["28,60\u00a0€", "28,60"],
        ["15 mars 2025", "15 mars"],
        [20162, 572000],
        {
          shown: "57,20\u00a0€",
          dayBeside: "15 mars 2025",
          change: aChange("less", "-2,20\u00a0€", "-3,7\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000005",
        "past",
        ["29,10\u00a0€", "29,10"],
        ["9 avr. 2025", "9 avr."],
        [20187, 582000],
        {
          shown: "58,20\u00a0€",
          dayBeside: "9 avr. 2025",
          change: aChange("more", "+1,00\u00a0€", "+1,7\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000006",
        "past",
        ["29,60\u00a0€", "29,60"],
        ["24 avr. 2025", "24 avr."],
        [20202, 592000],
        {
          shown: "59,20\u00a0€",
          dayBeside: "24 avr. 2025",
          change: aChange("more", "+1,00\u00a0€", "+1,7\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000007",
        "past",
        ["28,50\u00a0€", "28,50"],
        ["14 mai 2025", "14 mai"],
        [20222, 570000],
        {
          shown: "57,00\u00a0€",
          dayBeside: "14 mai 2025",
          change: aChange("less", "-2,20\u00a0€", "-3,7\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000008",
        "past",
        ["28,20\u00a0€", "28,20"],
        ["30 mai 2025", "30 mai"],
        [20238, 564000],
        {
          shown: "56,40\u00a0€",
          dayBeside: "30 mai 2025",
          change: aChange("less", "-0,60\u00a0€", "-1,1\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000009",
        "past",
        ["27,10\u00a0€", "27,10"],
        ["26 juin 2025", "26 juin"],
        [20265, 542000],
        {
          shown: "54,20\u00a0€",
          dayBeside: "26 juin 2025",
          change: aChange("less", "-2,20\u00a0€", "-3,9\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000010",
        "past",
        ["27,00\u00a0€", "27,00"],
        ["17 juil. 2025", "17 juil."],
        [20286, 540000],
        {
          shown: "54,00\u00a0€",
          dayBeside: "17 juil. 2025",
          change: aChange("less", "-0,20\u00a0€", "-0,4\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000011",
        "past",
        ["27,30\u00a0€", "27,30"],
        ["17 août 2025", "17 août"],
        [20317, 546000],
        {
          shown: "54,60\u00a0€",
          dayBeside: "17 août 2025",
          change: aChange("more", "+0,60\u00a0€", "+1,1\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000012",
        "past",
        ["28,50\u00a0€", "28,50"],
        ["1 sept. 2025", "1 sept."],
        [20332, 570000],
        {
          shown: "57,00\u00a0€",
          dayBeside: "1 sept. 2025",
          change: aChange("more", "+2,40\u00a0€", "+4,4\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000013",
        "past",
        ["27,40\u00a0€", "27,40"],
        ["3 oct. 2025", "3 oct."],
        [20364, 548000],
        {
          shown: "54,80\u00a0€",
          dayBeside: "3 oct. 2025",
          change: aChange("less", "-2,20\u00a0€", "-3,9\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000014",
        "past",
        ["28,20\u00a0€", "28,20"],
        ["24 oct. 2025", "24 oct."],
        [20385, 564000],
        {
          shown: "56,40\u00a0€",
          dayBeside: "24 oct. 2025",
          change: aChange("more", "+1,60\u00a0€", "+2,9\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000015",
        "past",
        ["27,70\u00a0€", "27,70"],
        ["27 nov. 2025", "27 nov."],
        [20419, 554000],
        {
          shown: "55,40\u00a0€",
          dayBeside: "27 nov. 2025",
          change: aChange("less", "-1,00\u00a0€", "-1,8\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000016",
        "past",
        ["28,20\u00a0€", "28,20"],
        ["12 déc. 2025", "12 déc."],
        [20434, 564000],
        {
          shown: "56,40\u00a0€",
          dayBeside: "12 déc. 2025",
          change: aChange("more", "+1,00\u00a0€", "+1,8\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000017",
        "past",
        ["28,50\u00a0€", "28,50"],
        ["13 janv. 2026", "13 janv."],
        [20466, 570000],
        {
          shown: "57,00\u00a0€",
          dayBeside: "13 janv.",
          change: aChange("more", "+0,60\u00a0€", "+1,1\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000018",
        "past",
        ["27,90\u00a0€", "27,90"],
        ["28 janv. 2026", "28 janv."],
        [20481, 558000],
        {
          shown: "55,80\u00a0€",
          dayBeside: "28 janv.",
          change: aChange("less", "-1,20\u00a0€", "-2,1\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000019",
        "past",
        ["28,40\u00a0€", "28,40"],
        ["12 févr. 2026", "12 févr."],
        [20496, 568000],
        {
          shown: "56,80\u00a0€",
          dayBeside: "12 févr.",
          change: aChange("more", "+1,00\u00a0€", "+1,8\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000020",
        "past",
        ["28,00\u00a0€", "28,00"],
        ["2 mars 2026", "2 mars"],
        [20514, 560000],
        {
          shown: "56,00\u00a0€",
          dayBeside: "2 mars",
          change: aChange("less", "-0,80\u00a0€", "-1,4\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000021",
        "past",
        ["27,40\u00a0€", "27,40"],
        ["29 mars 2026", "29 mars"],
        [20541, 548000],
        {
          shown: "54,80\u00a0€",
          dayBeside: "29 mars",
          change: aChange("less", "-1,20\u00a0€", "-2,1\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000022",
        "past",
        ["28,50\u00a0€", "28,50"],
        ["29 avr. 2026", "29 avr."],
        [20572, 570000],
        {
          shown: "57,00\u00a0€",
          dayBeside: "29 avr.",
          change: aChange("more", "+2,20\u00a0€", "+4,0\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000023",
        "past",
        ["28,10\u00a0€", "28,10"],
        ["31 mai 2026", "31 mai"],
        [20604, 562000],
        {
          shown: "56,20\u00a0€",
          dayBeside: "31 mai",
          change: aChange("less", "-0,80\u00a0€", "-1,4\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000024",
        "past",
        ["29,30\u00a0€", "29,30"],
        ["1 juil. 2026", "1 juil."],
        [20635, 586000],
        {
          shown: "58,60\u00a0€",
          dayBeside: "1 juil.",
          change: aChange("more", "+2,40\u00a0€", "+4,3\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000025",
        "past",
        ["28,20\u00a0€", "28,20"],
        ["20 juil. 2026", "20 juil."],
        [20654, 564000],
        {
          shown: "56,40\u00a0€",
          dayBeside: "20 juil.",
          change: aChange("less", "-2,20\u00a0€", "-3,8\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000026",
        "past",
        ["28,70\u00a0€", "28,70"],
        ["21 août 2026", "21 août"],
        [20686, 574000],
        {
          shown: "57,40\u00a0€",
          dayBeside: "21 août",
          change: aChange("more", "+1,00\u00a0€", "+1,8\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000027",
        "past",
        ["28,10\u00a0€", "28,10"],
        ["24 sept. 2026", "24 sept."],
        [20720, 562000],
        {
          shown: "56,20\u00a0€",
          dayBeside: "24 sept.",
          change: aChange("less", "-1,20\u00a0€", "-2,1\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000028",
        "past",
        ["27,00\u00a0€", "27,00"],
        ["19 oct. 2026", "19 oct."],
        [20745, 540000],
        {
          shown: "54,00\u00a0€",
          dayBeside: "19 oct.",
          change: aChange("less", "-2,20\u00a0€", "-3,9\u00a0%"),
        },
      ),
      aShownPrice(
        "00000000-0000-4000-8000-000000000029",
        "current",
        ["27,65\u00a0€", "27,65"],
        ["2 déc. 2026", "2 déc."],
        [20789, 553000],
        {
          shown: "55,30\u00a0€",
          dayBeside: "2 déc.",
          change: aChange("more", "+1,30\u00a0€", "+2,4\u00a0%"),
        },
      ),
    ],
    "30",
    [
      aMark(20072, ["15 déc.", "déc.", "déc. 2024"], [false, 2024]),
      aMark(20089, ["1 janv.", "janv.", "janv. 2025"], [true, 2025]),
      aMark(20103, ["15 janv.", "janv.", "janv. 2025"], [false, 2025]),
      aMark(20120, ["1 févr.", "févr.", "févr. 2025"], [true, 2025]),
      aMark(20134, ["15 févr.", "févr.", "févr. 2025"], [false, 2025]),
      aMark(20148, ["1 mars", "mars", "mars 2025"], [true, 2025]),
      aMark(20162, ["15 mars", "mars", "mars 2025"], [false, 2025]),
      aMark(20179, ["1 avr.", "avr.", "avr. 2025"], [true, 2025]),
      aMark(20193, ["15 avr.", "avr.", "avr. 2025"], [false, 2025]),
      aMark(20209, ["1 mai", "mai", "mai 2025"], [true, 2025]),
      aMark(20223, ["15 mai", "mai", "mai 2025"], [false, 2025]),
      aMark(20240, ["1 juin", "juin", "juin 2025"], [true, 2025]),
      aMark(20254, ["15 juin", "juin", "juin 2025"], [false, 2025]),
      aMark(20270, ["1 juil.", "juil.", "juil. 2025"], [true, 2025]),
      aMark(20284, ["15 juil.", "juil.", "juil. 2025"], [false, 2025]),
      aMark(20301, ["1 août", "août", "août 2025"], [true, 2025]),
      aMark(20315, ["15 août", "août", "août 2025"], [false, 2025]),
      aMark(20332, ["1 sept.", "sept.", "sept. 2025"], [true, 2025]),
      aMark(20346, ["15 sept.", "sept.", "sept. 2025"], [false, 2025]),
      aMark(20362, ["1 oct.", "oct.", "oct. 2025"], [true, 2025]),
      aMark(20376, ["15 oct.", "oct.", "oct. 2025"], [false, 2025]),
      aMark(20393, ["1 nov.", "nov.", "nov. 2025"], [true, 2025]),
      aMark(20407, ["15 nov.", "nov.", "nov. 2025"], [false, 2025]),
      aMark(20423, ["1 déc.", "déc.", "déc. 2025"], [true, 2025]),
      aMark(20437, ["15 déc.", "déc.", "déc. 2025"], [false, 2025]),
      aMark(20454, ["1 janv.", "janv.", "janv. 2026"], [true, 2026]),
      aMark(20468, ["15 janv.", "janv.", "janv. 2026"], [false, 2026]),
      aMark(20485, ["1 févr.", "févr.", "févr. 2026"], [true, 2026]),
      aMark(20499, ["15 févr.", "févr.", "févr. 2026"], [false, 2026]),
      aMark(20513, ["1 mars", "mars", "mars 2026"], [true, 2026]),
      aMark(20527, ["15 mars", "mars", "mars 2026"], [false, 2026]),
      aMark(20544, ["1 avr.", "avr.", "avr. 2026"], [true, 2026]),
      aMark(20558, ["15 avr.", "avr.", "avr. 2026"], [false, 2026]),
      aMark(20574, ["1 mai", "mai", "mai 2026"], [true, 2026]),
      aMark(20588, ["15 mai", "mai", "mai 2026"], [false, 2026]),
      aMark(20605, ["1 juin", "juin", "juin 2026"], [true, 2026]),
      aMark(20619, ["15 juin", "juin", "juin 2026"], [false, 2026]),
      aMark(20635, ["1 juil.", "juil.", "juil. 2026"], [true, 2026]),
      aMark(20649, ["15 juil.", "juil.", "juil. 2026"], [false, 2026]),
      aMark(20666, ["1 août", "août", "août 2026"], [true, 2026]),
      aMark(20680, ["15 août", "août", "août 2026"], [false, 2026]),
      aMark(20697, ["1 sept.", "sept.", "sept. 2026"], [true, 2026]),
      aMark(20711, ["15 sept.", "sept.", "sept. 2026"], [false, 2026]),
      aMark(20727, ["1 oct.", "oct.", "oct. 2026"], [true, 2026]),
      aMark(20741, ["15 oct.", "oct.", "oct. 2026"], [false, 2026]),
      aMark(20758, ["1 nov.", "nov.", "nov. 2026"], [true, 2026]),
      aMark(20772, ["15 nov.", "nov.", "nov. 2026"], [false, 2026]),
      aMark(20788, ["1 déc.", "déc.", "déc. 2026"], [true, 2026]),
    ],
    "kg",
  ),
};
