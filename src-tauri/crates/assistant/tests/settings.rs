use comptoir_assistant::testing::{InMemoryKeyStore, ScriptedKeyCheck, at_once};
use comptoir_assistant::{
    ApiKeyOutcome, KeyCheckFailure, SaveKeyOutcome, read_assistant_settings, remove_assistant_key,
    save_assistant_key,
};

const KEPT: &str = "exemple-cle-gardee-AAAA";
const TYPED: &str = "exemple-cle-api-7Qa2";

#[test]
fn with_no_key_the_reading_is_off_and_no_ending_is_said() {
    let settings = at_once(read_assistant_settings(&InMemoryKeyStore::default())).unwrap();
    assert!(!settings.is_on());
    assert_eq!(settings.key_ending, None);
}

#[test]
fn with_a_key_kept_the_reading_is_on_and_its_ending_is_said() {
    let settings = at_once(read_assistant_settings(&InMemoryKeyStore::holding(KEPT))).unwrap();
    assert!(settings.is_on());
    assert_eq!(settings.key_ending.as_deref(), Some("AAAA"));
}

#[test]
fn a_key_accepted_is_kept_trimmed() {
    let store = InMemoryKeyStore::default();
    let check = ScriptedKeyCheck::accepting();
    let settings = at_once(save_assistant_key(&store, &check, &format!("  {TYPED}\n")))
        .unwrap()
        .expect("kept");
    assert_eq!(settings.key_ending.as_deref(), Some("7Qa2"));
    assert_eq!(store.held().as_deref(), Some(TYPED));
    assert_eq!(check.asked(), vec![TYPED.to_string()]);
}

#[test]
fn a_key_that_is_no_key_is_refused_and_nothing_is_asked_of_the_provider() {
    let store = InMemoryKeyStore::holding(KEPT);
    let check = ScriptedKeyCheck::accepting();
    let refusal = at_once(save_assistant_key(&store, &check, "exemple\ncle"))
        .unwrap()
        .expect_err("refused");
    assert_eq!(
        refusal.outcome,
        SaveKeyOutcome::InvalidKey(ApiKeyOutcome::NotOneWord)
    );
    assert!(check.asked().is_empty());
    assert_eq!(store.held().as_deref(), Some(KEPT));
}

#[test]
fn a_key_the_provider_refuses_or_does_not_answer_is_not_kept_and_the_kept_one_stays() {
    for (failure, outcome) in [
        (KeyCheckFailure::Refused, SaveKeyOutcome::KeyRefused),
        (
            KeyCheckFailure::Unreachable,
            SaveKeyOutcome::ProviderUnreachable,
        ),
    ] {
        let store = InMemoryKeyStore::holding(KEPT);
        let check = ScriptedKeyCheck::answering(Err(failure));
        let refusal = at_once(save_assistant_key(&store, &check, TYPED))
            .unwrap()
            .expect_err("refused");
        assert_eq!(refusal.outcome, outcome);
        assert_eq!(store.held().as_deref(), Some(KEPT));
    }
}

#[test]
fn removing_the_key_turns_the_reading_off_and_removing_none_succeeds() {
    let store = InMemoryKeyStore::holding(KEPT);
    let settings = at_once(remove_assistant_key(&store)).unwrap();
    assert!(!settings.is_on());
    assert_eq!(store.held(), None);
    let again = at_once(remove_assistant_key(&store)).unwrap();
    assert!(!again.is_on());
}
