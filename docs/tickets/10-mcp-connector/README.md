# 10 MCP connector

The assistant reads and writes through the same use cases as the interface (Q-110, Q-206, Q-208, Q-505). The connector grows with each slice (Q-601): the tools of M2 are CPT-14.5 and CPT-14.11, those of M3 CPT-16.3 and CPT-16.5.

Milestone: M1, recipes and material cost.

## Notes

Since 2026-12-02 the assistant reaches the application through a local MCP server delivered with it, started by its client on the station over stdio, without sign-in ([`../../decisions.md`](../../decisions.md), "A desktop application"). The server is epic 20. In this epic, the tools stay: CPT-10.2 (Purchasing) and CPT-10.3 (Recipes and the material cost) are rewritten for that server. The connector over HTTP and its OAuth are canceled: CPT-10.1 (the clients and the metadata of the authorisation server), CPT-10.4 (the authorisation screen), CPT-10.5 (the endpoint) and CPT-10.6 (codes, tokens and grants). Their files are kept, as the format wants, and what [`../../product/analyses/2026-11-30-mcp-connector.md`](../../product/analyses/2026-11-30-mcp-connector.md) says of OAuth and of Streamable HTTP no longer applies; what it says of the tools does.

Deletions and bulk changes by the assistant wait for M3, where they are validated in the application (Q-209, epic 16). Until then the connector creates and changes only.
