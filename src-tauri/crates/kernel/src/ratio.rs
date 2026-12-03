use std::cmp::Ordering;
use std::fmt;

use num_bigint::{BigInt, Sign as BigIntSign};
use num_rational::BigRational;

/// The sign of a number, and of a comparison: the sign of the first minus the second.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sign {
    Negative,
    Zero,
    Positive,
}

/// The order a sign of a comparison gives, so that a list is sorted by it:
/// `sort_by(|a, b| a.compare(b).into())`.
impl From<Sign> for Ordering {
    fn from(sign: Sign) -> Self {
        match sign {
            Sign::Negative => Self::Less,
            Sign::Zero => Self::Equal,
            Sign::Positive => Self::Greater,
        }
    }
}

/// The sign of a comparison an order gives.
impl From<Ordering> for Sign {
    fn from(ordering: Ordering) -> Self {
        match ordering {
            Ordering::Less => Self::Negative,
            Ordering::Equal => Self::Zero,
            Ordering::Greater => Self::Positive,
        }
    }
}

/// Why a text is refused as a decimal number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParsingOutcome {
    /// The text is not a decimal number.
    NotADecimal,
    /// The text has a point that could separate thousands as well as decimals.
    AmbiguousPoint,
}

/// Why a division is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DivisionOutcome {
    DivisionByZero,
}

/// A refusal: its outcome and one line that says what is wrong.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Refusal<Outcome> {
    pub outcome: Outcome,
    pub message: String,
}

impl<Outcome> Refusal<Outcome> {
    pub(crate) fn new(outcome: Outcome, message: String) -> Self {
        Self { outcome, message }
    }
}

// The decimal separator of a person is the comma. A point is one too, except before exactly three
// digits, where a supplier may as well have written thousands: `1.250` is refused, not guessed.
const COMMA: char = ',';
const POINT: char = '.';
const DIGITS_OF_A_THOUSANDS_GROUP: usize = 3;
// What may separate groups of three digits: a space, a no-break space, or a narrow no-break space
// (the one French formatting writes).
const GROUP_SEPARATORS: [char; 3] = [' ', '\u{a0}', '\u{202f}'];
// The longest text that is read, and the most of a text that a message repeats, counted as the
// TypeScript counts a text's length (in UTF-16 code units): more than an amount or a quantity a
// person writes, and little enough that a text sent to keep the core busy costs nothing.
const LONGEST_TEXT: usize = 40;
const CUT_MARK: &str = "...";
const DECIMAL_BASE: u32 = 10;

/// A text as a refusal message repeats it: between quotes, cut after its first 40 characters. A
/// character that a cut would split in two (one written with two UTF-16 code units) is left out.
pub(crate) fn quoted(text: &str) -> String {
    if text.encode_utf16().count() <= LONGEST_TEXT {
        return format!("\"{text}\"");
    }
    let mut length = 0;
    let kept: String = text
        .chars()
        .take_while(|character| {
            length += character.len_utf16();
            length <= LONGEST_TEXT
        })
        .collect();
    format!("\"{kept}{CUT_MARK}\"")
}

/// The white space the TypeScript `trim` removes: Unicode white space, without the next line
/// (U+0085), with the zero width no-break space (U+FEFF).
fn is_trimmed(character: char) -> bool {
    (character.is_whitespace() && character != '\u{85}') || character == '\u{feff}'
}

fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether a whole part is digits, or digits grouped by three after a first group of one to three.
fn is_whole_part(text: &str) -> bool {
    if is_digits(text) {
        return true;
    }
    let mut groups = text.split(GROUP_SEPARATORS);
    let first = groups.next().expect("a split gives at least one group");
    is_digits(first)
        && first.len() <= DIGITS_OF_A_THOUSANDS_GROUP
        && groups.all(|group| is_digits(group) && group.len() == DIGITS_OF_A_THOUSANDS_GROUP)
}

/// The shape of a decimal text: its minus, the digits of its whole part, its separator and its
/// decimals. None for a text of another shape.
struct DecimalShape<'text> {
    minus: bool,
    whole: &'text str,
    separator: Option<char>,
    decimals: &'text str,
}

impl<'text> DecimalShape<'text> {
    /// A decimal number as a person or a supplier writes it: an optional minus, digits that may be
    /// grouped by three with a space, a no-break space or a narrow no-break space, then an
    /// optional comma or point and its decimals.
    fn of(text: &'text str) -> Option<Self> {
        let (minus, unsigned) = match text.strip_prefix('-') {
            Some(unsigned) => (true, unsigned),
            None => (false, text),
        };
        let (whole, separator, decimals) = match unsigned.find([COMMA, POINT]) {
            Some(at) => (
                &unsigned[..at],
                unsigned[at..].chars().next(),
                &unsigned[at + 1..],
            ),
            None => (unsigned, None, ""),
        };
        let decimals_are_read = separator.is_none() || is_digits(decimals);
        (is_whole_part(whole) && decimals_are_read).then_some(Self {
            minus,
            whole,
            separator,
            decimals,
        })
    }
}

/// An exact fraction of two whole numbers, kept in lowest terms with a positive denominator, so
/// that two equal ratios have the same shape. Nothing here goes through a floating-point number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ratio(BigRational);

impl Ratio {
    /// Zero.
    pub fn zero() -> Self {
        Self::of(0, 1)
    }

    /// One.
    pub fn one() -> Self {
        Self::of(1, 1)
    }

    /// The ratio of two whole numbers. Panics on a denominator of zero.
    pub fn of(numerator: impl Into<BigInt>, denominator: impl Into<BigInt>) -> Self {
        let (numerator, denominator) = (numerator.into(), denominator.into());
        assert!(
            denominator.sign() != BigIntSign::NoSign,
            "the ratio {numerator}/0 has a denominator of zero"
        );
        Self(BigRational::new(numerator, denominator))
    }

    /// The ratio a decimal text holds, such as `9,40`, `1 250,5`, `0.5` or `-3`: a comma or a point
    /// before the decimals, spaces between groups of three digits, any number of decimals. A point
    /// before exactly three digits, such as `1.250`, is refused as ambiguous, and a text longer
    /// than 40 characters is refused before it is read.
    pub fn parse(text: &str) -> Result<Self, Refusal<ParsingOutcome>> {
        // Counted in UTF-16 units as the TypeScript counts: a text it refuses for its length alone
        // that is 40 characters at most holds a character beyond the BMP, which the shape refuses
        // too, with the same message.
        let shape = if text.encode_utf16().count() > LONGEST_TEXT {
            None
        } else {
            DecimalShape::of(text.trim_matches(is_trimmed))
        };
        let Some(shape) = shape else {
            return Err(Refusal::new(
                ParsingOutcome::NotADecimal,
                format!(
                    "{} is not a decimal number: expected one such as 9,40 or 1 250,5",
                    quoted(text)
                ),
            ));
        };
        if shape.separator == Some(POINT) && shape.decimals.len() == DIGITS_OF_A_THOUSANDS_GROUP {
            return Err(Refusal::new(
                ParsingOutcome::AmbiguousPoint,
                format!(
                    "\"{text}\" could be a thousand or a decimal: write the decimals with a comma, such as 0,188, or the thousands with a space, such as 1 250"
                ),
            ));
        }
        let digits: String = shape
            .whole
            .chars()
            .filter(char::is_ascii_digit)
            .chain(shape.decimals.chars())
            .collect();
        let magnitude: BigInt = digits
            .parse()
            .expect("the shape of a decimal holds one digit at least, and digits alone");
        let numerator = if shape.minus { -magnitude } else { magnitude };
        let decimals = u32::try_from(shape.decimals.len())
            .expect("a text of 40 characters at most has fewer decimals than a u32 counts");
        Ok(Self::of(
            numerator,
            BigInt::from(DECIMAL_BASE).pow(decimals),
        ))
    }

    pub fn numerator(&self) -> &BigInt {
        self.0.numer()
    }

    pub fn denominator(&self) -> &BigInt {
        self.0.denom()
    }

    #[must_use]
    pub fn plus(&self, other: &Self) -> Self {
        Self(&self.0 + &other.0)
    }

    #[must_use]
    pub fn minus(&self, other: &Self) -> Self {
        Self(&self.0 - &other.0)
    }

    #[must_use]
    pub fn times(&self, factor: &Self) -> Self {
        Self(&self.0 * &factor.0)
    }

    /// The quotient, or the refusal of a division by zero.
    pub fn divided_by(&self, divisor: &Self) -> Result<Self, Refusal<DivisionOutcome>> {
        if divisor.is_zero() {
            return Err(Refusal::new(
                DivisionOutcome::DivisionByZero,
                format!("{self} cannot be divided by zero"),
            ));
        }
        Ok(Self(&self.0 / &divisor.0))
    }

    pub fn sign(&self) -> Sign {
        match self.numerator().sign() {
            BigIntSign::Minus => Sign::Negative,
            BigIntSign::NoSign => Sign::Zero,
            BigIntSign::Plus => Sign::Positive,
        }
    }

    pub fn is_zero(&self) -> bool {
        self.sign() == Sign::Zero
    }

    /// The sign of this ratio minus the other: negative when this one is the smaller.
    pub fn compare(&self, other: &Self) -> Sign {
        self.minus(other).sign()
    }
}

/// A whole number as the ratio it is.
impl<Whole: Into<BigInt>> From<Whole> for Ratio {
    fn from(whole: Whole) -> Self {
        Self::of(whole, 1)
    }
}

/// `47/5`, or `12` for a whole number: for a message, never for a screen.
impl fmt::Display for Ratio {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.denominator() == &BigInt::from(1) {
            write!(formatter, "{}", self.numerator())
        } else {
            write!(formatter, "{}/{}", self.numerator(), self.denominator())
        }
    }
}
