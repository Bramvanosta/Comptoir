//! The operation of the unit price of an article, answering the JSON of the route of the TypeScript
//! server it replaced (removed in CPT-06.20), and the unit price as the routes answered it, which
//! the list of the articles and the list of the offers of an article answer too.

use std::fmt::Display;

use comptoir_purchasing::{
    self as purchasing, NoUnitPriceReason as Reason, ReadUnitPriceOutcome, ReadUnitPricePorts,
    read_unit_price_of_article,
};
use uuid::Uuid;

use crate::contract::{
    ArticleUnitPrice, ErrorDto, MissingConversion, NoUnitPriceReason, NotPriced,
    PackDoesNotConvert, Priced, Quantity, Ratio, sentence_of,
};
use crate::purchasing::{PurchasingPorts, PurchasingUnit};

/// The unit price of the article that has the identifier, from the current price of its preferred
/// offer today at the venue, or why it has none.
pub async fn read_unit_price_of_article_inner<U, A, R, C, E>(
    ports: &PurchasingPorts<'_, U, A, R, C>,
    article_id: Uuid,
) -> Result<ArticleUnitPrice, ErrorDto>
where
    U: PurchasingUnit<E>,
    E: Display,
{
    let read = read_unit_price_of_article(
        ReadUnitPricePorts {
            articles: ports.unit,
            offers: ports.unit,
            station_time: ports.station_time,
        },
        article_id.into(),
    )
    .await
    .map_err(ErrorDto::database)?;
    read.map(|unit_price| unit_price_of(&unit_price))
        .map_err(|refusal| match refusal.outcome {
            ReadUnitPriceOutcome::UnknownArticle => ErrorDto::UnknownArticle {
                message: sentence_of(&refusal.message),
            },
        })
}

/// The unit price of an article, or why it has none, as the routes answered it.
pub(super) fn unit_price_of(unit_price: &purchasing::ArticleUnitPrice) -> ArticleUnitPrice {
    match unit_price {
        Ok(priced) => ArticleUnitPrice::Priced {
            outcome: Priced::Priced,
            amount: Ratio::of(priced.amount.euros()),
            per: Quantity::of(&priced.per),
            offer_id: priced.offer.id().to_string(),
            price_date: priced.price.date().to_string(),
        },
        Err(Reason::NoOffer) => ArticleUnitPrice::NotPriced {
            outcome: NotPriced::NotPriced,
            reason: NoUnitPriceReason::NoOffer,
        },
        Err(Reason::NoPrice) => ArticleUnitPrice::NotPriced {
            outcome: NotPriced::NotPriced,
            reason: NoUnitPriceReason::NoPrice,
        },
        Err(Reason::PackDoesNotConvert { from, to }) => ArticleUnitPrice::PackDoesNotConvert {
            outcome: NotPriced::NotPriced,
            reason: PackDoesNotConvert::PackDoesNotConvert,
            missing_conversion: MissingConversion {
                from: (*from).into(),
                to: (*to).into(),
            },
        },
    }
}

/// The Tauri command of the unit price of an article, its operation on the Purchasing of the
/// application.
#[cfg(feature = "desktop")]
pub mod tauri_commands {
    use tauri::State;
    use uuid::Uuid;

    use crate::contract::{ArticleUnitPrice, ErrorDto};
    use crate::purchasing::Purchasing;

    /// The unit price of an article today at the venue, or why it has none.
    #[tauri::command]
    #[specta::specta]
    pub async fn read_unit_price_of_article(
        purchasing: State<'_, Purchasing>,
        article_id: Uuid,
    ) -> Result<ArticleUnitPrice, ErrorDto> {
        super::read_unit_price_of_article_inner(&purchasing.ports().await, article_id).await
    }
}
