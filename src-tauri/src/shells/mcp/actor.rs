//! The actor of the MCP server's writes: the assistant, named as its client declared itself when
//! it started.

use comptoir_journal::{Actor, MAXIMUM_ACTOR_NAME_LENGTH};
use comptoir_kernel::fitted_line_of;

/// The name of an assistant whose client declared none the journal can keep.
pub const UNNAMED_ASSISTANT: &str = "assistant";

/// The assistant whose client declared `declared` (its `clientInfo.name`), as the journal keeps an
/// actor's name: one line, without control or format character, cut to the longest name an actor
/// may have; `assistant` when nothing of it is left or when it declared nothing. A name is never
/// refused: the client cannot be asked again, and its writes must be kept.
pub fn assistant_declaring(declared: Option<&str>) -> Actor {
    let name = declared
        .and_then(|name| fitted_line_of(name, MAXIMUM_ACTOR_NAME_LENGTH))
        .unwrap_or_else(|| UNNAMED_ASSISTANT.to_string());
    Actor::Assistant { name }
}

#[cfg(test)]
mod tests {
    use comptoir_journal::{Actor, ActorKey, MAXIMUM_ACTOR_NAME_LENGTH, StationId};
    use comptoir_kernel::length_of;
    use uuid::Uuid;

    use super::*;

    fn assistant(name: &str) -> Actor {
        Actor::Assistant {
            name: name.to_string(),
        }
    }

    /// The name the journal keeps of an actor, read back from the key of an entry, which refuses
    /// any name the journal would not keep as it is.
    fn kept_by_the_journal(actor: &Actor) -> bool {
        let station = StationId::new(Uuid::nil());
        ActorKey::parse(&ActorKey::of(actor, station).to_string()).is_ok()
    }

    #[test]
    fn a_name_the_journal_keeps_is_the_assistants_name_as_it_was_declared() {
        assert_eq!(
            assistant_declaring(Some("Assistant exemple")),
            assistant("Assistant exemple")
        );
    }

    #[test]
    fn a_name_with_a_control_character_is_kept_with_a_space_in_its_place() {
        let actor = assistant_declaring(Some("Assistant\u{7}exemple\n"));

        assert_eq!(actor, assistant("Assistant exemple"));
        assert!(kept_by_the_journal(&actor));
    }

    #[test]
    fn a_name_longer_than_an_actors_is_cut_to_the_longest_the_journal_keeps() {
        let declared = format!(
            "Assistant exemple {}",
            "x".repeat(MAXIMUM_ACTOR_NAME_LENGTH)
        );

        let actor = assistant_declaring(Some(&declared));

        let Actor::Assistant { name } = &actor else {
            panic!("{actor:?} is no assistant");
        };
        assert_eq!(length_of(name), MAXIMUM_ACTOR_NAME_LENGTH);
        assert!(declared.starts_with(name.as_str()));
        assert!(kept_by_the_journal(&actor));
    }

    #[test]
    fn a_name_of_which_nothing_is_left_or_no_name_is_assistant() {
        for declared in [Some(""), Some(" \u{7}\u{200B}\t "), None] {
            assert_eq!(
                assistant_declaring(declared),
                assistant(UNNAMED_ASSISTANT),
                "{declared:?}"
            );
        }
    }
}
