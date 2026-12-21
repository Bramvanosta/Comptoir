//! The operations of the supplier report on Purchasing, Recipes and the venue's stores of
//! Profitability in memory, composed as the application composes them (CPT-15.8): the example data
//! set read on its today, the channel shown the first created and labour included, as a station
//! that chose neither reads them. The words are those of the mockups of the report.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod costs_support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod full_costs_support;

use comptoir_example_data::supplier_id;
use comptoir_journal::testing::at_once;
use comptoir_lib::commands::{
    ShownOn, read_purchases_of_supplier_inner, read_supplier_report_inner,
};
use comptoir_lib::contract::{CountedParts, ErrorDto, Tone, Toned};
use costs_support::the_example_set_with_its_steps;
use full_costs_support::{StationOfM2, venue_of_the_set};
use uuid::Uuid;

/// The day the report is read on, the today of the example data set.
const TODAY: &str = "2026-11-30";

/// What a station that chose no channel and kept labour reads the report on.
const AS_THE_STATION_KEEPS: ShownOn = ShownOn {
    channel_id: None,
    counted_parts: CountedParts::ALL,
};

fn the_example_station() -> StationOfM2 {
    StationOfM2::of(
        the_example_set_with_its_steps().on(TODAY),
        venue_of_the_set(),
        TODAY,
    )
}

fn toned(shown: &str, tone: Tone) -> Toned {
    Toned {
        shown: shown.to_string(),
        tone,
    }
}

/// CPT-15.8 AC1 to AC3: the report read without a day, its subtitle and metas, its suppliers in
/// the order of the mockup, the butter cheaper elsewhere and the prices changed, the largest rise
/// first, the butter's recipes under their target on Salon de thé told.
#[test]
fn cpt_15_8_ac1_to_ac3_the_report_of_the_example_data_in_the_words_of_the_mockup() {
    let station = the_example_station();

    let report = at_once(read_supplier_report_inner(
        &station.ports(),
        None,
        String::new(),
        AS_THE_STATION_KEEPS,
    ))
    .expect("the report");

    assert_eq!(report.since_shown, "le 1er sept. 2026");
    assert_eq!(
        report.subtitle,
        "6 fournisseurs, 4 prix chang\u{E9}s depuis le 1er sept."
    );
    assert_eq!(report.suppliers_shown, "16 offres retenues");
    assert_eq!(report.changed_prices_shown, "4, dont 4 en hausse");
    let names: Vec<&str> = report
        .suppliers
        .iter()
        .map(|one| one.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "Grossiste exemple",
            "Emballages exemple",
            "Laiterie exemple",
            "Primeur exemple",
            "Chocolatier exemple",
            "Minoterie exemple",
        ]
    );
    assert_eq!(
        report.cheaper_elsewhere[0].said,
        "Grossiste exemple, carton de 10 kg : 8,90\u{A0}\u{20AC} / kg, 5,3\u{A0}% de moins que \
         l'offre retenue"
    );
    let changed: Vec<(&str, &str)> = report
        .changed_prices
        .iter()
        .map(|one| (one.name.as_str(), one.change.shown.as_str()))
        .collect();
    assert_eq!(
        changed,
        [
            ("Citron jaune", "+14,3\u{A0}%"),
            ("Chocolat noir 64 %", "+6,5\u{A0}%"),
            ("Beurre doux 82 %", "+5,0\u{A0}%"),
            ("Sucre semoule", "+4,7\u{A0}%"),
        ]
    );
    assert_eq!(
        report.changed_prices[2].recipes,
        toned("7, dont 1 sous l'objectif", Tone::Bad)
    );
    assert_eq!(report.changed_prices[0].recipes, toned("3", Tone::Plain));
}

/// CPT-15.8 AC3: a station without a channel counts the recipes alone, none under a target.
#[test]
fn cpt_15_8_ac3_a_station_without_a_channel_counts_the_recipes_alone() {
    let mut venue = venue_of_the_set();
    venue.channels = comptoir_profitability::testing::InMemoryChannels::holding(&[]);
    let station = StationOfM2::of(the_example_set_with_its_steps().on(TODAY), venue, TODAY);

    let report = at_once(read_supplier_report_inner(
        &station.ports(),
        None,
        "beurre".to_string(),
        AS_THE_STATION_KEEPS,
    ))
    .expect("the report");

    assert_eq!(report.changed_prices.len(), 1);
    assert_eq!(report.changed_prices[0].recipes, toned("7", Tone::Plain));
}

/// CPT-15.8 AC4: the purchases of Laiterie exemple and of Emballages exemple, and an unknown
/// supplier refused.
#[test]
fn cpt_15_8_ac4_the_purchases_of_laiterie_and_emballages_and_an_unknown_supplier_refused() {
    let station = the_example_station();
    let ports = station.ports();

    let laiterie = at_once(read_purchases_of_supplier_inner(
        &ports.costs,
        supplier_id::LAITERIE,
        None,
    ))
    .expect("Laiterie exemple");
    let emballages = at_once(read_purchases_of_supplier_inner(
        &ports.costs,
        supplier_id::EMBALLAGES,
        None,
    ))
    .expect("Emballages exemple");
    let unknown = at_once(read_purchases_of_supplier_inner(
        &ports.costs,
        Uuid::from_u128(0xe8),
        None,
    ));

    assert_eq!(
        laiterie.subtitle,
        "Minimum de commande : 60 \u{20AC}, 2 offres retenues"
    );
    assert_eq!(
        laiterie.offers[0].detail,
        "retenue, plaque de 1 kg \u{E0} 9,40\u{A0}\u{20AC}"
    );
    assert_eq!(laiterie.offers[0].recipes_shown, "7");
    assert_eq!(
        laiterie.offers[1].change,
        toned("inchang\u{E9}", Tone::Muted)
    );
    assert_eq!(laiterie.curves.len(), 1);
    assert_eq!(laiterie.curves[0].prices.prices.len(), 3);
    assert_eq!(
        emballages.unchanged.map(|unchanged| unchanged.text),
        Some("Un seul prix par offre, depuis le 8 sept. 2026.".to_string())
    );
    assert!(
        matches!(unknown, Err(ErrorDto::UnknownSupplier { .. })),
        "{unknown:?}"
    );
}
