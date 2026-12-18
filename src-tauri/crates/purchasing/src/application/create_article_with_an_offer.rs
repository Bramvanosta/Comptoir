use comptoir_journal::{Entries, Outcome, WriteFailure, WriteUnit};
use comptoir_kernel::{Amount, IdGenerator, Quantity, Refusal, StationTime};

use super::add_offer::{self, AddOfferOutcome};
use super::add_purchase_price::{self, AddPurchasePriceOutcome};
use super::article_ports::{ArticleAddition, ArticleReading, ArticleRepository};
use super::article_writes::{name_already_used, refused};
use super::create_article::{self, CreateArticleOutcome, CreateArticleRequest, defined};
use super::offer_ports::OfferRepository;
use super::purchase_price_ports::PurchasePriceRepository;
use super::supplier_ports::SupplierRepository;
use crate::domain::article::Article;
use crate::domain::offer::{Offer, OfferDescription};
use crate::domain::offer_details::OfferDetails;
use crate::domain::purchase_price::{PurchasePrice, PurchasePriceDescription};
use crate::domain::supplier::SupplierId;

/// Why creating an article with its first offer is refused: a refusal of the article, of its
/// offer, or of the price of that offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateArticleWithAnOfferOutcome {
    Article(CreateArticleOutcome),
    Offer(AddOfferOutcome),
    Price(AddPurchasePriceOutcome),
}

/// What creating an article with its first offer goes through: the articles read outside any
/// unit, the write unit, what gives the identifiers, and the time at the station, which the day of
/// the price is read from.
pub struct CreateArticleWithAnOfferPorts<'a, R, U> {
    pub articles: &'a R,
    pub writes: &'a U,
    pub ids: &'a dyn IdGenerator,
    pub station_time: &'a dyn StationTime,
}

/// The first offer of an article: its supplier, its pack, and the amount of that pack before tax
/// today at the venue, none for an offer without a price yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirstOffer {
    pub supplier_id: SupplierId,
    pub pack_size: Quantity,
    pub pack_name: Option<String>,
    pub amount: Option<Amount>,
}

type Creating = Result<Article, Refusal<CreateArticleWithAnOfferOutcome>>;

/// Creates an article with its first offer, which is then its preferred one, and the price of
/// that offer from today at the venue: all three and their entries in the journal as one unit, or
/// nothing. The article is judged first, then the offer, then the price, each before the unit
/// starts; then, in the unit, the name of the article among the others, and the supplier. Gives the
/// article created, or the refusal; fails when the unit does.
pub async fn create_article_with_an_offer<R, U>(
    ports: CreateArticleWithAnOfferPorts<'_, R, U>,
    request: CreateArticleRequest,
    first_offer: FirstOffer,
) -> Result<Creating, WriteFailure<U::Error>>
where
    U: WriteUnit,
    U::Stores: ArticleRepository<Error = U::Error>
        + SupplierRepository<Error = U::Error>
        + OfferRepository<Error = U::Error>
        + PurchasePriceRepository<Error = U::Error>,
    R: ArticleReading<Error = U::Error>,
{
    let actor = request.actor.clone();
    let article = match defined(request, ports.ids) {
        Ok(article) => article,
        Err(refusal) => return Ok(Err(of_the_article(refused(refusal)))),
    };
    let offer = match Offer::define(OfferDescription {
        id: ports.ids.new_id().into(),
        article_id: article.id(),
        supplier_id: first_offer.supplier_id,
        pack_size: first_offer.pack_size,
        pack_name: first_offer.pack_name,
        is_preferred: false,
        details: OfferDetails::default(),
        variant: None,
    }) {
        Ok(offer) => offer,
        Err(refusal) => {
            let refusal: Refusal<AddOfferOutcome> = super::offer_writes::refused(refusal);
            return Ok(Err(of_the_offer(refusal)));
        }
    };
    let price = match first_offer.amount {
        None => None,
        Some(amount) => {
            let today = ports.station_time.today();
            let description = PurchasePriceDescription {
                id: ports.ids.new_id().into(),
                offer_id: offer.id(),
                date: today,
                amount,
                invoice_id: None,
            };
            match PurchasePrice::entered_on(&today, description) {
                Ok(price) => Some(price),
                Err(refusal) => {
                    return Ok(Err(of_the_price(Refusal {
                        outcome: refusal.outcome.into(),
                        message: refusal.message,
                    })));
                }
            }
        }
    };
    let work = async |stores: &mut U::Stores, entries: &mut Entries| {
        create_with_its_offer(stores, entries, &article, &offer, price.as_ref()).await
    };
    let created = ports.writes.run(&actor, work).await?;
    let Err(Refusal {
        outcome:
            CreateArticleWithAnOfferOutcome::Article(CreateArticleOutcome::NameAlreadyUsed { .. }),
        ..
    }) = &created
    else {
        return Ok(created);
    };
    let (message, existing) = name_already_used(ports.articles, article.name())
        .await
        .map_err(WriteFailure::Failed)?;
    Ok(Err(Refusal {
        outcome: CreateArticleWithAnOfferOutcome::Article(CreateArticleOutcome::NameAlreadyUsed {
            existing,
        }),
        message,
    }))
}

/// The work of the unit: keeps the article, then its offer, then its price, each with its entry;
/// undoes all of them at the first refusal.
async fn create_with_its_offer<S, E>(
    stores: &mut S,
    entries: &mut Entries,
    article: &Article,
    offer: &Offer,
    price: Option<&PurchasePrice>,
) -> Result<Outcome<Creating>, E>
where
    S: ArticleRepository<Error = E>
        + SupplierRepository<Error = E>
        + OfferRepository<Error = E>
        + PurchasePriceRepository<Error = E>,
{
    if create_article::add_with_its_entry(stores, entries, article).await?
        != Outcome::Commit(ArticleAddition::Added)
    {
        return Ok(Outcome::Undo(Err(Refusal {
            outcome: CreateArticleWithAnOfferOutcome::Article(
                CreateArticleOutcome::NameAlreadyUsed { existing: None },
            ),
            message: String::new(),
        })));
    }
    if let Outcome::Undo(Err(refusal)) | Outcome::Commit(Err(refusal)) =
        add_offer::add_with_its_entry(stores, entries, offer).await?
    {
        return Ok(Outcome::Undo(Err(of_the_offer(refusal))));
    }
    if let Some(price) = price
        && let Outcome::Undo(Err(refusal)) | Outcome::Commit(Err(refusal)) =
            add_purchase_price::add_with_its_entry(stores, entries, price).await?
    {
        return Ok(Outcome::Undo(Err(of_the_price(refusal))));
    }
    Ok(Outcome::Commit(Ok(article.clone())))
}

fn of_the_article(
    refusal: Refusal<CreateArticleOutcome>,
) -> Refusal<CreateArticleWithAnOfferOutcome> {
    Refusal {
        outcome: CreateArticleWithAnOfferOutcome::Article(refusal.outcome),
        message: refusal.message,
    }
}

fn of_the_offer(refusal: Refusal<AddOfferOutcome>) -> Refusal<CreateArticleWithAnOfferOutcome> {
    Refusal {
        outcome: CreateArticleWithAnOfferOutcome::Offer(refusal.outcome),
        message: refusal.message,
    }
}

fn of_the_price(
    refusal: Refusal<AddPurchasePriceOutcome>,
) -> Refusal<CreateArticleWithAnOfferOutcome> {
    Refusal {
        outcome: CreateArticleWithAnOfferOutcome::Price(refusal.outcome),
        message: refusal.message,
    }
}
