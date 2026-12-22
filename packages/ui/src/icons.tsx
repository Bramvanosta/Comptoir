import { Icon as Drawn, type IconName, isIconName } from "@comptoir/icons";
import type { ComponentType, ReactElement } from "react";

// The icons of the components and of the screens, drawn by `Icon` of @comptoir/icons at a stroke
// of 1.75 in the colour of their text. An icon is hidden from assistive technology unless it is
// given a name: what holds it says what it means. A screen takes its icons from the entry of the
// package, which exports them from here. An icon kept as a text, a category's or a recipe's, is
// drawn by `iconOfKey`.

/** What a screen may give an icon: its class, and whether assistive technology skips it. */
export type IconAttributes = {
  readonly className?: string;
  readonly "aria-hidden"?: boolean;
};

/** An icon, as a screen gives one to a component: `WheatIcon`. */
export type Icon = ComponentType<IconAttributes>;

/** The icon of a key of @comptoir/icons, as a component. */
export function iconOf(name: IconName): Icon {
  // biome-ignore lint/correctness/noComponentHookFactories: called once per icon when a module loads, never during a render
  function NamedIcon({ className }: IconAttributes): ReactElement {
    return <Drawn name={name} {...(className === undefined ? {} : { className })} />;
  }
  NamedIcon.displayName = `Icon(${name})`;
  return NamedIcon;
}

const OF_A_KEY = new Map<string, Icon>();

/**
 * The icon of a key kept as a text, a key of the catalogue the API answers: the same component for
 * the same key, so that a list redrawn keeps its icons. A key the package does not draw, which a
 * newer version could have written, is drawn as `otherwise`.
 */
export function iconOfKey(key: string, otherwise: Icon): Icon {
  if (!isIconName(key)) {
    return otherwise;
  }
  const known = OF_A_KEY.get(key);
  if (known !== undefined) {
    return known;
  }
  const icon = iconOf(key);
  OF_A_KEY.set(key, icon);
  return icon;
}

/** What a value became: the old one, this arrow, the new one. */
export const ArrowRightIcon = iconOf("arrow-right");
/** The entry Recettes of the navigation. */
export const BookOpenIcon = iconOf("book-open");
/** The assistant, as the actor of a change. */
export const BotIcon = iconOf("bot");
export const CakeSliceIcon = iconOf("cake-slice");
/** A channel: the event. */
export const CalendarIcon = iconOf("calendar");
/** A photo to take or to read: a recipe from the photo of its sheet. */
export const CameraIcon = iconOf("camera");
export const CandyIcon = iconOf("candy");
export const CheckIcon = iconOf("check");
/** A recipe, the chef's hat of the catalogue: the icon of a recipe in no category. */
export const ChefHatIcon = iconOf("chef-hat");
export const ChevronDownIcon = iconOf("chevron-down");
/** Back, in the history of the toolbar. */
export const ChevronLeftIcon = iconOf("chevron-left");
/** Forward, in the history of the toolbar. */
export const ChevronRightIcon = iconOf("chevron-right");
/** What says a control opens a list to choose from: a pop-up button. */
export const ChevronsUpDownIcon = iconOf("chevrons-up-down");
/** What searches. */
export const SearchIcon = iconOf("search");
export const CitrusIcon = iconOf("citrus");
/** What is ready: a need of the forecast given. */
export const CircleCheckIcon = iconOf("circle-check");
/** The entry Prévisionnel of the navigation. */
export const CoinsIcon = iconOf("coins");
/** A channel: the tea room. */
export const CoffeeIcon = iconOf("coffee");
export const CookieIcon = iconOf("cookie");
/** An appliance: the induction hob. */
export const CookingPotIcon = iconOf("cooking-pot");
/** What makes a copy. */
export const CopyIcon = iconOf("copy");
export const CroissantIcon = iconOf("croissant");
/** The data of the station: the pane Données of the window Réglages. */
export const DatabaseIcon = iconOf("database");
/** Data brought in from a file: "Importer des données". */
export const DownloadIcon = iconOf("download");
export const EggIcon = iconOf("egg");
/** What opens the other actions of what a screen shows: the menu "…". */
export const EllipsisIcon = iconOf("ellipsis");
/** The time of an appliance, in a step of a recipe. */
export const FlameIcon = iconOf("flame");
/** The working time, in a step of a recipe. */
export const HandIcon = iconOf("hand");
/** A fixed charge of the venue. */
export const HouseIcon = iconOf("house");
/** The handle a line of an ordered list is moved by. */
export const GripVerticalIcon = iconOf("grip-vertical");
/** The entry Activité of the navigation. */
export const HistoryIcon = iconOf("history");
export const LayersIcon = iconOf("layers");
/** An article resold as it is. */
export const LeafIcon = iconOf("leaf");
export const MilkIcon = iconOf("milk");
/** What lowers a quantity by a step. */
export const MinusIcon = iconOf("minus");
/** The entry Réglages of the navigation. */
export const SlidersHorizontalIcon = iconOf("sliders-horizontal");
/** The settings of the station: the pane Général of the window Réglages. */
export const SettingsIcon = iconOf("settings");
/** The resting time, in a step of a recipe. */
export const SnowflakeIcon = iconOf("snowflake");
/** What chooses an image from the files of the Mac. */
export const ImageIcon = iconOf("image");
/** What the reading of a photo proposed in the place of what the sheet writes. */
export const SparklesIcon = iconOf("sparkles");
/** What turns in a busy button. */
export const SpinnerIcon = iconOf("loader-circle");
/** An offer chosen on a line of a recipe, which the line keeps in the place of the preferred one. */
export const LockIcon = iconOf("lock");
/** A price grown old: older than the days the station sets. */
export const ClockIcon = iconOf("clock");
/** A page of the web, which a link opens in the browser. */
export const GlobeIcon = iconOf("globe");
/** What renames. */
export const PencilIcon = iconOf("pencil");
/** Packaging. */
export const PackageIcon = iconOf("package");
/** What adds or creates. */
export const PlusIcon = iconOf("plus");
/** What prints a page: the technical sheet of a recipe. */
export const PrinterIcon = iconOf("printer");
/** An invoice of a supplier: Factures, and what reads one. */
export const ReceiptIcon = iconOf("receipt");
/** An update of the application: the pane Mises à jour and the card of an update ready. */
export const RefreshIcon = iconOf("refresh-cw");
/** The batch of a recipe, what it yields. */
export const ScaleIcon = iconOf("scale");
/** The entry Achats of the navigation. */
export const ShoppingBasketIcon = iconOf("shopping-basket");
/** A channel: the order. */
export const ShoppingBagIcon = iconOf("shopping-bag");
/** A channel: the market. */
export const StoreIcon = iconOf("store");
/** The system, named after the command or the task that acted. */
export const TerminalIcon = iconOf("terminal");
/** What removes a line. */
export const Trash2Icon = iconOf("trash-2");
/** The energy: the price of the kWh. */
export const ZapIcon = iconOf("zap");
/** What is incomplete: a cost that misses a price or a conversion. */
export const TriangleAlertIcon = iconOf("triangle-alert");
/** The entry Rentabilité of the navigation. */
export const TrendingUpIcon = iconOf("trending-up");
/** A supplier. */
export const TruckIcon = iconOf("truck");
/** The entry Compte of the navigation. */
export const UserIcon = iconOf("user");
/** An ingredient. */
export const WheatIcon = iconOf("wheat");
export const XIcon = iconOf("x");
