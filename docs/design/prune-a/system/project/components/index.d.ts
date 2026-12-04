import type * as React from "react";

type Children = { children?: React.ReactNode };
/** A hue of the palette: hue-<name>, hue-<name>-soft and hue-<name>-ink in tokens.json. */
export type Hue = "amber" | "gold" | "copper" | "rose" | "lavender" | "green" | "blue" | "slate" | "grey" | "signal" | "red";
export type Tone = "good" | "warn" | "bad";
/** A Lucide icon name, one of Prune.iconNames. */
export type IconName = string;

export type Motion = "hop" | "sway" | "tilt" | "shake" | "pop" | "own";
export interface IconProps { name: IconName; size?: number; strokeWidth?: number; label?: string; motion?: Motion }
export interface IconTileProps { icon: IconName; hue?: Hue; label: string; size?: number }
export interface BadgeProps { hue: Hue; icon: IconName; size?: number; label?: string }
export interface TagProps extends Children { icon?: IconName; tone?: "neutral" | "warn" | "outline" }
export interface RateProps extends Children { tone?: Tone }
export interface MarginBarProps { value: number; target?: number; max?: number; tone?: Tone | "signal"; label?: string }
export interface CostStackProps { parts: { share: number; colour: "seg-1" | "seg-2" | "seg-3" | "seg-4" }[] }
export interface FigureProps { value: string; unit?: string; size?: "large" | "medium" }
export interface KbdProps extends Children {}

export interface ButtonProps extends Children { variant?: "default" | "primary" | "danger" | "plain"; size?: "regular" | "small"; icon?: IconName; pressed?: boolean; disabled?: boolean; onClick?: () => void }
export interface IconButtonProps { icon: IconName; label: string; variant?: "plain" | "default"; size?: "regular" | "small"; dim?: boolean; onClick?: () => void }
export interface SegmentedProps { items: (string | { label: string; icon?: IconName })[]; selected?: number; size?: "regular" | "small"; label?: string }
export interface SearchFieldProps { placeholder: string; value?: string; shortcut?: string; width?: number }
export interface PopUpButtonProps { value: string; label?: string; icon?: IconName; width?: number | string; fill?: boolean }
export interface TextFieldProps { value?: string; placeholder?: string; align?: "start" | "end"; numeric?: boolean; focused?: boolean; width?: number | string; label?: string }
export interface FieldProps extends Children { label?: string; hint?: string; span?: number }
export interface FieldGridProps extends Children { columns?: string; align?: "start" | "end" | "center" }
export interface StepperProps { value: string }
export interface ChipProps extends Children { selected?: boolean; hue?: Hue; icon?: IconName; count?: number }

export interface NavItem { id: string; label: string; count?: number; hue?: Hue }
export interface NavArea { id: string; label: string; icon: IconName; pill?: number; items?: NavItem[] }
export interface WindowProps extends Children { theme?: "light" | "dark"; width?: number; height?: number }
export interface SidebarProps { nav: NavArea[]; current: string; currentItem?: string; app?: string; venue: string; status?: string; statusDetail?: string }
export interface ToolbarProps extends Children { title: string; subtitle?: string; history?: boolean; forward?: boolean; hue?: Hue; icon?: IconName }
export interface ContentProps extends Children { padding?: string }
export interface InspectorProps extends Children { label?: string }
export interface InspectorSectionProps extends Children { title?: string; meta?: string }
export interface InspectorHeaderProps { hue: Hue; icon: IconName; title: string; subtitle?: string; tags?: string[]; badgeSize?: number }
export interface ActionsProps extends Children { align?: "start" | "end" }

export interface SectionHeaderProps extends Children { title: string; meta?: string; hue?: Hue; icon?: IconName }
export interface ListProps extends Children { accent?: boolean }
export interface ListRowProps extends Children { title: string; number?: number; figure?: boolean; subtitle?: string; subtitleTone?: "warn" | "good"; hue?: Hue; icon?: IconName; badgeSize?: number; value?: string; valueTone?: "warn"; selected?: boolean; flagged?: boolean; top?: boolean; sunken?: boolean }
export interface RequestRowProps extends Children { hue: Hue; icon: IconName; actor: string; verb: string; object: string; detail: string }
export interface ChangeProps { before: string; after: string; tone?: Tone }
export interface TextProps extends Children { tone?: "muted"; size?: "regular" | "small" }
export interface ListAddRowProps extends Children { icon?: IconName; shortcut?: string }
export interface EventRowProps extends Children { hue: Hue; icon: IconName; actor: string; verb: string; object: string; detail: string; time: string; selected?: boolean }
export interface RecipeCardProps { hue: Hue; icon?: IconName; name: string; batch: string; cost: string; unit: string; rate?: string; tone?: Tone; margin?: number; target?: number; foot?: string; footTone?: "warn" }
export interface CardGridProps extends Children { columns?: number }
export interface ChannelCardProps { hue: Hue; icon: IconName; name: string; target: string; price?: string; lines?: [string, string][]; total?: string; margin?: string; rate?: string; rateValue?: number; targetValue?: number; tone?: Tone; note?: string; empty?: string; action?: string }
export interface LineProps extends Children { label: string; detail?: string; detailTone?: "good"; value?: string; valueTone?: Tone; swatch?: string; total?: boolean; tight?: boolean; before?: string }
export interface CalloutProps extends Children { tone?: "warn" | "info"; title?: string; icon?: IconName; compact?: boolean }
export type TableCellData = string | { name: { hue: Hue; icon: IconName; title: string; subtitle?: string } } | { offer: string; detail?: string } | { price: string; unit: string; since?: string } | { rate: string; tone?: Tone } | { figure: string; tone?: Tone } | { text: string; tone?: Tone | "muted"; extra?: string };
export interface TableProps { columns: (string | { label: string; align?: "start" | "end"; width?: string })[]; rows: { selected?: boolean; flagged?: boolean; cells: TableCellData[] }[]; add?: string; addIcon?: IconName }
export interface StepRowProps extends Children { number: number; text: string; tags?: { icon?: IconName; label: string; tone?: "neutral" | "warn" }[]; selected?: boolean; reading?: boolean }
export interface PriceChartProps { points: { day: number; value: number; text: string; date: string }[]; min: number; max: number; days?: number; width?: number; height?: number; label: string }
export interface EmptyStateProps extends Children { marks: { hue: Hue; icon: IconName }[]; title: string; text: string }
export interface ContextMenuProps { items: ({ label: string; shortcut?: string; highlighted?: boolean } | "-")[]; x: number; y: number }
export interface CommandPaletteProps { query: string; groups: { title: string; items: { hue?: Hue; icon: IconName; label: string; detail?: string; shortcut?: string; highlighted?: boolean }[] }[]; hints?: string[] }
export interface SheetProps extends Children { title: string; text?: string; hue?: Hue; icon?: IconName; x: number; width?: number }
export interface SheetPartProps extends Children { label?: string; divided?: boolean }
export interface UndoBannerProps extends Children { icon?: IconName; action?: string; shortcut?: string }

type C<P> = (props: P) => React.ReactElement;
export declare const Icon: C<IconProps>; export declare const Badge: C<BadgeProps>; export declare const Tag: C<TagProps>;
export declare const Rate: C<RateProps>; export declare const MarginBar: C<MarginBarProps>; export declare const CostStack: C<CostStackProps>;
export declare const Figure: C<FigureProps>; export declare const Kbd: C<KbdProps>;
export declare const Button: C<ButtonProps>; export declare const IconButton: C<IconButtonProps>; export declare const Segmented: C<SegmentedProps>;
export declare const ToolbarSeparator: C<{}>; export declare const SearchField: C<SearchFieldProps>; export declare const PopUpButton: C<PopUpButtonProps>;
export declare const TextField: C<TextFieldProps>; export declare const Field: C<FieldProps>; export declare const FieldGrid: C<FieldGridProps>;
export declare const Stepper: C<StepperProps>; export declare const Chip: C<ChipProps>;
export declare const Window: C<WindowProps>; export declare const Sidebar: C<SidebarProps>; export declare const Main: C<Children>;
export declare const Toolbar: C<ToolbarProps>; export declare const Split: C<Children>; export declare const Content: C<ContentProps>;
export declare const Inspector: C<InspectorProps>; export declare const InspectorSection: C<InspectorSectionProps>; export declare const InspectorHeader: C<InspectorHeaderProps>;
export declare const Actions: C<ActionsProps>; export declare const Section: C<Children>; export declare const SectionHeader: C<SectionHeaderProps>;
export declare const List: C<ListProps>; export declare const ListRow: C<ListRowProps>; export declare const ListAddRow: C<ListAddRowProps>;
export declare const EventRow: C<EventRowProps>; export declare const ListFormRow: C<Children>; export declare const RequestRow: C<RequestRowProps>;
export declare const Change: C<ChangeProps>; export declare const Panel: C<Children>; export declare const Text: C<TextProps>; export declare const RecipeCard: C<RecipeCardProps>; export declare const CardGrid: C<CardGridProps>;
export declare const ChannelGrid: C<Children>; export declare const ChannelCard: C<ChannelCardProps>; export declare const Lines: C<Children>;
export declare const Line: C<LineProps>; export declare const Callout: C<CalloutProps>; export declare const Table: C<TableProps>;
export declare const StepRow: C<StepRowProps>; export declare const IconTile: C<IconTileProps>; export declare const IconGrid: C<{ columns?: number } & Children>;
export declare const PriceChart: C<PriceChartProps>; export declare const EmptyState: C<EmptyStateProps>; export declare const ContextMenu: C<ContextMenuProps>;
export declare const CommandPalette: C<CommandPaletteProps>; export declare const Sheet: C<SheetProps>; export declare const SheetPart: C<SheetPartProps>;
export declare const UndoBanner: C<UndoBannerProps>;

declare global { interface Window { Prune: typeof import("./index") & { iconNames: string[] } } }
