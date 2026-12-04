# 29 Invoice reading

A supplier invoice, a PDF or a photo, read by the AI into its lines. The core matches each line to an article and an offer, and nothing is written before the person confirms. The prices are recorded as dated prices of their offers at the invoice's date, and the offer retained never moves. The invoices recorded give the real spending per supplier ([`../../decisions.md`](../../decisions.md), Q-109, Q-316, Q-602; [`../../product/catalog.md`](../../product/catalog.md), "Suppliers and purchases").

Milestone: M5, invoice reading.

## Notes

The screens are mocked up on the Prune A canvas, page "Jalons suivants", milestone M5, built from [`../../design/prune-a/build/screens-m5.mjs`](../../design/prune-a/build/screens-m5.mjs). Bram validates them before the tickets are written (Q-603). Invoices are a third entry of Achats, "Factures", after Articles and Fournisseurs.

The reading stands on what epic 24 brings for the recipe from a photo: the port of the AI in the core and its adapter for Anthropic's API, the key in the Keychain, the source of an entry of the journal, and what leaves the Mac said before it leaves. An invoice sends the file and the names of the articles and suppliers, never a cost or a margin.

The tickets, only titled until the mockups are validated:

- **CPT-29.1 Invoices in the core.** An invoice holds its supplier, its number, its date, its amount and its lines. Each line is linked to an offer, linked to an article to create, or left (a delivery charge). The file stays on the Mac beside the database. Stored, journaled, read and written through the commands. Depends on epic 6.
- **CPT-29.2 Reading an invoice.** A PDF or a photo read behind the AI port into a supplier, a number, a date, an amount and lines (the label as printed, a quantity, a unit price). A file waits while the Mac is offline and is read when the network comes back. Depends on CPT-24.3.
- **CPT-29.3 The lines matched by the core.** The supplier is found by name. A line is matched to an offer by the labels already confirmed for that supplier, then by the article's name. The price is converted to the pack of the offer. A line with no match asks to be linked or to create its article with its first offer. The total of the lines is checked against the invoice's amount. Depends on CPT-29.1 and CPT-29.2.
- **CPT-29.4 The prices recorded.** On confirmation, in one write unit: each price as a dated price of its offer from the invoice's date, the articles to create with their first offer, and the label of each line kept for the next invoice. The offer retained never moves. The whole invoice undoes at once. Depends on CPT-29.3.
- **CPT-29.5 The real spending per supplier.** Computed from the invoices recorded: by month, over 3 and 12 months, the share of each supplier and what is bought most (Q-316). Depends on CPT-29.1.
- **CPT-29.6 The screens of the invoices and their reading.** The list of the invoices with their state, "Lire une facture…", the drop on the window, the open panel. Mockups `M5-factures`, `M5-deposer`, `M5-ouvrir`.
- **CPT-29.7 The screen of an invoice read.** The invoice and its lines, the file beside them with what left the Mac, a line to link or create, and a price rise with the recipes it changes. Mockups `M5-lecture`, `M5-ligne-inconnue`, `M5-hausse`.
- **CPT-29.8 The prices recorded on the articles.** The undo banner, the price with its invoice as source in the inspector of the article. Mockup `M5-prix-enregistres`.
- **CPT-29.9 The screen of the spending per supplier.** Fournisseurs by month, 3 and 12 months. Mockup `M5-depenses`.
- **CPT-29.10 The invoices for the assistant and in the export of the data.** The tools of the local MCP server read the invoices and the spending. The export and the import of the data carry the invoices and their files.

The order: the core (CPT-29.1 to CPT-29.5), the screens (CPT-29.6 to CPT-29.9), the assistant and the export last (CPT-29.10).

To settle before the tickets are written:

- **Prices excluding or including VAT.** A venue without VAT cannot recover the VAT it pays, so its cost is the price including VAT; a venue with VAT counts it excluding VAT. The mockups read every invoice excluding VAT.
- **A photo from the iPhone.** The mockups offer "Prendre une photo avec l'iPhone" and "Numériser avec l'iPhone" in the menu. IA1 chose AirDrop then a drop on the window, and left the capture inside the application out.
- **The files of the invoices.** Where they are kept, and whether the export of the data carries them (they can weigh a few megabytes each).

Left out of M5: the invoices sent by e-mail and read from the mailbox, the delivery notes, the payment of the invoices, and the accounting export.
