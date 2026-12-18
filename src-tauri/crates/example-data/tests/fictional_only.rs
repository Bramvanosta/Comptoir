//! The set is fictional: every e-mail it and its reference cases write is in `exemple.test`, the
//! venue and every supplier are named as examples, and every channel, appliance and fixed charge
//! bears a common name, no brand nor business. The cases of `fictional-only.test.ts`, and CPT-14.9
//! AC5.

use comptoir_example_data::{REFERENCE_CASES_FILE, example_data, invoice_files};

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
