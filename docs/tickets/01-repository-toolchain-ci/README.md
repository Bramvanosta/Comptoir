# 01 Repository, toolchain and CI

The workspace every later ticket lands in, the check that keeps the architecture, and the CI that is the only gate before a merge, since autonomy is `autonomous` (Q-211, Q-506, Q-507).

Milestone: M0, foundations.

## Notes

The skeleton of 2026-11-30 already gives a root package and a silent `pnpm check` (format, lint, types, unit tests). CPT-01.3 waits for the GitHub repository Bram creates (Q-604).

Follow-up found on CPT-04.1 (2026-11-30), to write as a ticket before M1 ends: the architecture check judges no import of `@comptoir/database`, which is neither a context nor a shared package, so production code could import `@comptoir/database/testing` unseen. Declaring it shared would let a domain layer import the pool. The check needs a third kind of package, a tool package: entered through its declared entries, its `./testing` entries for test code only, and never imported by a domain layer.

Second follow-up, found on CPT-06.1 (2026-12-01), for the same ticket: the architecture check does not refuse a shared package importing a context through its public entry (the type check stops it today, since the kernel declares no such dependency). A shared package imports no context.
