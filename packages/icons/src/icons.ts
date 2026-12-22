// Written by `pnpm icons:write` from docs/design/prune-a/build, never by hand.
// The path data of Lucide's icons is Lucide's (ISC licence, LICENSE-lucide beside this package).

/** What an icon draws: an element of SVG and its attributes, on a grid of 24 points. */
export type IconElement = readonly [string, Readonly<Record<string, string | number>>];

/** The icons the package draws, by their key. */
export const ICONS = {
 "book-open": [
  [
   "path",
   {
    "d": "M12 5v16"
   }
  ],
  [
   "path",
   {
    "d": "M20.001 19A2 2 0 0022 17V5a2 2 0 00-1.999-2L16 3.002A5 5 0 0012 5a5 5 0 00-4-2H4a2 2 0 00-2 2v12a2 2 0 001.999 2H8a5 5 0 014 2 5 5 0 014-2z"
   }
  ]
 ],
 "shopping-basket": [
  [
   "path",
   {
    "d": "m15 11-1 9",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "m19 11-4-7",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M2 11h20",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "m3.5 11 1.6 7.4a2 2 0 0 0 2 1.6h9.8a2 2 0 0 0 2-1.6l1.7-7.4",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M4.5 15.5h15",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "m5 11 4-7",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "m9 11 1 9",
    "className": "icon-m-hop"
   }
  ]
 ],
 "trending-up": [
  [
   "path",
   {
    "d": "M16 7h6v6"
   }
  ],
  [
   "path",
   {
    "d": "m22 7-8.5 8.5-5-5L2 17"
   }
  ]
 ],
 "history": [
  [
   "path",
   {
    "d": "M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"
   }
  ],
  [
   "path",
   {
    "d": "M3 3v5h5"
   }
  ],
  [
   "path",
   {
    "d": "M12 7v5l4 2"
   }
  ]
 ],
 "search": [
  [
   "path",
   {
    "d": "m21 21-4.34-4.34"
   }
  ],
  [
   "circle",
   {
    "cx": "11",
    "cy": "11",
    "r": "8"
   }
  ]
 ],
 "plus": [
  [
   "path",
   {
    "d": "M5 12h14"
   }
  ],
  [
   "path",
   {
    "d": "M12 5v14"
   }
  ]
 ],
 "minus": [
  [
   "path",
   {
    "d": "M5 12h14"
   }
  ]
 ],
 "panel-right": [
  [
   "rect",
   {
    "width": "18",
    "height": "18",
    "x": "3",
    "y": "3",
    "rx": "2"
   }
  ],
  [
   "path",
   {
    "d": "M15 3v18"
   }
  ]
 ],
 "chevrons-up-down": [
  [
   "path",
   {
    "d": "m7 15 5 5 5-5"
   }
  ],
  [
   "path",
   {
    "d": "m7 9 5-5 5 5"
   }
  ]
 ],
 "chevron-left": [
  [
   "path",
   {
    "d": "m15 18-6-6 6-6"
   }
  ]
 ],
 "chevron-right": [
  [
   "path",
   {
    "d": "m9 18 6-6-6-6"
   }
  ]
 ],
 "chevron-down": [
  [
   "path",
   {
    "d": "m6 9 6 6 6-6"
   }
  ]
 ],
 "ellipsis": [
  [
   "circle",
   {
    "cx": "12",
    "cy": "12",
    "r": "1"
   }
  ],
  [
   "circle",
   {
    "cx": "19",
    "cy": "12",
    "r": "1"
   }
  ],
  [
   "circle",
   {
    "cx": "5",
    "cy": "12",
    "r": "1"
   }
  ]
 ],
 "leaf": [
  [
   "path",
   {
    "d": "M11 20a10 10 0 0010-10 25.9 25.9 0 00-1.04-7.281 1 1 0 00-1.755-.325C15.833 5.5 13 5.5 9.8 6.1A7 7 0 0011 20",
    "className": "icon-m-flutter"
   }
  ],
  [
   "path",
   {
    "d": "M2 21a5 5 0 012.911-4.544C7.613 15.212 8.351 15.24 11 13",
    "className": "icon-m-flutter"
   }
  ]
 ],
 "package": [
  [
   "path",
   {
    "d": "M11 21.73a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73z",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M12 22V12",
    "className": "icon-m-hop"
   }
  ],
  [
   "polyline",
   {
    "points": "3.29 7 12 12 20.71 7",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "m7.5 4.27 9 5.15",
    "className": "icon-m-hop"
   }
  ]
 ],
 "coffee": [
  [
   "path",
   {
    "d": "M10 2v2",
    "className": "icon-m-steam"
   }
  ],
  [
   "path",
   {
    "d": "M14 2v2",
    "className": "icon-m-steam"
   }
  ],
  [
   "path",
   {
    "d": "M16 8a1 1 0 0 1 1 1v8a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4V9a1 1 0 0 1 1-1h14a4 4 0 1 1 0 8h-1"
   }
  ],
  [
   "path",
   {
    "d": "M6 2v2",
    "className": "icon-m-steam"
   }
  ]
 ],
 "layers": [
  [
   "path",
   {
    "d": "M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z"
   }
  ],
  [
   "path",
   {
    "d": "M2 12a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 12"
   }
  ],
  [
   "path",
   {
    "d": "M2 17a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 17"
   }
  ]
 ],
 "citrus": [
  [
   "path",
   {
    "d": "M21.66 17.67a1.08 1.08 0 0 1-.04 1.6A12 12 0 0 1 4.73 2.38a1.1 1.1 0 0 1 1.61-.04z",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M19.65 15.66A8 8 0 0 1 8.35 4.34",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "m14 10-5.5 5.5",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M14 17.85V10H6.15",
    "className": "icon-m-rock"
   }
  ]
 ],
 "cookie": [
  [
   "path",
   {
    "d": "M11 17h.01",
    "className": "icon-m-sprinkle"
   }
  ],
  [
   "path",
   {
    "d": "M11.496 2c.324-.016.558.292.529.615a4 4 0 004.235 4.368.713.713 0 01.758.757 4 4 0 004.366 4.237c.323-.03.63.204.614.527a10 10 0 01-2.915 6.566A1 1 0 114.93 4.918 10 10 0 0111.496 2"
   }
  ],
  [
   "path",
   {
    "d": "M12 12h.01",
    "className": "icon-m-sprinkle"
   }
  ],
  [
   "path",
   {
    "d": "M16 16h.01",
    "className": "icon-m-sprinkle"
   }
  ],
  [
   "path",
   {
    "d": "M16 3h.01",
    "className": "icon-m-fall"
   }
  ],
  [
   "path",
   {
    "d": "M21 4h.01",
    "className": "icon-m-fall"
   }
  ],
  [
   "path",
   {
    "d": "M21 8h.01",
    "className": "icon-m-fall"
   }
  ],
  [
   "path",
   {
    "d": "M7 14h.01",
    "className": "icon-m-sprinkle"
   }
  ],
  [
   "path",
   {
    "d": "M9 8h.01",
    "className": "icon-m-sprinkle"
   }
  ]
 ],
 "egg": [
  [
   "path",
   {
    "d": "M12 2C8 2 4 8 4 14a8 8 0 0 0 16 0c0-6-4-12-8-12",
    "className": "icon-m-rock"
   }
  ]
 ],
 "cake-slice": [
  [
   "path",
   {
    "d": "M16 13H3",
    "className": "icon-m-slide"
   }
  ],
  [
   "path",
   {
    "d": "M16 17H3",
    "className": "icon-m-slide"
   }
  ],
  [
   "path",
   {
    "d": "m7.2 7.9-3.388 2.5A2 2 0 0 0 3 12.01V20a1 1 0 0 0 1 1h16a1 1 0 0 0 1-1v-8.654c0-2-2.44-6.026-6.44-8.026a1 1 0 0 0-1.082.057L10.4 5.6",
    "className": "icon-m-slide"
   }
  ],
  [
   "circle",
   {
    "cx": "9",
    "cy": "7",
    "r": "2",
    "className": "icon-m-hop"
   }
  ]
 ],
 "triangle-alert": [
  [
   "path",
   {
    "d": "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"
   }
  ],
  [
   "path",
   {
    "d": "M12 9v4"
   }
  ],
  [
   "path",
   {
    "d": "M12 17h.01"
   }
  ]
 ],
 "trash-2": [
  [
   "path",
   {
    "d": "M10 11v6"
   }
  ],
  [
   "path",
   {
    "d": "M14 11v6"
   }
  ],
  [
   "path",
   {
    "d": "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"
   }
  ],
  [
   "path",
   {
    "d": "M3 6h18"
   }
  ],
  [
   "path",
   {
    "d": "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"
   }
  ]
 ],
 "printer": [
  [
   "path",
   {
    "d": "M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"
   }
  ],
  [
   "path",
   {
    "d": "M6 9V3a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v6"
   }
  ],
  [
   "rect",
   {
    "x": "6",
    "y": "14",
    "width": "12",
    "height": "8",
    "rx": "1"
   }
  ]
 ],
 "truck": [
  [
   "path",
   {
    "d": "M14 18V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v11a1 1 0 0 0 1 1h2",
    "className": "icon-m-drive"
   }
  ],
  [
   "path",
   {
    "d": "M15 18H9",
    "className": "icon-m-drive"
   }
  ],
  [
   "path",
   {
    "d": "M19 18h2a1 1 0 0 0 1-1v-3.65a1 1 0 0 0-.22-.624l-3.48-4.35A1 1 0 0 0 17.52 8H14",
    "className": "icon-m-drive"
   }
  ],
  [
   "circle",
   {
    "cx": "17",
    "cy": "18",
    "r": "2",
    "className": "icon-m-drive"
   }
  ],
  [
   "circle",
   {
    "cx": "7",
    "cy": "18",
    "r": "2",
    "className": "icon-m-drive"
   }
  ]
 ],
 "grip-vertical": [
  [
   "circle",
   {
    "cx": "9",
    "cy": "12",
    "r": "1"
   }
  ],
  [
   "circle",
   {
    "cx": "9",
    "cy": "5",
    "r": "1"
   }
  ],
  [
   "circle",
   {
    "cx": "9",
    "cy": "19",
    "r": "1"
   }
  ],
  [
   "circle",
   {
    "cx": "15",
    "cy": "12",
    "r": "1"
   }
  ],
  [
   "circle",
   {
    "cx": "15",
    "cy": "5",
    "r": "1"
   }
  ],
  [
   "circle",
   {
    "cx": "15",
    "cy": "19",
    "r": "1"
   }
  ]
 ],
 "shopping-bag": [
  [
   "path",
   {
    "d": "M16 10a4 4 0 0 1-8 0",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M3.103 6.034h17.794",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M3.4 5.467a2 2 0 0 0-.4 1.2V20a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6.667a2 2 0 0 0-.4-1.2l-2-2.667A2 2 0 0 0 17 2H7a2 2 0 0 0-1.6.8z",
    "className": "icon-m-rock"
   }
  ]
 ],
 "store": [
  [
   "path",
   {
    "d": "M15 21v-5a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v5"
   }
  ],
  [
   "path",
   {
    "d": "M17.774 10.31a1.12 1.12 0 0 0-1.549 0 2.5 2.5 0 0 1-3.451 0 1.12 1.12 0 0 0-1.548 0 2.5 2.5 0 0 1-3.452 0 1.12 1.12 0 0 0-1.549 0 2.5 2.5 0 0 1-3.77-3.248l2.889-4.184A2 2 0 0 1 7 2h10a2 2 0 0 1 1.653.873l2.895 4.192a2.5 2.5 0 0 1-3.774 3.244",
    "className": "icon-m-sift"
   }
  ],
  [
   "path",
   {
    "d": "M4 10.95V19a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8.05"
   }
  ]
 ],
 "calendar": [
  [
   "path",
   {
    "d": "M8 2v3"
   }
  ],
  [
   "path",
   {
    "d": "M16 2v3"
   }
  ],
  [
   "rect",
   {
    "x": "3",
    "y": "3",
    "width": "18",
    "height": "18",
    "rx": "2"
   }
  ],
  [
   "path",
   {
    "d": "M3 9h18"
   }
  ]
 ],
 "flame": [
  [
   "path",
   {
    "d": "M12 3q1 4 4 6.5t3 5.5a1 1 0 0 1-14 0 5 5 0 0 1 1-3 1 1 0 0 0 5 0c0-2-1.5-3-1.5-5q0-2 2.5-4",
    "className": "icon-m-flicker"
   }
  ]
 ],
 "cooking-pot": [
  [
   "path",
   {
    "d": "M2 12h20"
   }
  ],
  [
   "path",
   {
    "d": "M20 12v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-8"
   }
  ],
  [
   "path",
   {
    "d": "m4 8 16-4",
    "className": "icon-m-lid"
   }
  ],
  [
   "path",
   {
    "d": "m8.86 6.78-.45-1.81a2 2 0 0 1 1.45-2.43l1.94-.48a2 2 0 0 1 2.43 1.46l.45 1.8",
    "className": "icon-m-lid"
   }
  ]
 ],
 "blend": [
  [
   "circle",
   {
    "cx": "15",
    "cy": "9",
    "r": "7"
   }
  ],
  [
   "circle",
   {
    "cx": "9",
    "cy": "15",
    "r": "7"
   }
  ]
 ],
 "snowflake": [
  [
   "path",
   {
    "d": "m10 20-1.25-2.5L6 18",
    "className": "icon-m-turn"
   }
  ],
  [
   "path",
   {
    "d": "M10 4 8.75 6.5 6 6",
    "className": "icon-m-turn"
   }
  ],
  [
   "path",
   {
    "d": "m14 20 1.25-2.5L18 18",
    "className": "icon-m-turn"
   }
  ],
  [
   "path",
   {
    "d": "m14 4 1.25 2.5L18 6",
    "className": "icon-m-turn"
   }
  ],
  [
   "path",
   {
    "d": "m17 21-3-6h-4",
    "className": "icon-m-turn"
   }
  ],
  [
   "path",
   {
    "d": "m17 3-3 6 1.5 3",
    "className": "icon-m-turn"
   }
  ],
  [
   "path",
   {
    "d": "M2 12h6.5L10 9",
    "className": "icon-m-turn"
   }
  ],
  [
   "path",
   {
    "d": "m20 10-1.5 2 1.5 2",
    "className": "icon-m-turn"
   }
  ],
  [
   "path",
   {
    "d": "M22 12h-6.5L14 15",
    "className": "icon-m-turn"
   }
  ],
  [
   "path",
   {
    "d": "m4 10 1.5 2L4 14",
    "className": "icon-m-turn"
   }
  ],
  [
   "path",
   {
    "d": "m7 21 3-6-1.5-3",
    "className": "icon-m-turn"
   }
  ],
  [
   "path",
   {
    "d": "m7 3 3 6h4",
    "className": "icon-m-turn"
   }
  ]
 ],
 "bot": [
  [
   "path",
   {
    "d": "M12 8V4H8"
   }
  ],
  [
   "rect",
   {
    "width": "16",
    "height": "12",
    "x": "4",
    "y": "8",
    "rx": "2"
   }
  ],
  [
   "path",
   {
    "d": "M2 14h2"
   }
  ],
  [
   "path",
   {
    "d": "M20 14h2"
   }
  ],
  [
   "path",
   {
    "d": "M15 13v2"
   }
  ],
  [
   "path",
   {
    "d": "M9 13v2"
   }
  ]
 ],
 "user": [
  [
   "path",
   {
    "d": "M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"
   }
  ],
  [
   "circle",
   {
    "cx": "12",
    "cy": "7",
    "r": "4"
   }
  ]
 ],
 "cpu": [
  [
   "path",
   {
    "d": "M12 20v2"
   }
  ],
  [
   "path",
   {
    "d": "M12 2v2"
   }
  ],
  [
   "path",
   {
    "d": "M17 20v2"
   }
  ],
  [
   "path",
   {
    "d": "M17 2v2"
   }
  ],
  [
   "path",
   {
    "d": "M2 12h2"
   }
  ],
  [
   "path",
   {
    "d": "M2 17h2"
   }
  ],
  [
   "path",
   {
    "d": "M2 7h2"
   }
  ],
  [
   "path",
   {
    "d": "M20 12h2"
   }
  ],
  [
   "path",
   {
    "d": "M20 17h2"
   }
  ],
  [
   "path",
   {
    "d": "M20 7h2"
   }
  ],
  [
   "path",
   {
    "d": "M7 20v2"
   }
  ],
  [
   "path",
   {
    "d": "M7 2v2"
   }
  ],
  [
   "rect",
   {
    "x": "4",
    "y": "4",
    "width": "16",
    "height": "16",
    "rx": "2"
   }
  ],
  [
   "rect",
   {
    "x": "8",
    "y": "8",
    "width": "8",
    "height": "8",
    "rx": "1"
   }
  ]
 ],
 "house": [
  [
   "path",
   {
    "d": "M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"
   }
  ],
  [
   "path",
   {
    "d": "M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"
   }
  ]
 ],
 "zap": [
  [
   "path",
   {
    "d": "M15.914 4a1.5 1.5 0 00-2.474-1.561l-9 9A1.5 1.5 0 005.5 14h4.002a.5.5 0 01.471.666L8.086 20a1.5 1.5 0 002.475 1.56l9-9A1.5 1.5 0 0018.5 10h-3.997a.5.5 0 01-.472-.667z"
   }
  ]
 ],
 "euro": [
  [
   "path",
   {
    "d": "M4 10h12"
   }
  ],
  [
   "path",
   {
    "d": "M4 14h9"
   }
  ],
  [
   "path",
   {
    "d": "M19 6a7.7 7.7 0 0 0-5.2-2A7.9 7.9 0 0 0 6 12c0 4.4 3.5 8 7.8 8 2 0 3.8-.8 5.2-2"
   }
  ]
 ],
 "globe": [
  [
   "circle",
   {
    "cx": "12",
    "cy": "12",
    "r": "10"
   }
  ],
  [
   "path",
   {
    "d": "M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"
   }
  ],
  [
   "path",
   {
    "d": "M2 12h20"
   }
  ]
 ],
 "hand": [
  [
   "path",
   {
    "d": "M18 11V6a2 2 0 0 0-2-2a2 2 0 0 0-2 2"
   }
  ],
  [
   "path",
   {
    "d": "M14 10V4a2 2 0 0 0-2-2a2 2 0 0 0-2 2v2"
   }
  ],
  [
   "path",
   {
    "d": "M10 10.5V6a2 2 0 0 0-2-2a2 2 0 0 0-2 2v8"
   }
  ],
  [
   "path",
   {
    "d": "M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.86-5.99-2.34l-3.6-3.6a2 2 0 0 1 2.83-2.82L7 15"
   }
  ]
 ],
 "clock": [
  [
   "circle",
   {
    "cx": "12",
    "cy": "12",
    "r": "10"
   }
  ],
  [
   "path",
   {
    "d": "M12 6v6l4 2"
   }
  ]
 ],
 "scale": [
  [
   "path",
   {
    "d": "M12 3v18"
   }
  ],
  [
   "path",
   {
    "d": "m19 8 3 8a5 5 0 0 1-6 0zV7"
   }
  ],
  [
   "path",
   {
    "d": "M3 7h1a17 17 0 0 0 8-2 17 17 0 0 0 8 2h1"
   }
  ],
  [
   "path",
   {
    "d": "m5 8 3 8a5 5 0 0 1-6 0zV7"
   }
  ],
  [
   "path",
   {
    "d": "M7 21h10"
   }
  ]
 ],
 "download": [
  [
   "path",
   {
    "d": "M12 15V3"
   }
  ],
  [
   "path",
   {
    "d": "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"
   }
  ],
  [
   "path",
   {
    "d": "m7 10 5 5 5-5"
   }
  ]
 ],
 "check": [
  [
   "path",
   {
    "d": "M20 6 9 17l-5-5"
   }
  ]
 ],
 "arrow-right": [
  [
   "path",
   {
    "d": "M5 12h14"
   }
  ],
  [
   "path",
   {
    "d": "m12 5 7 7-7 7"
   }
  ]
 ],
 "x": [
  [
   "path",
   {
    "d": "M18 6 6 18"
   }
  ],
  [
   "path",
   {
    "d": "m6 6 12 12"
   }
  ]
 ],
 "corner-down-left": [
  [
   "path",
   {
    "d": "M20 4v7a4 4 0 0 1-4 4H4"
   }
  ],
  [
   "path",
   {
    "d": "m9 10-5 5 5 5"
   }
  ]
 ],
 "pencil": [
  [
   "path",
   {
    "d": "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"
   }
  ],
  [
   "path",
   {
    "d": "m15 5 4 4"
   }
  ]
 ],
 "circle-check": [
  [
   "circle",
   {
    "cx": "12",
    "cy": "12",
    "r": "10"
   }
  ],
  [
   "path",
   {
    "d": "m16 9-5.5 5.5L8 12"
   }
  ]
 ],
 "sparkles": [
  [
   "path",
   {
    "d": "M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594z",
    "className": "icon-m-heat"
   }
  ],
  [
   "path",
   {
    "d": "M20 2v4",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "M22 4h-4",
    "className": "icon-m-blink"
   }
  ],
  [
   "circle",
   {
    "cx": "4",
    "cy": "20",
    "r": "2",
    "className": "icon-m-blink"
   }
  ]
 ],
 "key-round": [
  [
   "path",
   {
    "d": "M2.586 17.414A2 2 0 0 0 2 18.828V21a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h1a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h.172a2 2 0 0 0 1.414-.586l.814-.814a6.5 6.5 0 1 0-4-4z"
   }
  ],
  [
   "circle",
   {
    "cx": "16.5",
    "cy": "7.5",
    "r": ".5",
    "fill": "currentColor"
   }
  ]
 ],
 "camera": [
  [
   "path",
   {
    "d": "M13.997 4a2 2 0 0 1 1.76 1.05l.486.9A2 2 0 0 0 18.003 7H20a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2h1.997a2 2 0 0 0 1.759-1.048l.489-.904A2 2 0 0 1 10.004 4z"
   }
  ],
  [
   "circle",
   {
    "cx": "12",
    "cy": "13",
    "r": "3"
   }
  ]
 ],
 "receipt": [
  [
   "path",
   {
    "d": "M12 17V7"
   }
  ],
  [
   "path",
   {
    "d": "M16 8h-6a2 2 0 0 0 0 4h4a2 2 0 0 1 0 4H8"
   }
  ],
  [
   "path",
   {
    "d": "M4 3a1 1 0 0 1 1-1 1.3 1.3 0 0 1 .7.2l.933.6a1.3 1.3 0 0 0 1.4 0l.934-.6a1.3 1.3 0 0 1 1.4 0l.933.6a1.3 1.3 0 0 0 1.4 0l.933-.6a1.3 1.3 0 0 1 1.4 0l.934.6a1.3 1.3 0 0 0 1.4 0l.933-.6A1.3 1.3 0 0 1 19 2a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1 1.3 1.3 0 0 1-.7-.2l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.934.6a1.3 1.3 0 0 1-1.4 0l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-1.4 0l-.934-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-.7.2 1 1 0 0 1-1-1z"
   }
  ]
 ],
 "settings": [
  [
   "path",
   {
    "d": "M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915"
   }
  ],
  [
   "circle",
   {
    "cx": "12",
    "cy": "12",
    "r": "3"
   }
  ]
 ],
 "lock": [
  [
   "rect",
   {
    "width": "18",
    "height": "11",
    "x": "3",
    "y": "11",
    "rx": "2",
    "ry": "2"
   }
  ],
  [
   "path",
   {
    "d": "M7 11V7a5 5 0 0 1 10 0v4"
   }
  ]
 ],
 "clipboard-paste": [
  [
   "path",
   {
    "d": "M11 14h10"
   }
  ],
  [
   "path",
   {
    "d": "M16 4h2a2 2 0 0 1 2 2v1.344"
   }
  ],
  [
   "path",
   {
    "d": "m17 18 4-4-4-4"
   }
  ],
  [
   "path",
   {
    "d": "M8 4H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 1.793-1.113"
   }
  ],
  [
   "rect",
   {
    "x": "8",
    "y": "2",
    "width": "8",
    "height": "4",
    "rx": "1"
   }
  ]
 ],
 "list-ordered": [
  [
   "path",
   {
    "d": "M11 5h10"
   }
  ],
  [
   "path",
   {
    "d": "M11 12h10"
   }
  ],
  [
   "path",
   {
    "d": "M11 19h10"
   }
  ],
  [
   "path",
   {
    "d": "M4 4h1v5"
   }
  ],
  [
   "path",
   {
    "d": "M4 9h2"
   }
  ],
  [
   "path",
   {
    "d": "M6.5 20H3.4c0-1 2.6-1.925 2.6-3.5a1.5 1.5 0 0 0-2.6-1.02"
   }
  ]
 ],
 "shield-check": [
  [
   "path",
   {
    "d": "M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"
   }
  ],
  [
   "path",
   {
    "d": "m9 12 2 2 4-4"
   }
  ]
 ],
 "file-text": [
  [
   "path",
   {
    "d": "M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"
   }
  ],
  [
   "path",
   {
    "d": "M14 2v5a1 1 0 0 0 1 1h5"
   }
  ],
  [
   "path",
   {
    "d": "M10 9H8"
   }
  ],
  [
   "path",
   {
    "d": "M16 13H8"
   }
  ],
  [
   "path",
   {
    "d": "M16 17H8"
   }
  ]
 ],
 "copy": [
  [
   "rect",
   {
    "width": "14",
    "height": "14",
    "x": "8",
    "y": "8",
    "rx": "2",
    "ry": "2"
   }
  ],
  [
   "path",
   {
    "d": "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"
   }
  ]
 ],
 "image": [
  [
   "rect",
   {
    "width": "18",
    "height": "18",
    "x": "3",
    "y": "3",
    "rx": "2",
    "ry": "2"
   }
  ],
  [
   "circle",
   {
    "cx": "9",
    "cy": "9",
    "r": "2"
   }
  ],
  [
   "path",
   {
    "d": "m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"
   }
  ]
 ],
 "loader-circle": [
  [
   "path",
   {
    "d": "M21 12a9 9 0 1 1-6.219-8.56"
   }
  ]
 ],
 "sliders-horizontal": [
  [
   "path",
   {
    "d": "M10 5H3"
   }
  ],
  [
   "path",
   {
    "d": "M12 19H3"
   }
  ],
  [
   "path",
   {
    "d": "M14 3v4"
   }
  ],
  [
   "path",
   {
    "d": "M16 17v4"
   }
  ],
  [
   "path",
   {
    "d": "M21 12h-9"
   }
  ],
  [
   "path",
   {
    "d": "M21 19h-5"
   }
  ],
  [
   "path",
   {
    "d": "M21 5h-7"
   }
  ],
  [
   "path",
   {
    "d": "M8 10v4"
   }
  ],
  [
   "path",
   {
    "d": "M8 12H3"
   }
  ]
 ],
 "terminal": [
  [
   "path",
   {
    "d": "M12 19h8"
   }
  ],
  [
   "path",
   {
    "d": "m4 17 6-6-6-6"
   }
  ]
 ],
 "database": [
  [
   "ellipse",
   {
    "cx": "12",
    "cy": "5",
    "rx": "9",
    "ry": "3"
   }
  ],
  [
   "path",
   {
    "d": "M3 5V19A9 3 0 0 0 21 19V5"
   }
  ],
  [
   "path",
   {
    "d": "M3 12A9 3 0 0 0 21 12"
   }
  ]
 ],
 "croissant": [
  [
   "path",
   {
    "d": "M10.2 18H4.774a1.5 1.5 0 0 1-1.352-.97 11 11 0 0 1 .132-6.487",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M18 10.2V4.774a1.5 1.5 0 0 0-.97-1.352 11 11 0 0 0-6.486.132",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M18 5a4 3 0 0 1 4 3 2 2 0 0 1-2 2 10 10 0 0 0-5.139 1.42",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M5 18a3 4 0 0 0 3 4 2 2 0 0 0 2-2 10 10 0 0 1 1.42-5.14",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M8.709 2.554a10 10 0 0 0-6.155 6.155 1.5 1.5 0 0 0 .676 1.626l9.807 5.42a2 2 0 0 0 2.718-2.718l-5.42-9.807a1.5 1.5 0 0 0-1.626-.676",
    "className": "icon-m-squish"
   }
  ]
 ],
 "cupcake": [
  [
   "path",
   {
    "d": "M12 22v-9"
   }
  ],
  [
   "path",
   {
    "d": "M14 4h1a3 3 0 013 3l-.004.125A4 4 0 0121 11v2",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "m15.5 22 1.5-9"
   }
  ],
  [
   "path",
   {
    "d": "M21 13a1 1 0 01.919 1.394l-2.74 6.394A2 2 0 0117.34 22H6.659a2 2 0 01-1.838-1.212l-2.74-6.394A1 1 0 013 13z",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M3 13v-2a4 4 0 013.003-3.875L6 7a3 3 0 013-3h1",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M8.5 22 7 13"
   }
  ],
  [
   "circle",
   {
    "cx": "12",
    "cy": "4",
    "r": "2",
    "className": "icon-m-hop"
   }
  ]
 ],
 "donut": [
  [
   "path",
   {
    "d": "M20.5 10a2.5 2.5 0 0 1-2.4-3H18a2.95 2.95 0 0 1-2.6-4.4 10 10 0 1 0 6.3 7.1c-.3.2-.8.3-1.2.3",
    "className": "icon-m-spin"
   }
  ],
  [
   "circle",
   {
    "cx": "12",
    "cy": "12",
    "r": "3",
    "className": "icon-m-spin"
   }
  ]
 ],
 "dessert": [
  [
   "path",
   {
    "d": "M10.162 3.167A10 10 0 0 0 2 13a2 2 0 0 0 4 0v-1a2 2 0 0 1 4 0v4a2 2 0 0 0 4 0v-4a2 2 0 0 1 4 0v1a2 2 0 0 0 4-.006 10 10 0 0 0-8.161-9.826",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M20.804 14.869a9 9 0 0 1-17.608 0",
    "className": "icon-m-squish"
   }
  ],
  [
   "circle",
   {
    "cx": "12",
    "cy": "4",
    "r": "2",
    "className": "icon-m-hop"
   }
  ]
 ],
 "candy": [
  [
   "path",
   {
    "d": "M10 7v10.9",
    "className": "icon-m-flip"
   }
  ],
  [
   "path",
   {
    "d": "M14 6.1V17",
    "className": "icon-m-flip"
   }
  ],
  [
   "path",
   {
    "d": "M16 7V3a1 1 0 0 1 1.707-.707 2.5 2.5 0 0 0 2.152.717 1 1 0 0 1 1.131 1.131 2.5 2.5 0 0 0 .717 2.152A1 1 0 0 1 21 8h-4",
    "className": "icon-m-flip"
   }
  ],
  [
   "path",
   {
    "d": "M16.536 7.465a5 5 0 0 0-7.072 0l-2 2a5 5 0 0 0 0 7.07 5 5 0 0 0 7.072 0l2-2a5 5 0 0 0 0-7.07",
    "className": "icon-m-flip"
   }
  ],
  [
   "path",
   {
    "d": "M8 17v4a1 1 0 0 1-1.707.707 2.5 2.5 0 0 0-2.152-.717 1 1 0 0 1-1.131-1.131 2.5 2.5 0 0 0-.717-2.152A1 1 0 0 1 3 16h4",
    "className": "icon-m-flip"
   }
  ]
 ],
 "lollipop": [
  [
   "circle",
   {
    "cx": "11",
    "cy": "11",
    "r": "8"
   }
  ],
  [
   "path",
   {
    "d": "m21 21-4.3-4.3"
   }
  ],
  [
   "path",
   {
    "d": "M11 11a2 2 0 0 0 4 0 4 4 0 0 0-8 0 6 6 0 0 0 12 0",
    "className": "icon-m-spin"
   }
  ]
 ],
 "ice-cream-cone": [
  [
   "path",
   {
    "d": "m7 11 4.08 10.35a1 1 0 0 0 1.84 0L17 11"
   }
  ],
  [
   "path",
   {
    "d": "M17 7A5 5 0 0 0 7 7",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M17 7a2 2 0 0 1 0 4H7a2 2 0 0 1 0-4",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "ice-cream-bowl": [
  [
   "path",
   {
    "d": "M12 17c5 0 8-2.69 8-6H4c0 3.31 3 6 8 6m-4 4h8m-4-3v3M5.14 11a3.5 3.5 0 1 1 6.71 0"
   }
  ],
  [
   "path",
   {
    "d": "M12.14 11a3.5 3.5 0 1 1 6.71 0",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M15.5 6.5a3.5 3.5 0 1 0-7 0",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "popcorn": [
  [
   "path",
   {
    "d": "M18 8a2 2 0 0 0 0-4 2 2 0 0 0-4 0 2 2 0 0 0-4 0 2 2 0 0 0-4 0 2 2 0 0 0 0 4"
   }
  ],
  [
   "path",
   {
    "d": "M10 22 9 8"
   }
  ],
  [
   "path",
   {
    "d": "m14 22 1-14"
   }
  ],
  [
   "path",
   {
    "d": "M20 8c.5 0 .9.4.8 1l-2.6 12c-.1.5-.7 1-1.2 1H7c-.6 0-1.1-.4-1.2-1L3.2 9c-.1-.6.3-1 .8-1Z"
   }
  ]
 ],
 "sandwich": [
  [
   "path",
   {
    "d": "m2.37 11.223 8.372-6.777a2 2 0 0 1 2.516 0l8.371 6.777",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M21 15a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1h-5.25",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M3 15a1 1 0 0 0-1 1v2a1 1 0 0 0 1 1h9",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "m6.67 15 6.13 4.6a2 2 0 0 0 2.8-.4l3.15-4.2",
    "className": "icon-m-squish"
   }
  ],
  [
   "rect",
   {
    "width": "20",
    "height": "4",
    "x": "2",
    "y": "11",
    "rx": "1",
    "className": "icon-m-squish"
   }
  ]
 ],
 "salad": [
  [
   "path",
   {
    "d": "M19.496 12a2.5 2.5 0 00.399-2.214A2 2 0 0020.32 6.5 2 2 0 0019 3a2 2 0 00-1.5.68 2 2 0 00-3.287.424 2.5 2.5 0 00-3.189 2.06A3 3 0 0012 12l4-4",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M4 12a1 1 0 00-.99 1.133A9 9 0 0012 21a9 9 0 008.99-7.867A1 1 0 0020 12z"
   }
  ],
  [
   "path",
   {
    "d": "M7 21h10"
   }
  ],
  [
   "path",
   {
    "d": "M9.85 6.907A3.5 3.5 0 005.05 12",
    "className": "icon-m-hop"
   }
  ]
 ],
 "soup": [
  [
   "path",
   {
    "d": "M11.248 3c.273.1.808.53.747 1.36-.05.83-.938 1.2-.989 2.02-.06.78.333 1.24.727 1.62",
    "className": "icon-m-steam"
   }
  ],
  [
   "path",
   {
    "d": "M16.252 3c.268.1.794.53.745 1.36-.06.83-.923 1.2-.993 2.02-.05.78.338 1.24.725 1.62",
    "className": "icon-m-steam"
   }
  ],
  [
   "path",
   {
    "d": "M19.5 12 22 6"
   }
  ],
  [
   "path",
   {
    "d": "M4 12a1 1 0 00-.99 1.133A9 9 0 0012 21a9 9 0 008.99-7.867A1 1 0 0020 12z"
   }
  ],
  [
   "path",
   {
    "d": "M6.252 3c.268.1.794.53.745 1.36-.06.83-.923 1.2-.993 2.02-.05.78.338 1.24.735 1.62",
    "className": "icon-m-steam"
   }
  ],
  [
   "path",
   {
    "d": "M7 21h10"
   }
  ]
 ],
 "pizza": [
  [
   "path",
   {
    "d": "m12 14-1 1",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "m13.75 18.25-1.25 1.42",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M17.775 5.654a15.68 15.68 0 0 0-12.121 12.12",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M18.8 9.3a1 1 0 0 0 2.1 7.7",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M21.964 20.732a1 1 0 0 1-1.232 1.232l-18-5a1 1 0 0 1-.695-1.232A19.68 19.68 0 0 1 15.732 2.037a1 1 0 0 1 1.232.695z",
    "className": "icon-m-rock"
   }
  ]
 ],
 "apple": [
  [
   "path",
   {
    "d": "M12 6.528V3a1 1 0 0 1 1-1h0",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M18.237 21A15 15 0 0 0 22 11a6 6 0 0 0-10-4.472A6 6 0 0 0 2 11a15.1 15.1 0 0 0 3.763 10 3 3 0 0 0 3.648.648 5.5 5.5 0 0 1 5.178 0A3 3 0 0 0 18.237 21",
    "className": "icon-m-squish"
   }
  ]
 ],
 "cherry": [
  [
   "path",
   {
    "d": "M2 17a5 5 0 0 0 10 0c0-2.76-2.5-5-5-3-2.5-2-5 .24-5 3Z",
    "className": "icon-m-dangle"
   }
  ],
  [
   "path",
   {
    "d": "M12 17a5 5 0 0 0 10 0c0-2.76-2.5-5-5-3-2.5-2-5 .24-5 3Z",
    "className": "icon-m-dangle"
   }
  ],
  [
   "path",
   {
    "d": "M7 14c3.22-2.91 4.29-8.75 5-12 1.66 2.38 4.94 9 5 12",
    "className": "icon-m-dangle"
   }
  ],
  [
   "path",
   {
    "d": "M22 9c-4.29 0-7.14-2.33-10-7 5.71 0 10 4.67 10 7Z",
    "className": "icon-m-dangle"
   }
  ]
 ],
 "banana": [
  [
   "path",
   {
    "d": "M4 13c3.5-2 8-2 10 2a5.5 5.5 0 0 1 8 5",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M5.15 17.89c5.52-1.52 8.65-6.89 7-12C11.55 4 11.5 2 13 2c3.22 0 5 5.5 5 8 0 6.5-4.2 12-10.49 12C5.11 22 2 22 2 20c0-1.5 1.14-1.55 3.15-2.11Z",
    "className": "icon-m-rock"
   }
  ]
 ],
 "grape": [
  [
   "path",
   {
    "d": "M22 5V2l-5.89 5.89",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "circle",
   {
    "cx": "16.6",
    "cy": "15.89",
    "r": "3",
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": "8.11",
    "cy": "7.4",
    "r": "3",
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": "12.35",
    "cy": "11.65",
    "r": "3",
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": "13.91",
    "cy": "5.85",
    "r": "3",
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": "18.15",
    "cy": "10.09",
    "r": "3",
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": "6.56",
    "cy": "13.2",
    "r": "3",
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": "10.8",
    "cy": "17.44",
    "r": "3",
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": "5",
    "cy": "19",
    "r": "3",
    "className": "icon-m-heat"
   }
  ]
 ],
 "carrot": [
  [
   "path",
   {
    "d": "M15 16a1 1 0 0 0-7-7q-4 4-5.987 12.385a.5.5 0 0 0 .602.602Q11 20 15 16l-3-3",
    "className": "icon-m-lift"
   }
  ],
  [
   "path",
   {
    "d": "M15 9q4 4 7 0-3-4-7 0 4-4 0-7-4 3 0 7",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "m8 15-2.58-2.58",
    "className": "icon-m-lift"
   }
  ]
 ],
 "nut": [
  [
   "path",
   {
    "d": "M16.847 5.847 20 9a7.23 7.23 0 011.551 7.516C21.241 17.352 21 17.932 21 19v1a1 1 0 01-1 1h-1c-1.069 0-1.648.242-2.485.552A7.2 7.2 0 019.002 20l-3.155-3.153",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M18.21 5.43c-1.71.69-5.07 1.07-6.71 1.07.46 1.38.91 2.74.61 4.88a.88.88 0 01-.73.74c-1.78.28-3.54-.17-4.88-.62 0 1.64-.38 5-1.07 6.71-.21.52-.82.55-1.17.12A10 10 0 0118.33 4.26c.43.35.4.97-.12 1.17",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M4.93 4.93 3 3a.7.7 0 010-1",
    "className": "icon-m-buzz"
   }
  ]
 ],
 "bean": [
  [
   "path",
   {
    "d": "M10.165 6.598C9.954 7.478 9.64 8.36 9 9c-.64.64-1.521.954-2.402 1.165A6 6 0 0 0 8 22c7.732 0 14-6.268 14-14a6 6 0 0 0-11.835-1.402Z",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M5.341 10.62a4 4 0 1 0 5.279-5.28",
    "className": "icon-m-hop"
   }
  ]
 ],
 "wheat": [
  [
   "path",
   {
    "d": "M2 22 16 8",
    "className": "icon-m-sway-stalk"
   }
  ],
  [
   "path",
   {
    "d": "M3.47 12.53 5 11l1.53 1.53a3.5 3.5 0 0 1 0 4.94L5 19l-1.53-1.53a3.5 3.5 0 0 1 0-4.94Z",
    "className": "icon-m-sway-stalk"
   }
  ],
  [
   "path",
   {
    "d": "M7.47 8.53 9 7l1.53 1.53a3.5 3.5 0 0 1 0 4.94L9 15l-1.53-1.53a3.5 3.5 0 0 1 0-4.94Z",
    "className": "icon-m-sway-stalk"
   }
  ],
  [
   "path",
   {
    "d": "M11.47 4.53 13 3l1.53 1.53a3.5 3.5 0 0 1 0 4.94L13 11l-1.53-1.53a3.5 3.5 0 0 1 0-4.94Z",
    "className": "icon-m-sway-stalk"
   }
  ],
  [
   "path",
   {
    "d": "M20 2h2v2a4 4 0 0 1-4 4h-2V6a4 4 0 0 1 4-4Z",
    "className": "icon-m-sway-stalk"
   }
  ],
  [
   "path",
   {
    "d": "M11.47 17.47 13 19l-1.53 1.53a3.5 3.5 0 0 1-4.94 0L5 19l1.53-1.53a3.5 3.5 0 0 1 4.94 0Z",
    "className": "icon-m-sway-stalk"
   }
  ],
  [
   "path",
   {
    "d": "M15.47 13.47 17 15l-1.53 1.53a3.5 3.5 0 0 1-4.94 0L9 15l1.53-1.53a3.5 3.5 0 0 1 4.94 0Z",
    "className": "icon-m-sway-stalk"
   }
  ],
  [
   "path",
   {
    "d": "M19.47 9.47 21 11l-1.53 1.53a3.5 3.5 0 0 1-4.94 0L13 11l1.53-1.53a3.5 3.5 0 0 1 4.94 0Z",
    "className": "icon-m-sway-stalk"
   }
  ]
 ],
 "milk": [
  [
   "path",
   {
    "d": "M8 2h8"
   }
  ],
  [
   "path",
   {
    "d": "M9 2v2.789a4 4 0 0 1-.672 2.219l-.656.984A4 4 0 0 0 7 10.212V20a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2v-9.789a4 4 0 0 0-.672-2.219l-.656-.984A4 4 0 0 1 15 4.788V2"
   }
  ],
  [
   "path",
   {
    "d": "M7 15a6.472 6.472 0 0 1 5 0 6.47 6.47 0 0 0 5 0",
    "className": "icon-m-sift"
   }
  ]
 ],
 "cup-soda": [
  [
   "path",
   {
    "d": "m6 8 1.75 12.28a2 2 0 0 0 2 1.72h4.54a2 2 0 0 0 2-1.72L18 8"
   }
  ],
  [
   "path",
   {
    "d": "M5 8h14"
   }
  ],
  [
   "path",
   {
    "d": "M7 15a6.47 6.47 0 0 1 5 0 6.47 6.47 0 0 0 5 0",
    "className": "icon-m-sift"
   }
  ],
  [
   "path",
   {
    "d": "m12 8 1-6h2",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "glass-water": [
  [
   "path",
   {
    "d": "M5.116 4.104A1 1 0 0 1 6.11 3h11.78a1 1 0 0 1 .994 1.105L17.19 20.21A2 2 0 0 1 15.2 22H8.8a2 2 0 0 1-2-1.79z"
   }
  ],
  [
   "path",
   {
    "d": "M6 12a5 5 0 0 1 6 0 5 5 0 0 0 6 0",
    "className": "icon-m-sift"
   }
  ]
 ],
 "bottle-wine": [
  [
   "path",
   {
    "d": "M10 3a1 1 0 0 1 1-1h2a1 1 0 0 1 1 1v2a6 6 0 0 0 1.2 3.6l.6.8A6 6 0 0 1 17 13v8a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1v-8a6 6 0 0 1 1.2-3.6l.6-.8A6 6 0 0 0 10 5z",
    "className": "icon-m-pour"
   }
  ],
  [
   "path",
   {
    "d": "M17 13h-4a1 1 0 0 0-1 1v3a1 1 0 0 0 1 1h4",
    "className": "icon-m-pour"
   }
  ]
 ],
 "leafy-green": [
  [
   "path",
   {
    "d": "M2 22c1.25-.987 2.27-1.975 3.9-2.2a5.56 5.56 0 0 1 3.8 1.5 4 4 0 0 0 6.187-2.353 3.5 3.5 0 0 0 3.69-5.116A3.5 3.5 0 0 0 20.95 8 3.5 3.5 0 1 0 16 3.05a3.5 3.5 0 0 0-5.831 1.373 3.5 3.5 0 0 0-5.116 3.69 4 4 0 0 0-2.348 6.155C3.499 15.42 4.409 16.712 4.2 18.1 3.926 19.743 3.014 20.732 2 22",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M2 22 17 7"
   }
  ]
 ],
 "sprout": [
  [
   "path",
   {
    "d": "M14 9.536V7a4 4 0 0 1 4-4h1.5a.5.5 0 0 1 .5.5V5a4 4 0 0 1-4 4 4 4 0 0 0-4 4c0 2 1 3 1 5a5 5 0 0 1-1 3",
    "className": "icon-m-grow"
   }
  ],
  [
   "path",
   {
    "d": "M4 9a5 5 0 0 1 8 4 5 5 0 0 1-8-4",
    "className": "icon-m-grow"
   }
  ],
  [
   "path",
   {
    "d": "M5 21h14"
   }
  ]
 ],
 "flower": [
  [
   "circle",
   {
    "cx": "12",
    "cy": "12",
    "r": "3",
    "className": "icon-m-heat"
   }
  ],
  [
   "path",
   {
    "d": "M12 16.5A4.5 4.5 0 1 1 7.5 12 4.5 4.5 0 1 1 12 7.5a4.5 4.5 0 1 1 4.5 4.5 4.5 4.5 0 1 1-4.5 4.5",
    "className": "icon-m-spin"
   }
  ],
  [
   "path",
   {
    "d": "M12 7.5V9"
   }
  ],
  [
   "path",
   {
    "d": "M7.5 12H9"
   }
  ],
  [
   "path",
   {
    "d": "M16.5 12H15"
   }
  ],
  [
   "path",
   {
    "d": "M12 16.5V15"
   }
  ],
  [
   "path",
   {
    "d": "m8 8 1.88 1.88"
   }
  ],
  [
   "path",
   {
    "d": "M14.12 9.88 16 8"
   }
  ],
  [
   "path",
   {
    "d": "m8 16 1.88-1.88"
   }
  ],
  [
   "path",
   {
    "d": "M14.12 14.12 16 16"
   }
  ]
 ],
 "hop": [
  [
   "path",
   {
    "d": "M10.82 16.12c1.69.6 3.91.79 5.18.85.55.03 1-.42.97-.97-.06-1.27-.26-3.5-.85-5.18",
    "className": "icon-m-dangle"
   }
  ],
  [
   "path",
   {
    "d": "M11.5 6.5c1.64 0 5-.38 6.71-1.07.52-.2.55-.82.12-1.17A10 10 0 0 0 4.26 18.33c.35.43.96.4 1.17-.12.69-1.71 1.07-5.07 1.07-6.71 1.34.45 3.1.9 4.88.62a.88.88 0 0 0 .73-.74c.3-2.14-.15-3.5-.61-4.88",
    "className": "icon-m-dangle"
   }
  ],
  [
   "path",
   {
    "d": "M15.62 16.95c.2.85.62 2.76.5 4.28a.77.77 0 0 1-.9.7 16.64 16.64 0 0 1-4.08-1.36",
    "className": "icon-m-dangle"
   }
  ],
  [
   "path",
   {
    "d": "M16.13 21.05c1.65.63 3.68.84 4.87.91a.9.9 0 0 0 .96-.96 17.68 17.68 0 0 0-.9-4.87",
    "className": "icon-m-dangle"
   }
  ],
  [
   "path",
   {
    "d": "M16.94 15.62c.86.2 2.77.62 4.29.5a.77.77 0 0 0 .7-.9 16.64 16.64 0 0 0-1.36-4.08",
    "className": "icon-m-dangle"
   }
  ],
  [
   "path",
   {
    "d": "M17.99 5.52a20.82 20.82 0 0 1 3.15 4.5.8.8 0 0 1-.68 1.13c-2.33.2-5.3-.32-8.27-1.57",
    "className": "icon-m-dangle"
   }
  ],
  [
   "path",
   {
    "d": "M4.93 4.93 3 3a.7.7 0 0 1 0-1",
    "className": "icon-m-dangle"
   }
  ],
  [
   "path",
   {
    "d": "M9.58 12.18c1.24 2.98 1.77 5.95 1.57 8.28a.8.8 0 0 1-1.13.68 20.82 20.82 0 0 1-4.5-3.15",
    "className": "icon-m-dangle"
   }
  ]
 ],
 "chef-hat": [
  [
   "path",
   {
    "d": "M10 11v5",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M14 11v5",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M6 12.65c0-.457-.316-.844-.727-1.041A4 4 0 017.52 4.034a1.53 1.53 0 001.367-.547 4 4 0 016.225 0 1.53 1.53 0 001.367.547 4 4 0 012.248 7.575c-.411.197-.727.584-.727 1.04V19a2 2 0 01-2 2H8a2 2 0 01-2-2z",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M6 16h12",
    "className": "icon-m-hop"
   }
  ]
 ],
 "utensils": [
  [
   "path",
   {
    "d": "M3 2v7c0 1.1.9 2 2 2h4a2 2 0 0 0 2-2V2",
    "className": "icon-m-lift"
   }
  ],
  [
   "path",
   {
    "d": "M7 2v20",
    "className": "icon-m-lift"
   }
  ],
  [
   "path",
   {
    "d": "M21 15V2a5 5 0 0 0-5 5v6c0 1.1.9 2 2 2h3Zm0 0v7",
    "className": "icon-m-hop-late"
   }
  ]
 ],
 "hand-platter": [
  [
   "path",
   {
    "d": "M12 3V2",
    "className": "icon-m-lift"
   }
  ],
  [
   "path",
   {
    "d": "m15.4 17.4 3.2-2.8a2 2 0 1 1 2.8 2.9l-3.6 3.3c-.7.8-1.7 1.2-2.8 1.2h-4c-1.1 0-2.1-.4-2.8-1.2l-1.302-1.464A1 1 0 0 0 6.151 19H5"
   }
  ],
  [
   "path",
   {
    "d": "M2 14h12a2 2 0 0 1 0 4h-2"
   }
  ],
  [
   "path",
   {
    "d": "M4 10h16"
   }
  ],
  [
   "path",
   {
    "d": "M5 10a7 7 0 0 1 14 0",
    "className": "icon-m-lift"
   }
  ],
  [
   "path",
   {
    "d": "M5 14v6a1 1 0 0 1-1 1H2"
   }
  ]
 ],
 "blender": [
  [
   "path",
   {
    "d": "M8 14a2 2 0 0 0-1.963 1.615l-1.018 5.193A1 1 0 0 0 6 22h12a1 1 0 0 0 .981-1.192l-1.018-5.193A2 2 0 0 0 16 14z",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "m17 2-1 12",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M8.006 14 7 2",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M7.565 8.787A5 5 0 0 0 12 8a5 5 0 0 1 4.56-.75",
    "className": "icon-m-beat"
   }
  ],
  [
   "path",
   {
    "d": "M19 2H5a2 2 0 0 0-2 2v5a2 2 0 0 0 .688 1.5",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M12 18h.01",
    "className": "icon-m-buzz"
   }
  ]
 ],
 "microwave": [
  [
   "rect",
   {
    "width": "20",
    "height": "15",
    "x": "2",
    "y": "4",
    "rx": "2"
   }
  ],
  [
   "rect",
   {
    "width": "8",
    "height": "7",
    "x": "6",
    "y": "8",
    "rx": "1",
    "className": "icon-m-heat"
   }
  ],
  [
   "path",
   {
    "d": "M18 8v7",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "M6 19v2"
   }
  ],
  [
   "path",
   {
    "d": "M18 19v2"
   }
  ]
 ],
 "refrigerator": [
  [
   "path",
   {
    "d": "M5 6a4 4 0 0 1 4-4h6a4 4 0 0 1 4 4v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6Z",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M5 10h14",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M15 7v6",
    "className": "icon-m-buzz"
   }
  ]
 ],
 "thermometer": [
  [
   "path",
   {
    "d": "M14 4v10.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0Z",
    "className": "icon-m-buzz"
   }
  ]
 ],
 "timer": [
  [
   "line",
   {
    "x1": "10",
    "x2": "14",
    "y1": "2",
    "y2": "2"
   }
  ],
  [
   "line",
   {
    "x1": "12",
    "x2": "15",
    "y1": "14",
    "y2": "11",
    "className": "icon-m-tick"
   }
  ],
  [
   "circle",
   {
    "cx": "12",
    "cy": "14",
    "r": "8"
   }
  ]
 ],
 "hourglass": [
  [
   "path",
   {
    "d": "M5 22h14",
    "className": "icon-m-flip"
   }
  ],
  [
   "path",
   {
    "d": "M5 2h14",
    "className": "icon-m-flip"
   }
  ],
  [
   "path",
   {
    "d": "M17 22v-4.172a2 2 0 0 0-.586-1.414L12 12l-4.414 4.414A2 2 0 0 0 7 17.828V22",
    "className": "icon-m-flip"
   }
  ],
  [
   "path",
   {
    "d": "M7 2v4.172a2 2 0 0 0 .586 1.414L12 12l4.414-4.414A2 2 0 0 0 17 6.172V2",
    "className": "icon-m-flip"
   }
  ]
 ],
 "droplets": [
  [
   "path",
   {
    "d": "M7 16.3c2.2 0 4-1.83 4-4.05 0-1.16-.57-2.26-1.71-3.19S7.29 6.75 7 5.3c-.29 1.45-1.14 2.84-2.29 3.76S3 11.1 3 12.25c0 2.22 1.8 4.05 4 4.05z",
    "className": "icon-m-drip"
   }
  ],
  [
   "path",
   {
    "d": "M12.56 6.6A10.97 10.97 0 0 0 14 3.02c.5 2.5 2 4.9 4 6.5s3 3.5 3 5.5a6.98 6.98 0 0 1-11.91 4.97",
    "className": "icon-m-drip"
   }
  ]
 ],
 "gift": [
  [
   "path",
   {
    "d": "M12 7v14"
   }
  ],
  [
   "path",
   {
    "d": "M20 11v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-8"
   }
  ],
  [
   "path",
   {
    "d": "M7.5 7a1 1 0 0 1 0-5A4.8 8 0 0 1 12 7a4.8 8 0 0 1 4.5-5 1 1 0 0 1 0 5",
    "className": "icon-m-lift"
   }
  ],
  [
   "rect",
   {
    "x": "3",
    "y": "7",
    "width": "18",
    "height": "4",
    "rx": "1",
    "className": "icon-m-lift"
   }
  ]
 ],
 "ham": [
  [
   "path",
   {
    "d": "M13.144 21.144A7.274 10.445 45 1 0 2.856 10.856",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M13.144 21.144A7.274 4.365 45 0 0 2.856 10.856a7.274 4.365 45 0 0 10.288 10.288",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M16.565 10.435 18.6 8.4a2.501 2.501 0 1 0 1.65-4.65 2.5 2.5 0 1 0-4.66 1.66l-2.024 2.025",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "m8.5 16.5-1-1",
    "className": "icon-m-rock"
   }
  ]
 ],
 "fish": [
  [
   "path",
   {
    "d": "M6.5 12c.94-3.46 4.94-6 8.5-6 3.56 0 6.06 2.54 7 6-.94 3.47-3.44 6-7 6s-7.56-2.53-8.5-6Z",
    "className": "icon-m-swim"
   }
  ],
  [
   "path",
   {
    "d": "M18 12v.5",
    "className": "icon-m-swim"
   }
  ],
  [
   "path",
   {
    "d": "M16 17.93a9.77 9.77 0 0 1 0-11.86",
    "className": "icon-m-swim"
   }
  ],
  [
   "path",
   {
    "d": "M7 10.67C7 8 5.58 5.97 2.73 5.5c-1 1.5-1 5 .23 6.5-1.24 1.5-1.24 5-.23 6.5C5.58 18.03 7 16 7 13.33",
    "className": "icon-m-swim"
   }
  ],
  [
   "path",
   {
    "d": "M10.46 7.26C10.2 5.88 9.17 4.24 8 3h5.8a2 2 0 0 1 1.98 1.67l.23 1.4",
    "className": "icon-m-swim"
   }
  ],
  [
   "path",
   {
    "d": "m16.01 17.93-.23 1.4A2 2 0 0 1 13.8 21H9.5a5.96 5.96 0 0 0 1.49-3.98",
    "className": "icon-m-swim"
   }
  ]
 ],
 "egg-fried": [
  [
   "circle",
   {
    "cx": "11.5",
    "cy": "12.5",
    "r": "3.5",
    "className": "icon-m-pulse"
   }
  ],
  [
   "path",
   {
    "d": "M3 8c0-3.5 2.5-6 6.5-6 5 0 4.83 3 7.5 5s5 2 5 6c0 4.5-2.5 6.5-7 6.5-2.5 0-2.5 2.5-6 2.5s-7-2-7-5.5c0-3 1.5-3 1.5-5C3.5 10 3 9 3 8Z"
   }
  ]
 ],
 "candy-cane": [
  [
   "path",
   {
    "d": "m10.8 5 2.111 4.223",
    "className": "icon-m-swing"
   }
  ],
  [
   "path",
   {
    "d": "M17.75 7 15 2.1",
    "className": "icon-m-swing"
   }
  ],
  [
   "path",
   {
    "d": "m4.874 14.647 2.12 4.24",
    "className": "icon-m-swing"
   }
  ],
  [
   "path",
   {
    "d": "M5.7 21a2 2 0 0 1-3.5-2l8.6-14a6 6 0 0 1 10.4 6 2 2 0 1 1-3.464-2 2 2 0 1 0-3.464-2z",
    "className": "icon-m-swing"
   }
  ],
  [
   "path",
   {
    "d": "m7.906 9.712 2.005 4.411",
    "className": "icon-m-swing"
   }
  ]
 ],
 "milk-off": [
  [
   "path",
   {
    "d": "M8 2h8"
   }
  ],
  [
   "path",
   {
    "d": "M9 2v1.343M15 2v2.789a4 4 0 0 0 .672 2.219l.656.984a4 4 0 0 1 .672 2.22v1.131M7.8 7.8l-.128.192A4 4 0 0 0 7 10.212V20a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2v-3"
   }
  ],
  [
   "path",
   {
    "d": "M7 15a6.47 6.47 0 0 1 5 0 6.472 6.472 0 0 0 3.435.435"
   }
  ],
  [
   "line",
   {
    "x1": "2",
    "x2": "22",
    "y1": "2",
    "y2": "22",
    "className": "icon-m-blink"
   }
  ]
 ],
 "wheat-off": [
  [
   "path",
   {
    "d": "m2 22 10-10"
   }
  ],
  [
   "path",
   {
    "d": "m16 8-1.17 1.17"
   }
  ],
  [
   "path",
   {
    "d": "M3.47 12.53 5 11l1.53 1.53a3.5 3.5 0 0 1 0 4.94L5 19l-1.53-1.53a3.5 3.5 0 0 1 0-4.94Z"
   }
  ],
  [
   "path",
   {
    "d": "m8 8-.53.53a3.5 3.5 0 0 0 0 4.94L9 15l1.53-1.53c.55-.55.88-1.25.98-1.97"
   }
  ],
  [
   "path",
   {
    "d": "M10.91 5.26c.15-.26.34-.51.56-.73L13 3l1.53 1.53a3.5 3.5 0 0 1 .28 4.62"
   }
  ],
  [
   "path",
   {
    "d": "M20 2h2v2a4 4 0 0 1-4 4h-2V6a4 4 0 0 1 4-4Z"
   }
  ],
  [
   "path",
   {
    "d": "M11.47 17.47 13 19l-1.53 1.53a3.5 3.5 0 0 1-4.94 0L5 19l1.53-1.53a3.5 3.5 0 0 1 4.94 0Z"
   }
  ],
  [
   "path",
   {
    "d": "m16 16-.53.53a3.5 3.5 0 0 1-4.94 0L9 15l1.53-1.53a3.49 3.49 0 0 1 1.97-.98"
   }
  ],
  [
   "path",
   {
    "d": "M18.74 13.09c.26-.15.51-.34.73-.56L21 11l-1.53-1.53a3.5 3.5 0 0 0-4.62-.28"
   }
  ],
  [
   "line",
   {
    "x1": "2",
    "x2": "22",
    "y1": "2",
    "y2": "22",
    "className": "icon-m-blink"
   }
  ]
 ],
 "vegan": [
  [
   "path",
   {
    "d": "M16 8q6 0 6-6-6 0-6 6",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M17.41 3.59a10 10 0 1 0 3 3"
   }
  ],
  [
   "path",
   {
    "d": "M2 2a26.6 26.6 0 0 1 10 20c.9-6.82 1.5-9.5 4-14"
   }
  ]
 ],
 "wine": [
  [
   "path",
   {
    "d": "M8 22h8",
    "className": "icon-m-toast"
   }
  ],
  [
   "path",
   {
    "d": "M7 10h10",
    "className": "icon-m-toast"
   }
  ],
  [
   "path",
   {
    "d": "M12 15v7",
    "className": "icon-m-toast"
   }
  ],
  [
   "path",
   {
    "d": "M12 15a5 5 0 0 0 5-5c0-2-.5-4-2-8H9c-1.5 4-2 6-2 8a5 5 0 0 0 5 5Z",
    "className": "icon-m-toast"
   }
  ]
 ],
 "beer": [
  [
   "path",
   {
    "d": "M17 11h1a3 3 0 0 1 0 6h-1"
   }
  ],
  [
   "path",
   {
    "d": "M9 12v6"
   }
  ],
  [
   "path",
   {
    "d": "M13 12v6"
   }
  ],
  [
   "path",
   {
    "d": "M14 7.5c-1 0-1.44.5-3 .5s-2-.5-3-.5-1.72.5-2.5.5a2.5 2.5 0 0 1 0-5c.78 0 1.57.5 2.5.5S9.44 2 11 2s2 1.5 3 1.5 1.72-.5 2.5-.5a2.5 2.5 0 0 1 0 5c-.78 0-1.5-.5-2.5-.5Z",
    "className": "icon-m-jiggle"
   }
  ],
  [
   "path",
   {
    "d": "M5 8v12a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V8"
   }
  ]
 ],
 "martini": [
  [
   "path",
   {
    "d": "M12 12 4.207 4.207A.707.707 0 0 1 4.707 3h14.586a.707.707 0 0 1 .5 1.207z",
    "className": "icon-m-toast"
   }
  ],
  [
   "path",
   {
    "d": "M12 12v10",
    "className": "icon-m-toast"
   }
  ],
  [
   "path",
   {
    "d": "M7 22h10",
    "className": "icon-m-toast"
   }
  ]
 ],
 "scissors": [
  [
   "circle",
   {
    "cx": "6",
    "cy": "6",
    "r": "3",
    "className": "icon-m-snip-a"
   }
  ],
  [
   "path",
   {
    "d": "M8.12 8.12 12 12",
    "className": "icon-m-snip-a"
   }
  ],
  [
   "path",
   {
    "d": "M20 4 8.12 15.88",
    "className": "icon-m-snip-b"
   }
  ],
  [
   "circle",
   {
    "cx": "6",
    "cy": "18",
    "r": "3",
    "className": "icon-m-snip-b"
   }
  ],
  [
   "path",
   {
    "d": "M14.8 14.8 20 20",
    "className": "icon-m-snip-a"
   }
  ]
 ],
 "paintbrush": [
  [
   "path",
   {
    "d": "m14.622 17.897-10.68-2.913",
    "className": "icon-m-swing"
   }
  ],
  [
   "path",
   {
    "d": "M18.376 2.622a1 1 0 1 1 3.002 3.002L17.36 9.643a.5.5 0 0 0 0 .707l.944.944a2.41 2.41 0 0 1 0 3.408l-.944.944a.5.5 0 0 1-.707 0L8.354 7.348a.5.5 0 0 1 0-.707l.944-.944a2.41 2.41 0 0 1 3.408 0l.944.944a.5.5 0 0 0 .707 0z",
    "className": "icon-m-swing"
   }
  ],
  [
   "path",
   {
    "d": "M9 8c-1.804 2.71-3.97 3.46-6.583 3.948a.507.507 0 0 0-.302.819l7.32 8.883a1 1 0 0 0 1.185.204C12.735 20.405 16 16.792 16 15",
    "className": "icon-m-swing"
   }
  ]
 ],
 "ruler": [
  [
   "path",
   {
    "d": "M21.3 15.3a2.4 2.4 0 0 1 0 3.4l-2.6 2.6a2.4 2.4 0 0 1-3.4 0L2.7 8.7a2.41 2.41 0 0 1 0-3.4l2.6-2.6a2.41 2.41 0 0 1 3.4 0Z",
    "className": "icon-m-slide"
   }
  ],
  [
   "path",
   {
    "d": "m14.5 12.5 2-2",
    "className": "icon-m-slide"
   }
  ],
  [
   "path",
   {
    "d": "m11.5 9.5 2-2",
    "className": "icon-m-slide"
   }
  ],
  [
   "path",
   {
    "d": "m8.5 6.5 2-2",
    "className": "icon-m-slide"
   }
  ],
  [
   "path",
   {
    "d": "m17.5 15.5 2-2",
    "className": "icon-m-slide"
   }
  ]
 ],
 "thermometer-snowflake": [
  [
   "path",
   {
    "d": "m10 20-1.25-2.5L6 18",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "M10 4 8.75 6.5 6 6",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "M10.585 15H10"
   }
  ],
  [
   "path",
   {
    "d": "M2 12h6.5L10 9",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "M20 14.54a4 4 0 1 1-4 0V4a2 2 0 0 1 4 0z"
   }
  ],
  [
   "path",
   {
    "d": "m4 10 1.5 2L4 14",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "m7 21 3-6-1.5-3",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "m7 3 3 6h2",
    "className": "icon-m-blink"
   }
  ]
 ],
 "tag": [
  [
   "path",
   {
    "d": "M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z",
    "className": "icon-m-swing-tag"
   }
  ],
  [
   "circle",
   {
    "cx": "7.5",
    "cy": "7.5",
    "r": ".5",
    "fill": "currentColor",
    "className": "icon-m-swing-tag"
   }
  ]
 ],
 "receipt-euro": [
  [
   "path",
   {
    "d": "M15.828 14.829a4 4 0 0 1-5.656 0 4 4 0 0 1 0-5.657 4 4 0 0 1 5.656 0",
    "className": "icon-m-print"
   }
  ],
  [
   "path",
   {
    "d": "M4 3a1 1 0 0 1 1-1 1.3 1.3 0 0 1 .7.2l.933.6a1.3 1.3 0 0 0 1.4 0l.934-.6a1.3 1.3 0 0 1 1.4 0l.933.6a1.3 1.3 0 0 0 1.4 0l.933-.6a1.3 1.3 0 0 1 1.4 0l.934.6a1.3 1.3 0 0 0 1.4 0l.933-.6A1.3 1.3 0 0 1 19 2a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1 1.3 1.3 0 0 1-.7-.2l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.934.6a1.3 1.3 0 0 1-1.4 0l-.933-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-1.4 0l-.934-.6a1.3 1.3 0 0 0-1.4 0l-.933.6a1.3 1.3 0 0 1-.7.2 1 1 0 0 1-1-1z",
    "className": "icon-m-print"
   }
  ],
  [
   "path",
   {
    "d": "M8 12h5",
    "className": "icon-m-print"
   }
  ]
 ],
 "package-open": [
  [
   "path",
   {
    "d": "M12 22v-9"
   }
  ],
  [
   "path",
   {
    "d": "M15.17 2.21a1.67 1.67 0 0 1 1.63 0L21 4.57a1.93 1.93 0 0 1 0 3.36L8.82 14.79a1.655 1.655 0 0 1-1.64 0L3 12.43a1.93 1.93 0 0 1 0-3.36z",
    "className": "icon-m-lift"
   }
  ],
  [
   "path",
   {
    "d": "M20 13v3.87a2.06 2.06 0 0 1-1.11 1.83l-6 3.08a1.93 1.93 0 0 1-1.78 0l-6-3.08A2.06 2.06 0 0 1 4 16.87V13"
   }
  ],
  [
   "path",
   {
    "d": "M21 12.43a1.93 1.93 0 0 0 0-3.36L8.83 2.2a1.64 1.64 0 0 0-1.63 0L3 4.57a1.93 1.93 0 0 0 0 3.36l12.18 6.86a1.636 1.636 0 0 0 1.63 0z",
    "className": "icon-m-lift"
   }
  ]
 ],
 "coins": [
  [
   "path",
   {
    "d": "M13.744 17.736a6 6 0 1 1-7.48-7.48"
   }
  ],
  [
   "path",
   {
    "d": "M15 6h1v4",
    "className": "icon-m-beat"
   }
  ],
  [
   "path",
   {
    "d": "m6.134 14.768.866-.5 2 3.464"
   }
  ],
  [
   "circle",
   {
    "cx": "16",
    "cy": "8",
    "r": "6",
    "className": "icon-m-beat"
   }
  ]
 ],
 "sticker": [
  [
   "path",
   {
    "d": "M21 9a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 15 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2z"
   }
  ],
  [
   "path",
   {
    "d": "M15 3v5a1 1 0 0 0 1 1h5"
   }
  ],
  [
   "path",
   {
    "d": "M8 13h.01",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "M16 13h.01",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "M10 16s.8 1 2 1c1.3 0 2-1 2-1"
   }
  ]
 ],
 "party-popper": [
  [
   "path",
   {
    "d": "M5.8 11.3 2 22l10.7-3.79"
   }
  ],
  [
   "path",
   {
    "d": "M4 3h.01",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "M22 8h.01",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "M15 2h.01",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "M22 20h.01",
    "className": "icon-m-blink"
   }
  ],
  [
   "path",
   {
    "d": "m22 2-2.24.75a2.9 2.9 0 0 0-1.96 3.12c.1.86-.57 1.63-1.45 1.63h-.38c-.86 0-1.6.6-1.76 1.44L14 10"
   }
  ],
  [
   "path",
   {
    "d": "m22 13-.82-.33c-.86-.34-1.82.2-1.98 1.11c-.11.7-.72 1.22-1.43 1.22H17"
   }
  ],
  [
   "path",
   {
    "d": "m11 2 .33.82c.34.86-.2 1.82-1.11 1.98C9.52 4.9 9 5.52 9 6.23V7"
   }
  ],
  [
   "path",
   {
    "d": "M11 13c1.93 1.93 2.83 4.17 2 5-.83.83-3.07-.07-5-2-1.93-1.93-2.83-4.17-2-5 .83-.83 3.07.07 5 2Z"
   }
  ]
 ],
 "heart": [
  [
   "path",
   {
    "d": "M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5",
    "className": "icon-m-pulse"
   }
  ]
 ],
 "star": [
  [
   "path",
   {
    "d": "M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z",
    "className": "icon-m-turn72"
   }
  ]
 ],
 "sun": [
  [
   "circle",
   {
    "cx": "12",
    "cy": "12",
    "r": "4",
    "className": "icon-m-turn45"
   }
  ],
  [
   "path",
   {
    "d": "M12 2v2",
    "className": "icon-m-turn45"
   }
  ],
  [
   "path",
   {
    "d": "M12 20v2",
    "className": "icon-m-turn45"
   }
  ],
  [
   "path",
   {
    "d": "m4.93 4.93 1.41 1.41",
    "className": "icon-m-turn45"
   }
  ],
  [
   "path",
   {
    "d": "m17.66 17.66 1.41 1.41",
    "className": "icon-m-turn45"
   }
  ],
  [
   "path",
   {
    "d": "M2 12h2",
    "className": "icon-m-turn45"
   }
  ],
  [
   "path",
   {
    "d": "M20 12h2",
    "className": "icon-m-turn45"
   }
  ],
  [
   "path",
   {
    "d": "m6.34 17.66-1.41 1.41",
    "className": "icon-m-turn45"
   }
  ],
  [
   "path",
   {
    "d": "m19.07 4.93-1.41 1.41",
    "className": "icon-m-turn45"
   }
  ]
 ],
 "flower-2": [
  [
   "path",
   {
    "d": "M12 5a3 3 0 1 1 3 3m-3-3a3 3 0 1 0-3 3m3-3v1M9 8a3 3 0 1 0 3 3M9 8h1m5 0a3 3 0 1 1-3 3m3-3h-1m-2 3v-1",
    "className": "icon-m-spin"
   }
  ],
  [
   "circle",
   {
    "cx": "12",
    "cy": "8",
    "r": "2",
    "className": "icon-m-spin"
   }
  ],
  [
   "path",
   {
    "d": "M12 10v12"
   }
  ],
  [
   "path",
   {
    "d": "M12 22c4.2 0 7-1.667 7-5-4.2 0-7 1.667-7 5Z",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M12 22c-4.2 0-7-1.667-7-5 4.2 0 7 1.667 7 5Z",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "shrimp": [
  [
   "path",
   {
    "d": "M10 2a3.28 3.28 0 003.227 1.798l6.17-.561A1 1 0 1119.614 8H8.5a6.44 6.44 0 00-5.63 9.75A6.5 6.5 0 008.5 21c1.38 0 2-.5 2.5-1",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M10 8a8.5 8.5 0 000 8",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M11 22c-.5-.5-1.12-1-2.5-1a1 1 0 010-5H12a7 7 0 007-7V8",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M13 12h.01",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M8 16c-2 0-4.5-4-4-6",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "shell": [
  [
   "path",
   {
    "d": "M14 11a2 2 0 1 1-4 0 4 4 0 0 1 8 0 6 6 0 0 1-12 0 8 8 0 0 1 16 0 10 10 0 1 1-20 0 11.93 11.93 0 0 1 2.42-7.22 2 2 0 1 1 3.16 2.44",
    "className": "icon-m-rock"
   }
  ]
 ],
 "tartelette": [
  [
   "path",
   {
    "d": "M3 13h18l-1.7 6.3a1 1 0 0 1-1 .7H5.7a1 1 0 0 1-1-.7z"
   }
  ],
  [
   "path",
   {
    "d": "M8 13.5l.4 6M12 13.5v6M16 13.5l-.4 6"
   }
  ],
  [
   "path",
   {
    "d": "M6.5 13c0-3 2.6-5 5.5-6 2.9 1 5.5 3 5.5 6",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M12 7c0-1.6.8-2.8 2.2-3.5",
    "className": "icon-m-squish"
   }
  ]
 ],
 "tarte": [
  [
   "circle",
   {
    "cx": 12,
    "cy": 12,
    "r": 9
   }
  ],
  [
   "circle",
   {
    "cx": 12,
    "cy": 12,
    "r": 6
   }
  ],
  [
   "path",
   {
    "d": "M12 6c1.6 1.2 2.4 3.6 0 6M18 12c-1.2 1.6-3.6 2.4-6 0M12 18c-1.6-1.2-2.4-3.6 0-6M6 12c1.2-1.6 3.6-2.4 6 0",
    "className": "icon-m-spin"
   }
  ]
 ],
 "flan": [
  [
   "path",
   {
    "d": "M3 11L18 6l3 3",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M3 11l18-2v8H3z",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M3 14.3h18",
    "className": "icon-m-squish"
   }
  ]
 ],
 "eclair": [
  [
   "path",
   {
    "d": "M6.5 8h11a4.5 4.5 0 0 1 0 9h-11a4.5 4.5 0 0 1 0-9z"
   }
  ],
  [
   "path",
   {
    "d": "M3.5 11.3c2 1.2 4.3-1 8.5 0s6.5 1.2 8.5 0",
    "className": "icon-m-sift"
   }
  ]
 ],
 "chou": [
  [
   "path",
   {
    "d": "M4.5 18h15"
   }
  ],
  [
   "path",
   {
    "d": "M5.5 18a3.5 3.5 0 0 1 .6-6.3A6 6 0 0 1 17.9 11.7 3.5 3.5 0 0 1 18.5 18",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M10 9.5h.01M14 9h.01M12 12h.01M8.5 13h.01M15.5 13h.01",
    "className": "icon-m-sprinkle"
   }
  ]
 ],
 "paris-brest": [
  [
   "ellipse",
   {
    "cx": 12,
    "cy": 13,
    "rx": 9,
    "ry": 5
   }
  ],
  [
   "ellipse",
   {
    "cx": 12,
    "cy": 12.6,
    "rx": 3.6,
    "ry": 1.6,
    "className": "icon-m-heat"
   }
  ],
  [
   "path",
   {
    "d": "M6.5 11l1.2-.6M16.3 10.4l1.2.6M11.2 8.6h1.6",
    "className": "icon-m-sprinkle"
   }
  ]
 ],
 "macaron": [
  [
   "path",
   {
    "d": "M4 10.2a8 3.8 0 0 1 16 0z",
    "className": "icon-m-lift"
   }
  ],
  [
   "path",
   {
    "d": "M4 13.8a8 3.8 0 0 0 16 0z"
   }
  ],
  [
   "path",
   {
    "d": "M5.5 12h13"
   }
  ]
 ],
 "madeleine": [
  [
   "path",
   {
    "d": "M12 20c-5 0-9-4.5-9-9a9 7 0 0 1 18 0c0 4.5-4 9-9 9z",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M12 19.5L7.5 6M12 19.5V4.5M12 19.5L16.5 6",
    "className": "icon-m-rock"
   }
  ]
 ],
 "financier": [
  [
   "path",
   {
    "d": "M3.5 15l2.2-6h12.6l2.2 6z",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M3.5 15v3.5h17V15",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M9 11.3l1.6.5M13.6 11l1.6.5",
    "className": "icon-m-sprinkle"
   }
  ]
 ],
 "meringue": [
  [
   "path",
   {
    "d": "M4 19h16"
   }
  ],
  [
   "path",
   {
    "d": "M5 19c0-2.4 3-4 7-4s7 1.6 7 4"
   }
  ],
  [
   "path",
   {
    "d": "M7.5 15.4c0-2 2-3.4 4.5-3.4s4.5 1.4 4.5 3.4"
   }
  ],
  [
   "path",
   {
    "d": "M9.8 12.1c.2-2.2 1.2-4.6 3.2-7.1-.3 2.5.6 4.6 1.4 7",
    "className": "icon-m-peak"
   }
  ]
 ],
 "entremets": [
  [
   "ellipse",
   {
    "cx": 12,
    "cy": 8,
    "rx": 8,
    "ry": 2.5,
    "className": "icon-m-lift"
   }
  ],
  [
   "path",
   {
    "d": "M4 8v9.5c0 1.4 3.6 2.5 8 2.5s8-1.1 8-2.5V8"
   }
  ],
  [
   "path",
   {
    "d": "M4 13c0 1.4 3.6 2.5 8 2.5s8-1.1 8-2.5"
   }
  ],
  [
   "path",
   {
    "d": "M9 8h.01M12 7.4h.01M15 8h.01",
    "className": "icon-m-sprinkle"
   }
  ]
 ],
 "sable": [
  [
   "path",
   {
    "d": "M20 12Q21.27 14.48 18.93 16Q18.79 18.79 16 18.93Q14.48 21.27 12 20Q9.52 21.27 8 18.93Q5.21 18.79 5.07 16Q2.73 14.48 4 12Q2.73 9.52 5.07 8Q5.21 5.21 8 5.07Q9.52 2.73 12 4Q14.48 2.73 16 5.07Q18.79 5.21 18.93 8Q21.27 9.52 20 12z",
    "className": "icon-m-spin"
   }
  ],
  [
   "circle",
   {
    "cx": 12,
    "cy": 12,
    "r": 4.8,
    "className": "icon-m-heat"
   }
  ]
 ],
 "cake": [
  [
   "path",
   {
    "d": "M3 11h18v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"
   }
  ],
  [
   "path",
   {
    "d": "M3 11c0-2 2-4 4-4 1-2 3-3 5-3s4 1 5 3c2 0 4 2 4 4",
    "className": "icon-m-lift"
   }
  ],
  [
   "path",
   {
    "d": "M9 8.5c1 1 2 1.5 3 1.5s2-.5 3-1.5",
    "className": "icon-m-lift"
   }
  ]
 ],
 "citron": [
  [
   "path",
   {
    "d": "M5.4 18.6c-2-2-2.2-6 1-9.5S15.8 4 18.6 5.4c.8-.6 1.6-.7 2-.3s.3 1.2-.3 2c1.4 2.6-.5 7.5-4 10.6s-8 3.3-10.6 1.5c-.8.6-1.6.7-2 .3s-.3-1.2.3-2z",
    "className": "icon-m-spin-v"
   }
  ],
  [
   "path",
   {
    "d": "M9 13.5c.6-2 2-3.6 4-4.3",
    "className": "icon-m-spin-v"
   }
  ]
 ],
 "citron-tranche": [
  [
   "path",
   {
    "d": "M3 11a9 9 0 0 0 18 0z",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M5.6 11a6.4 6.4 0 0 0 12.8 0",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M12 11v6.4M12 11l-4.5 4.5M12 11l4.5 4.5",
    "className": "icon-m-rock"
   }
  ]
 ],
 "fraise": [
  [
   "path",
   {
    "d": "M12 21c-4 0-7-5.2-7-9 0-2.5 2-4 4-4 1 0 2 .4 3 .4s2-.4 3-.4c2 0 4 1.5 4 4 0 3.8-3 9-7 9z"
   }
  ],
  [
   "path",
   {
    "d": "M9 5.5c1.1.3 2 1 3 2.5 1-1.5 1.9-2.2 3-2.5M12 8V3",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M9.5 12h.01M14.5 12h.01M12 15h.01M10 17.5h.01M14 17.5h.01",
    "className": "icon-m-sprinkle"
   }
  ]
 ],
 "framboise": [
  [
   "circle",
   {
    "cx": 9.7,
    "cy": 9.6,
    "r": 2.3,
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": 14.3,
    "cy": 9.6,
    "r": 2.3,
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": 7.4,
    "cy": 13.8,
    "r": 2.3,
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": 12,
    "cy": 13.8,
    "r": 2.3,
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": 16.6,
    "cy": 13.8,
    "r": 2.3,
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": 9.7,
    "cy": 18,
    "r": 2.3,
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": 14.3,
    "cy": 18,
    "r": 2.3,
    "className": "icon-m-heat"
   }
  ],
  [
   "path",
   {
    "d": "M9.5 4.5L12 6.5l2.5-2M12 6.5V2.5",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "peche": [
  [
   "path",
   {
    "d": "M12 7.5c-4 0-7 3-7 6.8S8 21 12 21s7-2.9 7-6.7-3-6.8-7-6.8z",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M12 7.5c-1.5 3-1.5 9 0 13.5",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M12 7.5c0-2 .9-3.5 2.6-4.5",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M13.6 5.2c1.5-1.6 3.7-1.7 5.2-.6-1.5 1.6-3.7 1.7-5.2.6z",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "pistache": [
  [
   "path",
   {
    "d": "M12 3.5c4 0 7 3.8 7 8.5s-3 8.5-7 8.5-7-3.8-7-8.5 3-8.5 7-8.5z"
   }
  ],
  [
   "path",
   {
    "d": "M12 7c2 0 3.4 2.3 3.4 5S14 17 12 17s-3.4-2.3-3.4-5S10 7 12 7z",
    "className": "icon-m-heat"
   }
  ]
 ],
 "amande": [
  [
   "path",
   {
    "d": "M12 3c3.6 2.5 6 7 6 11a6 6 0 0 1-12 0c0-4 2.4-8.5 6-11z",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M12 7.5c-1.4 3-1.9 6-1.4 9.5",
    "className": "icon-m-rock"
   }
  ]
 ],
 "vanille": [
  [
   "path",
   {
    "d": "M4.5 20.5C8 14 13 8.5 19.6 4.4",
    "className": "icon-m-swing"
   }
  ],
  [
   "path",
   {
    "d": "M6.6 21.4c5-3.8 9.8-9 13.6-15",
    "className": "icon-m-swing"
   }
  ],
  [
   "path",
   {
    "d": "M4.5 20.5l2.1.9",
    "className": "icon-m-swing"
   }
  ],
  [
   "path",
   {
    "d": "M19.6 4.4l.6 2c.6-1.2 1.3-2 2-2.4",
    "className": "icon-m-swing"
   }
  ],
  [
   "path",
   {
    "d": "M10 15.5h.01M13 12.5h.01M16 9.5h.01",
    "className": "icon-m-swing"
   }
  ]
 ],
 "cannelle": [
  [
   "path",
   {
    "d": "M4.6 16.6l9-9a2.1 2.1 0 0 1 3 3l-9 9a2.1 2.1 0 0 1-3-3z",
    "className": "icon-m-roll"
   }
  ],
  [
   "path",
   {
    "d": "M14.6 9.4a.9.9 0 0 0 1.2 1.2",
    "className": "icon-m-roll"
   }
  ],
  [
   "path",
   {
    "d": "M8 6.5l3-3M17.5 16l3-3",
    "className": "icon-m-roll"
   }
  ]
 ],
 "chocolat": [
  [
   "path",
   {
    "d": "M5 3h10a2 2 0 0 0 2 2 2 2 0 0 0 2 2v14H5z",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M5 9h14M5 15h14M12 3v18",
    "className": "icon-m-rock"
   }
  ]
 ],
 "beurre": [
  [
   "path",
   {
    "d": "M3 10h14v8H3z",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M3 10l4-4h14l-4 4",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M21 6v8l-4 4",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M6.5 14h7",
    "className": "icon-m-squish"
   }
  ]
 ],
 "farine": [
  [
   "path",
   {
    "d": "M6 8h12l1 12a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1z",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M6 8c0-2 1-4 2.5-4h7C17 4 18 6 18 8",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M9 4.5l1 3.5M15 4.5l-1 3.5",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M12 12v6.5M12 14.2l-2-1.5M12 14.2l2-1.5M12 16.8l-2-1.5M12 16.8l2-1.5",
    "className": "icon-m-heat"
   }
  ]
 ],
 "sucre": [
  [
   "path",
   {
    "d": "M3 13l5-2.5 5 2.5v5.5L8 21l-5-2.5z"
   }
  ],
  [
   "path",
   {
    "d": "M3 13l5 2.5 5-2.5M8 15.5V21"
   }
  ],
  [
   "path",
   {
    "d": "M12 5.5l4-2 4 2V10l-4 2-4-2z",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M12 5.5l4 2 4-2M16 7.5V12",
    "className": "icon-m-hop"
   }
  ]
 ],
 "creme": [
  [
   "path",
   {
    "d": "M6 11h12v8a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2z"
   }
  ],
  [
   "path",
   {
    "d": "M5 11h14"
   }
  ],
  [
   "path",
   {
    "d": "M7 11c0-2 1.8-3 3.4-3 .3-1.7 1.4-3 3.1-4 0 1.6.8 2.6 1.8 3.1 1.6.5 2.7 2 2.7 3.9",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "miel": [
  [
   "path",
   {
    "d": "M6 9h12v9a3 3 0 0 1-3 3H9a3 3 0 0 1-3-3z"
   }
  ],
  [
   "path",
   {
    "d": "M5 9h14M8 9V6h8v3"
   }
  ],
  [
   "path",
   {
    "d": "M10 9v3a1 1 0 0 0 2 0v-1.2",
    "className": "icon-m-drip"
   }
  ]
 ],
 "confiture": [
  [
   "path",
   {
    "d": "M7 10h10v9a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2z"
   }
  ],
  [
   "path",
   {
    "d": "M6 10l1.2-4h9.6L18 10z",
    "className": "icon-m-lid"
   }
  ],
  [
   "path",
   {
    "d": "M7.5 7.4h9",
    "className": "icon-m-lid"
   }
  ],
  [
   "circle",
   {
    "cx": 12,
    "cy": 15,
    "r": 2
   }
  ]
 ],
 "gelatine": [
  [
   "rect",
   {
    "x": 4,
    "y": 4,
    "width": 16,
    "height": 16,
    "rx": 1.5,
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M4 12l8-8M4 20L20 4M12 20l8-8",
    "className": "icon-m-squish"
   }
  ]
 ],
 "the": [
  [
   "path",
   {
    "d": "M12 21v-8"
   }
  ],
  [
   "path",
   {
    "d": "M12 13C8 13 5 10 5 5c4 0 7 3 7 8z",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M12 15.5c3.5 0 6-2.5 6-6.5-3.5 0-6 2.5-6 6.5z",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "theiere": [
  [
   "path",
   {
    "d": "M5 12h14v1a7 7 0 0 1-14 0z",
    "className": "icon-m-pour"
   }
  ],
  [
   "path",
   {
    "d": "M8.5 12a3.5 2.2 0 0 1 7 0",
    "className": "icon-m-pour"
   }
  ],
  [
   "path",
   {
    "d": "M12 7.6V6.5",
    "className": "icon-m-pour"
   }
  ],
  [
   "path",
   {
    "d": "M5.2 14.5L2.5 11",
    "className": "icon-m-pour"
   }
  ],
  [
   "path",
   {
    "d": "M18.8 12.5a2.4 2.4 0 0 1 .7 4.6",
    "className": "icon-m-pour"
   }
  ]
 ],
 "tasse-the": [
  [
   "path",
   {
    "d": "M4 9h13v5a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5z"
   }
  ],
  [
   "path",
   {
    "d": "M17 10h1.5a2.5 2.5 0 0 1 0 5H17"
   }
  ],
  [
   "path",
   {
    "d": "M3 21.5h15"
   }
  ],
  [
   "path",
   {
    "d": "M8.5 3.5c0 1.3 1 1.5 1 3M12.5 3.5c0 1.3 1 1.5 1 3",
    "className": "icon-m-steam"
   }
  ],
  [
   "path",
   {
    "d": "M8.6 15.5c0-2 1.5-3 3.5-3 0 2-1.5 3-3.5 3z"
   }
  ]
 ],
 "fouet": [
  [
   "path",
   {
    "d": "M12 22v-6.5"
   }
  ],
  [
   "path",
   {
    "d": "M12 15.5c-3 0-5-4-5-8a5 5 0 0 1 10 0c0 4-2 8-5 8z",
    "className": "icon-m-whisk"
   }
  ],
  [
   "path",
   {
    "d": "M12 15.5c-1.2 0-2-3.5-2-8 0-3 .9-5 2-5s2 2 2 5c0 4.5-.8 8-2 8z",
    "className": "icon-m-whisk"
   }
  ]
 ],
 "rouleau": [
  [
   "path",
   {
    "d": "M7.6 13.4l5.8-5.8a2.1 2.1 0 0 1 3 3l-5.8 5.8a2.1 2.1 0 0 1-3-3z",
    "className": "icon-m-roll"
   }
  ],
  [
   "path",
   {
    "d": "M7.6 16.4l-4.1 4.1M16.4 7.6l4.1-4.1",
    "className": "icon-m-roll"
   }
  ]
 ],
 "poche": [
  [
   "path",
   {
    "d": "M3.5 4.5C7 3 14 5 17.5 9.5L12 15C7.5 12 4.5 8 3.5 4.5z",
    "className": "icon-m-squeeze"
   }
  ],
  [
   "path",
   {
    "d": "M15.2 12.4l3.4 3.4-2.8 2.8-3.4-3.4",
    "className": "icon-m-squeeze"
   }
  ],
  [
   "path",
   {
    "d": "M18.2 18.2l2.3 2.3"
   }
  ]
 ],
 "cercle": [
  [
   "ellipse",
   {
    "cx": 12,
    "cy": 10,
    "rx": 9,
    "ry": 4,
    "className": "icon-m-press-cut"
   }
  ],
  [
   "path",
   {
    "d": "M3 10v3.5c0 2.2 4 4 9 4s9-1.8 9-4V10",
    "className": "icon-m-press-cut"
   }
  ]
 ],
 "maryse": [
  [
   "path",
   {
    "d": "M12 2.5v7",
    "className": "icon-m-dangle"
   }
  ],
  [
   "path",
   {
    "d": "M10.8 2.5h2.4",
    "className": "icon-m-dangle"
   }
  ],
  [
   "path",
   {
    "d": "M7.5 9.5h9v7c0 2.6-2 4.5-4.5 4.5s-4.5-1.9-4.5-4.5z",
    "className": "icon-m-dangle"
   }
  ]
 ],
 "four": [
  [
   "rect",
   {
    "x": 3,
    "y": 3,
    "width": 18,
    "height": 18,
    "rx": 2
   }
  ],
  [
   "path",
   {
    "d": "M3 8h18"
   }
  ],
  [
   "path",
   {
    "d": "M7 5.5h.01M10 5.5h.01M13 5.5h.01",
    "className": "icon-m-blink"
   }
  ],
  [
   "rect",
   {
    "x": 6,
    "y": 11,
    "width": 12,
    "height": 7,
    "rx": 1,
    "className": "icon-m-heat"
   }
  ]
 ],
 "plaque-cuisson": [
  [
   "rect",
   {
    "x": 2.5,
    "y": 3.5,
    "width": 19,
    "height": 17,
    "rx": 2
   }
  ],
  [
   "circle",
   {
    "cx": 8,
    "cy": 9.5,
    "r": 3.5,
    "className": "icon-m-heat"
   }
  ],
  [
   "circle",
   {
    "cx": 16.5,
    "cy": 9.5,
    "r": 2.5,
    "className": "icon-m-heat-late"
   }
  ],
  [
   "path",
   {
    "d": "M2.5 16h19"
   }
  ],
  [
   "path",
   {
    "d": "M6.5 18.3h.01M9.5 18.3h.01M15 18.3h3.5"
   }
  ]
 ],
 "batteur": [
  [
   "path",
   {
    "d": "M5 4h11a4 4 0 0 1 4 4 3 3 0 0 1-3 3H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M7 7.5h4",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M9 11v3M15 11v3",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M9 14c-1.3 0-2.2 1.8-2.2 3.5S7.7 21 9 21s2.2-1.8 2.2-3.5S10.3 14 9 14z",
    "className": "icon-m-beat"
   }
  ],
  [
   "path",
   {
    "d": "M15 14c-1.3 0-2.2 1.8-2.2 3.5S13.7 21 15 21s2.2-1.8 2.2-3.5S16.3 14 15 14z",
    "className": "icon-m-beat-late"
   }
  ]
 ],
 "mixeur-plongeant": [
  [
   "rect",
   {
    "x": 9.5,
    "y": 2,
    "width": 5,
    "height": 10,
    "rx": 2.5,
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M12 5v2",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M12 12v6",
    "className": "icon-m-buzz"
   }
  ],
  [
   "path",
   {
    "d": "M7.5 21.5c0-2.2 2-3.5 4.5-3.5s4.5 1.3 4.5 3.5z",
    "className": "icon-m-buzz"
   }
  ]
 ],
 "robot-patissier": [
  [
   "path",
   {
    "d": "M8 3.5h8a4 4 0 0 1 4 4V9H9a3 3 0 0 1-3-3v-.5a2 2 0 0 1 2-2z"
   }
  ],
  [
   "path",
   {
    "d": "M17.5 9v11.5"
   }
  ],
  [
   "path",
   {
    "d": "M10 9v4",
    "className": "icon-m-stir"
   }
  ],
  [
   "path",
   {
    "d": "M4.5 13h11l-1.2 5a2 2 0 0 1-2 1.5H7.7a2 2 0 0 1-2-1.5z",
    "className": "icon-m-jiggle"
   }
  ],
  [
   "path",
   {
    "d": "M3 20.5h17"
   }
  ]
 ],
 "balance": [
  [
   "path",
   {
    "d": "M4 9.5h16",
    "className": "icon-m-press"
   }
  ],
  [
   "path",
   {
    "d": "M12 9.5V13",
    "className": "icon-m-press"
   }
  ],
  [
   "rect",
   {
    "x": 3,
    "y": 13,
    "width": 18,
    "height": 8,
    "rx": 2
   }
  ],
  [
   "rect",
   {
    "x": 8.5,
    "y": 15.5,
    "width": 7,
    "height": 3,
    "rx": 1,
    "className": "icon-m-blink"
   }
  ]
 ],
 "casserole": [
  [
   "path",
   {
    "d": "M2.5 9h14"
   }
  ],
  [
   "path",
   {
    "d": "M3.5 9v8a3 3 0 0 0 3 3h6a3 3 0 0 0 3-3V9"
   }
  ],
  [
   "path",
   {
    "d": "M15.5 11.5h6"
   }
  ],
  [
   "path",
   {
    "d": "M8 6.5c0-1 .8-1.5 1.5-1.5s1.5.5 1.5 1.5",
    "className": "icon-m-lid"
   }
  ]
 ],
 "cul-de-poule": [
  [
   "path",
   {
    "d": "M2.5 10h19",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M3.5 10a8.5 8.5 0 0 0 17 0",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M9.5 18.2l-.5 2.3h6l-.5-2.3",
    "className": "icon-m-rock"
   }
  ]
 ],
 "plaque-four": [
  [
   "path",
   {
    "d": "M2 15l3-6h14l3 6z"
   }
  ],
  [
   "path",
   {
    "d": "M2 15v2.5h20V15"
   }
  ],
  [
   "ellipse",
   {
    "cx": 8.5,
    "cy": 12,
    "rx": 1.8,
    "ry": 1,
    "className": "icon-m-hop"
   }
  ],
  [
   "ellipse",
   {
    "cx": 15.5,
    "cy": 12,
    "rx": 1.8,
    "ry": 1,
    "className": "icon-m-hop-late"
   }
  ]
 ],
 "tamis": [
  [
   "ellipse",
   {
    "cx": 12,
    "cy": 8.5,
    "rx": 9,
    "ry": 3,
    "className": "icon-m-sift"
   }
  ],
  [
   "path",
   {
    "d": "M3 8.5V11c0 1.7 4 3 9 3s9-1.3 9-3V8.5",
    "className": "icon-m-sift"
   }
  ],
  [
   "path",
   {
    "d": "M9 8.5h.01M12 8.5h.01M15 8.5h.01",
    "className": "icon-m-sift"
   }
  ],
  [
   "path",
   {
    "d": "M10 17.5h.01M14 17h.01M12 20.5h.01",
    "className": "icon-m-fall"
   }
  ]
 ],
 "spatule-coudee": [
  [
   "path",
   {
    "d": "M2.8 19.8l3.4-3.4a1.4 1.4 0 0 1 2 2l-3.4 3.4a1.4 1.4 0 0 1-2-2z",
    "className": "icon-m-spread"
   }
  ],
  [
   "path",
   {
    "d": "M8.2 16.4l2.3-2.4",
    "className": "icon-m-spread"
   }
  ],
  [
   "path",
   {
    "d": "M10.5 14h9a2 2 0 0 0 0-4h-9z",
    "className": "icon-m-spread"
   }
  ]
 ],
 "brioche": [
  [
   "path",
   {
    "d": "M4 13h16l-1.5 6.5a1 1 0 0 1-1 .8H6.5a1 1 0 0 1-1-.8z",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M4.5 13a7.5 4.5 0 0 1 15 0",
    "className": "icon-m-squish"
   }
  ],
  [
   "circle",
   {
    "cx": 12,
    "cy": 6.5,
    "r": 2.5,
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M9 14.5l.4 5M15 14.5l-.4 5M12 14.5v5",
    "className": "icon-m-squish"
   }
  ]
 ],
 "pain-au-chocolat": [
  [
   "rect",
   {
    "x": 3,
    "y": 8,
    "width": 18,
    "height": 9,
    "rx": 3,
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M7.5 8v9M16.5 8v9",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M10.5 12.5h3",
    "className": "icon-m-heat"
   }
  ]
 ],
 "chausson": [
  [
   "path",
   {
    "d": "M3 16a9 9 0 0 1 18 0z",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M8.5 12l1.5 1.5M11.5 10.5l1.5 1.5M14.5 12l1.5 1.5",
    "className": "icon-m-sprinkle"
   }
  ],
  [
   "path",
   {
    "d": "M5 18.5h14",
    "className": "icon-m-squish"
   }
  ]
 ],
 "baguette": [
  [
   "path",
   {
    "d": "M5.5 20.5c-2-2-1-5 2-8l5-5c3-3 6-4 8-2s1 5-2 8l-5 5c-3 3-6 4-8 2z",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M9 13l2 2M12 10l2 2M15 7l2 2",
    "className": "icon-m-rock"
   }
  ]
 ],
 "cannele": [
  [
   "path",
   {
    "d": "M6.5 20.5h11l-1.2-12H7.7z",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M7.7 8.5c0-1.5 1.9-2.5 4.3-2.5s4.3 1 4.3 2.5",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M10.2 9v11M13.8 9v11",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M12 6V4.5",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "mille-feuille": [
  [
   "rect",
   {
    "x": 3,
    "y": 7,
    "width": 18,
    "height": 11,
    "rx": 1.5,
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M3 11.5h18M3 14.8h18",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M6 9.2c1.5-.8 2.5.8 4 0s2.5-.8 4 0 2.5.8 4 0",
    "className": "icon-m-sift"
   }
  ]
 ],
 "crepe": [
  [
   "ellipse",
   {
    "cx": 12,
    "cy": 8,
    "rx": 6.5,
    "ry": 2,
    "className": "icon-m-flip-up"
   }
  ],
  [
   "path",
   {
    "d": "M3 14h13v1a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4z"
   }
  ],
  [
   "path",
   {
    "d": "M16 15h5.5"
   }
  ]
 ],
 "gaufre": [
  [
   "rect",
   {
    "x": 4,
    "y": 4,
    "width": 16,
    "height": 16,
    "rx": 3,
    "className": "icon-m-flip-up"
   }
  ],
  [
   "path",
   {
    "d": "M9.3 4v16M14.7 4v16M4 9.3h16M4 14.7h16",
    "className": "icon-m-flip-up"
   }
  ]
 ],
 "scone": [
  [
   "path",
   {
    "d": "M5 19c0-6.5 3-11 7-11s7 4.5 7 11z",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M5.4 14.5h13.2",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M10 11h.01M14 11.5h.01",
    "className": "icon-m-sprinkle"
   }
  ]
 ],
 "quiche": [
  [
   "path",
   {
    "d": "M3 12h18l-1.5 6a1 1 0 0 1-1 .8H5.5a1 1 0 0 1-1-.8z",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M3 12c3-2 15-2 18 0",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M8 13l.4 5.5M16 13l-.4 5.5",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M9 10.4h.01M13 10h.01M16 10.6h.01",
    "className": "icon-m-sprinkle"
   }
  ]
 ],
 "galette": [
  [
   "ellipse",
   {
    "cx": 12,
    "cy": 15.5,
    "rx": 9,
    "ry": 3.5
   }
  ],
  [
   "path",
   {
    "d": "M3 15.5V17c0 1.9 4 3.5 9 3.5s9-1.6 9-3.5v-1.5"
   }
  ],
  [
   "path",
   {
    "d": "M8 11L7 5.5l3 2 2-3 2 3 3-2-1 5.5z",
    "className": "icon-m-crown"
   }
  ]
 ],
 "buche": [
  [
   "path",
   {
    "d": "M4.5 9h12.5M4.5 17h12.5"
   }
  ],
  [
   "ellipse",
   {
    "cx": 17,
    "cy": 13,
    "rx": 2.5,
    "ry": 4,
    "className": "icon-m-heat"
   }
  ],
  [
   "path",
   {
    "d": "M4.5 9a1.5 4 0 0 0 0 8"
   }
  ],
  [
   "path",
   {
    "d": "M9 9V6.5h3V9",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M7 13h6"
   }
  ]
 ],
 "poire": [
  [
   "path",
   {
    "d": "M12 21c-3.9 0-6.5-2.6-6.5-5.8 0-2.6 1.8-3.6 2.8-5.4C9.2 8.2 9.6 5.5 12 5.5s2.8 2.7 3.7 4.3c1 1.8 2.8 2.8 2.8 5.4 0 3.2-2.6 5.8-6.5 5.8z",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M12 5.5c0-1.3.4-2.3 1.2-3",
    "className": "icon-m-wiggle"
   }
  ],
  [
   "path",
   {
    "d": "M13.2 4.2c1.2-1 2.6-1.1 3.8-.5-.9 1.1-2.3 1.4-3.8.5z",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "myrtille": [
  [
   "circle",
   {
    "cx": 8.5,
    "cy": 14.5,
    "r": 4.5,
    "className": "icon-m-hop"
   }
  ],
  [
   "circle",
   {
    "cx": 16.2,
    "cy": 15,
    "r": 3.5,
    "className": "icon-m-hop-late"
   }
  ],
  [
   "circle",
   {
    "cx": 13,
    "cy": 7.5,
    "r": 3.2,
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M7.5 14.5h2M8.5 13.5v2"
   }
  ]
 ],
 "ananas": [
  [
   "ellipse",
   {
    "cx": 12,
    "cy": 15,
    "rx": 5,
    "ry": 6.5,
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M8.5 11.5l7 7.5M15.5 11.5l-7 7.5",
    "className": "icon-m-squish"
   }
  ],
  [
   "path",
   {
    "d": "M12 8.5V3M12 8.5L8.5 4.5M12 8.5l3.5-4",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "figue": [
  [
   "path",
   {
    "d": "M12 21c-4 0-7-3-7-6.5 0-3 2.5-5 4.5-7.5C10.7 5.6 11 4 11 3h2c0 1 .3 2.6 1.5 4C16.5 9.5 19 11.5 19 14.5c0 3.5-3 6.5-7 6.5z",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M10 15.5c.7 1 1.3 1.5 2 1.5s1.3-.5 2-1.5",
    "className": "icon-m-heat"
   }
  ]
 ],
 "noix-de-coco": [
  [
   "path",
   {
    "d": "M3 11h18a9 9 0 0 1-18 0z"
   }
  ],
  [
   "path",
   {
    "d": "M5.8 11a6.2 6.2 0 0 0 12.4 0"
   }
  ],
  [
   "path",
   {
    "d": "M7 7.5c1.2-1.2 3-2 5-2s3.8.8 5 2",
    "className": "icon-m-lift"
   }
  ]
 ],
 "rhubarbe": [
  [
   "path",
   {
    "d": "M8 21V10M12 21V8M16 21v-9"
   }
  ],
  [
   "path",
   {
    "d": "M8 10C5 9 4 6 5 3.5c2.2 0 4 2.3 3 6.5zM12 8c0-2.5 1.5-4.2 3.5-4.7.5 2.2-1 4.2-3.5 4.7zM16 12c1.8-1.3 3.8-1.5 5-.3-1.4 1.6-3.3 1.8-5 .3z",
    "className": "icon-m-wiggle"
   }
  ]
 ],
 "sel": [
  [
   "path",
   {
    "d": "M8 10h8l1 10a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1z",
    "className": "icon-m-salt"
   }
  ],
  [
   "path",
   {
    "d": "M8 10c0-3.2 1.8-5.5 4-5.5s4 2.3 4 5.5",
    "className": "icon-m-salt"
   }
  ],
  [
   "path",
   {
    "d": "M10.5 7.5h.01M13.5 7.5h.01M12 6h.01",
    "className": "icon-m-salt"
   }
  ]
 ],
 "cacao": [
  [
   "path",
   {
    "d": "M12 3c4 2 6 5.5 6 9s-2 7-6 9c-4-2-6-5.5-6-9s2-7 6-9z",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M12 3.5v17M9 5.5c-1 4-1 9 0 13M15 5.5c1 4 1 9 0 13",
    "className": "icon-m-rock"
   }
  ]
 ],
 "pot-pate": [
  [
   "rect",
   {
    "x": 5,
    "y": 8,
    "width": 14,
    "height": 13,
    "rx": 2
   }
  ],
  [
   "rect",
   {
    "x": 6,
    "y": 4,
    "width": 12,
    "height": 4,
    "rx": 1,
    "className": "icon-m-lid"
   }
  ],
  [
   "path",
   {
    "d": "M8.5 13h7M8.5 16.5h4.5"
   }
  ]
 ],
 "huile": [
  [
   "path",
   {
    "d": "M10 2.5h4",
    "className": "icon-m-pour"
   }
  ],
  [
   "path",
   {
    "d": "M10.5 2.5v4L8 10v10a1 1 0 0 0 1 1h6a1 1 0 0 0 1-1V10l-2.5-3.5v-4",
    "className": "icon-m-pour"
   }
  ],
  [
   "path",
   {
    "d": "M12 13c-1 1.4-1.5 2.2-1.5 3a1.5 1.5 0 0 0 3 0c0-.8-.5-1.6-1.5-3z",
    "className": "icon-m-pour"
   }
  ]
 ],
 "fromage": [
  [
   "path",
   {
    "d": "M3 11L16.5 5 21 9v10H3z"
   }
  ],
  [
   "path",
   {
    "d": "M3 11h18"
   }
  ],
  [
   "circle",
   {
    "cx": 8,
    "cy": 15,
    "r": 1.3,
    "className": "icon-m-sprinkle"
   }
  ],
  [
   "circle",
   {
    "cx": 14,
    "cy": 14.5,
    "r": 1.7,
    "className": "icon-m-sprinkle"
   }
  ],
  [
   "circle",
   {
    "cx": 18,
    "cy": 17.3,
    "r": 0.8,
    "className": "icon-m-sprinkle"
   }
  ]
 ],
 "sachet-the": [
  [
   "path",
   {
    "d": "M12 7.5V5",
    "className": "icon-m-dunk"
   }
  ],
  [
   "rect",
   {
    "x": 10,
    "y": 2,
    "width": 4,
    "height": 3,
    "rx": 0.6,
    "className": "icon-m-dunk"
   }
  ],
  [
   "path",
   {
    "d": "M7 10l2-2.5h6l2 2.5v9a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2z",
    "className": "icon-m-dunk"
   }
  ],
  [
   "path",
   {
    "d": "M10 15h4",
    "className": "icon-m-dunk"
   }
  ]
 ],
 "matcha": [
  [
   "path",
   {
    "d": "M3 11h18a9 7.5 0 0 1-18 0z"
   }
  ],
  [
   "path",
   {
    "d": "M6 13.5c2 .8 4 .8 6 0s4-.8 6 0",
    "className": "icon-m-sift"
   }
  ],
  [
   "path",
   {
    "d": "M9 20.5h6"
   }
  ],
  [
   "path",
   {
    "d": "M15 8l3-5"
   }
  ]
 ],
 "chocolat-chaud": [
  [
   "path",
   {
    "d": "M4 10h12v6a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5z"
   }
  ],
  [
   "path",
   {
    "d": "M16 12h1.5a2.5 2.5 0 0 1 0 5H16"
   }
  ],
  [
   "path",
   {
    "d": "M4.5 10c-.8-2.2 1-3.6 2.8-3 .4-2 3-2.6 4.4-1.2 1.2-1.4 3.8-.8 4 1.3 1.5 0 2.4 1.4 1.8 2.9",
    "className": "icon-m-jiggle"
   }
  ]
 ],
 "jus": [
  [
   "path",
   {
    "d": "M6 7h12l-1.5 13a1 1 0 0 1-1 1h-7a1 1 0 0 1-1-1z"
   }
  ],
  [
   "path",
   {
    "d": "M13 16l2.5-13h2.5"
   }
  ],
  [
   "path",
   {
    "d": "M6.7 12h10.6",
    "className": "icon-m-sip"
   }
  ]
 ],
 "limonade": [
  [
   "path",
   {
    "d": "M8.5 10L8 20a1 1 0 0 0 1 1h6a1 1 0 0 0 1-1l-.5-10"
   }
  ],
  [
   "path",
   {
    "d": "M9.5 10c0-1.8.8-2.8.8-4.5h3.4c0 1.7.8 2.7.8 4.5"
   }
  ],
  [
   "path",
   {
    "d": "M10.5 5.5V3h3v2.5"
   }
  ],
  [
   "path",
   {
    "d": "M8.4 12.5h7.2"
   }
  ],
  [
   "path",
   {
    "d": "M11 18.5h.01M13 16h.01M11.5 14.8h.01",
    "className": "icon-m-steam"
   }
  ]
 ],
 "couteau": [
  [
   "path",
   {
    "d": "M14 9.5h7a.5.5 0 0 1 .5.5v3.5a.5.5 0 0 1-.5.5h-7",
    "className": "icon-m-chop"
   }
  ],
  [
   "path",
   {
    "d": "M14 8.5H7.5C4.5 8.5 2.5 11.5 2.5 15.5H14z",
    "className": "icon-m-chop"
   }
  ],
  [
   "path",
   {
    "d": "M17 11.75h.01M19.5 11.75h.01",
    "className": "icon-m-chop"
   }
  ]
 ],
 "emporte-piece": [
  [
   "path",
   {
    "d": "M12.00 3.30 L14.53 9.32 L21.04 9.86 L16.09 14.13 L17.58 20.49 L12.00 17.10 L6.42 20.49 L7.91 14.13 L2.96 9.86 L9.47 9.32z",
    "className": "icon-m-press-cut"
   }
  ]
 ],
 "chalumeau": [
  [
   "rect",
   {
    "x": 4.5,
    "y": 12,
    "width": 6.5,
    "height": 9,
    "rx": 1.5
   }
  ],
  [
   "path",
   {
    "d": "M7.75 12V9.5h5.5l3-3"
   }
  ],
  [
   "path",
   {
    "d": "M17.2 6.3c.8-1.4 2.3-2.2 3.8-2-.2 1.6-1.4 2.8-3.1 3.2",
    "className": "icon-m-torch"
   }
  ],
  [
   "path",
   {
    "d": "M11 15.5h2"
   }
  ]
 ],
 "cloche": [
  [
   "path",
   {
    "d": "M3 18h18"
   }
  ],
  [
   "path",
   {
    "d": "M12 18v2.5M9 20.5h6"
   }
  ],
  [
   "path",
   {
    "d": "M5 18c0-5 3-9 7-9s7 4 7 9",
    "className": "icon-m-lift"
   }
  ],
  [
   "circle",
   {
    "cx": 12,
    "cy": 7.5,
    "r": 1.5,
    "className": "icon-m-lift"
   }
  ]
 ],
 "oeuf-paques": [
  [
   "path",
   {
    "d": "M12 3c3.6 0 7 5.5 7 10.5S15.9 21 12 21s-7-2.5-7-7.5S8.4 3 12 3z",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M5.4 12l2.2 1.5 2.2-1.5 2.2 1.5 2.2-1.5 2.2 1.5 2.2-1.5",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M10 7.5h.01M14 7.5h.01M12 17.5h.01",
    "className": "icon-m-rock"
   }
  ]
 ],
 "sapin": [
  [
   "path",
   {
    "d": "M12 2.5l5 6.5h-2.5l4 5.5h-3l3.5 4.5h-14l3.5-4.5h-3l4-5.5H7z",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M12 19v2.5",
    "className": "icon-m-rock"
   }
  ]
 ],
 "boite": [
  [
   "path",
   {
    "d": "M3 9h18v11H3z"
   }
  ],
  [
   "path",
   {
    "d": "M3 9l2-4h14l2 4",
    "className": "icon-m-lift"
   }
  ],
  [
   "path",
   {
    "d": "M9 13h6"
   }
  ]
 ],
 "gobelet": [
  [
   "path",
   {
    "d": "M6 6h12l-1.5 14a1 1 0 0 1-1 1h-7a1 1 0 0 1-1-1z"
   }
  ],
  [
   "path",
   {
    "d": "M5 6l1-2.5h12L19 6",
    "className": "icon-m-lid"
   }
  ],
  [
   "path",
   {
    "d": "M7 11h10"
   }
  ]
 ],
 "arachide": [
  [
   "path",
   {
    "d": "M12 2.5c-3.2 0-5.2 2-5.2 4.3 0 1.5.9 2.5 1.6 3.3.7.9.7 1.6 0 2.5-.7.8-1.6 1.8-1.6 3.3 0 2.4 2 4.6 5.2 4.6s5.2-2.2 5.2-4.6c0-1.5-.9-2.5-1.6-3.3-.7-.9-.7-1.6 0-2.5.7-.8 1.6-1.8 1.6-3.3 0-2.3-2-4.3-5.2-4.3z",
    "className": "icon-m-rock"
   }
  ],
  [
   "path",
   {
    "d": "M10.6 6.2h.01M13.4 7.8h.01M10.6 15.6h.01M13.4 17.4h.01",
    "className": "icon-m-rock"
   }
  ]
 ],
 "celeri": [
  [
   "path",
   {
    "d": "M8.8 21c.4-3.4.5-6.7.5-10M12 21V10.5M15.2 21c-.4-3.4-.5-6.7-.5-10",
    "className": "icon-m-sway-stalk"
   }
  ],
  [
   "path",
   {
    "d": "M9.3 11C7 10.5 5.5 8.7 5.7 6.5c2.3.2 3.8 2 3.6 4.5zM12 10.5c-1.6-1.7-1.9-4.2-.6-6.3 1.9 1.4 2.3 4 .6 6.3zM14.7 11c2.3-.5 3.8-2.3 3.6-4.5-2.3.2-3.8 2-3.6 4.5z",
    "className": "icon-m-sway-stalk"
   }
  ]
 ],
 "moutarde": [
  [
   "path",
   {
    "d": "M7.5 9.5h9l-.8 10.2a1.5 1.5 0 0 1-1.5 1.3H9.8a1.5 1.5 0 0 1-1.5-1.3z"
   }
  ],
  [
   "rect",
   {
    "x": 7,
    "y": 6.5,
    "width": 10,
    "height": 3,
    "rx": 1,
    "className": "icon-m-lid"
   }
  ],
  [
   "path",
   {
    "d": "M14 6.5V3"
   }
  ],
  [
   "circle",
   {
    "cx": 10.5,
    "cy": 14.6,
    "r": 1.1
   }
  ],
  [
   "circle",
   {
    "cx": 13.5,
    "cy": 14.6,
    "r": 1.1
   }
  ],
  [
   "circle",
   {
    "cx": 12,
    "cy": 17.4,
    "r": 1.1
   }
  ]
 ],
 "sesame": [
  [
   "path",
   {
    "d": "M7.5 3c1.8 1.2 2.4 3.3 1.6 5-.6 1.3-2.4 1.3-3 0-.8-1.7-.4-3.8 1.4-5z",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M15.5 6c1.8 1.2 2.4 3.3 1.6 5-.6 1.3-2.4 1.3-3 0-.8-1.7-.4-3.8 1.4-5z",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M8.5 12c1.8 1.2 2.4 3.3 1.6 5-.6 1.3-2.4 1.3-3 0-.8-1.7-.4-3.8 1.4-5z",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M15.8 14.3c1.8 1.2 2.4 3.3 1.6 5-.6 1.3-2.4 1.3-3 0-.8-1.7-.4-3.8 1.4-5z",
    "className": "icon-m-hop"
   }
  ]
 ],
 "sulfites": [
  [
   "path",
   {
    "d": "M8 3h8l-.4 5a3.6 3.6 0 0 1-7.2 0z"
   }
  ],
  [
   "path",
   {
    "d": "M12 11.6V20M9 20.5h6"
   }
  ],
  [
   "circle",
   {
    "cx": 17.8,
    "cy": 13.5,
    "r": 1.2,
    "className": "icon-m-hop"
   }
  ],
  [
   "circle",
   {
    "cx": 19.2,
    "cy": 17.2,
    "r": 0.9,
    "className": "icon-m-hop"
   }
  ],
  [
   "circle",
   {
    "cx": 16.4,
    "cy": 16.8,
    "r": 0.7,
    "className": "icon-m-hop"
   }
  ]
 ],
 "lupin": [
  [
   "path",
   {
    "d": "M12 21V4.5",
    "className": "icon-m-sway-stalk"
   }
  ],
  [
   "circle",
   {
    "cx": 12,
    "cy": 3.4,
    "r": 1,
    "className": "icon-m-sway-stalk"
   }
  ],
  [
   "path",
   {
    "d": "M12 6c-1.6-.2-2.6-1-2.6-2 1.4-.4 2.4 0 2.6 2zM12 6c1.6-.2 2.6-1 2.6-2-1.4-.4-2.4 0-2.6 2zM12 9c-1.6-.2-2.6-1-2.6-2 1.4-.4 2.4 0 2.6 2zM12 9c1.6-.2 2.6-1 2.6-2-1.4-.4-2.4 0-2.6 2zM12 12c-1.6-.2-2.6-1-2.6-2 1.4-.4 2.4 0 2.6 2zM12 12c1.6-.2 2.6-1 2.6-2-1.4-.4-2.4 0-2.6 2zM12 15c-1.6-.2-2.6-1-2.6-2 1.4-.4 2.4 0 2.6 2zM12 15c1.6-.2 2.6-1 2.6-2-1.4-.4-2.4 0-2.6 2z",
    "className": "icon-m-sway-stalk"
   }
  ],
  [
   "path",
   {
    "d": "M12 19.5c-2-.3-3.6-1.6-4-3.5 2 0 3.5 1.2 4 3.5zM12 19.5c2-.3 3.6-1.6 4-3.5-2 0-3.5 1.2-4 3.5z",
    "className": "icon-m-sway-stalk"
   }
  ]
 ],
 "refresh-cw": [
  [
   "path",
   {
    "d": "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"
   }
  ],
  [
   "path",
   {
    "d": "M21 3v5h-5"
   }
  ],
  [
   "path",
   {
    "d": "M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"
   }
  ],
  [
   "path",
   {
    "d": "M8 16H3v5"
   }
  ]
 ],
 "congelateur": [
  [
   "rect",
   {
    "x": 2.5,
    "y": 6.5,
    "width": 19,
    "height": 13.5,
    "rx": 2
   }
  ],
  [
   "path",
   {
    "d": "M2.5 10.5h19"
   }
  ],
  [
   "path",
   {
    "d": "M10 8.5h4"
   }
  ],
  [
   "path",
   {
    "d": "M12 12.5v5.5M9.6 13.9l4.8 2.75M9.6 16.65l4.8-2.75",
    "className": "icon-m-spin"
   }
  ]
 ],
 "cellule-refroidissement": [
  [
   "rect",
   {
    "x": 4,
    "y": 2.5,
    "width": 16,
    "height": 19,
    "rx": 2
   }
  ],
  [
   "path",
   {
    "d": "M4 7h16"
   }
  ],
  [
   "path",
   {
    "d": "M7 4.75h.01M14 4.75h3"
   }
  ],
  [
   "circle",
   {
    "cx": 12,
    "cy": 14,
    "r": 4.5
   }
  ],
  [
   "path",
   {
    "d": "M12 14c0-2 1-3 2.5-3M12 14c2 0 3 1 3 2.5M12 14c0 2-1 3-2.5 3M12 14c-2 0-3-1-3-2.5",
    "className": "icon-m-spin"
   }
  ]
 ],
 "bouilloire": [
  [
   "path",
   {
    "d": "M7.5 5h7l1.4 12.9a1 1 0 0 1-1 1.1H6.1a1 1 0 0 1-1-1.1z",
    "className": "icon-m-jiggle"
   }
  ],
  [
   "path",
   {
    "d": "M7.2 7.5L4.5 5.5",
    "className": "icon-m-jiggle"
   }
  ],
  [
   "path",
   {
    "d": "M15.3 8H17a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-1.1",
    "className": "icon-m-jiggle"
   }
  ],
  [
   "path",
   {
    "d": "M4.5 21.5h12.5"
   }
  ]
 ],
 "machine-a-cafe": [
  [
   "rect",
   {
    "x": 4,
    "y": 3,
    "width": 16,
    "height": 18,
    "rx": 2
   }
  ],
  [
   "path",
   {
    "d": "M4 7.5h16"
   }
  ],
  [
   "path",
   {
    "d": "M9.5 7.5v2h5v-2"
   }
  ],
  [
   "path",
   {
    "d": "M12 9.5v1.5",
    "className": "icon-m-drip"
   }
  ],
  [
   "path",
   {
    "d": "M9 12.5h6v2a2 2 0 0 1-2 2h-2a2 2 0 0 1-2-2z"
   }
  ],
  [
   "path",
   {
    "d": "M7 5.25h.01M10 5.25h.01"
   }
  ]
 ],
 "grille-pain": [
  [
   "rect",
   {
    "x": 3,
    "y": 9,
    "width": 17,
    "height": 11,
    "rx": 3
   }
  ],
  [
   "path",
   {
    "d": "M6.5 9V6.5a2 2 0 0 1 4 0V9M12.5 9V6.5a2 2 0 0 1 4 0V9",
    "className": "icon-m-hop"
   }
  ],
  [
   "path",
   {
    "d": "M20 13h1.5"
   }
  ],
  [
   "path",
   {
    "d": "M7 15.5h5"
   }
  ]
 ],
 "lave-vaisselle": [
  [
   "rect",
   {
    "x": 4,
    "y": 2.5,
    "width": 16,
    "height": 19,
    "rx": 2
   }
  ],
  [
   "path",
   {
    "d": "M4 7h16"
   }
  ],
  [
   "path",
   {
    "d": "M7 4.75h.01M10 4.75h.01"
   }
  ],
  [
   "path",
   {
    "d": "M9.5 9.5h5"
   }
  ],
  [
   "path",
   {
    "d": "M10 13c-.9 1.2-1.4 2-1.4 2.7a1.4 1.4 0 0 0 2.8 0c0-.7-.5-1.5-1.4-2.7zM14.5 15c-.9 1.2-1.4 2-1.4 2.7a1.4 1.4 0 0 0 2.8 0c0-.7-.5-1.5-1.4-2.7z",
    "className": "icon-m-hop"
   }
  ]
 ]
} as const satisfies Record<string, readonly IconElement[]>;

/** The catalogue a recipe or an article takes its icon from, in its nine groups. */
export const CATALOGUE_ENTRIES = [
 {
  "key": "tartelette",
  "name": "Tartelette",
  "group": "Pâtisseries et viennoiseries",
  "hue": "gold",
  "keywords": [
   "tartelette"
  ],
  "motion": "own"
 },
 {
  "key": "tarte",
  "name": "Tarte",
  "group": "Pâtisseries et viennoiseries",
  "hue": "gold",
  "keywords": [
   "tarte"
  ],
  "motion": "own"
 },
 {
  "key": "flan",
  "name": "Flan",
  "group": "Pâtisseries et viennoiseries",
  "hue": "gold",
  "keywords": [
   "flan"
  ],
  "motion": "own"
 },
 {
  "key": "eclair",
  "name": "Éclair",
  "group": "Pâtisseries et viennoiseries",
  "hue": "copper",
  "keywords": [
   "eclair"
  ],
  "motion": "own"
 },
 {
  "key": "chou",
  "name": "Chou, chouquette",
  "group": "Pâtisseries et viennoiseries",
  "hue": "copper",
  "keywords": [
   "chou",
   "chouquette"
  ],
  "motion": "own"
 },
 {
  "key": "paris-brest",
  "name": "Paris-brest",
  "group": "Pâtisseries et viennoiseries",
  "hue": "copper",
  "keywords": [
   "paris",
   "brest"
  ],
  "motion": "own"
 },
 {
  "key": "macaron",
  "name": "Macaron",
  "group": "Pâtisseries et viennoiseries",
  "hue": "rose",
  "keywords": [
   "macaron"
  ],
  "motion": "own"
 },
 {
  "key": "madeleine",
  "name": "Madeleine",
  "group": "Pâtisseries et viennoiseries",
  "hue": "amber",
  "keywords": [
   "madeleine"
  ],
  "motion": "own"
 },
 {
  "key": "financier",
  "name": "Financier",
  "group": "Pâtisseries et viennoiseries",
  "hue": "amber",
  "keywords": [
   "financier"
  ],
  "motion": "own"
 },
 {
  "key": "sable",
  "name": "Sablé",
  "group": "Pâtisseries et viennoiseries",
  "hue": "amber",
  "keywords": [
   "sable"
  ],
  "motion": "own"
 },
 {
  "key": "cookie",
  "name": "Cookie",
  "group": "Pâtisseries et viennoiseries",
  "hue": "amber",
  "keywords": [
   "cookie"
  ],
  "motion": "own"
 },
 {
  "key": "meringue",
  "name": "Meringue",
  "group": "Pâtisseries et viennoiseries",
  "hue": "lavender",
  "keywords": [
   "meringue"
  ],
  "motion": "own"
 },
 {
  "key": "entremets",
  "name": "Entremets",
  "group": "Pâtisseries et viennoiseries",
  "hue": "rose",
  "keywords": [
   "entremets"
  ],
  "motion": "own"
 },
 {
  "key": "mille-feuille",
  "name": "Mille-feuille",
  "group": "Pâtisseries et viennoiseries",
  "hue": "amber",
  "keywords": [
   "mille",
   "feuille"
  ],
  "motion": "own"
 },
 {
  "key": "cannele",
  "name": "Cannelé",
  "group": "Pâtisseries et viennoiseries",
  "hue": "copper",
  "keywords": [
   "cannele"
  ],
  "motion": "own"
 },
 {
  "key": "cake",
  "name": "Cake",
  "group": "Pâtisseries et viennoiseries",
  "hue": "amber",
  "keywords": [
   "cake"
  ],
  "motion": "own"
 },
 {
  "key": "cupcake",
  "name": "Cupcake",
  "group": "Pâtisseries et viennoiseries",
  "hue": "rose",
  "keywords": [
   "cupcake"
  ],
  "motion": "own"
 },
 {
  "key": "cake-slice",
  "name": "Part de gâteau",
  "group": "Pâtisseries et viennoiseries",
  "hue": "rose",
  "keywords": [
   "part",
   "de",
   "gateau"
  ],
  "motion": "own"
 },
 {
  "key": "scone",
  "name": "Scone",
  "group": "Pâtisseries et viennoiseries",
  "hue": "amber",
  "keywords": [
   "scone"
  ],
  "motion": "own"
 },
 {
  "key": "crepe",
  "name": "Crêpe",
  "group": "Pâtisseries et viennoiseries",
  "hue": "gold",
  "keywords": [
   "crepe"
  ],
  "motion": "own"
 },
 {
  "key": "gaufre",
  "name": "Gaufre",
  "group": "Pâtisseries et viennoiseries",
  "hue": "gold",
  "keywords": [
   "gaufre"
  ],
  "motion": "own"
 },
 {
  "key": "donut",
  "name": "Beignet",
  "group": "Pâtisseries et viennoiseries",
  "hue": "copper",
  "keywords": [
   "beignet"
  ],
  "motion": "own"
 },
 {
  "key": "dessert",
  "name": "Dessert à l'assiette",
  "group": "Pâtisseries et viennoiseries",
  "hue": "rose",
  "keywords": [
   "dessert",
   "assiette"
  ],
  "motion": "own"
 },
 {
  "key": "ice-cream-cone",
  "name": "Glace",
  "group": "Pâtisseries et viennoiseries",
  "hue": "blue",
  "keywords": [
   "glace"
  ],
  "motion": "own"
 },
 {
  "key": "ice-cream-bowl",
  "name": "Coupe glacée",
  "group": "Pâtisseries et viennoiseries",
  "hue": "blue",
  "keywords": [
   "coupe",
   "glacee"
  ],
  "motion": "own"
 },
 {
  "key": "candy",
  "name": "Bonbon",
  "group": "Pâtisseries et viennoiseries",
  "hue": "rose",
  "keywords": [
   "bonbon"
  ],
  "motion": "own"
 },
 {
  "key": "lollipop",
  "name": "Sucette",
  "group": "Pâtisseries et viennoiseries",
  "hue": "rose",
  "keywords": [
   "sucette"
  ],
  "motion": "own"
 },
 {
  "key": "croissant",
  "name": "Croissant",
  "group": "Pâtisseries et viennoiseries",
  "hue": "amber",
  "keywords": [
   "croissant",
   "viennoiserie"
  ],
  "motion": "own"
 },
 {
  "key": "pain-au-chocolat",
  "name": "Pain au chocolat",
  "group": "Pâtisseries et viennoiseries",
  "hue": "amber",
  "keywords": [
   "pain",
   "au",
   "chocolat"
  ],
  "motion": "own"
 },
 {
  "key": "brioche",
  "name": "Brioche",
  "group": "Pâtisseries et viennoiseries",
  "hue": "amber",
  "keywords": [
   "brioche"
  ],
  "motion": "own"
 },
 {
  "key": "chausson",
  "name": "Chausson",
  "group": "Pâtisseries et viennoiseries",
  "hue": "amber",
  "keywords": [
   "chausson"
  ],
  "motion": "own"
 },
 {
  "key": "baguette",
  "name": "Pain",
  "group": "Pâtisseries et viennoiseries",
  "hue": "amber",
  "keywords": [
   "pain"
  ],
  "motion": "own"
 },
 {
  "key": "quiche",
  "name": "Quiche",
  "group": "Salé",
  "hue": "gold",
  "keywords": [
   "quiche"
  ],
  "motion": "own"
 },
 {
  "key": "pizza",
  "name": "Tarte salée",
  "group": "Salé",
  "hue": "copper",
  "keywords": [
   "tarte",
   "salee"
  ],
  "motion": "own"
 },
 {
  "key": "sandwich",
  "name": "Sandwich",
  "group": "Salé",
  "hue": "amber",
  "keywords": [
   "sandwich"
  ],
  "motion": "own"
 },
 {
  "key": "salad",
  "name": "Salade",
  "group": "Salé",
  "hue": "green",
  "keywords": [
   "salade"
  ],
  "motion": "own"
 },
 {
  "key": "soup",
  "name": "Soupe",
  "group": "Salé",
  "hue": "copper",
  "keywords": [
   "soupe"
  ],
  "motion": "own"
 },
 {
  "key": "egg-fried",
  "name": "Oeuf au plat",
  "group": "Salé",
  "hue": "gold",
  "keywords": [
   "oeuf",
   "au",
   "plat"
  ],
  "motion": "own"
 },
 {
  "key": "ham",
  "name": "Jambon",
  "group": "Salé",
  "hue": "rose",
  "keywords": [
   "jambon"
  ],
  "motion": "own"
 },
 {
  "key": "fish",
  "name": "Saumon, poisson",
  "group": "Salé",
  "hue": "blue",
  "keywords": [
   "saumon",
   "poisson"
  ],
  "motion": "own"
 },
 {
  "key": "citron",
  "name": "Citron",
  "group": "Fruits et fruits secs",
  "hue": "gold",
  "keywords": [
   "citron"
  ],
  "motion": "own"
 },
 {
  "key": "citron-tranche",
  "name": "Rondelle d'agrume",
  "group": "Fruits et fruits secs",
  "hue": "gold",
  "keywords": [
   "rondelle",
   "agrume"
  ],
  "motion": "own"
 },
 {
  "key": "citrus",
  "name": "Agrume",
  "group": "Fruits et fruits secs",
  "hue": "amber",
  "keywords": [
   "agrume"
  ],
  "motion": "own"
 },
 {
  "key": "fraise",
  "name": "Fraise",
  "group": "Fruits et fruits secs",
  "hue": "red",
  "keywords": [
   "fraise"
  ],
  "motion": "own"
 },
 {
  "key": "framboise",
  "name": "Framboise",
  "group": "Fruits et fruits secs",
  "hue": "rose",
  "keywords": [
   "framboise"
  ],
  "motion": "own"
 },
 {
  "key": "myrtille",
  "name": "Myrtille, cassis",
  "group": "Fruits et fruits secs",
  "hue": "lavender",
  "keywords": [
   "myrtille",
   "cassis"
  ],
  "motion": "own"
 },
 {
  "key": "cherry",
  "name": "Cerise",
  "group": "Fruits et fruits secs",
  "hue": "red",
  "keywords": [
   "cerise"
  ],
  "motion": "own"
 },
 {
  "key": "apple",
  "name": "Pomme",
  "group": "Fruits et fruits secs",
  "hue": "green",
  "keywords": [
   "pomme"
  ],
  "motion": "own"
 },
 {
  "key": "poire",
  "name": "Poire",
  "group": "Fruits et fruits secs",
  "hue": "green",
  "keywords": [
   "poire"
  ],
  "motion": "own"
 },
 {
  "key": "peche",
  "name": "Pêche, abricot",
  "group": "Fruits et fruits secs",
  "hue": "amber",
  "keywords": [
   "peche",
   "abricot"
  ],
  "motion": "own"
 },
 {
  "key": "banana",
  "name": "Banane",
  "group": "Fruits et fruits secs",
  "hue": "gold",
  "keywords": [
   "banane"
  ],
  "motion": "own"
 },
 {
  "key": "ananas",
  "name": "Ananas",
  "group": "Fruits et fruits secs",
  "hue": "gold",
  "keywords": [
   "ananas"
  ],
  "motion": "own"
 },
 {
  "key": "figue",
  "name": "Figue",
  "group": "Fruits et fruits secs",
  "hue": "lavender",
  "keywords": [
   "figue"
  ],
  "motion": "own"
 },
 {
  "key": "grape",
  "name": "Raisin",
  "group": "Fruits et fruits secs",
  "hue": "lavender",
  "keywords": [
   "raisin"
  ],
  "motion": "own"
 },
 {
  "key": "rhubarbe",
  "name": "Rhubarbe",
  "group": "Fruits et fruits secs",
  "hue": "rose",
  "keywords": [
   "rhubarbe"
  ],
  "motion": "own"
 },
 {
  "key": "carrot",
  "name": "Carotte",
  "group": "Fruits et fruits secs",
  "hue": "amber",
  "keywords": [
   "carotte"
  ],
  "motion": "own"
 },
 {
  "key": "noix-de-coco",
  "name": "Noix de coco",
  "group": "Fruits et fruits secs",
  "hue": "copper",
  "keywords": [
   "noix",
   "de",
   "coco"
  ],
  "motion": "own"
 },
 {
  "key": "pistache",
  "name": "Pistache",
  "group": "Fruits et fruits secs",
  "hue": "green",
  "keywords": [
   "pistache"
  ],
  "motion": "own"
 },
 {
  "key": "amande",
  "name": "Amande",
  "group": "Fruits et fruits secs",
  "hue": "copper",
  "keywords": [
   "amande"
  ],
  "motion": "own"
 },
 {
  "key": "nut",
  "name": "Noisette, noix",
  "group": "Fruits et fruits secs",
  "hue": "copper",
  "keywords": [
   "noisette",
   "noix",
   "graine",
   "pavot"
  ],
  "motion": "own"
 },
 {
  "key": "bean",
  "name": "Fève, grain",
  "group": "Fruits et fruits secs",
  "hue": "copper",
  "keywords": [
   "feve",
   "grain"
  ],
  "motion": "own"
 },
 {
  "key": "sprout",
  "name": "Herbe fraîche",
  "group": "Fruits et fruits secs",
  "hue": "green",
  "keywords": [
   "herbe",
   "fraiche"
  ],
  "motion": "own"
 },
 {
  "key": "leafy-green",
  "name": "Feuille, menthe",
  "group": "Fruits et fruits secs",
  "hue": "green",
  "keywords": [
   "feuille",
   "menthe"
  ],
  "motion": "own"
 },
 {
  "key": "flower",
  "name": "Fleur comestible",
  "group": "Fruits et fruits secs",
  "hue": "rose",
  "keywords": [
   "fleur",
   "comestible"
  ],
  "motion": "own"
 },
 {
  "key": "farine",
  "name": "Farine",
  "group": "Épicerie et crèmerie",
  "hue": "slate",
  "keywords": [
   "farine"
  ],
  "motion": "own"
 },
 {
  "key": "wheat",
  "name": "Blé, céréale",
  "group": "Épicerie et crèmerie",
  "hue": "gold",
  "keywords": [
   "ble",
   "cereale"
  ],
  "motion": "own"
 },
 {
  "key": "sucre",
  "name": "Sucre",
  "group": "Épicerie et crèmerie",
  "hue": "slate",
  "keywords": [
   "sucre"
  ],
  "motion": "own"
 },
 {
  "key": "sel",
  "name": "Sel",
  "group": "Épicerie et crèmerie",
  "hue": "slate",
  "keywords": [
   "sel"
  ],
  "motion": "own"
 },
 {
  "key": "beurre",
  "name": "Beurre",
  "group": "Épicerie et crèmerie",
  "hue": "gold",
  "keywords": [
   "beurre"
  ],
  "motion": "own"
 },
 {
  "key": "creme",
  "name": "Crème",
  "group": "Épicerie et crèmerie",
  "hue": "blue",
  "keywords": [
   "creme"
  ],
  "motion": "own"
 },
 {
  "key": "milk",
  "name": "Lait",
  "group": "Épicerie et crèmerie",
  "hue": "blue",
  "keywords": [
   "lait"
  ],
  "motion": "own"
 },
 {
  "key": "fromage",
  "name": "Fromage",
  "group": "Épicerie et crèmerie",
  "hue": "gold",
  "keywords": [
   "fromage"
  ],
  "motion": "own"
 },
 {
  "key": "egg",
  "name": "Oeuf",
  "group": "Épicerie et crèmerie",
  "hue": "amber",
  "keywords": [
   "oeuf"
  ],
  "motion": "own"
 },
 {
  "key": "chocolat",
  "name": "Chocolat",
  "group": "Épicerie et crèmerie",
  "hue": "copper",
  "keywords": [
   "chocolat"
  ],
  "motion": "own"
 },
 {
  "key": "cacao",
  "name": "Cacao",
  "group": "Épicerie et crèmerie",
  "hue": "copper",
  "keywords": [
   "cacao"
  ],
  "motion": "own"
 },
 {
  "key": "pot-pate",
  "name": "Praliné, pâte à tartiner",
  "group": "Épicerie et crèmerie",
  "hue": "copper",
  "keywords": [
   "praline",
   "pate",
   "tartiner"
  ],
  "motion": "own"
 },
 {
  "key": "vanille",
  "name": "Vanille",
  "group": "Épicerie et crèmerie",
  "hue": "lavender",
  "keywords": [
   "vanille"
  ],
  "motion": "own"
 },
 {
  "key": "cannelle",
  "name": "Cannelle, épice",
  "group": "Épicerie et crèmerie",
  "hue": "copper",
  "keywords": [
   "cannelle",
   "epice"
  ],
  "motion": "own"
 },
 {
  "key": "miel",
  "name": "Miel",
  "group": "Épicerie et crèmerie",
  "hue": "gold",
  "keywords": [
   "miel"
  ],
  "motion": "own"
 },
 {
  "key": "confiture",
  "name": "Confiture",
  "group": "Épicerie et crèmerie",
  "hue": "red",
  "keywords": [
   "confiture"
  ],
  "motion": "own"
 },
 {
  "key": "huile",
  "name": "Huile",
  "group": "Épicerie et crèmerie",
  "hue": "gold",
  "keywords": [
   "huile"
  ],
  "motion": "own"
 },
 {
  "key": "gelatine",
  "name": "Gélatine",
  "group": "Épicerie et crèmerie",
  "hue": "slate",
  "keywords": [
   "gelatine"
  ],
  "motion": "own"
 },
 {
  "key": "droplets",
  "name": "Arôme, sirop",
  "group": "Épicerie et crèmerie",
  "hue": "blue",
  "keywords": [
   "arome",
   "sirop"
  ],
  "motion": "own"
 },
 {
  "key": "hop",
  "name": "Levure, houblon",
  "group": "Épicerie et crèmerie",
  "hue": "green",
  "keywords": [
   "levure",
   "houblon"
  ],
  "motion": "own"
 },
 {
  "key": "wheat-off",
  "name": "Sans gluten",
  "group": "Épicerie et crèmerie",
  "hue": "green",
  "keywords": [
   "sans",
   "gluten"
  ],
  "motion": "own"
 },
 {
  "key": "milk-off",
  "name": "Sans lactose",
  "group": "Épicerie et crèmerie",
  "hue": "green",
  "keywords": [
   "sans",
   "lactose"
  ],
  "motion": "own"
 },
 {
  "key": "vegan",
  "name": "Végétal",
  "group": "Épicerie et crèmerie",
  "hue": "green",
  "keywords": [
   "vegetal"
  ],
  "motion": "own"
 },
 {
  "key": "the",
  "name": "Thé en feuilles",
  "group": "Thé et boissons",
  "hue": "green",
  "keywords": [
   "the",
   "en",
   "feuilles"
  ],
  "motion": "own"
 },
 {
  "key": "sachet-the",
  "name": "Sachet de thé",
  "group": "Thé et boissons",
  "hue": "green",
  "keywords": [
   "sachet",
   "de",
   "the"
  ],
  "motion": "own"
 },
 {
  "key": "theiere",
  "name": "Théière",
  "group": "Thé et boissons",
  "hue": "green",
  "keywords": [
   "theiere"
  ],
  "motion": "own"
 },
 {
  "key": "tasse-the",
  "name": "Tasse de thé",
  "group": "Thé et boissons",
  "hue": "green",
  "keywords": [
   "tasse",
   "de",
   "the"
  ],
  "motion": "own"
 },
 {
  "key": "matcha",
  "name": "Matcha",
  "group": "Thé et boissons",
  "hue": "green",
  "keywords": [
   "matcha"
  ],
  "motion": "own"
 },
 {
  "key": "coffee",
  "name": "Café",
  "group": "Thé et boissons",
  "hue": "copper",
  "keywords": [
   "cafe"
  ],
  "motion": "own"
 },
 {
  "key": "chocolat-chaud",
  "name": "Chocolat chaud",
  "group": "Thé et boissons",
  "hue": "copper",
  "keywords": [
   "chocolat",
   "chaud"
  ],
  "motion": "own"
 },
 {
  "key": "jus",
  "name": "Jus de fruits",
  "group": "Thé et boissons",
  "hue": "amber",
  "keywords": [
   "jus",
   "de",
   "fruits"
  ],
  "motion": "own"
 },
 {
  "key": "limonade",
  "name": "Limonade",
  "group": "Thé et boissons",
  "hue": "blue",
  "keywords": [
   "limonade"
  ],
  "motion": "own"
 },
 {
  "key": "cup-soda",
  "name": "Boisson fraîche",
  "group": "Thé et boissons",
  "hue": "blue",
  "keywords": [
   "boisson",
   "fraiche"
  ],
  "motion": "own"
 },
 {
  "key": "glass-water",
  "name": "Eau",
  "group": "Thé et boissons",
  "hue": "blue",
  "keywords": [
   "eau"
  ],
  "motion": "own"
 },
 {
  "key": "wine",
  "name": "Vin",
  "group": "Thé et boissons",
  "hue": "red",
  "keywords": [
   "vin"
  ],
  "motion": "own"
 },
 {
  "key": "beer",
  "name": "Bière, cidre",
  "group": "Thé et boissons",
  "hue": "gold",
  "keywords": [
   "biere",
   "cidre"
  ],
  "motion": "own"
 },
 {
  "key": "martini",
  "name": "Cocktail",
  "group": "Thé et boissons",
  "hue": "rose",
  "keywords": [
   "cocktail"
  ],
  "motion": "own"
 },
 {
  "key": "bottle-wine",
  "name": "Bouteille",
  "group": "Thé et boissons",
  "hue": "red",
  "keywords": [
   "bouteille"
  ],
  "motion": "own"
 },
 {
  "key": "fouet",
  "name": "Fouet",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "fouet"
  ],
  "motion": "own"
 },
 {
  "key": "rouleau",
  "name": "Rouleau",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "rouleau"
  ],
  "motion": "own"
 },
 {
  "key": "poche",
  "name": "Poche à douille",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "poche",
   "douille"
  ],
  "motion": "own"
 },
 {
  "key": "cercle",
  "name": "Cercle à tarte",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "cercle",
   "tarte"
  ],
  "motion": "own"
 },
 {
  "key": "maryse",
  "name": "Maryse",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "maryse"
  ],
  "motion": "own"
 },
 {
  "key": "spatule-coudee",
  "name": "Spatule coudée",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "spatule",
   "coudee"
  ],
  "motion": "own"
 },
 {
  "key": "tamis",
  "name": "Tamis",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "tamis"
  ],
  "motion": "own"
 },
 {
  "key": "cul-de-poule",
  "name": "Cul-de-poule",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "cul",
   "de",
   "poule"
  ],
  "motion": "own"
 },
 {
  "key": "couteau",
  "name": "Couteau",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "couteau"
  ],
  "motion": "own"
 },
 {
  "key": "emporte-piece",
  "name": "Emporte-pièce",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "emporte",
   "piece"
  ],
  "motion": "own"
 },
 {
  "key": "scissors",
  "name": "Ciseaux",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "ciseaux"
  ],
  "motion": "own"
 },
 {
  "key": "paintbrush",
  "name": "Pinceau",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "pinceau"
  ],
  "motion": "own"
 },
 {
  "key": "ruler",
  "name": "Règle",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "regle"
  ],
  "motion": "own"
 },
 {
  "key": "casserole",
  "name": "Casserole",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "casserole"
  ],
  "motion": "own"
 },
 {
  "key": "cooking-pot",
  "name": "Marmite",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "marmite"
  ],
  "motion": "own"
 },
 {
  "key": "plaque-four",
  "name": "Plaque à pâtisserie",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "plaque",
   "patisserie"
  ],
  "motion": "own"
 },
 {
  "key": "balance",
  "name": "Balance",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "balance"
  ],
  "motion": "own"
 },
 {
  "key": "thermometer",
  "name": "Thermomètre",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "thermometre"
  ],
  "motion": "own"
 },
 {
  "key": "thermometer-snowflake",
  "name": "Relevé de froid",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "releve",
   "de",
   "froid"
  ],
  "motion": "own"
 },
 {
  "key": "timer",
  "name": "Minuteur",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "minuteur"
  ],
  "motion": "own"
 },
 {
  "key": "hourglass",
  "name": "Repos",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "repos"
  ],
  "motion": "own"
 },
 {
  "key": "chalumeau",
  "name": "Chalumeau",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "chalumeau"
  ],
  "motion": "own"
 },
 {
  "key": "four",
  "name": "Four",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "four"
  ],
  "motion": "own"
 },
 {
  "key": "plaque-cuisson",
  "name": "Plaque de cuisson",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "plaque",
   "de",
   "cuisson",
   "induction",
   "vitroceramique"
  ],
  "motion": "own"
 },
 {
  "key": "flame",
  "name": "Feu, gaz",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "feu",
   "gaz"
  ],
  "motion": "own"
 },
 {
  "key": "batteur",
  "name": "Batteur électrique",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "batteur",
   "electrique"
  ],
  "motion": "own"
 },
 {
  "key": "robot-patissier",
  "name": "Robot pâtissier",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "robot",
   "patissier"
  ],
  "motion": "own"
 },
 {
  "key": "mixeur-plongeant",
  "name": "Mixeur plongeant",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "mixeur",
   "plongeant"
  ],
  "motion": "own"
 },
 {
  "key": "blender",
  "name": "Blender",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "blender"
  ],
  "motion": "own"
 },
 {
  "key": "microwave",
  "name": "Micro-ondes",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "micro",
   "ondes"
  ],
  "motion": "own"
 },
 {
  "key": "refrigerator",
  "name": "Froid",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "froid",
   "refrigerateur",
   "frigo"
  ],
  "motion": "own"
 },
 {
  "key": "snowflake",
  "name": "Surgélation",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "surgelation"
  ],
  "motion": "own"
 },
 {
  "key": "congelateur",
  "name": "Congélateur",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "congelateur"
  ],
  "motion": "own"
 },
 {
  "key": "cellule-refroidissement",
  "name": "Cellule de refroidissement",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "cellule",
   "de",
   "refroidissement"
  ],
  "motion": "own"
 },
 {
  "key": "bouilloire",
  "name": "Bouilloire",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "bouilloire"
  ],
  "motion": "own"
 },
 {
  "key": "machine-a-cafe",
  "name": "Machine à café",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "machine",
   "cafe",
   "expresso",
   "percolateur"
  ],
  "motion": "own"
 },
 {
  "key": "grille-pain",
  "name": "Grille-pain",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "grille",
   "pain"
  ],
  "motion": "own"
 },
 {
  "key": "lave-vaisselle",
  "name": "Lave-vaisselle",
  "group": "Ustensiles et appareils",
  "hue": "signal",
  "keywords": [
   "lave",
   "vaisselle"
  ],
  "motion": "own"
 },
 {
  "key": "chef-hat",
  "name": "Toque",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "toque"
  ],
  "motion": "own"
 },
 {
  "key": "utensils",
  "name": "Couverts",
  "group": "Ustensiles et appareils",
  "hue": "slate",
  "keywords": [
   "couverts"
  ],
  "motion": "own"
 },
 {
  "key": "boite",
  "name": "Boîte à pâtisserie",
  "group": "Boutique et emballages",
  "hue": "blue",
  "keywords": [
   "boite",
   "patisserie"
  ],
  "motion": "own"
 },
 {
  "key": "gobelet",
  "name": "Gobelet",
  "group": "Boutique et emballages",
  "hue": "blue",
  "keywords": [
   "gobelet"
  ],
  "motion": "own"
 },
 {
  "key": "shopping-bag",
  "name": "Sachet",
  "group": "Boutique et emballages",
  "hue": "blue",
  "keywords": [
   "sachet"
  ],
  "motion": "own"
 },
 {
  "key": "package",
  "name": "Carton",
  "group": "Boutique et emballages",
  "hue": "blue",
  "keywords": [
   "carton"
  ],
  "motion": "own"
 },
 {
  "key": "package-open",
  "name": "Livraison reçue",
  "group": "Boutique et emballages",
  "hue": "blue",
  "keywords": [
   "livraison",
   "recue"
  ],
  "motion": "own"
 },
 {
  "key": "gift",
  "name": "Coffret cadeau",
  "group": "Boutique et emballages",
  "hue": "rose",
  "keywords": [
   "coffret",
   "cadeau"
  ],
  "motion": "own"
 },
 {
  "key": "sticker",
  "name": "Étiquette",
  "group": "Boutique et emballages",
  "hue": "blue",
  "keywords": [
   "etiquette"
  ],
  "motion": "own"
 },
 {
  "key": "tag",
  "name": "Prix",
  "group": "Boutique et emballages",
  "hue": "blue",
  "keywords": [
   "prix"
  ],
  "motion": "own"
 },
 {
  "key": "cloche",
  "name": "Cloche à gâteau",
  "group": "Boutique et emballages",
  "hue": "copper",
  "keywords": [
   "cloche",
   "gateau"
  ],
  "motion": "own"
 },
 {
  "key": "hand-platter",
  "name": "Service à table",
  "group": "Boutique et emballages",
  "hue": "copper",
  "keywords": [
   "service",
   "table"
  ],
  "motion": "own"
 },
 {
  "key": "store",
  "name": "Boutique",
  "group": "Boutique et emballages",
  "hue": "blue",
  "keywords": [
   "boutique"
  ],
  "motion": "own"
 },
 {
  "key": "receipt-euro",
  "name": "Ticket",
  "group": "Boutique et emballages",
  "hue": "slate",
  "keywords": [
   "ticket"
  ],
  "motion": "own"
 },
 {
  "key": "coins",
  "name": "Caisse",
  "group": "Boutique et emballages",
  "hue": "gold",
  "keywords": [
   "caisse"
  ],
  "motion": "own"
 },
 {
  "key": "shopping-basket",
  "name": "Panier",
  "group": "Boutique et emballages",
  "hue": "blue",
  "keywords": [
   "panier"
  ],
  "motion": "own"
 },
 {
  "key": "truck",
  "name": "Livraison",
  "group": "Boutique et emballages",
  "hue": "blue",
  "keywords": [
   "livraison"
  ],
  "motion": "own"
 },
 {
  "key": "galette",
  "name": "Galette des rois",
  "group": "Fêtes et saisons",
  "hue": "gold",
  "keywords": [
   "galette",
   "des",
   "rois"
  ],
  "motion": "own"
 },
 {
  "key": "buche",
  "name": "Bûche",
  "group": "Fêtes et saisons",
  "hue": "copper",
  "keywords": [
   "buche"
  ],
  "motion": "own"
 },
 {
  "key": "oeuf-paques",
  "name": "Pâques",
  "group": "Fêtes et saisons",
  "hue": "lavender",
  "keywords": [
   "paques"
  ],
  "motion": "own"
 },
 {
  "key": "sapin",
  "name": "Noël",
  "group": "Fêtes et saisons",
  "hue": "green",
  "keywords": [
   "noel"
  ],
  "motion": "own"
 },
 {
  "key": "candy-cane",
  "name": "Sucre d'orge",
  "group": "Fêtes et saisons",
  "hue": "red",
  "keywords": [
   "sucre",
   "orge"
  ],
  "motion": "own"
 },
 {
  "key": "heart",
  "name": "Saint-Valentin",
  "group": "Fêtes et saisons",
  "hue": "rose",
  "keywords": [
   "saint",
   "valentin"
  ],
  "motion": "own"
 },
 {
  "key": "party-popper",
  "name": "Fête",
  "group": "Fêtes et saisons",
  "hue": "rose",
  "keywords": [
   "fete"
  ],
  "motion": "own"
 },
 {
  "key": "star",
  "name": "Nouveauté",
  "group": "Fêtes et saisons",
  "hue": "gold",
  "keywords": [
   "nouveaute"
  ],
  "motion": "own"
 },
 {
  "key": "sparkles",
  "name": "Édition limitée",
  "group": "Fêtes et saisons",
  "hue": "lavender",
  "keywords": [
   "edition",
   "limitee"
  ],
  "motion": "own"
 },
 {
  "key": "flower-2",
  "name": "Printemps",
  "group": "Fêtes et saisons",
  "hue": "rose",
  "keywords": [
   "printemps"
  ],
  "motion": "own"
 },
 {
  "key": "sun",
  "name": "Été",
  "group": "Fêtes et saisons",
  "hue": "gold",
  "keywords": [
   "ete"
  ],
  "motion": "own"
 },
 {
  "key": "leaf",
  "name": "Automne",
  "group": "Fêtes et saisons",
  "hue": "copper",
  "keywords": [
   "automne"
  ],
  "motion": "own"
 },
 {
  "key": "wheat",
  "name": "Gluten",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "gluten"
  ],
  "motion": "own"
 },
 {
  "key": "shrimp",
  "name": "Crustacés",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "crustaces"
  ],
  "motion": "own"
 },
 {
  "key": "egg",
  "name": "Oeufs",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "oeufs"
  ],
  "motion": "own"
 },
 {
  "key": "fish",
  "name": "Poissons",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "poissons"
  ],
  "motion": "own"
 },
 {
  "key": "arachide",
  "name": "Arachides",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "arachides"
  ],
  "motion": "own"
 },
 {
  "key": "bean",
  "name": "Soja",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "soja"
  ],
  "motion": "own"
 },
 {
  "key": "milk",
  "name": "Lait",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "lait"
  ],
  "motion": "own"
 },
 {
  "key": "nut",
  "name": "Fruits à coque",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "fruits",
   "coque"
  ],
  "motion": "own"
 },
 {
  "key": "celeri",
  "name": "Céleri",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "celeri"
  ],
  "motion": "own"
 },
 {
  "key": "moutarde",
  "name": "Moutarde",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "moutarde"
  ],
  "motion": "own"
 },
 {
  "key": "sesame",
  "name": "Sésame",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "sesame"
  ],
  "motion": "own"
 },
 {
  "key": "sulfites",
  "name": "Sulfites",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "sulfites"
  ],
  "motion": "own"
 },
 {
  "key": "lupin",
  "name": "Lupin",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "lupin"
  ],
  "motion": "own"
 },
 {
  "key": "shell",
  "name": "Mollusques",
  "group": "Allergènes",
  "hue": "amber",
  "keywords": [
   "mollusques"
  ],
  "motion": "own"
 }
] as const;
