//! The channels of Profitability on SQLite (CPT-13.7 AC1 to AC3): the contract suite of the
//! channels (`comptoir_profitability::testing::contract::channels`), each case on a database of
//! its own, then what holds on SQLite alone: two units on two connections that create channels
//! whose names fold alike; how a channel is kept; the rows the table refuses; a row the domain
//! refuses, whose read fails. Examples of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the holding")]
mod holding;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{Actor, ChangeAction, Entries, Outcome, WriteUnit};
use comptoir_kernel::{Amount, Ratio};
use comptoir_profitability::{
    CHANNEL_NAME_ALREADY_USED_MESSAGE, ChangeChannelRequest, Channel, ChannelChange,
    ChannelOutcome, ChannelPorts, ChannelReading, ChannelRepository, ChannelWithIdsPorts,
    CreateChannelRequest, change_channel, create_channel,
};
use comptoir_sqlite::testing::{HoldingTheLock, one_after_the_other};
use comptoir_sqlite::{SqliteReadUnit, SqliteStores};
use holding::journaled;
use support::{
    ProfitabilityOnSqlite as Sqlite, insert_past_the_checks, profitability_on_sqlite as sqlite,
    refused_with,
};

mod contract {
    use super::support::ProfitabilityOnSqlite;

    comptoir_profitability::channels_contract!(ProfitabilityOnSqlite, #[tokio::test] async);
}

const MARKET: &str = "00000000-0000-4000-8000-000000000c81";
const SAME_NAME: &str = "00000000-0000-4000-8000-000000000c82";
const ORDER: &str = "00000000-0000-4000-8000-000000000c83";

fn uuid(text: &str) -> uuid::Uuid {
    uuid::Uuid::parse_str(text).expect("an identifier")
}

/// Creates a channel of the name under the identifier `id`, through its use case.
async fn create_through<U: WriteUnit<Stores = SqliteStores, Error = sqlx::Error>>(
    writes: &U,
    id: &str,
    name: &str,
) -> Result<Channel, (ChannelOutcome, String)> {
    let ids = TheseIds::new([uuid(id)]);
    let ports = ChannelWithIdsPorts { writes, ids: &ids };
    let request = CreateChannelRequest {
        name: name.to_string(),
        actor: Actor::Person,
    };
    let created = create_channel(ports, request).await;
    let created = created.unwrap_or_else(|e| panic!("the unit: {e}"));
    created.map_err(|refusal| (refusal.outcome, refusal.message))
}

/// AC3: two units on two connections create "Marché" and "MARCHE": the first is written, the
/// second waits for the lock, reads the channel the first kept, and is refused on the name as a
/// value, its unit ending without an error; no constraint fails in front of it, and the journal
/// holds the first alone.
#[tokio::test]
async fn ac3_two_channels_whose_names_fold_alike_created_from_two_connections_keep_the_first_and_refuse_the_second_as_a_value()
 {
    let harness = sqlite().await;

    let (first, second) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| create_through(holding, MARKET, "Marché").await,
        async || create_through(&*harness.unit, SAME_NAME, "MARCHE").await,
    )
    .await;

    let market = first.expect("the first channel");
    assert_eq!(market.name().value(), "Marché");
    assert_eq!(
        second,
        Err((
            ChannelOutcome::NameAlreadyUsed,
            CHANNEL_NAME_ALREADY_USED_MESSAGE.to_string()
        ))
    );
    assert_eq!(
        harness.unit.list_channels().await.expect("the channels"),
        [market]
    );
    assert_eq!(journaled(&harness, MARKET).await.len(), 1);
    assert_eq!(journaled(&harness, SAME_NAME).await, []);
}

/// The same when the second renames another channel to a name that folds as the first's: it
/// waits, reads it, and is refused on the name, the other channel kept as it was.
#[tokio::test]
async fn ac3_a_channel_renamed_from_another_connection_to_a_name_created_meanwhile_is_refused_as_a_value()
 {
    let harness = sqlite().await;
    create_through(&*harness.unit, ORDER, "Commande")
        .await
        .expect("the channel");
    let renamed = async || {
        let request = ChangeChannelRequest {
            id: uuid(ORDER).into(),
            change: ChannelChange {
                name: Some("marche".to_string()),
                ..ChannelChange::default()
            },
            actor: Actor::Person,
        };
        let ports = ChannelPorts {
            writes: &*harness.unit,
        };
        let changed = change_channel(ports, request).await;
        let changed = changed.unwrap_or_else(|e| panic!("the unit: {e}"));
        changed.map_err(|refusal| refusal.outcome)
    };

    let (first, second) = one_after_the_other(
        &harness.unit,
        async |holding: &HoldingTheLock<'_>| create_through(holding, MARKET, "Marché").await,
        renamed,
    )
    .await;

    assert!(first.is_ok(), "{first:?}");
    assert_eq!(second, Err(ChannelOutcome::NameAlreadyUsed));
    let names: Vec<String> = harness
        .unit
        .list_channels()
        .await
        .expect("the channels")
        .iter()
        .map(|channel| channel.name().value().to_string())
        .collect();
    assert_eq!(names, ["Commande", "Marché"]);
    assert_eq!(journaled(&harness, ORDER).await[0].0, ChangeAction::Created);
    assert_eq!(journaled(&harness, ORDER).await.len(), 1);
}

/// A channel is kept each value in its column: its position after every channel kept, the name as
/// written and folded, and each setting as the two whole numbers of an exact ratio, null together
/// when it is not typed; the read outside any unit gives the channels in the order of their
/// positions, as the write unit's does.
#[tokio::test]
async fn keeps_the_position_the_folded_name_and_each_setting_in_its_columns() {
    let harness = sqlite().await;
    create_through(&*harness.unit, ORDER, "Commande")
        .await
        .expect("the order");
    create_through(&*harness.unit, MARKET, "Marché")
        .await
        .expect("the market");
    let request = ChangeChannelRequest {
        id: uuid(MARKET).into(),
        change: ChannelChange {
            default_vat_rate: Some(Some(Ratio::of(11, 2))),
            flat_amount_per_piece: Some(Some(Amount::of_cents(15))),
            ..ChannelChange::default()
        },
        actor: Actor::Person,
    };
    let ports = ChannelPorts {
        writes: &*harness.unit,
    };
    change_channel(ports, request)
        .await
        .expect("the unit")
        .expect("the change");

    type Row = (
        i64,
        String,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    );
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT position, name, folded_name, default_vat_rate_numerator, \
         default_vat_rate_denominator, flat_amount_per_piece_numerator, \
         flat_amount_per_piece_denominator, target_margin_rate_numerator, \
         target_margin_rate_denominator FROM channel ORDER BY id DESC",
    )
    .fetch_all(harness.database.pool())
    .await
    .expect("the channels");

    let text = |text: &str| Some(text.to_string());
    assert_eq!(
        rows,
        [
            (
                1,
                "Commande".to_string(),
                "commande".to_string(),
                None,
                None,
                None,
                None,
                None,
                None
            ),
            (
                2,
                "Marché".to_string(),
                "marche".to_string(),
                text("11"),
                text("2"),
                text("3"),
                text("20"),
                None,
                None
            ),
        ]
    );
    let reading = SqliteReadUnit::new(harness.database.pool().clone());
    assert_eq!(
        reading.list_channels().await.expect("the read"),
        harness.unit.list_channels().await.expect("the channels")
    );
}

/// A channel written past the application: what it is, its identifier, its name and folded name,
/// its position, its three settings, and the constraint that refuses it.
type Refused<'a> = (
    &'a str,
    &'a str,
    [&'a str; 2],
    i64,
    [Option<&'a str>; 6],
    &'a str,
);

const NAMES: [&str; 2] = ["Marché", "marche"];
const NONE: [Option<&str>; 6] = [None; 6];

async fn insert_channel(
    harness: &Sqlite,
    id: &str,
    names: [&str; 2],
    position: i64,
    settings: [Option<&str>; 6],
) -> Result<(), sqlx::Error> {
    let mut query = sqlx::query(
        "INSERT INTO channel (id, name, folded_name, position, default_vat_rate_numerator, \
         default_vat_rate_denominator, flat_amount_per_piece_numerator, \
         flat_amount_per_piece_denominator, target_margin_rate_numerator, \
         target_margin_rate_denominator) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(names[0])
    .bind(names[1])
    .bind(position);
    for setting in settings {
        query = query.bind(setting);
    }
    query.execute(harness.database.pool()).await.map(|_| ())
}

/// AC2: what the domain refuses, written past the application, the table refuses too, naming its
/// constraint: a rate of 100 % or below zero, a flat amount below zero, a setting of one column, a
/// denominator of zero, digits past forty, an empty name, a position of zero, an identifier in
/// upper case; and a name folded like another's, and a position another channel has.
#[tokio::test]
async fn ac2_the_table_refuses_what_the_domain_refuses_a_name_taken_and_a_position_taken() {
    let harness = sqlite().await;
    let forty_one = "1".repeat(41);
    let vat = |numerator, denominator| [Some(numerator), Some(denominator), None, None, None, None];
    let flat =
        |numerator, denominator| [None, None, Some(numerator), Some(denominator), None, None];
    let target =
        |numerator, denominator| [None, None, None, None, Some(numerator), Some(denominator)];
    let rows: [Refused; 14] = [
        (
            "a VAT rate of 100 %",
            MARKET,
            NAMES,
            1,
            vat("100", "1"),
            "channel_default_vat_rate_in_bounds",
        ),
        (
            "a VAT rate of 200/2 %",
            MARKET,
            NAMES,
            1,
            vat("200", "2"),
            "channel_default_vat_rate_in_bounds",
        ),
        (
            "a VAT rate below zero",
            MARKET,
            NAMES,
            1,
            vat("-1", "10"),
            "channel_default_vat_rate_in_bounds",
        ),
        (
            "a VAT rate of forty-one digits",
            MARKET,
            NAMES,
            1,
            vat(&forty_one, "1"),
            "channel_default_vat_rate_in_bounds",
        ),
        (
            "a VAT rate without its denominator",
            MARKET,
            NAMES,
            1,
            [Some("11"), None, None, None, None, None],
            "channel_default_vat_rate_whole",
        ),
        (
            "a VAT rate over zero",
            MARKET,
            NAMES,
            1,
            vat("1", "0"),
            "channel_default_vat_rate_denominator_above_zero",
        ),
        (
            "a flat amount below zero",
            MARKET,
            NAMES,
            1,
            flat("-15", "100"),
            "channel_flat_amount_per_piece_not_below_zero",
        ),
        (
            "a flat amount without its numerator",
            MARKET,
            NAMES,
            1,
            [None, None, None, Some("100"), None, None],
            "channel_flat_amount_per_piece_whole",
        ),
        (
            "a flat amount over a denominator of forty-one digits",
            MARKET,
            NAMES,
            1,
            flat("3", &forty_one),
            "channel_flat_amount_per_piece_denominator_above_zero",
        ),
        (
            "a target of 100 %",
            MARKET,
            NAMES,
            1,
            target("1000", "10"),
            "channel_target_margin_rate_in_bounds",
        ),
        (
            "a target below zero",
            MARKET,
            NAMES,
            1,
            target("-35", "1"),
            "channel_target_margin_rate_in_bounds",
        ),
        (
            "an empty name",
            MARKET,
            ["", ""],
            1,
            NONE,
            "channel_name_not_empty",
        ),
        (
            "a position of zero",
            MARKET,
            NAMES,
            0,
            NONE,
            "channel_position_above_zero",
        ),
        (
            "an identifier in upper case",
            "00000000-0000-4000-8000-000000000C81",
            NAMES,
            1,
            NONE,
            "channel_id_a_uuid",
        ),
    ];
    for (what, id, names, position, settings, constraint) in rows {
        let inserted = insert_channel(&harness, id, names, position, settings).await;
        assert_eq!(
            refused_with(inserted, what),
            format!("CHECK constraint failed: {constraint}"),
            "{what}"
        );
    }
    let kept = [
        Some("9999"),
        Some("100"),
        Some("0"),
        Some("1"),
        Some("0"),
        Some("1"),
    ];
    insert_channel(&harness, MARKET, NAMES, 1, kept)
        .await
        .expect("a rate of 99,99 %, a flat amount and a target of zero");

    let name_taken = insert_channel(&harness, SAME_NAME, ["MARCHE", "marche"], 2, NONE).await;
    let position_taken = insert_channel(&harness, ORDER, ["Commande", "commande"], 1, NONE).await;
    assert_eq!(
        refused_with(name_taken, "a name taken"),
        "UNIQUE constraint failed: channel.folded_name"
    );
    assert_eq!(
        refused_with(position_taken, "a position taken"),
        "UNIQUE constraint failed: channel.position"
    );
}

/// AC2: a channel whose name is longer than one line allows, which the table takes and the domain
/// refuses, makes every read of the channels fail naming it, never its values; a rate of 100 %
/// kept past the checks the same.
#[tokio::test]
async fn ac2_a_row_the_domain_refuses_makes_its_read_fail() {
    let harness = sqlite().await;
    let long = "Marché ".repeat(20);
    let long = long.trim();
    insert_channel(&harness, MARKET, [long, "marche long"], 1, NONE)
        .await
        .expect("a row the table takes");
    let for_a_change = harness
        .unit
        .run(
            &Actor::Person,
            async |stores: &mut SqliteStores, _: &mut Entries| {
                let read = stores.find_channel_for_change(uuid(MARKET).into()).await;
                Ok(Outcome::Undo(read.map(|_| ())))
            },
        )
        .await
        .unwrap_or_else(|e| panic!("the unit: {e}"));
    let reading = SqliteReadUnit::new(harness.database.pool().clone());
    let reads = [
        ("the list", harness.unit.list_channels().await.map(|_| ())),
        (
            "the list outside",
            reading.list_channels().await.map(|_| ()),
        ),
        ("the read for a change", for_a_change),
    ];
    for (read, result) in reads {
        let message = result.expect_err(read).to_string();
        assert!(
            message.contains(&format!(
                "the channel {MARKET} is kept in a row the domain refuses"
            )),
            "{read}: {message}"
        );
        assert!(
            !message.contains("Marché"),
            "{read} repeats its name: {message}"
        );
    }

    insert_past_the_checks(
        &harness,
        "INSERT INTO channel (id, name, folded_name, position, default_vat_rate_numerator, \
         default_vat_rate_denominator) VALUES (?, 'Commande', 'commande', 2, '100', '1')",
        &[ORDER],
    )
    .await;
    sqlx::query("DELETE FROM channel WHERE id = ?")
        .bind(MARKET)
        .execute(harness.database.pool())
        .await
        .expect("the long name gone");
    let message = harness
        .unit
        .list_channels()
        .await
        .expect_err("a corrupted row")
        .to_string();
    assert!(
        message.contains(&format!(
            "the channel {ORDER} is kept in a row the domain refuses"
        )),
        "{message}"
    );
}
