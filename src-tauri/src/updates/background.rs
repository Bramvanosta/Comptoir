//! The updates in the background (docs/decisions.md, "The redesign on Prune A, lot 12", P-25): the
//! check at start, at most once a day by the time at the station, only while "Rechercher
//! automatiquement" is on and never in a development build; the check a person asks for; the
//! download of an update found, without a word; its install when the application quits, or at once
//! when a person asks for it.

use std::sync::Mutex;

use comptoir_kernel::TimeAtTheStation;
use semver::Version;

use super::{
    Archive, CheckRecord, CheckRecords, RunningPlace, Update, UpdateRefusal, Updater,
    check_for_update, download_update,
};
use crate::startup::Build;

/// Where the updates of the application stand.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum UpdateStatus {
    /// No check has ended since the application started, nor earlier today.
    #[default]
    NotChecked,
    /// The feed is being read, or the update it offers downloaded.
    Checking,
    /// The feed offers no version newer than the application.
    UpToDate,
    /// The feed offers this update, not downloaded yet.
    Available(Update),
    /// The update is downloaded, its signature verified: it installs when the application quits.
    Ready(Update),
    /// The last check, its download or the install did not end, for this reason.
    Failed(UpdateRefusal),
}

/// What the start of the application did about updates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AtStart {
    /// A development build reads no feed: it is no bundle an update could replace.
    Off,
    /// "Rechercher automatiquement" is off: the feed is read only when a person asks.
    NotAutomatic,
    /// The feed answered earlier today, and what it offered is the version that runs.
    CheckedToday,
    /// The feed was read: where the updates stand after it.
    Checked(UpdateStatus),
}

#[derive(Default)]
struct State {
    status: UpdateStatus,
    checked: Option<TimeAtTheStation>,
    ready: Option<(Update, Archive)>,
}

/// The updates of the application at the version `running`: where they stand, when the feed was
/// last read, and the archive of an update downloaded, until it is installed. Each change of where
/// they stand is told to `on_change`, so that the windows read it again.
pub struct UpdatesInBackground {
    running: Version,
    state: Mutex<State>,
    on_change: Box<dyn Fn() + Send + Sync>,
}

impl UpdatesInBackground {
    /// The updates of the application at `running`, before any check.
    pub fn new(running: Version) -> Self {
        Self {
            running,
            state: Mutex::new(State::default()),
            on_change: Box::new(|| {}),
        }
    }

    /// The same, telling each change to `on_change`.
    pub fn telling(self, on_change: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            on_change: Box::new(on_change),
            ..self
        }
    }

    /// The version that runs.
    pub fn running(&self) -> &Version {
        &self.running
    }

    /// Where the updates stand.
    pub fn status(&self) -> UpdateStatus {
        self.state().status.clone()
    }

    /// When the feed was last read, at the station: by this run of the application, or earlier
    /// today by the one before.
    pub fn checked(&self) -> Option<TimeAtTheStation> {
        self.state().checked
    }

    /// The update downloaded, which installs when the application quits.
    pub fn ready(&self) -> Option<Update> {
        self.state()
            .ready
            .as_ref()
            .map(|(update, _)| update.clone())
    }

    /// The check at the start of the application, at `now` at the station. The feed is read when
    /// the build is a release, "Rechercher automatiquement" is on, and no check ended today with the
    /// version that runs as the newest; an update found is downloaded.
    pub async fn at_start(
        &self,
        build: Build,
        automatic: bool,
        now: TimeAtTheStation,
        records: &impl CheckRecords,
        updater: &impl Updater,
        place: &RunningPlace,
    ) -> AtStart {
        if build == Build::Development {
            return AtStart::Off;
        }
        if !automatic {
            return AtStart::NotAutomatic;
        }
        if let Some(last) = records.last()
            && last.at.day == now.day
            && last.newest <= self.running
        {
            self.change(|state| {
                state.status = UpdateStatus::UpToDate;
                state.checked = Some(last.at);
            });
            return AtStart::CheckedToday;
        }
        AtStart::Checked(self.check(build, now, records, updater, place).await)
    }

    /// A check at `now` at the station, whatever the day and the setting: the feed read and an update
    /// it offers downloaded, its signature verified. A check that ended is recorded, the version that
    /// runs as the newest when the feed offers none newer, the update once it is downloaded. While a
    /// check runs, another answers where it stands; a development build reads no feed.
    pub async fn check(
        &self,
        build: Build,
        now: TimeAtTheStation,
        records: &impl CheckRecords,
        updater: &impl Updater,
        place: &RunningPlace,
    ) -> UpdateStatus {
        if build == Build::Development {
            return self.status();
        }
        let begun = {
            let mut state = self.state();
            if state.status == UpdateStatus::Checking {
                false
            } else {
                state.status = UpdateStatus::Checking;
                true
            }
        };
        if !begun {
            return self.status();
        }
        (self.on_change)();
        let update = match check_for_update(updater, &self.running).await {
            Ok(update) => update,
            Err(UpdateRefusal::NoUpdate) => {
                records.record(&CheckRecord {
                    at: now,
                    newest: self.running.clone(),
                });
                return self.end(now, UpdateStatus::UpToDate, None);
            }
            Err(refusal) => return self.end(now, UpdateStatus::Failed(refusal), None),
        };
        if self.ready().as_ref() == Some(&update) {
            return self.end(now, UpdateStatus::Ready(update), None);
        }
        self.change(|state| {
            state.status = UpdateStatus::Available(update.clone());
            state.checked = Some(now);
        });
        match download_update(updater, &self.running, place, &update).await {
            Ok(archive) => {
                records.record(&CheckRecord {
                    at: now,
                    newest: update.version.clone(),
                });
                self.end(
                    now,
                    UpdateStatus::Ready(update.clone()),
                    Some((update, archive)),
                )
            }
            Err(refusal) => self.end(now, UpdateStatus::Failed(refusal), None),
        }
    }

    /// Installs the update now, from "Redémarrer" or "Installer et redémarrer": its archive when it
    /// is downloaded, downloaded first when it is only found. Once it answers `Ok`, the caller
    /// starts the application again; a refusal is where the updates stand from then on.
    pub async fn install_now(
        &self,
        updater: &impl Updater,
        place: &RunningPlace,
    ) -> Result<(), UpdateRefusal> {
        let ready = self.state().ready.take();
        let installed = match ready {
            Some((update, archive)) => updater
                .install(&update, archive)
                .await
                .map_err(UpdateRefusal::InstallFailed),
            None => match self.status() {
                UpdateStatus::Available(update) => {
                    match download_update(updater, &self.running, place, &update).await {
                        Ok(archive) => updater
                            .install(&update, archive)
                            .await
                            .map_err(UpdateRefusal::InstallFailed),
                        Err(refusal) => Err(refusal),
                    }
                }
                _ => Err(UpdateRefusal::NoUpdate),
            },
        };
        if let Err(refusal) = &installed {
            self.change(|state| state.status = UpdateStatus::Failed(refusal.clone()));
        }
        installed
    }

    /// Installs the update downloaded, when the application quits: nothing when none is; once, the
    /// archive given to the updater.
    pub async fn install_at_quit(
        &self,
        updater: &impl Updater,
    ) -> Option<Result<(), UpdateRefusal>> {
        let (update, archive) = self.state().ready.take()?;
        Some(
            updater
                .install(&update, archive)
                .await
                .map_err(UpdateRefusal::InstallFailed),
        )
    }

    fn end(
        &self,
        now: TimeAtTheStation,
        status: UpdateStatus,
        ready: Option<(Update, Archive)>,
    ) -> UpdateStatus {
        self.change(|state| {
            state.status = status.clone();
            state.checked = Some(now);
            if ready.is_some() {
                state.ready = ready;
            }
        });
        status
    }

    fn change(&self, changing: impl FnOnce(&mut State)) {
        changing(&mut self.state());
        (self.on_change)();
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}
