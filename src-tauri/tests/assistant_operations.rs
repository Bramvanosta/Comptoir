//! The operations of the assistant's settings, which the commands call as they are
//! (`commands/assistant.rs`): what they answer on a store and a check in memory is what the
//! interface receives. The keys are fictional examples.

use comptoir_assistant::KeyCheckFailure;
use comptoir_assistant::testing::{InMemoryKeyStore, ScriptedKeyCheck};
use comptoir_lib::commands::{
    read_assistant_settings_inner, remove_assistant_key_inner, save_assistant_key_inner,
};
use comptoir_lib::contract::{AssistantSettings, ErrorDto, InvalidInput, TypedRefusal};

/// An example of a key, fictional.
const KEY: &str = "sk-ant-exemple-0000-fictive-a1b2";
/// Another, fictional.
const OTHER_KEY: &str = "sk-ant-exemple-1111-fictive-z9y8";

fn off() -> AssistantSettings {
    AssistantSettings {
        on: false,
        key_ending: None,
    }
}

fn on_ending(ending: &str) -> AssistantSettings {
    AssistantSettings {
        on: true,
        key_ending: Some(ending.to_string()),
    }
}

#[tokio::test]
async fn ac1_the_settings_are_off_without_a_key_and_say_the_ending_of_one_kept() {
    assert_eq!(
        read_assistant_settings_inner(&InMemoryKeyStore::default()).await,
        Ok(off())
    );
    assert_eq!(
        read_assistant_settings_inner(&InMemoryKeyStore::holding(KEY)).await,
        Ok(on_ending("a1b2"))
    );
}

#[tokio::test]
async fn ac2_a_key_typed_with_spaces_around_is_kept_trimmed() {
    let (store, check) = (InMemoryKeyStore::default(), ScriptedKeyCheck::accepting());

    let answer = save_assistant_key_inner(&store, &check, format!("  {KEY}\n")).await;

    assert_eq!(answer, Ok(on_ending("a1b2")));
    assert_eq!(store.held().as_deref(), Some(KEY));
    assert_eq!(check.asked(), vec![KEY.to_string()]);
}

#[tokio::test]
async fn ac2_a_key_that_is_no_key_is_refused_on_its_field_without_asking_the_provider() {
    for (typed, reason) in [
        (String::from("   "), TypedRefusal::Empty),
        ("k".repeat(201), TypedRefusal::TooLong),
        (String::from("sk-ant\nexemple"), TypedRefusal::NotOneWord),
    ] {
        let (store, check) = (InMemoryKeyStore::default(), ScriptedKeyCheck::accepting());

        let answer = save_assistant_key_inner(&store, &check, typed).await;

        let Err(ErrorDto::InvalidInput { data, .. }) = answer else {
            panic!("refused on its field, got {answer:?}");
        };
        assert_eq!(
            data,
            InvalidInput {
                field: "key".to_string(),
                reason: Some(reason),
            }
        );
        assert_eq!(store.held(), None);
        assert!(check.asked().is_empty());
    }
}

#[tokio::test]
async fn ac3_a_key_the_provider_does_not_accept_leaves_the_key_kept_as_it_was() {
    for (failure, kind) in [
        (KeyCheckFailure::Refused, "key_refused"),
        (KeyCheckFailure::Unreachable, "provider_unreachable"),
    ] {
        let store = InMemoryKeyStore::holding(KEY);
        let check = ScriptedKeyCheck::answering(Err(failure));

        let answer = save_assistant_key_inner(&store, &check, OTHER_KEY.to_string()).await;

        let error = answer.expect_err("not kept");
        let wire = serde_json::to_value(&error).expect("the wire form of the failure");
        assert_eq!(wire["kind"], kind);
        assert_eq!(store.held().as_deref(), Some(KEY));
    }
}

#[tokio::test]
async fn ac4_removing_the_key_turns_the_reading_off_and_succeeds_when_none_is_kept() {
    let store = InMemoryKeyStore::holding(KEY);

    assert_eq!(remove_assistant_key_inner(&store).await, Ok(off()));
    assert_eq!(store.held(), None);
    assert_eq!(remove_assistant_key_inner(&store).await, Ok(off()));
}

#[test]
fn the_settings_cross_the_wire_in_camel_case() {
    let wire = serde_json::to_value(on_ending("a1b2")).expect("the wire form");
    assert_eq!(wire, serde_json::json!({ "on": true, "keyEnding": "a1b2" }));
}
