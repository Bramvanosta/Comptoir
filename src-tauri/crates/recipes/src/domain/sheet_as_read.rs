//! A sheet of a recipe as a reading transcribed it, every part a text as written: the core reads
//! them.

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
