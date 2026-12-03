/**
 * The functions that write a colour from its numbers. `color-mix()` and `light-dark()` are not
 * among them: they take colours, each judged as it is written.
 */
export const COLOUR_FUNCTIONS: ReadonlySet<string> = new Set(
  "rgb rgba hsl hsla hwb lab lch oklab oklch color device-cmyk".split(" "),
);

/**
 * The colours CSS knows by a name. `transparent` and `currentcolor` are not in it: they write no
 * colour of their own. Nor are the colours of the system (`canvas`, `field`, `mark`), whose names
 * a stylesheet also gives to its own things, such as an area of a grid.
 */
export const COLOUR_NAMES: ReadonlySet<string> = new Set(
  `aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue blueviolet
  brown burlywood cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue
  darkcyan darkgoldenrod darkgray darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange
  darkorchid darkred darksalmon darkseagreen darkslateblue darkslategray darkslategrey darkturquoise
  darkviolet deeppink deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite forestgreen
  fuchsia gainsboro ghostwhite gold goldenrod gray green greenyellow grey honeydew hotpink indianred
  indigo ivory khaki lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan
  lightgoldenrodyellow lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen
  lightskyblue lightslategray lightslategrey lightsteelblue lightyellow lime limegreen linen magenta
  maroon mediumaquamarine mediumblue mediumorchid mediumpurple mediumseagreen mediumslateblue
  mediumspringgreen mediumturquoise mediumvioletred midnightblue mintcream mistyrose moccasin
  navajowhite navy oldlace olive olivedrab orange orangered orchid palegoldenrod palegreen
  paleturquoise palevioletred papayawhip peachpuff peru pink plum powderblue purple rebeccapurple
  red rosybrown royalblue saddlebrown salmon sandybrown seagreen seashell sienna silver skyblue
  slateblue slategray slategrey snow springgreen steelblue tan teal thistle tomato turquoise violet
  wheat white whitesmoke yellow yellowgreen`.split(/\s+/),
);

/**
 * The properties that take a colour, where a name such as `tan` is one. The list is of those and
 * not of the properties that take a name of the author's (an area of a grid, an animation, a
 * counter, a container, a view transition): these grow with CSS, and one missing there would
 * refuse a valid stylesheet, where one missing here only lets a colour through by its name, a
 * colour written with its numbers being refused in every property. A gradient takes colours in
 * whatever property holds it, and a custom property is read by a use the check does not know:
 * neither needs to be listed.
 */
export const COLOUR_PROPERTIES: ReadonlySet<string> = new Set(
  `color background background-color
  border border-color border-top border-right border-bottom border-left
  border-top-color border-right-color border-bottom-color border-left-color
  border-block border-block-start border-block-end border-inline border-inline-start
  border-inline-end border-block-color border-block-start-color border-block-end-color
  border-inline-color border-inline-start-color border-inline-end-color
  outline outline-color box-shadow text-shadow filter backdrop-filter
  text-decoration text-decoration-color text-emphasis text-emphasis-color
  column-rule column-rule-color fill stroke stop-color flood-color lighting-color
  caret caret-color accent-color scrollbar-color
  -webkit-text-fill-color -webkit-text-stroke -webkit-text-stroke-color
  -webkit-tap-highlight-color`.split(/\s+/),
);

/** What ends the name of every function that draws a gradient: `linear-gradient`, `repeating-conic-gradient`. */
export const GRADIENT_FUNCTION = /-gradient$/;
