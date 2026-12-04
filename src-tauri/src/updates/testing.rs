//! For tests only (`cfg(test)` or the feature `test-support`): a stand-in of the updater, whose feed
//! announces the release a test gives, and which records what it was asked.

use std::sync::Mutex;

use super::{Archive, DownloadFailure, Release, Update, Updater};

/// What the stand-in was asked, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    Feed,
    Download(String),
    Install(String),
}

/// The updater of a test: its feed announces `release` (or fails with `feed_failure`), its download
/// answers `download`, its install succeeds; every call is recorded in `asked`.
pub struct UpdaterStandIn {
    release: Option<Release>,
    feed_failure: Option<String>,
    download: Result<Archive, DownloadFailure>,
    asked: Mutex<Vec<Asked>>,
}

impl UpdaterStandIn {
    /// A feed that announces `version` with `notes`, an archive whose signature verifies.
    pub fn announcing(version: &str, notes: Option<&str>) -> Self {
        Self {
            release: Some(Release {
                version: version.to_string(),
                notes: notes.map(str::to_string),
            }),
            feed_failure: None,
            download: Ok(Archive(b"an example of an archive".to_vec())),
            asked: Mutex::new(Vec::new()),
        }
    }

    /// A feed that cannot be read.
    pub fn unreadable() -> Self {
        Self {
            feed_failure: Some("an example of a network failure".to_string()),
            ..Self::announcing("0.0.0", None)
        }
    }

    /// The same feed, its download answering `download`.
    pub fn downloading(self, download: Result<Archive, DownloadFailure>) -> Self {
        Self { download, ..self }
    }

    /// What the stand-in was asked so far.
    pub fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// How many times the feed was read.
    pub fn feed_reads(&self) -> usize {
        self.asked()
            .iter()
            .filter(|asked| **asked == Asked::Feed)
            .count()
    }

    /// Whether an archive was installed.
    pub fn installed(&self) -> bool {
        self.asked()
            .iter()
            .any(|asked| matches!(asked, Asked::Install(_)))
    }

    fn record(&self, asked: Asked) {
        self.asked
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(asked);
    }
}

impl Updater for UpdaterStandIn {
    async fn newest_release(&self) -> Result<Option<Release>, String> {
        self.record(Asked::Feed);
        match &self.feed_failure {
            Some(failure) => Err(failure.clone()),
            None => Ok(self.release.clone()),
        }
    }

    async fn download(&self, update: &Update) -> Result<Archive, DownloadFailure> {
        self.record(Asked::Download(update.version.to_string()));
        self.download.clone()
    }

    async fn install(&self, update: &Update, _archive: Archive) -> Result<(), String> {
        self.record(Asked::Install(update.version.to_string()));
        Ok(())
    }
}
