//! A program reads the file of reference cases: each case gives its recipe, its lines and its total,
//! and a case it cannot read whole is refused naming its line. The cases of
//! `reference-cases.test.ts`, one test each.

use comptoir_example_data::{PerUnit, ReferenceCase, ReferenceLine, parse_reference_cases};
use comptoir_kernel::{Amount, Quantity, Ratio, Unit, UnitPrice};

// A case of one recipe, valid, as the lines of a file: the tests change one line and read it.
const HEADING: usize = 3;
const YIELD: usize = 5;
const FIRST_ROW: usize = 9;
const SECOND_ROW: usize = 10;
const TOTAL: usize = 12;
const PER_UNIT: usize = 14;

fn a_case() -> Vec<&'static str> {
    vec![
        "# Reference cases, an example",
        "",
        "## Meringue italienne",
        "",
        "Yield: 600 g",
        "",
        "| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |",
        "| --- | --- | --- | --- | --- | --- | --- |",
        "| Citron vert | 1 piece | 60 % | 2,5 pieces | 200 g | no price | no price |",
        "| Sucre semoule | 500 g |  | 500 g |  | 1,35 € / kg | 0,675 € |",
        "",
        "Total: 0,675 €",
        "",
        "Per unit: 1,13 € per kg, rounded to the cent",
    ]
}

/// The case with its line of a number replaced, or removed when given no text.
fn with_line(number: usize, text: Option<&'static str>) -> String {
    let mut lines = a_case();
    match text {
        Some(text) => lines[number - 1] = text,
        None => {
            lines.remove(number - 1);
        }
    }
    lines.join("\n")
}

/// The case with a line added after its last one.
fn with_line_added(text: &'static str) -> String {
    let mut lines = a_case();
    lines.push(text);
    lines.join("\n")
}

fn refusal_of(text: &str) -> String {
    match parse_reference_cases(text) {
        Ok(_) => "no refusal".to_string(),
        Err(malformed) => malformed.to_string(),
    }
}

#[test]
fn reads_a_case_its_recipe_its_yield_its_lines_its_total_and_its_cost_per_unit() {
    let read = parse_reference_cases(&a_case().join("\n")).expect("the case is read");

    assert_eq!(
        read,
        [ReferenceCase {
            recipe: "Meringue italienne".to_string(),
            r#yield: Quantity::of(600, Unit::Gram),
            lines: vec![
                ReferenceLine {
                    component: "Citron vert".to_string(),
                    quantity: Quantity::of(1, Unit::Piece),
                    loss: Some(Ratio::from(60)),
                    bought: Quantity::of(Ratio::of(5, 2), Unit::Piece),
                    converted: Some(Quantity::of(200, Unit::Gram)),
                    unit_price: None,
                    cost: None,
                },
                ReferenceLine {
                    component: "Sucre semoule".to_string(),
                    quantity: Quantity::of(500, Unit::Gram),
                    loss: None,
                    bought: Quantity::of(500, Unit::Gram),
                    converted: None,
                    unit_price: Some(
                        UnitPrice::of(&Amount::of_cents(135), &Quantity::of(1, Unit::Kilogram))
                            .expect("a unit price"),
                    ),
                    cost: Some(Amount::of_cents(675).times(&Ratio::of(1, 10))),
                },
            ],
            total: Amount::of_cents(675).times(&Ratio::of(1, 10)),
            per_unit: PerUnit {
                amount: Amount::of_cents(113),
                unit: Unit::Kilogram,
            },
        }]
    );
}

#[test]
fn refuses_each_malformed_line_naming_its_line() {
    let refused = [
        (
            "a line of six cells",
            with_line(
                SECOND_ROW,
                Some("| Sucre semoule | 500 g |  | 500 g | 1,35 € / kg | 0,675 € |"),
            ),
            SECOND_ROW,
            "a line has 7 cells, its component first",
        ),
        (
            "a line of eight cells",
            with_line(
                SECOND_ROW,
                Some("| Sucre semoule | 500 g |  | 500 g |  | 1,35 € / kg | 0,675 € | x |"),
            ),
            SECOND_ROW,
            "a line has 7 cells, its component first",
        ),
        (
            "a line without its component",
            with_line(
                SECOND_ROW,
                Some("|  | 500 g |  | 500 g |  | 1,35 € / kg | 0,675 € |"),
            ),
            SECOND_ROW,
            "a line has 7 cells, its component first",
        ),
        (
            "a unit it does not know",
            with_line(YIELD, Some("Yield: 600 gr")),
            YIELD,
            "\"gr\" is not a unit: expected g, kg, ml, l or piece",
        ),
        (
            "a number that is not one",
            with_line(
                SECOND_ROW,
                Some("| Sucre semoule | 5,0,0 g |  | 500 g |  | 1,35 € / kg | 0,675 € |"),
            ),
            SECOND_ROW,
            "\"5,0,0\" is not a decimal number",
        ),
        (
            "an amount without its euro sign",
            with_line(TOTAL, Some("Total: 0,675")),
            TOTAL,
            "\"0,675\" does not have the shape",
        ),
        (
            "no price in the cell of a loss",
            with_line(
                SECOND_ROW,
                Some("| Sucre semoule | 500 g | no price | 500 g |  | 1,35 € / kg | 0,675 € |"),
            ),
            SECOND_ROW,
            "\"no price\" does not have the shape",
        ),
        (
            "no price in the cell of a converted quantity",
            with_line(
                SECOND_ROW,
                Some("| Sucre semoule | 500 g |  | 500 g | no price | 1,35 € / kg | 0,675 € |"),
            ),
            SECOND_ROW,
            "\"no price\" does not have the shape",
        ),
        (
            "a second yield",
            with_line_added("Yield: 1 kg"),
            PER_UNIT + 1,
            "the case has one yield",
        ),
        (
            "a second total",
            with_line_added("Total: 1 €"),
            PER_UNIT + 1,
            "the case has one total",
        ),
        (
            "a second cost per unit",
            with_line_added("Per unit: 1 € per kg, rounded to the cent"),
            PER_UNIT + 1,
            "the case has one cost per unit",
        ),
    ];
    for (what, text, line, message) in refused {
        let refusal = refusal_of(&text);

        assert!(
            refusal.starts_with(&format!("reference-cases.md, line {line}: ")),
            "{what}: {refusal}"
        );
        assert!(refusal.contains(message), "{what}: {refusal}");
    }
}

#[test]
fn refuses_a_case_without_a_yield_a_line_a_total_or_a_cost_per_unit_naming_its_heading() {
    let without_its_lines: String = a_case()
        .into_iter()
        .enumerate()
        .filter(|(index, _)| ![FIRST_ROW, SECOND_ROW].contains(&(index + 1)))
        .map(|(_, line)| line)
        .collect::<Vec<_>>()
        .join("\n");
    for (what, text) in [
        ("no yield", with_line(YIELD, None)),
        ("no line", without_its_lines),
        ("no total", with_line(TOTAL, None)),
        ("no cost per unit", with_line(PER_UNIT, None)),
    ] {
        assert_eq!(
            refusal_of(&text),
            format!(
                "reference-cases.md, line {HEADING}: the case of Meringue italienne needs a yield, a table of lines, a total and a cost per unit"
            ),
            "{what}"
        );
    }
}
