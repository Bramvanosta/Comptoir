//! The wire types of the undo of a write (CPT-16.9): a write of the journal as the inspector of
//! Activité shows it before it is undone, what its undo would bring back, and why it would not.

use serde::Serialize;
use specta::Type;

use super::deletions::UndoReason;
use super::journal::{JournalAction, JournalNamesShown, JournalSaid};

/// A write of the journal read to undo, as the inspector and the sheet "Annuler ce changement ?"
/// show it: its objects, each with its values before and after the write, whether it undoes and
/// else why (`notUndone`), what its undo brings back, said whole (`said`: `Le prix de 9,70 € du
/// 30 nov. est retiré : 9,40 € redevient le prix actuel de Beurre doux 82 %. 6 recettes changent
/// de coût.`, `null` when it does not undo), and the recipes it changes, counted (`6 recettes`):
/// for a write of purchase prices or of a preferred offer, those whose cost per unit changes, each
/// with it now and after the undo; for any other, those its objects reach, named without a figure.
/// Its header (CPT-16.13): the icon of the recipe or the article it is about as the catalogue keys
/// it, `null` for any other object or one gone, its title, the object the line of the journal
/// names (`Beurre doux 82 %`), and its subtitle, what was done, by whom and when (`Ajouté par
/// Assistant exemple aujourd'hui à 14:12`, `Annulé par ce poste aujourd'hui à 14:31`); the write
/// it undoes, when it is an undo, whose own undo brings that write back ("Rétablir le
/// changement"); and what the banner says once it is undone (`Changement de Assistant exemple
/// annulé`). Nothing is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownWriteToUndo {
    pub write: String,
    pub undoes: Option<String>,
    pub icon: Option<String>,
    pub title: String,
    pub subtitle: String,
    pub undone_shown: String,
    pub objects: Vec<ShownObjectOfAWrite>,
    pub not_undone: Option<WriteNotUndoneShown>,
    pub said: Option<String>,
    pub recipes_shown: String,
    pub recipes: Vec<RecipeOfAnUndo>,
}

/// An object of a write, as the inspector shows it: which sentences of the catalog name its kind
/// and what was done to it, the names they say, as the journal says them, and each value the write
/// changed, before and after it; the icon of the article or the recipe a component is made of, as
/// the catalogue keys it, `null` for any other object or one gone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownObjectOfAWrite {
    pub icon: Option<String>,
    pub said: JournalSaid,
    pub action: JournalAction,
    pub names_shown: JournalNamesShown,
    pub values: Vec<ShownValueOfAWrite>,
}

/// A value of an object, written, before and after the write: `Prix`, `9,40 €`, `9,70 €`; `null`
/// on the side where it has none (an object created has nothing before). Its row in the inspector
/// (CPT-16.13): a component titled by what it is (`Crème citron`), the value under it in lower
/// case (`quantité`); a price or an offer titled by the value (`Prix`), its supplier under it
/// (`Laiterie exemple`); any other object titled by the value alone. A component added to a
/// recipe or removed from it is one row, `whole`, which no value before or after follows: titled
/// by what it is with its quantity (`bicarbonate alimentaire, 4 g`), `Ajouté` or `Retiré` under it
/// (acceptance of 0.3.0-rc.2, CPT-34); `null` for a value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ShownValueOfAWrite {
    pub label: String,
    pub title: String,
    pub detail: Option<String>,
    pub before: Option<String>,
    pub after: Option<String>,
    pub whole: Option<WholeObjectChange>,
}

/// What the write did to an object its row shows whole: added it, or removed it, which the row
/// strikes through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum WholeObjectChange {
    Added,
    Removed,
}

/// Why a write does not undo, and the sentence that says it, written by the core:
/// `Crème citron a changé depuis, à 15:02. Annule d'abord ce changement-là.`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WriteNotUndoneShown {
    pub reason: UndoReason,
    pub said: String,
}

/// A recipe an undo changes: its name, and, for a write of prices, the unit its cost is per
/// (`par pièce`, `au moins, par pièce` when its cost misses something) with its cost per unit now
/// (`3,75 €`) and after the undo (`3,74 €`); `null` for a recipe named without a figure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecipeOfAnUndo {
    pub recipe_id: String,
    pub name: String,
    pub detail: Option<String>,
    pub now: Option<String>,
    pub after: Option<String>,
}

/// A write undone (CPT-16.13): the write of its undo, as the line of the journal names it, whose
/// own undo brings the write back ("Rétablir").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WriteUndone {
    pub write: String,
}
