//! What a screen shows of a value, written in French by the core: an amount, a unit price, a
//! quantity with its unit and its plural, a number of minutes, a percentage, a share and where it is
//! drawn, a day, names joined in a sentence.
//! The interface shows these texts as they are and writes none of them (decisions.md, "The
//! interface only shows"). A value is rounded here only, half away from zero, and never computed
//! with again.
//!
//! The groups of digits, the abbreviations of the months and the joining of names are those of the
//! French data of the CLDR, as `Intl` gives them in French, written here as rules: three digits a
//! group from the first thousand, a narrow space that never breaks between groups, the months of
//! `Intl.DateTimeFormat("fr-FR")` with `month: "short"`, and `et` before the last name.

use num_bigint::{BigInt, BigUint, Sign as BigIntSign};

use crate::amount::Amount;
use crate::calendar_day::CalendarDay;
use crate::duration::Duration;
use crate::quantity::{Quantity, Unit};
use crate::ratio::Ratio;
use crate::unit_price::UnitPrice;

/// The words French writes before an amount that misses something: it is at least that amount.
pub const AT_LEAST: &str = "au moins";

/// A colon as French writes it, after a narrow space that never breaks: `Retenue : oui`.
pub const BEFORE_A_COLON: &str = "\u{202F}:";

const DECIMAL_BASE: u32 = 10;
const CENTS: u32 = 2;
const CENTS_IN_A_EURO: u32 = 100;
// The decimals a quantity is shown with at most: a gram of a kilogram, a millilitre of a litre.
const QUANTITY_DECIMALS: u32 = 3;
const GRAMS_IN_A_KILOGRAM: u32 = 1_000;
// The decimals a percentage is shown with.
const PERCENT_DECIMALS: u32 = 1;
const PERCENT: u32 = 100;
// A share drawn on a bar is rounded to a hundredth of a percent: finer than a pixel of any bar.
const DRAWING_DECIMALS: u32 = 2;
// The digits of a group of the whole part.
const DIGITS_OF_A_GROUP: usize = 3;

// French writes a comma before the decimals; a narrow space that never breaks between the groups
// of digits, as `Intl.NumberFormat("fr-FR")` does; and a space that never breaks before the symbol
// of the euro and before the sign of a percentage.
const DECIMAL_SEPARATOR: char = ',';
const BETWEEN_GROUPS: char = '\u{202F}';
const EURO: &str = "\u{A0}\u{20AC}";
const PERCENT_SIGN: &str = "\u{A0}%";
// A share drawn is a number of SVG, which writes a point before its decimals.
const DRAWING_SEPARATOR: char = '.';
// The minus of a value below zero, as the interface wrote it: a hyphen-minus.
const MINUS: &str = "-";

// The months of a day written short, as `Intl.DateTimeFormat("fr-FR", { month: "short" })` gives
// them.
const MONTHS: [&str; 12] = [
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

// A name in a sentence is between the quotes of French, a narrow space that never breaks inside
// them; names are joined as `Intl.ListFormat("fr", { type: "conjunction" })` joins them.
const OPENING_QUOTE: &str = "\u{AB}\u{202F}";
const CLOSING_QUOTE: &str = "\u{202F}\u{BB}";
const BETWEEN_NAMES: &str = ", ";
const BEFORE_THE_LAST_NAME: &str = " et ";

/// A whole number in French: its groups of three digits, a narrow space that never breaks between
/// them.
fn grouped(whole: &BigInt) -> String {
    let digits = whole.to_string();
    let mut shown = String::with_capacity(digits.len() * 2);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(DIGITS_OF_A_GROUP) {
            shown.push(BETWEEN_GROUPS);
        }
        shown.push(digit);
    }
    shown
}

/// A ratio rounded to a number of decimals, half away from zero, as it is written: whether it is
/// below zero once rounded (a value that rounds to zero is not), and its magnitude as a whole
/// number of the last of its decimals.
struct Rounded {
    negative: bool,
    magnitude: BigInt,
    decimals: u32,
}

impl Rounded {
    fn of(value: &Ratio, decimals: u32) -> Self {
        let (numerator, denominator) = (value.numerator(), value.denominator());
        let below_zero = numerator.sign() == BigIntSign::Minus;
        let magnitude = BigInt::from(numerator.magnitude().clone());
        let scale = BigInt::from(DECIMAL_BASE).pow(decimals);
        // Half away from zero on the magnitude: floor((2n + d) / 2d) is floor(n / d + 1/2).
        let two = BigInt::from(2);
        let magnitude = (&two * magnitude * scale + denominator) / (&two * denominator);
        Self {
            negative: below_zero && magnitude.sign() != BigIntSign::NoSign,
            magnitude,
            decimals,
        }
    }

    fn scale(&self) -> BigInt {
        BigInt::from(DECIMAL_BASE).pow(self.decimals)
    }

    /// The whole part of the value as it is written, without its sign: `1` for `-1,999`.
    fn whole(&self) -> BigInt {
        &self.magnitude / self.scale()
    }

    /// The decimals as they are written, padded with zeros: `050` for `2,050`.
    fn fraction(&self) -> String {
        let width = usize::try_from(self.decimals).expect("a few decimals fit a usize");
        format!("{:0>width$}", (&self.magnitude % self.scale()).to_string())
    }

    fn sign(&self) -> &'static str {
        if self.negative { MINUS } else { "" }
    }

    /// The value with its sign, as a whole number of the last of its decimals.
    fn signed(&self) -> BigInt {
        if self.negative {
            -&self.magnitude
        } else {
            self.magnitude.clone()
        }
    }

    /// In French: the sign, the groups of the whole part, then a comma and the decimals.
    fn in_french(&self) -> String {
        if self.decimals == 0 {
            format!("{}{}", self.sign(), grouped(&self.whole()))
        } else {
            format!(
                "{}{}{DECIMAL_SEPARATOR}{}",
                self.sign(),
                grouped(&self.whole()),
                self.fraction()
            )
        }
    }
}

/// The ratio rounded to the decimals given, half away from zero, in French: the groups of its whole
/// part, then a comma and its decimals. The minus of a value below zero that rounds to zero is
/// dropped.
fn shown_decimal(value: &Ratio, decimals: u32) -> String {
    Rounded::of(value, decimals).in_french()
}

/// A decimal text without the zeros at the end of its decimals, and without its separator when no
/// other decimal is left: `2,500` is `2,5`, `25,000` is `25`.
fn without_trailing_zeros(shown: &str, separator: char) -> String {
    match shown.split_once(separator) {
        Some((whole, fraction)) => {
            let fraction = fraction.trim_end_matches('0');
            if fraction.is_empty() {
                whole.to_string()
            } else {
                format!("{whole}{separator}{fraction}")
            }
        }
        None => shown.to_string(),
    }
}

/// An amount in euros rounded to the cent, as French writes it: `1 234,50 €`.
pub fn shown_amount(amount: &Amount) -> String {
    format!("{}{EURO}", shown_amount_value(amount))
}

/// An amount in euros rounded to the cent as a sentence says a total or an amount before: without
/// its cents when they are zero once rounded, `1 035 €`, `90 €`, with them otherwise, `1 035,50 €`.
pub fn shown_amount_in_a_sentence(amount: &Amount) -> String {
    let shown = shown_amount_value(amount);
    let whole = shown
        .strip_suffix(",00")
        .map_or(shown.as_str(), |whole| whole);
    format!("{whole}{EURO}")
}

/// An amount in euros rounded to the euro, half away from zero, as a figure of the forecast is
/// written: `29 908 €`, `1 035 €`.
pub fn shown_amount_to_the_euro(amount: &Amount) -> String {
    format!("{}{EURO}", shown_decimal(amount.euros(), 0))
}

/// A low and a high amount, each rounded to the euro half away from zero, as the range of an
/// estimate of the forecast is written, the symbol after the high one alone: `120 à 240 €`.
pub fn shown_range_to_the_euro(low: &Amount, high: &Amount) -> String {
    format!(
        "{} \u{E0} {}",
        shown_decimal(low.euros(), 0),
        shown_amount_to_the_euro(high)
    )
}

/// A number rounded half away from zero to the unit, as a figure of the forecast counted in hours
/// is written: `115`, `1 380`.
pub fn shown_number_to_the_unit(value: &Ratio) -> String {
    shown_decimal(value, 0)
}

/// A number rounded half away from zero to the decimals given, its zeros kept, as a nutrition
/// value is written by the rounding of its declaration: `6,3`, `0,30`, `2 065`.
pub fn shown_number_to_decimals(value: &Ratio, decimals: u32) -> String {
    shown_decimal(value, decimals)
}

/// An amount in euros rounded to the cent without its symbol, as a field holds it for a person to
/// change: `9,40`.
pub fn shown_amount_value(amount: &Amount) -> String {
    shown_decimal(amount.euros(), CENTS)
}

/// The most decimals an amount typed from a bill is written with: a price of the kWh is given to
/// the ten-thousandth of a euro (`0,2516`), and two more keep what a person might type.
const DECIMALS_OF_A_BILL: u32 = 6;

/// An amount in euros as a bill writes it, without its symbol: to the cent at least, with the
/// decimals it has beyond, six at most, the zeros after the cents dropped: `0,25`, `0,2516`. What
/// a field holds for a person to change a price of the kWh.
pub fn shown_amount_of_a_bill_value(amount: &Amount) -> String {
    let shown = shown_decimal(amount.euros(), DECIMALS_OF_A_BILL);
    let Some((whole, fraction)) = shown.split_once(DECIMAL_SEPARATOR) else {
        return shown;
    };
    let cents = usize::try_from(CENTS).expect("two decimals fit a usize");
    let trimmed = fraction.trim_end_matches('0');
    let fraction = if trimmed.len() < cents {
        &fraction[..cents]
    } else {
        trimmed
    };
    format!("{whole}{DECIMAL_SEPARATOR}{fraction}")
}

/// An amount in euros as a bill writes it: `0,25 €`, `0,2516 €`.
pub fn shown_amount_of_a_bill(amount: &Amount) -> String {
    format!("{}{EURO}", shown_amount_of_a_bill_value(amount))
}

/// The decimals that show the first two significant digits of a number below one cent and above
/// zero (`0,0045`): its first significant decimal, then one more.
fn decimals_of_two_significant_digits(value: &Ratio) -> u32 {
    let magnitude = value.numerator().magnitude();
    let denominator = value.denominator().magnitude();
    let mut decimals = 1;
    while magnitude * BigUint::from(DECIMAL_BASE).pow(decimals) < *denominator {
        decimals += 1;
    }
    decimals + 1
}

/// The amount of a unit price as French writes it: to the cent like any amount, but below one cent
/// with the decimals that show its first two significant digits, rounded half away from zero, the
/// zeros after them dropped (`0,003 €` a piece of a lot of 1000 at 3 €, `0,0045 €`), so that it
/// never reads as nothing.
pub fn shown_unit_price_amount(amount: &Amount) -> String {
    let euros = amount.euros();
    let is_below_a_cent = !euros.is_zero()
        && euros.numerator().magnitude() * CENTS_IN_A_EURO < *euros.denominator().magnitude();
    if !is_below_a_cent {
        return shown_amount(amount);
    }
    let shown = shown_decimal(euros, decimals_of_two_significant_digits(euros));
    format!(
        "{}{EURO}",
        without_trailing_zeros(&shown, DECIMAL_SEPARATOR)
    )
}

/// The reference unit of a unit after a unit price, as the list of recipes writes it: `/ kg` for a
/// mass, `/ l` for a volume, `/ pièce` for pieces.
pub fn shown_per_reference_unit(unit: Unit) -> String {
    format!("/ {}", shown_reference_unit(unit))
}

/// The word of the reference unit of a unit, alone, as a price written apart from its amount
/// names it: `kg`, `l`, `pièce`.
pub fn shown_reference_unit(unit: Unit) -> &'static str {
    word_of(unit.reference_quantity().unit(), false)
}

/// The reference unit of a unit after a cost per unit, as the cost of a recipe writes it: `par kg`,
/// `par l`, `par pièce`.
pub fn shown_by_reference_unit(unit: Unit) -> String {
    format!("par {}", word_of(unit.reference_quantity().unit(), false))
}

/// A unit price for the reference quantity of its unit, which is what a person reads (per
/// kilogram, not per gram): `9,40 € / kg`, `0,25 € / pièce`.
pub fn shown_unit_price(price: &UnitPrice) -> String {
    let reference = price.unit().reference_quantity();
    let amount = price
        .amount_for(&reference, None)
        .expect("the reference quantity of a unit is of its dimension");
    shown_amount_per_reference_unit(&amount, price.unit())
}

/// The amount of a unit price already given for the reference quantity of a unit, written as a
/// unit price: `9,40 € / kg` for an amount per kilogram of an article in grams or kilograms.
pub fn shown_amount_per_reference_unit(amount: &Amount, unit: Unit) -> String {
    format!(
        "{} {}",
        shown_unit_price_amount(amount),
        shown_per_reference_unit(unit)
    )
}

/// A whole number of things as French writes it, alone: its groups of three digits, `1 000`.
pub fn shown_number(count: u64) -> String {
    grouped(&BigInt::from(count))
}

/// A whole number of things as French writes it, its number then the noun in the plural the
/// number takes, 0 and 1 singular as the plural rules of French in the CLDR have them: `0 offre`,
/// `1 article`, `9 articles`, `1 000 fournisseurs`.
pub fn shown_count(count: u64, singular: &str, plural: &str) -> String {
    let noun = if count >= 2 { plural } else { singular };
    format!("{} {noun}", shown_number(count))
}

/// A percentage rounded half away from zero to one decimal, as French writes it: `5,3`.
pub fn shown_percent(percent: &Ratio) -> String {
    shown_decimal(percent, PERCENT_DECIMALS)
}

/// A percentage rounded half away from zero to one decimal, with its sign after a space that never
/// breaks, as French writes it: `5,3 %`.
pub fn shown_percentage(percent: &Ratio) -> String {
    format!("{}{PERCENT_SIGN}", shown_percent(percent))
}

/// A percentage rounded half away from zero to the unit, with its sign after a space that never
/// breaks, as a share of the forecast is written: `4 %`, `14 %`.
pub fn shown_percentage_to_the_unit(percent: &Ratio) -> String {
    format!("{}{PERCENT_SIGN}", shown_decimal(percent, 0))
}

/// The value of a quantity rounded to three decimals, the zeros after them dropped: `2,5`.
pub fn shown_quantity_value(value: &Ratio) -> String {
    without_trailing_zeros(&shown_decimal(value, QUANTITY_DECIMALS), DECIMAL_SEPARATOR)
}

/// Whether a value takes the plural of its unit: from the whole part of the value as it is written,
/// rounded to three decimals, 0 and 1 singular, 2 and more plural, whatever its sign (`1,5 pièce`,
/// `1,999 pièce`, `2 pièces` for 1,9996), as the plural rules of French in the CLDR take the
/// whole digits of the number written.
fn is_plural(value: &Ratio) -> bool {
    Rounded::of(value, QUANTITY_DECIMALS).whole() >= BigInt::from(2)
}

/// A number of pieces followed by the noun of a piece, as the recipe names it, typed in the
/// plural: in the singular for a value French writes so, its first word without its final s or x
/// (`1 pièce`, `1,5 part`, `12 pièces`), a rule that misses the nouns whose singular ends so
/// (`1 entremet` for `entremets`) and the words after the first, as decided by Bram on 2026-12-05.
pub fn shown_with_its_noun(value: &Ratio, noun: &str) -> String {
    let shown = shown_quantity_value(value);
    if is_plural(value) {
        return format!("{shown} {noun}");
    }
    let (first, rest) = noun
        .split_once(' ')
        .map_or((noun, None), |(f, r)| (f, Some(r)));
    let singular = first
        .strip_suffix('s')
        .or_else(|| first.strip_suffix('x'))
        .filter(|kept| !kept.is_empty())
        .unwrap_or(first);
    match rest {
        Some(rest) => format!("{shown} {singular} {rest}"),
        None => format!("{shown} {singular}"),
    }
}

/// The word of a unit after a value, in the plural or not: `kg`, `pièce`, `pièces`.
fn word_of(unit: Unit, plural: bool) -> &'static str {
    match unit {
        Unit::Gram => "g",
        Unit::Kilogram => "kg",
        Unit::Millilitre => "ml",
        Unit::Litre => "l",
        Unit::Piece if plural => "pi\u{E8}ces",
        Unit::Piece => "pi\u{E8}ce",
    }
}

/// The word of the unit of a quantity after its value, in the plural its value as written takes:
/// `kg`, `pièce` for 1,5, `pièces` for 2.
pub fn shown_unit(quantity: &Quantity) -> &'static str {
    word_of(quantity.unit(), is_plural(quantity.value()))
}

/// A quantity as French writes it, its value then its unit: `25 kg`, `1,5 pièce`, `100 pièces`.
pub fn shown_quantity(quantity: &Quantity) -> String {
    format!(
        "{} {}",
        shown_quantity_value(quantity.value()),
        shown_unit(quantity)
    )
}

/// A weight as French writes it: in grams under a kilogram, in kilograms from one, the gram as
/// written deciding (`250 g`, `999,999 g`, `1 kg` for 999,9996 g, `1,24 kg`). A quantity that is
/// no mass is written as it is.
pub fn shown_weight(weight: &Quantity) -> String {
    let Ok(grams) = weight.in_unit(Unit::Gram, None) else {
        return shown_quantity(weight);
    };
    let unit = if Rounded::of(grams.value(), QUANTITY_DECIMALS).whole()
        >= BigInt::from(GRAMS_IN_A_KILOGRAM)
    {
        Unit::Kilogram
    } else {
        Unit::Gram
    };
    // Never refused: a gram and a kilogram are both a mass.
    weight
        .in_unit(unit, None)
        .map_or_else(|_| shown_quantity(weight), |shown| shown_quantity(&shown))
}

/// A number of minutes, as the catalog of the interface wrote it (`activity.detail.minutes`): its
/// digits without groups, then `min`: `25 min`, `1500 min`.
pub fn shown_minutes(duration: &Duration) -> String {
    format!("{} min", duration.minutes())
}

/// A time of a step, or a total of them, as a recipe writes it: the minutes alone below an hour
/// (`25 min`), the hours otherwise, in groups of three digits, with the minutes left on two digits
/// when there are any (`2 h`, `1 h 30`, `1 h 05`).
pub fn shown_duration(duration: &Duration) -> String {
    let minutes = duration.minutes();
    if minutes < MINUTES_IN_AN_HOUR {
        return format!("{minutes} min");
    }
    let hours = shown_number(minutes / MINUTES_IN_AN_HOUR);
    match minutes % MINUTES_IN_AN_HOUR {
        0 => format!("{hours} h"),
        left => format!("{hours} h {left:02}"),
    }
}

const MINUTES_IN_AN_HOUR: u64 = 60;

/// The share of a part in a whole, in percent, exact; none when the whole is zero.
fn share_in_percent(part: &Ratio, whole: &Ratio) -> Option<Ratio> {
    part.times(&Ratio::from(PERCENT)).divided_by(whole).ok()
}

/// The share of a part in a whole above zero, in whole percent rounded half away from zero, as
/// French writes it: `67 %`. What a bar says to assistive technology of each of its parts. None
/// when the whole is zero, which has no share.
pub fn shown_share(part: &Ratio, whole: &Ratio) -> Option<String> {
    share_in_percent(part, whole).map(|share| format!("{}{PERCENT_SIGN}", shown_decimal(&share, 0)))
}

/// Where a part is drawn on a bar of 100, as numbers of SVG: its start and its width.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawnPart {
    pub start: String,
    pub width: String,
}

/// A number of hundredths as SVG writes a number: a point before its decimals, none of the zeros
/// after them, `66.85`, `0.1`, `100`.
fn svg_number(hundredths: &BigInt) -> String {
    let rounded = Rounded {
        negative: hundredths.sign() == BigIntSign::Minus,
        magnitude: BigInt::from(hundredths.magnitude().clone()),
        decimals: DRAWING_DECIMALS,
    };
    let written = format!(
        "{}{}{DRAWING_SEPARATOR}{}",
        rounded.sign(),
        rounded.whole(),
        rounded.fraction()
    );
    without_trailing_zeros(&written, DRAWING_SEPARATOR)
}

/// The parts of a whole above zero drawn on a bar of 100, in their order: each starts where the one
/// before ends, and ends at the sum of the exact shares up to it, rounded half away from zero to the
/// hundredth, so that the parts meet without a gap and the last ends where the sum of all the
/// shares does; a part below zero is drawn back from there, its width below zero. The interface
/// draws them as they are and adds nothing. None when the whole is zero.
pub fn drawn_bar(parts: &[Ratio], whole: &Ratio) -> Option<Vec<DrawnPart>> {
    let mut sum = Ratio::zero();
    let mut start = BigInt::from(0);
    let mut drawn = Vec::with_capacity(parts.len());
    for part in parts {
        sum = sum.plus(&share_in_percent(part, whole)?);
        let end = Rounded::of(&sum, DRAWING_DECIMALS).signed();
        drawn.push(DrawnPart {
            start: svg_number(&start),
            width: svg_number(&(&end - &start)),
        });
        start = end;
    }
    Some(drawn)
}

/// The share of a part in a whole above zero, in percent rounded half away from zero to the
/// hundredth, as a number of SVG holds it: `66.85`, the width of a part drawn alone on a bar of
/// 100. None when the whole is zero.
pub fn share_for_drawing(part: &Ratio, whole: &Ratio) -> Option<String> {
    drawn_bar(std::slice::from_ref(part), whole)?
        .pop()
        .map(|drawn| drawn.width)
}

/// The month of a day, written short.
fn month_of(day: &CalendarDay) -> &'static str {
    let month = usize::try_from(day.month()).expect("a month fits a usize");
    MONTHS[month - 1]
}

/// A day of the calendar as French writes it short: `12 nov. 2026`.
pub fn shown_day(day: &CalendarDay) -> String {
    format!("{} {} {}", day.day(), month_of(day), day.year())
}

/// The day of the month as a sentence says it: `1er` for the first, as French writes it, the number
/// alone otherwise.
fn said_day_of_the_month(day: &CalendarDay) -> String {
    if day.day() == 1 {
        "1er".to_string()
    } else {
        day.day().to_string()
    }
}

/// A day of the calendar as a sentence says it, the first of a month `1er`: `1er nov. 2026`,
/// `12 nov. 2026`. A field and the label of a point keep `shown_day`, which a day typed reads.
pub fn said_day(day: &CalendarDay) -> String {
    format!(
        "{} {} {}",
        said_day_of_the_month(day),
        month_of(day),
        day.year()
    )
}

/// A day of the calendar as a sentence says it beside today: without its year when it is of the
/// year of `today`, `1er nov.`, whole otherwise, `1er nov. 2025`.
pub fn said_day_beside(day: &CalendarDay, today: &CalendarDay) -> String {
    if day.year() == today.year() {
        format!("{} {}", said_day_of_the_month(day), month_of(day))
    } else {
        said_day(day)
    }
}

/// A day of the calendar without its year, as a curve labels its points: `12 nov.`. Wherever the
/// year is not beside it, the day is said whole too.
pub fn shown_day_of_the_year(day: &CalendarDay) -> String {
    format!("{} {}", day.day(), month_of(day))
}

/// The month of a day alone, as the axis of a curve marks it: `mars`, `févr.`.
pub fn shown_month(day: &CalendarDay) -> &'static str {
    month_of(day)
}

/// The month of a day and its year, as the axis of a curve marks the first month it shows of a
/// year: `mars 2026`, `févr. 2026`.
pub fn shown_month_of_the_year(day: &CalendarDay) -> String {
    format!("{} {}", month_of(day), day.year())
}

/// A day of the calendar as a line of a list writes it beside a figure: without its year when it
/// is of the year of `today`, `12 nov.`, whole otherwise, `12 nov. 2025`.
pub fn shown_day_beside(day: &CalendarDay, today: &CalendarDay) -> String {
    if day.year() == today.year() {
        shown_day_of_the_year(day)
    } else {
        shown_day(day)
    }
}

/// Names in a sentence as French writes a list, each between French quotes, the last after `et`:
/// `« A », « B » et « C »`. Nothing for no name.
pub fn listed_in_french<Name: AsRef<str>>(names: &[Name]) -> String {
    let quoted: Vec<String> = names
        .iter()
        .map(|name| format!("{OPENING_QUOTE}{}{CLOSING_QUOTE}", name.as_ref()))
        .collect();
    joined_in_french(&quoted)
}

/// Parts of a sentence joined as French writes a list, the last after `et`: `A, B et C`. Nothing
/// for no part.
pub fn joined_in_french<Part: AsRef<str>>(parts: &[Part]) -> String {
    match parts.split_last() {
        Some((last, [])) => last.as_ref().to_string(),
        Some((last, others)) => {
            let others: Vec<&str> = others.iter().map(AsRef::as_ref).collect();
            format!(
                "{}{BEFORE_THE_LAST_NAME}{}",
                others.join(BETWEEN_NAMES),
                last.as_ref()
            )
        }
        None => String::new(),
    }
}
