//! The preparation of a photo (CPT-24.3 AC1): what the core refuses before any preparation runs.

use comptoir_assistant::testing::{ScriptedPreparation, at_once};
use comptoir_assistant::{MAXIMUM_PHOTO_BYTES, PhotoUnreadable, prepare_photo};

/// An example of the bytes of a JPEG, as the preparation of the test makes it.
const JPEG: &[u8] = b"\xff\xd8 exemple de jpeg";

#[test]
fn ac1_a_photo_is_made_ready_by_the_preparation() {
    let preparation = ScriptedPreparation::making(JPEG);

    let prepared = at_once(prepare_photo(&preparation, b"une photo")).expect("ready");

    assert_eq!(prepared.jpeg(), JPEG);
    assert_eq!(preparation.given(), 1);
}

#[test]
fn ac1_no_bytes_or_more_than_30_mb_are_refused_without_running_the_preparation() {
    let preparation = ScriptedPreparation::making(JPEG);
    let too_many = vec![0u8; MAXIMUM_PHOTO_BYTES + 1];

    assert_eq!(
        at_once(prepare_photo(&preparation, b"")),
        Err(PhotoUnreadable)
    );
    assert_eq!(
        at_once(prepare_photo(&preparation, &too_many)),
        Err(PhotoUnreadable)
    );
    assert_eq!(preparation.given(), 0);
}

#[test]
fn ac1_what_the_preparation_cannot_read_is_refused() {
    let preparation = ScriptedPreparation::refusing();

    assert_eq!(
        at_once(prepare_photo(&preparation, b"pas une image")),
        Err(PhotoUnreadable)
    );
}
