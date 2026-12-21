//! The schedule of a loan (CPT-27.5 AC2 and AC3): the bank loan and the honour loan of the
//! forecast of the example data, from its first month, January 2027, each payment rounded to the
//! cent and the last taking what is left, as the third case of the fourth part of
//! `reference-cases.md` writes them. Every figure is an example of a fictional tea room.

mod support;

use comptoir_forecast::{Financing, FinancingKind, LoanSchedule, Month, ScheduleMonth};
use comptoir_kernel::{Amount, Ratio};
use support::{emprunt_bancaire, pret_d_honneur, the_financing_of_the_set};

fn month(year: i32, month: u32) -> Month {
    Month::of(year, month).unwrap_or_else(|| panic!("{year}-{month} is a month"))
}

fn january_2027() -> Month {
    month(2027, 1)
}

fn cents(cents: i64) -> Amount {
    Amount::of_cents(cents)
}

fn the_loan(id: comptoir_forecast::FinancingId) -> Financing {
    (the_financing_of_the_set().into_iter())
        .find(|financing| financing.id() == id)
        .unwrap_or_else(|| panic!("the set has the loan"))
}

fn schedule_of(loan: &Financing) -> LoanSchedule {
    loan.schedule(january_2027())
        .unwrap_or_else(|| panic!("a loan has a schedule"))
}

/// The payment, the interest and the capital of a month, and what is left at its end.
fn figures(of: &ScheduleMonth) -> (Amount, Amount, Amount, Amount) {
    (
        of.payment.clone(),
        of.interest.clone(),
        of.capital.clone(),
        of.left.clone(),
    )
}

fn the_month(schedule: &LoanSchedule, of: Month) -> &ScheduleMonth {
    schedule
        .in_the_month(of)
        .unwrap_or_else(|| panic!("the schedule holds {of}"))
}

#[test]
fn the_bank_loan_pays_184_17_euros_a_month_from_february_2027() {
    let schedule = schedule_of(&the_loan(emprunt_bancaire()));

    assert_eq!(schedule.payment, cents(18_417));
    assert_eq!(
        figures(the_month(&schedule, january_2027())),
        (
            Amount::zero(),
            Amount::zero(),
            Amount::zero(),
            cents(1_000_000)
        )
    );
    let first = schedule.first_payment().map(|of| of.month);
    assert_eq!(first, Some(month(2027, 2)));
    assert_eq!(
        figures(the_month(&schedule, month(2027, 2))),
        (cents(18_417), cents(3_333), cents(15_084), cents(984_916))
    );
    assert_eq!(
        figures(the_month(&schedule, month(2027, 3))),
        (cents(18_417), cents(3_283), cents(15_134), cents(969_782))
    );
    let every_payment_to_december_2031 = (schedule.months.iter())
        .filter(|of| of.month >= month(2027, 2) && of.month <= month(2031, 12))
        .all(|of| of.payment == cents(18_417));
    assert!(every_payment_to_december_2031);
}

#[test]
fn the_bank_loan_ends_with_183_85_euros_in_january_2032() {
    let schedule = schedule_of(&the_loan(emprunt_bancaire()));

    let last = schedule
        .last_payment()
        .unwrap_or_else(|| panic!("the loan is paid"));

    assert_eq!(last.month, month(2032, 1));
    assert_eq!(
        (last.payment.clone(), last.left.clone()),
        (cents(18_385), Amount::zero())
    );
    assert_eq!(schedule.months.len(), 61);
    assert_eq!(schedule.left_at_the_end_of(month(2027, 12)), cents(831_286));
    assert_eq!(
        schedule.left_at_the_end_of(month(2026, 12)),
        cents(1_000_000)
    );
    assert_eq!(schedule.left_at_the_end_of(month(2035, 1)), Amount::zero());
    assert_eq!(schedule.interest(), cents(104_988));
}

#[test]
fn the_honour_loan_pays_83_33_euros_from_august_2027_after_its_deferral() {
    let schedule = schedule_of(&the_loan(pret_d_honneur()));

    let nothing_until_july = (schedule.months.iter())
        .filter(|of| of.month <= month(2027, 7))
        .all(|of| of.payment.is_zero() && of.left == cents(400_000));
    assert!(nothing_until_july);
    assert_eq!(schedule.payment, cents(8_333));
    assert_eq!(
        figures(the_month(&schedule, month(2027, 8))),
        (cents(8_333), Amount::zero(), cents(8_333), cents(391_667))
    );
    let last = schedule
        .last_payment()
        .unwrap_or_else(|| panic!("the loan is paid"));
    assert_eq!(
        (last.month, last.payment.clone(), last.left.clone()),
        (month(2031, 7), cents(8_349), Amount::zero())
    );
    assert_eq!(schedule.interest(), Amount::zero());
}

#[test]
fn without_its_deferral_the_honour_loan_pays_from_february_2027() {
    let schedule = LoanSchedule::of(
        &Amount::of_euros(Ratio::from(4_000)),
        &Ratio::zero(),
        48,
        0,
        january_2027(),
    );

    let first = schedule
        .first_payment()
        .unwrap_or_else(|| panic!("the loan is paid"));
    assert_eq!(
        (first.month, first.payment.clone()),
        (month(2027, 2), cents(8_333))
    );
    let last = schedule.last_payment().map(|of| of.month);
    assert_eq!(last, Some(month(2031, 1)));
    let FinancingKind::Loan { deferral, .. } = the_loan(pret_d_honneur()).kind().clone() else {
        panic!("the honour loan is a loan");
    };
    assert_eq!(deferral, 6);
}
