# Purchasing

## What it holds

- An **article** is what the venue buys: a name, a type (`ingredient`, `packaging`,
  `resold_as_it_is`), a unit (`gram`, `kilogram`, `millilitre`, `litre`, `piece`), and the weight of
  a piece or of a litre when known, which lets a quantity convert between units.
- A **supplier** sells offers. An **offer** is an article sold by a supplier in a pack
  (`packSize`), with optional details: pack name, brand, range, label, link, note.
- A **purchase price** is the price of an offer's pack excluding tax, from a day. The current
  price of an offer is the one with the latest date up to today: a price dated tomorrow waits.
- The **unit price** of an article is the price of its preferred offer divided by its pack size.
  When there is none, `not_priced` says why: `no_offer`, `no_price` or `pack_does_not_convert`.
- **Variants** split an article sold in kinds that cost differently (an example: a flour of two
  types). Each variant has its offers and its preferred offer; one variant is the variant for the
  article, which gives the article its unit price.
- The **facts for the label** of an ingredient or a product resold: the allergens of Annex II it
  contains, a gluten with its cereals and fruits à coque with their nuts (an example: "Gluten
  (blé)"), the allergens it may hold as traces, its seven values per 100 g with their source, and
  its name on the label, its allergens between asterisks. Until they are typed they are "Pas
  saisis", which is not "aucun", and every recipe that holds the article is incomplete.

## Reading

- `list_articles`: every article with its unit price today, or why it has none.
- `read_article`: one article, its offers with their details, its variants, and its facts for the
  label with every key `change_article` takes.
- `list_purchase_prices_of_offer`: the price history of one offer.
- `list_suppliers`: the suppliers.

## The supplier report

What the application's supplier report shows, each figure and sentence as it writes them, since a
day (`since`, the first day of the month two months before today's when left out):

- `read_supplier_report`: what is bought from each supplier, the articles cheaper at another
  supplier, and the prices changed since the day with the recipes they reach and those under their
  target on a channel. To answer which prices rose, start there.
- `read_purchases_of_supplier`: what is bought from one supplier, and the prices of each offer
  since the day, with their changes.
- `compare_offers_of_article`: the offers of an article compared with its preferred one, and what
  retaining another would change to the recipes. `choose_preferred_offer` retains it.
- `read_last_price_change_of_article`: what the last change of the price of an article did to the
  costs and the margins of its recipes.

Each answers `exact` beside, the amounts in euros and the changes in percent as exact numbers, each
offer and each recipe by its identifier. A `channelId` none has is refused.

## Invoices and spending

The supplier invoices a person dropped in the application, read by AI at their asking, reviewed
and recorded by them, each recording writing the prices of its lines:

- `list_invoices`: the invoices, those to read and to review first, then the latest first, of one
  supplier (`supplierId`) or holding a text (`search`).
- `read_invoice`: one invoice, its lines with what each is linked to, and in `exact` the price
  each line wrote when the invoice was recorded (`wrote`) or the price of its offer it matched
  (`matched`), each by its purchase price. Never the file itself.
- `read_spending`: what was spent at each supplier over a month, three or twelve, read from the
  invoices recorded, and with `supplierId` that supplier's months and what is bought there most.
  To answer what was spent where, start there.

An invoice is read and recorded by a person in the application: no tool sends a file to be read,
reads one, or records an invoice. Tell the person to drop it on Factures.

## Writing

- `create_article`, `change_article`.
- `change_article` also types the facts for the label: `allergens` (`[]` for none), `cereals` and
  `nutKinds` for a gluten or fruits à coque, `traces`, the seven values of `nutrition` given
  together with `valuesSource`, and `labelName`. Type them from the label or the sheet of the
  product, never guess: an allergen left out is worse than one not typed. {product} draws a
  recipe's allergens and values from its articles (see `recipes`), so typing an article completes
  every recipe that holds it.
- `create_supplier`, `change_supplier`.
- `add_offer` (with `variantId` for an article with variants), `change_offer`,
  `choose_preferred_offer`.
- `create_variants` turns an article without variants into one with two, `add_variant`,
  `change_variant`, `choose_variant_for_article`.
- `add_purchase_price` for a new price from a day, `correct_purchase_price` for a price typed wrong.
- `add_supplier_prices` for the new prices of several offers of one supplier from one day, such as
  a new price list: it does not add them at once but leaves one request to validate in Activité,
  which adds every price once a person accepts it. The list is refused whole, at once, naming the
  path of the price refused (`prices.3.offerId`, `prices.3.amount`): an amount that is no
  decimal, an offer of another supplier, an offer none has, an offer that has a price that day
  already, an offer given twice in the list. A path counts the prices from 0, a message and a
  sentence from 1: `prices.3` is the price 4 of the list. A single price goes through
  `add_purchase_price`, applied at once.

## Moving an offer and merging two articles

- `move_offer` moves an offer, with its prices, to another article (into one of its variants when
  it has some), applied at once. The preferred offer of an article that has other offers is not
  moved until another is chosen, nor an offer a recipe is pinned on.
- `preview_article_merge` reads what merging an article into another would change: the recipes
  that follow it with their cost once merged, the offers moved, the offer kept as preferred.
- `merge_articles` does not merge: a merge deletes the article merged and changes every recipe
  that holds it, so it waits for a person. It leaves a request to validate in Activité, changes
  nothing until a person accepts it there, and answers what the merge would change. Tell the
  person it waits for them.

## Changing the unit of an article

- `change_article` keeps the unit of an article. `preview_article_dose` reads what dosing it in
  another unit would change: what still converts stays as typed, a row that would stop converting
  takes the value given in `values`, a packaging always takes its quantity per piece in the new
  unit, and each invoice still to review whose line holds the article is named in `invoices`: it
  stays to review, and its line is checked again in the new unit when it is recorded. An article
  sold on a channel stays in pieces.
- `change_article_dose` does not change the unit: the change rewrites the offers, the recipes and
  the packaging of the article at once, so it waits for a person, as `merge_articles` does. It
  leaves a request to validate in Activité, changes nothing until a person accepts it there, which
  makes it in one change Activité undoes whole, and answers what the change would do. A change the
  rules refuse is refused at once and nothing is asked. Tell the person it waits for them.

## Deleting

- `delete_article`, `delete_variant`, `delete_offer`, `delete_supplier` and
  `remove_purchase_price` do not delete: each leaves a request to validate in Activité, as
  `merge_articles` does, and changes nothing until a person accepts it there. A deletion the rules
  refuse is refused at once and nothing is asked: an article that has offers or that a recipe
  holds, a variant that holds offers, the preferred offer of an article that has others, an offer a
  recipe is pinned on, a supplier that has offers. Tell the person it waits for them.

To price a new article: `create_article`, `create_supplier` if new, then `add_offer` with its
`price`, which adds the offer and its first price together. The first offer of an article becomes
its preferred one.
