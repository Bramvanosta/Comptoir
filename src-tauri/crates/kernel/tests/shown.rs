//! The cases of `shown-numbers.test.ts`, each kept with its words, and the texts the catalog of the
//! interface (`quantity.*`, `perUnit.*`, `recipes.page.unit.*`, `recipes.list.per.*`,
//! `recipes.page.cost.per.*`, `activity.detail.minutes`), `Intl.DateTimeFormat("fr-FR")` and
//! `Intl.ListFormat("fr")` give, written here as Node 26.13.1 gave them through
//! `shown-quantity.ts`, `unit-price-shown.ts`, `shown-numbers.ts`, `names-in-french.ts` (removed in
//! CPT-05.9), `said-names.ts` and i18next. Where the Rust departs from them on purpose, the test
//! says so.

use comptoir_kernel::{
    Amount, CalendarDay, DrawnPart, Duration, Quantity, Ratio, Unit, UnitPrice, drawn_bar,
    joined_in_french, listed_in_french, said_day, said_day_beside, share_for_drawing, shown_amount,
    shown_amount_in_a_sentence, shown_amount_of_a_bill, shown_amount_of_a_bill_value,
    shown_amount_per_reference_unit, shown_amount_to_the_euro, shown_amount_value,
    shown_by_reference_unit, shown_count, shown_day, shown_day_beside, shown_day_of_the_year,
    shown_duration, shown_minutes, shown_month, shown_month_of_the_year, shown_number,
    shown_number_to_decimals, shown_number_to_the_unit, shown_per_reference_unit, shown_percent,
    shown_percentage, shown_percentage_to_the_unit, shown_quantity, shown_quantity_value,
    shown_range_to_the_euro, shown_reference_unit, shown_share, shown_unit, shown_unit_price,
    shown_unit_price_amount, shown_weight, shown_with_its_noun,
};

// What French writes between the groups of three digits, and before the symbol of the euro.
const GROUPS: &str = "\u{202F}";
const BEFORE_THE_EURO: &str = "\u{A0}";

/// An exact number, as `exact` of the TypeScript test writes it.
fn exact(numerator: i64, denominator: i64) -> Ratio {
    Ratio::of(numerator, denominator)
}

fn euros(numerator: i64, denominator: i64) -> Amount {
    Amount::of_euros(exact(numerator, denominator))
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).expect("a day of the calendar")
}

#[test]
fn ac1_an_amount_as_a_screen_shows_it() {
    let past_a_float = Amount::of_euros(Ratio::of(
        "12345678901234567891"
            .parse::<comptoir_kernel::BigInt>()
            .expect("digits"),
        100,
    ));
    let cases = [
        (
            "9,40 € for 94/10",
            euros(94, 10),
            format!("9,40{BEFORE_THE_EURO}€"),
        ),
        (
            "0,89 € for 89/100",
            euros(89, 100),
            format!("0,89{BEFORE_THE_EURO}€"),
        ),
        (
            "0,00 € for a free sample",
            euros(0, 1),
            format!("0,00{BEFORE_THE_EURO}€"),
        ),
        (
            "its groups of three digits",
            euros(123_456_789, 100),
            format!("1{GROUPS}234{GROUPS}567,89{BEFORE_THE_EURO}€"),
        ),
        (
            "half a cent rounded up, away from zero",
            euros(1, 200),
            format!("0,01{BEFORE_THE_EURO}€"),
        ),
        (
            "less than half a cent rounded down",
            euros(1, 300),
            format!("0,00{BEFORE_THE_EURO}€"),
        ),
        (
            "a third rounded to the cent",
            euros(1, 3),
            format!("0,33{BEFORE_THE_EURO}€"),
        ),
        (
            "a number past the precision of a float, exactly",
            past_a_float,
            format!(
                "123{GROUPS}456{GROUPS}789{GROUPS}012{GROUPS}345{GROUPS}678,91{BEFORE_THE_EURO}€"
            ),
        ),
    ];
    for (case, amount, shown) in cases {
        assert_eq!(shown_amount(&amount), shown, "writes {case}");
    }
}

#[test]
fn ac1_a_unit_price_as_a_screen_shows_it() {
    let cases = [
        (
            "0,003 € a piece for a lot of 1000 at 3 €",
            euros(3, 1000),
            "0,003",
        ),
        (
            "its first two significant digits under a cent",
            euros(45, 10_000),
            "0,0045",
        ),
        (
            "a third of a cent to two significant digits",
            euros(1, 300),
            "0,0033",
        ),
        (
            "half of the last digit rounded away from zero",
            euros(1, 8000),
            "0,00013",
        ),
        ("a cent once rounded", euros(995, 100_000), "0,01"),
        ("the cent from one cent up", euros(1, 100), "0,01"),
        ("the cent above", euros(94, 10), "9,40"),
        ("a price of zero to the cent", euros(0, 1), "0,00"),
    ];
    for (case, amount, value) in cases {
        assert_eq!(
            shown_unit_price_amount(&amount),
            format!("{value}{BEFORE_THE_EURO}€"),
            "writes {case}"
        );
    }
}

#[test]
fn ac1_the_value_of_a_quantity_as_a_screen_shows_it() {
    let cases = [
        (
            "a whole number without decimals",
            exact(25, 1),
            "25".to_string(),
        ),
        (
            "its decimals without the zeros after them",
            exact(5, 2),
            "2,5".to_string(),
        ),
        (
            "a third to three decimals",
            exact(1, 3),
            "0,333".to_string(),
        ),
        (
            "its groups of three digits",
            exact(2500, 1),
            format!("2{GROUPS}500"),
        ),
    ];
    for (case, value, shown) in cases {
        assert_eq!(shown_quantity_value(&value), shown, "writes {case}");
    }
}

#[test]
fn ac1_a_day_as_a_screen_shows_it() {
    for (text, shown) in [
        ("2026-11-12", "12 nov. 2026"),
        ("2026-09-08", "8 sept. 2026"),
        ("2026-01-01", "1 janv. 2026"),
        ("2025-12-31", "31 d\u{E9}c. 2025"),
    ] {
        assert_eq!(shown_day(&day(text)), shown, "writes {text} as {shown}");
    }
}

/// Recette rc.5, entry 32: the axis of the curve of the prices marks a month alone, and the
/// first month it shows of a year with its year.
#[test]
fn a_month_as_the_axis_of_a_curve_marks_it() {
    for (text, month, of_the_year) in [
        ("2026-03-01", "mars", "mars 2026"),
        ("2026-02-15", "f\u{E9}vr.", "f\u{E9}vr. 2026"),
        ("2025-12-01", "d\u{E9}c.", "d\u{E9}c. 2025"),
    ] {
        assert_eq!(shown_month(&day(text)), month, "writes {text}");
        assert_eq!(
            shown_month_of_the_year(&day(text)),
            of_the_year,
            "writes {text}"
        );
    }
}

#[test]
fn ac1_a_day_without_its_year_as_a_curve_labels_it() {
    for (text, shown) in [("2026-09-04", "4 sept."), ("2026-11-12", "12 nov.")] {
        assert_eq!(
            shown_day_of_the_year(&day(text)),
            shown,
            "writes {text} as {shown}"
        );
    }
}

#[test]
fn ac1_the_share_of_a_part_as_a_bar_says_it() {
    // Examples: the tart of the mockup, 6,15 € of 9,20 €, and parts on an exact half.
    let total = exact(92, 10);
    let cases = [
        (
            "67 % for 6,15 € of 9,20 €",
            exact(615, 100),
            total.clone(),
            "67",
        ),
        (
            "2 % for 0,19 € of 9,20 €",
            exact(19, 100),
            total.clone(),
            "2",
        ),
        (
            "an exact half of a percent rounded up, away from zero",
            exact(1, 8),
            exact(1, 1),
            "13",
        ),
        ("the whole", total.clone(), total, "100"),
    ];
    for (case, part, whole, percent) in cases {
        assert_eq!(
            shown_share(&part, &whole),
            Some(format!("{percent}\u{A0}%")),
            "says {case}"
        );
    }
}

#[test]
fn ac1_the_share_of_a_part_as_a_bar_draws_it() {
    let cases = [
        (
            "66,85 for 6,15 € of 9,20 €",
            exact(615, 100),
            exact(92, 10),
            "66.85",
        ),
        ("33,33 for a third", exact(1, 1), exact(3, 1), "33.33"),
        (
            "an exact half of a hundredth rounded up",
            exact(1, 800),
            exact(1, 1),
            "0.13",
        ),
    ];
    for (case, part, whole, width) in cases {
        assert_eq!(
            share_for_drawing(&part, &whole).as_deref(),
            Some(width),
            "draws {case}"
        );
    }
}

#[test]
fn a_share_drawn_is_written_as_svg_writes_a_number_without_the_zeros_after_its_decimals() {
    assert_eq!(
        share_for_drawing(&exact(1, 1), &exact(1, 1)).as_deref(),
        Some("100")
    );
    assert_eq!(
        share_for_drawing(&exact(1, 10), &exact(1, 1)).as_deref(),
        Some("10")
    );
    assert_eq!(
        share_for_drawing(&exact(1, 1000), &exact(1, 1)).as_deref(),
        Some("0.1")
    );
}

#[test]
fn a_whole_of_zero_has_no_share() {
    assert_eq!(shown_share(&exact(0, 1), &exact(0, 1)), None);
    assert_eq!(share_for_drawing(&exact(0, 1), &exact(0, 1)), None);
}

#[test]
fn an_amount_in_a_field_is_written_without_its_symbol() {
    assert_eq!(shown_amount_value(&euros(94, 10)), "9,40");
    assert_eq!(
        shown_amount_value(&euros(123_456_789, 100)),
        format!("1{GROUPS}234{GROUPS}567,89")
    );
}

#[test]
fn a_percentage_is_written_to_one_decimal() {
    assert_eq!(shown_percent(&exact(53, 10)), "5,3");
    assert_eq!(shown_percent(&exact(1, 20)), "0,1");
    assert_eq!(shown_percent(&exact(20, 1)), "20,0");
    assert_eq!(shown_percent(&exact(1000, 1)), format!("1{GROUPS}000,0"));
}

#[test]
fn a_percentage_is_written_with_its_sign_after_a_space_that_never_breaks() {
    assert_eq!(shown_percentage(&exact(15, 2)), "7,5\u{A0}%");
    assert_eq!(
        shown_percentage(&exact(1000, 1)),
        format!("1{GROUPS}000,0\u{A0}%")
    );
    assert_eq!(shown_percentage(&exact(-1, 20)), "-0,1\u{A0}%");
}

#[test]
fn a_share_of_a_thousand_percent_is_written_with_its_groups() {
    assert_eq!(
        shown_share(&exact(10, 1), &exact(1, 1)),
        Some(format!("1{GROUPS}000\u{A0}%"))
    );
}

#[test]
fn a_value_below_zero_keeps_its_minus_unless_it_rounds_to_zero() {
    // As the TypeScript writes them: a hyphen-minus, dropped when nothing is left once rounded.
    assert_eq!(
        shown_amount(&euros(-1, 200)),
        format!("-0,01{BEFORE_THE_EURO}€")
    );
    assert_eq!(
        shown_amount(&euros(-1, 300)),
        format!("0,00{BEFORE_THE_EURO}€")
    );
    assert_eq!(shown_percent(&exact(-1, 20)), "-0,1");
    assert_eq!(shown_quantity_value(&exact(-5, 2)), "-2,5");
    assert_eq!(shown_quantity_value(&exact(-1, 10_000)), "0");
    assert_eq!(
        shown_unit_price_amount(&euros(-45, 10_000)),
        format!("-0,0045{BEFORE_THE_EURO}€")
    );
}

#[test]
fn the_smallest_quantity_and_price_are_written_as_the_interface_wrote_them() {
    assert_eq!(shown_quantity_value(&exact(1, 2000)), "0,001");
    assert_eq!(shown_quantity_value(&exact(1, 10_000)), "0");
    assert_eq!(
        shown_unit_price_amount(&euros(1, 1_000_000_000)),
        format!("0,000000001{BEFORE_THE_EURO}€")
    );
}

#[test]
fn ac2_a_quantity_of_0_1_1_5_and_2_in_each_unit_is_written_as_the_catalog_writes_it() {
    let cases = [
        (Unit::Gram, ["0 g", "1 g", "1,5 g", "2 g"]),
        (Unit::Kilogram, ["0 kg", "1 kg", "1,5 kg", "2 kg"]),
        (Unit::Millilitre, ["0 ml", "1 ml", "1,5 ml", "2 ml"]),
        (Unit::Litre, ["0 l", "1 l", "1,5 l", "2 l"]),
        (
            Unit::Piece,
            [
                "0 pi\u{E8}ce",
                "1 pi\u{E8}ce",
                "1,5 pi\u{E8}ce",
                "2 pi\u{E8}ces",
            ],
        ),
    ];
    for (unit, shown) in cases {
        let values = [exact(0, 1), exact(1, 1), exact(3, 2), exact(2, 1)];
        for (value, text) in values.into_iter().zip(shown) {
            assert_eq!(shown_quantity(&Quantity::of(value, unit)), text, "{unit}");
        }
    }
}

#[test]
fn ac2_the_plural_of_a_unit_is_taken_from_the_whole_part_written_whatever_its_sign() {
    let piece = |value| shown_quantity(&Quantity::of(value, Unit::Piece));

    // The value as written, rounded to three decimals, gives the plural: 1,9996 is written `2`,
    // which is plural, where the interface took the exact value and wrote `2 pièce`.
    assert_eq!(piece(exact(19_996, 10_000)), "2 pi\u{E8}ces");
    assert_eq!(piece(exact(19_994, 10_000)), "1,999 pi\u{E8}ce");
    assert_eq!(piece(exact(-19_996, 10_000)), "-2 pi\u{E8}ces");
    assert_eq!(piece(exact(-19_994, 10_000)), "-1,999 pi\u{E8}ce");
    assert_eq!(piece(exact(-4, 10_000)), "0 pi\u{E8}ce");

    assert_eq!(
        piece(exact(1_000_000, 1)),
        format!("1{GROUPS}000{GROUPS}000 pi\u{E8}ces")
    );
    assert_eq!(piece(exact(-1, 1)), "-1 pi\u{E8}ce");
    assert_eq!(piece(exact(-3, 2)), "-1,5 pi\u{E8}ce");
    assert_eq!(piece(exact(-2, 1)), "-2 pi\u{E8}ces");
    assert_eq!(piece(exact(5, 2)), "2,5 pi\u{E8}ces");
}

#[test]
fn ac2_a_unit_price_in_each_unit_is_written_for_its_reference_quantity() {
    // Example: 9,40 € for the reference quantity, given in each unit: a person reads a price per
    // kilogram, per litre or per piece, as the API answers it today.
    let cases = [
        (Quantity::of(1000, Unit::Gram), "kg"),
        (Quantity::of(1, Unit::Kilogram), "kg"),
        (Quantity::of(1000, Unit::Millilitre), "l"),
        (Quantity::of(1, Unit::Litre), "l"),
        (Quantity::of(1, Unit::Piece), "pi\u{E8}ce"),
    ];
    for (quantity, per) in cases {
        let price = UnitPrice::of(&euros(94, 10), &quantity).expect("a quantity above zero");
        assert_eq!(
            shown_unit_price(&price),
            format!("9,40{BEFORE_THE_EURO}€ / {per}"),
            "{}",
            quantity.unit()
        );
    }
    // Below a cent per kilogram, given per gram: 9 € for 2 000 000 g, 0,0045 € a kilogram.
    let gram =
        UnitPrice::of(&euros(9, 1), &Quantity::of(2_000_000, Unit::Gram)).expect("above zero");
    assert_eq!(
        shown_unit_price(&gram),
        format!("0,0045{BEFORE_THE_EURO}€ / kg")
    );
    // Below a cent, with its first two significant digits: a piece of a lot of 1000 at 3 €.
    let piece = UnitPrice::of(&euros(3, 1), &Quantity::of(1000, Unit::Piece)).expect("above zero");
    assert_eq!(
        shown_unit_price(&piece),
        format!("0,003{BEFORE_THE_EURO}€ / pi\u{E8}ce")
    );
}

#[test]
fn ac2_the_word_of_a_unit_is_the_one_the_list_of_components_writes() {
    // `recipes.page.unit.*`, its plural `piece_one` and `piece_other` taken from the value.
    let cases = [
        (Unit::Gram, ["g", "g", "g"]),
        (Unit::Kilogram, ["kg", "kg", "kg"]),
        (Unit::Millilitre, ["ml", "ml", "ml"]),
        (Unit::Litre, ["l", "l", "l"]),
        (Unit::Piece, ["pi\u{E8}ce", "pi\u{E8}ce", "pi\u{E8}ces"]),
    ];
    for (unit, words) in cases {
        let values = [exact(1, 1), exact(3, 2), exact(2, 1)];
        for (value, word) in values.into_iter().zip(words) {
            assert_eq!(shown_unit(&Quantity::of(value, unit)), word, "{unit}");
        }
    }
}

#[test]
fn ac2_the_reference_unit_is_the_one_the_recipes_write_after_a_price_and_a_cost() {
    // `recipes.list.per.*` and `recipes.page.cost.per.*` of the reference unit of each unit.
    let cases = [
        (Unit::Gram, "/ kg", "par kg"),
        (Unit::Kilogram, "/ kg", "par kg"),
        (Unit::Millilitre, "/ l", "par l"),
        (Unit::Litre, "/ l", "par l"),
        (Unit::Piece, "/ pi\u{E8}ce", "par pi\u{E8}ce"),
    ];
    for (unit, per, by) in cases {
        assert_eq!(shown_per_reference_unit(unit), per, "{unit}");
        assert_eq!(shown_by_reference_unit(unit), by, "{unit}");
    }
}

#[test]
fn a_number_of_minutes_is_written_as_the_journal_wrote_it() {
    // `activity.detail.minutes`, its count written by i18next without groups.
    for (minutes, shown) in [
        (1, "1 min"),
        (25, "25 min"),
        (90, "90 min"),
        (1500, "1500 min"),
        (43_200, "43200 min"),
    ] {
        let duration = Duration::of_minutes(minutes, "the time").expect("a duration");
        assert_eq!(shown_minutes(&duration), shown);
    }
}

#[test]
fn cpt_07_9_ac2_a_time_of_a_step_is_written_in_minutes_below_an_hour_and_in_hours_from_it() {
    // The mockup of the steps (m1.html, view 3): `Travail 15 min`, `Repos 2 h`.
    for (minutes, shown) in [
        (1, "1 min"),
        (15, "15 min"),
        (59, "59 min"),
        (60, "1 h"),
        (65, "1 h 05"),
        (90, "1 h 30"),
        (120, "2 h"),
        (43_200, "720 h"),
    ] {
        let duration = Duration::of_minutes(minutes, "the time").expect("a duration");
        assert_eq!(shown_duration(&duration), shown, "{minutes}");
    }
    // A total of times is not bounded: its hours take the groups of a number.
    let total = (0..3).fold(
        Duration::of_minutes(43_200, "the time").expect("a duration"),
        |total, _| total.plus(Duration::of_minutes(43_200, "the time").expect("a duration")),
    );
    assert_eq!(shown_duration(&total), format!("2{GROUPS}880 h"));
}

fn drawn(start: &str, width: &str) -> DrawnPart {
    DrawnPart {
        start: start.to_string(),
        width: width.to_string(),
    }
}

#[test]
fn the_parts_of_a_bar_meet_where_the_sum_of_their_exact_shares_ends() {
    // Example: a tart of 9,20 € whose parts cost 6,15 €, 2,86 € and 0,19 €. The ends are 66,8478,
    // 97,9348 and 100 rounded: the second part is 31.08 wide, not its own 31.09.
    assert_eq!(
        drawn_bar(
            &[exact(615, 100), exact(286, 100), exact(19, 100)],
            &exact(92, 10)
        ),
        Some(vec![
            drawn("0", "66.85"),
            drawn("66.85", "31.08"),
            drawn("97.93", "2.07"),
        ])
    );
    // Three thirds: no gap and no overlap, the middle one takes the hundredth left.
    assert_eq!(
        drawn_bar(&[exact(1, 1), exact(1, 1), exact(1, 1)], &exact(3, 1)),
        Some(vec![
            drawn("0", "33.33"),
            drawn("33.33", "33.34"),
            drawn("66.67", "33.33"),
        ])
    );
}

#[test]
fn a_part_below_zero_is_drawn_back_from_where_the_one_before_ends() {
    assert_eq!(
        drawn_bar(&[exact(2, 1), exact(-1, 1)], &exact(1, 1)),
        Some(vec![drawn("0", "200"), drawn("200", "-100")])
    );
    // A sum below zero: the bar goes back before 0, then forward.
    assert_eq!(
        drawn_bar(&[exact(-1, 1), exact(2, 1)], &exact(1, 1)),
        Some(vec![drawn("0", "-100"), drawn("-100", "200")])
    );
}

#[test]
fn a_bar_of_no_part_is_empty_and_a_whole_of_zero_draws_none() {
    assert_eq!(drawn_bar(&[], &exact(1, 1)), Some(vec![]));
    assert_eq!(drawn_bar(&[exact(1, 1)], &exact(0, 1)), None);
}

#[test]
fn a_day_beside_a_figure_drops_its_year_in_the_year_of_today_alone() {
    let today = day("2026-11-30");
    assert_eq!(shown_day_beside(&day("2026-11-12"), &today), "12 nov.");
    assert_eq!(shown_day_beside(&day("2026-01-01"), &today), "1 janv.");
    assert_eq!(shown_day_beside(&day("2025-11-12"), &today), "12 nov. 2025");
}

#[test]
fn the_reference_unit_of_a_unit_is_written_alone() {
    assert_eq!(shown_reference_unit(Unit::Gram), "kg");
    assert_eq!(shown_reference_unit(Unit::Millilitre), "l");
    assert_eq!(shown_reference_unit(Unit::Piece), "pi\u{E8}ce");
}

#[test]
fn ac3_a_day_of_each_month_is_written_short_with_and_without_its_year() {
    let months = [
        "janv.",
        "f\u{E9}vr.",
        "mars",
        "avr.",
        "mai",
        "juin",
        "juil.",
        "ao\u{FB}t",
        "sept.",
        "oct.",
        "nov.",
        "d\u{E9}c.",
    ];
    for (at, month) in months.iter().enumerate() {
        let shown = day(&format!("2026-{:02}-15", at + 1));
        assert_eq!(shown_day(&shown), format!("15 {month} 2026"));
        assert_eq!(shown_day_of_the_year(&shown), format!("15 {month}"));
    }
}

#[test]
fn ac3_the_year_is_written_without_zeros_before_it() {
    assert_eq!(shown_day(&day("0001-01-01")), "1 janv. 1");
    assert_eq!(shown_day(&day("0099-03-01")), "1 mars 99");
    assert_eq!(shown_day(&day("9999-12-31")), "31 d\u{E9}c. 9999");
}

#[test]
fn ac4_names_are_joined_as_listed_in_french_and_said_names_join_them() {
    let quoted = |name: &str| format!("\u{AB}\u{202F}{name}\u{202F}\u{BB}");
    let (a, b, c, d) = (quoted("A"), quoted("B"), quoted("C"), quoted("D"));

    assert_eq!(listed_in_french::<&str>(&[]), "");
    assert_eq!(listed_in_french(&["A"]), a);
    assert_eq!(listed_in_french(&["A", "B"]), format!("{a} et {b}"));
    assert_eq!(
        listed_in_french(&["A", "B", "C"]),
        format!("{a}, {b} et {c}")
    );
    assert_eq!(
        listed_in_french(&["A".to_string(), "B".into(), "C".into(), "D".into()]),
        format!("{a}, {b}, {c} et {d}")
    );
}

#[test]
fn cpt_23_4_a_count_is_written_with_its_groups_and_the_plural_french_gives_its_number() {
    for (count, written) in [
        (0, "0 offre"),
        (1, "1 offre"),
        (2, "2 offres"),
        (9, "9 offres"),
        (1000, "1\u{202F}000 offres"),
    ] {
        assert_eq!(shown_count(count, "offre", "offres"), written, "{count}");
    }
    assert_eq!(shown_number(1), "1");
    assert_eq!(shown_number(12_345), format!("12{GROUPS}345"));
}

#[test]
fn cpt_23_4_an_amount_already_for_a_reference_quantity_is_written_as_a_unit_price() {
    assert_eq!(
        shown_amount_per_reference_unit(&euros(94, 10), Unit::Kilogram),
        format!("9,40{BEFORE_THE_EURO}\u{20AC} / kg")
    );
    assert_eq!(
        shown_amount_per_reference_unit(&euros(3, 1000), Unit::Piece),
        format!("0,003{BEFORE_THE_EURO}\u{20AC} / pi\u{E8}ce")
    );
}

#[test]
fn cpt_23_8_things_are_joined_as_french_joins_them_without_quotes() {
    assert_eq!(joined_in_french::<&str>(&[]), "");
    assert_eq!(joined_in_french(&["Pâte exemple"]), "Pâte exemple");
    assert_eq!(
        joined_in_french(&["Pâte exemple", "Crème exemple"]),
        "Pâte exemple et Crème exemple"
    );
    assert_eq!(
        joined_in_french(&["A".to_string(), "B".into(), "C".into()]),
        "A, B et C"
    );
}

#[test]
fn a_number_of_pieces_takes_its_noun_in_the_singular_for_0_and_1_and_as_typed_from_2() {
    let cases = [
        (exact(1, 1), "pi\u{E8}ces", "1 pi\u{E8}ce"),
        (exact(0, 1), "parts", "0 part"),
        (exact(3, 2), "parts", "1,5 part"),
        (exact(2, 1), "pi\u{E8}ces", "2 pi\u{E8}ces"),
        (exact(12, 1), "parts", "12 parts"),
        (exact(1, 1), "g\u{E2}teaux entiers", "1 g\u{E2}teau entiers"),
        (exact(1, 1), "tartelette", "1 tartelette"),
        (exact(1, 1), "s", "1 s"),
    ];
    for (value, noun, shown) in cases {
        assert_eq!(shown_with_its_noun(&value, noun), shown, "{noun}");
    }
}

/// CPT-12.8: a day a sentence says, `depuis le 1er nov. 2026`, writes the first of a month `1er`,
/// as French does, and drops its year beside a today of the same year alone.
#[test]
fn cpt_12_8_a_day_a_sentence_says_writes_the_first_of_a_month_1er() {
    assert_eq!(said_day(&day("2026-11-01")), "1er nov. 2026");
    assert_eq!(said_day(&day("2026-10-31")), "31 oct. 2026");
    let today = day("2026-12-01");
    assert_eq!(said_day_beside(&day("2026-09-01"), &today), "1er sept.");
    assert_eq!(said_day_beside(&day("2026-10-31"), &today), "31 oct.");
    assert_eq!(
        said_day_beside(&day("2025-09-01"), &today),
        "1er sept. 2025"
    );
}

/// CPT-12.8: a total or an amount before, said in a sentence, drops its cents when they are zero
/// once rounded: `1 035 € par mois`, `90 € avant`.
#[test]
fn cpt_12_8_an_amount_a_sentence_says_drops_cents_of_zero_alone() {
    for (amount, shown) in [
        (
            euros(1035, 1),
            format!("1{GROUPS}035{BEFORE_THE_EURO}\u{20AC}"),
        ),
        (euros(90, 1), format!("90{BEFORE_THE_EURO}\u{20AC}")),
        (
            euros(2071, 2),
            format!("1{GROUPS}035,50{BEFORE_THE_EURO}\u{20AC}"),
        ),
        (euros(1, 1000), format!("0{BEFORE_THE_EURO}\u{20AC}")),
        (euros(35, 3), format!("11,67{BEFORE_THE_EURO}\u{20AC}")),
    ] {
        assert_eq!(shown_amount_in_a_sentence(&amount), shown);
    }
}

/// CPT-11.8: a price of the kWh is written as its bill gives it, to the cent at least and with
/// the decimals it has beyond, six at most: `0,25 €`, `0,2516 €`.
#[test]
fn cpt_11_8_an_amount_of_a_bill_keeps_its_decimals_beyond_the_cent() {
    for (amount, value) in [
        (euros(1, 4), "0,25"),
        (euros(2516, 10000), "0,2516"),
        (euros(1, 10), "0,10"),
        (euros(3, 1), "3,00"),
        (euros(1, 3), "0,333333"),
        (euros(1234, 1), "1\u{202F}234,00"),
    ] {
        assert_eq!(shown_amount_of_a_bill_value(&amount), value);
        assert_eq!(
            shown_amount_of_a_bill(&amount),
            format!("{value}{BEFORE_THE_EURO}\u{20AC}")
        );
    }
}

#[test]
fn recette_m2_4_a_weight_is_written_in_grams_under_a_kilogram_and_in_kilograms_from_one() {
    let grams = |value| shown_weight(&Quantity::of(value, Unit::Gram));

    assert_eq!(grams(exact(250, 1)), "250 g");
    assert_eq!(grams(exact(1, 3)), "0,333 g");
    assert_eq!(grams(exact(9_999_994, 10_000)), "999,999 g");
    // 999,9996 g is written 1 000 g as grams: the kilogram is written instead.
    assert_eq!(grams(exact(9_999_996, 10_000)), "1 kg");
    assert_eq!(grams(exact(1_000, 1)), "1 kg");
    assert_eq!(grams(exact(1_240, 1)), "1,24 kg");
    assert_eq!(grams(exact(12_345_678, 1)), format!("12{GROUPS}345,678 kg"));
    assert_eq!(
        shown_weight(&Quantity::of(exact(3, 4), Unit::Kilogram)),
        "750 g"
    );
    assert_eq!(
        shown_weight(&Quantity::of(exact(2, 1), Unit::Piece)),
        "2 pi\u{E8}ces"
    );
}

#[test]
fn a_figure_of_the_forecast_is_rounded_to_the_euro_half_away_from_zero() {
    assert_eq!(
        shown_amount_to_the_euro(&euros(2_990_790, 100)),
        format!("29{GROUPS}908{BEFORE_THE_EURO}\u{20AC}")
    );
    assert_eq!(
        shown_amount_to_the_euro(&euros(1, 2)),
        format!("1{BEFORE_THE_EURO}\u{20AC}")
    );
    assert_eq!(
        shown_amount_to_the_euro(&euros(-1, 2)),
        format!("-1{BEFORE_THE_EURO}\u{20AC}")
    );
}

#[test]
fn a_share_of_the_forecast_is_a_whole_percentage() {
    assert_eq!(shown_percentage_to_the_unit(&exact(14, 1)), "14\u{A0}%");
    assert_eq!(shown_percentage_to_the_unit(&exact(9, 2)), "5\u{A0}%");
}

#[test]
fn the_range_of_an_estimate_is_written_to_the_euro_its_symbol_after_the_high_one() {
    assert_eq!(
        shown_range_to_the_euro(&euros(120, 1), &euros(240, 1)),
        format!("120 \u{E0} 240{BEFORE_THE_EURO}\u{20AC}")
    );
    assert_eq!(
        shown_range_to_the_euro(&euros(2_999, 2), &euros(4_000, 1)),
        format!("1{GROUPS}500 \u{E0} 4{GROUPS}000{BEFORE_THE_EURO}\u{20AC}")
    );
}

#[test]
fn hours_of_the_forecast_are_written_to_the_unit() {
    assert_eq!(shown_number_to_the_unit(&exact(115, 1)), "115");
    assert_eq!(
        shown_number_to_the_unit(&exact(2_761, 2)),
        format!("1{GROUPS}381")
    );
}

#[test]
fn a_number_is_written_to_the_decimals_given_half_away_from_zero_its_zeros_kept() {
    assert_eq!(shown_number_to_decimals(&exact(63_467, 10_000), 1), "6,3");
    assert_eq!(shown_number_to_decimals(&exact(3, 10), 2), "0,30");
    assert_eq!(shown_number_to_decimals(&exact(9, 4), 1), "2,3");
    assert_eq!(
        shown_number_to_decimals(&exact(41_301_671, 20_000), 0),
        format!("2{GROUPS}065")
    );
}
