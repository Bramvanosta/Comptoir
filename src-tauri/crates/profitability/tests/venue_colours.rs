//! The colours of a venue (CPT-27.25 AC3): each of the set dark enough for the white of the logo on
//! it, and for its grey, printed in black and white, to stay visible against the white of the page,
//! with the values of the tokens `venue-<key>` of Prune A.

use std::collections::HashSet;

use comptoir_profitability::VenueColour;

/// The contrast WCAG asks of text: 4.5 to 1.
const TEXT_CONTRAST: f64 = 4.5;

/// The relative luminance of a colour of sRGB, as WCAG 2 computes it.
fn luminance([red, green, blue]: [u8; 3]) -> f64 {
    let linear = |channel: u8| {
        let c = f64::from(channel) / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
}

/// The contrast of white against a colour, as WCAG 2 computes it.
fn white_against(rgb: [u8; 3]) -> f64 {
    (1.0 + 0.05) / (luminance(rgb) + 0.05)
}

/// The grey a print in black and white gives a colour: its luma, 0.299 R + 0.587 G + 0.114 B, as
/// a printer's driver and a conversion to greyscale weigh the channels.
fn printed_grey([red, green, blue]: [u8; 3]) -> [u8; 3] {
    let luma = 0.299 * f64::from(red) + 0.587 * f64::from(green) + 0.114 * f64::from(blue);
    let grey = luma.round().clamp(0.0, 255.0) as u8;
    [grey, grey, grey]
}

/// AC3: white on every colour of the set keeps a contrast of 4.5 at least, and so does the white
/// of the page against its grey printed in black and white: the white of the logo and of the cover
/// still reads, and a thin rule stays visible.
#[test]
fn white_reads_on_every_colour_and_on_its_grey_printed_in_black_and_white() {
    for colour in VenueColour::ALL {
        let on_colour = white_against(colour.rgb());
        let on_grey = white_against(printed_grey(colour.rgb()));

        assert!(
            on_colour >= TEXT_CONTRAST,
            "{}: white on it at {on_colour:.2}",
            colour.key()
        );
        assert!(
            on_grey >= TEXT_CONTRAST,
            "{}: white against its grey at {on_grey:.2}",
            colour.key()
        );
    }
}

/// The figures the tokens say of each colour, to two decimals: white on it, then against its grey.
#[test]
fn the_contrasts_are_those_the_tokens_say() {
    let said: Vec<(&str, String, String)> = VenueColour::ALL
        .into_iter()
        .map(|colour| {
            (
                colour.key(),
                format!("{:.2}", white_against(colour.rgb())),
                format!("{:.2}", white_against(printed_grey(colour.rgb()))),
            )
        })
        .collect();

    let expected = [
        ("plum", "11.66", "11.55"),
        ("raspberry", "7.03", "7.81"),
        ("brick", "6.91", "7.69"),
        ("caramel", "5.91", "6.29"),
        ("olive", "6.56", "7.11"),
        ("forest", "6.35", "7.57"),
        ("teal", "6.29", "7.94"),
        ("navy", "8.04", "8.72"),
    ]
    .map(|(key, white, grey)| (key, white.to_string(), grey.to_string()));
    assert_eq!(said, expected);
}

/// Eight colours, each its own key and value, the plum of the mockups first; each found by its
/// key, and nothing else.
#[test]
fn the_set_holds_eight_colours_the_plum_first() {
    let keys: HashSet<&str> = VenueColour::ALL.into_iter().map(VenueColour::key).collect();
    let values: HashSet<String> = VenueColour::ALL.into_iter().map(VenueColour::hex).collect();

    assert_eq!((keys.len(), values.len()), (8, 8));
    assert_eq!(VenueColour::ALL[0], VenueColour::Plum);
    assert_eq!(VenueColour::Plum.hex(), "#5b2350");
    for colour in VenueColour::ALL {
        assert_eq!(VenueColour::of(colour.key()), Some(colour));
    }
    assert_eq!(VenueColour::of("Plum"), None);
    assert_eq!(VenueColour::of("#5b2350"), None);
}

/// Each colour has the value of its token in the tokens of the interface, which Prune A writes.
#[test]
fn each_colour_is_its_token_of_prune_a() {
    let tokens = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../packages/ui/src/tokens.css"
    ))
    .expect("the tokens of the interface");

    for colour in VenueColour::ALL {
        let declared = format!("--venue-{}: {};", colour.key(), colour.hex());
        assert!(tokens.contains(&declared), "{declared}");
    }
}
