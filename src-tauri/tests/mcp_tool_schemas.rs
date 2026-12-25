//! What the MCP server tells an assistant: its instructions, and what `tools/list` shows, every
//! tool's name, title, description, annotations and input schema, held to
//! `tests/snapshots/mcp_tools.json`. A client builds its calls from them, so
//! a change of one is a change of what the assistant can do, made on purpose: write the snapshot
//! again with `COMPTOIR_UPDATE_SNAPSHOTS=1 cargo test --no-default-features --test
//! mcp_tool_schemas` (from `src-tauri/`), read its difference, and commit it.

mod mcp_support;

use std::collections::BTreeSet;
use std::path::Path;

use comptoir_lib::shells::mcp::ComptoirMcp;
use comptoir_lib::shells::mcp::guide::Topic;
use mcp_support::{
    DELETION_TOOLS, FORECAST_DELETION_TOOLS, FORECAST_READING_TOOLS, FORECAST_WRITING_TOOLS,
    IN_ONE_CALL_TOOLS, M3_READING_TOOLS, M5_READING_TOOLS, PROFITABILITY_READING_TOOLS,
    PROFITABILITY_WRITING_TOOLS,
};

const SNAPSHOT: &str = "tests/snapshots/mcp_tools.json";

/// The variable that writes the snapshot again instead of comparing it.
const UPDATE: &str = "COMPTOIR_UPDATE_SNAPSHOTS";

/// The instructions and the tools as the server writes them, one JSON document ending with a line
/// feed.
fn listed() -> String {
    let served = serde_json::json!({
        "instructions": ComptoirMcp::instructions(),
        "tools": ComptoirMcp::tools(),
    });
    let mut listed = serde_json::to_string_pretty(&served).expect("the tools in JSON");
    listed.push('\n');
    listed
}

/// What differs between the committed snapshot and the tools listed, said with how to write the
/// snapshot again; nothing when they are the same.
fn difference(committed: Option<&str>, listed: &str) -> Option<String> {
    let how = format!(
        "if the change is wanted, write it again with `{UPDATE}=1 cargo test --no-default-features --test mcp_tool_schemas` in src-tauri/, then read its difference and commit it"
    );
    match committed {
        None => Some(format!("{SNAPSHOT} is missing: {how}")),
        Some(committed) if committed != listed => Some(format!(
            "the tools of the MCP server differ from {SNAPSHOT}: {how}"
        )),
        Some(_) => None,
    }
}

#[test]
fn ac5_the_tools_listed_are_those_of_the_committed_snapshot() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SNAPSHOT);
    let listed = listed();
    if std::env::var_os(UPDATE).is_some() {
        std::fs::write(&path, &listed).expect("the snapshot is written");
        return;
    }
    let committed = std::fs::read_to_string(&path).ok();

    if let Some(difference) = difference(committed.as_deref(), &listed) {
        panic!("{difference}");
    }
}

#[test]
fn ac5_a_snapshot_that_differs_or_is_missing_fails_saying_how_to_write_it_again() {
    let listed = listed();
    let changed = listed.replace("Read only.", "Read only, an example of a change.");

    for committed in [Some(changed.as_str()), None] {
        let said = difference(committed, &listed).expect("a difference");
        assert!(
            said.contains("COMPTOIR_UPDATE_SNAPSHOTS=1 cargo test --no-default-features --test mcp_tool_schemas"),
            "{said}"
        );
    }
    assert_eq!(difference(Some(&listed), &listed), None);
}

/// CPT-11.9 AC4: the tools that add and change a step take its appliance by a name or by the
/// identifier of an appliance of the venue, both in the snapshot.
#[test]
fn cpt_11_9_ac4_the_tools_of_a_step_take_its_appliance_as_an_identifier_or_a_name() {
    let listed: serde_json::Value = serde_json::from_str(&listed()).expect("the tools in JSON");
    let committed = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(SNAPSHOT))
        .expect("the snapshot");
    let committed: serde_json::Value = serde_json::from_str(&committed).expect("the snapshot");

    for tools in [&listed["tools"], &committed["tools"]] {
        for name in ["add_step", "change_step"] {
            let tool = tools
                .as_array()
                .expect("the tools")
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let properties = &tool["inputSchema"]["properties"];
            assert!(
                properties["appliance"]["type"]
                    .to_string()
                    .contains("string"),
                "{name}: {properties}"
            );
            assert_eq!(
                (
                    &properties["applianceId"]["type"],
                    &properties["applianceId"]["format"]
                ),
                (&serde_json::json!("string"), &serde_json::json!("uuid")),
                "{name}"
            );
        }
    }
}

/// CPT-14.5 AC1: each reading tool of M2 has a title and `readOnlyHint` true, in the tools listed
/// and in the committed snapshot.
#[test]
fn cpt_14_5_ac1_the_reading_tools_of_m2_have_a_title_and_are_read_only_in_the_snapshot() {
    let listed: serde_json::Value = serde_json::from_str(&listed()).expect("the tools in JSON");
    let committed = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(SNAPSHOT))
        .expect("the snapshot");
    let committed: serde_json::Value = serde_json::from_str(&committed).expect("the snapshot");

    for tools in [&listed["tools"], &committed["tools"]] {
        for name in PROFITABILITY_READING_TOOLS {
            let tool = tools
                .as_array()
                .expect("the tools")
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let title = tool["title"].as_str().unwrap_or_default();
            assert!(!title.is_empty(), "{name} has a title");
            let annotations = &tool["annotations"];
            assert_eq!(annotations["title"], title, "{name}");
            assert_eq!(annotations["readOnlyHint"], true, "{name}");
            assert_eq!(annotations["destructiveHint"], false, "{name}");
            assert_eq!(annotations["idempotentHint"], true, "{name}");
            assert_eq!(annotations["openWorldHint"], false, "{name}");
        }
    }
}

/// The tools listed and those of the committed snapshot.
fn listed_and_committed() -> [serde_json::Value; 2] {
    let listed: serde_json::Value = serde_json::from_str(&listed()).expect("the tools in JSON");
    let committed = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(SNAPSHOT))
        .expect("the snapshot");
    let committed: serde_json::Value = serde_json::from_str(&committed).expect("the snapshot");
    [listed["tools"].clone(), committed["tools"].clone()]
}

/// CPT-14.11 AC1: each writing tool of M2 has a title, `readOnlyHint` false, `destructiveHint`
/// true when it changes an existing object and false when it only creates, in the tools listed
/// and in the committed snapshot; and no tool deletes nor removes but those that ask it as a
/// request (CPT-16.3).
#[test]
fn cpt_14_11_ac1_the_writing_tools_of_m2_have_a_title_say_whether_they_change_an_object_and_none_deletes()
 {
    for tools in listed_and_committed() {
        let tools = tools.as_array().expect("the tools");
        for (name, changes_an_object) in PROFITABILITY_WRITING_TOOLS {
            let tool = tools
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let title = tool["title"].as_str().unwrap_or_default();
            assert!(!title.is_empty(), "{name} has a title");
            let annotations = &tool["annotations"];
            assert_eq!(annotations["title"], title, "{name}");
            assert_eq!(annotations["readOnlyHint"], false, "{name}");
            assert_eq!(annotations["destructiveHint"], changes_an_object, "{name}");
            assert_eq!(annotations["idempotentHint"], false, "{name}");
            assert_eq!(annotations["openWorldHint"], false, "{name}");
        }
        for tool in tools {
            let name = tool["name"].as_str().expect("a name");
            if DELETION_TOOLS.contains(&name) || FORECAST_DELETION_TOOLS.contains(&name) {
                continue;
            }
            let description = tool["description"].as_str().unwrap_or_default();
            assert!(
                ["delete", "remove", "stop_"]
                    .iter()
                    .all(|word| !name.contains(word)),
                "{name} deletes nothing"
            );
            assert!(
                !description.starts_with("Deletes") && !description.starts_with("Removes"),
                "{name}: {description}"
            );
        }
    }
}

/// CPT-14.15 AC1: the guide has a title, is read only, and takes `topic`, one of its topics, or
/// nothing, in the tools listed and in the committed snapshot.
#[test]
fn cpt_14_15_ac1_the_guide_is_read_only_and_takes_one_of_its_topics_or_nothing() {
    let listed: serde_json::Value = serde_json::from_str(&listed()).expect("the tools in JSON");
    let committed = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(SNAPSHOT))
        .expect("the snapshot");
    let committed: serde_json::Value = serde_json::from_str(&committed).expect("the snapshot");

    for tools in [&listed["tools"], &committed["tools"]] {
        let tool = tools
            .as_array()
            .expect("the tools")
            .iter()
            .find(|tool| tool["name"] == "guide")
            .expect("the tool guide");
        assert_eq!(tool["title"], "Guide of the tools");
        let annotations = &tool["annotations"];
        assert_eq!(annotations["title"], "Guide of the tools");
        assert_eq!(annotations["readOnlyHint"], true);
        assert_eq!(annotations["destructiveHint"], false);
        assert_eq!(annotations["idempotentHint"], true);
        assert_eq!(annotations["openWorldHint"], false);
        let schema = &tool["inputSchema"];
        assert_eq!(schema["required"], serde_json::Value::Null, "{schema}");
        let topics: Vec<String> = Topic::ALL.iter().map(|t| t.name().to_string()).collect();
        assert_eq!(
            topics,
            [
                "start",
                "conventions",
                "purchasing",
                "recipes",
                "profitability",
                "forecast"
            ]
        );
        let schema_text = schema.to_string();
        for topic in &topics {
            assert!(
                schema_text.contains(&format!("\"{topic}\"")),
                "{topic}: {schema}"
            );
        }
    }
}

/// The names written between backquotes in a text.
fn quoted_in(text: &str) -> BTreeSet<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// CPT-14.15 AC4: every tool the guide names is listed by the server, and every tool listed is
/// named in the guide. A name between backquotes is taken for a tool when it is the name of one
/// or begins with the verb of one (`read_`, `create_`, ...).
#[test]
fn cpt_14_15_ac4_the_guide_names_every_tool_listed_and_no_other() {
    let tools: BTreeSet<String> = ComptoirMcp::tools()
        .iter()
        .map(|tool| tool.name.to_string())
        .collect();
    let verbs: BTreeSet<String> = tools
        .iter()
        .filter_map(|name| name.split_once('_').map(|(verb, _)| format!("{verb}_")))
        .collect();
    let named: BTreeSet<String> = Topic::ALL
        .iter()
        .flat_map(|topic| quoted_in(&topic.text()))
        .collect();

    let unknown: Vec<&String> = named
        .iter()
        .filter(|name| {
            !tools.contains(*name) && verbs.iter().any(|verb| name.starts_with(verb.as_str()))
        })
        .collect();
    assert!(
        unknown.is_empty(),
        "the guide names tools the server does not list: {unknown:?}"
    );
    let unnamed: Vec<&String> = tools.iter().filter(|tool| !named.contains(*tool)).collect();
    assert!(
        unnamed.is_empty(),
        "the guide does not name these tools: {unnamed:?}"
    );
}

/// CPT-14.15 AC2: the text of `start` names every other topic.
#[test]
fn cpt_14_15_ac2_start_names_every_other_topic() {
    let named = quoted_in(&Topic::Start.text());
    for topic in Topic::ALL.iter().filter(|topic| **topic != Topic::Start) {
        assert!(named.contains(topic.name()), "{}", topic.name());
    }
}

/// CPT-14.15 AC5: the instructions say to call `guide` first.
#[test]
fn cpt_14_15_ac5_the_instructions_say_to_call_the_guide_first() {
    assert!(
        ComptoirMcp::instructions().contains("Call `guide` first"),
        "{}",
        ComptoirMcp::instructions()
    );
}

/// CPT-15.14 AC1: `move_offer` and `merge_articles` have a title, `readOnlyHint` false and
/// `destructiveHint` true, `preview_article_merge` `readOnlyHint` true, in the tools listed and in
/// the committed snapshot.
#[test]
fn cpt_15_14_ac1_the_move_and_the_merge_change_an_object_and_the_preview_is_read_only() {
    // (name, read only, destructive, idempotent)
    let expected = [
        ("move_offer", false, true, false),
        ("merge_articles", false, true, false),
        ("preview_article_merge", true, false, true),
    ];
    for tools in listed_and_committed() {
        let tools = tools.as_array().expect("the tools");
        for (name, read_only, destructive, idempotent) in expected {
            let tool = tools
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let title = tool["title"].as_str().unwrap_or_default();
            assert!(!title.is_empty(), "{name} has a title");
            let annotations = &tool["annotations"];
            assert_eq!(annotations["title"], title, "{name}");
            assert_eq!(annotations["readOnlyHint"], read_only, "{name}");
            assert_eq!(annotations["destructiveHint"], destructive, "{name}");
            assert_eq!(annotations["idempotentHint"], idempotent, "{name}");
            assert_eq!(annotations["openWorldHint"], false, "{name}");
        }
    }
}

/// CPT-6: `change_article_dose` changes an object, `preview_article_dose` is read only, both with
/// a title, in the tools listed and in the committed snapshot, and both named in the topic
/// `purchasing`.
#[test]
fn cpt_6_the_change_of_the_unit_of_an_article_changes_an_object_and_its_preview_is_read_only() {
    // (name, read only, destructive, idempotent)
    let expected = [
        ("change_article_dose", false, true, false),
        ("preview_article_dose", true, false, true),
    ];
    for tools in listed_and_committed() {
        let tools = tools.as_array().expect("the tools");
        for (name, read_only, destructive, idempotent) in expected {
            let tool = tools
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let title = tool["title"].as_str().unwrap_or_default();
            assert!(!title.is_empty(), "{name} has a title");
            let annotations = &tool["annotations"];
            assert_eq!(annotations["title"], title, "{name}");
            assert_eq!(annotations["readOnlyHint"], read_only, "{name}");
            assert_eq!(annotations["destructiveHint"], destructive, "{name}");
            assert_eq!(annotations["idempotentHint"], idempotent, "{name}");
        }
    }
    let named = quoted_in(&Topic::Purchasing.text());
    for tool in ["preview_article_dose", "change_article_dose"] {
        assert!(named.contains(tool), "{tool} in purchasing");
    }
}

/// CPT-15.14 AC5: the three tools of the move and the merge are named in the topic `purchasing`,
/// which says a merge waits for a person, and `start` says it among what the tools do not do yet.
#[test]
fn cpt_15_14_ac5_the_move_and_the_merge_are_named_in_purchasing_and_start_says_a_merge_waits() {
    let purchasing = Topic::Purchasing.text();
    let named = quoted_in(&purchasing);
    for tool in ["move_offer", "preview_article_merge", "merge_articles"] {
        assert!(named.contains(tool), "{tool} in purchasing");
    }
    assert!(purchasing.contains("waits for a person"), "{purchasing}");
    let start = Topic::Start.text();
    let not_yet = start
        .split("## What the tools do not do yet")
        .nth(1)
        .expect("what the tools do not do yet");
    assert!(not_yet.contains("`merge_articles`"), "{not_yet}");
    assert!(not_yet.contains("Activit\u{E9}"), "{not_yet}");
}

/// CPT-16.3 AC1: each tool of a deletion or a removal has a title, `readOnlyHint` false,
/// `destructiveHint` true and `idempotentHint` false, in the tools listed and in the committed
/// snapshot, and the guide names each of them, in the topic of its context, and says in
/// `conventions` that a deletion waits for the person on Activité.
#[test]
fn cpt_16_3_ac1_the_deletion_tools_are_destructive_not_idempotent_and_named_in_the_guide() {
    for tools in listed_and_committed() {
        let tools = tools.as_array().expect("the tools");
        for name in DELETION_TOOLS {
            let tool = tools
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let title = tool["title"].as_str().unwrap_or_default();
            assert!(!title.is_empty(), "{name} has a title");
            let annotations = &tool["annotations"];
            assert_eq!(annotations["title"], title, "{name}");
            assert_eq!(annotations["readOnlyHint"], false, "{name}");
            assert_eq!(annotations["destructiveHint"], true, "{name}");
            assert_eq!(annotations["idempotentHint"], false, "{name}");
            assert_eq!(annotations["openWorldHint"], false, "{name}");
        }
    }
    let named: BTreeSet<String> = [Topic::Purchasing, Topic::Recipes, Topic::Profitability]
        .iter()
        .flat_map(|topic| quoted_in(&topic.text()))
        .collect();
    for name in DELETION_TOOLS {
        assert!(named.contains(name), "{name} in the guide");
    }
    let conventions = Topic::Conventions.text();
    assert!(
        conventions.contains("waits for the person") && conventions.contains("Activit\u{E9}"),
        "{conventions}"
    );
}

/// CPT-16.12 AC1: `create_whole_recipe` and `add_supplier_prices` have a title, `readOnlyHint`
/// false, `destructiveHint` false and `idempotentHint` false, in the tools listed and in the
/// committed snapshot; the guide names each in the topic of its domain, and `start` says that a
/// recipe is best written whole.
#[test]
fn cpt_16_12_ac1_the_tools_in_one_call_only_create_and_are_named_in_the_guide() {
    for tools in listed_and_committed() {
        let tools = tools.as_array().expect("the tools");
        for name in IN_ONE_CALL_TOOLS {
            let tool = tools
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let title = tool["title"].as_str().unwrap_or_default();
            assert!(!title.is_empty(), "{name} has a title");
            let annotations = &tool["annotations"];
            assert_eq!(annotations["title"], title, "{name}");
            assert_eq!(annotations["readOnlyHint"], false, "{name}");
            assert_eq!(annotations["destructiveHint"], false, "{name}");
            assert_eq!(annotations["idempotentHint"], false, "{name}");
            assert_eq!(annotations["openWorldHint"], false, "{name}");
        }
    }
    assert!(quoted_in(&Topic::Recipes.text()).contains("create_whole_recipe"));
    assert!(quoted_in(&Topic::Purchasing.text()).contains("add_supplier_prices"));
    let start = Topic::Start.text();
    let said = start.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(said.contains("A recipe is best written whole"), "{start}");
    assert!(quoted_in(&start).contains("create_whole_recipe"), "{start}");
}

/// CPT-16.15 AC1: the other operations of the connector have a title, `readOnlyHint` false,
/// `destructiveHint` false for `duplicate_recipe` and true for the others, in the tools listed
/// and in the committed snapshot; the guide names each in the topic of its domain, and `start` no
/// longer says the tools do not duplicate, move a step or correct a dated value.
#[test]
fn cpt_16_15_ac1_the_other_operations_have_a_title_say_whether_they_change_an_object_and_are_named_in_the_guide()
 {
    // (name, destructive, topic)
    let expected = [
        ("duplicate_recipe", false, Topic::Recipes),
        ("move_step", true, Topic::Recipes),
        ("correct_target_hourly_rate", true, Topic::Profitability),
        ("correct_production_hours", true, Topic::Profitability),
        ("correct_kwh_price", true, Topic::Profitability),
        ("correct_fixed_charge_amount", true, Topic::Profitability),
        ("rename_fixed_charge", true, Topic::Profitability),
        ("rename_appliance", true, Topic::Profitability),
    ];
    for tools in listed_and_committed() {
        let tools = tools.as_array().expect("the tools");
        for (name, destructive, _) in &expected {
            let tool = tools
                .iter()
                .find(|tool| tool["name"] == *name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let title = tool["title"].as_str().unwrap_or_default();
            assert!(!title.is_empty(), "{name} has a title");
            let annotations = &tool["annotations"];
            assert_eq!(annotations["title"], title, "{name}");
            assert_eq!(annotations["readOnlyHint"], false, "{name}");
            assert_eq!(annotations["destructiveHint"], *destructive, "{name}");
            assert_eq!(annotations["idempotentHint"], false, "{name}");
            assert_eq!(annotations["openWorldHint"], false, "{name}");
        }
    }
    for (name, _, topic) in &expected {
        assert!(
            quoted_in(&topic.text()).contains(*name),
            "{name} in its topic"
        );
    }
    let start = Topic::Start.text();
    let not_yet = start
        .split("## What the tools do not do yet")
        .nth(1)
        .expect("what the tools do not do yet");
    let said = not_yet.split_whitespace().collect::<Vec<_>>().join(" ");
    for gone in ["duplicates a recipe", "moves a step", "is not corrected"] {
        assert!(!said.contains(gone), "{gone}: {not_yet}");
    }
}

/// CPT-16.5 AC1: each reading tool of M3 has a title, `readOnlyHint` true, `destructiveHint` false
/// and `idempotentHint` true, in the tools listed and in the committed snapshot; the guide names
/// each, those of the journal and the requests in `conventions`, those of the supplier report in
/// `purchasing`.
#[test]
fn cpt_16_5_ac1_the_reading_tools_of_m3_are_read_only_idempotent_and_named_in_the_guide() {
    for tools in listed_and_committed() {
        let tools = tools.as_array().expect("the tools");
        for (name, _) in M3_READING_TOOLS {
            let tool = tools
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let title = tool["title"].as_str().unwrap_or_default();
            assert!(!title.is_empty(), "{name} has a title");
            let annotations = &tool["annotations"];
            assert_eq!(annotations["title"], title, "{name}");
            assert_eq!(annotations["readOnlyHint"], true, "{name}");
            assert_eq!(annotations["destructiveHint"], false, "{name}");
            assert_eq!(annotations["idempotentHint"], true, "{name}");
            assert_eq!(annotations["openWorldHint"], false, "{name}");
        }
    }
    for (name, topic) in M3_READING_TOOLS {
        let topic = match topic {
            "conventions" => Topic::Conventions,
            _ => Topic::Purchasing,
        };
        assert!(
            quoted_in(&topic.text()).contains(name),
            "{name} in its topic"
        );
    }
}

/// CPT-29.10 AC1: `list_invoices`, `read_invoice` and `read_spending` each have a title,
/// `readOnlyHint` true, `destructiveHint` false, `idempotentHint` true and `openWorldHint` false,
/// in the tools listed and in the committed snapshot.
#[test]
fn cpt_29_10_ac1_the_tools_of_the_invoices_and_the_spending_are_read_only_in_the_snapshot() {
    for tools in listed_and_committed() {
        let tools = tools.as_array().expect("the tools");
        for name in M5_READING_TOOLS {
            let tool = tools
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let title = tool["title"].as_str().unwrap_or_default();
            assert!(!title.is_empty(), "{name} has a title");
            let annotations = &tool["annotations"];
            assert_eq!(annotations["title"], title, "{name}");
            assert_eq!(annotations["readOnlyHint"], true, "{name}");
            assert_eq!(annotations["destructiveHint"], false, "{name}");
            assert_eq!(annotations["idempotentHint"], true, "{name}");
            assert_eq!(annotations["openWorldHint"], false, "{name}");
        }
    }
}

/// CPT-29.10 AC3: the three tools of the invoices and the spending are named in the topic
/// `purchasing`, which says that a person reads and records an invoice in the application, and
/// `start` says it among what the tools do not do yet. That every tool named is listed and every
/// tool listed named is `cpt_14_15_ac4_the_guide_names_every_tool_listed_and_no_other`.
#[test]
fn cpt_29_10_ac3_the_tools_of_the_invoices_are_named_in_purchasing_and_start_says_a_person_records_an_invoice()
 {
    let purchasing = Topic::Purchasing.text();
    let named = quoted_in(&purchasing);
    for tool in M5_READING_TOOLS {
        assert!(named.contains(tool), "{tool} in purchasing");
    }
    let said = "An invoice is read and recorded by a person in the application";
    assert!(purchasing.contains(said), "{purchasing}");
    let start = Topic::Start.text();
    let not_yet = start
        .split("## What the tools do not do yet")
        .nth(1)
        .expect("what the tools do not do yet");
    assert!(not_yet.contains(said), "{not_yet}");
}

/// CPT-27.17 AC1: each reading tool of the forecast has a title, `readOnlyHint` true,
/// `destructiveHint` false, `idempotentHint` true and `openWorldHint` false, in the tools listed
/// and in the committed snapshot, and is named in the topic `forecast`. That every tool named is
/// listed and every tool listed named is `cpt_14_15_ac4_the_guide_names_every_tool_listed_and_no_other`.
#[test]
fn cpt_27_17_ac1_the_reading_tools_of_the_forecast_are_read_only_and_named_in_forecast() {
    for tools in listed_and_committed() {
        let tools = tools.as_array().expect("the tools");
        for name in FORECAST_READING_TOOLS {
            let tool = tools
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let title = tool["title"].as_str().unwrap_or_default();
            assert!(!title.is_empty(), "{name} has a title");
            let annotations = &tool["annotations"];
            assert_eq!(annotations["title"], title, "{name}");
            assert_eq!(annotations["readOnlyHint"], true, "{name}");
            assert_eq!(annotations["destructiveHint"], false, "{name}");
            assert_eq!(annotations["idempotentHint"], true, "{name}");
            assert_eq!(annotations["openWorldHint"], false, "{name}");
        }
    }
    let named = quoted_in(&Topic::Forecast.text());
    for name in FORECAST_READING_TOOLS {
        assert!(named.contains(name), "{name} in forecast");
    }
}

/// CPT-27.17 AC1: each reading tool of the forecast whose command takes a scenario takes
/// `scenario`, an identifier that may be left out, in the tools listed and in the committed
/// snapshot; `read_scenario` takes the scenario as `id`, and the sensitivity reads the base alone.
#[test]
fn cpt_27_17_ac1_each_reading_tool_of_the_forecast_takes_a_scenario_where_its_command_does() {
    for tools in listed_and_committed() {
        let tools = tools.as_array().expect("the tools");
        for name in FORECAST_READING_TOOLS {
            let tool = tools
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let schema = &tool["inputSchema"];
            let scenario = &schema["properties"]["scenario"];
            let takes_it = !["list_scenarios", "read_scenario", "read_sensitivity"].contains(&name);
            assert_eq!(scenario.is_object(), takes_it, "{name}: {schema}");
            if takes_it {
                assert_eq!(
                    (&scenario["type"], &scenario["format"]),
                    (&serde_json::json!("string"), &serde_json::json!("uuid")),
                    "{name}"
                );
                let required = schema["required"].as_array().cloned().unwrap_or_default();
                assert!(!required.contains(&serde_json::json!("scenario")), "{name}");
            }
        }
    }
}

/// CPT-27.17 AC5: the topic `forecast` names the reading tools of the forecast and says that
/// Comptoir computes every figure, which the assistant reads and adds up none itself; `start`
/// says the forecast among what the tools read and names the topic.
#[test]
fn cpt_27_17_ac5_the_topic_forecast_says_the_figures_are_comptoirs() {
    let forecast = Topic::Forecast.text();
    let named = quoted_in(&forecast);
    for name in FORECAST_READING_TOOLS {
        assert!(named.contains(name), "{name} in forecast");
    }
    let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let product = comptoir_lib::PRODUCT_NAME;
    let said = flat(&forecast);
    assert!(
        said.contains(&format!("## {product} computes every figure")),
        "{said}"
    );
    assert!(
        said.contains("never add up, subtract or spread a figure yourself"),
        "{said}"
    );
    let start = Topic::Start.text();
    assert!(quoted_in(&start).contains("forecast"), "{start}");
    assert!(
        flat(&start).contains("the forecast of the venue over three years"),
        "{start}"
    );
}

/// CPT-27.34 AC1: each writing tool of the forecast has a title, `readOnlyHint` false,
/// `destructiveHint` true when it changes an existing object and false when it only adds,
/// `idempotentHint` false and `openWorldHint` false, each deletion and removal `destructiveHint`
/// true, and `export_forecast` writes and changes no object, in the tools listed and in the
/// committed snapshot; the topic `forecast` names each, and says a write is applied at once and
/// undone from Activité.
#[test]
fn cpt_27_34_ac1_the_writing_tools_of_the_forecast_say_whether_they_change_an_object() {
    let deletions = FORECAST_DELETION_TOOLS.map(|name| (name, true));
    let export = [("export_forecast", false)];
    let every = FORECAST_WRITING_TOOLS
        .iter()
        .chain(deletions.iter())
        .chain(export.iter());
    for tools in listed_and_committed() {
        let tools = tools.as_array().expect("the tools");
        for (name, changes_an_object) in every.clone() {
            let tool = tools
                .iter()
                .find(|tool| tool["name"] == *name)
                .unwrap_or_else(|| panic!("the tool {name}"));
            let title = tool["title"].as_str().unwrap_or_default();
            assert!(!title.is_empty(), "{name} has a title");
            let annotations = &tool["annotations"];
            assert_eq!(annotations["title"], title, "{name}");
            assert_eq!(annotations["readOnlyHint"], false, "{name}");
            assert_eq!(annotations["destructiveHint"], *changes_an_object, "{name}");
            assert_eq!(annotations["idempotentHint"], false, "{name}");
            assert_eq!(annotations["openWorldHint"], false, "{name}");
        }
    }
    let forecast = Topic::Forecast.text();
    let named = quoted_in(&forecast);
    for (name, _) in every {
        assert!(named.contains(*name), "{name} in forecast");
    }
    let flat = forecast.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains("applied at once") && flat.contains("undoes it from Activit\u{E9}"),
        "{flat}"
    );
}

/// CPT-26.14 AC1: `read_recipe_label` has a title and `readOnlyHint` true, and the snapshot holds
/// it with the new fields of `read_article`, `change_article` and `change_recipe`; the topics
/// `purchasing` and `recipes` name them and say that the application draws a recipe's allergens
/// from its articles.
#[test]
fn cpt_26_14_ac1_read_recipe_label_is_read_only_and_the_snapshot_holds_the_facts_for_the_label() {
    for tools in listed_and_committed() {
        let tools = tools.as_array().expect("the tools");
        let tool = |name: &str| {
            tools
                .iter()
                .find(|tool| tool["name"] == name)
                .unwrap_or_else(|| panic!("the tool {name}"))
        };
        let label = tool("read_recipe_label");
        let title = label["title"].as_str().unwrap_or_default();
        assert!(!title.is_empty(), "read_recipe_label has a title");
        let annotations = &label["annotations"];
        assert_eq!(annotations["title"], title);
        assert_eq!(annotations["readOnlyHint"], true);
        assert_eq!(annotations["destructiveHint"], false);
        assert_eq!(annotations["idempotentHint"], true);
        assert_eq!(annotations["openWorldHint"], false);
        let read_article = tool("read_article")["description"]
            .as_str()
            .unwrap_or_default();
        for said in [
            "`facts`",
            "`cerealChoices`",
            "`nutChoices`",
            "`exact.values`",
        ] {
            assert!(read_article.contains(said), "read_article says {said}");
        }
        let change = &tool("change_article")["inputSchema"]["properties"];
        for field in [
            "allergens",
            "cereals",
            "nutKinds",
            "traces",
            "nutrition",
            "valuesSource",
            "labelName",
        ] {
            assert!(change.get(field).is_some(), "change_article takes {field}");
        }
        let recipe = &tool("change_recipe")["inputSchema"]["properties"];
        for field in ["pieceWeightAfterBaking", "withoutNutritionValues"] {
            assert!(recipe.get(field).is_some(), "change_recipe takes {field}");
        }
    }
    let product = comptoir_lib::PRODUCT_NAME;
    let recipes = Topic::Recipes.text();
    assert!(
        quoted_in(&recipes).contains("read_recipe_label"),
        "{recipes}"
    );
    let purchasing = Topic::Purchasing.text();
    for topic in [&recipes, &purchasing] {
        let said = topic.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            said.contains(&format!("{product} draws a recipe's allergens")),
            "{topic}"
        );
        assert!(said.contains("from its articles"), "{topic}");
    }
    assert!(
        quoted_in(&purchasing).contains("change_article"),
        "{purchasing}"
    );
}
