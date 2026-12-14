//! What the message of a refusal says of an object: its identifier, and what uses it.

// What a message repeats of an identifier, which comes from outside: the length of a UUID.
const IDENTIFIER_LENGTH: usize = 36;
const BETWEEN_USES: &str = ", ";
// A message stays a line a person reads: it names this many uses, then counts the others. The
// data beside the message carries them all.
const MOST_USES_NAMED: usize = 3;

/// An identifier as the message of a refusal repeats it: no more of it than an identifier has,
/// counted as the interface counts characters (UTF-16 code units).
pub fn said_identifier(id: &str) -> &str {
    let mut units = 0;
    let end = id
        .char_indices()
        .find(|(_, c)| {
            units += c.len_utf16();
            units > IDENTIFIER_LENGTH
        })
        .map_or(id.len(), |(at, _)| at);
    &id[..end]
}

/// The message of the refusal to delete an object that is in use, which names what uses it: the
/// object as it is said, `the supplier "Grossiste exemple"`, and each use as it is said, `the offer
/// "Farine exemple T55, sac, 25 kg"`. It names the first three uses at most, then says how many
/// more there are, so that it does not grow with what uses the object.
pub fn said_in_use(object: &str, uses: &[&str]) -> String {
    said_used_by(&format!("{object} cannot be deleted"), uses)
}

/// The message of a refusal that names what uses an object, after what is refused of it, `the
/// article "Farine exemple T55" cannot become packaging`: the uses are named as `said_in_use` names
/// them.
pub fn said_used_by(refused: &str, uses: &[&str]) -> String {
    said_with(refused, "it is used by", uses)
}

/// The message of a refusal that names the channels an object is sold on, after what is refused
/// of it, `the recipe "Tarte exemple" cannot be deleted`: each channel as it is said, `the channel
/// "Marché"`, named as `said_in_use` names the uses.
pub fn said_sold_on(refused: &str, channels: &[&str]) -> String {
    said_with(refused, "it is sold on", channels)
}

/// The message of a refusal that names the products a channel sells, after what is refused of
/// it, `the channel "Commande" cannot be deleted`: each product as it is said, `the recipe "Tarte
/// exemple"`, named as `said_in_use` names the uses.
pub fn said_selling(refused: &str, products: &[&str]) -> String {
    said_with(refused, "it sells", products)
}

/// The message of a refusal that names the channels an article packs a product on, after what is
/// refused of it, `the article "Boîte exemple" cannot be deleted`: each channel as it is said,
/// named as `said_in_use` names the uses.
pub fn said_packaging_on(refused: &str, channels: &[&str]) -> String {
    said_with(refused, "it is packaging on", channels)
}

/// The message of a refusal that names the channels an article is sold on and those it packs a
/// product on, after what is refused of it, `the article "Beurre exemple" cannot be merged`: where
/// it is sold, then where it is packaging, each reason said as `said_sold_on` and
/// `said_packaging_on` say it, and only when it has channels.
pub fn said_sold_and_packaging_on(
    refused: &str,
    sold_on: &[&str],
    packaging_on: &[&str],
) -> String {
    let reasons = [
        ("it is sold on", sold_on),
        ("it is packaging on", packaging_on),
    ];
    let said: Vec<String> = reasons
        .iter()
        .filter(|(_, channels)| !channels.is_empty())
        .map(|(why, channels)| reason(why, channels))
        .collect();
    format!("{refused}: {}", said.join("; "))
}

fn said_with(refused: &str, why: &str, named: &[&str]) -> String {
    format!("{refused}: {}", reason(why, named))
}

/// Why it is refused and what it names: three of them, then a count of the others.
fn reason(why: &str, named: &[&str]) -> String {
    let first = named
        .iter()
        .take(MOST_USES_NAMED)
        .copied()
        .collect::<Vec<_>>()
        .join(BETWEEN_USES);
    let others = named.len().saturating_sub(MOST_USES_NAMED);
    if others > 0 {
        format!("{why} {first} and {others} more")
    } else {
        format!("{why} {first}")
    }
}
