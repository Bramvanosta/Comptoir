//! The set is fictional: every e-mail it and its reference cases write is in `exemple.test`, the
//! venue and every supplier are named as examples, and every channel, appliance and fixed charge
//! bears a common name, no brand nor business. The cases of `fictional-only.test.ts`, and CPT-14.9
//! AC5, and those of the forecast (CPT-27.19 AC1) and of the labels (CPT-26.15 AC1).

use comptoir_example_data::{ExampleSaleWay, REFERENCE_CASES_FILE, example_data, invoice_files};

const EXAMPLE_DOMAIN: &str = "exemple.test";
const EXAMPLE_NAME: &str = " exemple";

/// Every e-mail a text holds: a word around an `@`, a word ending at a space or a quote.
fn e_mails_in(text: &str) -> Vec<&str> {
    text.split(|c: char| c.is_whitespace() || c == '"')
        .filter(|word| {
            word.split_once('@')
                .is_some_and(|(name, domain)| !name.is_empty() && !domain.is_empty())
        })
        .collect()
}

/// Whether an e-mail is in the example domain, or one of its subdomains.
fn is_an_example(e_mail: &str) -> bool {
    e_mail.rsplit_once('@').is_some_and(|(_, domain)| {
        domain == EXAMPLE_DOMAIN || domain.ends_with(&format!(".{EXAMPLE_DOMAIN}"))
    })
}

#[test]
fn writes_every_e_mail_of_the_set_and_of_its_reference_cases_in_exemple_test() {
    // Every text of the set, wherever it sits in it, as its debug form writes it, each between
    // quotes.
    let texts = [
        format!("{:?}", example_data()),
        REFERENCE_CASES_FILE.to_string(),
    ];
    let e_mails: Vec<&str> = texts.iter().flat_map(|text| e_mails_in(text)).collect();

    assert_eq!(
        e_mails
            .into_iter()
            .filter(|e_mail| !is_an_example(e_mail))
            .collect::<Vec<_>>(),
        Vec::<&str>::new()
    );
}

#[test]
fn reads_an_e_mail_wherever_a_text_of_the_set_writes_it() {
    // Examples, written for the test: the reading the test above rests on.
    let text = format!(
        "{:?}",
        (
            "Écrire à commandes@fournisseur.exemple.test",
            "x@fournisseur.invalid"
        )
    );

    assert_eq!(
        e_mails_in(&text),
        [
            "commandes@fournisseur.exemple.test",
            "x@fournisseur.invalid"
        ]
    );
    assert!(is_an_example("commandes@fournisseur.exemple.test"));
    assert!(!is_an_example("x@fournisseur.invalid"));
    assert!(!is_an_example("x@notexemple.test"));
}

#[test]
fn names_every_supplier_and_the_venue_as_an_example() {
    let data = example_data();
    let names: Vec<&str> = std::iter::once(data.venue.name)
        .chain(data.suppliers.iter().map(|supplier| supplier.name))
        .collect();

    assert_eq!(
        names
            .into_iter()
            .filter(|name| !name.ends_with(EXAMPLE_NAME))
            .collect::<Vec<_>>(),
        Vec::<&str>::new()
    );
}

/// Whether a name is a common one, as an example writes it: a capital at its start alone, where a
/// brand, a business or a person would bear one further on, and no figure, as a model would.
fn is_a_common_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .skip(1)
            .all(|c| !c.is_uppercase() && !c.is_ascii_digit())
}

#[test]
fn cpt_14_9_ac5_names_no_supplier_venue_channel_appliance_or_charge_other_than_an_example() {
    let data = example_data();
    let examples: Vec<&str> = std::iter::once(data.venue.name)
        .chain(data.suppliers.iter().map(|supplier| supplier.name))
        .collect();
    let common: Vec<&str> = data
        .channels
        .iter()
        .map(|channel| channel.name)
        .chain(data.appliances.iter().map(|appliance| appliance.name))
        .chain(data.fixed_charges.iter().map(|charge| charge.name))
        .collect();

    assert_eq!(
        examples
            .into_iter()
            .filter(|name| !name.ends_with(EXAMPLE_NAME))
            .chain(common.into_iter().filter(|name| !is_a_common_name(name)))
            .collect::<Vec<_>>(),
        Vec::<&str>::new()
    );
    assert_eq!(
        (
            data.channels.len(),
            data.appliances.len(),
            data.fixed_charges.len()
        ),
        (4, 5, 7)
    );
}

/// CPT-29.11 AC4: each invoice is of a supplier of the set, each file of an invoice names it as an
/// example, says it is fictional and writes no e-mail but in the example domain.
#[test]
fn cpt_29_11_ac4_every_invoice_and_its_file_name_a_supplier_of_the_set_as_an_example() {
    let data = example_data();
    let supplier_of = |id| {
        data.suppliers
            .iter()
            .find(|supplier| supplier.id == id)
            .map(|supplier| supplier.name)
    };
    let mut written: Vec<(&str, &str)> = data
        .invoices
        .iter()
        .map(|invoice| {
            (
                invoice.file_name,
                supplier_of(invoice.supplier_id).unwrap_or("no supplier of the set"),
            )
        })
        .collect();
    written.push((
        data.invoice_to_read.file_name,
        data.invoice_to_read
            .as_read
            .supplier_proposed
            .unwrap_or("no supplier proposed"),
    ));

    assert_eq!(written.len(), invoice_files().len());
    for (file, supplier) in written {
        let bytes = &invoice_files()
            .into_iter()
            .find(|written| written.name == file)
            .unwrap_or_else(|| panic!("no file {file}"))
            .bytes;
        let text = String::from_utf8_lossy(bytes);
        assert!(supplier.ends_with(EXAMPLE_NAME), "{file}: {supplier}");
        assert!(
            text.contains(&format!("({})", supplier.to_uppercase())),
            "{file} does not name {supplier}"
        );
        assert!(text.contains("(Facture fictive"), "{file}");
        assert!(
            e_mails_in(&text).into_iter().all(is_an_example),
            "{file} writes an e-mail outside the example domain"
        );
    }
    assert_eq!(
        data.invoice_to_read.as_read.supplier_written,
        "LAITERIE EXEMPLE"
    );
}

#[test]
fn tells_a_common_name_from_a_brand_a_business_or_a_model() {
    // Examples, written for the test: the reading the test above rests on.
    assert!(is_a_common_name("Four ventilé"));
    assert!(is_a_common_name("Expert-comptable"));
    assert!(!is_a_common_name("Four Marque exemple"));
    assert!(!is_a_common_name("Cabinet Nom exemple"));
    assert!(!is_a_common_name("Batteur X200"));
    assert!(!is_a_common_name(""));
}

/// The words of a note that cite where a figure comes from, a document or a body a real one would
/// name: such a note names it as an example.
const WORDS_OF_A_SOURCE: [&str; 6] = [
    "contrat",
    "devis",
    "sondage",
    "proposition",
    "aide",
    "réseau",
];

/// The tax the forecast names by its initials, as everyone writes it, no business nor person.
const A_TAX_BY_ITS_INITIALS: &str = "CFE";

/// CPT-27.19 AC1: the forecast names no person, business or place: every sale, charge, person of
/// the staff, investment, loan, aid, helper and scenario bears a common name, the one tax by its
/// initials, and every note that cites a document or a body names it as an example.
#[test]
fn cpt_27_19_ac1_the_forecast_bears_common_names_and_each_note_citing_a_source_names_it_as_an_example()
 {
    let data = example_data();
    let forecast = &data.forecast;
    let mut names: Vec<&str> = forecast.sales.iter().map(|sale| sale.name).collect();
    let mut notes: Vec<&str> = forecast.sales.iter().filter_map(|sale| sale.note).collect();
    for sale in &forecast.sales {
        if let ExampleSaleWay::Gathering {
            helper: Some(helper),
            ..
        } = &sale.way
        {
            names.push(helper.name);
        }
    }
    names.extend(forecast.charges.iter().map(|charge| charge.name));
    notes.extend(forecast.charges.iter().filter_map(|charge| charge.note));
    names.extend(forecast.staff.iter().map(|person| person.name));
    notes.extend(forecast.staff.iter().filter_map(|person| person.note));
    names.extend(
        forecast
            .investments
            .iter()
            .map(|investment| investment.name),
    );
    names.extend(
        forecast
            .investments
            .iter()
            .map(|investment| investment.category),
    );
    notes.extend(
        forecast
            .investments
            .iter()
            .filter_map(|investment| investment.note),
    );
    names.extend(forecast.financing.loans.iter().map(|loan| loan.name));
    notes.extend(forecast.financing.loans.iter().filter_map(|loan| loan.note));
    names.extend(forecast.financing.aids.iter().map(|aid| aid.name));
    notes.extend(forecast.financing.aids.iter().filter_map(|aid| aid.note));
    names.extend(forecast.scenarios.iter().map(|scenario| scenario.name));
    names.extend(data.categories.iter().map(|category| category.name));

    assert_eq!(
        names
            .iter()
            .filter(|name| !is_a_common_name(name) && **name != A_TAX_BY_ITS_INITIALS)
            .collect::<Vec<_>>(),
        Vec::<&&str>::new()
    );
    let citing: Vec<&&str> = notes
        .iter()
        .filter(|note| {
            let lower = note.to_lowercase();
            WORDS_OF_A_SOURCE.iter().any(|word| lower.contains(word))
        })
        .collect();
    assert_eq!(citing.len(), 7, "{citing:?}");
    assert_eq!(
        citing
            .into_iter()
            .filter(|note| !note.contains(EXAMPLE_NAME))
            .collect::<Vec<_>>(),
        Vec::<&&str>::new()
    );
}

/// CPT-26.15 AC1: the facts of the labels name no product nor brand: each name on the label is
/// written in common words, without a capital a brand or a person would bear, and the label the
/// values come from is that of a supplier of the set, named as an example.
#[test]
fn cpt_26_15_ac1_the_names_on_the_label_bear_common_words_and_the_values_come_from_a_supplier_named_as_an_example()
 {
    let data = example_data();
    let labels: Vec<&str> = data
        .articles
        .iter()
        .filter_map(|article| article.label_name)
        .collect();
    let sources: Vec<&str> = data
        .articles
        .iter()
        .filter_map(|article| article.nutrition.as_ref()?.offer_id)
        .map(|offer_id| {
            let offer = data
                .offers
                .iter()
                .find(|offer| offer.id == offer_id)
                .unwrap_or_else(|| panic!("no offer {offer_id}"));
            data.suppliers
                .iter()
                .find(|supplier| supplier.id == offer.supplier_id)
                .map_or("no supplier of the set", |supplier| supplier.name)
        })
        .collect();

    assert_eq!(labels.len(), 8);
    assert_eq!(
        labels
            .into_iter()
            .filter(|label| label.chars().any(char::is_uppercase))
            .collect::<Vec<_>>(),
        Vec::<&str>::new()
    );
    assert_eq!(sources.len(), 12);
    assert_eq!(
        sources
            .into_iter()
            .filter(|supplier| !supplier.ends_with(EXAMPLE_NAME))
            .collect::<Vec<_>>(),
        Vec::<&str>::new()
    );
}
