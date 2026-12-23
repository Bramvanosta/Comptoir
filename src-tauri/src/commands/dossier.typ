// The dossier of the forecast (CPT-27.16, CPT-27.33), in A4 landscape, as the mockups draw it
// (`Previsionnel-pdf-*`, docs/design/prune-a/build/screens-m4.mjs): its data is read as
// `sys.inputs`, written by `forecast_dossier.rs`, every figure and sentence the core's. A length
// is given in the points of the mockups, a page 1112 of them wide (`u`). The venue's colour is
// the cover, the rule of each page, the charts and the chips; a figure of trouble under zero is
// red with its minus sign; nothing is green.
//
// Nothing runs past a page (CPT-27.30): each page is laid out as parts, measured; a part that does
// not fit what is left of its page goes whole to a new page titled as its page with "(suite)", and
// a table longer than what is left breaks between two rows, its head repeated and its total on its
// last part, as the mockups' `paginate` does (`Previsionnel-pdf-debord`). The pages are numbered
// once all are laid out. In every table a column of figures is as wide as its longest figure, the
// months or the years side by side share one width, and the labels or the long text take the rest.

#let data = sys.inputs
#let u = 0.7571pt
#let acc = rgb(data.colour)
#let tint = acc.lighten(92%)
#let ink = rgb("#241c27")
#let soft = rgb("#5d5563")
#let bad = rgb("#b3261e")
#let rule = rgb("#e6e1e6")
#let titles = "Bricolage Grotesque"
#let left-x = 53 * u
#let width = 1006 * u
// Where the title of a page stands, and the lowest a part may reach: 20 points above the footer.
#let top-y = 92 * u
#let bottom-y = 704 * u

#set document(title: data.head + ", " + data.venue)
#set text(font: "Inter", size: 13 * u, fill: ink, lang: "fr", hyphenate: false)
#set par(leading: 0.55em, spacing: 0.9em)

// ---------- the parts every page shares ----------

// The logo: the icon on the venue's colour, or the first letter of its name; on the cover, the
// icon or the letter in the colour on white.
#let mark(size, inverse: false) = {
  let ground = if inverse { white } else { acc }
  let on = if inverse { acc } else { white }
  box(width: size, height: size, radius: size / 2, fill: ground, align(center + horizon, {
    if "image" in data.logo {
      image(if inverse { data.logo.image } else { data.logo.white }, width: size * 0.56)
    } else {
      text(font: titles, weight: "extrabold", size: size * 0.5, fill: on, data.logo.letter)
    }
  }))
}

// A heading of a part of a page, in the face of the titles.
#let heading-of(title, size: 16 * u) = text(font: titles, weight: "extrabold", size: size, fill: ink, title)

// A figure of a table: red with its minus sign when it is of trouble.
#let figure-of(it) = if type(it) == dictionary {
  text(fill: if it.bad { bad } else { ink }, it.text)
} else if it == none { [] } else { it }

// ---------- the widths of the columns ----------

// The months and the years, whose columns side by side share one width.
#let months = ("janv.", "f\u{E9}vr.", "mars", "avr.", "mai", "juin", "juil.", "ao\u{FB}t", "sept.", "oct.", "nov.", "d\u{E9}c.")
#let in-series(head) = type(head) == str and (head in months or head.match(regex("^\d{4}$")) != none)

// The text of a cell, to measure it.
#let text-of(c) = if type(c) == dictionary { c.text } else if type(c) == str { c } else { "" }

// The widths of the columns of a table `room` wide, its rows given as (cells, bold), as the
// mockups' `ptab` sets them: a column of figures (on the right) or of a short text is as wide as
// its longest cell or the longest word of its head, counted as the mockups count them (7.6 points
// a character of a figure, 7 of a text, 7.8 of a word of the head, and its insets); the months or
// the years share the widest of theirs; a column of long text (more than 24 characters), or the
// first when there is none, takes the rest. A column is never narrower than its longest cell and
// the longest word of its head measure, and what the count adds to that gives way, in proportion,
// so that the labels keep their room; when even that leaves them too little, the insets of the
// cells narrow, down to 3 points a side, the type keeping its size. Answers the widths and the
// inset of a side. Measured, so called in a context.
#let widths-of(aligns, head, rows, room) = {
  let n = head.len()
  let figures = range(n).map(j => j > 0 and aligns.at(j) == right)
  let count(t) = t.clusters().len()
  let long(j) = calc.max(0, ..rows.map(((cells, bold)) => count(text-of(cells.at(j)))))
  let word(j) = calc.max(0, ..text-of(head.at(j)).split(" ").map(count))
  let cells(j) = calc.max(0pt, ..rows.map(((cells, bold)) => measure(text(
    size: 12.5 * u,
    weight: if bold { "bold" } else { "regular" },
    text-of(cells.at(j)),
  )).width))
  let words(j) = calc.max(0pt, ..text-of(head.at(j)).split(" ").map(w => measure(text(
    size: 12.5 * u,
    weight: "semibold",
    w,
  )).width))
  let flex = range(n).map(j => not figures.at(j) and long(j) > 24)
  if not flex.contains(true) { flex.at(0) = true }
  let fixed = range(n).filter(j => not flex.at(j))
  let series = range(n).filter(j => in-series(head.at(j)))
  // The labels keep their longest, up to 200 points for a long text, which wraps.
  let labels = range(n).filter(j => flex.at(j)).map(j => calc.min(cells(j), 200 * u))
  let content(j) = calc.max(cells(j), words(j))
  let even = calc.max(0pt, ..series.map(content))
  let needed = labels.sum(default: 0pt) + fixed.map(j => if in-series(head.at(j)) { even } else { content(j) }).sum(default: 0pt)
  let pad = calc.max(3 * u, calc.min(10 * u, (room - needed - 0.5pt * n) / (2 * n)))
  let inset = 2 * pad + 0.5pt
  let least(j) = content(j) + inset
  let counted(j) = calc.max(least(j), (calc.max(long(j) * if figures.at(j) { 7.6 } else { 7 }, word(j) * 7.8) + 22) * u)
  let low = calc.max(0pt, ..series.map(least))
  let high = calc.max(0pt, ..series.map(counted))
  let bare(j) = if in-series(head.at(j)) { low } else { least(j) }
  let full(j) = if in-series(head.at(j)) { high } else { counted(j) }
  let spare = room - labels.map(l => l + inset).sum(default: 0pt) - fixed.map(bare).sum(default: 0pt)
  let more = fixed.map(j => full(j) - bare(j)).sum(default: 0pt)
  let ratio = if more <= 0pt { 0 } else { calc.clamp(spare / more, 0, 1) }
  (
    columns: range(n).map(j => if flex.at(j) { 1fr } else { bare(j) + (full(j) - bare(j)) * ratio }),
    pad: pad,
  )
}

// A table as the mockups draw it: its head on the tint under a rule of the colour, a hairline
// under each row, a total under a rule of ink. Its widths are those of the whole table, when it is
// broken in parts.
#let ruled(aligns, head, rows, total: none, all: auto) = layout(size => {
  let measured = if all == auto {
    rows.map(r => (r, false)) + (if total != none { ((total, true),) } else { () })
  } else { all }
  let (columns, pad) = widths-of(aligns, head, measured, size.width)
  let cells = ()
  for row in rows {
    cells += row.map(c => text(size: 12.5 * u, figure-of(c)))
    cells.push(table.hline(stroke: 1 * u + rule))
  }
  if total != none {
    cells.push(table.hline(stroke: 1.5 * u + ink))
    cells += total.map(c => text(size: 12.5 * u, weight: "bold", figure-of(c)))
  }
  table(
    columns: columns,
    align: (x, y) => aligns.at(x) + horizon,
    stroke: none,
    inset: (x: pad, y: 10 * u),
    fill: (x, y) => if y == 0 { tint } else { none },
    table.header(..head.map(h => text(size: 12.5 * u, weight: "semibold", h))),
    table.hline(stroke: 1.5 * u + acc.lighten(35%)),
    ..cells,
  )
})

// The chip of a source: filled when it is firm (measured, a contract, a quote), outlined otherwise.
#let chip(it) = box(
  inset: (x: 6 * u, y: 2.5 * u),
  radius: 3 * u,
  baseline: 2.5 * u,
  stroke: 1 * u + acc,
  fill: if it.firm { acc } else { white },
  text(size: 10.5 * u, weight: "bold", fill: if it.firm { white } else { acc }, it.text),
)

// A table whose rows are lines, totals under a rule of ink, or lines under a total in the soft ink,
// as the income statement and the cash plan draw them: a hairline above each line.
#let shown-in(c, kind) = if type(c) == dictionary {
  text(fill: if c.bad { bad } else if kind == "sub" { soft } else { ink }, c.text)
} else { c }

#let lined(aligns, head, rows, all: auto) = layout(size => {
  let measured = if all == auto { rows.map(r => (r.cells, r.kind == "total")) } else { all }
  let (columns, pad) = widths-of(aligns, head, measured, size.width)
  let cells = ()
  for (at, r) in rows.enumerate() {
    if r.kind == "total" {
      cells.push(table.hline(stroke: 1.5 * u + ink))
    } else if at > 0 {
      cells.push(table.hline(stroke: 1 * u + rule))
    }
    cells += r.cells.map(c => text(
      size: 12.5 * u,
      weight: if r.kind == "total" { "bold" } else { "regular" },
      fill: if r.kind == "sub" { soft } else { ink },
      shown-in(c, r.kind),
    ))
  }
  table(
    columns: columns,
    align: (x, y) => aligns.at(x) + horizon,
    stroke: none,
    inset: (x: pad, y: 10 * u),
    fill: (x, y) => if y == 0 { tint } else { none },
    table.header(..head.map(h => text(size: 12.5 * u, weight: "semibold", h))),
    table.hline(stroke: 1.5 * u + acc.lighten(35%)),
    ..cells,
  )
})

// A figure in a box under a rule of the colour: its label, its value in the face of the titles,
// red with its minus sign when it is of trouble, and what it says.
#let boxed(k) = block(
  width: 100%,
  fill: tint,
  stroke: (top: 3 * u + acc),
  inset: (x: 16 * u, top: 12 * u, bottom: 12 * u),
  stack(
    spacing: 10 * u,
    text(size: 12 * u, fill: soft, k.label),
    text(font: titles, weight: "extrabold", size: 28 * u, fill: if k.bad { bad } else { ink }, k.value),
    text(size: 12 * u, fill: soft, k.detail),
  ),
)

// A text set with its baseline at `y`, its anchor at `x`: centred, or its right or left edge.
#let set-at(x, y, size, anchor, body, width: 90 * u) = {
  let dx = if anchor == center { x - width / 2 } else if anchor == right { x - width } else { x }
  place(top + left, dx: dx, dy: y - 0.727 * size, box(width: width, align(anchor, text(size: size, body))))
}

// The dash of each line of a curve, as decision 18 lists them: solid for the base, then dashed,
// dotted, dash and dot, so that they read apart in black and white; past four, from dashed again.
#let dashes = (none, (7, 5), (2, 4), (10, 4, 2, 4))
#let stroke-of(s) = {
  let thickness = if s == 0 { 3 * u } else { 2 * u }
  let d = if s == 0 { none } else { dashes.at(calc.rem(s - 1, 3) + 1) }
  if d == none { (paint: acc, thickness: thickness) } else {
    (paint: acc, thickness: thickness, dash: d.map(n => n * u))
  }
}

// The account at the end of each month as a curve, as the mockups draw it in a frame 1000 points
// wide and `h` high: one line has its figures over its points; several have none on the lines,
// where they would cross, and a row of figures each under the months, its stroke before its name.
#let curve-of(c, h) = {
  let w = 1000
  let lines = c.lines
  let one = lines.len() == 1
  let all = lines.map(l => l.values).flatten()
  let lo = calc.min(0, ..all)
  let hi = calc.max(..all)
  if hi <= lo { hi = lo + 1 }
  let row-h = 19
  // Several lines: the box ends under the descenders of the last row of figures.
  let high = h + if one { 0 } else { 8 + lines.len() * row-h - 3 }
  let from = if one { 40 } else {
    calc.max(120, ..lines.map(l => 64 + l.name.clusters().len() * 7.2))
  }
  let last = c.months.len() - 1
  let x(i) = (from + i / calc.max(last, 1) * (w - 90 - from)) * u
  let y(v) = (22 + (1 - (v - lo) / (hi - lo)) * (h - 42)) * u
  box(width: w * u, height: high * u, {
    place(top + left, line(
      start: (from * u, y(0)),
      end: ((w - 90) * u, y(0)),
      stroke: (paint: soft, thickness: 1 * u, dash: (2 * u, 3 * u)),
    ))
    set-at((from - 6) * u, y(0) + 4 * u, 11 * u, right, text(fill: soft, "0"))
    for (s, l) in lines.enumerate() {
      let points = l.values.enumerate().map(((i, v)) => (x(i), y(v)))
      place(top + left, curve(
        stroke: stroke-of(s),
        curve.move(points.at(0)),
        ..points.slice(1).map(point => curve.line(point)),
      ))
      for (i, v) in l.values.enumerate() {
        let r = if s == 0 { 3.5 * u } else { 3 * u }
        let hollow = s > 0 or l.figures.at(i).bad
        place(top + left, dx: x(i) - r, dy: y(v) - r, circle(
          radius: r,
          fill: if hollow { white } else { acc },
          stroke: 2 * u + acc,
        ))
        if one {
          let f = l.figures.at(i)
          set-at(x(i), y(v) - 9 * u, 12 * u, center, text(fill: if f.bad { bad } else { ink }, f.text))
        }
      }
    }
    for (i, m) in c.months.enumerate() {
      set-at(x(i), (h - 4) * u, 11.5 * u, center, text(fill: soft, m))
    }
    if not one {
      for (s, l) in lines.enumerate() {
        let ry = (h + 8 + s * row-h + 13) * u
        place(top + left, line(start: (0pt, ry - 14 * u), end: (w * u, ry - 14 * u), stroke: 1 * u + rgb("#e4dde2")))
        place(top + left, line(start: (0pt, ry - 4 * u), end: (22 * u, ry - 4 * u), stroke: stroke-of(s)))
        set-at(28 * u, ry, 11.5 * u, left, text(weight: "bold", l.name), width: 200 * u)
        for (i, f) in l.figures.enumerate() {
          set-at(x(i), ry, 11.5 * u, center, text(
            weight: if s == 0 { "bold" } else { "regular" },
            fill: if f.bad { bad } else { ink },
            f.text,
          ))
        }
      }
    }
  })
}

// ---------- the parts of a page ----------

// A part laid out whole, `gap` under the part before it; one that keeps with it goes on to the
// next page with that part rather than alone.
#let whole(body, gap: 18 * u, keep: false) = (kind: "whole", gap: gap, body: body, keep: keep)

// A note of a page: what a cost missing leaves out, kept with the part before it.
#let note-of(p) = {
  let note = p.at("note", default: none)
  if note == none { () } else {
    (whole(gap: 14 * u, keep: true, text(size: 11.5 * u, style: "italic", fill: soft, note)),)
  }
}

// A table that may break between two rows: its heading (", suite" on a part after the first), its
// table made of the rows of a part and the total on the last, what follows it on the last part,
// and what wraps each part, the other column of its page beside the first.
#let breakable(
  rows,
  make,
  total: none,
  heading: none,
  size: 16 * u,
  under: 8 * u,
  after: none,
  wrap: (piece, first) => piece,
  gap: 18 * u,
) = (
  kind: "table",
  gap: gap,
  rows: rows,
  make: make,
  total: total,
  heading: heading,
  size: size,
  under: under,
  after: after,
  wrap: wrap,
)

#let piece-of(part, first, rows, last) = (part.wrap)({
  if part.heading != none {
    heading-of(if first { part.heading } else { part.heading + ", suite" }, size: part.size)
    v(part.under)
  }
  (part.make)(rows, if last { part.total } else { none })
  if last and part.after != none { part.after }
}, first)

// Items in two columns, the first half on the left, the rest on the right, the right one `offset`
// lower; when they do not fit, they fill the left column, then the right, then the next page.
#let in-columns(left-items, right-items, offset: 0pt, gap: 18 * u) = (
  kind: "columns",
  gap: gap,
  left: left-items,
  right: right-items,
  offset: offset,
)

#let columns-of(left-items, right-items, offset) = grid(
  columns: (1fr, 1fr),
  column-gutter: 60 * u,
  { for it in left-items { it } },
  { if offset > 0pt { v(offset) }; for it in right-items { it } },
)

// ---------- the frame of a page ----------

// What a page lays out from its top: its number and its title, its sentence to retain, and its
// parts, each `gap` under the one before it.
#let flow-of(number, title, lead, parts) = {
  let shown = if number < 10 { "0" + str(number) } else { str(number) }
  block(below: 0pt, {
    text(size: 14 * u, weight: "bold", fill: acc, shown)
    h(14 * u)
    text(font: titles, weight: "extrabold", size: 27 * u, title)
  })
  if lead != none {
    v(18 * u)
    block(stroke: (left: 4 * u + acc), inset: (left: 15 * u, y: 3 * u), text(size: 16 * u, lead))
    v(22 * u)
  } else {
    v(26 * u)
  }
  for (at, part) in parts.enumerate() {
    if at > 0 { v(part.gap) }
    part.body
  }
}

// Whether the parts fit a page under its title and its sentence, above the footer. Measured, so
// called in a context.
#let fits(title, lead, parts) = {
  let laid = block(width: width, flow-of(0, title, lead, parts))
  measure(width: width, laid).height <= bottom-y - top-y
}

// A page of the dossier but the cover: the head (the logo, the venue, the dossier), the thin
// rule of the colour, its number and its title, its sentence to retain, its parts, the footer.
#let framed(title, lead, number, total, parts) = page(width: 297mm, height: 210mm, margin: 0pt, {
  place(top + left, dx: left-x, dy: 32 * u, box(width: width, grid(
    columns: (auto, 1fr, auto),
    column-gutter: 10 * u,
    align: horizon,
    mark(26 * u),
    text(size: 13 * u, weight: "semibold", data.venue),
    text(size: 12 * u, fill: soft, data.head),
  )))
  place(top + left, dx: left-x, dy: 69 * u, line(length: width, stroke: 2 * u + acc))
  place(top + left, dx: left-x, dy: 724 * u, box(width: width, grid(
    columns: (1fr, auto),
    text(size: 11 * u, fill: soft, data.footer),
    text(size: 11 * u, fill: soft, str(number) + " sur " + str(total)),
  )))
  pad(left: left-x, right: left-x, top: top-y, flow-of(number, title, lead, parts))
})

// The parts of a page laid out on as many pages as they need, each titled, the first with the
// sentence to retain, the next ones with "(suite)" and without it. Measured, so called in a
// context.
#let paginate(title, lead, parts) = {
  let more = title + " (suite)"
  let pages = ((title: title, lead: lead, parts: ()),)
  for part in parts {
    if part.kind == "whole" {
      let here = pages.at(-1)
      let one = (gap: part.gap, body: part.body)
      if here.parts.len() > 0 and not fits(here.title, here.lead, here.parts + (one,)) {
        if part.keep and here.parts.len() > 1 {
          let before = pages.at(-1).parts.pop()
          pages.push((title: more, lead: none, parts: (before,)))
        } else {
          pages.push((title: more, lead: none, parts: ()))
        }
      }
      pages.at(-1).parts.push(one)
    } else if part.kind == "table" {
      let rows = part.rows
      let first = true
      while rows.len() > 0 {
        let here = pages.at(-1)
        let n = rows.len()
        let busy = here.parts.len() > 0
        let with(k, last) = here.parts + ((gap: part.gap, body: piece-of(part, first, rows.slice(0, k), last)),)
        let all = fits(here.title, here.lead, with(n, true))
        // The rows that fit here without the total, the last part keeping it.
        let fit = 0
        if not all {
          let k = 1
          while k < n and fits(here.title, here.lead, with(k, false)) {
            fit = k
            k += 1
          }
        }
        // A table that would keep less than three rows here, or less than half of itself and fits
        // whole on the next page, goes there.
        let whole-next = fits(more, none, ((gap: 0pt, body: piece-of(part, first, rows, true)),))
        if not all and busy and (fit < 3 or (whole-next and fit < calc.ceil(n / 2))) {
          pages.push((title: more, lead: none, parts: ()))
          continue
        }
        // Never fewer than three rows carried over alone.
        let keep = if all { n } else { calc.max(1, calc.min(fit, n - 3)) }
        let last = keep == n
        pages.at(-1).parts.push((gap: part.gap, body: piece-of(part, first, rows.slice(0, keep), last)))
        rows = rows.slice(keep)
        first = false
        if rows.len() > 0 { pages.push((title: more, lead: none, parts: ())) }
      }
    } else if part.kind == "columns" {
      let here = pages.at(-1)
      let together = (gap: part.gap, body: columns-of(part.left, part.right, part.offset))
      if fits(here.title, here.lead, here.parts + (together,)) {
        pages.at(-1).parts.push(together)
      } else if here.parts.len() > 0 and fits(more, none, (together,)) {
        pages.push((title: more, lead: none, parts: (together,)))
      } else {
        // The items fill the left column, then the right, then those of the next page.
        let items = part.left + part.right
        let offset = part.offset
        while items.len() > 0 {
          let here = pages.at(-1)
          let sides = ((), ())
          for side in (0, 1) {
            while items.len() > 0 {
              let tried = sides
              tried.at(side) = tried.at(side) + (items.at(0),)
              let one = (gap: part.gap, body: columns-of(tried.at(0), tried.at(1), offset))
              if tried.at(side).len() > 1 and not fits(here.title, here.lead, here.parts + (one,)) { break }
              sides = tried
              items = items.slice(1)
            }
          }
          pages.at(-1).parts.push((gap: part.gap, body: columns-of(sides.at(0), sides.at(1), offset)))
          offset = 0pt
          if items.len() > 0 { pages.push((title: more, lead: none, parts: ())) }
        }
      }
    }
  }
  pages
}

// ---------- the pages ----------

// The cover: the venue on its colour, then what is essential, what it rests on, the three years
// and what the dossier holds.
#let cover(p) = page(width: 297mm, height: 210mm, margin: 0pt, {
  place(top + left, rect(width: 396 * u, height: 100%, fill: acc, stroke: none))
  place(top + left, dx: 40 * u, dy: 47 * u, mark(95 * u, inverse: true))
  place(bottom + left, dx: 40 * u, dy: -34 * u, box(width: 320 * u, {
    set text(fill: white)
    text(size: 12 * u, tracking: 1.2 * u, upper("Dossier pr\u{E9}visionnel"))
    v(12 * u)
    par(leading: 0.3em, text(font: titles, weight: "extrabold", size: 42 * u, data.venue))
    v(14 * u)
    text(size: 15.5 * u, data.years)
    linebreak()
    text(size: 15.5 * u, p.activity)
    v(26 * u)
    text(size: 11.5 * u, p.drawn_up)
  }))
  place(top + left, dx: 443 * u, dy: 46 * u, box(width: 621 * u, {
    heading-of("L'essentiel", size: 17 * u)
    v(10 * u)
    grid(
      columns: (1fr, 1fr),
      column-gutter: 14 * u,
      row-gutter: 14 * u,
      ..p.essential.map(k => block(
        width: 100%,
        fill: tint,
        stroke: (top: 3 * u + acc),
        inset: (x: 16 * u, top: 14 * u, bottom: 12 * u),
        stack(
          spacing: 6 * u,
          text(size: 11.5 * u, fill: soft, k.label),
          text(size: 25 * u, weight: "bold", fill: if k.bad { bad } else { ink }, k.value),
          text(size: 11.5 * u, fill: soft, k.detail),
        ),
      ))
    )
    v(22 * u)
    heading-of("Sur quoi il repose", size: 17 * u)
    v(8 * u)
    grid(
      columns: (78 * u, 1fr),
      row-gutter: 11 * u,
      ..p.rests.map(r => (text(weight: "bold", r.at(0)), r.at(1))).flatten()
    )
    v(22 * u)
    heading-of("Sur trois ans", size: 17 * u)
    v(10 * u)
    ruled(
      (left,) + p.columns.map(_ => right),
      ([],) + p.columns,
      p.three.map(r => (r.label,) + r.cells),
    )
    let note = p.at("note", default: none)
    if note != none {
      v(14 * u)
      text(size: 11.5 * u, style: "italic", fill: soft, note)
    }
  }))
  if p.contents != none {
    place(bottom + left, dx: 443 * u, dy: -32 * u, box(width: 621 * u, {
      line(length: 100%, stroke: 1 * u + rule)
      v(8 * u)
      text(size: 11.5 * u, fill: soft, p.contents)
    }))
  }
})

// The project: the presentation and its facts, then the turnover of the first year month by month.
#let project(p) = (
  whole(grid(
    columns: (1fr, 402 * u),
    column-gutter: 36 * u,
    {
      set text(size: 14 * u)
      for paragraph in p.paragraphs { par(paragraph) }
    },
    block(width: 100%, fill: tint, inset: (x: 18 * u, y: 14 * u), grid(
      columns: (auto, 1fr),
      column-gutter: 16 * u,
      row-gutter: 10 * u,
      ..p.facts.map(f => (text(fill: soft, f.at(0)), text(weight: "semibold", f.at(1)))).flatten()
    )),
  )),
  whole(gap: 26 * u, {
    heading-of(p.chart)
    v(14 * u)
    grid(
      columns: p.bars.map(_ => 1fr),
      column-gutter: 12 * u,
      ..p.bars.map(b => box(height: 172 * u, width: 100%, align(bottom + center, stack(
        dir: ttb,
        spacing: 5 * u,
        text(size: 11.5 * u, b.text),
        rect(width: 100%, height: b.value * 150 * u, fill: acc, stroke: none),
      ))))
    )
    line(length: 100%, stroke: 1 * u + ink)
    v(4 * u)
    grid(
      columns: p.bars.map(_ => 1fr),
      column-gutter: 12 * u,
      ..p.bars.map(b => align(center, text(size: 11.5 * u, fill: soft, b.month)))
    )
  }),
)

// The sales one by one, and their total.
#let sales(p) = {
  let aligns = (left, left, left, right, right, right, left)
  let head = ("Vente", "Comment", "Hypoth\u{E8}se", "Chiffre d'affaires", "Part", "Marge", "Source")
  let rows = p.rows.map(r => (r.name, r.way, r.assumption, r.turnover, r.share, r.margin, r.source))
  let total = ("Total", [], [], p.total.turnover, p.total.share, p.total.margin, [])
  let all = (rows.map(r => (r, false)) + ((total, true),))
  (
    breakable(rows, (rows, total) => ruled(aligns, head, rows, total: total, all: all), total: total),
    ..note-of(p),
  )
}

// The sales month by month: what each brings and keeps, the largest first, then the months.
#let sales-months(p) = {
  let w = 648 * u
  let bars = {
    block(below: 10 * u, {
      heading-of("Ce que rapporte chaque vente, et ce qu'il en reste", size: 15 * u)
      h(18 * u)
      box(width: 10 * u, height: 10 * u, fill: acc)
      h(6 * u)
      text(size: 11.5 * u, fill: soft, "la marge")
      h(14 * u)
      box(width: 10 * u, height: 10 * u, stroke: 1 * u + acc)
      h(6 * u)
      text(size: 11.5 * u, fill: soft, "les ingr\u{E9}dients et les parts des ventes")
    })
    grid(
      columns: (144 * u, 1fr),
      row-gutter: 9 * u,
      align: horizon,
      ..p.bars.map(b => (
        text(size: 12.5 * u, b.name),
        {
          box(width: calc.max(b.turnover * w, 1 * u), height: 15 * u, stroke: 1 * u + acc, {
            place(left + top, rect(width: b.margin * w, height: 100%, fill: acc, stroke: none))
          })
          h(10 * u)
          text(size: 12.5 * u, b.said)
        },
      )).flatten()
    )
  }
  let aligns = (left,) + p.columns.map(_ => right) + (right,)
  let head = ([],) + p.columns + ("Total",)
  let rows = p.rows.filter(r => not r.total).map(r => (r.label,) + r.cells + (r.year,))
  let totals = p.rows.filter(r => r.total)
  let total = if totals.len() > 0 { (totals.at(0).label,) + totals.at(0).cells + (totals.at(0).year,) } else { none }
  let all = (rows.map(r => (r, false)) + (if total != none { ((total, true),) } else { () }))
  (
    whole(bars),
    breakable(
      rows,
      (rows, total) => ruled(aligns, head, rows, total: total, all: all),
      total: total,
      heading: "Mois par mois",
      size: 15 * u,
      under: 10 * u,
      gap: 20 * u,
    ),
    ..note-of(p),
  )
}

// An assumption of two columns: its name with its chip, what it says, its note in italics.
#let said-of(it) = block(breakable: false, below: 16 * u, {
  set par(leading: 0.8em)
  text(weight: "bold", it.name)
  let c = it.at("chip", default: none)
  if c != none { h(8 * u); chip(c) }
  linebreak()
  it.said
  let n = it.at("note", default: none)
  if n != none { [ ]; text(style: "italic", fill: soft, n) }
})

// The assumptions of the sales, in two columns: the first half of the sales on the left, the rest
// on the right, as the mockup sets them.
#let assumptions(p) = {
  let half = calc.ceil(p.sales.len() / 2)
  (
    in-columns(p.sales.slice(0, half).map(said-of), p.sales.slice(half).map(said-of)),
    ..note-of(p),
  )
}

// The assumptions of the calendar and the charges, in two columns of headings and assumptions.
#let assumptions-charges(p) = {
  let item(it) = if "heading" in it {
    block(above: 4 * u, below: 12 * u, heading-of(it.heading))
  } else {
    said-of(it)
  }
  // The right column starts level with the first assumption under "Le calendrier".
  (in-columns(p.left.map(item), p.right.map(item), offset: 24 * u),)
}

// The charges: those of each month and each year, then the staff, the shares of sales, the start.
#let charges(p) = {
  let aligns = (left, right, right, right, left)
  let head = ([], "Fourchette", "Mois", "An", "Source")
  let rows = p.rows.map(r => (r.name, r.range, r.month, r.year, r.source))
  let total = ("Total", [], p.total.month, p.total.year, [])
  let all = (rows.map(r => (r, false)) + ((total, true),))
  let beside = {
    if p.staff.len() > 0 {
      heading-of("Le personnel")
      v(8 * u)
      ruled((left, left, right), ([], "Co\u{FB}t", "Par an"), p.staff.map(r => (r.name, r.cost, r.year)))
      v(18 * u)
    }
    if p.shares.len() > 0 {
      heading-of("En part des ventes")
      v(8 * u)
      ruled((left, right, left), ([], "Taux", "Sur"), p.shares.map(r => (r.name, r.rate, r.on)))
      v(18 * u)
    }
    if p.start.len() > 0 {
      heading-of("Au d\u{E9}marrage")
      v(8 * u)
      ruled((left, right), ([], "Montant"), p.start.map(r => (r.name, r.amount)))
    }
  }
  (
    breakable(
      rows,
      (rows, total) => ruled(aligns, head, rows, total: total, all: all),
      total: total,
      heading: "Chaque mois et chaque ann\u{E9}e",
      after: if p.changes != "" { v(10 * u); text(size: 11.5 * u, fill: soft, p.changes) },
      wrap: (piece, first) => grid(
        columns: (538 * u, 1fr),
        column-gutter: 36 * u,
        piece,
        if first { beside } else { [] },
      ),
    ),
  )
}

// The income statement over the three years, the break-even beside it.
#let income(p) = (
  whole(grid(
    columns: (1fr, 300 * u),
    column-gutter: 32 * u,
    lined((left,) + p.columns.map(_ => right), ([],) + p.columns, p.rows),
    stack(spacing: 14 * u, ..p.boxes.map(boxed)),
  )),
  ..note-of(p),
)

// A table of lines that may break between two rows, its widths those of the whole table.
#let lined-part(aligns, head, rows, heading: none, size: 16 * u, under: 6 * u, gap: 18 * u) = {
  let all = (rows.map(r => (r.cells, r.kind == "total")))
  breakable(
    rows,
    (rows, total) => lined(aligns, head, rows, all: all),
    heading: heading,
    size: size,
    under: under,
    gap: gap,
  )
}

// The cash plan of the first year: each flow month by month and over the year, then the account.
#let cash(p) = (
  lined-part((left,) + p.columns.map(_ => right), ([],) + p.columns, p.rows),
  ..note-of(p),
)

// The account at the end of each month, then its lowest point, its highest and the year end.
#let cash-curve(p) = (
  whole(curve-of(p.curve, 250)),
  whole(grid(columns: (1fr, 1fr, 1fr), column-gutter: 16 * u, ..p.boxes.map(boxed))),
  ..note-of(p),
)

// The years after the first, each in brief: what comes in, what goes out, the account.
#let cash-years(p) = (
  ..p.years.map(y => lined-part(
    (left,) + y.columns.map(_ => right),
    ([],) + y.columns,
    y.rows,
    heading: y.heading,
  )),
  whole(text(size: 11.5 * u, fill: soft, p.text)),
  ..note-of(p),
)

// The financing: the plan of the three years and the terms of each loan, the investments beside.
#let financing(p) = (
  whole(grid(
    columns: (1fr, 1fr),
    column-gutter: 32 * u,
    {
      heading-of("Plan de financement")
      v(6 * u)
      lined((left,) + p.columns.map(_ => right), ([],) + p.columns, p.rows)
      if p.terms.len() > 0 {
        v(8 * u)
        set par(leading: 0.6em, spacing: 0.6em)
        for t in p.terms { par(text(size: 11.5 * u, fill: soft, t)) }
      }
    },
    {
      heading-of("Investissements")
      v(6 * u)
      lined((left, right, right), ([], "Retenu", "Amorti"), p.investments)
    },
  )),
  ..note-of(p),
)

// The scenarios side by side and the sensitivity, then the account of each, a line in its dash.
#let scenarios(p) = (
  whole(grid(
    columns: (1fr, 1fr),
    column-gutter: 32 * u,
    {
      heading-of(p.compared.heading)
      v(6 * u)
      lined(
        (left,) + p.compared.columns.map(_ => right),
        ([],) + p.compared.columns,
        p.compared.rows,
      )
      if p.compared.said.len() > 0 {
        v(8 * u)
        set par(leading: 0.6em, spacing: 0.6em)
        for t in p.compared.said { par(text(size: 11.5 * u, fill: soft, t)) }
      }
    },
    {
      heading-of(p.varied.heading)
      v(6 * u)
      lined((left, right, right, right), p.varied.head, p.varied.rows)
      v(8 * u)
      text(size: 11.5 * u, fill: soft, p.varied.text)
    },
  )),
  whole({
    heading-of(p.curve.heading)
    v(6 * u)
    curve-of(p.curve, 135)
  }),
  ..note-of(p),
)

// ---------- the dossier ----------

#let parts-of(p) = {
  if p.kind == "project" { project(p) }
  else if p.kind == "sales" { sales(p) }
  else if p.kind == "sales-months" { sales-months(p) }
  else if p.kind == "assumptions" { assumptions(p) }
  else if p.kind == "assumptions-charges" { assumptions-charges(p) }
  else if p.kind == "charges" { charges(p) }
  else if p.kind == "income" { income(p) }
  else if p.kind == "cash" { cash(p) }
  else if p.kind == "cash-curve" { cash-curve(p) }
  else if p.kind == "cash-years" { cash-years(p) }
  else if p.kind == "financing" { financing(p) }
  else if p.kind == "scenarios" { scenarios(p) }
}

// Every page laid out first, then numbered out of all: a page that goes on is titled as its page
// with "(suite)", without its sentence to retain.
#context {
  let laid = ()
  for p in data.pages {
    if p.kind == "cover" {
      laid.push((cover: p))
    } else {
      laid += paginate(p.title, p.at("lead", default: none), parts-of(p))
    }
  }
  for (at, one) in laid.enumerate() {
    if "cover" in one { cover(one.cover) } else {
      framed(one.title, one.lead, at + 1, laid.len(), one.parts)
    }
  }
}
