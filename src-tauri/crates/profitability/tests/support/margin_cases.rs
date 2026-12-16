//! The check of a margin on a channel against its reference case of M2: the price excluding tax,
//! the full cost on the channel, the margin and the margin rate, rounded as a screen shows them
//! from the exact values, with their bound, the target and its state, and the minimum price,
//! rounded up to the cent.

use comptoir_example_data::{Bound, ChannelCase, FullCostCase, TargetState};
use comptoir_kernel::shown_percent;
use comptoir_profitability::{CountedParts, Margin, MarginState};

use super::channel_cost_cases::assert_channel_cost_as_the_case_writes;
use super::full_cost_cases::shown;

/// The state of a margin as the file writes it; a channel of the set always has a target.
fn state_of(state: MarginState) -> Option<TargetState> {
    match state {
        MarginState::Reached => Some(TargetState::Reached),
        MarginState::Under => Some(TargetState::Under),
        MarginState::Incomplete => Some(TargetState::Incomplete),
        MarginState::NoTarget => None,
    }
}

/// Holds that a margin on a channel has, with labour, what the case of its product writes on that
/// channel: its full cost there, its price excluding tax, its margin and its rate with their bound,
/// its target and its state, and its minimum price.
#[track_caller]
pub fn assert_margin_as_the_case_writes(margin: &Margin, case: &FullCostCase, on: &ChannelCase) {
    let context = format!("{} on {}", case.product, on.channel);
    assert_channel_cost_as_the_case_writes(&margin.full_cost, case, on);
    assert_eq!(
        margin.price_including_tax, on.price_including_tax,
        "{context}"
    );
    assert_eq!(margin.vat_rate.rate(), Some(&on.vat_rate), "{context}");
    let figures = margin
        .figures
        .as_ref()
        .unwrap_or_else(|missing| panic!("{context}: {}", missing.message()));
    assert_eq!(
        shown(&figures.price_excluding_tax),
        shown(&on.price_excluding_tax),
        "{context}: the price excluding tax"
    );
    let total = margin
        .total(CountedParts::ALL)
        .unwrap_or_else(|missing| panic!("{context}: {}", missing.message()));
    assert_eq!(
        shown(&total.margin),
        shown(&on.margin.value),
        "{context}: the margin"
    );
    assert_eq!(
        shown_percent(&total.rate),
        shown_percent(&on.margin_rate.value),
        "{context}: the margin rate"
    );
    let bound = if total.is_complete() {
        Bound::Equal
    } else {
        Bound::AtMost
    };
    assert_eq!(bound, on.margin.bound, "{context}: the margin");
    assert_eq!(bound, on.margin_rate.bound, "{context}: the margin rate");
    assert_eq!(margin.target.as_ref(), Some(&on.target), "{context}");
    assert_eq!(
        state_of(total.state),
        Some(on.state),
        "{context}: the state"
    );
    assert_eq!(
        total.minimum_price, on.minimum_price,
        "{context}: the minimum price"
    );
}
