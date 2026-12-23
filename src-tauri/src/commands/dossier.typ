// The dossier of the forecast (CPT-27.16, CPT-27.33), in A4 landscape, as the mockups draw it
// (`Previsionnel-pdf-*`, docs/design/prune-a/build/screens-m4.mjs): its data is read as
// `sys.inputs`, written by `forecast_dossier.rs`, every figure and sentence the core's. A length
// is given in the points of the mockups, a page 1112 of them wide (`u`). The venue's colour is
// the cover, the rule of each page, the charts and the chips; a figure of trouble under zero is
// red with its minus sign; nothing is green.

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

// A table as the mockups draw it: its head on the tint under a rule of the colour, a hairline
// under each row, a total under a rule of ink.
#let ruled(columns, aligns, head, rows, total: none) = {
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
    inset: (x: 10 * u, y: 10 * u),
    fill: (x, y) => if y == 0 { tint } else { none },
    table.header(..head.map(h => text(size: 12.5 * u, weight: "semibold", h))),
    table.hline(stroke: 1.5 * u + acc.lighten(35%)),
    ..cells,
  )
}

// The chip of a source: filled when it is firm (measured, a contract, a quote), outlined otherwise.
#let chip(it) = box(
  inset: (x: 6 * u, y: 2.5 * u),
  radius: 3 * u,
  baseline: 2.5 * u,
  stroke: 1 * u + acc,
  fill: if it.firm { acc } else { white },
  text(size: 10.5 * u, weight: "bold", fill: if it.firm { white } else { acc }, it.text),
)

// A note of a page: what a cost missing leaves out.
#let note-of(p) = {
  let note = p.at("note", default: none)
  if note != none {
    v(14 * u)
    text(size: 11.5 * u, style: "italic", fill: soft, note)
  }
}

// A page of the dossier but the cover: the head (the logo, the venue, the dossier), the thin
// rule of the colour, its number and its title, its sentence to retain, the footer.
#let framed(p, number, body) = page(width: 297mm, height: 210mm, margin: 0pt, {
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
    text(size: 11 * u, fill: soft, str(number) + " sur " + str(data.total)),
  )))
  pad(left: left-x, right: left-x, top: 92 * u, {
    let shown = if number < 10 { "0" + str(number) } else { str(number) }
    block(below: 0pt, {
      text(size: 14 * u, weight: "bold", fill: acc, shown)
      h(14 * u)
      text(font: titles, weight: "extrabold", size: 27 * u, p.title)
    })
    let lead = p.at("lead", default: none)
    if lead != none {
      v(18 * u)
      block(stroke: (left: 4 * u + acc), inset: (left: 15 * u, y: 3 * u), text(size: 16 * u, lead))
      v(22 * u)
    } else {
      v(26 * u)
    }
    body
  })
})

// A table whose rows are lines, totals under a rule of ink, or lines under a total in the soft ink,
// as the income statement and the cash plan draw them: a hairline above each line.
#let shown-in(c, kind) = if type(c) == dictionary {
  text(fill: if c.bad { bad } else if kind == "sub" { soft } else { ink }, c.text)
} else { c }

#let lined(columns, aligns, head, rows) = {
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
    inset: (x: 10 * u, y: 10 * u),
    fill: (x, y) => if y == 0 { tint } else { none },
    table.header(..head.map(h => text(size: 12.5 * u, weight: "semibold", h))),
    table.hline(stroke: 1.5 * u + acc.lighten(35%)),
    ..cells,
  )
}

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
  let high = h + if one { 0 } else { 8 + lines.len() * row-h }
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

// ---------- the pages ----------

// The cover: the venue on its colour, then what is essential, what it rests on, the three years
// and what the dossier holds.
#let cover(p) = page(width: 297mm, height: 210mm, margin: 0pt, {
  place(top + left, rect(width: 396 * u, height: 100%, fill: acc, stroke: none))
  place(top + left, dx: 40 * u, dy: 47 * u, mark(95 * u, inverse: true))
  place(bottom + left, dx: 40 * u, dy: -34 * u, box(width: 320 * u, {
    set text(fill: white)
    text(size: 12 * u, tracking: 1.2 * u, upper("Dossier prévisionnel"))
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
      (1fr,) + p.columns.map(_ => 67 * u),
      (left,) + p.columns.map(_ => right),
      ([],) + p.columns,
      p.three.map(r => (r.label,) + r.cells),
    )
    note-of(p)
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
#let project(p, number) = framed(p, number, {
  grid(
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
  )
  v(26 * u)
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
})

// The sales one by one, and their total.
#let sales(p, number) = framed(p, number, {
  ruled(
    (153 * u, 175 * u, 1fr, 86 * u, 60 * u, 60 * u, 70 * u),
    (left, left, left, right, right, right, left),
    ("Vente", "Comment", "Hypothèse", "Chiffre d'affaires", "Part", "Marge", "Source"),
    p.rows.map(r => (r.name, r.way, r.assumption, r.turnover, r.share, r.margin, r.source)),
    total: ("Total", [], [], p.total.turnover, p.total.share, p.total.margin, []),
  )
  note-of(p)
})

// The sales month by month: what each brings and keeps, the largest first, then the months.
#let sales-months(p, number) = framed(p, number, {
  let w = 648 * u
  block(below: 10 * u, {
    heading-of("Ce que rapporte chaque vente, et ce qu'il en reste", size: 15 * u)
    h(18 * u)
    box(width: 10 * u, height: 10 * u, fill: acc)
    h(6 * u)
    text(size: 11.5 * u, fill: soft, "la marge")
    h(14 * u)
    box(width: 10 * u, height: 10 * u, stroke: 1 * u + acc)
    h(6 * u)
    text(size: 11.5 * u, fill: soft, "les ingrédients et les parts des ventes")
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
  v(20 * u)
  heading-of("Mois par mois", size: 15 * u)
  v(10 * u)
  let body = p.rows.filter(r => not r.total)
  let total = p.rows.filter(r => r.total)
  ruled(
    (1fr,) + p.columns.map(_ => 60 * u) + (66 * u,),
    (left,) + p.columns.map(_ => right) + (right,),
    ([],) + p.columns + ("Total",),
    body.map(r => (r.label,) + r.cells + (r.year,)),
    total: if total.len() > 0 { (total.at(0).label,) + total.at(0).cells + (total.at(0).year,) } else { none },
  )
  note-of(p)
})

// An assumption of two columns: its name with its chip, what it says, its note in italics.
#let said-of(it) = block(breakable: false, below: 16 * u, {
  text(weight: "bold", it.name)
  let c = it.at("chip", default: none)
  if c != none { h(8 * u); chip(c) }
  linebreak()
  it.said
  let n = it.at("note", default: none)
  if n != none { [ ]; text(style: "italic", fill: soft, n) }
})

// The assumptions of the sales, in two columns.
#let assumptions(p, number) = framed(p, number, {
  set par(leading: 0.8em)
  // The first half of the sales on the left, the rest on the right, as the mockup sets them.
  let half = calc.ceil(p.sales.len() / 2)
  grid(
    columns: (1fr, 1fr),
    column-gutter: 60 * u,
    for s in p.sales.slice(0, half) { said-of(s) },
    for s in p.sales.slice(half) { said-of(s) },
  )
  note-of(p)
})

// The assumptions of the calendar and the charges, in two columns of headings and assumptions.
#let assumptions-charges(p, number) = framed(p, number, {
  set par(leading: 0.8em)
  let side(items) = for it in items {
    if "heading" in it {
      block(above: 4 * u, below: 12 * u, heading-of(it.heading))
    } else {
      said-of(it)
    }
  }
  // The right column starts level with the first assumption under "Le calendrier".
  grid(columns: (1fr, 1fr), column-gutter: 60 * u, side(p.left), {
    v(24 * u)
    side(p.right)
  })
})

// The charges: those of each month and each year, then the staff, the shares of sales, the start.
#let charges(p, number) = framed(p, number, {
  grid(
    columns: (538 * u, 1fr),
    column-gutter: 36 * u,
    {
      heading-of("Chaque mois et chaque année")
      v(8 * u)
      ruled(
        (1fr, 95 * u, 62 * u, 70 * u, 84 * u),
        (left, right, right, right, left),
        ([], "Fourchette", "Mois", "An", "Source"),
        p.rows.map(r => (r.name, r.range, r.month, r.year, r.source)),
        total: ("Total", [], p.total.month, p.total.year, []),
      )
      if p.changes != "" {
        v(10 * u)
        text(size: 11.5 * u, fill: soft, p.changes)
      }
    },
    {
      if p.staff.len() > 0 {
        heading-of("Le personnel")
        v(8 * u)
        ruled((1fr, 135 * u, 60 * u), (left, left, right), ([], "Coût", "Par an"),
          p.staff.map(r => (r.name, r.cost, r.year)))
        v(18 * u)
      }
      if p.shares.len() > 0 {
        heading-of("En part des ventes")
        v(8 * u)
        ruled((1fr, 75 * u, 195 * u), (left, right, left), ([], "Taux", "Sur"),
          p.shares.map(r => (r.name, r.rate, r.on)))
        v(18 * u)
      }
      if p.start.len() > 0 {
        heading-of("Au démarrage")
        v(8 * u)
        ruled((1fr, 100 * u), (left, right), ([], "Montant"),
          p.start.map(r => (r.name, r.amount)))
      }
    },
  )
})

// The income statement over the three years, the break-even beside it.
#let income(p, number) = framed(p, number, {
  grid(
    columns: (1fr, 300 * u),
    column-gutter: 32 * u,
    lined(
      (1fr,) + p.columns.map(_ => 75 * u),
      (left,) + p.columns.map(_ => right),
      ([],) + p.columns,
      p.rows,
    ),
    stack(spacing: 14 * u, ..p.boxes.map(boxed)),
  )
  note-of(p)
})

// The cash plan of the first year: each flow month by month and over the year, then the account.
#let cash(p, number) = framed(p, number, {
  lined(
    (1fr,) + p.columns.slice(0, -1).map(_ => 64 * u) + (70 * u,),
    (left,) + p.columns.map(_ => right),
    ([],) + p.columns,
    p.rows,
  )
  note-of(p)
})

// The account at the end of each month, then its lowest point, its highest and the year end.
#let cash-curve(p, number) = framed(p, number, {
  curve-of(p.curve, 250)
  v(18 * u)
  grid(columns: (1fr, 1fr, 1fr), column-gutter: 16 * u, ..p.boxes.map(boxed))
  note-of(p)
})

// The years after the first, each in brief: what comes in, what goes out, the account.
#let cash-years(p, number) = framed(p, number, {
  for (at, y) in p.years.enumerate() {
    if at > 0 { v(18 * u) }
    heading-of(y.heading)
    v(6 * u)
    lined(
      (1fr,) + y.columns.slice(0, -1).map(_ => 64 * u) + (70 * u,),
      (left,) + y.columns.map(_ => right),
      ([],) + y.columns,
      y.rows,
    )
  }
  v(18 * u)
  text(size: 11.5 * u, fill: soft, p.text)
  note-of(p)
})

// The financing: the plan of the three years and the terms of each loan, the investments beside.
#let financing(p, number) = framed(p, number, {
  grid(
    columns: (1fr, 1fr),
    column-gutter: 32 * u,
    {
      heading-of("Plan de financement")
      v(6 * u)
      lined(
        (1fr,) + p.columns.map(_ => 67 * u),
        (left,) + p.columns.map(_ => right),
        ([],) + p.columns,
        p.rows,
      )
      if p.terms.len() > 0 {
        v(8 * u)
        set par(leading: 0.6em, spacing: 0.6em)
        for t in p.terms { par(text(size: 11.5 * u, fill: soft, t)) }
      }
    },
    {
      heading-of("Investissements")
      v(6 * u)
      lined((1fr, 80 * u, 70 * u), (left, right, right), ([], "Retenu", "Amorti"), p.investments)
    },
  )
  note-of(p)
})

// The scenarios side by side and the sensitivity, then the account of each, a line in its dash.
#let scenarios(p, number) = framed(p, number, {
  grid(
    columns: (1fr, 1fr),
    column-gutter: 32 * u,
    {
      heading-of(p.compared.heading)
      v(6 * u)
      lined(
        (1fr,) + p.compared.columns.map(_ => auto),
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
      lined(
        (1fr, 100 * u, 105 * u, 100 * u),
        (left, right, right, right),
        p.varied.head,
        p.varied.rows,
      )
      v(8 * u)
      text(size: 11.5 * u, fill: soft, p.varied.text)
    },
  )
  v(18 * u)
  heading-of(p.curve.heading)
  v(6 * u)
  curve-of(p.curve, 135)
  note-of(p)
})

// ---------- the dossier ----------

#for (at, p) in data.pages.enumerate() {
  let number = at + 1
  if p.kind == "cover" { cover(p) }
  else if p.kind == "project" { project(p, number) }
  else if p.kind == "sales" { sales(p, number) }
  else if p.kind == "sales-months" { sales-months(p, number) }
  else if p.kind == "assumptions" { assumptions(p, number) }
  else if p.kind == "assumptions-charges" { assumptions-charges(p, number) }
  else if p.kind == "charges" { charges(p, number) }
  else if p.kind == "income" { income(p, number) }
  else if p.kind == "cash" { cash(p, number) }
  else if p.kind == "cash-curve" { cash-curve(p, number) }
  else if p.kind == "cash-years" { cash-years(p, number) }
  else if p.kind == "financing" { financing(p, number) }
  else if p.kind == "scenarios" { scenarios(p, number) }
}
