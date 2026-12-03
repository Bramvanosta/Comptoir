//! The ratios, amounts, quantities, conversions and unit prices an example writes, so that a case
//! reads like its criterion.

use comptoir_kernel::{Amount, BigInt, Conversion, Quantity, Ratio, Unit, UnitPrice};

/// The amount an example writes, such as `euros("9,40")`.
pub fn euros(text: &str) -> Amount {
    Amount::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The ratio an example writes, such as `ratio("1,5")`.
pub fn ratio(text: &str) -> Ratio {
    Ratio::parse(text).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// A whole number an example writes in base ten, as long as it is.
pub fn whole(digits: &str) -> BigInt {
    digits
        .parse()
        .unwrap_or_else(|_| panic!("{digits} is not a whole number"))
}

/// An amount divided by what an example knows is not zero.
pub fn divided(amount: &Amount, divisor: &Ratio) -> Amount {
    amount
        .divided_by(divisor)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// An amount as a French screen shows it, such as `0,77 €`. The real formatting belongs to the
/// interface; this one groups no thousands.
pub fn shown(amount: &Amount) -> String {
    let cents = amount.rounded_to_cents();
    let hundred = BigInt::from(100);
    let magnitude = if cents < BigInt::ZERO {
        -&cents
    } else {
        cents.clone()
    };
    let sign = if cents < BigInt::ZERO { "-" } else { "" };
    format!(
        "{sign}{},{:0>2} €",
        &magnitude / &hundred,
        &magnitude % &hundred
    )
}

fn quantity_in(unit: Unit, text: &str) -> Quantity {
    Quantity::of(ratio(text), unit)
}

/// The quantities an example writes, such as `grams("250")` or `litres("0,5")`.
pub fn grams(text: &str) -> Quantity {
    quantity_in(Unit::Gram, text)
}

pub fn kilograms(text: &str) -> Quantity {
    quantity_in(Unit::Kilogram, text)
}

pub fn millilitres(text: &str) -> Quantity {
    quantity_in(Unit::Millilitre, text)
}

pub fn litres(text: &str) -> Quantity {
    quantity_in(Unit::Litre, text)
}

pub fn pieces(text: &str) -> Quantity {
    quantity_in(Unit::Piece, text)
}

/// The conversion an example writes, such as `conversion(grams("60"), pieces("1"))`.
pub fn conversion(quantity: Quantity, equivalent: Quantity) -> Conversion {
    Conversion::between(quantity, equivalent)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The unit price an example writes, such as `unit_price(&euros("9,40"), &kilograms("1"))`.
pub fn unit_price(amount: &Amount, quantity: &Quantity) -> UnitPrice {
    UnitPrice::of(amount, quantity).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}
