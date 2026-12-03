//! The sign of a comparison as the order a sort takes, and back.

use std::cmp::Ordering;

use comptoir_kernel::{Ratio, Sign};

#[test]
fn a_sign_is_the_order_a_sort_takes_and_an_order_is_the_sign_it_gives() {
    for (sign, ordering) in [
        (Sign::Negative, Ordering::Less),
        (Sign::Zero, Ordering::Equal),
        (Sign::Positive, Ordering::Greater),
    ] {
        assert_eq!(Ordering::from(sign), ordering);
        assert_eq!(Sign::from(ordering), sign);
    }
}

#[test]
fn a_list_is_sorted_by_the_sign_of_a_comparison() {
    let mut ratios = [Ratio::of(3, 2), Ratio::of(-1, 4), Ratio::of(1, 3)];

    ratios.sort_by(|first, second| first.compare(second).into());

    assert_eq!(ratios, [Ratio::of(-1, 4), Ratio::of(1, 3), Ratio::of(3, 2)]);
}
