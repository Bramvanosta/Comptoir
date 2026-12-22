//! The lexicon of the catalogue: the icon a name suggests (AC1 of CPT-25.7) and the icons a search
//! finds (AC5). The names are examples.

use comptoir_icons::{IconKey, catalogue, searched, suggested_for};

fn suggested(name: &str) -> Option<&'static str> {
    suggested_for(name).map(IconKey::as_str)
}

#[test]
fn ac1_a_name_suggests_the_icon_of_its_first_word() {
    assert_eq!(suggested("Beurre doux 82 %"), Some("beurre"));
    assert_eq!(suggested("Crème fraîche"), Some("creme"));
    assert_eq!(suggested("Tarte au citron"), Some("tarte"));
    assert_eq!(suggested("Zeste de citron"), Some("citron"));
}

#[test]
fn ac1_a_name_no_keyword_matches_suggests_none() {
    assert_eq!(suggested("Exemple 42"), None);
    assert_eq!(suggested("de la"), None);
    assert_eq!(suggested(""), None);
}

#[test]
fn accents_capitals_ligatures_and_plurals_do_not_count() {
    assert_eq!(suggested("CRÈME"), Some("creme"));
    assert_eq!(suggested("creme"), Some("creme"));
    assert_eq!(suggested("Œufs frais"), Some("egg"));
    assert_eq!(suggested("Choux"), Some("chou"));
    assert_eq!(suggested("Citrons jaunes"), Some("citron"));
}

#[test]
fn among_the_icons_of_one_word_the_one_whose_keywords_the_name_holds_all_wins() {
    // `pain` is the bread and the pain au chocolat: the name holds both words of the second.
    assert_eq!(suggested("Pain au chocolat"), Some("pain-au-chocolat"));
    assert_eq!(suggested("Pain de campagne"), Some("baguette"));
    // `sucre` is sugar and the sucre d'orge.
    assert_eq!(suggested("Sucre d'orge"), Some("candy-cane"));
    assert_eq!(suggested("Sucre glace"), Some("sucre"));
    // `the` is the tea in leaves, the tea bag and the cup of tea: none is held whole, the first of
    // the catalogue wins.
    assert_eq!(suggested("Thé vert"), Some("the"));
}

#[test]
fn the_name_of_an_appliance_suggests_its_appliance() {
    assert_eq!(suggested("Four ventilé"), Some("four"));
    // `plaque` is the hob and the baking tray: `induction` is a keyword of the hob alone.
    assert_eq!(suggested("Plaque à induction"), Some("plaque-cuisson"));
    assert_eq!(suggested("Bouilloire"), Some("bouilloire"));
    assert_eq!(
        suggested("Cellule de refroidissement"),
        Some("cellule-refroidissement")
    );
    assert_eq!(suggested("Réfrigérateur"), Some("refrigerator"));
    assert_eq!(suggested("Congélateur coffre"), Some("congelateur"));
    // `cafe` is the coffee and the coffee machine: the coffee alone holds every keyword of its own.
    assert_eq!(suggested("Machine à café"), Some("machine-a-cafe"));
    assert_eq!(suggested("Café en grains"), Some("coffee"));
}

#[test]
fn a_little_word_of_french_matches_nothing() {
    // `de` is a keyword of the cul-de-poule, the coconut and the part of cake.
    assert_eq!(suggested("Exemple de exemple"), None);
}

#[test]
fn a_key_of_the_catalogue_is_known_and_any_other_text_is_not() {
    assert_eq!(IconKey::of("beurre").map(IconKey::name), Some("Beurre"));
    assert_eq!(
        IconKey::of("chou").map(IconKey::name),
        Some("Chou, chouquette")
    );
    assert_eq!(IconKey::of("Beurre"), None);
    assert_eq!(IconKey::of("exemple"), None);
    assert_eq!(IconKey::of(""), None);
}

#[test]
fn the_catalogue_holds_each_icon_once() {
    let keys: Vec<&str> = catalogue().map(IconKey::as_str).collect();
    assert_eq!(keys.len(), 177);
    let mut unique = keys.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), keys.len());
}

#[test]
fn ac5_the_icons_that_begin_with_the_search_come_first() {
    let keys =
        |text: &str| -> Vec<&str> { searched(text).into_iter().map(IconKey::as_str).collect() };
    assert_eq!(keys("citr"), ["citron"]);
    // "Rondelle d'agrume" begins with it; "Macaron" and "Citron" only hold it, in the order of the
    // catalogue.
    assert_eq!(keys("ron"), ["citron-tranche", "macaron", "citron"]);
}

#[test]
fn a_search_compares_without_accents_and_finds_every_icon_when_empty() {
    let found: Vec<&str> = searched("CRÈME").into_iter().map(IconKey::as_str).collect();
    assert_eq!(found.first(), Some(&"creme"));
    assert_eq!(searched("").len(), 177);
    assert!(searched("exemple introuvable").is_empty());
}

#[test]
fn cpt_25_24_a_name_proposes_its_icon_then_those_of_its_words_then_those_it_finds() {
    let proposed = |text: &str| -> Vec<&str> {
        comptoir_icons::proposed(text)
            .into_iter()
            .map(IconKey::as_str)
            .collect()
    };
    assert_eq!(proposed("Flan vanille"), ["flan", "vanille"]);
    assert_eq!(proposed("Beurre doux 82 %"), ["beurre"]);
    assert_eq!(
        proposed("tarte"),
        ["tarte", "pizza", "cercle", "tartelette"]
    );
    assert_eq!(proposed("tartel"), ["tartelette"]);
    assert_eq!(proposed("").len(), 177);
}

#[test]
fn an_icon_answers_to_the_words_the_catalogue_adds_to_its_name() {
    assert_eq!(suggested("Graines de pavot"), Some("nut"));
    assert_eq!(suggested("Viennoiseries"), Some("croissant"));
}
