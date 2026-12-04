use comptoir_assistant::{ApiKey, ApiKeyOutcome};

#[test]
fn a_key_is_trimmed_and_said_by_its_last_four_characters() {
    let key = ApiKey::parse("  exemple-cle-api-7Qa2 \n").expect("a key");
    assert_eq!(key.as_sent(), "exemple-cle-api-7Qa2");
    assert_eq!(key.ending(), "7Qa2");
    assert_eq!(format!("{key:?}"), "ApiKey(…7Qa2)");
}

#[test]
fn a_key_shorter_than_four_characters_is_said_whole() {
    assert_eq!(ApiKey::parse("ab").expect("a key").ending(), "ab");
}

#[test]
fn an_empty_key_is_refused() {
    let refusal = ApiKey::parse(" \t ").expect_err("empty");
    assert_eq!(refusal.outcome, ApiKeyOutcome::Empty);
}

#[test]
fn a_key_of_more_than_two_hundred_characters_is_refused_without_repeating_it() {
    let typed = "x".repeat(201);
    let refusal = ApiKey::parse(&typed).expect_err("too long");
    assert_eq!(refusal.outcome, ApiKeyOutcome::TooLong);
    assert!(!refusal.message.contains("xxx"));
    assert!(ApiKey::parse(&"x".repeat(200)).is_ok());
}

#[test]
fn a_key_with_a_line_break_a_space_or_an_invisible_character_inside_is_refused() {
    for typed in [
        "exemple\ncle",
        "exemple cle",
        "exemple\u{200B}cle",
        "exemple\u{7}cle",
    ] {
        let refusal = ApiKey::parse(typed).expect_err(typed);
        assert_eq!(refusal.outcome, ApiKeyOutcome::NotOneWord, "{typed:?}");
    }
}
