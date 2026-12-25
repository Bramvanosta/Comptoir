// The technical sheet of a recipe on paper (CPT-26.13), the tight sheet of the page "Impression"
// (`fiche` of docs/design/prune-a/build/print.mjs, `fiche-tartelette.pdf`): its data is read as
// `sys.inputs`, written by `printed_sheet.rs`, every word and colour the core's, the colours
// already greys for a print in black and white. A length is given in the pixels of the mockup
// (`px`), its page 210 mm wide; the margins are those of the page, 11 mm at the top, 12 mm at the
// sides and 9 mm at the bottom.
//
// The head, then the narrow column ("Bases à préparer", "À peser", "Allergènes") beside the method
// and its notes; the foot at the bottom. A method too long for the first page continues on the
// next ones under the name and "Déroulé, suite", across the page; the type never shrinks and a step
// or a line is never broken: each is measured, and the pages are made from those heights before
// any is drawn, so that each foot says its page among all of them.
//
// Lines are set as CSS sets them: the box of a line from the ascender to the descender of its
// font, the leading of its line-height between two lines and half of it above and below.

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
#let top = 11mm
#let side = 12mm
#let bottom = 9mm
#let room = 210mm - 2 * side
#let high = 297mm - top - bottom
#let narrow = 64mm
#let gutter = 7mm
#let wide = room - narrow - gutter
// The least room "Notes" takes, and its margin above.
#let least-notes = 25mm
#let above-notes = 8 * px

#set document(title: data.title)
#set page(paper: "a4", margin: (top: top, x: side, bottom: bottom))
#set text(font: "Inter", size: 10.5pt, fill: ink, lang: "fr", hyphenate: false, top-edge: "ascender", bottom-edge: "descender")
#set par(leading: (1.42 - inter) * 1em, spacing: 0pt, justify: false)
#set block(spacing: 0pt)

// Lines of `size` at the line-height `height`, `metrics` the height of the box of the font's line.
#let lines(size, height, body, metrics: inter, ..style) = text(size: size, ..style, {
  let half = (height - metrics) / 2 * size
  v(half)
  par(leading: (height - metrics) * size, body)
  v(half)
})

// A kicker: small capitals of the muted ink, spaced.
#let kicker(words, size: 8pt) = lines(size, 1.42, upper(words), weight: "bold", tracking: 0.08em, fill: kicker-ink)

// A title of the page in Bricolage Grotesque.
#let display(words, size, height) = lines(size, height, words, metrics: bricolage, font: titles, weight: "extrabold", tracking: title-tracking)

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
#let pill(p, value: none) = ringed(1 * px, box(
  height: inside(22 * px, 1 * px),
  inset: (left: 7 * px + 0.5 * px, right: 9 * px + 0.5 * px),
  stroke: 1 * px + pill-ink,
  radius: 11 * px,
  align(horizon, stack(dir: ltr, spacing: 5 * px, align(horizon, icon(p.icon, 13 * px)), align(horizon, text(size: 0.86 * 10.5pt, weight: "semibold", {
    p.label
    if value != none { [ ] + text(weight: "bold", value) }
  })))),
))

// The pill of an allergen, of the text's ink, dashed for a trace; at most `width` wide, its name
// wrapping inside it.
#let allergen(a, width, trace) = {
  let stroke = if trace { (paint: frame, thickness: 1.4 * px, dash: "dashed") } else { 1.4 * px + frame }
  let content(w) = ringed(1.4 * px, box(
    width: if w == auto { auto } else { inside(w, 1.4 * px) },
    inset: (left: 7 * px + 0.7 * px, right: 9 * px + 0.7 * px, y: 3 * px + 0.7 * px),
    stroke: stroke,
    radius: 11 * px,
    grid(columns: (13 * px, auto), column-gutter: 5 * px, align: horizon,
      icon(a.icon, 13 * px),
      lines(0.86 * 10.5pt, 1.2, a.name, weight: "semibold"),
    ),
  ))
  let natural = measure(content(auto)).width
  let pill = if natural > width { content(width) } else { content(auto) }
  // At least 22 px high, as the page draws a pill.
  box(height: calc.max(22 * px, measure(pill).height), align(horizon, pill))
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

// The heading of a list: its title, and what it counts on the right, on one baseline, over a rule.
#let titled(title, meta) = block(width: 100%, stroke: (bottom: 1.5 * px + frame), inset: (bottom: 3 * px + 0.75 * px), {
  // The half-leading of the title's line of 1.42 above and below the box of its font.
  let half = (1.42 - bricolage) / 2 * 12pt
  v(half)
  par(text(font: titles, weight: "extrabold", size: 12pt, tracking: heading-tracking, title) + h(1fr) + text(size: 8.5pt, fill: muted, meta))
  v(half)
})

// What is under a heading: 6 px, and the half of its rule.
#let below-heading = 6 * px + 0.75 * px

// A row of a list: the box to tick, the badge, the name and what is under it, the quantity; ruled
// below but the last.
#let row(r, last) = block(width: 100%, inset: (top: 5 * px, bottom: 5 * px + if last { 0pt } else { 0.5 * px }), stroke: if last { none } else { (bottom: 1 * px + line-ink) }, grid(
  columns: (11 * px, 22 * px, 1fr, auto),
  column-gutter: 8 * px,
  align: horizon,
  ringed(1.2 * px, box(width: inside(11 * px, 1.2 * px), height: inside(11 * px, 1.2 * px), stroke: 1.2 * px + tick-ink, radius: 2.5 * px)),
  badge(r.badge, 22 * px),
  {
    lines(10.5pt, 1.42, r.name, weight: "semibold")
    if r.note != none { lines(8.5pt, 1.42, r.note, fill: muted) }
  },
  lines(10.5pt, 1.42, r.quantity, weight: "bold", number-width: "tabular"),
))

// A step: its number in a ring, its text, the pills of its times under it; ruled below but the last.
#let step(s, last) = block(width: 100%, breakable: false, inset: (top: 7 * px, bottom: 7 * px + if last { 0pt } else { 0.5 * px }), stroke: if last { none } else { (bottom: 1 * px + line-ink) }, grid(
  columns: (24 * px, 1fr),
  column-gutter: 9 * px,
  row-gutter: 2 * px,
  ringed(1.5 * px, box(width: inside(22 * px, 1.5 * px), height: inside(22 * px, 1.5 * px), radius: 11 * px, stroke: 1.5 * px + frame, align(center + horizon, text(font: titles, weight: "extrabold", size: 10pt, fill: frame, top-edge: "cap-height", bottom-edge: "baseline", s.number)))),
  {
    v(1 * px)
    lines(10.5pt, 1.42, s.text)
  },
  ..if s.tags.len() > 0 {
    ([], { v(3 * px); stack(dir: ltr, spacing: 6 * px, ..s.tags.map(t => pill(t))) })
  },
))

// The head of the first page: the badge, the kicker of the category, the name and the batch, the
// pills of the times on the right; over a rule.
#let head = block(width: 100%, stroke: (bottom: 2 * px + frame), inset: (bottom: 8 * px + 1 * px), grid(
  columns: (54 * px, 1fr, auto),
  column-gutter: 12 * px,
  align: horizon,
  badge(data.badge, 54 * px),
  {
    kicker(data.kicker)
    v(1 * px)
    display(data.name, 21pt, 1.05)
    lines(10.5pt, 1.42, data.subtitle, fill: muted)
  },
  align(right, stack(spacing: 4 * px, ..data.times.map(t => align(right, pill((icon: t.icon, label: t.label), value: t.value))))),
))

// The head of a next page: the small badge, the name, and "Déroulé, suite" on the right.
#let continued = block(width: 100%, stroke: (bottom: 2 * px + frame), inset: (bottom: 6 * px + 1 * px), grid(
  columns: (30 * px, 1fr, auto),
  column-gutter: 10 * px,
  align: horizon,
  badge(data.badge, 30 * px),
  display(data.name, 14pt, 1.42),
  kicker("D\u{E9}roul\u{E9}, suite"),
))

// The foot: what the sheet is, then the day it is printed and its page among all.
#let foot(page, pages) = block(width: 100%, stroke: (top: 1 * px + rule), inset: (top: 6 * px + 0.5 * px), grid(
  columns: (1fr, auto),
  column-gutter: 12pt,
  lines(7.5pt, 1.42, data.foot, fill: muted),
  lines(7.5pt, 1.42, data.printed + ", page " + str(page) + " sur " + str(pages), fill: muted),
))

// "Notes", ruled every 28 px, `height` high.
#let notes(height) = block(width: 100%, height: height, stroke: 1 * px + rule, radius: 6 * px, inset: (top: 6 * px, x: 9 * px), clip: true, {
  kicker("Notes")
  let left = height - 6 * px - measure(kicker("Notes")).height
  for _ in range(calc.max(0, calc.floor(left / (28 * px)))) {
    block(width: 100%, height: 28 * px, stroke: (bottom: 1 * px + notes-ink))
  }
})

// A unit of a column, which a page holds whole: the space before it (left out at the top of a
// column) and what it draws.
#let unit(before, body) = (before: before, body: body)

// The units of the narrow column: each list's heading with its first row, then each next row; the
// allergens whole, "Peut contenir" and its traces under what the recipe contains.
#let left-units() = {
  let units = ()
  for part in (data.bases, data.weighed) {
    let rows = part.rows
    for (at, r) in rows.enumerate() {
      let last = at == rows.len() - 1
      if at == 0 {
        units.push(unit(if units.len() > 0 { 12 * px } else { 0pt }, { titled(part.title, part.meta); v(below-heading); row(r, last) }))
      } else {
        units.push(unit(0pt, row(r, last)))
      }
    }
  }
  let a = data.allergens
  if a.contained.len() > 0 or a.traces.len() > 0 {
    units.push(unit(if units.len() > 0 { 12 * px } else { 0pt }, {
      titled(a.title, a.meta)
      v(below-heading)
      if a.contained.len() > 0 {
        flowed(a.contained.map(it => allergen(it, narrow, false)), narrow, 6 * px, 5 * px)
      }
      if a.traces.len() > 0 {
        if a.contained.len() > 0 { v(8 * px) }
        kicker("Peut contenir", size: 7pt)
        v(4 * px)
        flowed(a.traces.map(it => allergen(it, narrow, true)), narrow, 6 * px, 5 * px)
      }
    }))
  }
  units
}

// The units of the method: its heading with its first step, then each next step.
#let right-units() = {
  let m = data.method
  m.steps.enumerate().map(((at, s)) => {
    let last = at == m.steps.len() - 1
    if at == 0 {
      unit(0pt, { titled(m.title, m.meta); v(below-heading); step(s, last) })
    } else {
      unit(0pt, step(s, last))
    }
  })
}

// A column of units, from the first.
#let column(units) = units.enumerate().map(((at, u)) => { if at > 0 { v(u.before) }; u.body }).join()

#context {
  let foot-high = measure(foot(1, 1), width: room).height
  // The room of the columns: under the head and its 9 px on the first page, under the head of a
  // next page on the others, above the foot.
  let first-room = high - measure(head, width: room).height - 9 * px - foot-high
  let next-room = high - measure(continued, width: room).height - 8 * px - foot-high
  let height-of(u, width, first) = measure(u.body, width: width).height + if first { 0pt } else { u.before }
  // As many units from `from` as `space` holds, one at least; and the height they take.
  let fill(units, from, space, width) = {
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
  let lefts = left-units()
  let rights = right-units()
  // The pages: what each column holds, from where to where, and the room left under the method.
  let pages = ()
  let (l, r) = (0, 0)
  let (l-end, _) = fill(lefts, 0, first-room, narrow)
  let (r-end, r-used) = fill(rights, 0, first-room, wide)
  pages.push((left: (0, l-end), right: (r, r-end), left-room: first-room - r-used, full: false))
  (l, r) = (l-end, r-end)
  while l < lefts.len() or r < rights.len() {
    if l < lefts.len() {
      let (l-end, _) = fill(lefts, l, next-room, narrow)
      let (r-end, r-used) = if r < rights.len() { fill(rights, r, next-room, wide) } else { (r, 0pt) }
      pages.push((left: (l, l-end), right: (r, r-end), left-room: next-room - r-used, full: false))
      (l, r) = (l-end, r-end)
    } else {
      let (r-end, r-used) = fill(rights, r, next-room, room)
      pages.push((left: (l, l), right: (r, r-end), left-room: next-room - r-used, full: true))
      r = r-end
    }
  }
  let total = pages.len()
  for (at, p) in pages.enumerate() {
    if at > 0 { pagebreak() }
    let last = at == total - 1
    let notes-high = p.left-room - above-notes
    let method = {
      column(rights.slice(p.right.at(0), p.right.at(1)))
      if last and notes-high >= least-notes {
        v(above-notes)
        notes(notes-high)
      }
    }
    if at == 0 { head; v(9 * px) } else { continued; v(8 * px) }
    if p.full {
      method
    } else {
      grid(columns: (narrow, wide), column-gutter: gutter, column(lefts.slice(p.left.at(0), p.left.at(1))), method)
    }
    v(1fr)
    foot(at + 1, total)
  }
}
