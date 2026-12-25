// The parts the technical sheet of a recipe on paper (CPT-26.13, `printed_sheet.typ`) and its
// dossier (CPT-26.21, `printed_dossier.typ`) share, as the page "Impression" draws both
// (docs/design/prune-a/build/print.mjs, `fiche` and `dossier`): the inks, the lines of text, the
// badges, the pills, the headings of the lists, their rows, the steps, "Notes" and the foot. The
// core puts this source before the one of each paper. Each part takes the sizes of its paper, `s`:
// the fiche sets its text at 10.5pt, the dossier at 12pt, larger in every part (`.pr-a`).
//
// A length is given in the pixels of the mockup (`px`), its page 210 mm wide. Lines are set as CSS
// sets them: the box of a line from the ascender to the descender of its font, the leading of its
// line-height between two lines and half of it above and below.

#let data = sys.inputs
#let px = 0.75pt
#let ink = rgb(data.colours.ink)
#let frame = rgb(data.colours.frame)
#let kicker-ink = rgb(data.colours.kicker)
#let muted = rgb(data.colours.muted)
#let rule = rgb(data.colours.rule)
#let line-ink = rgb(data.colours.line)
#let pill-ink = rgb(data.colours.pill)
#let tick-ink = rgb(data.colours.tick)
#let notes-ink = rgb(data.colours.notes)
#let titles = "Bricolage Grotesque"
// The tracking of the titles: the mockup's -0.01em, less what the static extra bold Typst draws
// runs wider than the variable font of the browser at that size (gap G-26.10-4), measured on the
// mockup's page: the name at 21pt as wide as the mockup's at -0.02em, the headings at 12pt at the
// mockup's own -0.01em.
#let title-tracking = -0.02em
#let heading-tracking = -0.01em
// The height from the ascender to the descender, in em, of Inter and of Bricolage Grotesque.
#let inter = 1.21
#let bricolage = 1.2

// The sizes of the fiche, the tight sheet for a binder.
#let fiche-sizes = (
  text: 10.5pt, height: 1.42, small: 8.5pt, heading: 12pt,
  row-y: 5 * px, row-gap: 8 * px, tick: 11 * px, badge: 22 * px, quantity: 10.5pt,
  step-y: 7 * px, step-column: 24 * px, number: 22 * px, number-text: 10pt, step-x: 9 * px, step-gap: 2 * px,
  pill: 22 * px, pill-radius: 11 * px, pill-left: 7 * px, pill-right: 9 * px, pill-text: 0.86 * 10.5pt, pill-y: 3 * px,
  foot: 7.5pt, notes-line: 28 * px,
)

// Lines of `size` at the line-height `height`, `metrics` the height of the box of the font's line.
#let lines(size, height, body, metrics: inter, ..style) = text(size: size, ..style, {
  let half = (height - metrics) / 2 * size
  v(half)
  par(leading: (height - metrics) * size, body)
  v(half)
})

// A kicker: small capitals of the muted ink, spaced.
#let kicker(words, size: 8pt, height: 1.42) = lines(size, height, upper(words), weight: "bold", tracking: 0.08em, fill: kicker-ink)

// A title of the page in Bricolage Grotesque.
#let display(words, size, height, tracking: title-tracking) = lines(size, height, words, metrics: bricolage, font: titles, weight: "extrabold", tracking: tracking)

// An image of the page, when the core drew one.
#let icon(name, size) = if name != none { image(name, width: size, height: size) } else { box(width: size, height: size) }

// A stroke is drawn on the edge of its box, half of it outside: a box `size` wide with its border
// inside, as CSS draws it, is a box that much less its border, set in half its border all round.
#let inside(size, border) = size - border
#let ringed(border, body) = box(inset: border / 2, body)

// A badge: its icon in the ink of its hue, on its ground, ringed.
#let badge(b, size) = ringed(1 * px, box(
  width: inside(size, 1 * px),
  height: inside(size, 1 * px),
  radius: calc.round(size / px * 0.28) * px,
  fill: rgb(b.soft),
  stroke: 1 * px + rgb(b.ring),
  align(center + horizon, icon(b.icon, calc.round(size / px * 0.58) * px)),
))

// A pill of a time: its icon, its label and, on the head, its value in bold.
#let pill(p, s, value: none) = ringed(1 * px, box(
  height: inside(s.pill, 1 * px),
  inset: (left: s.pill-left + 0.5 * px, right: s.pill-right + 0.5 * px),
  stroke: 1 * px + pill-ink,
  radius: s.pill-radius,
  align(horizon, stack(dir: ltr, spacing: 5 * px, align(horizon, icon(p.icon, 13 * px)), align(horizon, text(size: s.pill-text, weight: "semibold", {
    p.label
    if value != none { [ ] + text(weight: "bold", value) }
  })))),
))

// The pill of an allergen, of the text's ink, dashed for a trace; at most `width` wide, its name
// wrapping inside it.
#let allergen(a, width, trace, s) = {
  let stroke = if trace { (paint: frame, thickness: 1.4 * px, dash: "dashed") } else { 1.4 * px + frame }
  let content(w) = ringed(1.4 * px, box(
    width: if w == auto { auto } else { inside(w, 1.4 * px) },
    inset: (left: s.pill-left + 0.7 * px, right: s.pill-right + 0.7 * px, y: s.pill-y + 0.7 * px),
    stroke: stroke,
    radius: s.pill-radius,
    grid(columns: (13 * px, auto), column-gutter: 5 * px, align: horizon,
      icon(a.icon, 13 * px),
      lines(s.pill-text, 1.2, a.name, weight: "semibold"),
    ),
  ))
  let natural = measure(content(auto)).width
  let pill = if natural > width { content(width) } else { content(auto) }
  // At least as high as the page draws a pill.
  box(height: calc.max(s.pill, measure(pill).height), align(horizon, pill))
}

// Pills laid out on lines `width` wide, `x` apart on a line and `y` between two lines.
#let flowed(items, width, x, y) = {
  let rows = ()
  let row = ()
  let used = 0pt
  for item in items {
    let w = measure(item).width
    if row.len() > 0 and used + x + w > width {
      rows.push(row)
      row = ()
      used = 0pt
    }
    used = if row.len() == 0 { w } else { used + x + w }
    row.push(item)
  }
  if row.len() > 0 { rows.push(row) }
  stack(spacing: y, ..rows.map(r => stack(dir: ltr, spacing: x, ..r)))
}

// What the recipe contains in pills, then "Peut contenir" and its traces dashed, `width` wide.
#let allergen-pills(a, width, s) = {
  if a.contained.len() > 0 {
    flowed(a.contained.map(it => allergen(it, width, false, s)), width, 6 * px, 5 * px)
  }
  if a.traces.len() > 0 {
    if a.contained.len() > 0 { v(8 * px) }
    kicker(a.maybe, size: 7pt, height: s.height)
    v(4 * px)
    flowed(a.traces.map(it => allergen(it, width, true, s)), width, 6 * px, 5 * px)
  }
}

// The heading of a list: its title, and what it counts on the right, on one baseline, over a rule.
#let titled(title, meta, s) = block(width: 100%, stroke: (bottom: 1.5 * px + frame), inset: (bottom: 3 * px + 0.75 * px), {
  // The half-leading of the title's line above and below the box of its font.
  let half = (s.height - bricolage) / 2 * s.heading
  v(half)
  par(text(font: titles, weight: "extrabold", size: s.heading, tracking: heading-tracking, title) + h(1fr) + text(size: 8.5pt, fill: muted, meta))
  v(half)
})

// What is under a heading: 6 px, and the half of its rule.
#let below-heading = 6 * px + 0.75 * px

// A row of a list: the box to tick, unless `tick` is false, the badge, the name and what is under
// it, the quantity; ruled below but the last. The badge is `badge` wide, the paper's by default.
#let row(r, last, s, tick: true, badge-size: auto) = block(width: 100%, inset: (top: s.row-y, bottom: s.row-y + if last { 0pt } else { 0.5 * px }), stroke: if last { none } else { (bottom: 1 * px + line-ink) }, {
  let size = if badge-size == auto { s.badge } else { badge-size }
  let cells = (
    badge(r.badge, size),
    {
      lines(s.text, s.height, r.name, weight: "semibold")
      if r.note != none { lines(s.small, s.height, r.note, fill: muted) }
    },
    lines(s.quantity, s.height, r.quantity, weight: "bold", number-width: "tabular"),
  )
  let columns = (size, 1fr, auto)
  if tick {
    cells.insert(0, ringed(1.2 * px, box(width: inside(s.tick, 1.2 * px), height: inside(s.tick, 1.2 * px), stroke: 1.2 * px + tick-ink, radius: 2.5 * px)))
    columns.insert(0, s.tick)
  }
  grid(columns: columns, column-gutter: s.row-gap, align: horizon, ..cells)
})

// A step: its number in a ring, its text, the pills of its times under it; ruled below but the last.
#let step(st, last, s) = block(width: 100%, breakable: false, inset: (top: s.step-y, bottom: s.step-y + if last { 0pt } else { 0.5 * px }), stroke: if last { none } else { (bottom: 1 * px + line-ink) }, grid(
  columns: (s.step-column, 1fr),
  column-gutter: s.step-x,
  row-gutter: s.step-gap,
  ringed(1.5 * px, box(width: inside(s.number, 1.5 * px), height: inside(s.number, 1.5 * px), radius: s.number / 2, stroke: 1.5 * px + frame, align(center + horizon, text(font: titles, weight: "extrabold", size: s.number-text, fill: frame, top-edge: "cap-height", bottom-edge: "baseline", st.number)))),
  {
    v(1 * px)
    lines(s.text, s.height, st.text)
  },
  ..if st.tags.len() > 0 {
    ([], { v(3 * px); stack(dir: ltr, spacing: 6 * px, ..st.tags.map(t => pill(t, s))) })
  },
))

// The foot: what the paper is, then the day it is printed and its page among all.
#let foot(page, pages, s) = block(width: 100%, stroke: (top: 1 * px + rule), inset: (top: 6 * px + 0.5 * px), grid(
  columns: (1fr, auto),
  column-gutter: 12pt,
  lines(s.foot, s.height, data.foot, fill: muted),
  lines(s.foot, s.height, data.printed + ", page " + str(page) + " sur " + str(pages), fill: muted),
))

// "Notes", ruled every `s.notes-line`, `height` high.
#let notes(height, s) = block(width: 100%, height: height, stroke: 1 * px + rule, radius: 6 * px, inset: (top: 6 * px, x: 9 * px), clip: true, {
  kicker(data.notes, height: s.height)
  let left = height - 6 * px - measure(kicker(data.notes, height: s.height)).height
  for _ in range(calc.max(0, calc.floor(left / s.notes-line))) {
    block(width: 100%, height: s.notes-line, stroke: (bottom: 1 * px + notes-ink))
  }
})

// A unit of a column, which a page holds whole: the space before it (left out at the top of a
// column) and what it draws.
#let unit(before, body) = (before: before, body: body)

// A column of units, from the first.
#let column(units) = units.enumerate().map(((at, u)) => { if at > 0 { v(u.before) }; u.body }).join()

// The height of a unit `width` wide, its space before counted unless it starts its column.
#let height-of(u, width, first) = measure(u.body, width: width).height + if first { 0pt } else { u.before }

// As many units from `from` as `space` holds, one at least; and the height they take.
#let fitting(units, from, space, width) = {
  let at = from
  let used = 0pt
  while at < units.len() {
    let h = height-of(units.at(at), width, at == from)
    if at > from and used + h > space { break }
    used += h
    at += 1
  }
  (at, used)
}
