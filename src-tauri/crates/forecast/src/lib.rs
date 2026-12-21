//! Forecast: the forecast of a venue over three years, built on the costs of M1 to M3, one per
//! station, its variants being scenarios. Its settings: its first month, January after today at
//! the venue unless the person chooses another; the contribution rate the person gives, on the
//! turnover or on the result as their status says, the tool deciding none; the net pay they aim
//! for each month; their hours of each month of the first year; and the change of the sales of
//! years 2 and 3, each on the year before. Every assumption carries its source, measured,
//! contract, quote, survey, estimated or to estimate, and may carry a note of several lines. Its
//! application: the use cases that start, read and change the forecast, each write journaled as
//! `forecast`, and the undo of a write of the forecast, through its ports, the forecast written in
//! a unit and read outside one.

mod domain;

pub use domain::assumption::{AssumptionSource, Note, NoteOutcome};
pub use domain::forecast::{
    CHANGE_MESSAGE, ContributionBase, Forecast, ForecastChange, ForecastChanging,
    ForecastDescription, ForecastField, ForecastId, ForecastOutcome, HOURS_MESSAGE,
    HoursOfTheMonths, PAY_MESSAGE, RATE_MESSAGE,
};
pub use domain::month::{MONTHS_IN_A_YEAR, Month};
