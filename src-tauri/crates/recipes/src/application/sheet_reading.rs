use std::future::Future;

use crate::domain::sheet_as_read::{PhotoShows, SheetAsRead};

/// The names the reading is given, so that it proposes a name as the station knows it: the
/// articles and the recipes a line may name, the categories a recipe may be put in, and the
/// appliances of the venue a step may run on, their names alone, never their power nor their use.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NamesKnown {
    pub articles: Vec<String>,
    pub recipes: Vec<String>,
    pub categories: Vec<String>,
    pub appliances: Vec<String>,
}

/// Why a sheet was not read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingFailure {
    /// The reading is off: no key is kept. Nothing was sent.
    KeyMissing,
    /// The provider refused the key.
    KeyRefused,
    /// The account of the key has no credit left.
    NoCredit,
    /// The provider could not be reached.
    ProviderUnreachable,
    /// The provider is busy for now.
    ProviderBusy,
    /// The photo could not be read: no image, or nothing the reading made out.
    PhotoUnreadable,
    /// The photo shows no recipe.
    NotARecipe,
}

impl ReadingFailure {
    /// Its word on the wire.
    pub fn word(self) -> &'static str {
        match self {
            Self::KeyMissing => "key_missing",
            Self::KeyRefused => "key_refused",
            Self::NoCredit => "no_credit",
            Self::ProviderUnreachable => "provider_unreachable",
            Self::ProviderBusy => "provider_busy",
            Self::PhotoUnreadable => "photo_unreadable",
            Self::NotARecipe => "not_a_recipe",
        }
    }
}

/// Reads the photo of a sheet, a JPEG made ready: through a provider of the station's choice,
/// which reads what is written and proposes the name, the components, the steps, their times and
/// a category; the core checks every number and decides.
pub trait RecipeSheetReading: Send + Sync {
    fn read_sheet(
        &self,
        jpeg: &[u8],
        names: &NamesKnown,
    ) -> impl Future<Output = Result<SheetAsRead, ReadingFailure>> + Send;
}

/// The sheet the photo shows, or why it was not read: a photo of no recipe, or of nothing the
/// reading made out, is a failure, never an empty sheet.
pub async fn read_recipe_sheet<R: RecipeSheetReading>(
    reading: &R,
    jpeg: &[u8],
    names: &NamesKnown,
) -> Result<SheetAsRead, ReadingFailure> {
    let sheet = reading.read_sheet(jpeg, names).await?;
    match sheet.shows {
        PhotoShows::ARecipe => Ok(sheet),
        PhotoShows::NotARecipe => Err(ReadingFailure::NotARecipe),
        PhotoShows::Nothing => Err(ReadingFailure::PhotoUnreadable),
    }
}
