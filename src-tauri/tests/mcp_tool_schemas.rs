//! What the MCP server tells an assistant: its instructions, and what `tools/list` shows, every
//! tool's name, title, description, annotations and input schema, held to
//! `tests/snapshots/mcp_tools.json`. A client builds its calls from them, so
//! a change of one is a change of what the assistant can do, made on purpose: write the snapshot
//! again with `COMPTOIR_UPDATE_SNAPSHOTS=1 cargo test --no-default-features --test
//! mcp_tool_schemas` (from `src-tauri/`), read its difference, and commit it.

use std::path::Path;

use comptoir_lib::shells::mcp::ComptoirMcp;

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

/// The reading tools of M2, by name (CPT-14.5).
const PROFITABILITY_READING_TOOLS: [&str; 6] = [
    "list_channels",
    "read_appliances",
    "read_fixed_charges",
    "read_full_cost",
    "read_products_of_channel",
    "read_venue",
];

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
