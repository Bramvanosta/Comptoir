# 09 Change journal

Every write is journaled: who (either account or the assistant), what, when, the value before and after (Q-204). The journal is recorded from the first slice so that nothing written by the assistant is untraced, and read on a page of its own from M1 (Q-801); undoing a write and validating a request come in M3 (epic 16).

Milestone: M1, recipes and material cost.

## Notes

The tickets are written in full, one file each.

The recording of the journal was ported in D0 (CPT-19.6). Its reading is ported on 2026-12-02 ([`../../decisions.md`](../../decisions.md), "A desktop application"): CPT-09.4 (the use cases, the actors without an account and their keys), CPT-09.5 (SQLite and the commands), CPT-09.6 (the Activité screen on the commands, its actors said as Bram decided on 2026-12-03, [`../../decisions.md`](../../decisions.md), "The actors of the Activité page"). The day and the time of a change come from the port of the station's time (CPT-06.13). The journal's TypeScript goes with the Node server (CPT-05.9), since the TypeScript of every context records through it until it is removed.
