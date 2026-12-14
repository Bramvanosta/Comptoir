//! The cases of `said-identifier.test.ts`, and those of the uses a refusal names
//! (`said-in-use.ts`), of the TypeScript kernel (removed in CPT-05.9).

use comptoir_kernel::{
    said_identifier, said_in_use, said_packaging_on, said_selling, said_sold_and_packaging_on,
    said_sold_on, said_used_by,
};

#[test]
fn the_refusal_that_names_what_a_channel_sells_names_three_products_then_counts_the_others() {
    let refused = "the channel \"Commande\" cannot be deleted";

    assert_eq!(
        said_selling(refused, &["the recipe \"Tarte exemple\""]),
        "the channel \"Commande\" cannot be deleted: it sells the recipe \"Tarte exemple\""
    );
    assert_eq!(
        said_selling(refused, &["a", "b", "c", "d", "e"]),
        "the channel \"Commande\" cannot be deleted: it sells a, b, c and 2 more"
    );
}

#[test]
fn the_refusal_that_names_where_an_article_is_sold_and_packaging_says_each_reason_it_has_once() {
    let refused = "the article \"Beurre exemple\" cannot be merged";

    assert_eq!(
        said_sold_and_packaging_on(
            refused,
            &["the channel \"Commande\""],
            &["a", "b", "c", "d"]
        ),
        "the article \"Beurre exemple\" cannot be merged: it is sold on the channel \"Commande\"; it is packaging on a, b, c and 1 more"
    );
    assert_eq!(
        said_sold_and_packaging_on(refused, &["the channel \"Commande\""], &[]),
        said_sold_on(refused, &["the channel \"Commande\""])
    );
    assert_eq!(
        said_sold_and_packaging_on(refused, &[], &["the channel \"Marché\""]),
        said_packaging_on(refused, &["the channel \"Marché\""])
    );
}

#[test]
fn an_identifier_is_repeated_whole_and_no_more_of_a_longer_text_than_an_identifier_has() {
    let identifier = "00000000-0000-4000-8000-0000000000c1";

    assert_eq!(said_identifier(identifier), identifier);
    assert_eq!(
        said_identifier(&format!("{identifier} and what a caller wrote after it")),
        identifier
    );
}

#[test]
fn an_identifier_is_cut_as_the_interface_counts_characters_and_never_inside_one() {
    // An emoji beyond the first plane of Unicode, written with two UTF-16 code units.
    let grinning = "\u{1F600}";

    assert_eq!(said_identifier(&"\u{E9}".repeat(36)), "\u{E9}".repeat(36));
    assert_eq!(said_identifier(&"\u{E9}".repeat(37)), "\u{E9}".repeat(36));
    // The emoji is the 36th and the 37th code units: a cut would split it, so it is left out.
    assert_eq!(
        said_identifier(&format!("{}{grinning}b", "a".repeat(35))),
        "a".repeat(35)
    );
}

#[test]
fn the_refusal_to_delete_an_object_in_use_names_each_use_up_to_three() {
    // Examples: a fictional supplier and its offers.
    assert_eq!(
        said_in_use(
            "the supplier \"Grossiste exemple\"",
            &["the offer \"Farine exemple T55, sac, 25 kg\""]
        ),
        "the supplier \"Grossiste exemple\" cannot be deleted: it is used by the offer \"Farine exemple T55, sac, 25 kg\""
    );
    assert_eq!(
        said_in_use("the article \"Sucre exemple\"", &["a", "b", "c"]),
        "the article \"Sucre exemple\" cannot be deleted: it is used by a, b, c"
    );
}

#[test]
fn the_refusal_that_names_the_uses_of_an_object_names_three_then_counts_the_others() {
    assert_eq!(
        said_used_by(
            "the article \"Farine exemple T55\" cannot become packaging",
            &["a", "b", "c", "d", "e"]
        ),
        "the article \"Farine exemple T55\" cannot become packaging: it is used by a, b, c and 2 more"
    );
}

#[test]
fn the_refusal_that_names_the_uses_of_an_object_counts_a_fourth_use_as_one_more() {
    assert_eq!(
        said_used_by(
            "the article \"Farine exemple T55\" cannot become packaging",
            &["a", "b", "c", "d"]
        ),
        "the article \"Farine exemple T55\" cannot become packaging: it is used by a, b, c and 1 more"
    );
}

#[test]
fn the_refusal_that_names_the_channels_an_object_is_sold_on_names_three_then_counts_the_others() {
    assert_eq!(
        said_sold_on(
            "the recipe \"Tarte exemple\" cannot be deleted",
            &["the channel \"Commande\"", "the channel \"Marché\""]
        ),
        "the recipe \"Tarte exemple\" cannot be deleted: it is sold on the channel \"Commande\", the channel \"Marché\""
    );
    assert_eq!(
        said_sold_on(
            "the article \"Limonade exemple\" cannot become packaging",
            &["a", "b", "c", "d"]
        ),
        "the article \"Limonade exemple\" cannot become packaging: it is sold on a, b, c and 1 more"
    );
}

#[test]
fn the_refusal_that_names_the_channels_an_article_is_packaging_on_names_three_then_counts_the_others()
 {
    assert_eq!(
        said_packaging_on(
            "the article \"Boîte exemple\" cannot be deleted",
            &["the channel \"Commande\"", "the channel \"Marché\""]
        ),
        "the article \"Boîte exemple\" cannot be deleted: it is packaging on the channel \"Commande\", the channel \"Marché\""
    );
    assert_eq!(
        said_packaging_on(
            "the article \"Boîte exemple\" cannot stop being packaging",
            &["a", "b", "c", "d"]
        ),
        "the article \"Boîte exemple\" cannot stop being packaging: it is packaging on a, b, c and 1 more"
    );
}
