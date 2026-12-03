use comptoir_kernel::{MAXIMUM_NAME_LENGTH, Name, first_characters_of, length_of};

/// The number of the first copy of a recipe, which its name does not say.
pub const FIRST_COPY: u32 = 1;

/// The name of a copy of a recipe: the name of the original followed by " (copie)" for the first,
/// then " (copie 2)", " (copie 3)" and so on. When the two would pass the bound of a name, the name
/// of the original is shortened first: it keeps its first characters as a person sees them
/// (grapheme clusters: a flag, an emoji with its variation selector or its skin tone), whole, as
/// many as fit in the UTF-16 units left for what follows; a space it then ends with meets the one
/// that follows, and a name makes one space of the two. Which of these names no recipe has is
/// decided beside it, by the recipes kept.
pub fn name_of_a_copy(original: &Name, number: u32) -> Name {
    let said = if number == FIRST_COPY {
        " (copie)".to_string()
    } else {
        format!(" (copie {number})")
    };
    let kept = first_characters_of(
        original.value(),
        MAXIMUM_NAME_LENGTH.saturating_sub(length_of(&said)),
    );
    // A name of at least one character, cut to leave room for what follows, then followed by it, is
    // one line of 1 to 120 characters: a refusal here is a fault of this function.
    Name::parse(&format!("{kept}{said}"), "the name of a copy of a recipe").unwrap_or_else(
        |refusal| {
            panic!(
                "The name of the copy {number} of a recipe is no name: {}.",
                refusal.message
            )
        },
    )
}
