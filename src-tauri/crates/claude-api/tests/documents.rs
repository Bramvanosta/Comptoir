//! One question about a PDF (CPT-29.2 AC1, AC3 and AC4): the request sent with the PDF as a
//! `document` block, the answer read, the failures of the API, played by a local server, and a PDF
//! past the limits of Anthropic's page on PDF support refused before anything is sent. Fictional
//! key and PDFs, drawn by the test.

mod support;

use claude_api::{
    Answered, Client, DocumentQuestion, Failure, MOST_PDF_PAGES,
    MOST_PDF_PAGES_UNDER_A_MILLION_TOKENS, Usage, pdf_as_sent,
};
use lopdf::{
    Dictionary, Document, EncryptionState, EncryptionVersion, Object, Permissions, Stream,
    dictionary,
};
use serde_json::json;
use support::{Played, a_closed_address};

const KEY: &str = "exemple-cle";

/// How a PDF of the tests is locked: not at all, by an owner password alone (it opens without a
/// password, its restrictions say what a reader may do), or by a user password (it opens with it
/// alone).
#[derive(Clone, Copy)]
enum Lock {
    None,
    OwnerPasswordAlone,
    UserPassword,
}

/// What each page of the PDFs of the tests writes: fictional.
const PAGE_TEXT: &str = "Facture exemple, fictive";

/// A PDF of `pages` A4 pages, each writing `PAGE_TEXT`, locked as `lock` says by the standard
/// security handler (RC4 of 128 bits, the restrictions of a supplier's invoice: printing alone).
/// The same bytes each time: no date, a fixed identifier, and the padding of `/U` fixed.
fn a_pdf(pages: usize, lock: Lock) -> Vec<u8> {
    let mut document = Document::with_version("1.5");
    let pages_id = document.new_object_id();
    let font = document.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let kids: Vec<Object> = (0..pages)
        .map(|_| {
            let text = format!("BT /F1 12 Tf 72 770 Td ({PAGE_TEXT}) Tj ET");
            let content = document.add_object(Stream::new(Dictionary::new(), text.into_bytes()));
            document
                .add_object(dictionary! {
                    "Type" => "Page",
                    "Parent" => pages_id,
                    "Contents" => content,
                })
                .into()
        })
        .collect();
    document.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => i64::try_from(pages).expect("a count"),
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            "Resources" => dictionary! { "Font" => dictionary! { "F1" => font } },
        }),
    );
    let catalog = document.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    document.trailer.set("Root", catalog);
    let user_password = match lock {
        Lock::None => None,
        Lock::OwnerPasswordAlone => Some(""),
        Lock::UserPassword => Some("lecteur-exemple"),
    };
    if let Some(user_password) = user_password {
        let id = Object::string_literal(b"exemple-fictif-0".to_vec());
        document.trailer.set("ID", vec![id.clone(), id]);
        let state = EncryptionState::try_from(EncryptionVersion::V2 {
            document: &document,
            owner_password: "proprietaire-exemple",
            user_password,
            key_length: 128,
            permissions: Permissions::PRINTABLE,
        })
        .expect("a state of encryption");
        document.encrypt(&state).expect("encrypted");
        // Revision 3 checks the first 16 bytes of `/U` alone and lopdf pads the rest with random
        // bytes: fixed here, so the file is the same each time.
        let encrypt = document
            .trailer
            .get(b"Encrypt")
            .and_then(Object::as_reference)
            .expect("its dictionary of encryption");
        let handler = document
            .get_object_mut(encrypt)
            .and_then(Object::as_dict_mut)
            .expect("a dictionary");
        let mut user = handler
            .get(b"U")
            .and_then(Object::as_str)
            .expect("its /U")
            .to_vec();
        user[16..].fill(0);
        handler.set("U", Object::string_literal(user));
    }
    let mut bytes = Vec::new();
    document.save_to(&mut bytes).expect("a PDF written");
    bytes
}

/// Whether bytes hold a text.
fn holds(bytes: &[u8], text: &str) -> bool {
    bytes
        .windows(text.len())
        .any(|window| window == text.as_bytes())
}

fn schema() -> serde_json::Value {
    json!({
        "type": "object",
        "properties": { "number": { "type": "string" } },
        "required": ["number"],
        "additionalProperties": false,
    })
}

/// A message of the API whose answer is `text`, ended as `stop_reason` says.
fn message(stop_reason: &str, text: &str) -> String {
    json!({
        "id": "msg_exemple",
        "type": "message",
        "role": "assistant",
        "model": "claude-exemple",
        "content": [{ "type": "text", "text": text }],
        "stop_reason": stop_reason,
        "usage": { "input_tokens": 4210, "output_tokens": 655 },
    })
    .to_string()
}

async fn asked(base: &str, pdf: &[u8], most_pages: usize) -> Answered {
    let schema = schema();
    let question = DocumentQuestion {
        model: "claude-exemple",
        pdf,
        most_pages,
        question: "Que dit la facture ?",
        schema: &schema,
        max_tokens: 4000,
    };
    Client::new(base).ask_about_a_pdf(KEY, &question).await
}

#[tokio::test]
async fn ac1_one_request_carries_the_key_the_pdf_as_a_document_before_the_question_and_the_schema()
{
    let pdf = a_pdf(1, Lock::None);
    let played = Played::answering(200, message("end_turn", r#"{"number":"EX-0001"}"#)).await;

    let answered = asked(&played.base(), &pdf, MOST_PDF_PAGES).await;

    assert_eq!(answered.answer, Ok(json!({ "number": "EX-0001" })));
    assert_eq!(
        answered.usage,
        Some(Usage {
            input_tokens: 4210,
            output_tokens: 655,
        })
    );
    let request = played.request().await;
    assert!(request.starts_with("POST /v1/messages "), "{request}");
    assert!(request.contains("x-api-key: exemple-cle\r\n"), "{request}");
    assert!(
        request.contains("anthropic-version: 2026-10-21\r\n"),
        "{request}"
    );
    assert!(
        request.contains("content-type: application/json\r\n"),
        "{request}"
    );
    let body: serde_json::Value =
        serde_json::from_str(&request[request.find("\r\n\r\n").expect("a body") + 4..])
            .expect("a JSON body");
    let content = &body["messages"][0]["content"];
    assert_eq!(content[0]["type"], "document", "the PDF first");
    assert_eq!(content[0]["source"]["type"], "base64");
    assert_eq!(content[0]["source"]["media_type"], "application/pdf");
    use base64::Engine;
    let sent = base64::engine::general_purpose::STANDARD
        .decode(content[0]["source"]["data"].as_str().expect("its data"))
        .expect("base 64");
    assert_eq!(sent, pdf, "byte for byte");
    assert_eq!(
        content[1],
        json!({ "type": "text", "text": "Que dit la facture ?" })
    );
    assert_eq!(body["output_config"]["format"]["type"], "json_schema");
    assert_eq!(body["output_config"]["format"]["schema"], schema());
}

#[tokio::test]
async fn ac1_an_answer_that_is_no_json_cut_or_declined_is_a_failure_never_half_an_answer() {
    let pdf = a_pdf(1, Lock::None);
    for (body, failure) in [
        (message("end_turn", "pas du JSON"), Failure::Unexpected),
        (message("max_tokens", r#"{"number":"EX"#), Failure::Cut),
        (message("refusal", ""), Failure::Declined),
    ] {
        let played = Played::answering(200, body).await;

        let answered = asked(&played.base(), &pdf, MOST_PDF_PAGES).await;

        assert_eq!(answered.answer, Err(failure));
        assert!(answered.usage.is_some(), "billed, so taken: {failure:?}");
    }
}

#[test]
fn ac3_the_pages_of_a_pdf_are_counted_within_the_limits_of_anthropic() {
    let pages = |pdf: &[u8], most_pages| pdf_as_sent(pdf, most_pages).map(|sent| sent.pages);
    assert_eq!(pages(&a_pdf(3, Lock::None), MOST_PDF_PAGES), Ok(3));
    assert_eq!(
        pages(&a_pdf(MOST_PDF_PAGES, Lock::None), MOST_PDF_PAGES),
        Ok(600)
    );
    for (pdf, most_pages) in [
        (a_pdf(MOST_PDF_PAGES + 1, Lock::None), MOST_PDF_PAGES),
        (
            a_pdf(101, Lock::None),
            MOST_PDF_PAGES_UNDER_A_MILLION_TOKENS,
        ),
        (a_pdf(0, Lock::None), MOST_PDF_PAGES),
        (a_pdf(1, Lock::UserPassword), MOST_PDF_PAGES),
        (b"%PDF-1.4 rien de plus".to_vec(), MOST_PDF_PAGES),
    ] {
        assert_eq!(pages(&pdf, most_pages), Err(Failure::OutOfLimits));
    }
}

#[test]
fn ac3_a_pdf_locked_by_an_owner_password_alone_is_sent_as_the_copy_decrypted() {
    let locked = a_pdf(2, Lock::OwnerPasswordAlone);
    assert!(holds(&locked, "/Encrypt"), "the fixture is encrypted");
    assert!(!holds(&locked, PAGE_TEXT), "its text is not in the clear");
    assert_eq!(locked, a_pdf(2, Lock::OwnerPasswordAlone), "the same bytes");

    let sent = pdf_as_sent(&locked, MOST_PDF_PAGES).expect("taken");

    assert_eq!(sent.pages, 2);
    let decrypted = sent.decrypted.expect("the copy decrypted");
    assert!(!holds(&decrypted, "/Encrypt"), "a standard PDF");
    assert!(holds(&decrypted, PAGE_TEXT), "its text in the clear");
    let read = Document::load_mem(&decrypted).expect("a PDF");
    assert!(!read.was_encrypted() && !read.is_encrypted());
    assert_eq!(read.get_pages().len(), 2);
    let plain = pdf_as_sent(&a_pdf(2, Lock::None), MOST_PDF_PAGES).expect("taken");
    assert_eq!(
        plain.decrypted, None,
        "a PDF without a lock is sent as given"
    );
}

#[tokio::test]
async fn ac3_a_pdf_locked_by_an_owner_password_alone_is_read_its_restrictions_dropped() {
    let locked = a_pdf(1, Lock::OwnerPasswordAlone);
    let played = Played::answering(200, message("end_turn", r#"{"number":"EX-0001"}"#)).await;

    let answered = asked(&played.base(), &locked, MOST_PDF_PAGES).await;

    assert_eq!(answered.answer, Ok(json!({ "number": "EX-0001" })));
    let request = played.request().await;
    let body: serde_json::Value =
        serde_json::from_str(&request[request.find("\r\n\r\n").expect("a body") + 4..])
            .expect("a JSON body");
    use base64::Engine;
    let sent = base64::engine::general_purpose::STANDARD
        .decode(
            body["messages"][0]["content"][0]["source"]["data"]
                .as_str()
                .expect("its data"),
        )
        .expect("base 64");
    let expected = pdf_as_sent(&locked, MOST_PDF_PAGES)
        .expect("taken")
        .decrypted
        .expect("decrypted");
    assert_eq!(sent, expected, "the copy decrypted, not the file locked");
}

#[tokio::test]
async fn ac3_a_pdf_past_the_limits_is_refused_and_nothing_is_sent() {
    // Nothing listens at the address: a request sent would be `Unreachable`.
    let nowhere = a_closed_address().await;
    for pdf in [
        a_pdf(MOST_PDF_PAGES + 1, Lock::None),
        a_pdf(1, Lock::UserPassword),
    ] {
        let answered = asked(&nowhere, &pdf, MOST_PDF_PAGES).await;

        assert_eq!(
            answered,
            Answered {
                usage: None,
                answer: Err(Failure::OutOfLimits),
            }
        );
    }
}

#[tokio::test]
async fn ac4_the_failures_of_the_api_are_read_from_their_status_and_took_nothing() {
    let pdf = a_pdf(1, Lock::None);
    for (status, body, failure) in [
        (
            401,
            r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#,
            Failure::KeyRefused,
        ),
        (
            400,
            r#"{"type":"error","error":{"type":"invalid_request_error","message":"Your credit balance is too low to access the Anthropic API."}}"#,
            Failure::NoCredit,
        ),
        (
            529,
            r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
            Failure::Busy,
        ),
    ] {
        let played = Played::answering(status, body).await;

        let answered = asked(&played.base(), &pdf, MOST_PDF_PAGES).await;

        assert_eq!(answered.answer, Err(failure), "{status}");
        assert_eq!(answered.usage, None, "{status}");
    }
    let unreached = asked(&a_closed_address().await, &pdf, MOST_PDF_PAGES).await;
    assert_eq!(
        unreached,
        Answered {
            usage: None,
            answer: Err(Failure::Unreachable),
        }
    );
}
