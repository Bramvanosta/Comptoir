/**
 * The paths of the fixture screens of the stage: screens that break a rule on purpose, which the
 * tests of the stage's own checks open. The stage alone shows them: the application has no route
 * for them and its build holds none of them.
 */
export const FixturePath = {
  /** A button without a name, which a person who does not see the page cannot tell from another. */
  PlantedViolation: "/fixture/planted-violation",
  /** An inline style written in the page, which its policy refuses. */
  PlantedInlineStyle: "/fixture/planted-inline-style",
  /**
   * A screen that calls the command `about` of the core when it shows, and shows what it
   * answered or the failure it met: for the tests of the answers of the stage.
   */
  CommandCalled: "/fixture/command-called",
  /**
   * A screen that calls the command `createSupplier` of the core, with a name and a note, when it
   * shows, and shows what it answered or the failure it met: for the tests of the answers of the
   * stage on a command with arguments.
   */
  CommandWithArguments: "/fixture/command-with-arguments",
  /**
   * A screen that calls the command `about` twice, then `listSuppliers`, in this order,
   * when it shows, without waiting for an answer between them, and shows what each answered or the
   * failure it met: for the tests of what the stage keeps of the calls of a page.
   */
  CommandsInTurn: "/fixture/commands-in-turn",
} as const;
export type FixturePath = (typeof FixturePath)[keyof typeof FixturePath];

/** The supplier the fixture `CommandWithArguments` creates: an example, its name before its note. */
export const FIXTURE_SUPPLIER = { name: "Fromagerie exemple", note: "Le lundi" } as const;

/**
 * The paths of the fixture screens of the areas: a screen of each area, in the frame of the
 * application, so that the navigation shows every entry on the stage before the real screens
 * exist. The stage alone has them.
 */
export const AreaFixturePath = {
  Recipes: "/fixture/recettes",
  Purchasing: "/fixture/achats",
  Activity: "/fixture/activite",
} as const;
/**
 * A fixture page of Purchasing reached from its list, the fixture screen of the area: its toolbar
 * has back and forward. The stage alone has it.
 */
export const PAGE_FIXTURE_PATH = "/fixture/achats/exemple";

/**
 * A fixture screen of Recipes in the frame that shows the full cost of an example recipe with the
 * labour the station prefers, and the button "Main d'oeuvre": what a screen that shows a cost does
 * with the labour switch (CPT-14.8). The stage alone has it.
 */
export const LABOUR_COST_FIXTURE_PATH = "/fixture/recettes/cout";

/** The example recipe whose full cost the fixture of the labour switch shows. */
export const FIXTURE_RECIPE_ID = "00000000-0000-4000-8000-0000000007a1";

/** A fixture screen that is bare: shown without the frame. The stage alone has it. */
export const BARE_FIXTURE_PATH = "/fixture/sans-cadre";

export type AreaFixturePath = (typeof AreaFixturePath)[keyof typeof AreaFixturePath];
