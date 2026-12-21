# The Comptoir plugin for Claude Code

For developers: Claude Code reaches the data of this Mac through Comptoir's local MCP server
(`docs/mcp-tools.md`). The plugin holds no copy of the server: `bin/comptoir-mcp` starts the one
inside the application installed in `/Applications`, so the assistant always speaks to the server
of the version installed. Claude Desktop installs the same server from Comptoir itself, Réglages,
Assistant, "Installer dans Claude".

## Install

From a clone of the repository:

```sh
claude plugin marketplace add .
claude plugin install comptoir@comptoir
```

Or from GitHub, in one step on Claude Code 2.1.275 or later:

```
/plugin install comptoir --marketplace Bramvanosta/Comptoir
```

A development build: set `COMPTOIR_MCP` to the absolute path of its `comptoir-mcp`
(`src-tauri/target/debug/comptoir-mcp`, an example) in the environment Claude Code starts from.
The server then opens the data folder of a development build (`docs/mcp-tools.md`, "What it
opens").

## No skill

The plugin has no skill: the server gives the assistant its instructions at the start and a tool,
`guide`, which says what Comptoir holds, its conventions and the tools of each domain
(`src-tauri/src/shells/mcp/guide/`). What a skill would say would be a second copy of the guide.

## Remove

```sh
claude plugin uninstall comptoir@comptoir
```
