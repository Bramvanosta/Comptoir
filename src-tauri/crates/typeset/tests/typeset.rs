//! CPT-27.26: a Typst source and its data compiled into a PDF, read back by a reader of PDF.
//!
//! Every source, name and figure here is an example written for the test, on a fictional case.

use comptoir_typeset::{Date, Error, Image, Problem, TEXT, TITLES, page_count, typeset};
use lopdf::{Document, Object, ObjectId};
use serde_json::{Map, Value, json};

/// The date the examples are drawn up on.
fn drawn_up() -> Date {
    Date::new(2026, 11, 30).expect("a day that exists")
}

fn data(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(entries) => entries,
        _ => panic!("the data of an example is an object"),
    }
}

fn compiled(source: &str, value: Value) -> Vec<u8> {
    typeset(source, &data(value), &[], drawn_up()).unwrap_or_else(|error| panic!("{error}"))
}

fn read(pdf: &[u8]) -> Document {
    Document::load_mem(pdf).expect("a PDF a reader opens")
}

/// The pages, in their order.
fn pages(document: &Document) -> Vec<ObjectId> {
    document.get_pages().into_values().collect()
}

/// The size of a page in millimetres, rounded to the tenth, from its media box, its own or the one
/// it inherits.
fn size_in_mm(document: &Document, page: ObjectId) -> (f64, f64) {
    let mut node = document
        .get_dictionary(page)
        .expect("a page is a dictionary");
    let media_box = loop {
        if let Ok(found) = node.get(b"MediaBox") {
            break found.as_array().expect("a media box is an array").clone();
        }
        let parent = node
            .get(b"Parent")
            .and_then(Object::as_reference)
            .expect("a page without a media box has a parent");
        node = document
            .get_dictionary(parent)
            .expect("a parent is a dictionary");
    };
    let number = |object: &Object| object.as_float().expect("a number of the media box") as f64;
    let mm = |points: f64| (points * 25.4 / 72.0 * 10.0).round() / 10.0;
    (
        mm(number(&media_box[2]) - number(&media_box[0])),
        mm(number(&media_box[3]) - number(&media_box[1])),
    )
}

/// The names of the faces a page embeds, without the tag of their subset (`ABCDEF+`).
fn faces(document: &Document, page: ObjectId) -> Vec<String> {
    let mut names: Vec<String> = document
        .get_page_fonts(page)
        .expect("the fonts of a page")
        .values()
        .map(|font| {
            let name = font
                .get(b"BaseFont")
                .and_then(Object::as_name)
                .expect("a font has a name");
            let name = String::from_utf8_lossy(name).to_string();
            match name.split_once('+') {
                Some((_, face)) => face.to_string(),
                None => name,
            }
        })
        .collect();
    names.sort();
    names
}

/// The text of a page as a reader extracts it.
fn text(document: &Document, number: u32) -> String {
    document
        .extract_text(&[number])
        .expect("the text of a page")
}

/// The creation date the PDF writes in its information dictionary.
fn creation_date(document: &Document) -> String {
    let info = document
        .trailer
        .get(b"Info")
        .and_then(Object::as_reference)
        .expect("the PDF has an information dictionary");
    let date = document
        .get_dictionary(info)
        .and_then(|info| info.get(b"CreationDate"))
        .and_then(Object::as_str)
        .expect("the information dictionary has a creation date");
    String::from_utf8_lossy(date).to_string()
}

fn one_landscape_page() -> String {
    format!(
        "#set page(paper: \"a4\", flipped: true)\n\
         #text(font: \"{TITLES}\", weight: 800, size: 28pt)[Le dossier d'exemple]\n\n\
         #text(font: \"{TEXT}\")[Une phrase d'exemple, écrite pour le test.]\n"
    )
}

/// AC1: one A4 landscape page, a title in Bricolage Grotesque and a sentence in Inter.
#[test]
fn ac1_a_landscape_page_of_a4_embeds_the_two_faces() {
    let document = read(&compiled(&one_landscape_page(), json!({})));

    let pages = pages(&document);
    assert_eq!(pages.len(), 1);
    assert_eq!(size_in_mm(&document, pages[0]), (297.0, 210.0));
    assert_eq!(
        faces(&document, pages[0]),
        ["BricolageGrotesque-ExtraBold", "Inter-Regular"]
    );
}

/// AC1: the data is read by the source as `sys.inputs`, and an image given beside the source by
/// its name.
#[test]
fn ac1_the_source_reads_its_data_and_the_images_given_beside_it() {
    let source = format!(
        "#set page(paper: \"a4\", flipped: true)\n\
         #set text(font: \"{TEXT}\")\n\
         #image(\"logo.svg\", width: 2cm)\n\
         #sys.inputs.venue, #sys.inputs.months.len() mois, #sys.inputs.rate\n"
    );
    let logo = b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"><rect width=\"10\" height=\"10\" fill=\"#5b2a4a\"/></svg>";
    let pdf = typeset(
        &source,
        &data(json!({ "venue": "Salon exemple", "months": [1, 2, 3], "rate": 0.5 })),
        &[Image {
            name: "logo.svg",
            bytes: logo,
        }],
        drawn_up(),
    )
    .unwrap_or_else(|error| panic!("{error}"));

    let document = read(&pdf);
    assert!(
        text(&document, 1).contains("Salon exemple, 3 mois, 0.5"),
        "{}",
        text(&document, 1)
    );
}

/// AC2: the same source, data and date give the same bytes, dated the day given.
#[test]
fn ac2_the_same_source_data_and_date_give_the_same_bytes_dated_the_day_given() {
    let source = format!(
        "{}\n#datetime.today().display(\"[day]/[month]/[year]\")\n",
        one_landscape_page()
    );
    let value = json!({ "venue": "Salon exemple" });

    let first = compiled(&source, value.clone());
    let second = compiled(&source, value.clone());
    assert!(first == second, "two compilations differ");

    let document = read(&first);
    assert!(
        creation_date(&document).starts_with("D:20261130"),
        "{}",
        creation_date(&document)
    );
    assert!(text(&document, 1).contains("30/11/2026"));

    let another_day = typeset(
        &source,
        &data(value),
        &[],
        Date::new(2027, 1, 4).expect("a day that exists"),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(creation_date(&read(&another_day)).starts_with("D:20270104"));
}

/// AC3: a table of forty rows runs past its page, its head repeated on the next, and a name in
/// accents and a "€" are extracted as given.
#[test]
fn ac3_a_long_table_repeats_its_head_and_the_text_keeps_its_accents_and_the_euro() {
    let source = format!(
        "#set page(paper: \"a4\", flipped: true)\n\
         #set text(font: \"{TEXT}\")\n\
         #table(\n\
           columns: (1fr, auto),\n\
           table.header(repeat: true, [*Désignation*], [*Montant*]),\n\
           ..sys.inputs.rows.map(row => (row.name, row.amount)).flatten(),\n\
         )\n"
    );
    let rows: Vec<Value> = (1..=40)
        .map(|n| json!({ "name": format!("Crème brûlée n°{n}, à la pistache"), "amount": format!("{n},50 €") }))
        .collect();

    let document = read(&compiled(&source, json!({ "rows": rows })));

    assert!(pages(&document).len() >= 2);
    let first = text(&document, 1);
    let second = text(&document, 2);
    assert!(first.contains("Désignation"), "{first}");
    assert!(second.contains("Désignation"), "{second}");
    assert!(second.contains("Montant"), "{second}");
    assert!(first.contains("Crème brûlée n°1, à la pistache"), "{first}");
    assert!(first.contains("1,50 €"), "{first}");
    assert!(second.contains("40,50 €"), "{second}");
}

/// AC4: a function that does not exist is answered with its line and Typst's message.
#[test]
fn ac4_a_function_that_does_not_exist_is_a_typed_error_on_its_line() {
    let source = "#set text(font: \"Inter\")\nUne ligne d'exemple.\n#nowhere()\n";

    assert_eq!(
        typeset(source, &Map::new(), &[], drawn_up()),
        Err(Error::Source(vec![Problem {
            line: Some(3),
            message: "unknown variable: nowhere".to_string(),
        }]))
    );
}

/// AC4: a package is never fetched and a file never read: both are typed errors on their line.
#[test]
fn ac4_a_package_or_a_file_read_is_a_typed_error_and_nothing_is_fetched() {
    let package = "Une ligne d'exemple.\n#import \"@preview/example:0.1.0\": *\n";
    let file = "Une ligne d'exemple.\n\n#read(\"/etc/hosts\")\n";

    assert_eq!(
        typeset(package, &Map::new(), &[], drawn_up()),
        Err(Error::Source(vec![Problem {
            line: Some(2),
            message: "package not found (searched for @preview/example:0.1.0)".to_string(),
        }]))
    );
    assert_eq!(
        typeset(file, &Map::new(), &[], drawn_up()),
        Err(Error::Source(vec![Problem {
            line: Some(3),
            message: "file not found (searched at /etc/hosts)".to_string(),
        }]))
    );
}

/// CPT-26.12: the pages a source lays out are counted without a PDF, a page more saying that a
/// text does not hold in the page of a label given; an error of the source is typed as `typeset`
/// types it.
#[test]
fn the_pages_a_source_lays_out_are_counted_a_text_too_long_taking_a_page_more() {
    let source = "#set page(width: 70mm, height: 42.3mm, margin: 2mm)\n\
                  #set text(font: \"Inter\", size: 6.35pt)\n\
                  #for _ in range(sys.inputs.lines) [Une ligne d'exemple, sur un cas fictif. ]\n";

    let short = page_count(source, &data(json!({ "lines": 3 })), &[], drawn_up());
    let long = page_count(source, &data(json!({ "lines": 200 })), &[], drawn_up());

    assert_eq!(short, Ok(1));
    assert!(long.as_ref().is_ok_and(|pages| *pages > 1), "{long:?}");
    assert_eq!(
        page_count("#nowhere()\n", &Map::new(), &[], drawn_up()),
        Err(Error::Source(vec![Problem {
            line: Some(1),
            message: "unknown variable: nowhere".to_string(),
        }]))
    );
}
