//! The key's store and its check, and the preparation of a photo, in memory, for tests.

use std::pin::pin;
use std::sync::Mutex;
use std::task::{Context, Poll, Waker};

use crate::application::photo::{PhotoPreparation, PhotoUnreadable, PreparedPhoto};
use crate::application::ports::{KeyCheck, KeyCheckFailure, KeyStore};
use crate::domain::api_key::ApiKey;

/// A store of the key in memory.
#[derive(Debug, Default)]
pub struct InMemoryKeyStore {
    key: Mutex<Option<ApiKey>>,
}

impl InMemoryKeyStore {
    /// A store that holds the key, already kept.
    pub fn holding(key: &str) -> Self {
        Self {
            key: Mutex::new(Some(ApiKey::parse(key).expect("a key of the test"))),
        }
    }

    /// The key it holds, as sent.
    pub fn held(&self) -> Option<String> {
        self.key
            .lock()
            .expect("the store of the test")
            .as_ref()
            .map(|key| key.as_sent().to_string())
    }
}

/// The store of a test never fails.
#[derive(Debug)]
pub enum Never {}

impl std::fmt::Display for Never {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {}
    }
}

impl KeyStore for InMemoryKeyStore {
    type Error = Never;

    async fn read_key(&self) -> Result<Option<ApiKey>, Never> {
        Ok(self.key.lock().expect("the store of the test").clone())
    }

    async fn keep_key(&self, key: &ApiKey) -> Result<(), Never> {
        *self.key.lock().expect("the store of the test") = Some(key.clone());
        Ok(())
    }

    async fn remove_key(&self) -> Result<(), Never> {
        *self.key.lock().expect("the store of the test") = None;
        Ok(())
    }
}

/// A check that answers as it is told, and counts the keys it was asked about.
#[derive(Debug)]
pub struct ScriptedKeyCheck {
    answer: Result<(), KeyCheckFailure>,
    asked: Mutex<Vec<String>>,
}

impl ScriptedKeyCheck {
    pub fn accepting() -> Self {
        Self::answering(Ok(()))
    }

    pub fn answering(answer: Result<(), KeyCheckFailure>) -> Self {
        Self {
            answer,
            asked: Mutex::new(Vec::new()),
        }
    }

    /// The keys it was asked about, as sent.
    pub fn asked(&self) -> Vec<String> {
        self.asked.lock().expect("the check of the test").clone()
    }
}

impl KeyCheck for ScriptedKeyCheck {
    async fn check_key(&self, key: &ApiKey) -> Result<(), KeyCheckFailure> {
        self.asked
            .lock()
            .expect("the check of the test")
            .push(key.as_sent().to_string());
        self.answer
    }
}

/// A preparation that answers as it is told, and counts the photos it was given.
#[derive(Debug)]
pub struct ScriptedPreparation {
    answer: Result<PreparedPhoto, PhotoUnreadable>,
    given: Mutex<usize>,
}

impl ScriptedPreparation {
    /// Makes every photo the JPEG given.
    pub fn making(jpeg: &[u8]) -> Self {
        Self {
            answer: Ok(PreparedPhoto::of_jpeg(jpeg.to_vec())),
            given: Mutex::new(0),
        }
    }

    /// Refuses every photo.
    pub fn refusing() -> Self {
        Self {
            answer: Err(PhotoUnreadable),
            given: Mutex::new(0),
        }
    }

    /// How many photos it was given.
    pub fn given(&self) -> usize {
        *self.given.lock().expect("the preparation of the test")
    }
}

impl PhotoPreparation for ScriptedPreparation {
    async fn prepare(&self, _: &[u8]) -> Result<PreparedPhoto, PhotoUnreadable> {
        *self.given.lock().expect("the preparation of the test") += 1;
        self.answer.clone()
    }
}

/// The value of a future in memory, which waits on nothing: the doubles above never wait.
pub fn at_once<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("a future in memory waited"),
    }
}
