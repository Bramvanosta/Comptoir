//! The drawings of the icons of the catalogue, which the dossier of the forecast draws the venue's
//! logo with (CPT-27.16).

use comptoir_icons::{IconKey, catalogue};

#[test]
fn every_icon_of_the_catalogue_is_drawn_as_svg_in_the_colour_given() {
    for icon in catalogue() {
        let svg = icon.svg("#5b2350");
        assert!(
            svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""),
            "{icon}"
        );
        assert!(svg.contains("stroke=\"#5b2350\""), "{icon}");
        assert!(
            svg.contains("<path") || svg.contains("<circle"),
            "{icon}: {svg}"
        );
        assert!(!svg.contains("className"), "{icon}: {svg}");
    }
}

#[test]
fn the_cupcake_is_drawn_with_its_elements_in_white() {
    let svg = IconKey::of("cupcake").expect("the cupcake").svg("white");
    assert!(svg.contains("stroke=\"white\""));
    assert!(svg.contains("<path d=\"M12 22v-9\"/>"), "{svg}");
    assert!(
        svg.contains("<circle cx=\"12\" cy=\"4\" r=\"2\"/>"),
        "{svg}"
    );
}
