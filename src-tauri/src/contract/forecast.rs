//! The wire types of the forecast (CPT-27.21): what it needs before it starts, its settings, its
//! sales listed and one sale's inspector, and its calendar, each figure and sentence written by the
//! core; and what a person sends, as typed.

use rmcp::schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

use super::channels::SoldProduct;
use super::reading::{given, present};

/// What a need of the forecast is about, in the order `Previsionnel-vide` lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ForecastNeedKey {
    Recipes,
    Channels,
    FixedCharges,
    Vat,
    Contributions,
}

/// A need of the forecast before it starts: its title, what it says beneath (`14 sur 15`), whether
/// it is ready, the word beside it when it is (`prêt`), the action that gives it when it is not
/// (`Voir la recette incomplète`), and the recipe that action opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastNeed {
    pub key: ForecastNeedKey,
    pub title: String,
    pub said: String,
    pub ready: bool,
    pub ready_shown: Option<String>,
    pub action: Option<String>,
    pub recipe_id: Option<String>,
}

/// The forecast before it starts: the toolbar's subtitle, the title and the text of the empty
/// page, the label of its start with its year, the first month it starts on as the wire writes it,
/// and its needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastNotStarted {
    pub toolbar_subtitle: String,
    pub title: String,
    pub text: String,
    pub start_label: String,
    pub first_month: String,
    pub needs: Vec<ForecastNeed>,
}

/// What the contributions are worked out on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum ContributionBaseKey {
    Turnover,
    Result,
}

/// How often the VAT due is paid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum VatPeriodKey {
    Month,
    Quarter,
}

/// The settings of a forecast started, each as its field holds it (`13`, `1800,00`) and written
/// (`13 %`, `1 800 €`), `null` until given; the first month as the wire writes it and said
/// (`janvier 2027`); whether the venue is subject to VAT; and the settings it still misses, by
/// their field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastStarted {
    pub id: String,
    pub first_month: String,
    pub first_month_shown: String,
    pub contribution_rate: Option<String>,
    pub contribution_rate_shown: Option<String>,
    pub contribution_base: ContributionBaseKey,
    pub net_pay_aimed_for: Option<String>,
    pub net_pay_aimed_for_shown: Option<String>,
    pub hours: Option<Vec<String>>,
    pub change_of_the_second_year: String,
    pub change_of_the_third_year: String,
    pub own_contribution: String,
    pub purchases_vat_rate: String,
    pub vat_period: VatPeriodKey,
    pub subject_to_vat: bool,
    pub missing: Vec<String>,
}

/// The forecast of the station: what it needs before it starts, or its settings once started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ShownForecast {
    NotStarted(ForecastNotStarted),
    Started(ForecastStarted),
}

/// What changes the forecast: only the settings given change, each as typed; a rate, a pay or
/// hours given as `null` are taken away. A text of the project, the presentation or a fact of it,
/// is kept without the spaces at either end; given empty or blank, it is taken away.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct ForecastChangeGiven {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub first_month: Option<String>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub contribution_rate: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = ContributionBaseKey, optional)]
    #[schemars(with = "ContributionBaseKey")]
    pub contribution_base: Option<ContributionBaseKey>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub net_pay_aimed_for: Option<Option<String>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<Vec<String>>, optional)]
    pub hours: Option<Option<Vec<String>>>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub change_of_the_second_year: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub change_of_the_third_year: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub own_contribution: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub purchases_vat_rate: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = VatPeriodKey, optional)]
    #[schemars(with = "VatPeriodKey")]
    pub vat_period: Option<VatPeriodKey>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub presentation: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub activity: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub place: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub opening: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub status: Option<String>,
}

/// How a sale is forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SaleWayKey {
    VisitorsAndBasket,
    ByMarket,
    Gathering,
    AmountOverTheYear,
}

/// Where an assumption of the forecast comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum AssumptionSourceKey {
    Measured,
    Contract,
    Quote,
    Survey,
    Estimated,
    ToEstimate,
}

/// A season of the calendar of the forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum SeasonKey {
    Winter,
    Summer,
}

/// The tone of the tag of a sale: its way, or a cost that leaves something out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SaleTagTone {
    Outline,
    Warn,
}

/// A sale as the list of the sales shows it: its name, its subtitle as the mockups write it, its
/// way, its tag (its way said, or `Coût incomplet`) and the tone of the tag, and its turnover of
/// the first year to the euro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ListedForecastSale {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub way: SaleWayKey,
    pub tag: String,
    pub tag_tone: SaleTagTone,
    pub turnover: String,
}

/// The sales of the forecast in the order they were added, with the toolbar's subtitle
/// (`54 614 € prévus sur 2027`); none before the forecast starts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownForecastSales {
    pub toolbar_subtitle: String,
    pub sales: Vec<ListedForecastSale>,
}

/// A line of a figure: its label, its detail, and its value written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastLine {
    pub label: String,
    pub detail: Option<String>,
    pub value: String,
}

/// A product of a basket or of a market: its line identifier, the product, its quantity or its
/// pieces as the field holds them, and its line as the inspector writes it (`1 Thé vert sencha`,
/// `coût 0,18 €`, `4,50 €`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastProductLine {
    pub id: String,
    pub product: SoldProduct,
    pub quantity: String,
    pub line: ForecastLine,
}

/// What a cost of a sale leaves out, as a line says it, with the article to give a price to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastMissing {
    pub label: String,
    pub detail: String,
    pub article_id: Option<String>,
}

/// A sale forecast by visitors and a basket: its visitors a day of each season as the fields hold
/// them, what they make over the year (`3 762 clients sur les 251 jours ouverts de l'année.`), the
/// products of its basket and its total (`Panier moyen`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct VisitorsAndBasketShown {
    pub visitors_in_winter: String,
    pub visitors_in_summer: String,
    pub visitors_said: String,
    pub basket: Vec<ForecastProductLine>,
    pub total: ForecastLine,
}

/// A sale forecast by market: product by product or as one amount, its pieces, its one amount and
/// its cost rate as the fields hold them, the rate to the unit, `null` while it has none, its placement, its markets of
/// each month of the first year, and the lines of a market.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ByMarketShown {
    pub as_one_amount: bool,
    pub pieces: Vec<ForecastProductLine>,
    pub one_amount: Option<String>,
    pub cost_rate: Option<String>,
    pub placement: String,
    pub markets: Vec<String>,
    pub lines: Vec<ForecastLine>,
}

/// The helper of a gathering, as its fields hold it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct HelperShown {
    pub name: String,
    pub description: Option<String>,
    pub cost_per_date: String,
}

/// A sale forecast as a gathering: its price, its people of each season, its formula and what it
/// says (`1,78 € par personne, 6 h de travail par date`), its dates of each month, its hours a
/// date, its helper and what is said of it (`une personne en salle, 5 h. Compté dans le
/// personnel.`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GatheringShown {
    pub price_per_person: String,
    pub people_in_winter: String,
    pub people_in_summer: String,
    pub formula_id: String,
    pub formula_name: Option<String>,
    pub formula_said: String,
    pub dates: Vec<String>,
    pub hours_per_date: String,
    pub helper: Option<HelperShown>,
    pub helper_said: String,
}

/// A sale forecast as an amount over the year: its amount and the label of its field (`2027`),
/// last year's label (`2026, pour mémoire`), its shares of each month in percent and their total
/// said, last year's shares and what takes them (`Reprendre 2026`), its hours for each 100 € sold,
/// and the lines of its cost.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AmountOverTheYearShown {
    pub amount: String,
    pub year_shown: String,
    pub last_year_shown: String,
    pub take_last_year: String,
    pub shares: Vec<String>,
    pub shares_total: String,
    pub last_year_shares: Option<Vec<String>>,
    pub hours_per_100_euros: String,
    pub lines: Vec<ForecastLine>,
}

/// What a sale holds, told apart by its way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ForecastSaleWayShown {
    VisitorsAndBasket(VisitorsAndBasketShown),
    ByMarket(ByMarketShown),
    Gathering(GatheringShown),
    AmountOverTheYear(AmountOverTheYearShown),
}

/// One sale's inspector: its name, its channel, its subtitle (`Fréquentation × panier moyen`), its
/// way and what it holds, its turnover of the first year to the cent, its source and its note, what
/// it sold last year, and what its cost leaves out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownForecastSale {
    pub id: String,
    pub name: String,
    pub channel_id: String,
    pub channel_name: Option<String>,
    pub subtitle: String,
    pub way: ForecastSaleWayShown,
    pub turnover: String,
    pub source: AssumptionSourceKey,
    pub source_shown: String,
    pub note: Option<String>,
    pub last_year: Option<String>,
    pub missing: Vec<ForecastMissing>,
}

/// What a write of a sale answers: the sales listed again, and the sale's inspector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastSaleWritten {
    pub sales: ShownForecastSales,
    pub sale: ShownForecastSale,
}

/// A product of a basket as typed: the line it was, absent for a new one, the product and its
/// quantity a visitor (`1`, `0,5`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct ProductLineGiven {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub id: Option<Uuid>,
    pub product: SoldProduct,
    pub quantity: String,
}

/// A sale by visitors and a basket as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct VisitorsAndBasketGiven {
    pub visitors_in_winter: String,
    pub visitors_in_summer: String,
    pub basket: Vec<ProductLineGiven>,
}

/// One amount a market as typed, with its cost rate in percent, `null` to keep the exact rate the
/// sale has, its field showing it only to the unit.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct MarketAmountGiven {
    pub amount: String,
    pub cost_rate: Option<String>,
}

/// A sale by market as typed: its pieces product by product, its one amount a market, `null` while
/// it is forecast product by product, its placement and the markets of each month of the first
/// year.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct ByMarketGiven {
    pub pieces: Vec<ProductLineGiven>,
    pub one_amount: Option<MarketAmountGiven>,
    pub placement: String,
    pub markets: Vec<String>,
}

/// The helper of a gathering as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct HelperGiven {
    pub name: String,
    pub description: Option<String>,
    pub cost_per_date: String,
}

/// A gathering as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct GatheringGiven {
    pub price_per_person: String,
    pub people_in_winter: String,
    pub people_in_summer: String,
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub formula_id: Uuid,
    pub dates: Vec<String>,
    pub hours_per_date: String,
    pub helper: Option<HelperGiven>,
}

/// An amount over the year as typed: its shares of each month in percent, last year's shares when
/// given.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct AmountOverTheYearGiven {
    pub amount: String,
    pub shares: Vec<String>,
    pub hours_per_100_euros: String,
    pub last_year_shares: Option<Vec<String>>,
}

/// How a sale is forecast, as typed, told apart by its way.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum SaleWayGiven {
    VisitorsAndBasket(VisitorsAndBasketGiven),
    ByMarket(ByMarketGiven),
    Gathering(GatheringGiven),
    AmountOverTheYear(AmountOverTheYearGiven),
}

/// What adds a sale: its name, its channel, its way, its source, its note and what it sold last
/// year, as typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct ForecastSaleAddition {
    pub name: String,
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub channel_id: Uuid,
    pub way: SaleWayGiven,
    pub source: AssumptionSourceKey,
    pub note: Option<String>,
    pub last_year: Option<String>,
}

/// What changes a sale: only the fields given change; a note or last year given as `null` is
/// taken away.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct ForecastSaleChange {
    #[serde(default, deserialize_with = "present")]
    #[specta(type = String, optional)]
    #[schemars(with = "String")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = Uuid, optional)]
    #[schemars(with = "String", extend("format" = "uuid"))]
    pub channel_id: Option<Uuid>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = SaleWayGiven, optional)]
    #[schemars(with = "SaleWayGiven")]
    pub way: Option<SaleWayGiven>,
    #[serde(default, deserialize_with = "present")]
    #[specta(type = AssumptionSourceKey, optional)]
    #[schemars(with = "AssumptionSourceKey")]
    pub source: Option<AssumptionSourceKey>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub note: Option<Option<String>>,
    #[serde(default, deserialize_with = "given")]
    #[specta(type = Option<String>, optional)]
    pub last_year: Option<Option<String>>,
}

/// How a market is forecast once switched: product by product, or as one amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(crate = "rmcp::schemars")]
pub enum MarketForecastKey {
    ProductByProduct,
    OneAmount,
}

/// A month of the calendar: as the wire writes it (`2027-08`), its name (`août`), the label of
/// the field of a month (`janv`, `août`), its days open as the field holds them, its season, and
/// what a closed month says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CalendarMonth {
    pub month: String,
    pub name: String,
    pub label: String,
    pub days_open: String,
    pub season: Option<SeasonKey>,
    pub season_shown: String,
}

/// The calendar of the first year: its months, its days open and its months open said
/// (`251 jours ouverts, 11 mois`), and the closed months said (`janvier fermé`, `ouvert toute
/// l'année`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownCalendar {
    pub months: Vec<CalendarMonth>,
    pub days_said: String,
    pub closed_said: String,
}

/// What changes a month of the calendar: its days open as typed, half days counted, and its
/// season, `null` for a month closed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[schemars(crate = "rmcp::schemars")]
pub struct CalendarMonthChange {
    pub days: String,
    pub season: Option<SeasonKey>,
}

/// Under Prévisionnel in the sidebar, once the forecast is started: the number of its sales,
/// written, beside "Ventes", of its investments beside "Investissements" (CPT-27.32), and of its
/// scenarios beside "Scénarios" (CPT-27.24).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ForecastInTheSidebar {
    pub sales_shown: String,
    pub investments_shown: String,
    pub scenarios_shown: String,
}
