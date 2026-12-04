# Vision

Framed in lot 1 on 2026-11-30. The decisions are in [`decisions.md`](decisions.md), Q-101 to Q-111.

## The problem

A pastry chef who works alone cannot tell what a recipe really costs. The margin tools for small venues count the ingredients only: labour, energy, rent and the other charges stay outside (see [`product/landscape.md`](product/landscape.md)). A margin computed on ingredients alone says nothing about which recipe pays for the time it takes.

## For whom

A small tea room and pâtisserie, whose pastry chef works mostly alone and sells through several channels: the tea room, orders, markets. The people are in [`product/users.md`](product/users.md).

## The promise

The full cost of each recipe, and the margin it leaves on each channel where it is sold.

- Labour comes from the working time of the steps, at a target hourly rate. The time is optional, and the cost shows with or without labour.
- Rent and the other fixed charges come as an hourly cost of the workshop, carried by each recipe for the time it takes.
- Energy is computed per step for the main appliances; the rest is in the fixed charges.
- Each channel has its price, its margin and its own costs, packaging first.
- An AI assistant reads and changes the data through an MCP connector from the first milestone. Bram: "le côté MCP est crucial".

## What the product is not

- Not a till: sales are taken in a till chosen apart (SumUp, probably), whose export the tool imports (milestone V).
- No accounts kept: no entries, no declarations, no quotes or invoices (the accountant's tool writes them), no connection to the bank. Milestone V keeps the record that prepares them (the sales of every book, the payments, the spending, the bank statement and the cash tied to them) and exports each month to the accountant.
- Not a way to order from the table: ordering at the counter is favoured.
- Not an automatic price for made-to-order cakes: their prices are set by hand, in a separate list.
- Not a stock kept in real time.
- Not staff planning or payroll.

## The first usable version

A macOS application, offline, on the station of the venue (decided on 2026-12-02; several stations and a mobile application later, through a synchronisation). They write recipes with their preparations and steps, type the prices of the ingredients by hand, describe the fixed charges, the main appliances and the target hourly rate, and read for each recipe its full cost, its price and its margin per channel. The assistant does the same through the connector.

It is delivered in three slices, the milestones M1 to M3 of [`tickets/milestones.md`](tickets/milestones.md), each usable on its own.

## After it

The forecast ("prévisionnel"), built on those costs (M4), then the reading of supplier invoices (M5). The forecast is exported to Excel. Later, milestone V: the sales of every book, the spending, the bank and the cash, a simple customer file, and the month exported to the accountant (decided on 2026-12-04). The other ideas are sorted in [`product/catalog.md`](product/catalog.md).
