# Gaps of epic 29 from its mockups

The places where what is built differs from the mockups of M5 (`docs/design/prune-a/build/screens-m5.mjs`, validated by Bram on 2026-12-04), each decided by Bram, with the ticket that builds it.

- **G-29.6-1. The count beside "Factures".** The mockup `M5-factures` counts every invoice beside "Factures" in the sidebar ("11"); the application counts the invoices to read or to review, none showing when there is none. Decided by Bram on 2026-12-18 ([`../../decisions.md`](../../decisions.md), "The choices of the tickets of M5", 12). CPT-29.13, CPT-29.6.

## Gaps from the tickets

- **G-29.1-1. A reading that never reached the provider. Closed on 2026-12-18 by the correction of CPT-29.1 AC2 and CPT-29.2 AC4 ([`../../decisions.md`](../../decisions.md), "Invoices in the core"): a reading failed `provider_unreachable` or `key_missing` adds no reading and leaves the cost.** As it was raised: CPT-29.1 AC2 keeps a reading failed `provider_unreachable` as a reading by AI with a cost, added to the invoice's. The glossary ("Reading by AI") and the client of the API say that a message that never reached Anthropic is no reading and costs nothing, so CPT-29.2's adapter will give none for that failure. The use case keeps whatever reading the port gives, none included; the test of AC2 gives the failed reading a cost as the criterion writes it. On the application, an invoice that waited for the network costs what its answered reading cost. Claude's call, 2026-12-18 ([`../../decisions.md`](../../decisions.md), "Invoices in the core"). CPT-29.1, CPT-29.2.
