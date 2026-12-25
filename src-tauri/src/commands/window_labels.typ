// The window labels (CPT-26.11): the sheets of labels of 105 × 74 mm the core places, each label at
// its place to the tenth of a millimetre, as `window_labels.rs` writes them into `sys.inputs`; every
// word, colour and place the core's. A label is drawn as `AL-R-vitrine` of
// docs/design/prune-a/build/screens-al.mjs draws it at its size (`winLabel`): the badge of the
// recipe beside its name, "Contient" with a pill for each allergen, its icon and its name, gluten
// with its cereals, then "Peut contenir" with the traces in dashed pills. No date line, no venue
// (AL, choices 27; "The missing mockups of AL", 9). A length is given in millimetres, or in the
// pixels of the mockup (`px`), a pixel of CSS being 0,75 pt.
//
// The page holds no cut: a sheet of labels is cut already, and a line at the edge of a label would
// show beside it at the least shift of the printer. The preview marks the cuts, dashed, as the
// mockups draw the sheet (`outlined`).

#let data = sys.inputs
#let px = 0.75pt
#let hundredths(value) = value * 0.01mm
#let ink = rgb(data.colours.ink)
#let kicker-ink = rgb(data.colours.kicker)
#let trace-ink = rgb(data.colours.trace)
#let titles = "Bricolage Grotesque"
// The tracking of the names: the mockup's -0.01em, less 0.025em, as the static extra bold Typst
// draws runs about 4.5 % wider than the variable font of the browser (gap G-26.10-4).
#let title-tracking = -0.035em
// The padding of a label and the gap between its parts (`winLabel`).
#let padding = (top: 6mm, x: 6mm, bottom: 5mm)
#let gap = 2.6mm
// The line of the text of the mockup, 20 pixels, which a kicker is centred in.
#let line = 20 * px

#set document(title: data.title)
#set page(width: hundredths(data.paper.width), height: hundredths(data.paper.height), margin: 0pt)
#set text(font: "Inter", size: 9pt, fill: ink, lang: "fr", hyphenate: false)
#set par(spacing: 0pt)

// The badge of a recipe: its icon in the ink of its colour, on its ground, ringed.
#let badge(it) = {
  let size = 38 * px
  box(
    width: size,
    height: size,
    radius: 0.28 * size,
    fill: rgb(it.soft),
    stroke: 1 * px + rgb(it.ring),
    align(center + horizon, if it.icon != none { image(it.icon, width: 0.58 * size) }),
  )
}

// A kicker: small capitals of the muted ink, spaced, in the middle of its line.
#let kicker(words) = block(height: line, align(horizon, text(
  size: 6.8pt,
  weight: "bold",
  tracking: 0.08em,
  fill: kicker-ink,
  upper(words),
)))

// A pill at the scale `s`: the icon and the name, framed; dashed for a trace. 8,4 mm high, its
// border inside it as CSS draws it, Typst centring a stroke on the edge of a box; a name too long
// for `room` wraps inside it.
#let pill(it, s, trace, room) = {
  let border = if trace { 0.35mm } else { 0.5mm }
  let stroke = if trace { (paint: trace-ink, thickness: border, dash: "dashed") } else { border + ink }
  let high = 8.4mm * s
  let icon = 20 * px * s
  let inset = (left: 2.2mm * s + border / 2, right: 3mm * s + border / 2)
  let words = text(size: 11.5pt * s, weight: if trace { "regular" } else { "bold" }, it.name)
  let content(name) = grid(
    columns: (icon, auto),
    column-gutter: 1.6mm * s,
    align: horizon,
    image(it.icon, width: icon),
    name,
  )
  let one-line = pad(border / 2, box(
    stroke: stroke,
    radius: high / 2,
    inset: inset,
    box(height: high - border, align(horizon, content(words))),
  ))
  if measure(one-line).width <= room { one-line } else {
    pad(border / 2, box(
      width: room - border,
      stroke: stroke,
      radius: high / 2,
      inset: (..inset, y: 1.6mm * s),
      content(par(leading: 0.3em, words)),
    ))
  }
}

// The pills, side by side, a line under the other once one is full, 2 mm apart as CSS lays a flex
// box that wraps.
#let pills(items, s, trace, room) = {
  let space = 2mm * s
  let lines = ()
  let line = ()
  let used = 0pt
  for it in items {
    let one = pill(it, s, trace, room)
    let wide = measure(one).width
    if line.len() > 0 and used + space + wide > room {
      lines.push(line)
      line = ()
      used = 0pt
    }
    used = if line.len() == 0 { wide } else { used + space + wide }
    line.push(one)
  }
  if line.len() > 0 { lines.push(line) }
  stack(spacing: space, ..lines.map(line => stack(dir: ltr, spacing: space, ..line)))
}

// What a label holds at the scale `s` of its pills.
#let body(label, s, room) = {
  grid(
    columns: (38 * px, 1fr),
    column-gutter: gap,
    align: horizon,
    badge(data.badges.at(label.badge)),
    par(leading: 0.3em, text(font: titles, weight: "extrabold", size: 17pt, tracking: title-tracking, label.name)),
  )
  if label.contained.len() > 0 {
    v(gap)
    kicker("Contient")
    v(gap)
    pills(label.contained, s, false, room)
  }
  if label.traces.len() > 0 {
    v(gap)
    kicker("Peut contenir")
    v(gap)
    pills(label.traces, s, true, room)
  }
}

// A label at its place, clipped to its rectangle: its pills at the largest scale whose label fits.
#let placed(label) = place(top + left, dx: hundredths(label.x), dy: hundredths(label.y), block(
  width: hundredths(label.width),
  height: hundredths(label.height),
  clip: true,
  inset: padding,
  context {
    let room = hundredths(label.height) - padding.top - padding.bottom
    let width = hundredths(label.width) - 2 * padding.x
    let scales = (1, 0.85, 0.72, 0.6, 0.5)
    let fits = scales.filter(s => measure(body(label, s, width), width: width).height <= room)
    body(label, fits.at(0, default: scales.last()), width)
  },
))

// The cut of a place on the sheet, dashed, for the preview alone.
#let cut(place-of, filled) = place(top + left, dx: hundredths(place-of.x), dy: hundredths(place-of.y), rect(
  width: hundredths(place-of.width),
  height: hundredths(place-of.height),
  radius: 1mm,
  stroke: (paint: rgb(if filled { data.colours.cut } else { data.colours.empty-cut }), thickness: 0.35mm, dash: "dashed"),
))

#for sheet in range(data.sheets) {
  if sheet > 0 { pagebreak() }
  let on-it = data.labels.filter(label => label.sheet == sheet)
  if data.outlined {
    for (at, place-of) in data.places.enumerate() { cut(place-of, at < on-it.len()) }
  }
  for label in on-it { placed(label) }
}
