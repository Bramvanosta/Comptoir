//! What an operation checks of its arguments before a use case, as the schema of its route did:
//! what the types of the bindings let through and the route refused all the same, a text longer
//! than the route read and a place in an order below the first, each refused as `invalid_input`
//! with the field the route named; and what a person typed, a number, an amount or a quantity read
//! as the tools of the local MCP server read them, refused on its field with why. What the types
//! refuse (a property they do not name, a word that is none, a `null` where none is taken) never
//! reaches an operation: the shell refuses the arguments.

use comptoir_kernel::{
    self as kernel, Amount, CalendarDay, MAXIMUM_NAME_LENGTH, ParsingOutcome, length_of,
    optional_line_of, typed_day,
};

use comptoir_purchasing::MAXIMUM_PACK_NAME_LENGTH;

use crate::contract::{ErrorDto, TypedQuantity, TypedRefusal};

/// How many characters a name, of an object or of a pack, is read with above its longest: the domain trims it and makes one
/// space of a run of them before it counts, so spaces around a long name do not refuse it.
pub const MARGIN_FOR_THE_SPACES_OF_A_NAME: usize = 80;

/// The longest name read, in UTF-16 code units as the route counted them.
pub const LONGEST_NAME_READ: usize = MAXIMUM_NAME_LENGTH + MARGIN_FOR_THE_SPACES_OF_A_NAME;

/// The longest name of a pack read, in UTF-16 code units, as a name is read.
pub const LONGEST_PACK_NAME_READ: usize =
    MAXIMUM_PACK_NAME_LENGTH + MARGIN_FOR_THE_SPACES_OF_A_NAME;

/// A text read no longer than `longest`, or the route's refusal of it, about `field`.
pub fn bounded(field: &str, text: &str, longest: usize) -> Result<(), ErrorDto> {
    if length_of(text) <= longest {
        return Ok(());
    }
    Err(ErrorDto::invalid_input(field, &too_big(longest)))
}

fn too_big(longest: usize) -> String {
    format!("too big: expected string to have <={longest} characters")
}

/// A text a person typed no longer than `longest`, or its refusal as too long, about `field`.
pub fn typed_bounded(field: &str, text: &str, longest: usize) -> Result<(), ErrorDto> {
    if length_of(text) <= longest {
        return Ok(());
    }
    Err(ErrorDto::refused_as_typed(
        field,
        TypedRefusal::TooLong,
        &too_big(longest),
    ))
}

/// The number a person typed in `field`, trimmed before it is read and counted, read as the tools
/// of the local MCP server read it (the comma before the decimals, a point before exactly three
/// digits refused as ambiguous), or its refusal: empty, no decimal number, or ambiguous.
pub fn typed_number(field: &str, text: &str) -> Result<kernel::Ratio, ErrorDto> {
    let text = text.trim();
    kernel::Ratio::parse(text).map_err(|refusal| {
        ErrorDto::refused_as_typed(field, why_refused(text, refusal.outcome), &refusal.message)
    })
}

/// The amount in euros a person typed in `field`, trimmed and read as `typed_number` reads a
/// number, or its refusal: empty, no amount, or ambiguous.
pub fn typed_amount(field: &str, text: &str) -> Result<Amount, ErrorDto> {
    let text = text.trim();
    Amount::parse(text).map_err(|refusal| {
        ErrorDto::refused_as_typed(field, why_refused(text, refusal.outcome), &refusal.message)
    })
}

/// The amount in euros a person typed in `field` where a field shows the symbol of the euro after
/// it: read as `typed_amount` reads it, the symbol and the spaces before it left out (`420,00 €`
/// is `420,00`).
pub fn typed_euros(field: &str, text: &str) -> Result<Amount, ErrorDto> {
    let without_the_symbol = text.trim().strip_suffix('\u{20AC}').unwrap_or(text);
    typed_amount(field, without_the_symbol)
}

/// The number a person typed in `field` where a field shows its unit after it (`kW`, `%`): read as
/// `typed_number` reads it, the unit, whatever the case of its letters, and the spaces before it
/// left out (`3,5 kW` is `3,5`, `60 %` is `60`).
pub fn typed_number_in(field: &str, text: &str, unit: &str) -> Result<kernel::Ratio, ErrorDto> {
    let trimmed = text.trim();
    let number = trimmed
        .len()
        .checked_sub(unit.len())
        .filter(|&at| trimmed.is_char_boundary(at) && trimmed[at..].eq_ignore_ascii_case(unit))
        .map_or(trimmed, |at| &trimmed[..at]);
    typed_number(field, number)
}

/// The day a person typed in `field`, in French (`30 nov. 2026`, `1er déc.`, `30/11`) or as the
/// wire writes it, read against today at the venue, or its refusal: empty, or no day, a day the
/// calendar does not have (`31 nov.`) among them.
pub fn typed_date(field: &str, text: &str, today: &CalendarDay) -> Result<CalendarDay, ErrorDto> {
    typed_day(text, today).map_err(|refusal| {
        let reason = if text.trim().is_empty() {
            TypedRefusal::Empty
        } else {
            TypedRefusal::NotADay
        };
        ErrorDto::refused_as_typed(field, reason, &refusal.message)
    })
}

/// Why a number typed was refused: nothing typed, or the outcome of its reading.
fn why_refused(trimmed: &str, outcome: ParsingOutcome) -> TypedRefusal {
    if trimmed.is_empty() {
        TypedRefusal::Empty
    } else {
        why_not_a_number(outcome)
    }
}

/// The quantity a person typed in `field`, its value read as `typed_number` reads it and refused on
/// `<field>.value`.
pub fn typed_quantity(field: &str, typed: &TypedQuantity) -> Result<kernel::Quantity, ErrorDto> {
    let value = typed_number(&format!("{field}.value"), &typed.value)?;
    Ok(kernel::Quantity::of(value, typed.unit.into()))
}

/// The number a person typed in `field`, read as `typed_number` reads it, or none when it is blank:
/// what removes an optional number, such as a loss.
pub fn typed_optional_number(field: &str, text: &str) -> Result<Option<kernel::Ratio>, ErrorDto> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    typed_number(field, text).map(Some)
}

/// The refusal of a quantity a person typed in `field`, which the domain refused with its message:
/// not above zero when it is not, and without a reason otherwise, a unit the screen chose and not
/// a text typed.
pub fn quantity_refused(field: &str, quantity: &kernel::Quantity, message: &str) -> ErrorDto {
    if quantity.value().sign() == kernel::Sign::Positive {
        return ErrorDto::invalid_input(field, message);
    }
    ErrorDto::refused_as_typed(field, TypedRefusal::NotAboveZero, message)
}

fn why_not_a_number(outcome: ParsingOutcome) -> TypedRefusal {
    match outcome {
        ParsingOutcome::NotADecimal => TypedRefusal::NotANumber,
        ParsingOutcome::AmbiguousPoint => TypedRefusal::Ambiguous,
    }
}

/// The refusal of a name a person typed in `field`, which the domain refused with its message, and
/// why: empty once trimmed, longer than a name is, or holding a control or format character.
pub fn name_refused(field: &str, typed: &str, message: &str) -> ErrorDto {
    line_refused(field, typed, MAXIMUM_NAME_LENGTH, message)
}

/// The refusal of a line of `most` characters a person typed in `field`, such as a name, which the
/// domain refused with its message, and why: empty once trimmed and its runs of spaces made one,
/// longer than `most`, or holding a control or format character.
pub fn line_refused(field: &str, typed: &str, most: usize, message: &str) -> ErrorDto {
    let reason = match optional_line_of(Some(typed), usize::MAX) {
        Ok(None) => TypedRefusal::Empty,
        Ok(Some(line)) if length_of(&line) > most => TypedRefusal::TooLong,
        _ => TypedRefusal::NotOneLine,
    };
    ErrorDto::refused_as_typed(field, reason, message)
}

/// A place in an order, from 1, or the route's refusal of one below, about `field`.
pub fn from_the_first(field: &str, position: i32) -> Result<(), ErrorDto> {
    if position >= 1 {
        return Ok(());
    }
    Err(ErrorDto::invalid_input(
        field,
        "too small: expected number to be >=1",
    ))
}
