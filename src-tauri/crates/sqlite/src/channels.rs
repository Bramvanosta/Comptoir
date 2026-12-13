//! The channels of Profitability on SQLite, in the table `channel` (migration 0026), read back
//! through the domain in the order they were created, that of their positions: a row the domain
//! refuses, a name longer than one line holds among them, is a corrupted one, whose read fails
//! rather than give a value half read. A unit holds the lock of writing from its first statement
//! (`BEGIN IMMEDIATE`), so a read for a change is a plain read.

use comptoir_kernel::{Amount, Ratio, RatioWireForm};
use comptoir_profitability::{
    ArticleId, Channel, ChannelAddition, ChannelDescription, ChannelId, ChannelReading,
    ChannelRemoval, ChannelReplacement, ChannelRepository, Product,
};
use sqlx::{Executor, Sqlite};

use crate::rows::{corrupted, id_of};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

/// The columns of a channel: its identifier, its name, and the two of each of its settings, null
/// together when it is not typed.
type ChannelRow = (
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// The statement that reads channels, its columns in the order of `ChannelRow`, followed by what
/// it is given: a literal, so that sqlx takes it as a statement written in the code.
macro_rules! select_channels {
    ($rest:literal) => {
        concat!(
            "SELECT id, name, default_vat_rate_numerator, default_vat_rate_denominator, ",
            "flat_amount_per_piece_numerator, flat_amount_per_piece_denominator, ",
            "target_margin_rate_numerator, target_margin_rate_denominator FROM channel ",
            $rest
        )
    };
}

/// A setting a row keeps in two columns: none when both are null, a ratio when both are given.
/// One without the other, or what is no ratio, is said by `said`.
pub(crate) fn setting_of(
    numerator: Option<String>,
    denominator: Option<String>,
    said: impl Fn(&str) -> sqlx::Error,
) -> Result<Option<Ratio>, sqlx::Error> {
    match (numerator, denominator) {
        (None, None) => Ok(None),
        (Some(numerator), Some(denominator)) => RatioWireForm {
            numerator,
            denominator,
        }
        .read()
        .map(Some)
        .map_err(|refusal| said(&refusal.message)),
        _ => Err(said("one of its two columns is null, the other not")),
    }
}

/// The two columns of a setting: both null when it is none.
pub(crate) fn columns_of(setting: Option<&Ratio>) -> (Option<String>, Option<String>) {
    match setting.map(RatioWireForm::of) {
        Some(wire) => (Some(wire.numerator), Some(wire.denominator)),
        None => (None, None),
    }
}

/// The channel a row holds, through the domain.
fn channel_of(row: ChannelRow) -> Result<Channel, sqlx::Error> {
    let (id, name, vat_n, vat_d, flat_n, flat_d, target_n, target_d) = row;
    // The identifier first: a failure that names the channel names an identifier the domain
    // takes, never the text of a row kept past the checks.
    let id: ChannelId = id_of("channel", &id)?.into();
    let said = |why: &str| corrupted("channel", &id.to_string(), why);
    let setting = |numerator, denominator, what: &str| {
        setting_of(numerator, denominator, |why| {
            said(&format!("{what}: {why}"))
        })
    };
    let description = ChannelDescription {
        id,
        name,
        default_vat_rate: setting(vat_n, vat_d, "its default VAT rate")?,
        flat_amount_per_piece: setting(flat_n, flat_d, "its flat amount per piece")?
            .map(Amount::of_euros),
        target_margin_rate: setting(target_n, target_d, "its target margin rate")?,
    };
    Channel::define(description).map_err(|refusal| said(&refusal.message))
}

/// The channels a product has a price on, each once, in the order they were created: a recipe
/// by `sale.recipe_id`, an article by `sale.article_id`, each looked up by its index.
pub(crate) async fn channels_selling<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    product: Product,
) -> Result<Vec<Channel>, sqlx::Error> {
    let (statement, id) = match product {
        Product::Recipe(id) => (
            select_channels!(
                "WHERE id IN (SELECT channel_id FROM sale WHERE recipe_id = ?) ORDER BY position"
            ),
            id.to_string(),
        ),
        Product::Article(id) => (
            select_channels!(
                "WHERE id IN (SELECT channel_id FROM sale WHERE article_id = ?) ORDER BY position"
            ),
            id.to_string(),
        ),
    };
    let rows: Vec<ChannelRow> = sqlx::query_as(statement)
        .bind(id)
        .fetch_all(executor)
        .await?;
    rows.into_iter().map(channel_of).collect()
}

/// The channels the article packs a product on, each once, in the order they were created.
pub(crate) async fn channels_packed_with<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    article_id: ArticleId,
) -> Result<Vec<Channel>, sqlx::Error> {
    let rows: Vec<ChannelRow> = sqlx::query_as(select_channels!(
        "WHERE id IN (SELECT sale.channel_id FROM sale_packaging \
         JOIN sale ON sale.id = sale_packaging.sale_id WHERE sale_packaging.article_id = ?) \
         ORDER BY position"
    ))
    .bind(article_id.to_string())
    .fetch_all(executor)
    .await?;
    rows.into_iter().map(channel_of).collect()
}

async fn every_channel<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
) -> Result<Vec<Channel>, sqlx::Error> {
    let rows: Vec<ChannelRow> = sqlx::query_as(select_channels!("ORDER BY position"))
        .fetch_all(executor)
        .await?;
    rows.into_iter().map(channel_of).collect()
}

impl ChannelReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn list_channels(&self) -> Result<Vec<Channel>, sqlx::Error> {
        every_channel(self.pool()).await
    }
}

/// The channels read at each call, outside any unit.
impl ChannelReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn list_channels(&self) -> Result<Vec<Channel>, sqlx::Error> {
        every_channel(self.pool()).await
    }
}

/// The columns of the settings of a channel, in the order the statements write them.
fn settings_of(channel: &Channel) -> [Option<String>; 6] {
    let (vat_n, vat_d) = columns_of(channel.default_vat_rate());
    let (flat_n, flat_d) = columns_of(channel.flat_amount_per_piece().map(Amount::euros));
    let (target_n, target_d) = columns_of(channel.target_margin_rate());
    [vat_n, vat_d, flat_n, flat_d, target_n, target_d]
}

/// The write lock of the unit keeps the channels from any other change.
impl ChannelRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_channel_for_change(
        &mut self,
        id: ChannelId,
    ) -> Result<Option<Channel>, sqlx::Error> {
        let row: Option<ChannelRow> = sqlx::query_as(select_channels!("WHERE id = ?"))
            .bind(id.to_string())
            .fetch_optional(self.connection())
            .await?;
        row.map(channel_of).transpose()
    }

    /// The channel takes the position after every one kept, which the write lock of the unit
    /// holds free until it ends. A name already used, whatever its accents and case, is answered
    /// by the unique constraint on the folded name as a value, the statement doing nothing (`ON
    /// CONFLICT (folded_name) DO NOTHING`), so the unit goes on. An identifier another channel
    /// has is a failure.
    async fn add_channel(&mut self, channel: &Channel) -> Result<ChannelAddition, sqlx::Error> {
        let mut query = sqlx::query(
            "INSERT INTO channel (id, position, name, folded_name, default_vat_rate_numerator, \
             default_vat_rate_denominator, flat_amount_per_piece_numerator, \
             flat_amount_per_piece_denominator, target_margin_rate_numerator, \
             target_margin_rate_denominator) \
             VALUES (?, (SELECT coalesce(max(position), 0) + 1 FROM channel), ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT (folded_name) DO NOTHING",
        )
        .bind(channel.id().to_string())
        .bind(channel.name().value())
        .bind(channel.folded_name());
        for column in settings_of(channel) {
            query = query.bind(column);
        }
        let done = query.execute(self.connection()).await?;
        Ok(if done.rows_affected() == 1 {
            ChannelAddition::Added
        } else {
            ChannelAddition::NameAlreadyUsed
        })
    }

    /// The update keeps the position, and is guarded by the name being free, which the write lock
    /// of the unit holds free until it ends, so a name used is answered as a value. The unique
    /// constraint stays the last word, as an error: it fails the unit only when the guard is at
    /// fault.
    async fn replace_channel(
        &mut self,
        channel: &Channel,
    ) -> Result<ChannelReplacement, sqlx::Error> {
        let id = channel.id().to_string();
        let folded_name = channel.folded_name();
        let mut query = sqlx::query(
            "UPDATE channel SET name = ?, folded_name = ?, default_vat_rate_numerator = ?, \
             default_vat_rate_denominator = ?, flat_amount_per_piece_numerator = ?, \
             flat_amount_per_piece_denominator = ?, target_margin_rate_numerator = ?, \
             target_margin_rate_denominator = ? WHERE id = ? AND NOT EXISTS \
             (SELECT 1 FROM channel AS other WHERE other.folded_name = ? AND other.id <> ?)",
        )
        .bind(channel.name().value())
        .bind(&folded_name);
        for column in settings_of(channel) {
            query = query.bind(column);
        }
        let done = query
            .bind(&id)
            .bind(&folded_name)
            .bind(&id)
            .execute(self.connection())
            .await?;
        if done.rows_affected() == 1 {
            return Ok(ChannelReplacement::Replaced);
        }
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS (SELECT 1 FROM channel WHERE id = ?)")
                .bind(&id)
                .fetch_one(self.connection())
                .await?;
        Ok(if exists {
            ChannelReplacement::NameAlreadyUsed
        } else {
            ChannelReplacement::UnknownChannel
        })
    }

    /// The deletion is guarded by no sale being on the channel, which the write lock of the unit
    /// holds so until it ends, so a channel that sells is answered as a value; the foreign key of
    /// the sales stays the last word, as an error. The others keep their positions.
    async fn remove_channel(&mut self, id: ChannelId) -> Result<ChannelRemoval, sqlx::Error> {
        let id = id.to_string();
        let (place,): (i64,) = sqlx::query_as(
            "SELECT count(*) FROM channel WHERE position < \
             (SELECT position FROM channel WHERE id = ?)",
        )
        .bind(&id)
        .fetch_one(self.connection())
        .await?;
        let done = sqlx::query(
            "DELETE FROM channel WHERE id = ? AND NOT EXISTS \
             (SELECT 1 FROM sale WHERE sale.channel_id = channel.id)",
        )
        .bind(&id)
        .execute(self.connection())
        .await?;
        if done.rows_affected() == 1 {
            // A count is never below zero.
            let place = usize::try_from(place).unwrap_or_default();
            return Ok(ChannelRemoval::Removed { place });
        }
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS (SELECT 1 FROM channel WHERE id = ?)")
                .bind(&id)
                .fetch_one(self.connection())
                .await?;
        Ok(if exists {
            ChannelRemoval::SellsAProduct
        } else {
            ChannelRemoval::UnknownChannel
        })
    }

    /// The name is checked free first, which the write lock of the unit holds free until it
    /// ends. The channels from the place on move one position on in two steps, each beyond every
    /// position kept, so that no two share one meanwhile; the channel takes the position freed,
    /// or the one after every channel when fewer are kept.
    async fn restore_channel(
        &mut self,
        channel: &Channel,
        place: usize,
    ) -> Result<ChannelAddition, sqlx::Error> {
        let (taken,): (bool,) =
            sqlx::query_as("SELECT EXISTS (SELECT 1 FROM channel WHERE folded_name = ?)")
                .bind(channel.folded_name())
                .fetch_one(self.connection())
                .await?;
        if taken {
            return Ok(ChannelAddition::NameAlreadyUsed);
        }
        let place = i64::try_from(place).unwrap_or(i64::MAX);
        let at: Option<(i64,)> =
            sqlx::query_as("SELECT position FROM channel ORDER BY position LIMIT 1 OFFSET ?")
                .bind(place)
                .fetch_optional(self.connection())
                .await?;
        if let Some((at,)) = at {
            let (last,): (i64,) = sqlx::query_as("SELECT max(position) FROM channel")
                .fetch_one(self.connection())
                .await?;
            sqlx::query("UPDATE channel SET position = position + ? + 1 WHERE position >= ?")
                .bind(last)
                .bind(at)
                .execute(self.connection())
                .await?;
            sqlx::query("UPDATE channel SET position = position - ? WHERE position > ?")
                .bind(last)
                .bind(last)
                .execute(self.connection())
                .await?;
        }
        let mut query = sqlx::query(
            "INSERT INTO channel (id, position, name, folded_name, default_vat_rate_numerator, \
             default_vat_rate_denominator, flat_amount_per_piece_numerator, \
             flat_amount_per_piece_denominator, target_margin_rate_numerator, \
             target_margin_rate_denominator) \
             VALUES (?, coalesce(?, (SELECT coalesce(max(position), 0) + 1 FROM channel)), \
             ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(channel.id().to_string())
        .bind(at.map(|(at,)| at))
        .bind(channel.name().value())
        .bind(channel.folded_name());
        for column in settings_of(channel) {
            query = query.bind(column);
        }
        query.execute(self.connection()).await?;
        Ok(ChannelAddition::Added)
    }
}
