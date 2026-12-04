use std::future::Future;

/// What the photo shows, as the reading says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhotoShows {
    /// A recipe, read below.
    ARecipe,
    /// Something else than a recipe.
    NotARecipe,
    /// Nothing the reading could make out.
    Nothing,
}

/// A line of a component as the reading transcribed it: its text as written, and its parts as the
/// reading split them, each a text the core reads. The reading reads no number itself.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LineAsRead {
    /// The line as written on the sheet, which the screen quotes.
    pub written: String,
    /// The quantity as written, `250`, `1/2`, `1,5`; none when the line gives none.
    pub quantity: Option<String>,
    /// The unit as written, `g`, `cl`, `sachet`; none when the line gives none.
    pub unit: Option<String>,
    /// What the line names, an ingredient or a recipe, as written.
    pub name: Option<String>,
    /// What follows the name, `fondu`, `tamisée`.
    pub note: Option<String>,
    /// Whether the reading could make the line out.
    pub is_legible: bool,
}

/// A step as the reading transcribed it: its text, and each time it names as written, `10 min`,
/// `45 min four ventilé`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StepAsRead {
    pub text: String,
    pub times: Vec<String>,
}

/// A sheet of a recipe as the reading transcribed it, every part a text as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetAsRead {
    pub shows: PhotoShows,
    pub name: Option<String>,
    /// The yield as written, `2 cakes`, `24 pièces`, `1,2 kg`.
    pub r#yield: Option<String>,
    pub lines: Vec<LineAsRead>,
    pub steps: Vec<StepAsRead>,
}

/// The names the reading is given, so that it writes a name as the station knows it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NamesKnown {
    pub articles: Vec<String>,
    pub recipes: Vec<String>,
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
/// which transcribes and never decides.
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
