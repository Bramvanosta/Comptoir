//! The real spending per supplier on the commands (CPT-29.15), on the example data loaded into a
//! SQLite of the test helper, at the set's today, 30 November 2026: its ten invoices recorded from
//! September to November. The spending of a period and of one supplier, each with the words of
//! `M5-depenses`, at a venue subject to VAT and at one that is not; a station without any invoice
//! recorded and an unknown supplier. Every name, label and figure is an example of a fictional
//! pastry shop.

use std::sync::Arc;

use comptoir_example_data::{example_data, offer_id, supplier_id};
use comptoir_journal::StationId;
use comptoir_lib::adapters::{ShellTime, SystemClock, UuidV7Generator};
use comptoir_lib::commands::{
    create_supplier_inner, delete_offer_inner, read_spending_inner, read_spending_of_supplier_inner,
};
use comptoir_lib::contract::{
    ErrorDto, ShownSpending, ShownSpendingLine, ShownSpendingOfSupplier, ShownSupplierSpending,
    SpendingPeriodGiven, SupplierCreation,
};
use comptoir_lib::example_data::load_example_data;
use comptoir_lib::purchasing::Purchasing;
use comptoir_lib::venue::VatOfTheVenue;
use comptoir_purchasing::VenueVat;
use comptoir_sqlite::test_database::TestDatabase;
use uuid::Uuid;

/// A venue not subject to VAT, whose amounts include it.
struct NotSubjectToVat;

impl VenueVat for NotSubjectToVat {
    type Error = sqlx::Error;

    async fn venue_is_subject_to_vat(&self) -> Result<bool, sqlx::Error> {
        Ok(false)
    }
}

/// An amount as the core writes it: `561,30 €`, a no-break space before the euro, a narrow one
/// between the thousands.
fn euros(text: &str) -> String {
    format!("{}\u{A0}\u{20AC}", text.replace(' ', "\u{202F}"))
}

/// A share as the core writes it: `55,3 %`.
fn percent(text: &str) -> String {
    format!("{text}\u{A0}%")
}

/// The station on a database of its own, the example data loaded or not, and Purchasing of the
/// person at the station on it, at the set's today.
struct Loaded {
    _database: TestDatabase,
    purchasing: Purchasing,
}

impl Loaded {
    async fn with_the_example_data() -> Self {
        Self::new(true).await
    }

    async fn without_an_invoice() -> Self {
        Self::new(false).await
    }

    async fn new(holding_the_set: bool) -> Self {
        let database = TestDatabase::new().await;
        let station: StationId = database
            .database()
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        let set = example_data();
        if holding_the_set {
            load_example_data(database.database(), station, &set)
                .await
                .expect("the example data");
        }
        let ShellTime {
            clock,
            station_time,
        } = ShellTime::starting(Some(set.today), SystemClock, database.database())
            .await
            .expect("a noon");
        let purchasing = Purchasing::of_the_person_at_the_station(
            database.database(),
            station,
            clock,
            Arc::new(UuidV7Generator),
            station_time,
        );
        Self {
            _database: database,
            purchasing,
        }
    }

    async fn spending_or_none(
        &self,
        month: Option<&str>,
        period: SpendingPeriodGiven,
    ) -> Option<ShownSpending> {
        let ports = self.purchasing.ports().await;
        read_spending_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            ports.station_time,
            month.map(str::to_string),
            period,
        )
        .await
        .expect("the spending")
    }

    async fn spending(&self, month: Option<&str>, period: SpendingPeriodGiven) -> ShownSpending {
        self.spending_or_none(month, period)
            .await
            .expect("the station has invoices recorded")
    }

    async fn spending_of_or_its_refusal(
        &self,
        supplier: Uuid,
        period: SpendingPeriodGiven,
    ) -> Result<Option<ShownSpendingOfSupplier>, ErrorDto> {
        let ports = self.purchasing.ports().await;
        read_spending_of_supplier_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            ports.station_time,
            supplier,
            None,
            period,
        )
        .await
    }

    async fn spending_of(
        &self,
        supplier: Uuid,
        period: SpendingPeriodGiven,
    ) -> ShownSpendingOfSupplier {
        self.spending_of_or_its_refusal(supplier, period)
            .await
            .expect("the spending of the supplier")
            .expect("the station has invoices recorded")
    }
}

/// A supplier's row as the criteria write it: its name, its invoices, its share and its amount.
fn row(supplier: &ShownSupplierSpending) -> (&str, &str, Option<&str>, Option<&str>) {
    (
        supplier.name.as_str(),
        supplier.invoices_shown.as_str(),
        supplier.share_shown.as_deref(),
        supplier.amount_shown.as_deref(),
    )
}

/// A line of the inspector as the criteria write it.
fn line(line: &ShownSpendingLine) -> (&str, Option<&str>, &str) {
    (
        line.label.as_str(),
        line.detail.as_deref(),
        line.amount_shown.as_str(),
    )
}

#[tokio::test]
async fn ac1_the_spending_read_without_a_month_is_november_with_its_words() {
    let loaded = Loaded::with_the_example_data().await;

    let spending = loaded.spending(None, SpendingPeriodGiven::Month).await;

    assert_eq!(spending.month, "2026-11");
    assert_eq!(spending.period, SpendingPeriodGiven::Month);
    let periods: Vec<(&str, bool)> = spending
        .periods
        .iter()
        .map(|one| (one.shown.as_str(), one.is_chosen))
        .collect();
    assert_eq!(
        periods,
        [("Novembre", true), ("3 mois", false), ("12 mois", false)]
    );
    let months: Vec<(&str, &str, bool)> = spending
        .months
        .iter()
        .map(|one| (one.month.as_str(), one.shown.as_str(), one.is_chosen))
        .collect();
    assert_eq!(
        months,
        [
            ("2026-09", "Septembre", false),
            ("2026-10", "Octobre", false),
            ("2026-11", "Novembre", true),
        ]
    );
    assert_eq!(
        spending.subtitle,
        format!("6 fournisseurs, {} d'achats en novembre", euros("561,30"))
    );
    assert_eq!(spending.title, "Achats de novembre");
    assert_eq!(spending.meta, "hors taxes, d'apr\u{E8}s 6 factures lues");
    let (laiterie, emballages, chocolatier) = (
        &spending.suppliers[0],
        &spending.suppliers[4],
        &spending.suppliers[5],
    );
    assert_eq!(
        row(laiterie),
        (
            "Laiterie exemple",
            "2 factures",
            Some(percent("55,3").as_str()),
            Some(euros("310,50").as_str())
        )
    );
    assert_eq!(laiterie.supplier_id, supplier_id::LAITERIE);
    assert_eq!(laiterie.share_drawn.as_deref(), Some("55.32"));
    assert!(!laiterie.has_no_invoice);
    assert_eq!(
        row(emballages),
        (
            "Emballages exemple",
            "1 facture",
            Some(percent("4,3").as_str()),
            Some(euros("24,00").as_str())
        )
    );
    assert_eq!(
        row(chocolatier),
        ("Chocolatier exemple", "aucune facture", None, None)
    );
    assert!(chocolatier.has_no_invoice);
    assert_eq!(chocolatier.share_drawn, None);
    assert_eq!(spending.total_heading, "Total");
    assert_eq!(spending.total_shown, euros("561,30"));
}

#[tokio::test]
async fn ac1_october_chosen_is_391_00_and_a_month_not_written_as_one_is_refused_on_month() {
    let loaded = Loaded::with_the_example_data().await;

    let october = loaded
        .spending(Some("2026-10"), SpendingPeriodGiven::Month)
        .await;

    assert_eq!(october.title, "Achats d'octobre");
    assert_eq!(october.total_shown, euros("391,00"));
    assert_eq!(october.periods[0].shown, "Octobre");
    assert!(october.months[1].is_chosen);
    let ports = loaded.purchasing.ports().await;
    for written in ["novembre", "2026-13", "2026-1", "26-11"] {
        let refused = read_spending_inner(
            ports.unit,
            &VatOfTheVenue(ports.unit),
            ports.station_time,
            Some(written.to_string()),
            SpendingPeriodGiven::Month,
        )
        .await
        .expect_err("not a month");
        let ErrorDto::InvalidInput { data, .. } = refused else {
            panic!("{written} refused otherwise: {refused:?}");
        };
        assert_eq!(data.field, "month", "{written}");
    }
}

#[tokio::test]
async fn ac1_a_month_without_an_invoice_is_read_as_nothing_bought_and_chosen_among_the_months() {
    let loaded = Loaded::with_the_example_data().await;

    let december = loaded
        .spending(Some("2026-12"), SpendingPeriodGiven::Month)
        .await;
    let august = loaded
        .spending(Some("2026-08"), SpendingPeriodGiven::ThreeMonths)
        .await;

    assert_eq!(december.month, "2026-12");
    assert_eq!(december.periods[0].shown, "D\u{E9}cembre");
    assert!(december.periods[0].is_chosen);
    let months: Vec<(&str, &str, bool)> = december
        .months
        .iter()
        .map(|one| (one.month.as_str(), one.shown.as_str(), one.is_chosen))
        .collect();
    assert_eq!(
        months,
        [
            ("2026-09", "Septembre", false),
            ("2026-10", "Octobre", false),
            ("2026-11", "Novembre", false),
            ("2026-12", "D\u{E9}cembre", true),
        ]
    );
    assert_eq!(december.title, "Achats de d\u{E9}cembre");
    assert_eq!(december.meta, "hors taxes, aucune facture lue");
    assert_eq!(december.total_shown, euros("0,00"));
    assert!(december.suppliers.iter().all(|one| one.has_no_invoice));
    let chosen: Vec<&str> = august
        .months
        .iter()
        .filter(|one| one.is_chosen)
        .map(|one| one.month.as_str())
        .collect();
    assert_eq!(chosen, ["2026-08"]);
    assert_eq!(august.months[0].month, "2026-08");
    assert_eq!(august.months.len(), 4);
}

#[tokio::test]
async fn ac2_laiterie_exemple_s_month_with_its_months_and_what_is_bought_there_most() {
    let loaded = Loaded::with_the_example_data().await;

    let laiterie = loaded
        .spending_of(supplier_id::LAITERIE, SpendingPeriodGiven::Month)
        .await;

    assert_eq!(laiterie.name, "Laiterie exemple");
    assert_eq!(
        laiterie.note.as_deref(),
        Some("Minimum de commande : 60 \u{20AC}")
    );
    assert_eq!(laiterie.figure_title, "Achats de novembre");
    assert_eq!(laiterie.amount_shown, euros("310,50"));
    assert_eq!(laiterie.unit_shown.as_deref(), Some("hors taxes"));
    assert_eq!(
        laiterie.sentence,
        format!("2 factures, {} des achats du mois.", percent("55,3"))
    );
    assert_eq!(laiterie.months_title, "Par mois");
    let months: Vec<_> = laiterie.months.iter().map(line).collect();
    let (november, october, september) = (euros("310,50"), euros("182,00"), euros("179,00"));
    assert_eq!(
        months,
        [
            ("Novembre", None, november.as_str()),
            ("Octobre", None, october.as_str()),
            ("Septembre", None, september.as_str()),
        ]
    );
    let total = euros("671,50");
    assert_eq!(
        line(&laiterie.months_total),
        ("Sur 3 mois", None, total.as_str())
    );
    assert_eq!(laiterie.bought_most_title, "Ce qui s'y ach\u{E8}te le plus");
    assert_eq!(laiterie.bought_most_meta, "novembre");
    let bought: Vec<_> = laiterie.bought_most.iter().map(line).collect();
    let (butter, milk, rest) = (euros("282,00"), euros("24,00"), euros("4,50"));
    assert_eq!(
        bought,
        [
            ("Beurre doux 82 %", Some("30 plaques"), butter.as_str()),
            ("Lait entier", Some("24 briques"), milk.as_str()),
            ("Le reste", Some("PARTICIPATION LIVRAISON"), rest.as_str()),
        ]
    );
    assert_eq!(laiterie.nothing_bought_shown, None);
}

#[tokio::test]
async fn ac3_three_months_are_1_131_30_laiterie_exemple_first_at_59_4() {
    let loaded = Loaded::with_the_example_data().await;

    let spending = loaded
        .spending(None, SpendingPeriodGiven::ThreeMonths)
        .await;

    assert_eq!(
        spending.subtitle,
        format!("6 fournisseurs, {} d'achats sur 3 mois", euros("1 131,30"))
    );
    assert_eq!(spending.title, "Achats sur 3 mois");
    assert_eq!(spending.meta, "hors taxes, d'apr\u{E8}s 10 factures lues");
    assert!(spending.periods[1].is_chosen);
    assert_eq!(
        row(&spending.suppliers[0]),
        (
            "Laiterie exemple",
            "4 factures",
            Some(percent("59,4").as_str()),
            Some(euros("671,50").as_str())
        )
    );
    let laiterie = loaded
        .spending_of(supplier_id::LAITERIE, SpendingPeriodGiven::ThreeMonths)
        .await;
    assert_eq!(
        laiterie.sentence,
        format!("4 factures, {} des achats sur 3 mois.", percent("59,4"))
    );
    assert_eq!(laiterie.bought_most_meta, "sur 3 mois");
    let twelve = loaded
        .spending(None, SpendingPeriodGiven::TwelveMonths)
        .await;
    assert_eq!(twelve.total_shown, euros("1 131,30"));
    let of_twelve = loaded
        .spending_of(supplier_id::LAITERIE, SpendingPeriodGiven::TwelveMonths)
        .await;
    assert_eq!(of_twelve.months.len(), 12);
    assert_eq!(of_twelve.months[11].label, "D\u{E9}cembre 2025");
    assert_eq!(of_twelve.months_total.label, "Sur 12 mois");
}

#[tokio::test]
async fn ac3_at_a_venue_not_subject_to_vat_no_answer_says_hors_taxes_and_laiterie_exemple_s_month_is_327_58()
 {
    let loaded = Loaded::with_the_example_data().await;
    let ports = loaded.purchasing.ports().await;

    let spending = read_spending_inner(
        ports.unit,
        &NotSubjectToVat,
        ports.station_time,
        None,
        SpendingPeriodGiven::Month,
    )
    .await
    .expect("the spending")
    .expect("invoices recorded");
    let laiterie = read_spending_of_supplier_inner(
        ports.unit,
        &NotSubjectToVat,
        ports.station_time,
        supplier_id::LAITERIE,
        None,
        SpendingPeriodGiven::Month,
    )
    .await
    .expect("the spending of Laiterie exemple")
    .expect("invoices recorded");

    for answer in [
        serde_json::to_string(&spending).expect("JSON"),
        serde_json::to_string(&laiterie).expect("JSON"),
    ] {
        assert!(!answer.contains("hors taxes"), "{answer}");
        assert!(!answer.contains("HT"), "{answer}");
    }
    assert_eq!(spending.meta, "d'apr\u{E8}s 6 factures lues");
    assert_eq!(spending.suppliers[0].name, "Laiterie exemple");
    assert_eq!(spending.suppliers[0].amount_shown, Some(euros("327,58")));
    assert_eq!(laiterie.amount_shown, euros("327,58"));
    assert_eq!(laiterie.unit_shown, None);
}

#[tokio::test]
async fn ac4_a_station_without_any_invoice_recorded_answers_none_and_an_unknown_supplier_is_refused()
 {
    let loaded = Loaded::without_an_invoice().await;
    let ports = loaded.purchasing.ports().await;
    let supplier = create_supplier_inner(
        &ports,
        SupplierCreation {
            name: "Laiterie exemple".to_string(),
            note: None,
        },
    )
    .await
    .expect("a supplier");

    let spending = loaded
        .spending_or_none(None, SpendingPeriodGiven::Month)
        .await;
    let of_three = loaded
        .spending_or_none(Some("2026-11"), SpendingPeriodGiven::ThreeMonths)
        .await;
    let of_the_supplier = loaded
        .spending_of_or_its_refusal(
            supplier.id.parse().expect("an identifier"),
            SpendingPeriodGiven::Month,
        )
        .await;
    let unknown = loaded
        .spending_of_or_its_refusal(
            Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00e8),
            SpendingPeriodGiven::Month,
        )
        .await;

    assert_eq!(spending, None);
    assert_eq!(of_three, None);
    assert_eq!(of_the_supplier, Ok(None));
    let Err(ErrorDto::UnknownSupplier { message }) = unknown else {
        panic!("an unknown supplier is refused: {unknown:?}");
    };
    assert!(
        message.contains("00000000-0000-4000-8000-0000000000e8"),
        "{message}"
    );
}

#[tokio::test]
async fn ac4_an_unknown_supplier_is_refused_at_a_station_with_invoices() {
    let loaded = Loaded::with_the_example_data().await;

    let unknown = loaded
        .spending_of_or_its_refusal(
            Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00e8),
            SpendingPeriodGiven::Month,
        )
        .await;

    let refused = serde_json::to_value(unknown.expect_err("refused")).expect("JSON");
    assert_eq!(refused["kind"], "unknown_supplier");
}

#[tokio::test]
async fn ac2_chocolatier_exemple_without_an_invoice_in_november_says_so_under_its_figure_and_for_what_is_bought()
 {
    let loaded = Loaded::with_the_example_data().await;

    let chocolatier = loaded
        .spending_of(supplier_id::CHOCOLATIER, SpendingPeriodGiven::Month)
        .await;

    assert_eq!(chocolatier.name, "Chocolatier exemple");
    assert_eq!(chocolatier.amount_shown, euros("0,00"));
    assert_eq!(chocolatier.sentence, "Aucune facture en novembre.");
    assert!(chocolatier.bought_most.is_empty());
    assert_eq!(
        chocolatier.nothing_bought_shown.as_deref(),
        Some("Aucun achat en novembre.")
    );
    let october = euros("74,00");
    assert_eq!(
        chocolatier.months.iter().map(line).collect::<Vec<_>>()[1],
        ("Octobre", None, october.as_str())
    );
}

#[tokio::test]
async fn ac2_a_line_whose_offer_is_gone_since_comes_apart_from_the_rest_and_the_two_sum_to_it() {
    let loaded = Loaded::with_the_example_data().await;
    delete_offer_inner(&loaded.purchasing.ports().await, offer_id::LAIT_ENTIER)
        .await
        .expect("the offer of the milk deleted");

    let laiterie = loaded
        .spending_of(supplier_id::LAITERIE, SpendingPeriodGiven::Month)
        .await;

    let bought: Vec<_> = laiterie.bought_most.iter().map(line).collect();
    let (butter, rest, gone) = (euros("282,00"), euros("4,50"), euros("24,00"));
    assert_eq!(
        bought,
        [
            ("Beurre doux 82 %", Some("30 plaques"), butter.as_str()),
            ("Le reste", Some("PARTICIPATION LIVRAISON"), rest.as_str()),
            (
                "Offres supprim\u{E9}es depuis",
                Some("1 ligne"),
                gone.as_str()
            ),
        ]
    );
    // 282,00 € of butter, then 4,50 € and 24,00 €: the 28,50 € of the rest, 310,50 € in all.
    assert_eq!(laiterie.amount_shown, euros("310,50"));
}
