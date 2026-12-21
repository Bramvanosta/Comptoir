# 20 Local MCP server

The assistant reads and writes the data of the station through a local MCP server delivered with the application, a binary its client starts over stdio, as Ranch's `ranch-mcp`, calling the same operations as the interface, every write journaled with the assistant as its actor ([`../../decisions.md`](../../decisions.md), "A desktop application"; [`../../options.md`](../../options.md), "MCP connector", "Connector sign-in"). It replaces the connector over HTTP and its OAuth (epic 10, whose tools CPT-10.2 and CPT-10.3 are kept and rewritten for this server).

Milestone: M1, recipes and material cost.

## Notes

The order: CPT-20.1 (the server, its start, its stop, the assistant as the actor, and a first tool), then the tools of epic 10, CPT-10.2 (Purchasing) and CPT-10.3 (Recipes and the material cost), then CPT-20.2 (the binary in the signed application, how Claude Desktop starts it, and the trial with a real assistant at the acceptance of M1). Since 2026-12-21 (CPT-31) nobody configures a client by hand: Claude Desktop installs the server from Réglages, Assistant, "Installer dans Claude", as a Desktop Extension, and Claude Code from the plugin of the repository ([`../../decisions.md`](../../decisions.md), "The assistant installed from Settings").

Ranch is the reference: `src-tauri/src/bin/ranch_mcp.rs`, `src-tauri/src/shells/mcp/`, `docs/mcp-tools.md`, and its tests that drive the server (`tests/mcp_smoke.rs`, `tests/mcp_tool_schemas.rs`). What Comptoir does not take from Ranch: the approvals held in the application, the seals in the keychain, the activity log of the calls and the switch of the AI features. Until M3 an assistant creates and changes but deletes nothing (Q-209), so no write needs an approval; the requests to validate are M3's (epic 16), and their threat model, any process of the user being able to write the database, is read again then, as Ranch's ADR 0004 reads it.

The tools of M2 are CPT-14.5 and CPT-14.11, those of M3 CPT-16.3 and CPT-16.5: each is rewritten for this server before its milestone starts.
