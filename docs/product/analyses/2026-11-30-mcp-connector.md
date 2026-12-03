# What a remote MCP connector must do, checked against the official documentation

Date: 2026-11-30. Question: what must Comptoir's server implement so that an assistant, Claude first, reads and writes through a remote MCP connector after an OAuth authorisation (Q-110, Q-208)? Asked before CPT-10.1 was written, as the working agreements require for a fact about a dependency.

## Sources

Fetched on 2026-11-30 by an agent, official pages only.

- MCP specification, revisions 2025-11-25 and 2026-07-28: https://modelcontextprotocol.io/specification (transports, authorization, client registration, versioning, tools, changelog).
- Claude connectors: https://claude.com/docs/connectors/building, https://claude.com/docs/connectors/building/authentication, https://claude.com/docs/connectors/custom/remote-mcp, https://claude.com/docs/connectors/building/review-criteria.
- Help center: https://support.claude.com/en/articles/11175166-get-started-with-custom-connectors-using-remote-mcp
- Claude Code: https://code.claude.com/docs/en/mcp
- Anthropic IP addresses: https://platform.claude.com/docs/en/api/ip-addresses

## Findings

- **Protocol revision.** The latest revision, 2026-07-28, breaks with the previous one: no `initialize` handshake, no sessions, no GET endpoint. Claude's documentation describes Claude as a client of the revisions up to 2025-11-25, and the specification says a client of the older era fails against a server of the new era only. A server may serve both eras on one endpoint. Comptoir speaks 2025-11-25 first.
- **Transport.** Streamable HTTP on a single endpoint. The older HTTP with SSE transport is deprecated.
- **Reachability.** Claude's hosted clients (claude.ai, Desktop, mobile) connect from Anthropic's cloud, not from the user's device: the server must be reachable over the public Internet, on HTTPS, port 443. Two official pages give the outbound ranges, `160.79.104.0/21` on one, that range and `153.61.208.0/20` on the other. Claude Code connects with a loopback redirect, which implies the user's machine; no page says so in those words.
- **Authorisation.** The MCP server is an OAuth resource server. It must publish Protected Resource Metadata (RFC 9728) and answer 401 to start sign-in; Claude relies on the `WWW-Authenticate` header with `resource_metadata`, requires the `resource` of that document to equal the address the user typed, and uses the first authorisation server listed. The authorisation server must implement OAuth 2.1, publish its metadata (RFC 8414), advertise PKCE with S256, match redirect addresses exactly, and rotate refresh tokens for public clients. The MCP server must check that a token was issued for itself. Tokens travel in the Authorization header only.
- **Same origin.** The authorisation server may be hosted with the MCP server. Comptoir is its own.
- **Client registration.** Client ID Metadata Documents are the recommended way and Claude's preferred one; Claude chooses it only when the metadata advertises `client_id_metadata_document_supported` and `none` among the token endpoint authentication methods, and otherwise falls back to Dynamic Client Registration, which the latest revision deprecates and which registers a new client at every fresh connection.
- **Redirect addresses.** Hosted Claude: `https://claude.ai/api/mcp/auth_callback`. Claude Code: a loopback address on any port.
- **Tokens.** Claude refreshes on a 401 and up to five minutes before expiry; the token endpoint must accept form-encoded bodies and answer `invalid_grant` for a dead refresh token; discovery and token calls time out after 10 seconds.
- **Tools.** Each tool carries a title and either `readOnlyHint` or `destructiveHint`; reading and writing are separate tools. Claude can use the hints to decide when to ask for a confirmation, depending on the user's settings. The specification calls the hints untrusted: the server must not rely on a client's confirmation for safety. A tool result is limited to about 150 000 characters and a call to 240 seconds on claude.ai.
- **Plans.** Custom connectors exist on every plan; a free plan has one.

## Not found

Which protocol revision Claude sends, and whether it supports the 2026-07-28 era: to test with a real connector. Other assistants were not checked.

## What it changes

- [`../../tickets/10-mcp-connector/`](../../tickets/10-mcp-connector/): the tickets are written on these facts. The server speaks 2025-11-25, is its own authorisation server, registers clients through Client ID Metadata Documents, and never trusts a client's confirmation.
- [`../../questions.md`](../../questions.md): the connector works with claude.ai only once the application is reachable from the public Internet over HTTPS. Bram answered the same day: the application will be reached through a tunnel.
- Q-209 stands: deletions and bulk changes are validated in the application, not by the assistant's own prompt.
