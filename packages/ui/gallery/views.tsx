import type { ReactElement } from "react";
import type { Interaction, ViewName } from "./view.ts";
import { BADGE_VIEWS } from "./views/badge.tsx";
import { BANNER_VIEWS } from "./views/banner.tsx";
import { BUTTON_VIEWS } from "./views/button.tsx";
import { COMMAND_PALETTE_VIEWS } from "./views/command-palette.tsx";
import { DIALOG_VIEWS } from "./views/confirmation-dialog.tsx";
import { CONTENT_VIEWS } from "./views/content.tsx";
import { FIELD_VIEWS } from "./views/field.tsx";
import { FILTER_CHIPS_VIEWS } from "./views/filter-chips.tsx";
import { FIXTURE_VIEWS } from "./views/fixtures.tsx";
import { FRAME_VIEWS } from "./views/frame.tsx";
import { ICON_VIEWS } from "./views/icon.tsx";
import { INLINE_FIELD_VIEWS } from "./views/inline-field.tsx";
import { INPUT_VIEWS, STEPPER_FIXTURE } from "./views/inputs.tsx";
import { LAYER_VIEWS } from "./views/layer.tsx";
import { MARK_VIEWS } from "./views/marks.tsx";
import { MENU_VIEWS } from "./views/menu.tsx";
import { PAGER_VIEWS } from "./views/pager.tsx";
import { PANEL_VIEWS } from "./views/panel.tsx";
import { POPOVER_VIEWS } from "./views/popover.tsx";
import { PROPOSAL_FIELD_VIEWS } from "./views/proposal-field.tsx";
import { SELECT_VIEWS } from "./views/select.tsx";
import { SHEET_VIEWS } from "./views/sheet.tsx";
import { TABS_VIEWS } from "./views/tabs.tsx";
import { TAG_VIEWS } from "./views/tag.tsx";
import { TOGGLE_CHIPS_VIEWS } from "./views/toggle-chips.tsx";
import { CHANGE_VIEWS } from "./views/change.tsx";
import { CHECKBOX_VIEWS } from "./views/checkbox.tsx";
import { SEGMENTED_VIEWS, TWO_WAY_SWITCH_VIEWS } from "./views/two-way-switch.tsx";

/** A view of the gallery: what it shows, alone on the page, under its name. */
export type View = ViewName & {
  /** A fixture serves one test, which opens it by its name: it has no screenshot. */
  readonly isFixture: boolean;
  /** What brings the view to its state once it is open. */
  readonly interaction: Interaction;
  /**
   * Said by a view that shows no button, no input and no option, which its test holds it to.
   */
  readonly holdsNoControl?: true;
  readonly render: () => ReactElement;
};

/**
 * Every view of the gallery, in the order of its index. The texts are examples, in French, on a
 * fictional case.
 *
 * What a view may not draw, since its screenshot is compared exactly: a text in a box that
 * scrolls what it holds over a background of its own. The browser draws such a box apart from the
 * page, and the pixels beside a letter then depend on whether its font arrived before the first
 * drawing: two pixels differed from one run to the next. A view that needs a scrolling area
 * leaves its background and its border to a parent that does not scroll (`.scrolling-area-frame`
 * in gallery.css). Before a view draws anything else apart from the page (a transform,
 * `will-change`, an opacity under one, a fixed or sticky box, a list longer than its height),
 * compare it with its fonts held back until after the first drawing.
 */
export const VIEWS: readonly View[] = [
  ...BUTTON_VIEWS,
  ...FIELD_VIEWS,
  ...INLINE_FIELD_VIEWS,
  ...SELECT_VIEWS,
  ...PROPOSAL_FIELD_VIEWS,
  ...PANEL_VIEWS,
  ...TAG_VIEWS,
  ...CHANGE_VIEWS,
  ...CHECKBOX_VIEWS,
  ...BADGE_VIEWS,
  ...ICON_VIEWS,
  ...MARK_VIEWS,
  ...INPUT_VIEWS,
  STEPPER_FIXTURE,
  ...CONTENT_VIEWS,
  ...FILTER_CHIPS_VIEWS,
  ...TOGGLE_CHIPS_VIEWS,
  ...TABS_VIEWS,
  ...TWO_WAY_SWITCH_VIEWS,
  ...SEGMENTED_VIEWS,
  ...MENU_VIEWS,
  ...POPOVER_VIEWS,
  ...DIALOG_VIEWS,
  ...SHEET_VIEWS,
  ...COMMAND_PALETTE_VIEWS,
  ...BANNER_VIEWS,
  ...PAGER_VIEWS,
  ...FRAME_VIEWS,
  ...FIXTURE_VIEWS,
  ...LAYER_VIEWS,
];
