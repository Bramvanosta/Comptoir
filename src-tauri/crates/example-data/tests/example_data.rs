//! The example data set holds what the TypeScript set held and what the mockups show, those of M2
//! included, and its reference cases are written from it; every rule of the domain the loading
//! command meets accepts it. The cases of `example-data.test.ts` and `domain-rules.test.ts`, one
//! test each, those of CPT-14.9 AC1, those of CPT-27.19 AC1, the forecast, and those of CPT-26.15
//! AC1, the facts of the labels.

use comptoir_example_data::{
    Counted, ExampleAllergen, ExampleArticle, ExampleArticleType, ExampleCalendarMonth,
    ExampleCereal, ExampleChargeKind, ExampleChargePeriod, ExampleComponent, ExampleData,
    ExampleEstimate, ExampleForecast, ExampleForecastCharge, ExampleInvoice, ExampleInvoiceLine,
    ExampleInvoiceLineLink, ExampleMonth, ExampleNut, ExampleNutrition, ExampleOffer,
    ExampleProduct, ExamplePurchasePrice, ExampleRecipe, ExampleSaleWay, ExampleScenarioChange,
    ExampleSeason, ExampleSharedSales, Nutrients, Per, REFERENCE_CASES_FILE, ReferenceCase,
    ReferenceLine, example_data, label_cases, reference_cases, rounded,
};
use comptoir_kernel::{
    Amount, BigInt, CalendarDay, Duration, Quantity, Ratio, Sign, Unit, UnitPrice,
};
use uuid::Uuid;

/// The TypeScript set as it was when it was removed (CPT-08.6), with what M2 changed of it
/// (CPT-14.9): the offer of the citron vert, three articles, the appliances of the steps of the
/// bases and the steps of every recipe sold; and the drinks (CPT-14.14), their five articles, their
/// category and their four recipes of one cup, an ingredient on demand said so; and the three
/// earlier prices of the supplier report (CPT-15.5); and the category Formules and its recipe, the
/// formula of the brunch of the forecast (CPT-27.19). Written one object a line in the order of the set:
/// every identifier, name and figure, a ratio as `numerator/denominator`, `-` for none.
const THE_TYPESCRIPT_SET: &str = r#"
venue | Pâtisserie exemple | Europe/Paris
today | 2026-11-30
supplier | 10000000-0000-4000-8000-000000000001 | Grossiste exemple | Livraison le mardi et le vendredi
supplier | 10000000-0000-4000-8000-000000000002 | Laiterie exemple | Minimum de commande : 60 €
supplier | 10000000-0000-4000-8000-000000000003 | Minoterie exemple | -
supplier | 10000000-0000-4000-8000-000000000004 | Primeur exemple | Au marché, le jeudi
supplier | 10000000-0000-4000-8000-000000000005 | Chocolatier exemple | -
supplier | 10000000-0000-4000-8000-000000000006 | Emballages exemple | -
article | 20000000-0000-4000-8000-000000000001 | Citron vert | ingredient | gram | 80 gram
article | 20000000-0000-4000-8000-000000000002 | Beurre doux 82 % | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000003 | Farine T55 | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000004 | Sucre semoule | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000005 | Oeufs entiers liquides | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000006 | Citron jaune | ingredient | gram | 125 gram
article | 20000000-0000-4000-8000-000000000007 | Chocolat noir 64 % | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000008 | Boîte à tartelette | packaging | piece | -
article | 20000000-0000-4000-8000-000000000009 | Thé vert en vrac | resold_as_it_is | gram | -
article | 20000000-0000-4000-8000-000000000010 | Purée de framboise | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000011 | Sachet kraft | packaging | piece | -
article | 20000000-0000-4000-8000-000000000012 | Limonade 33 cl | resold_as_it_is | piece | -
article | 20000000-0000-4000-8000-000000000013 | Lait entier | ingredient | millilitre | -
article | 20000000-0000-4000-8000-000000000014 | Gobelet à emporter | packaging | piece | -
article | 20000000-0000-4000-8000-000000000015 | Café en grains | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000016 | Chocolat en poudre | ingredient | gram | -
article | 20000000-0000-4000-8000-000000000017 | Thé matcha | ingredient | gram | -
offer | 30000000-0000-4000-8000-000000000001 | 20000000-0000-4000-8000-000000000002 | 10000000-0000-4000-8000-000000000002 | 1 kilogram | plaque | preferred
offer | 30000000-0000-4000-8000-000000000002 | 20000000-0000-4000-8000-000000000002 | 10000000-0000-4000-8000-000000000001 | 10 kilogram | carton | not preferred
offer | 30000000-0000-4000-8000-000000000003 | 20000000-0000-4000-8000-000000000003 | 10000000-0000-4000-8000-000000000003 | 25 kilogram | sac | preferred
offer | 30000000-0000-4000-8000-000000000004 | 20000000-0000-4000-8000-000000000004 | 10000000-0000-4000-8000-000000000001 | 10 kilogram | sac | preferred
offer | 30000000-0000-4000-8000-000000000005 | 20000000-0000-4000-8000-000000000005 | 10000000-0000-4000-8000-000000000001 | 2 kilogram | bidon | preferred
offer | 30000000-0000-4000-8000-000000000006 | 20000000-0000-4000-8000-000000000006 | 10000000-0000-4000-8000-000000000004 | 5 kilogram | cagette | preferred
offer | 30000000-0000-4000-8000-000000000007 | 20000000-0000-4000-8000-000000000007 | 10000000-0000-4000-8000-000000000005 | 5 kilogram | sac | preferred
offer | 30000000-0000-4000-8000-000000000008 | 20000000-0000-4000-8000-000000000008 | 10000000-0000-4000-8000-000000000006 | 100 piece | lot | preferred
offer | 30000000-0000-4000-8000-000000000009 | 20000000-0000-4000-8000-000000000009 | 10000000-0000-4000-8000-000000000001 | 1 kilogram | sachet | preferred
offer | 30000000-0000-4000-8000-000000000010 | 20000000-0000-4000-8000-000000000001 | 10000000-0000-4000-8000-000000000004 | 1 kilogram | filet | preferred
offer | 30000000-0000-4000-8000-000000000011 | 20000000-0000-4000-8000-000000000011 | 10000000-0000-4000-8000-000000000006 | 500 piece | lot | preferred
offer | 30000000-0000-4000-8000-000000000012 | 20000000-0000-4000-8000-000000000012 | 10000000-0000-4000-8000-000000000001 | 24 piece | pack | preferred
offer | 30000000-0000-4000-8000-000000000013 | 20000000-0000-4000-8000-000000000013 | 10000000-0000-4000-8000-000000000002 | 1 litre | brique | preferred
offer | 30000000-0000-4000-8000-000000000014 | 20000000-0000-4000-8000-000000000014 | 10000000-0000-4000-8000-000000000006 | 100 piece | lot | preferred
offer | 30000000-0000-4000-8000-000000000015 | 20000000-0000-4000-8000-000000000015 | 10000000-0000-4000-8000-000000000001 | 1 kilogram | sachet | preferred
offer | 30000000-0000-4000-8000-000000000016 | 20000000-0000-4000-8000-000000000016 | 10000000-0000-4000-8000-000000000005 | 1 kilogram | sac | preferred
offer | 30000000-0000-4000-8000-000000000017 | 20000000-0000-4000-8000-000000000017 | 10000000-0000-4000-8000-000000000001 | 100 gram | boîte | preferred
purchase price | 40000000-0000-4000-8000-000000000001 | 30000000-0000-4000-8000-000000000001 | 2026-09-04 | 179/20 €
purchase price | 40000000-0000-4000-8000-000000000002 | 30000000-0000-4000-8000-000000000001 | 2026-10-02 | 91/10 €
purchase price | 40000000-0000-4000-8000-000000000003 | 30000000-0000-4000-8000-000000000001 | 2026-11-12 | 47/5 €
purchase price | 40000000-0000-4000-8000-000000000004 | 30000000-0000-4000-8000-000000000002 | 2026-10-20 | 89 €
purchase price | 40000000-0000-4000-8000-000000000005 | 30000000-0000-4000-8000-000000000002 | 2026-12-01 | 91 €
purchase price | 40000000-0000-4000-8000-000000000006 | 30000000-0000-4000-8000-000000000003 | 2026-11-03 | 23 €
purchase price | 40000000-0000-4000-8000-000000000007 | 30000000-0000-4000-8000-000000000004 | 2026-11-03 | 27/2 €
purchase price | 40000000-0000-4000-8000-000000000008 | 30000000-0000-4000-8000-000000000005 | 2026-10-20 | 46/5 €
purchase price | 40000000-0000-4000-8000-000000000009 | 30000000-0000-4000-8000-000000000006 | 2026-11-17 | 16 €
purchase price | 40000000-0000-4000-8000-000000000010 | 30000000-0000-4000-8000-000000000007 | 2026-10-02 | 74 €
purchase price | 40000000-0000-4000-8000-000000000011 | 30000000-0000-4000-8000-000000000008 | 2026-09-08 | 28 €
purchase price | 40000000-0000-4000-8000-000000000012 | 30000000-0000-4000-8000-000000000009 | 2026-09-08 | 38 €
purchase price | 40000000-0000-4000-8000-000000000013 | 30000000-0000-4000-8000-000000000010 | 2026-11-17 | 2 €
purchase price | 40000000-0000-4000-8000-000000000014 | 30000000-0000-4000-8000-000000000011 | 2026-09-08 | 25 €
purchase price | 40000000-0000-4000-8000-000000000015 | 30000000-0000-4000-8000-000000000012 | 2026-11-03 | 132/5 €
purchase price | 40000000-0000-4000-8000-000000000016 | 30000000-0000-4000-8000-000000000013 | 2026-11-17 | 1 €
purchase price | 40000000-0000-4000-8000-000000000017 | 30000000-0000-4000-8000-000000000014 | 2026-11-03 | 12 €
purchase price | 40000000-0000-4000-8000-000000000018 | 30000000-0000-4000-8000-000000000015 | 2026-11-03 | 25 €
purchase price | 40000000-0000-4000-8000-000000000019 | 30000000-0000-4000-8000-000000000016 | 2026-11-03 | 406/25 €
purchase price | 40000000-0000-4000-8000-000000000020 | 30000000-0000-4000-8000-000000000017 | 2026-11-03 | 13 €
purchase price | 40000000-0000-4000-8000-000000000021 | 30000000-0000-4000-8000-000000000006 | 2026-09-04 | 14 €
purchase price | 40000000-0000-4000-8000-000000000022 | 30000000-0000-4000-8000-000000000007 | 2026-09-04 | 139/2 €
purchase price | 40000000-0000-4000-8000-000000000023 | 30000000-0000-4000-8000-000000000004 | 2026-09-08 | 129/10 €
category | 50000000-0000-4000-8000-000000000001 | Tartes et flans | gold | citrus
category | 50000000-0000-4000-8000-000000000002 | Biscuits | amber | cookie
category | 50000000-0000-4000-8000-000000000003 | Choux | copper | croissant
category | 50000000-0000-4000-8000-000000000004 | Entremets | rose | cake-slice
category | 50000000-0000-4000-8000-000000000006 | Boissons | green | tasse-the
category | 50000000-0000-4000-8000-000000000005 | Bases | lavender | layers
category | 50000000-0000-4000-8000-000000000007 | Formules | lavender | cake-slice
recipe | 60000000-0000-4000-8000-000000000001 | Crème pâtissière vanille | 50000000-0000-4000-8000-000000000005 | 9/5 kilogram | -
ingredient | 70000000-0000-4000-8000-000000000101 | 20000000-0000-4000-8000-000000000005 | 1400 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000102 | 20000000-0000-4000-8000-000000000004 | 560 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000103 | 20000000-0000-4000-8000-000000000003 | 200 gram | - | -
step | 80000000-0000-4000-8000-000000000101 | Blanchir les oeufs avec le sucre, puis ajouter la farine tamisée. | 10 | - | - | -
step | 80000000-0000-4000-8000-000000000102 | Cuire en fouettant sans arrêt jusqu'à ébullition, puis une minute de plus. | 10 | - | - | -
step | 80000000-0000-4000-8000-000000000103 | Débarrasser, filmer au contact et refroidir rapidement. | 5 | - | - | -
recipe | 60000000-0000-4000-8000-000000000002 | Pâte sucrée | 50000000-0000-4000-8000-000000000005 | 6/5 kilogram | -
ingredient | 70000000-0000-4000-8000-000000000201 | 20000000-0000-4000-8000-000000000002 | 450 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000202 | 20000000-0000-4000-8000-000000000004 | 300 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000203 | 20000000-0000-4000-8000-000000000005 | 100 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000204 | 20000000-0000-4000-8000-000000000003 | 475 gram | - | -
step | 80000000-0000-4000-8000-000000000201 | Crémer le beurre avec le sucre, ajouter les oeufs, puis la farine sans trop travailler. | 15 | - | - | -
step | 80000000-0000-4000-8000-000000000202 | Fraser la pâte, la filmer et la laisser reposer au froid. | 5 | - | - | 120
recipe | 60000000-0000-4000-8000-000000000003 | Crème citron | 50000000-0000-4000-8000-000000000005 | 3/2 kilogram | -
ingredient | 70000000-0000-4000-8000-000000000301 | 20000000-0000-4000-8000-000000000006 | 10 piece | jus et zestes | 50
nested recipe | 70000000-0000-4000-8000-000000000302 | 60000000-0000-4000-8000-000000000001 | 360 gram
ingredient | 70000000-0000-4000-8000-000000000303 | 20000000-0000-4000-8000-000000000002 | 460 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000304 | 20000000-0000-4000-8000-000000000004 | 400 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000305 | 20000000-0000-4000-8000-000000000005 | 225 gram | - | -
step | 80000000-0000-4000-8000-000000000301 | Zester et presser les citrons. | 10 | - | - | -
step | 80000000-0000-4000-8000-000000000302 | Cuire le jus avec le sucre et les oeufs jusqu'à ce que la crème nappe, puis lisser la crème pâtissière dedans. | 10 | Plaque à induction | 10 | -
step | 80000000-0000-4000-8000-000000000303 | Incorporer le beurre en morceaux au mixeur, filmer au contact et réserver au froid. | 5 | - | - | 120
recipe | 60000000-0000-4000-8000-000000000004 | Meringue italienne | 50000000-0000-4000-8000-000000000005 | 600 gram | -
ingredient | 70000000-0000-4000-8000-000000000401 | 20000000-0000-4000-8000-000000000004 | 500 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000402 | 20000000-0000-4000-8000-000000000005 | 375 gram | - | -
step | 80000000-0000-4000-8000-000000000401 | Cuire le sucre avec un peu d'eau jusqu'à 118 °C. | 10 | Plaque à induction | 10 | -
step | 80000000-0000-4000-8000-000000000402 | Verser le sucre cuit en filet sur les blancs montés, puis fouetter jusqu'à ce qu'elle tiédisse. | 18 | Batteur mélangeur | 15 | -
recipe | 60000000-0000-4000-8000-000000000005 | Tartelette citron meringuée | 50000000-0000-4000-8000-000000000001 | 12 piece | pièces
nested recipe | 70000000-0000-4000-8000-000000000501 | 60000000-0000-4000-8000-000000000003 | 600 gram
nested recipe | 70000000-0000-4000-8000-000000000502 | 60000000-0000-4000-8000-000000000002 | 360 gram
nested recipe | 70000000-0000-4000-8000-000000000503 | 60000000-0000-4000-8000-000000000004 | 300 gram
ingredient | 70000000-0000-4000-8000-000000000504 | 20000000-0000-4000-8000-000000000002 | 20 gram | pour les moules | -
ingredient | 70000000-0000-4000-8000-000000000505 | 20000000-0000-4000-8000-000000000001 | 1 piece | zestes | 60
step | 80000000-0000-4000-8000-000000000501 | Abaisser la pâte sucrée à 2,5 mm entre deux feuilles et la laisser reposer 10 minutes au froid. Détailler douze disques de 10 cm, foncer les cercles de 8 cm en chassant l'air dans les angles, puis araser le bord au couteau. Piquer le fond. | 15 | - | - | -
step | 80000000-0000-4000-8000-000000000502 | Cuire à blanc à 160 °C, four ventilé, sur plaque perforée, jusqu'à une couleur blonde uniforme. Décercler à la sortie du four et laisser refroidir sur grille. | - | Four ventilé | 25 | -
step | 80000000-0000-4000-8000-000000000503 | Détendre la crème citron au fouet pour la lisser. Garnir chaque fond à ras bord à la poche, puis lisser à la spatule coudée. | 10 | - | - | -
step | 80000000-0000-4000-8000-000000000504 | Laisser prendre au froid, à 4 °C, sans couvrir, pour que la surface croûte légèrement. | - | - | - | 120
step | 80000000-0000-4000-8000-000000000505 | Pocher la meringue italienne en flammes serrées à la douille Saint-Honoré, en partant du bord. Colorer au chalumeau en gardant la flamme en mouvement. | 15 | - | - | -
step | 80000000-0000-4000-8000-000000000506 | Au moment de servir, zester le citron vert à la râpe fine au-dessus de chaque tartelette. | - | - | - | -
recipe | 60000000-0000-4000-8000-000000000006 | Flan vanille | 50000000-0000-4000-8000-000000000001 | 8 piece | parts
nested recipe | 70000000-0000-4000-8000-000000000601 | 60000000-0000-4000-8000-000000000001 | 720 gram
ingredient | 70000000-0000-4000-8000-000000000602 | 20000000-0000-4000-8000-000000000005 | 410 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000603 | 20000000-0000-4000-8000-000000000004 | 100 gram | - | -
step | 80000000-0000-4000-8000-000000000601 | Détendre la crème pâtissière au fouet avec les oeufs et le sucre, puis garnir le cercle chemisé. | 10 | - | - | -
step | 80000000-0000-4000-8000-000000000602 | Cuire à 170 °C, four ventilé, jusqu'à ce que le dessus soit bien coloré. | - | Four ventilé | 50 | -
step | 80000000-0000-4000-8000-000000000603 | Laisser refroidir, puis réserver au froid avant de découper. | - | - | - | 240
recipe | 60000000-0000-4000-8000-000000000007 | Cookie chocolat | 50000000-0000-4000-8000-000000000002 | 24 piece | pièces
ingredient | 70000000-0000-4000-8000-000000000701 | 20000000-0000-4000-8000-000000000002 | 330 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000702 | 20000000-0000-4000-8000-000000000004 | 200 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000703 | 20000000-0000-4000-8000-000000000003 | 400 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000704 | 20000000-0000-4000-8000-000000000005 | 200 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000705 | 20000000-0000-4000-8000-000000000007 | 350 gram | - | -
step | 80000000-0000-4000-8000-000000000701 | Crémer le beurre avec le sucre, ajouter les oeufs, la farine, puis le chocolat concassé. | 15 | - | - | -
step | 80000000-0000-4000-8000-000000000702 | Bouler la pâte en pièces de 75 g sur les plaques. | 12 | - | - | -
step | 80000000-0000-4000-8000-000000000703 | Cuire à 175 °C, four ventilé, en gardant le coeur moelleux. | - | Four ventilé | 12 | -
recipe | 60000000-0000-4000-8000-000000000008 | Financier | 50000000-0000-4000-8000-000000000002 | 30 piece | pièces
ingredient | 70000000-0000-4000-8000-000000000801 | 20000000-0000-4000-8000-000000000002 | 500 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000802 | 20000000-0000-4000-8000-000000000004 | 560 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000803 | 20000000-0000-4000-8000-000000000003 | 200 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000804 | 20000000-0000-4000-8000-000000000005 | 600 gram | - | -
step | 80000000-0000-4000-8000-000000000801 | Cuire le beurre noisette, puis le verser tiède sur le sucre, la farine et les oeufs mélangés. | 12 | - | - | -
step | 80000000-0000-4000-8000-000000000802 | Garnir les moules à la poche. | 14 | - | - | -
step | 80000000-0000-4000-8000-000000000803 | Cuire à 180 °C, four ventilé, jusqu'à ce que les bords dorent. | - | Four ventilé | 15 | -
recipe | 60000000-0000-4000-8000-000000000009 | Paris-brest individuel | 50000000-0000-4000-8000-000000000003 | 10 piece | pièces
nested recipe | 70000000-0000-4000-8000-000000000901 | 60000000-0000-4000-8000-000000000001 | 360 gram
ingredient | 70000000-0000-4000-8000-000000000902 | 20000000-0000-4000-8000-000000000002 | 450 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000903 | 20000000-0000-4000-8000-000000000003 | 200 gram | - | -
ingredient | 70000000-0000-4000-8000-000000000904 | 20000000-0000-4000-8000-000000000005 | 850 gram | - | -
step | 80000000-0000-4000-8000-000000000901 | Porter le beurre à ébullition avec l'eau, dessécher la farine, puis incorporer les oeufs. | 15 | - | - | -
step | 80000000-0000-4000-8000-000000000902 | Pocher dix couronnes et les cuire à 170 °C, four ventilé, sans ouvrir la porte. | 10 | Four ventilé | 40 | -
step | 80000000-0000-4000-8000-000000000903 | Couper les couronnes refroidies et les garnir de crème pâtissière. | 8 | - | - | -
recipe | 60000000-0000-4000-8000-000000000010 | Entremets framboise | 50000000-0000-4000-8000-000000000004 | 2 piece | entremets
ingredient | 70000000-0000-4000-8000-000000001001 | 20000000-0000-4000-8000-000000000007 | 980 gram | - | -
ingredient | 70000000-0000-4000-8000-000000001002 | 20000000-0000-4000-8000-000000000004 | 320 gram | - | -
ingredient | 70000000-0000-4000-8000-000000001003 | 20000000-0000-4000-8000-000000000003 | 200 gram | - | -
ingredient | 70000000-0000-4000-8000-000000001004 | 20000000-0000-4000-8000-000000000005 | 800 gram | - | -
ingredient | 70000000-0000-4000-8000-000000001005 | 20000000-0000-4000-8000-000000000010 | 400 gram | - | -
step | 80000000-0000-4000-8000-000000001001 | Mixer la purée de framboise avec le sucre, chauffer à 40 °C et incorporer la gélatine. | 15 | - | - | -
step | 80000000-0000-4000-8000-000000001002 | Monter les oeufs avec le sucre, puis incorporer la farine et le chocolat fondu. | 15 | - | - | -
step | 80000000-0000-4000-8000-000000001003 | Cuire le biscuit au four à sole, 35 min à 170 °C. | - | Four à sole | 35 | -
recipe | 60000000-0000-4000-8000-000000000011 | Thé vert sencha | 50000000-0000-4000-8000-000000000006 | 1 piece | tasse
ingredient | 70000000-0000-4000-8000-000000001101 | 20000000-0000-4000-8000-000000000009 | 4 gram | - | -
ingredient | 70000000-0000-4000-8000-000000001102 | 20000000-0000-4000-8000-000000000004 | 5 gram | 1 morceau | -
ingredient | 70000000-0000-4000-8000-000000001103 | 20000000-0000-4000-8000-000000000013 | 20 millilitre | - | - | on demand
step | 80000000-0000-4000-8000-000000001101 | Chauffer l'eau à 80 °C, pas plus, pour ne pas brûler les feuilles. | - | Bouilloire | 2 | -
step | 80000000-0000-4000-8000-000000001102 | Infuser 3 minutes dans la théière, retirer les feuilles et servir avec le sucre à part. | 1 | - | - | 3
recipe | 60000000-0000-4000-8000-000000000012 | Café crème | 50000000-0000-4000-8000-000000000006 | 1 piece | tasse
ingredient | 70000000-0000-4000-8000-000000001201 | 20000000-0000-4000-8000-000000000015 | 8 gram | - | -
ingredient | 70000000-0000-4000-8000-000000001202 | 20000000-0000-4000-8000-000000000013 | 120 millilitre | - | -
step | 80000000-0000-4000-8000-000000001201 | Chauffer le lait sans le faire bouillir. | - | Plaque à induction | 3 | -
step | 80000000-0000-4000-8000-000000001202 | Moudre et passer le café, puis verser le lait chaud dessus. | 1 | - | - | -
recipe | 60000000-0000-4000-8000-000000000013 | Chocolat chaud | 50000000-0000-4000-8000-000000000006 | 1 piece | tasse
ingredient | 70000000-0000-4000-8000-000000001301 | 20000000-0000-4000-8000-000000000016 | 25 gram | - | -
ingredient | 70000000-0000-4000-8000-000000001302 | 20000000-0000-4000-8000-000000000013 | 200 millilitre | - | -
step | 80000000-0000-4000-8000-000000001301 | Chauffer le lait avec le chocolat en fouettant, sans le faire bouillir. | 1 | Plaque à induction | 4 | -
step | 80000000-0000-4000-8000-000000001302 | Faire mousser au fouet et servir aussitôt. | 1 | - | - | -
recipe | 60000000-0000-4000-8000-000000000014 | Matcha latte | 50000000-0000-4000-8000-000000000006 | 1 piece | tasse
ingredient | 70000000-0000-4000-8000-000000001401 | 20000000-0000-4000-8000-000000000017 | 3 gram | - | -
ingredient | 70000000-0000-4000-8000-000000001402 | 20000000-0000-4000-8000-000000000013 | 200 millilitre | - | -
step | 80000000-0000-4000-8000-000000001401 | Chauffer le lait à 70 °C. | - | Plaque à induction | 3 | -
step | 80000000-0000-4000-8000-000000001402 | Fouetter le matcha avec un peu d'eau chaude, puis verser le lait et faire mousser. | 2 | - | - | -
recipe | 60000000-0000-4000-8000-000000000015 | Formule brunch | 50000000-0000-4000-8000-000000000007 | 1 piece | personne
nested recipe | 70000000-0000-4000-8000-000000001501 | 60000000-0000-4000-8000-000000000005 | 1 piece
nested recipe | 70000000-0000-4000-8000-000000001502 | 60000000-0000-4000-8000-000000000012 | 1 piece
nested recipe | 70000000-0000-4000-8000-000000001503 | 60000000-0000-4000-8000-000000000008 | 2 piece
step | 80000000-0000-4000-8000-000000001501 | Dresser la tartelette et les deux financiers sur l'assiette, servir le café crème à part. | 2 | - | - | -
"#;

/// The set written as `THE_TYPESCRIPT_SET` writes it.
fn written(data: &ExampleData) -> Vec<String> {
    fn or_none<T: ToString>(value: Option<T>) -> String {
        value.map_or_else(|| "-".to_string(), |value| value.to_string())
    }
    let quantity = |q: &Quantity| format!("{} {}", q.value(), q.unit().name());
    let mut lines = vec![
        format!("venue | {} | {}", data.venue.name, data.venue.time_zone),
        format!("today | {}", data.today),
    ];
    for supplier in &data.suppliers {
        lines.push(format!(
            "supplier | {} | {} | {}",
            supplier.id,
            supplier.name,
            or_none(supplier.note)
        ));
    }
    for article in &data.articles {
        lines.push(format!(
            "article | {} | {} | {} | {} | {}",
            article.id,
            article.name,
            article.r#type.key(),
            article.unit.name(),
            or_none(article.piece_weight.as_ref().map(quantity))
        ));
    }
    for offer in &data.offers {
        lines.push(format!(
            "offer | {} | {} | {} | {} | {} | {}",
            offer.id,
            offer.article_id,
            offer.supplier_id,
            quantity(&offer.pack_size),
            offer.pack_name,
            if offer.is_preferred {
                "preferred"
            } else {
                "not preferred"
            }
        ));
    }
    for price in &data.purchase_prices {
        lines.push(format!(
            "purchase price | {} | {} | {} | {} €",
            price.id,
            price.offer_id,
            price.date,
            price.amount.euros()
        ));
    }
    for category in &data.categories {
        lines.push(format!(
            "category | {} | {} | {} | {}",
            category.id,
            category.name,
            category.colour.key(),
            category.icon.key()
        ));
    }
    for recipe in &data.recipes {
        lines.push(format!(
            "recipe | {} | {} | {} | {} | {}",
            recipe.id,
            recipe.name,
            recipe.category_id,
            quantity(&recipe.r#yield.quantity),
            or_none(recipe.r#yield.noun)
        ));
        for component in &recipe.components {
            lines.push(match component {
                ExampleComponent::Ingredient(ingredient) => format!(
                    "ingredient | {} | {} | {} | {} | {}{}",
                    ingredient.id,
                    ingredient.article_id,
                    quantity(&ingredient.quantity),
                    or_none(ingredient.note),
                    or_none(ingredient.loss.as_ref()),
                    if ingredient.on_demand {
                        " | on demand"
                    } else {
                        ""
                    }
                ),
                ExampleComponent::Recipe(nested) => format!(
                    "nested recipe | {} | {} | {}",
                    nested.id,
                    nested.nested_recipe_id,
                    quantity(&nested.quantity)
                ),
            });
        }
        for step in &recipe.steps {
            lines.push(format!(
                "step | {} | {} | {} | {} | {} | {}",
                step.id,
                step.text,
                or_none(step.working_time),
                or_none(step.appliance),
                or_none(step.appliance_time),
                or_none(step.resting_time)
            ));
        }
    }
    lines
}

#[test]
fn the_set_holds_what_the_typescript_set_holds_with_the_changes_of_m2_the_same_identifiers_names_and_figures()
 {
    let expected: Vec<&str> = THE_TYPESCRIPT_SET.trim().lines().collect();

    assert_eq!(written(&example_data()), expected);
}

// How the tests read the set: what a person reads of it on a screen, found by name.

const CENTS_IN_A_EURO: i32 = 100;

/// An amount as a French screen shows it, such as `0,77 €`.
fn shown(amount: &Amount) -> String {
    let cents = amount.rounded_to_cents();
    let hundred = BigInt::from(CENTS_IN_A_EURO);
    format!(
        "{},{:0>2} €",
        &cents / &hundred,
        (&cents % &hundred).to_string()
    )
}

/// The ratio an example writes, such as `ratio("1,2")`.
fn ratio(text: &str) -> Ratio {
    Ratio::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn found<'set, T>(value: Option<&'set T>, what: &str) -> &'set T {
    value.unwrap_or_else(|| panic!("the example data has no {what}"))
}

fn article_named<'set>(data: &'set ExampleData, name: &str) -> &'set ExampleArticle {
    found(
        data.articles.iter().find(|article| article.name == name),
        &format!("article {name}"),
    )
}

fn recipe_named<'set>(data: &'set ExampleData, name: &str) -> &'set ExampleRecipe {
    found(
        data.recipes.iter().find(|recipe| recipe.name == name),
        &format!("recipe {name}"),
    )
}

fn name_of(data: &ExampleData, id: Uuid) -> &'static str {
    let names = data
        .suppliers
        .iter()
        .map(|s| (s.id, s.name))
        .chain(data.articles.iter().map(|a| (a.id, a.name)))
        .chain(data.recipes.iter().map(|r| (r.id, r.name)))
        .chain(data.categories.iter().map(|c| (c.id, c.name)));
    names
        .into_iter()
        .find_map(|(object, name)| (object == id).then_some(name))
        .unwrap_or_else(|| panic!("the example data has no object {id}"))
}

/// The name of what a component is a quantity of: its article or its nested recipe.
fn component_name(data: &ExampleData, component: &ExampleComponent) -> &'static str {
    match component {
        ExampleComponent::Ingredient(ingredient) => name_of(data, ingredient.article_id),
        ExampleComponent::Recipe(nested) => name_of(data, nested.nested_recipe_id),
    }
}

fn offers_of(data: &ExampleData, article_id: Uuid) -> Vec<&ExampleOffer> {
    data.offers
        .iter()
        .filter(|offer| offer.article_id == article_id)
        .collect()
}

fn prices_of(data: &ExampleData, offer_id: Uuid) -> Vec<&ExamplePurchasePrice> {
    data.purchase_prices
        .iter()
        .filter(|price| price.offer_id == offer_id)
        .collect()
}

/// The current price of an offer: the latest dated on the set's today or before.
fn current_price_of<'set>(
    data: &'set ExampleData,
    offer: &ExampleOffer,
) -> Option<&'set ExamplePurchasePrice> {
    prices_of(data, offer.id)
        .into_iter()
        .filter(|price| price.date.compare(&data.today) != Sign::Positive)
        .max_by(|first, second| first.date.compare(&second.date).into())
}

fn preferred_offer_of(data: &ExampleData, article_id: Uuid) -> Option<&ExampleOffer> {
    offers_of(data, article_id)
        .into_iter()
        .find(|offer| offer.is_preferred)
}

/// What one unit costs at the current price of an offer.
fn unit_price_of(data: &ExampleData, offer: &ExampleOffer) -> Option<UnitPrice> {
    let price = current_price_of(data, offer)?;
    Some(
        UnitPrice::of(&price.amount, &offer.pack_size)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
    )
}

/// The unit a screen writes a unit price per: the kilogram for a mass, the litre for a volume.
fn reference_unit_of(unit: Unit) -> Unit {
    match unit {
        Unit::Gram | Unit::Kilogram => Unit::Kilogram,
        Unit::Millilitre | Unit::Litre => Unit::Litre,
        Unit::Piece => Unit::Piece,
    }
}

/// The amount of one of a unit price's unit as a screen gives it: per kilogram for a mass, per
/// litre for a volume.
fn per_unit_shown(unit_price: &UnitPrice) -> Amount {
    let unit = reference_unit_of(unit_price.unit());
    unit_price
        .amount_for(&Quantity::of(1, unit), None)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// A unit price, per kilogram for a mass, as a screen of Achats shows it: `9,40 € / kg`.
fn shown_per_unit(unit_price: &UnitPrice) -> String {
    let unit = match reference_unit_of(unit_price.unit()) {
        Unit::Kilogram => "kg",
        Unit::Litre => "l",
        _ => "pièce",
    };
    format!("{} / {unit}", shown(&per_unit_shown(unit_price)))
}

fn case_of<'cases>(cases: &'cases [ReferenceCase], recipe: &str) -> &'cases ReferenceCase {
    found(
        cases.iter().find(|case| case.recipe == recipe),
        &format!("reference case of {recipe}"),
    )
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

// The figures of the mockups of M1 (mockups/m1.html), copied by hand.

/// Achats, Articles: name, type, then the supplier, the pack, the unit price and the day it
/// counts from of the preferred offer.
type ArticleOfTheMockup = (
    &'static str,
    &'static str,
    Option<(&'static str, &'static str, &'static str, &'static str)>,
);
const ARTICLES_OF_THE_MOCKUP: [ArticleOfTheMockup; 17] = [
    (
        "Citron vert",
        "ingredient",
        Some(("Primeur exemple", "filet", "2,00 € / kg", "2026-11-17")),
    ),
    (
        "Beurre doux 82 %",
        "ingredient",
        Some(("Laiterie exemple", "plaque", "9,40 € / kg", "2026-11-12")),
    ),
    (
        "Farine T55",
        "ingredient",
        Some(("Minoterie exemple", "sac", "0,92 € / kg", "2026-11-03")),
    ),
    (
        "Sucre semoule",
        "ingredient",
        Some(("Grossiste exemple", "sac", "1,35 € / kg", "2026-11-03")),
    ),
    (
        "Oeufs entiers liquides",
        "ingredient",
        Some(("Grossiste exemple", "bidon", "4,60 € / kg", "2026-10-20")),
    ),
    (
        "Citron jaune",
        "ingredient",
        Some(("Primeur exemple", "cagette", "3,20 € / kg", "2026-11-17")),
    ),
    (
        "Chocolat noir 64 %",
        "ingredient",
        Some(("Chocolatier exemple", "sac", "14,80 € / kg", "2026-10-02")),
    ),
    (
        "Boîte à tartelette",
        "packaging",
        Some(("Emballages exemple", "lot", "0,28 € / pièce", "2026-09-08")),
    ),
    (
        "Thé vert en vrac",
        "resold_as_it_is",
        Some(("Grossiste exemple", "sachet", "38,00 € / kg", "2026-09-08")),
    ),
    ("Purée de framboise", "ingredient", None),
    (
        "Sachet kraft",
        "packaging",
        Some(("Emballages exemple", "lot", "0,05 € / pièce", "2026-09-08")),
    ),
    (
        "Limonade 33 cl",
        "resold_as_it_is",
        Some(("Grossiste exemple", "pack", "1,10 € / pièce", "2026-11-03")),
    ),
    (
        "Lait entier",
        "ingredient",
        Some(("Laiterie exemple", "brique", "1,00 € / l", "2026-11-17")),
    ),
    (
        "Gobelet à emporter",
        "packaging",
        Some(("Emballages exemple", "lot", "0,12 € / pièce", "2026-11-03")),
    ),
    (
        "Café en grains",
        "ingredient",
        Some(("Grossiste exemple", "sachet", "25,00 € / kg", "2026-11-03")),
    ),
    (
        "Chocolat en poudre",
        "ingredient",
        Some(("Chocolatier exemple", "sac", "16,24 € / kg", "2026-11-03")),
    ),
    (
        "Thé matcha",
        "ingredient",
        Some(("Grossiste exemple", "boîte", "130,00 € / kg", "2026-11-03")),
    ),
];

/// Achats, Fournisseurs: name, note and number of offers.
const SUPPLIERS_OF_THE_MOCKUP: [(&str, Option<&str>, usize); 6] = [
    (
        "Grossiste exemple",
        Some("Livraison le mardi et le vendredi"),
        7,
    ),
    ("Laiterie exemple", Some("Minimum de commande : 60 €"), 2),
    ("Minoterie exemple", None, 1),
    ("Primeur exemple", Some("Au marché, le jeudi"), 2),
    ("Chocolatier exemple", None, 2),
    ("Emballages exemple", None, 3),
];

/// Recettes: the categories in their order, with their colour and their icon, Formules last
/// (CPT-27.19).
const CATEGORIES_OF_THE_MOCKUP: [(&str, &str, &str); 7] = [
    ("Tartes et flans", "gold", "citrus"),
    ("Biscuits", "amber", "cookie"),
    ("Choux", "copper", "croissant"),
    ("Entremets", "rose", "cake-slice"),
    ("Boissons", "green", "tasse-the"),
    ("Bases", "lavender", "layers"),
    ("Formules", "lavender", "cake-slice"),
];

/// Recettes: name, category, yield, noun of a piece, material cost per unit as a tile shows it, the
/// tart complete since its citron vert has an offer (CPT-14.9).
type RecipeOfTheMockup = (
    &'static str,
    &'static str,
    &'static str,
    Unit,
    Option<&'static str>,
    &'static str,
);
const RECIPES_OF_THE_MOCKUP: [RecipeOfTheMockup; 15] = [
    (
        "Tartelette citron meringuée",
        "Tartes et flans",
        "12",
        Unit::Piece,
        Some("pièces"),
        "0,80 €",
    ),
    (
        "Flan vanille",
        "Tartes et flans",
        "8",
        Unit::Piece,
        Some("parts"),
        "0,62 €",
    ),
    (
        "Cookie chocolat",
        "Biscuits",
        "24",
        Unit::Piece,
        Some("pièces"),
        "0,41 €",
    ),
    (
        "Financier",
        "Biscuits",
        "30",
        Unit::Piece,
        Some("pièces"),
        "0,28 €",
    ),
    (
        "Paris-brest individuel",
        "Choux",
        "10",
        Unit::Piece,
        Some("pièces"),
        "0,98 €",
    ),
    (
        "Entremets framboise",
        "Entremets",
        "2",
        Unit::Piece,
        Some("entremets"),
        "9,40 €",
    ),
    (
        "Pâte sucrée",
        "Bases",
        "1,2",
        Unit::Kilogram,
        None,
        "4,61 €",
    ),
    (
        "Crème citron",
        "Bases",
        "1,5",
        Unit::Kilogram,
        None,
        "10,25 €",
    ),
    (
        "Meringue italienne",
        "Bases",
        "600",
        Unit::Gram,
        None,
        "4,00 €",
    ),
    (
        "Crème pâtissière vanille",
        "Bases",
        "1,8",
        Unit::Kilogram,
        None,
        "4,10 €",
    ),
    (
        "Thé vert sencha",
        "Boissons",
        "1",
        Unit::Piece,
        Some("tasse"),
        "0,16 €",
    ),
    (
        "Café crème",
        "Boissons",
        "1",
        Unit::Piece,
        Some("tasse"),
        "0,32 €",
    ),
    (
        "Chocolat chaud",
        "Boissons",
        "1",
        Unit::Piece,
        Some("tasse"),
        "0,61 €",
    ),
    (
        "Matcha latte",
        "Boissons",
        "1",
        Unit::Piece,
        Some("tasse"),
        "0,59 €",
    ),
    (
        "Formule brunch",
        "Formules",
        "1",
        Unit::Piece,
        Some("personne"),
        "1,68 €",
    ),
];

/// The tart in editing and on its technical sheet: its components (name, quantity and unit, note,
/// loss), then the times of its steps (working, appliance, appliance time, resting).
type ComponentOfTheTart = (&'static str, u32, Unit, Option<&'static str>, Option<u32>);
const COMPONENTS_OF_THE_TART: [ComponentOfTheTart; 5] = [
    ("Crème citron", 600, Unit::Gram, None, None),
    ("Pâte sucrée", 360, Unit::Gram, None, None),
    ("Meringue italienne", 300, Unit::Gram, None, None),
    (
        "Beurre doux 82 %",
        20,
        Unit::Gram,
        Some("pour les moules"),
        None,
    ),
    ("Citron vert", 1, Unit::Piece, Some("zestes"), Some(60)),
];
type TimesOfAStep = (Option<i64>, Option<&'static str>, Option<i64>, Option<i64>);
const TIMES_OF_THE_TART_STEPS: [TimesOfAStep; 6] = [
    (Some(15), None, None, None),
    (None, Some("Four ventilé"), Some(25), None),
    (Some(10), None, None, None),
    (None, None, None, Some(120)),
    (Some(15), None, None, None),
    (None, None, None, None),
];

// CPT-05.5 AC1: the set holds the recipes, articles and suppliers of the mockups.

#[test]
fn holds_the_seventeen_articles_each_with_its_preferred_offer_and_its_current_price() {
    let data = example_data();
    let read: Vec<Vec<String>> = data
        .articles
        .iter()
        .map(|article| {
            let offer_read = preferred_offer_of(&data, article.id).and_then(|offer| {
                Some(vec![
                    name_of(&data, offer.supplier_id).to_string(),
                    offer.pack_name.to_string(),
                    shown_per_unit(&unit_price_of(&data, offer)?),
                    current_price_of(&data, offer)?.date.to_string(),
                ])
            });
            [article.name.to_string(), article.r#type.key().to_string()]
                .into_iter()
                .chain(offer_read.unwrap_or_default())
                .collect()
        })
        .collect();
    let expected: Vec<Vec<String>> = ARTICLES_OF_THE_MOCKUP
        .iter()
        .map(|(name, r#type, offer)| {
            [*name, *r#type]
                .into_iter()
                .chain(
                    offer
                        .map(|(supplier, pack, price, day)| [supplier, pack, price, day])
                        .into_iter()
                        .flatten(),
                )
                .map(str::to_string)
                .collect()
        })
        .collect();

    assert_eq!(read, expected);
}

#[test]
fn holds_the_six_suppliers_with_their_notes_and_their_offers() {
    let data = example_data();
    let read: Vec<(&str, Option<&str>, usize)> = data
        .suppliers
        .iter()
        .map(|supplier| {
            let offers = data
                .offers
                .iter()
                .filter(|offer| offer.supplier_id == supplier.id)
                .count();
            (supplier.name, supplier.note, offers)
        })
        .collect();

    assert_eq!(read, SUPPLIERS_OF_THE_MOCKUP);
}

#[test]
fn holds_the_butter_of_the_mockup_two_offers_three_dated_prices_six_recipes() {
    let data = example_data();
    let butter = article_named(&data, "Beurre doux 82 %");
    let offers = offers_of(&data, butter.id);
    let using_it = data
        .recipes
        .iter()
        .filter(|recipe| {
            recipe.components.iter().any(|component| {
                matches!(component, ExampleComponent::Ingredient(ingredient) if ingredient.article_id == butter.id)
            })
        })
        .count();
    let [laiterie, grossiste] = offers.as_slice() else {
        panic!("the butter has {} offers, not two", offers.len());
    };
    let prices: Vec<(String, String)> = prices_of(&data, laiterie.id)
        .iter()
        .map(|price| (price.date.to_string(), shown(&price.amount)))
        .collect();

    assert_eq!(
        prices,
        [
            ("2026-09-04", "8,95 €"),
            ("2026-10-02", "9,10 €"),
            ("2026-11-12", "9,40 €"),
        ]
        .map(|(date, amount)| (date.to_string(), amount.to_string()))
    );
    assert_eq!(
        unit_price_of(&data, grossiste).map(|unit_price| shown_per_unit(&unit_price)),
        Some("8,90 € / kg".to_string())
    );
    assert_eq!(using_it, 6);
}

// CPT-15.5 AC1: the earlier prices the supplier report draws, appended after the others, change no
// current price.

/// The prices the set held before CPT-15.5, counted from 1: those it added come after them.
const PRICES_BEFORE_M3: usize = 20;

#[test]
fn cpt_15_5_ac1_holds_23_prices_the_three_earlier_ones_of_the_report_among_them_and_every_current_price_as_it_was()
 {
    let data = example_data();
    let added: Vec<(Uuid, &str, String, String)> = data
        .purchase_prices
        .iter()
        .skip(PRICES_BEFORE_M3)
        .map(|price| {
            let offer = found(
                data.offers.iter().find(|offer| offer.id == price.offer_id),
                "offer of a price",
            );
            (
                price.id,
                name_of(&data, offer.article_id),
                price.date.to_string(),
                shown_per_unit(
                    &UnitPrice::of(&price.amount, &offer.pack_size)
                        .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
                ),
            )
        })
        .collect();
    let without_them = ExampleData {
        purchase_prices: data
            .purchase_prices
            .iter()
            .take(PRICES_BEFORE_M3)
            .cloned()
            .collect(),
        ..example_data()
    };
    let current_of = |set: &ExampleData| -> Vec<(Uuid, Option<Uuid>)> {
        set.offers
            .iter()
            .map(|offer| (offer.id, current_price_of(set, offer).map(|price| price.id)))
            .collect()
    };

    assert_eq!(data.purchase_prices.len(), 23);
    assert_eq!(
        added,
        [
            (21, "Citron jaune", "2026-09-04", "2,80 € / kg"),
            (22, "Chocolat noir 64 %", "2026-09-04", "13,90 € / kg"),
            (23, "Sucre semoule", "2026-09-08", "1,29 € / kg"),
        ]
        .map(|(count, article, date, per_unit)| (
            comptoir_example_data::purchase_price_id(count),
            article,
            date.to_string(),
            per_unit.to_string()
        ))
    );
    assert_eq!(data.today, day("2026-11-30"));
    assert_eq!(current_of(&data), current_of(&without_them));
    assert!(
        current_of(&data)
            .iter()
            .all(|(_, current)| current.is_some()),
        "an offer of the set has no current price"
    );
}

#[test]
fn holds_a_price_that_waits_dated_after_the_sets_today_which_no_current_price_takes() {
    let data = example_data();
    let waiting: Vec<&ExamplePurchasePrice> = data
        .purchase_prices
        .iter()
        .filter(|price| price.date.compare(&data.today) == Sign::Positive)
        .collect();
    let current: Vec<&ExamplePurchasePrice> = data
        .offers
        .iter()
        .filter_map(|offer| current_price_of(&data, offer))
        .collect();

    assert!(!waiting.is_empty(), "no price waits");
    assert_eq!(
        current
            .iter()
            .filter(|price| waiting.contains(price))
            .collect::<Vec<_>>(),
        Vec::<&&ExamplePurchasePrice>::new()
    );
}

#[test]
fn holds_the_seven_categories_in_the_order_of_the_list_of_recipes() {
    let read: Vec<(&str, &str, &str)> = example_data()
        .categories
        .iter()
        .map(|category| (category.name, category.colour.key(), category.icon.key()))
        .collect();

    assert_eq!(read, CATEGORIES_OF_THE_MOCKUP);
}

#[test]
fn holds_each_recipe_of_the_mockup_in_its_category_of_the_yield_and_the_material_cost_of_its_tile()
{
    let data = example_data();
    let cases = reference_cases();
    for (name, category, quantity, unit, noun, cost) in RECIPES_OF_THE_MOCKUP {
        let recipe = recipe_named(&data, name);
        let reference = case_of(&cases, name);

        assert_eq!(
            (
                name_of(&data, recipe.category_id),
                &recipe.r#yield.quantity,
                recipe.r#yield.noun
            ),
            (category, &Quantity::of(ratio(quantity), unit), noun),
            "{name}"
        );
        assert_eq!(shown(&reference.per_unit.amount), cost, "{name}");
    }
}

#[test]
fn holds_fifteen_recipes_and_no_other() {
    let mut names: Vec<&str> = example_data().recipes.iter().map(|r| r.name).collect();
    let mut expected: Vec<&str> = RECIPES_OF_THE_MOCKUP.iter().map(|r| r.0).collect();
    names.sort_unstable();
    expected.sort_unstable();

    assert_eq!(names, expected);
}

#[test]
fn holds_the_tart_as_its_page_shows_it_9_60_euros_the_batch() {
    let data = example_data();
    let tart = recipe_named(&data, "Tartelette citron meringuée");
    let components: Vec<(&str, Quantity, Option<&str>, Option<Ratio>)> = tart
        .components
        .iter()
        .map(|component| {
            let (note, loss) = match component {
                ExampleComponent::Ingredient(ingredient) => {
                    (ingredient.note, ingredient.loss.clone())
                }
                ExampleComponent::Recipe(_) => (None, None),
            };
            (
                component_name(&data, component),
                component.quantity().clone(),
                note,
                loss,
            )
        })
        .collect();
    let times: Vec<TimesOfAStep> = tart
        .steps
        .iter()
        .map(|step| {
            (
                step.working_time,
                step.appliance,
                step.appliance_time,
                step.resting_time,
            )
        })
        .collect();
    let expected: Vec<(&str, Quantity, Option<&str>, Option<Ratio>)> = COMPONENTS_OF_THE_TART
        .iter()
        .map(|&(name, value, unit, note, loss)| {
            (name, Quantity::of(value, unit), note, loss.map(Ratio::from))
        })
        .collect();

    assert_eq!(components, expected);
    assert_eq!(times, TIMES_OF_THE_TART_STEPS);
    assert_eq!(
        shown(&case_of(&reference_cases(), tart.name).total),
        "9,60 €"
    );
}

// CPT-05.5 AC2: the reference cases give their recipe, lines and total, from the set.

/// A unit price as the file writes it: per kilogram for a mass, per litre for a volume, per piece
/// for pieces.
fn as_written(unit_price: &UnitPrice) -> UnitPrice {
    let one = Quantity::of(1, reference_unit_of(unit_price.unit()));
    UnitPrice::of(&per_unit_shown(unit_price), &one)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// What the set says a line costs per unit: its article's current price, or its nested recipe's
/// cost.
fn unit_price_in_the_set(
    data: &ExampleData,
    cases: &[ReferenceCase],
    component: &ExampleComponent,
) -> Option<UnitPrice> {
    match component {
        ExampleComponent::Recipe(nested) => {
            let case = case_of(cases, name_of(data, nested.nested_recipe_id));
            let unit_price = UnitPrice::of(&case.total, &case.r#yield)
                .unwrap_or_else(|refusal| panic!("{}", refusal.message));
            Some(as_written(&unit_price))
        }
        ExampleComponent::Ingredient(ingredient) => {
            let offer = preferred_offer_of(data, ingredient.article_id)?;
            unit_price_of(data, offer).map(|unit_price| as_written(&unit_price))
        }
    }
}

const HUNDRED: i32 = 100;

/// The line as the set gives it: the component, its quantity and its loss, what is bought, its
/// unit price; its cost is left for `cost_of`.
fn line_of_the_set(
    data: &ExampleData,
    cases: &[ReferenceCase],
    component: &ExampleComponent,
) -> ReferenceLine {
    let (loss, on_demand) = match component {
        ExampleComponent::Ingredient(ingredient) => (ingredient.loss.clone(), ingredient.on_demand),
        ExampleComponent::Recipe(_) => (None, false),
    };
    let hundred = Ratio::from(HUNDRED);
    let kept = hundred.minus(loss.as_ref().unwrap_or(&Ratio::zero()));
    let bought = component.quantity().times(
        &hundred
            .divided_by(&kept)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
    );
    let piece_weight = match component {
        ExampleComponent::Ingredient(_) => article_named(data, component_name(data, component))
            .piece_weight
            .clone(),
        ExampleComponent::Recipe(_) => None,
    };
    let converted = piece_weight
        .filter(|_| bought.unit() == Unit::Piece)
        .map(|weight| weight.times(bought.value()));
    ReferenceLine {
        component: component_name(data, component).to_string(),
        quantity: component.quantity().clone(),
        loss,
        bought,
        converted,
        unit_price: unit_price_in_the_set(data, cases, component),
        cost: None,
        on_demand,
    }
}

fn cost_of(line: &ReferenceLine) -> Option<Amount> {
    let unit_price = line.unit_price.as_ref()?;
    let quantity = line.converted.as_ref().unwrap_or(&line.bought);
    Some(
        unit_price
            .amount_for(quantity, None)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
    )
}

#[test]
fn writes_one_case_per_recipe_of_the_set_each_naming_a_recipe_of_the_set() {
    let mut named: Vec<String> = reference_cases().into_iter().map(|c| c.recipe).collect();
    let mut recipes: Vec<String> = example_data()
        .recipes
        .iter()
        .map(|recipe| recipe.name.to_string())
        .collect();
    named.sort_unstable();
    recipes.sort_unstable();

    assert_eq!(named, recipes);
}

#[test]
fn writes_the_case_of_each_recipe_line_by_line_from_the_set() {
    let data = example_data();
    let cases = reference_cases();
    for recipe in &data.recipes {
        let reference = case_of(&cases, recipe.name);
        let written: Vec<ReferenceLine> = reference
            .lines
            .iter()
            .map(|line| ReferenceLine {
                cost: None,
                ..line.clone()
            })
            .collect();
        let from_the_set: Vec<ReferenceLine> = recipe
            .components
            .iter()
            .map(|component| line_of_the_set(&data, &cases, component))
            .collect();
        let costs: Vec<Option<Amount>> = reference.lines.iter().map(|l| l.cost.clone()).collect();
        let costs_of_the_lines: Vec<Option<Amount>> = reference.lines.iter().map(cost_of).collect();

        assert_eq!(
            reference.r#yield, recipe.r#yield.quantity,
            "{}",
            recipe.name
        );
        assert_eq!(written, from_the_set, "{}", recipe.name);
        assert_eq!(costs, costs_of_the_lines, "{}", recipe.name);
    }
}

#[test]
fn adds_the_lines_of_each_recipe_into_its_total_and_its_cost_per_unit() {
    let data = example_data();
    let cases = reference_cases();
    for recipe in &data.recipes {
        let reference = case_of(&cases, recipe.name);
        let total = reference
            .lines
            .iter()
            .filter(|line| !line.on_demand)
            .filter_map(|line| line.cost.as_ref())
            .fold(Amount::zero(), |sum, cost| sum.plus(cost));
        let units = reference
            .r#yield
            .in_unit(reference.per_unit.unit, None)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        let per_unit = total
            .divided_by(units.value())
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));

        assert_eq!(reference.total, total, "{}", recipe.name);
        assert_eq!(
            reference.per_unit.amount,
            Amount::of_cents(per_unit.rounded_to_cents()),
            "{}",
            recipe.name
        );
    }
}

// CPT-05.5 AC1: every rule of the domain the loading command meets accepts the set
// (`domain-rules.test.ts`), checked with the kernel alone, so that a set the use cases would
// refuse fails here first.

fn nested_in(recipe: &ExampleRecipe) -> Vec<Uuid> {
    recipe
        .components
        .iter()
        .filter_map(|component| match component {
            ExampleComponent::Recipe(nested) => Some(nested.nested_recipe_id),
            ExampleComponent::Ingredient(_) => None,
        })
        .collect()
}

#[test]
fn lists_a_recipe_after_every_recipe_it_nests() {
    let data = example_data();
    let listed_before: Vec<String> = data
        .recipes
        .iter()
        .enumerate()
        .flat_map(|(place, recipe)| {
            let before: Vec<Uuid> = data.recipes[..place].iter().map(|r| r.id).collect();
            nested_in(recipe)
                .into_iter()
                .filter(move |nested| !before.contains(nested))
                .map(|nested| format!("{} before {}", recipe.name, name_of(&data, nested)))
                .collect::<Vec<_>>()
        })
        .collect();

    assert_eq!(listed_before, Vec::<String>::new());
}

#[test]
fn gives_every_time_of_a_step_in_whole_minutes_from_1_to_43_200() {
    let refused: Vec<String> = example_data()
        .recipes
        .iter()
        .flat_map(|recipe| {
            recipe.steps.iter().flat_map(move |step| {
                [step.working_time, step.appliance_time, step.resting_time]
                    .into_iter()
                    .flatten()
                    .filter(|&minutes| Duration::of_minutes(minutes, "a time").is_err())
                    .map(move |minutes| format!("{}: {minutes} minutes", recipe.name))
            })
        })
        .collect();

    assert_eq!(refused, Vec::<String>::new());
}

#[test]
fn dates_every_price_the_day_after_the_sets_today_at_the_latest() {
    let data = example_data();
    let latest = data.today.next();
    let later: Vec<&ExamplePurchasePrice> = data
        .purchase_prices
        .iter()
        .filter(|price| price.date.compare(&latest) == Sign::Positive)
        .collect();

    assert_eq!(latest, day("2026-12-01"));
    assert_eq!(later, Vec::<&ExamplePurchasePrice>::new());
}

#[test]
fn gives_every_loss_at_least_0_and_below_100() {
    let hundred = Ratio::from(HUNDRED);
    let refused: Vec<Ratio> = example_data()
        .recipes
        .iter()
        .flat_map(|recipe| recipe.components.iter())
        .filter_map(|component| match component {
            ExampleComponent::Ingredient(ingredient) => ingredient.loss.clone(),
            ExampleComponent::Recipe(_) => None,
        })
        .filter(|loss| loss.sign() == Sign::Negative || loss.compare(&hundred) != Sign::Negative)
        .collect();

    assert_eq!(refused, Vec::<Ratio>::new());
}

#[test]
fn gives_every_quantity_above_zero_yields_components_packs_and_weights_of_a_piece() {
    let data = example_data();
    let quantities: Vec<&Quantity> = data
        .recipes
        .iter()
        .flat_map(|recipe| {
            std::iter::once(&recipe.r#yield.quantity)
                .chain(recipe.components.iter().map(ExampleComponent::quantity))
        })
        .chain(data.offers.iter().map(|offer| &offer.pack_size))
        .chain(
            data.articles
                .iter()
                .filter_map(|article| article.piece_weight.as_ref()),
        )
        .collect();

    assert_eq!(
        quantities
            .into_iter()
            .filter(|quantity| quantity.value().sign() != Sign::Positive)
            .collect::<Vec<_>>(),
        Vec::<&Quantity>::new()
    );
}

// CPT-14.9 AC1: the set holds the data of M2 with the figures of the Prune A mockups
// (docs/design/prune-a/build/screens-m2.mjs, and Canaux, Etablissement and Appareils of
// screens.mjs), computed here from the set alone.

const MINUTES_IN_AN_HOUR: i64 = 60;
const MONTHS_IN_A_YEAR: i64 = 12;

fn recipe_of(data: &ExampleData, id: Uuid) -> &ExampleRecipe {
    found(
        data.recipes.iter().find(|recipe| recipe.id == id),
        &format!("recipe {id}"),
    )
}

/// The share of its batch a nested recipe takes: its quantity over the yield of the recipe.
fn share_of(data: &ExampleData, nested_recipe_id: Uuid, quantity: &Quantity) -> Ratio {
    let r#yield = &recipe_of(data, nested_recipe_id).r#yield.quantity;
    let taken = quantity
        .in_unit(r#yield.unit(), None)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    taken
        .value()
        .divided_by(r#yield.value())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// What a recipe's nested recipes bring of a figure, each pro rata of the share of its batch.
fn from_its_bases(
    data: &ExampleData,
    recipe: &ExampleRecipe,
    figure: &dyn Fn(&ExampleData, &ExampleRecipe) -> Ratio,
) -> Ratio {
    recipe
        .components
        .iter()
        .filter_map(|component| match component {
            ExampleComponent::Recipe(nested) => Some(
                figure(data, recipe_of(data, nested.nested_recipe_id)).times(&share_of(
                    data,
                    nested.nested_recipe_id,
                    &nested.quantity,
                )),
            ),
            ExampleComponent::Ingredient(_) => None,
        })
        .fold(Ratio::zero(), |sum, brought| sum.plus(&brought))
}

/// The working time of a recipe's own steps, in minutes.
fn own_minutes(recipe: &ExampleRecipe) -> Ratio {
    Ratio::from(
        recipe
            .steps
            .iter()
            .filter_map(|step| step.working_time)
            .sum::<i64>(),
    )
}

/// The working time of the batch of a recipe, its bases pro rata, in minutes.
fn minutes_of_work(data: &ExampleData, recipe: &ExampleRecipe) -> Ratio {
    own_minutes(recipe).plus(&from_its_bases(data, recipe, &minutes_of_work))
}

/// The energy of the batch of a recipe, its bases pro rata, in kWh: each step whose appliance
/// names an appliance of the venue, its power for its time at its utilisation.
fn kwh_of(data: &ExampleData, recipe: &ExampleRecipe) -> Ratio {
    let own = recipe
        .steps
        .iter()
        .filter_map(|step| {
            let appliance = data
                .appliances
                .iter()
                .find(|appliance| Some(appliance.name) == step.appliance)?;
            let hours = Ratio::of(step.appliance_time?, MINUTES_IN_AN_HOUR);
            Some(
                appliance
                    .power
                    .times(&hours)
                    .times(&appliance.utilisation)
                    .times(&Ratio::of(1, HUNDRED)),
            )
        })
        .fold(Ratio::zero(), |sum, kwh| sum.plus(&kwh));
    own.plus(&from_its_bases(data, recipe, &kwh_of))
}

/// The value of a dated setting on the set's today: the latest dated on that day or before.
fn on_today<'set, T>(
    data: &ExampleData,
    dated: impl Iterator<Item = (&'set CalendarDay, &'set T)>,
) -> &'set T {
    found(
        dated
            .filter(|(date, _)| date.compare(&data.today) != Sign::Positive)
            .max_by(|first, second| first.0.compare(second.0).into())
            .map(|(_, value)| value),
        "setting on its today",
    )
}

fn target_hourly_rate_today(data: &ExampleData) -> Amount {
    on_today(
        data,
        data.target_hourly_rates
            .iter()
            .map(|rate| (&rate.date, &rate.amount)),
    )
    .clone()
}

fn kwh_price_today(data: &ExampleData) -> Amount {
    on_today(
        data,
        data.kwh_prices
            .iter()
            .map(|price| (&price.date, &price.amount)),
    )
    .clone()
}

/// What each fixed charge amounts to a month on the set's today, by its name.
fn charges_per_month(data: &ExampleData) -> Vec<(&'static str, Amount)> {
    data.fixed_charges
        .iter()
        .map(|charge| {
            let amount = on_today(
                data,
                charge.amounts.iter().map(|amount| (&amount.date, amount)),
            );
            let per_month = match amount.period {
                ExampleChargePeriod::Month => amount.amount.clone(),
                ExampleChargePeriod::Year => amount
                    .amount
                    .divided_by(&Ratio::from(MONTHS_IN_A_YEAR))
                    .unwrap_or_else(|refusal| panic!("{}", refusal.message)),
            };
            (charge.name, per_month)
        })
        .collect()
}

/// The production hours of a month on the set's today: the hours per week × the weeks worked per
/// year ÷ 12.
fn production_hours_per_month(data: &ExampleData) -> Ratio {
    let hours = on_today(
        data,
        data.production_hours
            .iter()
            .map(|hours| (&hours.date, hours)),
    );
    hours
        .hours_per_week
        .times(&Ratio::from(hours.weeks_per_year))
        .divided_by(&Ratio::from(MONTHS_IN_A_YEAR))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn euros(text: &str) -> Amount {
    Amount::of_euros(ratio(text))
}

#[test]
fn cpt_14_9_ac1_the_tarts_batch_has_9_5976_euros_of_material_1_h_12_of_work_32_minutes_from_its_bases_and_0_53125_euros_of_energy()
 {
    let data = example_data();
    let tart = recipe_named(&data, "Tartelette citron meringuée");

    let minutes = minutes_of_work(&data, tart);
    let energy = kwh_price_today(&data).times(&kwh_of(&data, tart));

    assert_eq!(
        case_of(&reference_cases(), tart.name).total,
        euros("9,5976")
    );
    assert_eq!(minutes, Ratio::from(72), "1 h 12");
    assert_eq!(minutes.minus(&own_minutes(tart)), Ratio::from(32));
    assert_eq!(kwh_of(&data, tart), ratio("2,125"));
    assert_eq!(energy, euros("0,53125"));
}

/// Établissement: the target hourly rates and the day each counts from, the production hours, the
/// fixed charges a month, the price of the kWh.
const TARGET_HOURLY_RATES_OF_THE_MOCKUP: [(&str, &str); 2] =
    [("2026-09-01", "18,00 €"), ("2026-11-01", "20,00 €")];
const CHARGES_OF_THE_MOCKUP: [(&str, &str); 7] = [
    ("Loyer du laboratoire", "680,00 €"),
    ("Assurance", "48,00 €"),
    ("Expert-comptable", "95,00 €"),
    ("Électricité", "55,00 €"),
    ("Eau", "22,00 €"),
    ("Abonnements", "35,00 €"),
    ("Banque et terminal", "100,00 €"),
];
/// Appareils: the name, the power in kW and the utilisation in percent.
const APPLIANCES_OF_THE_MOCKUP: [(&str, &str, &str); 5] = [
    ("Four ventilé", "6", "60"),
    ("Plaque à induction", "3,5", "100"),
    ("Batteur mélangeur", "0,8", "100"),
    ("Cellule de refroidissement", "1,2", "100"),
    // The kettle of the drinks (CPT-14.14).
    ("Bouilloire", "2", "100"),
];
/// Canaux: the name, the default VAT rate, the flat amount per piece, the target margin rate.
const CHANNELS_OF_THE_MOCKUP: [(&str, &str, Option<&str>, &str); 4] = [
    ("Salon de thé", "10", None, "40"),
    ("Commande", "5,5", None, "35"),
    ("Marché", "5,5", Some("0,15"), "35"),
    ("Événement", "10", None, "40"),
];

#[test]
fn cpt_14_9_ac1_holds_the_settings_of_the_venue_of_the_mockup_20_euros_an_hour_115_hours_a_month_1_035_euros_of_charges_9_euros_of_workshop_and_the_kwh_at_0_25_euros()
 {
    let data = example_data();

    let rates: Vec<(String, String)> = data
        .target_hourly_rates
        .iter()
        .map(|rate| (rate.date.to_string(), shown(&rate.amount)))
        .collect();
    let charges = charges_per_month(&data);
    let total = charges
        .iter()
        .fold(Amount::zero(), |sum, (_, amount)| sum.plus(amount));
    let hours = production_hours_per_month(&data);
    let workshop = total
        .divided_by(&hours)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(
        rates,
        TARGET_HOURLY_RATES_OF_THE_MOCKUP
            .map(|(date, amount)| (date.to_string(), amount.to_string()))
    );
    assert_eq!(shown(&target_hourly_rate_today(&data)), "20,00 €");
    assert_eq!(
        charges
            .iter()
            .map(|(name, amount)| (*name, shown(amount)))
            .collect::<Vec<_>>(),
        CHARGES_OF_THE_MOCKUP.map(|(name, amount)| (name, amount.to_string()))
    );
    assert_eq!(total, euros("1035"));
    assert_eq!(hours, Ratio::from(115));
    assert_eq!(workshop, euros("9"));
    assert_eq!(kwh_price_today(&data), euros("0,25"));
    assert_eq!(
        data.kwh_prices
            .iter()
            .map(|price| price.date.to_string())
            .collect::<Vec<_>>(),
        ["2026-08-01"]
    );
}

/// A channel as the mockup shows it: its name, its default VAT rate, its flat amount per piece and
/// its target margin rate.
type ChannelSettings<'set> = (&'set str, Option<Ratio>, Option<Amount>, Option<Ratio>);

#[test]
fn cpt_14_9_ac1_holds_the_appliances_and_the_four_channels_of_the_mockup_and_the_kettle_of_the_drinks()
 {
    let data = example_data();

    let appliances: Vec<(&str, Ratio, Ratio)> = data
        .appliances
        .iter()
        .map(|appliance| {
            (
                appliance.name,
                appliance.power.clone(),
                appliance.utilisation.clone(),
            )
        })
        .collect();
    let channels: Vec<ChannelSettings> = data
        .channels
        .iter()
        .map(|channel| {
            (
                channel.name,
                channel.default_vat_rate.clone(),
                channel.flat_amount_per_piece.clone(),
                channel.target_margin_rate.clone(),
            )
        })
        .collect();

    assert_eq!(
        appliances,
        APPLIANCES_OF_THE_MOCKUP.map(|(name, power, utilisation)| (
            name,
            ratio(power),
            ratio(utilisation)
        ))
    );
    assert_eq!(
        channels,
        CHANNELS_OF_THE_MOCKUP.map(|(name, vat, flat, target)| (
            name,
            Some(ratio(vat)),
            flat.map(euros),
            Some(ratio(target))
        ))
    );
}

/// The products sold: the channel, the product, the price including tax, the packaging a piece
/// takes there. The tart and the products of Marché as Canaux and the channel cards of the tart
/// sell them, the paris-brest, the entremets, the flan and the lemonade as Commande sells them, and
/// the paris-brest under the target of Salon de thé; the drinks (CPT-14.14) at the tea room and in
/// a cup to take away at the market.
const SALES_OF_THE_MOCKUP: [(&str, &str, &str, &[&str]); 20] = [
    ("Salon de thé", "Tartelette citron meringuée", "6,90 €", &[]),
    ("Salon de thé", "Paris-brest individuel", "4,60 €", &[]),
    (
        "Commande",
        "Tartelette citron meringuée",
        "5,50 €",
        &["Boîte à tartelette"],
    ),
    (
        "Commande",
        "Paris-brest individuel",
        "4,80 €",
        &["Boîte à tartelette"],
    ),
    ("Commande", "Entremets framboise", "48,00 €", &[]),
    ("Commande", "Flan vanille", "3,80 €", &[]),
    ("Commande", "Limonade 33 cl", "3,50 €", &[]),
    (
        "Marché",
        "Tartelette citron meringuée",
        "5,00 €",
        &["Boîte à tartelette"],
    ),
    ("Marché", "Flan vanille", "3,80 €", &[]),
    ("Marché", "Cookie chocolat", "2,20 €", &["Sachet kraft"]),
    ("Marché", "Financier", "1,60 €", &[]),
    ("Marché", "Limonade 33 cl", "3,00 €", &[]),
    ("Salon de thé", "Thé vert sencha", "4,50 €", &[]),
    ("Salon de thé", "Café crème", "3,50 €", &[]),
    ("Salon de thé", "Chocolat chaud", "4,20 €", &[]),
    ("Salon de thé", "Matcha latte", "5,00 €", &[]),
    (
        "Marché",
        "Thé vert sencha",
        "3,50 €",
        &["Gobelet à emporter"],
    ),
    ("Marché", "Café crème", "3,00 €", &["Gobelet à emporter"]),
    (
        "Marché",
        "Chocolat chaud",
        "3,80 €",
        &["Gobelet à emporter"],
    ),
    ("Marché", "Matcha latte", "4,50 €", &["Gobelet à emporter"]),
];

fn channel_name(data: &ExampleData, id: Uuid) -> &'static str {
    found(
        data.channels.iter().find(|channel| channel.id == id),
        &format!("channel {id}"),
    )
    .name
}

#[test]
fn cpt_14_9_ac1_sells_the_tart_on_three_channels_as_the_mockup_sells_it_and_the_paris_brest_under_the_target_of_salon_de_the()
 {
    let data = example_data();

    let sales: Vec<(&str, &str, String, Vec<&str>)> = data
        .sales
        .iter()
        .map(|sale| {
            (
                channel_name(&data, sale.channel_id),
                name_of(&data, sale.product.id()),
                shown(&sale.price),
                sale.packaging
                    .iter()
                    .map(|packaging| {
                        assert_eq!(packaging.quantity_per_piece, Ratio::one());
                        name_of(&data, packaging.article_id)
                    })
                    .collect(),
            )
        })
        .collect();

    assert_eq!(
        sales,
        SALES_OF_THE_MOCKUP
            .map(|(channel, product, price, packaging)| (
                channel,
                product,
                price.to_string(),
                packaging.to_vec()
            ))
            .to_vec()
    );
}

// CPT-14.9: every rule of the domain the loading command meets accepts the data of M2, checked
// with the kernel alone, so that a set the use cases would refuse fails here first.

fn between(value: &Ratio, low: i64, high: i64) -> bool {
    value.compare(&Ratio::from(low)) != Sign::Negative
        && value.compare(&Ratio::from(high)) != Sign::Positive
}

#[test]
fn gives_every_setting_of_the_venue_within_its_bounds_and_dated_on_the_sets_today_at_the_latest() {
    let data = example_data();
    let mut refused = Vec::new();
    let mut days: Vec<(&str, CalendarDay)> = Vec::new();
    for charge in &data.fixed_charges {
        for amount in &charge.amounts {
            if amount.amount.sign() == Sign::Negative {
                refused.push(format!("{}: an amount below zero", charge.name));
            }
            days.push((charge.name, amount.date));
        }
    }
    for rate in &data.target_hourly_rates {
        if rate.amount.sign() != Sign::Positive {
            refused.push(format!("{}: a rate of zero or below", rate.date));
        }
        days.push(("the target hourly rate", rate.date));
    }
    for hours in &data.production_hours {
        if hours.hours_per_week.sign() != Sign::Positive || !between(&hours.hours_per_week, 0, 168)
        {
            refused.push(format!("{}: hours per week out of bounds", hours.date));
        }
        if !(1..=52).contains(&hours.weeks_per_year) {
            refused.push(format!("{}: weeks out of bounds", hours.date));
        }
        days.push(("the production hours", hours.date));
    }
    for price in &data.kwh_prices {
        if price.amount.sign() != Sign::Positive {
            refused.push(format!("{}: a price of zero or below", price.date));
        }
        days.push(("the price of the kWh", price.date));
    }
    for appliance in &data.appliances {
        if appliance.power.sign() != Sign::Positive
            || appliance.utilisation.sign() != Sign::Positive
            || !between(&appliance.utilisation, 0, HUNDRED.into())
        {
            refused.push(format!(
                "{}: a power or a utilisation out of bounds",
                appliance.name
            ));
        }
    }
    for channel in &data.channels {
        let below_100 = |rate: &Option<Ratio>| {
            rate.as_ref().is_none_or(|rate| {
                rate.sign() != Sign::Negative
                    && rate.compare(&Ratio::from(HUNDRED)) == Sign::Negative
            })
        };
        let flat = channel
            .flat_amount_per_piece
            .as_ref()
            .is_none_or(|flat| flat.sign() != Sign::Negative);
        if !below_100(&channel.default_vat_rate) || !below_100(&channel.target_margin_rate) || !flat
        {
            refused.push(format!("{}: a setting out of bounds", channel.name));
        }
    }
    refused.extend(
        days.into_iter()
            .filter(|(_, day)| day.compare(&data.today) == Sign::Positive)
            .map(|(what, day)| format!("{what}: dated {day}, after the set's today")),
    );

    assert_eq!(refused, Vec::<String>::new());
}

#[test]
fn names_each_appliance_channel_and_fixed_charge_once_and_dates_each_amount_of_a_charge_once() {
    let data = example_data();
    let folded = |name: &str| name.to_lowercase();
    let mut names: Vec<String> = data
        .appliances
        .iter()
        .map(|appliance| format!("appliance {}", folded(appliance.name)))
        .chain(
            data.channels
                .iter()
                .map(|channel| format!("channel {}", folded(channel.name))),
        )
        .chain(
            data.fixed_charges
                .iter()
                .map(|charge| format!("charge {}", folded(charge.name))),
        )
        .chain(data.fixed_charges.iter().flat_map(|charge| {
            charge
                .amounts
                .iter()
                .map(move |amount| format!("amount of {} on {}", charge.name, amount.date))
        }))
        .collect();
    let count = names.len();
    names.sort();
    names.dedup();

    assert_eq!(names.len(), count);
}

#[test]
fn sells_each_product_once_on_a_channel_a_recipe_in_pieces_with_working_time_or_an_article_resold_in_pieces_packed_in_packaging()
 {
    let data = example_data();
    let mut refused = Vec::new();
    let mut sold = Vec::new();
    for sale in &data.sales {
        let channel = channel_name(&data, sale.channel_id);
        let product = name_of(&data, sale.product.id());
        if sale.price.sign() != Sign::Positive {
            refused.push(format!("{product} on {channel}: a price of zero or below"));
        }
        match sale.product {
            ExampleProduct::Recipe(id) => {
                let recipe = recipe_of(&data, id);
                if recipe.r#yield.quantity.unit() != Unit::Piece {
                    refused.push(format!("{product}: a yield that is no number of pieces"));
                }
                // A recipe without working time has an incomplete cost (Q-1008).
                if own_minutes(recipe).sign() != Sign::Positive {
                    refused.push(format!("{product}: sold without a working time"));
                }
            }
            ExampleProduct::Article(id) => {
                let article = article_named(&data, name_of(&data, id));
                if article.r#type != ExampleArticleType::ResoldAsItIs || article.unit != Unit::Piece
                {
                    refused.push(format!("{product}: no article resold as it is in pieces"));
                }
            }
        }
        for packaging in &sale.packaging {
            let article = article_named(&data, name_of(&data, packaging.article_id));
            if article.r#type != ExampleArticleType::Packaging {
                refused.push(format!("{} packs {product}: no packaging", article.name));
            }
        }
        sold.push((sale.channel_id, sale.product));
    }
    let count = sold.len();
    sold.sort_by_key(|(channel, product)| (*channel, product.id()));
    sold.dedup();

    assert_eq!(refused, Vec::<String>::new());
    assert_eq!(sold.len(), count, "a product sold twice on a channel");
}

// CPT-29.11 AC1: the invoices recorded, appended after the other data, each line at the price the
// set has for its offer on the invoice's day, and the invoice to read as a reading answers it.

/// The price of an offer on a day: the latest dated on that day or before.
fn price_on<'set>(
    data: &'set ExampleData,
    offer_id: Uuid,
    on: &CalendarDay,
) -> Option<&'set ExamplePurchasePrice> {
    prices_of(data, offer_id)
        .into_iter()
        .filter(|price| price.date.compare(on) != Sign::Positive)
        .max_by(|first, second| first.date.compare(&second.date).into())
}

/// An amount an example writes: `amount("126,10")`.
fn amount(text: &str) -> Amount {
    Amount::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

const PERCENT: i32 = 100;

/// The VAT of an amount at a rate in percent, rounded to the cent.
fn vat_of(amount: &Amount, rate: &Ratio) -> Amount {
    Amount::of_cents(
        amount
            .times(&rate.times(&Ratio::of(1, PERCENT)))
            .rounded_to_cents(),
    )
}

fn sum_of<'amount>(amounts: impl IntoIterator<Item = &'amount Amount>) -> Amount {
    amounts
        .into_iter()
        .fold(Amount::zero(), |sum, amount| sum.plus(amount))
}

fn offer_of(data: &ExampleData, id: Uuid) -> &ExampleOffer {
    found(
        data.offers.iter().find(|offer| offer.id == id),
        &format!("offer {id}"),
    )
}

const REDUCED_RATE: &str = "5,5";
const STANDARD_RATE: &str = "20";

#[test]
fn cpt_29_11_ac1_holds_ten_invoices_recorded_1_131_30_euros_excluding_vat_561_30_of_them_in_november_2026()
 {
    let data = example_data();
    let listed: Vec<(&str, &str, String, String, String)> = data
        .invoices
        .iter()
        .map(|invoice| {
            (
                name_of(&data, invoice.supplier_id),
                invoice.number,
                invoice.date.to_string(),
                shown(&invoice.amount_excluding_vat),
                shown(&invoice.amount_including_vat),
            )
        })
        .collect();
    let november = data
        .invoices
        .iter()
        .filter(|invoice| invoice.date.year() == 2026 && invoice.date.month() == 11)
        .map(|invoice| &invoice.amount_excluding_vat);
    let identified: Vec<(Uuid, String)> = data
        .invoices
        .iter()
        .map(|invoice| (invoice.id, invoice.file_name.to_string()))
        .collect();

    assert_eq!(
        listed,
        [
            (
                "Laiterie exemple",
                "EX-2001",
                "2026-09-04",
                "179,00 €",
                "188,85 €"
            ),
            (
                "Laiterie exemple",
                "EX-2012",
                "2026-10-02",
                "182,00 €",
                "192,01 €"
            ),
            (
                "Chocolatier exemple",
                "CH-331",
                "2026-10-02",
                "74,00 €",
                "78,07 €"
            ),
            (
                "Grossiste exemple",
                "GR-54870",
                "2026-10-20",
                "135,00 €",
                "142,43 €"
            ),
            (
                "Grossiste exemple",
                "GR-55102",
                "2026-11-03",
                "142,80 €",
                "150,65 €"
            ),
            (
                "Minoterie exemple",
                "MX-7702",
                "2026-11-03",
                "46,00 €",
                "48,53 €"
            ),
            (
                "Emballages exemple",
                "EM-1201",
                "2026-11-03",
                "24,00 €",
                "28,80 €"
            ),
            (
                "Laiterie exemple",
                "EX-2026",
                "2026-11-12",
                "188,00 €",
                "198,34 €"
            ),
            (
                "Laiterie exemple",
                "EX-2033",
                "2026-11-17",
                "122,50 €",
                "129,24 €"
            ),
            (
                "Primeur exemple",
                "PR-0898",
                "2026-11-17",
                "38,00 €",
                "40,09 €"
            ),
        ]
        .map(|(supplier, number, date, excluding, including)| (
            supplier,
            number,
            date.to_string(),
            excluding.to_string(),
            including.to_string()
        ))
    );
    assert_eq!(
        sum_of(
            data.invoices
                .iter()
                .map(|invoice| &invoice.amount_excluding_vat)
        ),
        amount("1131,30")
    );
    assert_eq!(sum_of(november), amount("561,30"));
    assert_eq!(
        identified,
        data.invoices
            .iter()
            .zip(1..)
            .map(|(invoice, count)| (
                comptoir_example_data::invoice_id(count),
                format!("{}.pdf", invoice.number)
            ))
            .collect::<Vec<_>>()
    );
}

/// What a line of an invoice is linked to: its offer, its price and whether it gives it.
fn linked(link: ExampleInvoiceLineLink) -> Option<(Uuid, Uuid, bool)> {
    match link {
        ExampleInvoiceLineLink::Gives {
            offer_id,
            purchase_price_id,
        } => Some((offer_id, purchase_price_id, true)),
        ExampleInvoiceLineLink::Matches {
            offer_id,
            purchase_price_id,
        } => Some((offer_id, purchase_price_id, false)),
        ExampleInvoiceLineLink::Left => None,
    }
}

/// What is wrong with a line of an invoice of the set: its identifier, its amount, its offer, its
/// rate or its price on the invoice's day.
fn refusals_of_a_line(
    data: &ExampleData,
    invoice: &ExampleInvoice,
    line: &ExampleInvoiceLine,
    id: Uuid,
) -> Vec<String> {
    let mut refused = Vec::new();
    let mut refuse =
        |what: &str| refused.push(format!("{}, {}: {what}", invoice.number, line.label));
    if line.id != id {
        refuse("its identifier");
    }
    if line.amount
        != line
            .unit_price
            .times(&Ratio::from(i64::from(line.quantity)))
    {
        refuse("its amount");
    }
    let Some((offer_id, price_id, gives)) = linked(line.link) else {
        if line.pack_name.is_some() {
            refuse("a pack on a line left");
        }
        return refused;
    };
    let offer = offer_of(data, offer_id);
    let rate = if offer.id == comptoir_example_data::offer_id::GOBELET {
        STANDARD_RATE
    } else {
        REDUCED_RATE
    };
    if line.vat_rate != ratio(rate) {
        refuse("its VAT rate");
    }
    if offer.supplier_id != invoice.supplier_id || line.pack_name != Some(offer.pack_name) {
        refuse("an offer of another supplier or pack");
    }
    match price_on(data, offer.id, &invoice.date) {
        None => refuse("no price on its day"),
        Some(price) => {
            if price.id != price_id || price.amount != line.unit_price {
                refuse("not the price of its day");
            }
            if gives != (price.date == invoice.date) {
                refuse("gives a price of another day or matches one of its day");
            }
        }
    }
    refused
}

/// The VAT of an invoice at each of its rates, in the order they first come on its lines.
fn vat_by_rate(invoice: &ExampleInvoice) -> Vec<(Ratio, Amount)> {
    let mut rates: Vec<&Ratio> = Vec::new();
    for line in &invoice.lines {
        if !rates.contains(&&line.vat_rate) {
            rates.push(&line.vat_rate);
        }
    }
    rates
        .into_iter()
        .map(|rate| {
            let at_rate = sum_of(
                invoice
                    .lines
                    .iter()
                    .filter(|line| &line.vat_rate == rate)
                    .map(|line| &line.amount),
            );
            (rate.clone(), vat_of(&at_rate, rate))
        })
        .collect()
}

#[test]
fn cpt_29_11_ac1_prices_every_line_at_the_price_the_set_has_for_its_offer_on_the_invoices_day_with_its_totals()
 {
    let data = example_data();
    let mut refused = Vec::new();
    for (invoice, count) in data.invoices.iter().zip(1..) {
        for (line, position) in invoice.lines.iter().zip(1..) {
            let id = comptoir_example_data::invoice_line_id(count, position);
            refused.extend(refusals_of_a_line(&data, invoice, line, id));
        }
        let lines = sum_of(invoice.lines.iter().map(|line| &line.amount));
        let written: Vec<(Ratio, Amount)> = invoice
            .vat
            .iter()
            .map(|at_rate| (at_rate.rate.clone(), at_rate.amount.clone()))
            .collect();
        let including = lines.plus(&sum_of(invoice.vat.iter().map(|at_rate| &at_rate.amount)));
        if invoice.amount_excluding_vat != lines
            || written != vat_by_rate(invoice)
            || invoice.amount_including_vat != including
        {
            refused.push(format!("{}: its totals", invoice.number));
        }
    }

    assert_eq!(refused, Vec::<String>::new());
}

#[test]
fn cpt_29_11_ac1_prints_ex_2033_with_its_labels_the_delivery_left_and_its_vat_6_74_euros() {
    let data = example_data();
    let invoice = found(
        data.invoices
            .iter()
            .find(|invoice| invoice.number == "EX-2033"),
        "invoice EX-2033",
    );
    let lines: Vec<(&str, u32, String, bool)> = invoice
        .lines
        .iter()
        .map(|line| {
            (
                line.label,
                line.quantity,
                shown(&line.unit_price),
                line.link == ExampleInvoiceLineLink::Left,
            )
        })
        .collect();

    assert_eq!(
        lines,
        [
            ("BEURRE DX 82% PLQ 1KG", 10, "9,40 €", false),
            ("LAIT ENTIER 1L", 24, "1,00 €", false),
            ("PARTICIPATION LIVRAISON", 1, "4,50 €", true),
        ]
        .map(|(label, quantity, price, left)| (label, quantity, price.to_string(), left))
    );
    assert_eq!(
        vat_by_rate(invoice)
            .into_iter()
            .map(|(rate, vat)| (rate, shown(&vat)))
            .collect::<Vec<_>>(),
        [(ratio(REDUCED_RATE), "6,74 €".to_string())]
    );
    assert_eq!(
        invoice.lines.first().map(|line| line.link),
        Some(ExampleInvoiceLineLink::Matches {
            offer_id: comptoir_example_data::offer_id::BEURRE_LAITERIE,
            purchase_price_id: comptoir_example_data::purchase_price_id(3),
        })
    );
}

#[test]
fn cpt_29_11_ac1_gives_15_of_the_23_prices_each_by_one_invoice_and_the_8_others_by_none() {
    let data = example_data();
    let count_of = |id: Uuid| {
        (1..=23)
            .find(|count| comptoir_example_data::purchase_price_id(*count) == id)
            .unwrap_or_else(|| panic!("{id} is no price of the set"))
    };
    let mut by_price: Vec<(u128, &str)> = data
        .invoices
        .iter()
        .flat_map(|invoice| {
            invoice
                .prices_given()
                .into_iter()
                .map(|price| (count_of(price), invoice.number))
        })
        .collect();
    by_price.sort_unstable();
    let none: Vec<u128> = (1..=23)
        .filter(|count| !by_price.iter().any(|(given, _)| given == count))
        .collect();

    assert_eq!(
        by_price,
        [
            (1, "EX-2001"),
            (2, "EX-2012"),
            (3, "EX-2026"),
            (4, "GR-54870"),
            (6, "MX-7702"),
            (7, "GR-55102"),
            (8, "GR-54870"),
            (9, "PR-0898"),
            (10, "CH-331"),
            (13, "PR-0898"),
            (15, "GR-55102"),
            (16, "EX-2033"),
            (17, "EM-1201"),
            (18, "GR-55102"),
            (20, "GR-55102"),
        ]
    );
    assert_eq!(none, [5, 11, 12, 14, 19, 21, 22, 23]);
}

#[test]
fn cpt_29_11_ac1_keeps_17_articles_23_prices_and_the_current_price_of_every_offer_on_its_today() {
    let data = example_data();
    let current: Vec<Option<Uuid>> = data
        .offers
        .iter()
        .map(|offer| current_price_of(&data, offer).map(|price| price.id))
        .collect();

    assert_eq!(data.today, day("2026-11-30"));
    assert_eq!((data.articles.len(), data.purchase_prices.len()), (17, 23));
    assert_eq!(
        current,
        [3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20]
            .map(|count| Some(comptoir_example_data::purchase_price_id(count)))
    );
}

/// A line of the invoice to read as the test lists it: its label, quantity, pack, unit price,
/// amount, VAT rate and the article proposed.
type LineAsRead = (
    &'static str,
    &'static str,
    Option<&'static str>,
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
);

const EX_2041_AS_READ: [LineAsRead; 4] = [
    (
        "BEURRE DX 82% PLQ 1KG",
        "10",
        Some("plaque"),
        "9,60",
        "96,00",
        REDUCED_RATE,
        Some("Beurre doux 82 %"),
    ),
    (
        "LAIT ENTIER 1L",
        "12",
        Some("brique"),
        "1,00",
        "12,00",
        REDUCED_RATE,
        Some("Lait entier"),
    ),
    (
        "MASCARPONE 500G",
        "4",
        Some("pot"),
        "3,40",
        "13,60",
        REDUCED_RATE,
        None,
    ),
    (
        "PARTICIPATION LIVRAISON",
        "1",
        None,
        "4,50",
        "4,50",
        REDUCED_RATE,
        None,
    ),
];

#[test]
fn cpt_29_11_ac1_holds_ex_2041_to_read_as_a_reading_answers_it_its_lines_summing_to_126_10_euros() {
    let data = example_data();
    let to_read = &data.invoice_to_read;
    let read = &to_read.as_read;
    let lines: Vec<LineAsRead> = read
        .lines
        .iter()
        .map(|line| {
            (
                line.label,
                line.quantity,
                line.pack_name,
                line.unit_price,
                line.amount,
                line.vat_rate,
                line.article_proposed,
            )
        })
        .collect();
    let amounts: Vec<Amount> = read.lines.iter().map(|line| amount(line.amount)).collect();
    let lines_sum = sum_of(&amounts);
    let butter_on_its_day = price_on(
        &data,
        comptoir_example_data::offer_id::BEURRE_LAITERIE,
        &day("2026-11-28"),
    )
    .map(|price| shown(&price.amount));

    assert_eq!(to_read.file_name, "EX-2041.pdf");
    assert!(read.is_an_invoice);
    assert_eq!(
        (
            read.supplier_written,
            read.supplier_proposed,
            read.number,
            read.date
        ),
        (
            "LAITERIE EXEMPLE",
            Some("Laiterie exemple"),
            "EX-2041",
            "28/11/2026"
        )
    );
    assert_eq!(
        (
            read.amount_excluding_vat,
            read.vat,
            read.amount_including_vat
        ),
        ("126,10", "6,94", "133,04")
    );
    assert_eq!(lines, EX_2041_AS_READ);
    for line in &read.lines {
        assert_eq!(
            amount(line.unit_price).times(&ratio(line.quantity)),
            amount(line.amount),
            "{}",
            line.label
        );
    }
    assert_eq!(lines_sum, amount(read.amount_excluding_vat));
    assert_eq!(vat_of(&lines_sum, &ratio(REDUCED_RATE)), amount(read.vat));
    assert_eq!(
        lines_sum.plus(&amount(read.vat)),
        amount(read.amount_including_vat)
    );
    assert_eq!(butter_on_its_day.as_deref(), Some("9,40 €"));
    for proposed in read.lines.iter().filter_map(|line| line.article_proposed) {
        article_named(&data, proposed);
    }
    assert!(
        data.suppliers
            .iter()
            .any(|supplier| Some(supplier.name) == read.supplier_proposed)
    );
}

// CPT-27.19 AC1: the forecast of the set, appended after its other data, as the ticket lists it,
// and the formula of its brunch.

/// The forecast as the ticket lists it, written one object a line in the order of the set: every
/// identifier, name, figure, source and note, a ratio as `numerator/denominator`, a list of the
/// months as its twelve values, `-` for none.
const THE_FORECAST: &str = r#"
forecast | d1000000-0000-4000-8000-000000000001
settings | 2027-1 | 13 % | turnover | 1800 € | 115 115 115 115 115 115 115 115 115 115 115 115 | 8 5
calendar | 0 20 22 21 24 25 26 26 24 22 20 21 | - winter winter winter summer summer summer summer summer winter winter winter
sale | d2000000-0000-4000-8000-000000000001 | Salon de thé | 97000000-0000-4000-8000-000000000001 | visitors_and_basket | survey | Hypothèse prudente, d'après un sondage exemple auprès de 80 passants du quartier. L'été compte la terrasse ; à revoir après trois mois d'ouverture | -
visitors | 12 | 18
basket line | d3000000-0000-4000-8000-000000000001 | recipe | 60000000-0000-4000-8000-000000000011 | 1
basket line | d3000000-0000-4000-8000-000000000002 | recipe | 60000000-0000-4000-8000-000000000005 | 1/2
sale | d2000000-0000-4000-8000-000000000002 | Marché du samedi | 97000000-0000-4000-8000-000000000003 | by_market | estimated | D'après deux marchés d'essai | -
pieces | d4000000-0000-4000-8000-000000000001 | recipe | 60000000-0000-4000-8000-000000000005 | 24
pieces | d4000000-0000-4000-8000-000000000002 | recipe | 60000000-0000-4000-8000-000000000008 | 40
pieces | d4000000-0000-4000-8000-000000000003 | recipe | 60000000-0000-4000-8000-000000000011 | 30
pieces | d4000000-0000-4000-8000-000000000004 | article | 20000000-0000-4000-8000-000000000012 | 20
market | 30 € | 0 4 4 4 4 4 4 4 4 4 4 4
sale | d2000000-0000-4000-8000-000000000003 | Brunch du dimanche | 97000000-0000-4000-8000-000000000001 | gathering | estimated | - | -
gathering | 25 € | 14 | 26 | 60000000-0000-4000-8000-000000000015 | 0 1 1 1 1 1 1 1 1 1 1 1 | 6 h
helper | Extra du brunch | une personne en salle, 5 h | 70 €
sale | d2000000-0000-4000-8000-000000000004 | Goûters d'entreprise | 97000000-0000-4000-8000-000000000001 | amount_over_the_year | measured | Comme l'an passé, à confirmer | 3800 €
amount | 4000 € | 0 4 4 6 8 10 14 14 12 8 8 12 | 1 h | 0 4 4 5 8 10 15 13 12 9 8 12
charge | d5000000-0000-4000-8000-000000000001 | Loyer | each_month | contract | Bail exemple
estimate | 400 € | 400 € | 400 €
change | d6000000-0000-4000-8000-000000000001 | 2029-1 | 450 €
charge | d5000000-0000-4000-8000-000000000002 | Électricité et eau | each_month | to_estimate | D'après un local voisin
estimate | 120 € | 180 € | 240 €
charge | d5000000-0000-4000-8000-000000000003 | Assurances | each_month | quote | Deux devis exemple
estimate | 150 € | 170 € | 190 €
charge | d5000000-0000-4000-8000-000000000004 | Comptable, caisse, banque | each_month | quote | -
estimate | 160 € | 190 € | 220 €
charge | d5000000-0000-4000-8000-000000000005 | Autres charges | each_month | to_estimate | -
estimate | 100 € | 140 € | 180 €
charge | d5000000-0000-4000-8000-000000000006 | CFE | each_year | estimated | -
estimate | 600 € | 600 € | 600 €
paid | 12 | a tax
charge | d5000000-0000-4000-8000-000000000007 | Contrôle des extincteurs | each_year | quote | -
estimate | 60 € | 60 € | 60 €
paid | 3 | not a tax
charge | d5000000-0000-4000-8000-000000000008 | Carte bancaire | share_of_sales | contract | Contrat exemple
share | 7/4 % | d2000000-0000-4000-8000-000000000001 d2000000-0000-4000-8000-000000000003 d2000000-0000-4000-8000-000000000004
charge | d5000000-0000-4000-8000-000000000009 | Hygiène et entretien | share_of_sales | estimated | Estimation
share | 1 % | every sale
charge | d5000000-0000-4000-8000-000000000010 | Dépôt de garantie | start | contract | Rendu en fin de bail
start | 800 € | cash only
charge | d5000000-0000-4000-8000-000000000011 | Stock de départ | start | estimated | -
start | 600 € | cash only
charge | d5000000-0000-4000-8000-000000000012 | Frais de création | start | quote | -
start | 250 € | a charge of the first year
staff | d7000000-0000-4000-8000-000000000001 | Renfort d'été | un saisonnier, 15 h par semaine | 35/2 € | 0 0 0 0 0 0 65 65 0 0 0 0 | estimated | Coût horaire exemple, cotisations comprises
investment | d8000000-0000-4000-8000-000000000001 | Aménagement | Peinture et électricité | 1500 € | 1800 € | 4000 € | quote | - | 10
investment | d8000000-0000-4000-8000-000000000002 | Aménagement | Comptoir et rangements | 800 € | 1400 € | 2500 € | quote | - | 10
investment | d8000000-0000-4000-8000-000000000003 | Matériel | Machine à café, d'occasion | 1500 € | 2400 € | 4500 € | quote | Moulin intégré, devis exemple du 12 nov. | 5
investment | d8000000-0000-4000-8000-000000000004 | Matériel | Vitrine réfrigérée, d'occasion | 1000 € | 1800 € | 3000 € | quote | - | 5
investment | d8000000-0000-4000-8000-000000000005 | Matériel | Lave-vaisselle | 900 € | 1900 € | 2200 € | quote | - | 5
investment | d8000000-0000-4000-8000-000000000006 | Matériel | Vitrine sèche | 150 € | 400 € | 600 € | to_estimate | - | 5
investment | d8000000-0000-4000-8000-000000000007 | Vaisselle | Vaisselle et service | 700 € | 1600 € | 1800 € | quote | - | 3
investment | d8000000-0000-4000-8000-000000000008 | Informatique | Caisse et imprimante | 300 € | 700 € | 1000 € | quote | - | 3
investment | d8000000-0000-4000-8000-000000000009 | Informatique | Ordinateur portable | 400 € | 500 € | 1200 € | estimated | - | 3
own contribution | 8000 €
loan | d9000000-0000-4000-8000-000000000001 | Emprunt bancaire | 10000 € | 4 % | 60 | 0 | quote | Proposition exemple
loan | d9000000-0000-4000-8000-000000000002 | Prêt d'honneur | 4000 € | 0 % | 48 | 6 | estimated | Sans intérêt, à ton nom, réseau d'accompagnement exemple
aid | da000000-0000-4000-8000-000000000001 | Aide à la création | 1500 € | 2027-4 | estimated | Aide régionale exemple
scenario | db000000-0000-4000-8000-000000000001 | Prudent
every sale | dc000000-0000-4000-8000-000000000001 | 80 %
amount of a sale | dc000000-0000-4000-8000-000000000002 | d2000000-0000-4000-8000-000000000004 | 3000 €
scenario | db000000-0000-4000-8000-000000000002 | Ambitieux
every sale | dc000000-0000-4000-8000-000000000003 | 115 %
"#;

/// The values of the twelve months, or of a list, one after the other.
fn spaced(values: &[Ratio]) -> String {
    values
        .iter()
        .map(Ratio::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

fn in_euros(amount: &Amount) -> String {
    format!("{} €", amount.euros())
}

fn month_written(month: ExampleMonth) -> String {
    format!("{}-{}", month.year, month.month)
}

fn product_written(product: ExampleProduct) -> String {
    format!("{} | {}", product.kind(), product.id())
}

fn sale_way_written(way: &ExampleSaleWay) -> Vec<String> {
    match way {
        ExampleSaleWay::VisitorsAndBasket {
            visitors_in_winter,
            visitors_in_summer,
            basket,
        } => std::iter::once(format!(
            "visitors | {visitors_in_winter} | {visitors_in_summer}"
        ))
        .chain(basket.iter().map(|line| {
            format!(
                "basket line | {} | {} | {}",
                line.id,
                product_written(line.product),
                line.quantity
            )
        }))
        .collect(),
        ExampleSaleWay::ByMarket {
            pieces,
            placement,
            markets,
        } => pieces
            .iter()
            .map(|line| {
                format!(
                    "pieces | {} | {} | {}",
                    line.id,
                    product_written(line.product),
                    line.pieces
                )
            })
            .chain(std::iter::once(format!(
                "market | {} | {}",
                in_euros(placement),
                spaced(markets)
            )))
            .collect(),
        ExampleSaleWay::Gathering {
            price_per_person,
            people_in_winter,
            people_in_summer,
            formula,
            dates,
            hours_per_date,
            helper,
        } => std::iter::once(format!(
            "gathering | {} | {people_in_winter} | {people_in_summer} | {formula} | {} | {hours_per_date} h",
            in_euros(price_per_person),
            spaced(dates)
        ))
        .chain(helper.iter().map(|helper| {
            format!(
                "helper | {} | {} | {}",
                helper.name,
                helper.description,
                in_euros(&helper.cost_per_date)
            )
        }))
        .collect(),
        ExampleSaleWay::AmountOverTheYear {
            amount,
            shares,
            hours_per_100_euros,
            last_year_shares,
        } => vec![format!(
            "amount | {} | {} | {hours_per_100_euros} h | {}",
            in_euros(amount),
            spaced(shares),
            last_year_shares
                .as_deref()
                .map_or_else(|| "-".to_string(), spaced)
        )],
    }
}

fn estimate_written(estimate: &ExampleEstimate) -> String {
    format!(
        "estimate | {} | {} | {}",
        in_euros(&estimate.low),
        in_euros(&estimate.kept),
        in_euros(&estimate.high)
    )
}

fn charge_kind_written(kind: &ExampleChargeKind) -> Vec<String> {
    match kind {
        ExampleChargeKind::EachMonth { estimate, changes } => {
            std::iter::once(estimate_written(estimate))
                .chain(changes.iter().map(|change| {
                    format!(
                        "change | {} | {} | {}",
                        change.id,
                        month_written(change.from),
                        in_euros(&change.amount)
                    )
                }))
                .collect()
        }
        ExampleChargeKind::EachYear {
            estimate,
            month,
            is_a_tax,
        } => vec![
            estimate_written(estimate),
            format!(
                "paid | {month} | {}",
                if *is_a_tax { "a tax" } else { "not a tax" }
            ),
        ],
        ExampleChargeKind::ShareOfSales { rate, sales } => vec![format!(
            "share | {rate} % | {}",
            match sales {
                ExampleSharedSales::Every => "every sale".to_string(),
                ExampleSharedSales::Named(ids) => ids
                    .iter()
                    .map(Uuid::to_string)
                    .collect::<Vec<_>>()
                    .join(" "),
            }
        )],
        ExampleChargeKind::Start {
            amount,
            is_a_charge,
        } => vec![format!(
            "start | {} | {}",
            in_euros(amount),
            if *is_a_charge {
                "a charge of the first year"
            } else {
                "cash only"
            }
        )],
    }
}

fn or_none(value: Option<&str>) -> String {
    value.map_or_else(|| "-".to_string(), str::to_string)
}

/// The forecast written as `THE_FORECAST` writes it.
fn forecast_written(forecast: &ExampleForecast) -> Vec<String> {
    let settings = &forecast.settings;
    let mut lines = vec![
        format!("forecast | {}", forecast.id),
        format!(
            "settings | {} | {} % | {} | {} | {} | {}",
            month_written(settings.first_month),
            settings.contribution_rate,
            settings.contribution_base.key(),
            in_euros(&settings.net_pay_aimed_for),
            spaced(&settings.hours),
            spaced(&settings.changes_of_the_years)
        ),
        format!(
            "calendar | {} | {}",
            spaced(
                &forecast
                    .calendar
                    .iter()
                    .map(|month| month.days_open.clone())
                    .collect::<Vec<_>>()
            ),
            forecast
                .calendar
                .iter()
                .map(|month| month.season.map_or("-", ExampleSeason::key))
                .collect::<Vec<_>>()
                .join(" ")
        ),
    ];
    for sale in &forecast.sales {
        lines.push(format!(
            "sale | {} | {} | {} | {} | {} | {} | {}",
            sale.id,
            sale.name,
            sale.channel_id,
            sale.way.key(),
            sale.source.key(),
            or_none(sale.note),
            sale.last_year
                .as_ref()
                .map_or_else(|| "-".to_string(), in_euros)
        ));
        lines.extend(sale_way_written(&sale.way));
    }
    for charge in &forecast.charges {
        lines.push(format!(
            "charge | {} | {} | {} | {} | {}",
            charge.id,
            charge.name,
            charge.kind.key(),
            charge.source.key(),
            or_none(charge.note)
        ));
        lines.extend(charge_kind_written(&charge.kind));
    }
    for person in &forecast.staff {
        lines.push(format!(
            "staff | {} | {} | {} | {} | {} | {} | {}",
            person.id,
            person.name,
            person.description,
            in_euros(&person.hourly_cost),
            spaced(&person.hours),
            person.source.key(),
            or_none(person.note)
        ));
    }
    for investment in &forecast.investments {
        let estimate = &investment.estimate;
        lines.push(format!(
            "investment | {} | {} | {} | {} | {} | {} | {} | {} | {}",
            investment.id,
            investment.category,
            investment.name,
            in_euros(&estimate.low),
            in_euros(&estimate.kept),
            in_euros(&estimate.high),
            investment.source.key(),
            or_none(investment.note),
            investment
                .depreciation_years
                .map_or_else(|| "-".to_string(), |years| years.to_string())
        ));
    }
    let financing = &forecast.financing;
    lines.push(format!(
        "own contribution | {}",
        in_euros(&financing.own_contribution)
    ));
    for loan in &financing.loans {
        lines.push(format!(
            "loan | {} | {} | {} | {} % | {} | {} | {} | {}",
            loan.id,
            loan.name,
            in_euros(&loan.amount),
            loan.yearly_rate,
            loan.months,
            loan.deferral_months,
            loan.source.key(),
            or_none(loan.note)
        ));
    }
    for aid in &financing.aids {
        lines.push(format!(
            "aid | {} | {} | {} | {} | {} | {}",
            aid.id,
            aid.name,
            in_euros(&aid.amount),
            month_written(aid.month),
            aid.source.key(),
            or_none(aid.note)
        ));
    }
    for scenario in &forecast.scenarios {
        lines.push(format!("scenario | {} | {}", scenario.id, scenario.name));
        for change in &scenario.changes {
            lines.push(match &change.change {
                ExampleScenarioChange::EverySale { percentage } => {
                    format!("every sale | {} | {percentage} %", change.id)
                }
                ExampleScenarioChange::AmountOfASale { sale_id, amount } => format!(
                    "amount of a sale | {} | {sale_id} | {}",
                    change.id,
                    in_euros(amount)
                ),
            });
        }
    }
    lines
}

#[test]
fn cpt_27_19_ac1_holds_the_forecast_as_the_ticket_lists_it_every_source_and_note_as_written() {
    let expected: Vec<&str> = THE_FORECAST.trim().lines().collect();

    assert_eq!(forecast_written(&example_data().forecast), expected);
}

fn sum_of_ratios<'ratio>(values: impl IntoIterator<Item = &'ratio Ratio>) -> Ratio {
    values
        .into_iter()
        .fold(Ratio::zero(), |sum, value| sum.plus(value))
}

/// What a charge of each month keeps, none for a charge of another kind.
fn kept_each_month(charge: &ExampleForecastCharge) -> Option<&Amount> {
    match &charge.kind {
        ExampleChargeKind::EachMonth { estimate, .. } => Some(&estimate.kept),
        ExampleChargeKind::EachYear { .. }
        | ExampleChargeKind::ShareOfSales { .. }
        | ExampleChargeKind::Start { .. } => None,
    }
}

#[test]
fn cpt_27_19_ac1_counts_251_days_open_over_11_months_four_sales_1_080_euros_each_month_nine_investments_for_12_500_euros_two_loans_one_aid_two_scenarios()
 {
    let forecast = example_data().forecast;
    let open: Vec<&ExampleCalendarMonth> = forecast
        .calendar
        .iter()
        .filter(|month| !month.days_open.is_zero())
        .collect();
    let investments = |of: fn(&ExampleEstimate) -> &Amount| {
        forecast
            .investments
            .iter()
            .fold(Amount::zero(), |sum, investment| {
                sum.plus(of(&investment.estimate))
            })
    };

    assert_eq!(forecast.calendar.len(), 12);
    assert_eq!(
        sum_of_ratios(forecast.calendar.iter().map(|month| &month.days_open)),
        Ratio::from(251)
    );
    assert_eq!(open.len(), 11);
    assert!(
        forecast
            .calendar
            .iter()
            .all(|month| month.season.is_some() == !month.days_open.is_zero()),
        "a month open has a season, a month closed none"
    );
    assert_eq!(forecast.sales.len(), 4);
    assert_eq!(
        forecast
            .sales
            .iter()
            .map(|sale| sale.way.key())
            .collect::<Vec<_>>(),
        [
            "visitors_and_basket",
            "by_market",
            "gathering",
            "amount_over_the_year"
        ],
        "one sale of each way"
    );
    assert_eq!(
        forecast
            .charges
            .iter()
            .filter_map(kept_each_month)
            .fold(Amount::zero(), |sum, kept| sum.plus(kept)),
        euros("1080")
    );
    assert_eq!(
        forecast
            .charges
            .iter()
            .map(|charge| charge.kind.key())
            .collect::<Vec<_>>(),
        [
            "each_month",
            "each_month",
            "each_month",
            "each_month",
            "each_month",
            "each_year",
            "each_year",
            "share_of_sales",
            "share_of_sales",
            "start",
            "start",
            "start"
        ],
        "the charges by kind"
    );
    assert_eq!(forecast.investments.len(), 9);
    assert_eq!(
        (
            investments(|estimate| &estimate.low),
            investments(|estimate| &estimate.kept),
            investments(|estimate| &estimate.high)
        ),
        (euros("7250"), euros("12500"), euros("20800"))
    );
    assert_eq!(
        (
            forecast.financing.loans.len(),
            forecast.financing.aids.len(),
            forecast.scenarios.len()
        ),
        (2, 1, 2)
    );
}

/// Whether the set sells a product on a channel.
fn is_sold_on(data: &ExampleData, channel_id: Uuid, product: ExampleProduct) -> bool {
    data.sales
        .iter()
        .any(|sale| sale.channel_id == channel_id && sale.product == product)
}

#[test]
fn cpt_27_19_ac1_sells_the_sets_own_products_on_their_channels_each_list_of_the_months_twelve_its_shares_making_100_percent()
 {
    let data = example_data();
    let forecast = &data.forecast;
    let hundred = Ratio::from(HUNDRED);

    for sale in &forecast.sales {
        assert!(
            data.channels
                .iter()
                .any(|channel| channel.id == sale.channel_id),
            "{}",
            sale.name
        );
        let (products, months): (Vec<ExampleProduct>, Vec<&Vec<Ratio>>) = match &sale.way {
            ExampleSaleWay::VisitorsAndBasket { basket, .. } => {
                (basket.iter().map(|line| line.product).collect(), Vec::new())
            }
            ExampleSaleWay::ByMarket {
                pieces, markets, ..
            } => (
                pieces.iter().map(|line| line.product).collect(),
                vec![markets],
            ),
            ExampleSaleWay::Gathering { formula, dates, .. } => {
                recipe_of(&data, *formula);
                (Vec::new(), vec![dates])
            }
            ExampleSaleWay::AmountOverTheYear {
                shares,
                last_year_shares,
                ..
            } => {
                assert_eq!(sum_of_ratios(shares), hundred, "{}", sale.name);
                if let Some(last) = last_year_shares {
                    assert_eq!(sum_of_ratios(last), hundred, "{}", sale.name);
                }
                (
                    Vec::new(),
                    std::iter::once(shares)
                        .chain(last_year_shares.iter())
                        .collect(),
                )
            }
        };
        for product in products {
            assert!(
                is_sold_on(&data, sale.channel_id, product),
                "{} sells {product:?} off its channel",
                sale.name
            );
        }
        for values in months {
            assert_eq!(values.len(), 12, "{}", sale.name);
        }
    }
    for charge in &forecast.charges {
        if let ExampleChargeKind::ShareOfSales {
            sales: ExampleSharedSales::Named(ids),
            ..
        } = &charge.kind
        {
            assert!(
                ids.iter()
                    .all(|id| forecast.sales.iter().any(|sale| sale.id == *id)),
                "{}",
                charge.name
            );
        }
    }
    assert_eq!(forecast.settings.hours.len(), 12);
    assert_eq!(forecast.staff[0].hours.len(), 12);
}

#[test]
fn cpt_27_19_ac1_names_each_object_of_the_forecast_once_by_an_identifier_of_its_kind() {
    let forecast = example_data().forecast;
    let mut ids: Vec<Uuid> = vec![forecast.id];
    for sale in &forecast.sales {
        ids.push(sale.id);
        match &sale.way {
            ExampleSaleWay::VisitorsAndBasket { basket, .. } => {
                ids.extend(basket.iter().map(|line| line.id));
            }
            ExampleSaleWay::ByMarket { pieces, .. } => {
                ids.extend(pieces.iter().map(|line| line.id));
            }
            ExampleSaleWay::Gathering { .. } | ExampleSaleWay::AmountOverTheYear { .. } => {}
        }
    }
    for charge in &forecast.charges {
        ids.push(charge.id);
        if let ExampleChargeKind::EachMonth { changes, .. } = &charge.kind {
            ids.extend(changes.iter().map(|change| change.id));
        }
    }
    ids.extend(forecast.staff.iter().map(|person| person.id));
    ids.extend(forecast.investments.iter().map(|investment| investment.id));
    ids.extend(forecast.financing.loans.iter().map(|loan| loan.id));
    ids.extend(forecast.financing.aids.iter().map(|aid| aid.id));
    for scenario in &forecast.scenarios {
        ids.push(scenario.id);
        ids.extend(scenario.changes.iter().map(|change| change.id));
    }
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();

    assert_eq!(ids.len(), count, "an identifier names two objects");
    assert!(
        ids.iter().all(|id| id.to_string().starts_with('d')),
        "an object of the forecast is of the kind d"
    );
}

#[test]
fn cpt_27_19_ac1_formule_brunch_in_formules_is_one_person_at_1_6798_euros_of_material_and_0_1030208_euros_of_energy()
 {
    let data = example_data();
    let formula = recipe_named(&data, "Formule brunch");
    let energy = Amount::of_euros(kwh_of(&data, formula)).times(kwh_price_today(&data).euros());
    let formules = found(
        data.categories
            .iter()
            .find(|category| category.id == formula.category_id),
        "category of the formula",
    );

    assert_eq!(
        (
            formules.name,
            formules.colour.key(),
            formules.icon.key(),
            formula.icon,
            &formula.r#yield.quantity,
            formula.r#yield.noun
        ),
        (
            "Formules",
            "lavender",
            "cake-slice",
            Some("egg-fried"),
            &Quantity::of(1, Unit::Piece),
            Some("personne")
        )
    );
    assert_eq!(
        formula
            .components
            .iter()
            .map(|component| (
                component_name(&data, component),
                component.quantity().clone()
            ))
            .collect::<Vec<_>>(),
        [
            ("Tartelette citron meringuée", Quantity::of(1, Unit::Piece)),
            ("Café crème", Quantity::of(1, Unit::Piece)),
            ("Financier", Quantity::of(2, Unit::Piece)),
        ]
    );
    assert_eq!(
        case_of(&reference_cases(), formula.name).total,
        euros("1,6798")
    );
    // The tart's 2,125 kWh over its 12 pieces, the café crème's plaque for 3 minutes, and twice the
    // four of a financier over its 30 pieces: 989/9600 €, 0,1030208 € and a third of a millionth.
    assert_eq!(energy, Amount::of_euros(Ratio::of(989, 9600)));
    assert_eq!(
        energy
            .minus(&euros("0,1030208"))
            .compare(&Amount::of_cents(0)),
        Sign::Positive
    );
    assert_eq!(
        energy
            .minus(&euros("0,1030209"))
            .compare(&Amount::of_cents(0)),
        Sign::Negative
    );
}

// CPT-26.15 AC1: the facts of the labels of AL, copied by hand from the ticket.

/// An article and its facts: the keys of its allergens contained and of its traces, its name on
/// the label, none for its name, and its energy in kcal, fat, saturates, carbohydrate, sugars,
/// protein and salt per 100 g.
type FactsOfTheTicket = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
    Option<&'static str>,
    [&'static str; 7],
);

const FACTS_OF_THE_TICKET: [FactsOfTheTicket; 13] = [
    (
        "Beurre doux 82 %",
        &["milk"],
        &[],
        Some("*beurre*"),
        ["745", "82", "52", "0,7", "0,7", "0,7", "0,02"],
    ),
    (
        "Farine T55",
        &["gluten"],
        &[],
        Some("farine de *blé*"),
        ["349", "1,2", "0,2", "72", "1,5", "10", "0"],
    ),
    (
        "Sucre semoule",
        &[],
        &[],
        Some("sucre"),
        ["400", "0", "0", "100", "100", "0", "0"],
    ),
    (
        "Oeufs entiers liquides",
        &["eggs"],
        &[],
        Some("*œufs*"),
        ["140", "9,8", "2,8", "0,8", "0,8", "12,5", "0,35"],
    ),
    (
        "Citron jaune",
        &[],
        &[],
        Some("jus de citron"),
        ["29", "0,3", "0", "3", "2,5", "1,1", "0"],
    ),
    (
        "Chocolat noir 64 %",
        &["soybeans", "milk"],
        &["nuts"],
        Some(
            "chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine \
             de *soja*, *lait* entier en poudre)",
        ),
        ["565", "41", "25", "38", "34", "8,1", "0,02"],
    ),
    (
        "Thé vert en vrac",
        &[],
        &[],
        None,
        ["290", "2", "0,3", "40", "0", "25", "0,01"],
    ),
    (
        "Purée de framboise",
        &[],
        &[],
        Some("framboise"),
        ["50", "0,3", "0", "10", "10", "1", "0"],
    ),
    (
        "Limonade 33 cl",
        &[],
        &[],
        None,
        ["40", "0", "0", "10", "10", "0", "0"],
    ),
    (
        "Lait entier",
        &["milk"],
        &[],
        Some("*lait* entier"),
        ["65", "3,6", "2,3", "4,8", "4,8", "3,2", "0,1"],
    ),
    (
        "Café en grains",
        &[],
        &[],
        None,
        ["350", "15", "6", "30", "7", "13", "0,01"],
    ),
    (
        "Chocolat en poudre",
        &[],
        &["milk"],
        None,
        ["400", "6", "3,5", "75", "70", "6", "0,1"],
    ),
    (
        "Thé matcha",
        &[],
        &[],
        None,
        ["320", "5", "1", "40", "0", "30", "0,01"],
    ),
];

/// An article and its facts as the set holds them, to compare with the ticket's.
type Facts = (
    &'static str,
    Vec<&'static str>,
    Vec<&'static str>,
    Option<&'static str>,
    [Ratio; 7],
);

fn keys(allergens: &[ExampleAllergen]) -> Vec<&'static str> {
    allergens.iter().map(|allergen| allergen.key()).collect()
}

fn values_of(nutrition: &ExampleNutrition) -> [Ratio; 7] {
    [
        nutrition.energy.clone(),
        nutrition.fat.clone(),
        nutrition.saturates.clone(),
        nutrition.carbohydrate.clone(),
        nutrition.sugars.clone(),
        nutrition.protein.clone(),
        nutrition.salt.clone(),
    ]
}

#[test]
fn cpt_26_15_ac1_types_thirteen_articles_of_the_fourteen_ingredients_or_resold_from_their_suppliers_label_of_30_november_2026()
 {
    let data = example_data();
    let food: Vec<&ExampleArticle> = data
        .articles
        .iter()
        .filter(|article| article.r#type != ExampleArticleType::Packaging)
        .collect();
    let typed: Vec<Facts> = food
        .iter()
        .filter_map(|article| {
            let allergens = article.allergens.as_ref()?;
            Some((
                article.name,
                keys(&allergens.contained),
                keys(&allergens.traces),
                article.label_name,
                values_of(article.nutrition.as_ref()?),
            ))
        })
        .collect();
    let expected: Vec<Facts> = FACTS_OF_THE_TICKET
        .iter()
        .map(|(name, contained, traces, label, values)| {
            (
                *name,
                contained.to_vec(),
                traces.to_vec(),
                *label,
                values.map(ratio),
            )
        })
        .collect();

    assert_eq!((food.len(), typed.len()), (14, 13));
    assert_eq!(typed, expected);
    let citron_vert = article_named(&data, "Citron vert");
    assert_eq!(
        (
            &citron_vert.allergens,
            &citron_vert.nutrition,
            citron_vert.label_name
        ),
        (&None, &None, None)
    );
    for article in &food {
        let Some(nutrition) = &article.nutrition else {
            continue;
        };
        assert_eq!(
            (nutrition.source.key(), nutrition.date, nutrition.offer_id),
            (
                "supplier_label",
                day("2026-11-30"),
                preferred_offer_of(&data, article.id).map(|offer| offer.id)
            ),
            "{}",
            article.name
        );
    }
    // The purée de framboise has no offer: its label names none.
    assert_eq!(
        article_named(&data, "Purée de framboise")
            .nutrition
            .as_ref()
            .map(|nutrition| nutrition.offer_id),
        Some(None)
    );
}

#[test]
fn cpt_26_15_records_blé_as_the_cereal_of_the_gluten_of_the_farine_t55_and_no_nut_nor_cereal_elsewhere()
 {
    let data = example_data();
    let kinds: Vec<(&str, Vec<&str>, Vec<&str>)> = data
        .articles
        .iter()
        .filter_map(|article| {
            let allergens = article.allergens.as_ref()?;
            (!allergens.cereals.is_empty() || !allergens.nuts.is_empty()).then(|| {
                (
                    article.name,
                    allergens
                        .cereals
                        .iter()
                        .map(|cereal| cereal.name())
                        .collect(),
                    allergens.nuts.iter().map(|nut| nut.name()).collect(),
                )
            })
        })
        .collect();
    assert_eq!(kinds, vec![("Farine T55", vec!["blé"], vec![])]);
    let farine = data
        .articles
        .iter()
        .find(|article| article.name == "Farine T55")
        .unwrap();
    assert_eq!(
        farine.allergens.as_ref().unwrap().cereals,
        vec![ExampleCereal::Wheat]
    );
    assert_eq!(
        [
            ExampleCereal::Wheat,
            ExampleCereal::Rye,
            ExampleCereal::Barley,
            ExampleCereal::Oats,
            ExampleCereal::Spelt,
            ExampleCereal::Kamut
        ]
        .map(ExampleCereal::name),
        ["blé", "seigle", "orge", "avoine", "épeautre", "kamut"]
    );
    assert_eq!(
        [
            ExampleNut::Almonds,
            ExampleNut::Hazelnuts,
            ExampleNut::Walnuts,
            ExampleNut::Cashews,
            ExampleNut::Pecans,
            ExampleNut::BrazilNuts,
            ExampleNut::Pistachios,
            ExampleNut::Macadamia
        ]
        .map(ExampleNut::name),
        [
            "amandes",
            "noisettes",
            "noix",
            "cajou",
            "pécan",
            "Brésil",
            "pistaches",
            "macadamia"
        ]
    );
}

#[test]
fn cpt_26_15_ac1_gives_no_packaging_allergens_values_or_a_name_on_the_label() {
    let data = example_data();
    let packagings: Vec<(&str, bool)> = data
        .articles
        .iter()
        .filter(|article| article.r#type == ExampleArticleType::Packaging)
        .map(|article| {
            (
                article.name,
                article.allergens.is_none()
                    && article.nutrition.is_none()
                    && article.label_name.is_none(),
            )
        })
        .collect();

    assert_eq!(
        packagings,
        [
            ("Boîte à tartelette", true),
            ("Sachet kraft", true),
            ("Gobelet à emporter", true)
        ]
    );
}

/// The words a name on the label marks: those between a pair of single asterisks.
fn marked_in(label: &str) -> Vec<&str> {
    label.split('*').skip(1).step_by(2).collect()
}

#[test]
fn cpt_26_15_ac1_gives_values_the_rules_accept_and_a_name_on_the_label_marking_each_allergen_contained()
 {
    let data = example_data();
    let hundred = Ratio::from(100);
    for article in &data.articles {
        if let Some(nutrition) = &article.nutrition {
            let values = values_of(nutrition);
            assert!(
                values.iter().all(|value| value.sign() != Sign::Negative),
                "{}",
                article.name
            );
            assert_ne!(
                nutrition.saturates.compare(&nutrition.fat),
                Sign::Positive,
                "{}",
                article.name
            );
            assert_ne!(
                nutrition.sugars.compare(&nutrition.carbohydrate),
                Sign::Positive,
                "{}",
                article.name
            );
            let grams = [
                &nutrition.fat,
                &nutrition.carbohydrate,
                &nutrition.protein,
                &nutrition.salt,
            ]
            .into_iter()
            .fold(Ratio::zero(), |sum, value| sum.plus(value));
            assert_ne!(grams.compare(&hundred), Sign::Positive, "{}", article.name);
        }
        let label = article.label_name.unwrap_or(article.name);
        assert_eq!(
            label.matches('*').count() % 2,
            0,
            "{}: an asterisk left open",
            article.name
        );
        // Each allergen it contains is named by a word it marks, emphasised in the list
        // (article 21(1)): the article is never to complete for want of it.
        let contained = article
            .allergens
            .as_ref()
            .map_or(0, |allergens| allergens.contained.len());
        assert_eq!(marked_in(label).len(), contained, "{}", article.name);
    }
}

#[test]
fn cpt_26_15_ac1_gives_five_recipes_their_weight_after_baking_and_marks_the_four_drinks_without_values()
 {
    let data = example_data();
    let weighed: Vec<(&str, Quantity)> = data
        .recipes
        .iter()
        .filter_map(|recipe| Some((recipe.name, recipe.piece_weight_after_baking.clone()?)))
        .collect();
    let marked: Vec<&str> = data
        .recipes
        .iter()
        .filter(|recipe| recipe.without_nutrition_values)
        .map(|recipe| recipe.name)
        .collect();

    assert_eq!(
        weighed,
        [
            ("Tartelette citron meringuée", Quantity::of(100, Unit::Gram)),
            ("Flan vanille", Quantity::of(140, Unit::Gram)),
            ("Cookie chocolat", Quantity::of(55, Unit::Gram)),
            ("Financier", Quantity::of(55, Unit::Gram)),
            ("Entremets framboise", Quantity::of(1300, Unit::Gram)),
        ]
    );
    assert!(
        weighed
            .iter()
            .all(|(name, _)| recipe_named(&data, name).r#yield.quantity.unit() == Unit::Piece)
    );
    assert_eq!(
        recipe_named(&data, "Paris-brest individuel").piece_weight_after_baking,
        None
    );
    assert_eq!(
        marked,
        [
            "Thé vert sencha",
            "Café crème",
            "Chocolat chaud",
            "Matcha latte"
        ]
    );
}

/// The names the set gave the three recipes before AL, which name a nut they do not hold.
const NAMES_BEFORE_AL: [&str; 3] = [
    "Cookie chocolat noisette",
    "Financier noisette",
    "Entremets framboise pistache",
];

#[test]
fn cpt_26_15_ac1_renames_the_three_recipes_whose_names_call_a_nut_they_do_not_hold() {
    let data = example_data();
    let set = format!("{data:?}");

    for name in ["Cookie chocolat", "Financier", "Entremets framboise"] {
        assert_eq!(recipe_named(&data, name).name, name);
    }
    for name in NAMES_BEFORE_AL {
        assert!(!set.contains(name), "the set still names {name}");
        assert!(
            !REFERENCE_CASES_FILE.contains(name),
            "reference-cases.md still names {name}"
        );
    }
}

// CPT-26.15 AC1 to AC5: every case of the fifth part of reference-cases.md is worked out from the
// set: its allergens, its traces, what is to complete, each line of its values, its batch, its
// energy by Annex XIV, its values written by table 4, and the order of its list.

/// What a component puts into the bowl, in grams: its quantity in a mass, its loss not applied; in
/// pieces, with the weight of a piece of its article; none in millilitres. A nested recipe weighs
/// its quantity in a mass, or the weight of its own ingredients for its yield times the pieces
/// taken, none when one of its own has none.
fn grams_into_the_bowl(data: &ExampleData, component: &ExampleComponent) -> Option<Ratio> {
    let quantity = component.quantity();
    if quantity.unit() == Unit::Gram || quantity.unit() == Unit::Kilogram {
        return Some(
            quantity
                .in_unit(Unit::Gram, None)
                .unwrap_or_else(|refusal| panic!("{}", refusal.message))
                .value()
                .clone(),
        );
    }
    match component {
        ExampleComponent::Ingredient(ingredient) => {
            let article = data
                .articles
                .iter()
                .find(|article| article.id == ingredient.article_id)?;
            let piece = article.piece_weight.as_ref()?;
            (quantity.unit() == Unit::Piece).then(|| quantity.value().times(piece.value()))
        }
        ExampleComponent::Recipe(nested) => {
            let held = recipe_of(data, nested.nested_recipe_id);
            Some(weight_of_its_ingredients(data, held)?.times(&share_of(data, held.id, quantity)))
        }
    }
}

fn weight_of_its_ingredients(data: &ExampleData, recipe: &ExampleRecipe) -> Option<Ratio> {
    counted_components(recipe)
        .map(|component| grams_into_the_bowl(data, component))
        .try_fold(Ratio::zero(), |sum, grams| Some(sum.plus(&grams?)))
}

/// The components that count, those on demand left out (choice 9).
fn counted_components(recipe: &ExampleRecipe) -> impl Iterator<Item = &ExampleComponent> {
    recipe.components.iter().filter(|component| {
        !matches!(component, ExampleComponent::Ingredient(ingredient) if ingredient.on_demand)
    })
}

/// Fat, saturates, carbohydrate, sugars, protein and salt, in grams.
type Six = [Ratio; 6];

fn zero_six() -> Six {
    std::array::from_fn(|_| Ratio::zero())
}

/// What a component brings to a batch, none when it counts for nothing, with why: `not typed`,
/// `no weight` or `without values`.
fn brought_to_a_batch(
    data: &ExampleData,
    component: &ExampleComponent,
) -> Result<Six, &'static str> {
    match component {
        ExampleComponent::Ingredient(ingredient) => {
            let article = data
                .articles
                .iter()
                .find(|article| article.id == ingredient.article_id)
                .expect("an article of the set");
            let nutrition = article.nutrition.as_ref().ok_or("not typed")?;
            let grams = grams_into_the_bowl(data, component).ok_or("no weight")?;
            let [_, values @ ..] = values_of(nutrition);
            Ok(values.map(|value| {
                value
                    .times(&grams)
                    .divided_by(&Ratio::from(100))
                    .expect("a hundred")
            }))
        }
        ExampleComponent::Recipe(nested) => {
            let held = recipe_of(data, nested.nested_recipe_id);
            if held.without_nutrition_values {
                return Err("without values");
            }
            let share = share_of(data, held.id, &nested.quantity);
            Ok(batch_values(data, held).map(|value| value.times(&share)))
        }
    }
}

fn batch_values(data: &ExampleData, recipe: &ExampleRecipe) -> Six {
    counted_components(recipe).fold(zero_six(), |sum, component| {
        match brought_to_a_batch(data, component) {
            Ok(values) => std::array::from_fn(|index| sum[index].plus(&values[index])),
            Err(_) => sum,
        }
    })
}

/// The energy by the factors of Annex XIV from the fat, the carbohydrate and the protein.
fn energy_by_annex_xiv(values: &Six, per_gram_of_fat: i64, per_gram_of_the_others: i64) -> Ratio {
    values[0].times(&Ratio::from(per_gram_of_fat)).plus(
        &values[2]
            .plus(&values[4])
            .times(&Ratio::from(per_gram_of_the_others)),
    )
}

/// A figure rounded to its decimals, written in French: `2 065`, `6,3`, `0,30`.
fn in_french(value: &Ratio, decimals: u32) -> String {
    let scale = 10_i64.pow(decimals);
    let whole = rounded(value, decimals).times(&Ratio::from(scale));
    assert_eq!(whole.denominator(), &BigInt::from(1));
    let digits = whole.numerator().to_string();
    let decimals = usize::try_from(decimals).expect("a few decimals");
    let digits = format!("{digits:0>width$}", width = decimals + 1);
    let (integer, fraction) = digits.split_at(digits.len() - decimals);
    let mut grouped = String::new();
    for (index, digit) in integer.chars().enumerate() {
        if index > 0 && (integer.len() - index) % 3 == 0 {
            grouped.push(' ');
        }
        grouped.push(digit);
    }
    if fraction.is_empty() {
        grouped
    } else {
        format!("{grouped},{fraction}")
    }
}

/// A value in grams as table 4 writes it, a half up: to the gram from 10 g, to the tenth under it
/// and above the threshold, `< threshold` at or under it, `0 g` for zero alone.
fn written_grams(value: &Ratio, threshold: &str) -> String {
    if value.is_zero() {
        return "0 g".to_string();
    }
    if value.compare(&Ratio::from(10)) != Sign::Negative {
        return format!("{} g", in_french(value, 0));
    }
    if value.compare(&ratio(threshold)) != Sign::Positive {
        return format!("< {threshold} g");
    }
    format!("{} g", in_french(value, 1))
}

/// Salt as table 4 writes it: to 0,1 g from 1 g, to 0,01 g under it and above 0,0125 g,
/// `< 0,01 g` at or under it.
fn written_salt(value: &Ratio) -> String {
    if value.is_zero() {
        return "0 g".to_string();
    }
    if value.compare(&Ratio::one()) != Sign::Negative {
        return format!("{} g", in_french(value, 1));
    }
    if value.compare(&ratio("0,0125")) != Sign::Positive {
        return "< 0,01 g".to_string();
    }
    format!("{} g", in_french(value, 2))
}

fn written_as_table_4(values: &Six) -> [String; 8] {
    [
        format!("{} kJ", in_french(&energy_by_annex_xiv(values, 37, 17), 0)),
        format!("{} kcal", in_french(&energy_by_annex_xiv(values, 9, 4), 0)),
        written_grams(&values[0], "0,5"),
        written_grams(&values[1], "0,1"),
        written_grams(&values[2], "0,5"),
        written_grams(&values[3], "0,5"),
        written_grams(&values[4], "0,5"),
        written_salt(&values[5]),
    ]
}

/// The articles a recipe reaches through its bases at any depth, in the order they are reached.
/// What brings an allergen into a recipe, as the detail of its allergens writes it: each own
/// ingredient named by its article alone when only own ingredients bring it ("Farine T55",
/// call 1 of "The missing mockups of AL"); otherwise each component that brings it, named as the
/// recipe holds it with its note, one on demand said "sur demande", then after "par" the
/// articles that carry it in the order they are reached. Every name but the first is lowered,
/// unless its second letter is a capital too (choice 23).
fn brought_by(data: &ExampleData, recipe: &ExampleRecipe, allergen: ExampleAllergen) -> String {
    let carries = |article: &ExampleArticle| {
        article
            .allergens
            .as_ref()
            .is_some_and(|allergens| allergens.contained.contains(&allergen))
    };
    let mut bringers: Vec<(&ExampleComponent, String)> = Vec::new();
    for component in &recipe.components {
        let brings = match component {
            ExampleComponent::Ingredient(ingredient) => carries(found(
                data.articles
                    .iter()
                    .find(|article| article.id == ingredient.article_id),
                "article",
            )),
            ExampleComponent::Recipe(nested) => {
                articles_reached(data, recipe_of(data, nested.nested_recipe_id))
                    .into_iter()
                    .any(carries)
            }
        };
        if !brings {
            continue;
        }
        let named = match component {
            ExampleComponent::Ingredient(ingredient) if ingredient.on_demand => {
                "Sur demande".to_string()
            }
            ExampleComponent::Ingredient(ingredient) => match ingredient.note {
                Some(note) => format!("{} {note}", component_name(data, component)),
                None => component_name(data, component).to_string(),
            },
            ExampleComponent::Recipe(_) => component_name(data, component).to_string(),
        };
        bringers.push((component, named));
    }
    let own_alone = bringers.iter().all(|(component, _)| {
        matches!(component, ExampleComponent::Ingredient(ingredient) if !ingredient.on_demand)
    });
    let mut names: Vec<String> = Vec::new();
    if own_alone {
        for (component, _) in &bringers {
            let article = component_name(data, component).to_string();
            if !names.contains(&article) {
                names.push(article);
            }
        }
    } else {
        names.extend(bringers.into_iter().map(|(_, named)| named));
        let carriers: Vec<&str> = articles_reached(data, recipe)
            .into_iter()
            .filter(|article| carries(article))
            .map(|article| article.name)
            .collect();
        let last = names.pop().expect("a component brings it");
        names.push(format!("{last}, par {}", lowered(carriers[0])));
        names.extend(carriers[1..].iter().map(|carrier| carrier.to_string()));
    }
    names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            if index == 0 {
                name.clone()
            } else {
                lowered(name)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// A name with its first letter lowered, unless its second is a capital too (choice 23).
fn lowered(name: &str) -> String {
    let mut letters = name.chars();
    let first = letters.next().expect("a name");
    let second = letters.next();
    if second.is_some_and(char::is_uppercase) {
        name.to_string()
    } else {
        first.to_lowercase().chain(name.chars().skip(1)).collect()
    }
}

fn articles_reached<'set>(
    data: &'set ExampleData,
    recipe: &ExampleRecipe,
) -> Vec<&'set ExampleArticle> {
    let mut reached: Vec<&ExampleArticle> = Vec::new();
    for component in &recipe.components {
        let more = match component {
            ExampleComponent::Ingredient(ingredient) => vec![found(
                data.articles
                    .iter()
                    .find(|article| article.id == ingredient.article_id),
                "article",
            )],
            ExampleComponent::Recipe(nested) => {
                articles_reached(data, recipe_of(data, nested.nested_recipe_id))
            }
        };
        for article in more {
            if !reached.iter().any(|known| known.id == article.id) {
                reached.push(article);
            }
        }
    }
    reached
}

#[test]
fn cpt_26_15_writes_each_case_of_the_fifth_part_from_the_set_allergens_values_and_list() {
    let data = example_data();
    for case in label_cases() {
        let recipe = recipe_named(&data, &case.recipe);
        let name = recipe.name;
        assert_eq!(case.r#yield, recipe.r#yield.quantity, "{name}");
        assert_eq!(
            case.weight_after_baking, recipe.piece_weight_after_baking,
            "{name}"
        );
        assert_eq!(
            case.without_nutrition_values, recipe.without_nutrition_values,
            "{name}"
        );

        // Its allergens, its traces and what is to complete.
        let reached = articles_reached(&data, recipe);
        let contains = |allergen: ExampleAllergen| {
            reached.iter().any(|article| {
                article
                    .allergens
                    .as_ref()
                    .is_some_and(|allergens| allergens.contained.contains(&allergen))
            })
        };
        let may_contain = |allergen: ExampleAllergen| {
            reached.iter().any(|article| {
                article
                    .allergens
                    .as_ref()
                    .is_some_and(|allergens| allergens.traces.contains(&allergen))
            })
        };
        let contained: Vec<&str> = ExampleAllergen::ALL
            .into_iter()
            .filter(|allergen| contains(*allergen))
            .map(ExampleAllergen::name)
            .collect();
        let traces: Vec<&str> = ExampleAllergen::ALL
            .into_iter()
            .filter(|allergen| !contains(*allergen) && may_contain(*allergen))
            .map(ExampleAllergen::name)
            .collect();
        let to_complete: Vec<&str> = reached
            .iter()
            .filter(|article| article.allergens.is_none())
            .map(|article| article.name)
            .collect();
        assert_eq!(
            case.allergen_count,
            u32::try_from(contained.len()).expect("fourteen at most"),
            "{name}"
        );
        assert_eq!(
            case.allergens
                .iter()
                .map(|line| line.allergen.as_str())
                .collect::<Vec<_>>(),
            contained,
            "{name}"
        );
        assert_eq!(
            case.traces
                .iter()
                .map(|line| line.allergen.as_str())
                .collect::<Vec<_>>(),
            traces,
            "{name}"
        );
        assert_eq!(case.to_complete, to_complete, "{name}");
        for line in &case.allergens {
            let allergen = ExampleAllergen::ALL
                .into_iter()
                .find(|allergen| allergen.name() == line.allergen)
                .expect("an allergen of Annex II");
            assert_eq!(
                line.brought_by,
                brought_by(&data, recipe, allergen),
                "{name}: {}",
                line.allergen
            );
        }

        // Its values, line by line, its batch and what it writes.
        if recipe.without_nutrition_values {
            assert!(
                case.components.is_empty() && case.written.is_empty(),
                "{name}"
            );
        } else {
            let counted: Vec<&ExampleComponent> = counted_components(recipe).collect();
            assert_eq!(case.components.len(), counted.len(), "{name}");
            for (line, component) in case.components.iter().zip(&counted) {
                assert_eq!(line.component, component_name(&data, component), "{name}");
                assert_eq!(
                    line.weight.as_ref().map(|weight| weight.value().clone()),
                    grams_into_the_bowl(&data, component),
                    "{name}, {}",
                    line.component
                );
                let expected = match brought_to_a_batch(&data, component) {
                    Ok(values) => Counted::Values(Box::new(Nutrients {
                        energy: energy_by_annex_xiv(&values, 9, 4),
                        fat: values[0].clone(),
                        saturates: values[1].clone(),
                        carbohydrate: values[2].clone(),
                        sugars: values[3].clone(),
                        protein: values[4].clone(),
                        salt: values[5].clone(),
                    })),
                    Err("not typed") => Counted::NotTyped,
                    Err("no weight") => Counted::NoWeight,
                    Err(_) => Counted::WithoutValues,
                };
                assert_eq!(line.counted, expected, "{name}, {}", line.component);
            }
            let batch = batch_values(&data, recipe);
            let written_batch = case.batch.clone().expect("a batch");
            let weighed = counted
                .iter()
                .filter_map(|component| grams_into_the_bowl(&data, component))
                .fold(Ratio::zero(), |sum, grams| sum.plus(&grams));
            assert_eq!(written_batch.weight.value(), &weighed, "{name}");
            let Nutrients {
                fat,
                saturates,
                carbohydrate,
                sugars,
                protein,
                salt,
                energy,
            } = written_batch.nutrients;
            assert_eq!(
                [fat, saturates, carbohydrate, sugars, protein, salt],
                batch,
                "{name}"
            );
            assert_eq!(energy, energy_by_annex_xiv(&batch, 9, 4), "{name}");
            assert_eq!(
                case.batch_energy_kj,
                Some(energy_by_annex_xiv(&batch, 37, 17)),
                "{name}"
            );
            let divided = |by: &Ratio| -> Six {
                std::array::from_fn(|index| batch[index].divided_by(by).expect("a weight"))
            };
            let pieces = recipe.r#yield.quantity.value();
            let per_100_g = if recipe.r#yield.quantity.unit() == Unit::Piece {
                recipe.piece_weight_after_baking.as_ref().map(|weight| {
                    pieces
                        .times(weight.value())
                        .divided_by(&Ratio::from(100))
                        .expect("a hundred")
                })
            } else {
                Some(
                    recipe
                        .r#yield
                        .quantity
                        .in_unit(Unit::Gram, None)
                        .expect("a mass")
                        .value()
                        .divided_by(&Ratio::from(100))
                        .expect("a hundred"),
                )
            };
            let mut expected = Vec::new();
            if let Some(hundreds) = per_100_g {
                expected.push((Per::HundredGrams, written_as_table_4(&divided(&hundreds))));
            }
            if recipe.r#yield.quantity.unit() == Unit::Piece {
                expected.push((Per::Piece, written_as_table_4(&divided(pieces))));
            }
            let written: Vec<(Per, [String; 8])> = case
                .written
                .iter()
                .map(|values| {
                    (
                        values.per,
                        [
                            values.energy_kj.clone(),
                            values.energy_kcal.clone(),
                            values.fat.clone(),
                            values.saturates.clone(),
                            values.carbohydrate.clone(),
                            values.sugars.clone(),
                            values.protein.clone(),
                            values.salt.clone(),
                        ],
                    )
                })
                .collect();
            assert_eq!(written, expected, "{name}");
        }

        // Its list, at its top: each part by the weight it puts into the bowl, decreasing, equal
        // weights in the order of the recipe, those without a weight last.
        let mut weights: Vec<(usize, Option<Ratio>)> = counted_components(recipe)
            .enumerate()
            .map(|(place, component)| (place, grams_into_the_bowl(&data, component)))
            .collect();
        weights.sort_by(|(first_place, first), (second_place, second)| {
            match (first, second) {
                (Some(first), Some(second)) => second.compare(first).into(),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            }
            .then(first_place.cmp(second_place))
        });
        let top: Vec<Option<Ratio>> = case
            .parts
            .iter()
            .filter(|part| part.within.is_none())
            .map(|part| part.weight.as_ref().map(|weight| weight.value().clone()))
            .collect();
        assert_eq!(
            top,
            weights
                .into_iter()
                .map(|(_, weight)| weight)
                .collect::<Vec<_>>(),
            "{name}"
        );
    }
}
