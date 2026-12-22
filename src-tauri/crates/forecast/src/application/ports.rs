use std::future::Future;

use comptoir_kernel::{Amount, CalendarDay, Ratio};

use crate::domain::charge::{Charge, ChargeId, VenueFixedCharge};
use crate::domain::financing::{Financing, FinancingId};
use crate::domain::forecast::{Forecast, ForecastId};
use crate::domain::investment::{Investment, InvestmentId};
use crate::domain::product::{ProductForTheForecast, RecipeCost};
use crate::domain::sale::{ChannelId, RecipeId, Sale, SaleId};
use crate::domain::scenario::{Scenario, ScenarioId};
use crate::domain::staff::{StaffMember, StaffMemberId};

/// What starting the forecast gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ForecastAddition {
    Added,
    /// The station has a forecast already: there is one.
    AlreadyStarted,
}

/// The forecast as a use case reads it outside any write unit. It offers no write, so that a
/// write made without its entry in the change journal does not compile:
///
/// ```compile_fail
/// # use comptoir_forecast::{Forecast, ForecastReading};
/// async fn replaces(forecast: &impl ForecastReading, changed: &Forecast) {
///     let _ = forecast.replace_forecast(changed).await;
/// }
/// ```
pub trait ForecastReading {
    type Error;

    /// The forecast of the station: none before it is started.
    fn find_forecast(&self) -> impl Future<Output = Result<Option<Forecast>, Self::Error>>;
}

/// The forecast as a use case writes it, a port of the stores of a write unit, where a write is
/// kept with its entry in the change journal. Its methods name the forecast, so that one type of
/// stores implements the ports of every object.
pub trait ForecastRepository {
    type Error;

    /// The forecast as it is now, kept from any other change until the unit ends. A change reads
    /// the value before through it, so that it journals the true value before.
    fn find_forecast_for_change(
        &mut self,
    ) -> impl Future<Output = Result<Option<Forecast>, Self::Error>>;

    /// Keeps the forecast, unless the station has one already: a station keeps one forecast. The
    /// repository itself holds it.
    fn add_forecast(
        &mut self,
        forecast: &Forecast,
    ) -> impl Future<Output = Result<ForecastAddition, Self::Error>>;

    /// Keeps the forecast in the place of the one that has its identifier, and says whether it did:
    /// `false` when none has it, so that nothing is journaled for a change that did not happen.
    fn replace_forecast(
        &mut self,
        forecast: &Forecast,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the forecast that has the identifier, and says whether it did: `false` when none
    /// has it.
    fn remove_forecast(
        &mut self,
        id: ForecastId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// What adding a sale gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SaleAddition {
    Added,
    /// Another sale of the forecast has its name, whatever the case of its letters.
    NameTaken,
}

/// The sales of the forecast as a use case reads them outside any write unit.
pub trait SaleReading {
    type Error;

    /// The sales of the forecast, in the order they were added; a sale brought back by an undo
    /// comes after those kept.
    fn list_sales(&self) -> impl Future<Output = Result<Vec<Sale>, Self::Error>>;
}

/// The sales of the forecast as a use case writes them, a port of the stores of a write unit.
pub trait SaleRepository {
    type Error;

    /// The sales as they are now, in the order they were added, kept from any other change until
    /// the unit ends.
    fn find_sales_for_change(&mut self) -> impl Future<Output = Result<Vec<Sale>, Self::Error>>;

    /// Keeps the sale after the others, unless another has its name, whatever the case of its
    /// letters.
    fn add_sale(&mut self, sale: &Sale) -> impl Future<Output = Result<SaleAddition, Self::Error>>;

    /// Keeps the sale in the place of the one that has its identifier, and says whether it did:
    /// `false` when none has it.
    fn replace_sale(&mut self, sale: &Sale) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the sale that has the identifier, and says whether it did: `false` when none has it.
    fn remove_sale(&mut self, id: SaleId) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// The products the sales of the forecast sell, read from Profitability (the app crate fulfils it,
/// CPT-27.20): the products of a channel, each with its price as typed, its VAT rate and what a
/// piece costs in the forecast with its working time, and what that cost leaves out, each item with
/// its reason and the recipe that holds it; and what one piece of a recipe of the station costs,
/// the formula of a gathering, with what it leaves out (CPT-27.9).
pub trait ProductsForTheForecast {
    type Error;

    /// The products sold on the channel; none when no channel has the identifier.
    fn products_of_channel(
        &self,
        channel_id: ChannelId,
    ) -> impl Future<Output = Result<Option<Vec<ProductForTheForecast>>, Self::Error>>;

    /// What one piece of the recipe costs; none when no recipe of the station has the identifier.
    fn cost_of_a_recipe(
        &self,
        recipe_id: RecipeId,
    ) -> impl Future<Output = Result<Option<RecipeCost>, Self::Error>>;

    /// The default rate of VAT of the channel, in percent, which its amounts over the year, its
    /// gatherings and its markets as one amount collect at a venue subject to VAT; none for a
    /// channel without one, and when no channel has the identifier.
    fn default_vat_rate_of_channel(
        &self,
        channel_id: ChannelId,
    ) -> impl Future<Output = Result<Option<Ratio>, Self::Error>>;
}

/// Whether the venue is subject to VAT, read from Profitability (the app crate fulfils it,
/// CPT-27.20): at a venue subject to it, the turnover is without VAT and the cash plan collects
/// and deducts it and pays the VAT due (decisions.md, "The forecast, redrawn from a spreadsheet",
/// choice 8).
pub trait VenueVat {
    type Error;

    fn venue_is_subject_to_vat(&self) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// What adding a charge or a person of the staff gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NamedAddition {
    Added,
    /// Another charge, or another person of the staff, has its name, whatever the case of its
    /// letters.
    NameTaken,
}

/// The charges of the forecast as a use case reads them outside any write unit.
pub trait ChargeReading {
    type Error;

    /// The charges of the forecast, in the order they were added; a charge brought back by an undo
    /// comes after those kept.
    fn list_charges(&self) -> impl Future<Output = Result<Vec<Charge>, Self::Error>>;
}

/// The charges of the forecast as a use case writes them, a port of the stores of a write unit.
pub trait ChargeRepository {
    type Error;

    /// The charges as they are now, in the order they were added, kept from any other change
    /// until the unit ends.
    fn find_charges_for_change(&mut self)
    -> impl Future<Output = Result<Vec<Charge>, Self::Error>>;

    /// Keeps the charge after the others, with its dated changes, unless another has its name,
    /// whatever the case of its letters.
    fn add_charge(
        &mut self,
        charge: &Charge,
    ) -> impl Future<Output = Result<NamedAddition, Self::Error>>;

    /// Keeps the charge in the place of the one that has its identifier, its dated changes those
    /// it holds, and says whether it did: `false` when none has it.
    fn replace_charge(
        &mut self,
        charge: &Charge,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the charge that has the identifier with its dated changes, and says whether it did:
    /// `false` when none has it.
    fn remove_charge(&mut self, id: ChargeId) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// The staff of the forecast as a use case reads it outside any write unit.
pub trait StaffReading {
    type Error;

    /// The people of the staff, in the order they were added; one brought back by an undo comes
    /// after those kept.
    fn list_staff(&self) -> impl Future<Output = Result<Vec<StaffMember>, Self::Error>>;
}

/// The staff of the forecast as a use case writes it, a port of the stores of a write unit.
pub trait StaffRepository {
    type Error;

    /// The people of the staff as they are now, in the order they were added, kept from any other
    /// change until the unit ends.
    fn find_staff_for_change(
        &mut self,
    ) -> impl Future<Output = Result<Vec<StaffMember>, Self::Error>>;

    /// Keeps the person after the others, unless another has their name, whatever the case of its
    /// letters.
    fn add_staff_member(
        &mut self,
        member: &StaffMember,
    ) -> impl Future<Output = Result<NamedAddition, Self::Error>>;

    /// Keeps the person in the place of the one that has their identifier, and says whether it
    /// did: `false` when none has it.
    fn replace_staff_member(
        &mut self,
        member: &StaffMember,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the person that has the identifier, and says whether it did: `false` when none has
    /// it.
    fn remove_staff_member(
        &mut self,
        id: StaffMemberId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// The fixed charges of the venue, read from Profitability (the app crate fulfils it, CPT-27.20),
/// which starting the forecast proposes as charges of each month (decisions.md, "The choices of
/// the tickets of M4", 7).
pub trait FixedChargesOfTheVenue {
    type Error;

    /// Each fixed charge of the venue with what it counts for a month on the day, a yearly amount
    /// a twelfth, in the order Profitability lists them; those without an amount on that day are
    /// left out.
    fn fixed_charges_on(
        &self,
        day: CalendarDay,
    ) -> impl Future<Output = Result<Vec<VenueFixedCharge>, Self::Error>>;
}

/// The target hourly rate of the venue, read from Profitability (the app crate fulfils it,
/// CPT-27.20), beside which the result sets what is left for each of the person's hours
/// (decisions.md, "The forecast, redrawn from a spreadsheet", choice 6).
pub trait TargetHourlyRateOfTheVenue {
    type Error;

    /// What an hour of work is valued at on the day; none when the venue has no rate then.
    fn target_hourly_rate_on(
        &self,
        day: CalendarDay,
    ) -> impl Future<Output = Result<Option<Amount>, Self::Error>>;
}

/// The investments of the forecast as a use case reads them outside any write unit.
pub trait InvestmentReading {
    type Error;

    /// The investments of the forecast, in the order they were added; one brought back by an undo
    /// comes after those kept.
    fn list_investments(&self) -> impl Future<Output = Result<Vec<Investment>, Self::Error>>;
}

/// The investments of the forecast as a use case writes them, a port of the stores of a write
/// unit.
pub trait InvestmentRepository {
    type Error;

    /// The investments as they are now, in the order they were added, kept from any other change
    /// until the unit ends.
    fn find_investments_for_change(
        &mut self,
    ) -> impl Future<Output = Result<Vec<Investment>, Self::Error>>;

    /// Keeps the investment after the others, unless another has its name, whatever the case of
    /// its letters.
    fn add_investment(
        &mut self,
        investment: &Investment,
    ) -> impl Future<Output = Result<NamedAddition, Self::Error>>;

    /// Keeps the investment in the place of the one that has its identifier, and says whether it
    /// did: `false` when none has it.
    fn replace_investment(
        &mut self,
        investment: &Investment,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the investment that has the identifier, and says whether it did: `false` when none
    /// has it.
    fn remove_investment(
        &mut self,
        id: InvestmentId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// The loans and the aids of the forecast as a use case reads them outside any write unit.
pub trait FinancingReading {
    type Error;

    /// The loans and the aids of the forecast, in the order they were added; one brought back by
    /// an undo comes after those kept.
    fn list_financing(&self) -> impl Future<Output = Result<Vec<Financing>, Self::Error>>;
}

/// The loans and the aids of the forecast as a use case writes them, a port of the stores of a
/// write unit.
pub trait FinancingRepository {
    type Error;

    /// The loans and the aids as they are now, in the order they were added, kept from any other
    /// change until the unit ends.
    fn find_financing_for_change(
        &mut self,
    ) -> impl Future<Output = Result<Vec<Financing>, Self::Error>>;

    /// Keeps the loan or the aid after the others, unless another has its name, whatever the case
    /// of its letters.
    fn add_financing(
        &mut self,
        financing: &Financing,
    ) -> impl Future<Output = Result<NamedAddition, Self::Error>>;

    /// Keeps the loan or the aid in the place of the one that has its identifier, and says whether
    /// it did: `false` when none has it.
    fn replace_financing(
        &mut self,
        financing: &Financing,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the loan or the aid that has the identifier, and says whether it did: `false` when
    /// none has it.
    fn remove_financing(
        &mut self,
        id: FinancingId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}

/// The scenarios of the forecast as a use case reads them outside any write unit.
pub trait ScenarioReading {
    type Error;

    /// The scenarios of the forecast, in the order they were created, each with its changes in the
    /// order they were made; one brought back by an undo comes after those kept.
    fn list_scenarios(&self) -> impl Future<Output = Result<Vec<Scenario>, Self::Error>>;
}

/// The scenarios of the forecast as a use case writes them, a port of the stores of a write unit.
pub trait ScenarioRepository {
    type Error;

    /// The scenarios as they are now, in the order they were created, kept from any other change
    /// until the unit ends.
    fn find_scenarios_for_change(
        &mut self,
    ) -> impl Future<Output = Result<Vec<Scenario>, Self::Error>>;

    /// Keeps the scenario after the others, with its changes, unless another has its name,
    /// whatever the case of its letters.
    fn add_scenario(
        &mut self,
        scenario: &Scenario,
    ) -> impl Future<Output = Result<NamedAddition, Self::Error>>;

    /// Keeps the scenario in the place of the one that has its identifier, its changes those it
    /// holds, and says whether it did: `false` when none has it.
    fn replace_scenario(
        &mut self,
        scenario: &Scenario,
    ) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Removes the scenario that has the identifier with its changes, and says whether it did:
    /// `false` when none has it.
    fn remove_scenario(
        &mut self,
        id: ScenarioId,
    ) -> impl Future<Output = Result<bool, Self::Error>>;
}
