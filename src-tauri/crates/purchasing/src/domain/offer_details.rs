use comptoir_kernel::{Refusal, optional_line_of};

/// The most characters the brand, the range or the label of an offer has, counted once trimmed.
pub const MAXIMUM_DETAIL_LENGTH: usize = 60;
/// The most characters the note of an offer has, counted once trimmed: a line the card shows.
pub const MAXIMUM_OFFER_NOTE_LENGTH: usize = 120;
/// The most characters the link to the page of a product has.
pub const MAXIMUM_LINK_LENGTH: usize = 2000;

/// What tells one offer from another beside its pack, each optional: the brand of the product
/// (`Marque exemple`), its range (`Inaya 65 %, pistoles`), its label as a free text until milestone
/// AL (`bio`, `Label Rouge`), the link to its page at the supplier, and a note (`Épuisé en
/// décembre`). The card of the offer shows them, and the line of a recipe costed at it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OfferDetails {
    pub brand: Option<String>,
    pub range: Option<String>,
    pub label: Option<String>,
    pub link: Option<String>,
    pub note: Option<String>,
}

/// A detail of an offer, which a refusal is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfferDetail {
    Brand,
    Range,
    Label,
    Link,
    Note,
}

impl OfferDetail {
    /// What a message calls the detail.
    fn said(self) -> &'static str {
        match self {
            Self::Brand => "the brand of an offer",
            Self::Range => "the range of an offer",
            Self::Label => "the label of an offer",
            Self::Link => "the link of an offer",
            Self::Note => "the note of an offer",
        }
    }
}

fn line_of(
    detail: OfferDetail,
    text: Option<&str>,
    most: usize,
) -> Result<Option<String>, Refusal<OfferDetail>> {
    optional_line_of(text, most).map_err(|what| Refusal {
        outcome: detail,
        message: format!("{} {what}", detail.said()),
    })
}

/// The link a text holds: one line without a space, of 2000 characters at most, that starts with
/// `https://` or `http://` and names a host; none for no text or an empty one.
fn link_of(text: Option<&str>) -> Result<Option<String>, Refusal<OfferDetail>> {
    let Some(link) = line_of(OfferDetail::Link, text, MAXIMUM_LINK_LENGTH)? else {
        return Ok(None);
    };
    let host = link
        .strip_prefix("https://")
        .or_else(|| link.strip_prefix("http://"))
        .map(|rest| rest.split(['/', '?', '#']).next().unwrap_or_default());
    if link.chars().any(char::is_whitespace) || host.is_none_or(str::is_empty) {
        return Err(Refusal {
            outcome: OfferDetail::Link,
            message: format!(
                "{} is the address of a page, such as https://example.com/product",
                OfferDetail::Link.said()
            ),
        });
    }
    Ok(Some(link))
}

impl OfferDetails {
    /// The details a person gave, each trimmed and empty made none, or the refusal of the first
    /// that is not one: a brand, a range or a label of one line of 60 characters at most, a note
    /// of one line of 120, a link to a page on the web.
    pub fn define(given: Self) -> Result<Self, Refusal<OfferDetail>> {
        Ok(Self {
            brand: line_of(
                OfferDetail::Brand,
                given.brand.as_deref(),
                MAXIMUM_DETAIL_LENGTH,
            )?,
            range: line_of(
                OfferDetail::Range,
                given.range.as_deref(),
                MAXIMUM_DETAIL_LENGTH,
            )?,
            label: line_of(
                OfferDetail::Label,
                given.label.as_deref(),
                MAXIMUM_DETAIL_LENGTH,
            )?,
            link: link_of(given.link.as_deref())?,
            note: line_of(
                OfferDetail::Note,
                given.note.as_deref(),
                MAXIMUM_OFFER_NOTE_LENGTH,
            )?,
        })
    }

    /// The value of a detail.
    pub fn of(&self, detail: OfferDetail) -> Option<&str> {
        match detail {
            OfferDetail::Brand => self.brand.as_deref(),
            OfferDetail::Range => self.range.as_deref(),
            OfferDetail::Label => self.label.as_deref(),
            OfferDetail::Link => self.link.as_deref(),
            OfferDetail::Note => self.note.as_deref(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_link(link: &str) -> Result<OfferDetails, Refusal<OfferDetail>> {
        OfferDetails::define(OfferDetails {
            link: Some(link.to_string()),
            ..OfferDetails::default()
        })
    }

    #[test]
    fn keeps_each_detail_trimmed_and_an_empty_one_as_none() {
        let details = OfferDetails::define(OfferDetails {
            brand: Some("  Marque exemple ".to_string()),
            range: Some(" ".to_string()),
            label: Some("bio".to_string()),
            link: Some(" https://epicerie-exemple.fr/inaya-65 ".to_string()),
            note: Some("Épuisé en décembre".to_string()),
        });

        assert_eq!(
            details,
            Ok(OfferDetails {
                brand: Some("Marque exemple".to_string()),
                range: None,
                label: Some("bio".to_string()),
                link: Some("https://epicerie-exemple.fr/inaya-65".to_string()),
                note: Some("Épuisé en décembre".to_string()),
            })
        );
    }

    #[test]
    fn refuses_a_link_that_is_not_the_address_of_a_page_and_a_brand_of_61_characters() {
        for link in [
            "epicerie-exemple.fr",
            "ftp://exemple.fr",
            "https://",
            "https://a b",
        ] {
            assert_eq!(
                with_link(link).map_err(|refusal| refusal.outcome),
                Err(OfferDetail::Link),
                "{link}"
            );
        }
        assert!(with_link("http://exemple.fr?x=1").is_ok());
        let brand = OfferDetails::define(OfferDetails {
            brand: Some("a".repeat(61)),
            ..OfferDetails::default()
        });
        assert_eq!(
            brand.map_err(|refusal| refusal.outcome),
            Err(OfferDetail::Brand)
        );
    }
}
