# Comptoir under Paddock

The project's instructions (CLAUDE.md, docs/engineering.md "Working on this repository") stay as they are; where they ask for one of these, Paddock does it:

- Paddock makes the task's worktree and its branch: do not create one.
- Paddock commits each step: write no commit yourself.
- Paddock rebases, pushes, opens the pull request, titled `CPT-NN.M: what changes`, and merges it by squash once CI passes.
- Paddock runs the whole of each check (`pnpm check` and its parts, `pnpm check:migrations origin/main`) and CI runs `pnpm check:test`, `pnpm check:rust`, `pnpm check:e2e`, `pnpm check:component` and `pnpm check:desktop` on each pull request: do not rerun them as the lead of phases 5 and 8.

Never run a whole suite yourself. While you work, run only what you touched:

- One Vitest file: `pnpm exec vitest run <path of the test file>`.
- One Rust crate, from `src-tauri/`: `cargo test -p <crate> --no-default-features`, then `cargo clippy -p <crate> --all-targets --locked --no-default-features -- -D warnings`.
