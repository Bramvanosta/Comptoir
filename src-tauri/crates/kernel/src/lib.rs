//! What every context of Comptoir computes with: the exact ratios and amounts, rounded only when
//! shown, the quantities, their conversions and their unit prices, and their wire form; the
//! calendar days and the durations; the names, their search and their order in French, the lines
//! and texts a person types, the order of texts the interface gives, and what a refusal says of an
//! object; every value a screen shows, written in French; the ports a use case is given, so that a
//! test fixes the time and the identifiers: the clock, the time at the venue (an instant to its
//! day and its time there, and today there) and the generator of identifiers; the time zones of
//! the tz database, an instant read in one.

mod amount;
mod calendar_day;
mod clock;
mod duration;
mod id_generator;
mod name;
mod names_in_french;
mod one_line;
mod quantity;
mod ratio;
mod said;
mod shown;
mod station_time;
#[cfg(feature = "test-support")]
pub mod testing;
mod text_order;
mod time_zone;
mod typed_day;
mod unit_price;
mod wire_form;

pub use amount::Amount;
pub use calendar_day::{CalendarDay, CalendarDayOutcome};
pub use clock::Clock;
pub use duration::{Duration, DurationOutcome, MAXIMUM_DURATION_MINUTES};
pub use id_generator::IdGenerator;
pub use name::{MAXIMUM_NAME_LENGTH, Name, NameOutcome};
pub use names_in_french::{folded_for_a_search, holds_the_search, in_french_order};
pub use num_bigint::BigInt;
pub use one_line::{
    MAXIMUM_TEXT_LENGTH, SAID_OF_A_CONTROL_OR_FORMAT_CHARACTER, first_characters_of,
    fitted_line_of, length_of, optional_line_of, optional_note_line_of, optional_text_of,
};
pub use quantity::{
    Conversion, ConversionDefinitionOutcome, Dimension, Quantity, QuantityOutcome, Unit,
};
pub use ratio::{DivisionOutcome, ParsingOutcome, Ratio, Refusal, Sign};
pub use said::{
    said_identifier, said_in_use, said_packaging_on, said_selling, said_sold_and_packaging_on,
    said_sold_on, said_used_by,
};
pub use shown::{
    AT_LEAST, BEFORE_A_COLON, DrawnPart, drawn_bar, joined_in_french, listed_in_french, said_day,
    said_day_beside, share_for_drawing, shown_amount, shown_amount_in_a_sentence,
    shown_amount_of_a_bill, shown_amount_of_a_bill_value, shown_amount_per_reference_unit,
    shown_amount_to_the_euro, shown_amount_value, shown_by_reference_unit, shown_count, shown_day,
    shown_day_beside, shown_day_of_the_year, shown_duration, shown_minutes, shown_month,
    shown_month_of_the_year, shown_number, shown_number_to_decimals, shown_number_to_the_unit,
    shown_per_reference_unit, shown_percent, shown_percentage, shown_percentage_to_the_unit,
    shown_quantity, shown_quantity_value, shown_range_to_the_euro, shown_reference_unit,
    shown_share, shown_unit, shown_unit_price, shown_unit_price_amount, shown_weight,
    shown_with_its_noun,
};
pub use station_time::{StationTime, TimeAtTheStation};
pub use text_order::compare_texts;
pub use time_zone::{TimeZone, TimeZoneOutcome};
pub use typed_day::typed_day;
pub use unit_price::{UnitPrice, UnitPriceDefinitionOutcome};
pub use wire_form::{MOST_DIGITS_OF_A_WIRE_FORM, QuantityWireForm, RatioWireForm, WireFormOutcome};
