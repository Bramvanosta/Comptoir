//! The lines and texts a person types: composed, their spaces and line breaks made one kind,
//! trimmed, and refused when they hold a character nobody sees.

use icu_normalizer::ComposingNormalizerBorrowed;
use icu_properties::CodePointMapData;
use icu_properties::props::{GeneralCategory, GeneralCategoryGroup};
use icu_segmenter::GraphemeClusterSegmenter;

/// What is said of a line that holds a character nobody sees.
pub const SAID_OF_A_CONTROL_OR_FORMAT_CHARACTER: &str =
    "holds a control or format character, such as a tab or a line break";

const SAID_OF_A_TEXT_WITH_A_CONTROL_OR_FORMAT_CHARACTER: &str =
    "holds a control or format character other than a line break, such as a tab";

/// The zero width joiner, which holds the parts of one emoji together: a note keeps an emoji
/// sequence, a name does not.
const ZERO_WIDTH_JOINER: char = '\u{200D}';
const LINE_BREAK: char = '\n';
const CARRIAGE_RETURN: char = '\r';

fn category(c: char) -> GeneralCategory {
    CodePointMapData::<GeneralCategory>::new().get(c)
}

fn is_of(group: GeneralCategoryGroup, c: char) -> bool {
    group.contains(category(c))
}

/// Whether a character is a mark a letter carries once decomposed: an accent, a cedilla.
pub(crate) fn is_a_mark(c: char) -> bool {
    is_of(GeneralCategoryGroup::Mark, c)
}

/// Whether a character is a space of any width, the no-break ones too.
fn is_a_space(c: char) -> bool {
    is_of(GeneralCategoryGroup::SpaceSeparator, c)
}

/// Whether a character is a control character (a tab, a line break), a format character, which
/// nobody sees (a zero width space, one that reverses the reading order), or a line or paragraph
/// separator.
fn is_a_control_or_format_character(c: char) -> bool {
    is_a_control_character_or_separator_of_lines(c) || is_of(GeneralCategoryGroup::Format, c)
}

fn is_a_control_character_or_separator_of_lines(c: char) -> bool {
    is_of(GeneralCategoryGroup::Control, c) || is_a_separator_of_lines(c)
}

fn is_a_separator_of_lines(c: char) -> bool {
    is_of(
        GeneralCategoryGroup::LineSeparator.union(GeneralCategoryGroup::ParagraphSeparator),
        c,
    )
}

/// Whether a character is a format character other than the zero width joiner.
fn is_a_format_character_but_the_joiner(c: char) -> bool {
    c != ZERO_WIDTH_JOINER && is_of(GeneralCategoryGroup::Format, c)
}

/// Whether a character is one a text is trimmed of: a space, a line break, a tab, the byte order
/// mark, as the interface trims a text (`String.prototype.trim`).
fn is_trimmed(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{B}' | '\u{C}' | '\r' | '\u{FEFF}' | '\u{2028}' | '\u{2029}'
    ) || is_a_space(c)
}

/// A text trimmed as the interface trims it.
pub(crate) fn trimmed(text: &str) -> &str {
    text.trim_matches(is_trimmed)
}

/// The number of characters of a text as the interface counts them: its UTF-16 code units, so
/// that a limit is the same on both sides.
pub fn length_of(text: &str) -> usize {
    text.encode_utf16().count()
}

/// A text composed (Unicode NFC).
fn composed(text: &str) -> String {
    ComposingNormalizerBorrowed::new_nfc()
        .normalize(text)
        .into_owned()
}

/// A text as one line: composed (Unicode NFC), its runs of spaces made one space, trimmed.
pub(crate) fn one_line_of(text: &str) -> String {
    let mut line = String::with_capacity(text.len());
    let mut in_a_run_of_spaces = false;
    for c in composed(text).chars() {
        if is_a_space(c) {
            if !in_a_run_of_spaces {
                line.push(' ');
            }
            in_a_run_of_spaces = true;
        } else {
            line.push(c);
            in_a_run_of_spaces = false;
        }
    }
    trimmed(&line).to_string()
}

/// Whether a line holds a control or format character, which a name of one line never does.
pub(crate) fn holds_a_control_or_format_character(line: &str) -> bool {
    line.chars().any(is_a_control_or_format_character)
}

/// The optional line a text holds, such as the name of a pack: one line of the most characters
/// given, trimmed; no line for no text and for a text that is empty once trimmed. Otherwise what
/// is said of the text, to follow what the line is called (`the name of a pack`), which never
/// repeats the text.
pub fn optional_line_of(
    text: Option<&str>,
    most_characters: usize,
) -> Result<Option<String>, String> {
    optional_line_unless(holds_a_control_or_format_character, text, most_characters)
}

/// The line a text is made into when it is kept whatever it holds, such as the name an assistant
/// declared, which nobody can ask again: each control or format character and each separator of
/// lines becomes a space, the text is then one line (composed, its runs of spaces made one,
/// trimmed), cut to its first characters as a person sees them that fit in the most characters
/// given, and trimmed again; no line when nothing is left. `optional_line_of` keeps the line it
/// answers as it is.
pub fn fitted_line_of(text: &str, most_characters: usize) -> Option<String> {
    let seen: String = text
        .chars()
        .map(|c| {
            if is_a_control_or_format_character(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let line = one_line_of(&seen);
    let fitted = trimmed(first_characters_of(&line, most_characters));
    Some(fitted.to_string()).filter(|line| !line.is_empty())
}

/// The first characters of a text as a person sees them (grapheme clusters: a flag, an emoji with
/// its variation selector or its skin tone, a letter with its marks), each whole, as many as fit
/// in a length counted in UTF-16 units. Grapheme clusters follow the rules of Unicode (UAX #29),
/// which do not depend on a language.
pub fn first_characters_of(text: &str, length: usize) -> &str {
    let mut end = 0;
    let mut kept_length = 0;
    let mut breaks = GraphemeClusterSegmenter::new().segment_str(text);
    // The first break is the start of the text.
    breaks.next();
    for at in breaks {
        let segment_length = length_of(&text[end..at]);
        if kept_length + segment_length > length {
            break;
        }
        kept_length += segment_length;
        end = at;
    }
    &text[..end]
}

/// The optional line a note holds, such as the note of a component: read as `optional_line_of`
/// reads a line, but for the zero width joiner, which it keeps, so that an emoji sequence passes.
/// Every other format character is refused, and every control character.
pub fn optional_note_line_of(
    text: Option<&str>,
    most_characters: usize,
) -> Result<Option<String>, String> {
    optional_line_unless(
        |line| {
            line.chars().any(|c| {
                is_a_control_character_or_separator_of_lines(c)
                    || is_a_format_character_but_the_joiner(c)
            })
        },
        text,
        most_characters,
    )
}

fn optional_line_unless(
    holds_what_a_line_refuses: impl Fn(&str) -> bool,
    text: Option<&str>,
    most_characters: usize,
) -> Result<Option<String>, String> {
    let Some(text) = text else {
        return Ok(None);
    };
    let line = one_line_of(text);
    if length_of(&line) > most_characters {
        return Err(format!("has more than {most_characters} characters"));
    }
    if holds_what_a_line_refuses(&line) {
        return Err(SAID_OF_A_CONTROL_OR_FORMAT_CHARACTER.to_string());
    }
    Ok(Some(line).filter(|line| !line.is_empty()))
}

/// The most characters of a text of several lines a person types, the longest text the core keeps:
/// the note of a supplier or of an assumption of the forecast, the text of a step.
pub const MAXIMUM_TEXT_LENGTH: usize = 2000;

/// The optional text of several lines a text holds, such as the note of a supplier or the text of
/// a step: trimmed, composed (Unicode NFC), its line breaks kept and each written as one line
/// feed, of the most characters given once trimmed; no text for no text and for one that is empty
/// once trimmed. It refuses every other control character, a tab too, and every format character
/// but the zero width joiner, so that an emoji sequence passes. What is said of a text that is not
/// one follows what the text is called (`the note of a supplier`), and never repeats the text.
pub fn optional_text_of(
    text: Option<&str>,
    most_characters: usize,
) -> Result<Option<String>, String> {
    let Some(text) = text else {
        return Ok(None);
    };
    // A line break as each system writes it, the line and the paragraph separators of Unicode
    // too: a text of several lines keeps one kind.
    let mut kept = String::with_capacity(text.len());
    let composed = composed(text);
    let mut characters = composed.chars().peekable();
    while let Some(c) = characters.next() {
        if c == CARRIAGE_RETURN {
            characters.next_if_eq(&LINE_BREAK);
            kept.push(LINE_BREAK);
        } else if is_a_separator_of_lines(c) {
            kept.push(LINE_BREAK);
        } else {
            kept.push(c);
        }
    }
    let kept = trimmed(&kept);
    if length_of(kept) > most_characters {
        return Err(format!("has more than {most_characters} characters"));
    }
    let holds_what_a_text_refuses = kept.chars().any(|c| {
        (c != LINE_BREAK && is_of(GeneralCategoryGroup::Control, c))
            || is_a_format_character_but_the_joiner(c)
    });
    if holds_what_a_text_refuses {
        return Err(SAID_OF_A_TEXT_WITH_A_CONTROL_OR_FORMAT_CHARACTER.to_string());
    }
    Ok(Some(kept.to_string()).filter(|kept| !kept.is_empty()))
}
