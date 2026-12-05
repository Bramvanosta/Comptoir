use std::future::Future;

use crate::domain::article::ArticleId;
use crate::domain::channel::NamedChannel;

/// Where an article is sold as it is, read through the stores `S` of the write unit that deletes
/// the article or changes its type or its unit, under the lock the unit holds on the article. A
/// port beside the stores, not one of them, as `ArticleUses` is: Profitability keeps the sales and
/// the app crate composes the two (CPT-13.9), so that Purchasing never names Profitability. A sale
/// reads its article kept from deletion and from any change, so a sale made meanwhile is either
/// kept first, and met here, or meets the article as this unit leaves it.
pub trait ArticleSales<S> {
    type Error;

    /// The channels the article has a price on, in no order that is promised: none when it is
    /// sold nowhere.
    fn channels_selling_article(
        &self,
        stores: &mut S,
        id: ArticleId,
    ) -> impl Future<Output = Result<Vec<NamedChannel>, Self::Error>>;
}
