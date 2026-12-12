//! PlayStation prompts: the PS5 build's own icon movie in place of the
//! title's.
//!
//! Both builds draw every prompt from one icon movie, `input_icons`, whose
//! sprites are classes named for their icon numbers: the Series build asks
//! for `platform_xbsx.input_icons.Main_Button_%d`, the PS5 build for
//! `platform_ps5.input_icons.Main_Button_%d`, and the two movies have the
//! same 38 numbers for the same controls (4 to 11 the direction pad, 12 to
//! 29 and 58 and 59 the sticks, 30 to 33 the face buttons, 34 to 37 the
//! shoulders and triggers, 38 Options or Menu, 39 the touchpad or View). So
//! the title is handed the PS5's movie, every icon exactly as the PS5 draws
//! it: the cross, circle, square and triangle, L1 to R3, the touchpad,
//! Options and the direction pad.

use super::Refusal;

/// The PS5 build's icon movie (`data_concat.rpf`, the 28,016-byte movie
/// named `6f9ddf0223b2b112`, as the Series build names its own), its
/// classes' `platform_ps5` renamed `platform_xbsx` so that the title finds
/// them: in its frame label, export and class tables, and in its script's
/// string pool (118 names). Nothing else of it is changed.
const PS5_ICONS: &[u8] = include_bytes!("ps5-input-icons.gfx");

/// The PS5's icon movie when `movie` is the title's, which alone is
/// replaced.
pub(crate) fn playstation(movie: &[u8]) -> Result<Vec<u8>, Refusal> {
    super::read_icons(movie)?;
    Ok(PS5_ICONS.to_vec())
}

#[cfg(test)]
mod tests {
    use larp_formats::gfx::Movie;

    use super::super::Style;
    use super::*;

    #[test]
    fn the_ps5_movie_is_an_icon_movie_named_as_the_title_asks() {
        // It reads as the icon movie, so the title's own would be replaced
        // by it, and being itself one, it would be replaced by itself.
        assert!(super::super::read_icons(PS5_ICONS).is_ok());
        assert_eq!(
            Style::PlayStation.redraw(PS5_ICONS, &|_| None).unwrap(),
            PS5_ICONS
        );
        let movie = Movie::parse(PS5_ICONS).unwrap();
        let classes = movie.classes().unwrap();
        let mut numbers: Vec<u32> = classes
            .iter()
            .filter_map(|(_, name)| {
                let name = std::str::from_utf8(name).ok()?;
                name.strip_prefix("platform_xbsx.input_icons.Main_Button_")?
                    .parse()
                    .ok()
            })
            .collect();
        numbers.sort_unstable();
        let expected: Vec<u32> = (4..=39).chain([58, 59]).collect();
        assert_eq!(numbers, expected);
        assert!(!PS5_ICONS.windows(12).any(|w| w == b"platform_ps5"));
    }

    #[test]
    fn other_movies_are_refused() {
        assert_eq!(playstation(b"GFX"), Err(Refusal::NotIconMovie));
    }
}
