# 07 Recipes

One notion of recipe with components and a yield, nesting without a depth limit, with its steps and their times, typed on one page and read as a technical sheet (Q-302 to Q-306, Q-404, Q-408, Q-409, and Bram's call of 2026-11-30 that brings the steps into M1).

Milestone: M1, recipes and material cost.

## Notes

The tickets are written in full, one file each.

The port to the Rust core, written on 2026-12-02 ([`../../decisions.md`](../../decisions.md), "A desktop application"): the merged tickets are its specification, their tests kept case for case. In order: the domain (CPT-07.14 a recipe, its yield, its components and their loss; CPT-07.15 nesting, steps and categories), the use cases (CPT-07.16 recipes, components and losses; CPT-07.17 nested recipes and where things are used; CPT-07.18 steps; CPT-07.28 categories; CPT-07.29 duplication and deletion), SQLite (CPT-07.19 recipes, components and losses; CPT-07.30 nesting and expanded reads; CPT-07.31 the composition of Recipes and Purchasing in the app crate; CPT-07.20 steps and categories), the operations and commands (CPT-07.21 recipes and components; CPT-07.22 steps and categories; CPT-07.23 the proposals of a component, once the costs are read), the screens (CPT-07.24 the list of recipes; CPT-07.25 the recipe page; CPT-07.26 the adder of components), then the TypeScript removed (CPT-07.27), after that of the material cost.

The tickets of M1 not merged when the application became a desktop application are rewritten for it where they stand, their criteria kept: CPT-07.9 (the steps on the recipe page) and CPT-07.12 (the menu and the undo) on the commands; CPT-07.7 (the technical sheet) on the commands and the application's print, the name of the venue at the foot of the printed page waiting for the venue (CPT-12.5, M2).
