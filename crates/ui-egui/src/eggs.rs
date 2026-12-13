//! Hidden extras for the suite's home port (Jolly Roger Office): John R. Rogers High School, the
//! Rogers Pirates, and the Hillyard neighbourhood of Spokane around it. They only add chrome:
//! cells, formulas, commands and file formats are untouched.
//!
//! - With pirate speak on, a selection whose Sum shows one of Hillyard's years (1892, 1924, 1932)
//!   gets a note beside the status bar's statistics.
//! - Clicking the icon in Help › About three times opens the Hillyard ledger.
//!
//! The history was checked against the school's National Register listing, HistoryLink and the
//! Spokesman-Review's "Then and Now" columns (2026-12).

/// The years the status bar knows, with their notes.
const YEARS: [(f64, &str); 3] = [
    (1892.0, "1892: the year Hillyard was platted around the Great Northern rail yards."),
    (1924.0, "1924: the year Hillyard joined Spokane."),
    (1932.0, "1932: the year Rogers High opened. Go Pirates!"),
];

/// The note for a Sum statistic as the status bar shows it (`value` is the part after "Sum: ",
/// already formatted): the year it reads as, if it is one of Hillyard's. Group separators and
/// currency signs are ignored; a fraction, a percentage or any other number is not a year.
pub fn year_note(value: &str) -> Option<&'static str> {
    let v = value.trim();
    if v.contains('%') {
        return None;
    }
    let digits: String = v.chars().filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
    let n: f64 = digits.parse().ok()?;
    YEARS.iter().find(|(year, _)| *year == n).map(|(_, note)| *note)
}

/// How many clicks on the About box's icon open the Hillyard ledger.
pub const LEDGER_CLICKS: u32 = 3;
/// The Hillyard ledger's heading.
pub const LEDGER_HEADING: &str = "The Hillyard ledger";
/// The Hillyard ledger, one entry a line.
pub const LEDGER: [&str; 5] = [
    "1892: Hillyard is platted beside Jim Hill's Great Northern rail yards, northeast of Spokane.",
    "1924: Hillyard joins Spokane, and its schools join the Spokane district.",
    "1932: John R. Rogers High School opens on Wellesley Avenue. Hillyard High's blue-and-white Panthers become the purple-and-gold Pirates.",
    "2011: Rogers High is listed on the National Register of Historic Places.",
    "Balance carried forward: Hillyard Tech, still counting in Hillyard. Go Pirates!",
];

/// Count a click on the About box's icon; true once the ledger is open. Kept in egui's memory
/// for the session.
pub fn about_click(ctx: &egui::Context, clicked: bool) -> bool {
    let id = egui::Id::unique("jolly-roger.eggs.about");
    ctx.data_mut(|d| {
        let n = d.get_temp_mut_or_default::<u32>(id);
        if clicked {
            *n = n.saturating_add(1);
        }
        *n >= LEDGER_CLICKS
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hillyard_years_read_through_their_formatting() {
        for shown in ["1932", "1,932", "$1,932.00", " 1932 "] {
            assert!(year_note(shown).is_some_and(|n| n.contains("Rogers")), "{shown}");
        }
        assert!(year_note("1892").is_some() && year_note("1,924").is_some());
    }

    #[test]
    fn other_numbers_are_not_years() {
        for shown in ["1933", "19.32", "1932%", "-1932", "", "abc", "1932.5", "1.932.000"] {
            assert_eq!(year_note(shown), None, "{shown}");
        }
    }

    #[test]
    fn about_ledger_opens_on_the_third_click() {
        let ctx = egui::Context::default();
        assert!(!about_click(&ctx, true));
        assert!(!about_click(&ctx, true));
        assert!(about_click(&ctx, true));
        assert!(about_click(&ctx, false), "stays open");
    }
}
