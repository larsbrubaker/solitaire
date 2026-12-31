//! Breaks a hand's status into the rows kept for it above the table.

/// Smaller than this is hard to read; longer text takes another row instead.
const MIN_SIZE: f64 = 12.;
const SEPARATOR: &str = "  ·  ";

/// The lines to show and their font size. `parts` (title, progress, prompt)
/// each start a line while the rows last and run on after that. The title,
/// which comes first, goes when the rest would otherwise shrink below
/// [`MIN_SIZE`]. `width_of` measures a line at a font size of 1.
pub(super) fn fit(
    parts: [&str; 3],
    rows: usize,
    width: f64,
    size: f64,
    width_of: &dyn Fn(&str) -> f64,
) -> (Vec<String>, f64) {
    let parts: Vec<_> = parts.into_iter().filter(|p| !p.is_empty()).collect();
    let apart = |size| {
        let wrapped = parts.iter().map(|p| wrap(p, width / size, width_of));
        wrapped.flatten().collect::<Vec<_>>()
    };
    let joined = |parts: &[&str], size| wrap(&parts.join(SEPARATOR), width / size, width_of);
    let mut size = size.max(MIN_SIZE);
    loop {
        for lines in [apart(size), joined(&parts, size)] {
            if lines.len() <= rows {
                return (lines, size);
            }
        }
        if size <= MIN_SIZE {
            break;
        }
        size = (size - 1.).max(MIN_SIZE);
    }
    let mut lines = joined(&parts[1..], size);
    if lines.len() > rows {
        // The painter squeezes a line that is still too long.
        let rest = lines.split_off(rows - 1);
        lines.push(rest.join(" "));
    }
    (lines, size)
}

/// Break `text` into lines at most `width` wide, without a separator left
/// dangling at either end of one.
fn wrap(text: &str, width: f64, width_of: &dyn Fn(&str) -> f64) -> Vec<String> {
    if width_of(text) <= width {
        return vec![text.into()];
    }
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let line = lines.last_mut().expect("starts with one line");
        let longer = format!("{line} {word}");
        if line.is_empty() {
            *line = word.into();
        } else if width_of(&longer) <= width {
            *line = longer;
        } else {
            lines.push(word.into());
        }
    }
    for line in &mut lines {
        *line = line.trim_matches([' ', '·']).into();
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CascadiaCode is monospaced: every character is 0.586 em wide.
    fn width_of(line: &str) -> f64 {
        line.chars().count() as f64 * 0.586
    }

    const PROGRESS: &str = "104 on foundations · 123 plays · 1 of 2 redeals · 50 in stock";
    const PROMPT: &str = "Tap the highlighted foundation to choose another move.";

    #[test]
    fn the_longest_status_stays_readable_on_phones() {
        for (window, rows) in [(390., 4), (320., 4), (500., 2), (844., 1), (1024., 1)] {
            for title in ["Alhambra", "Beleaguered Castle"] {
                let width = window - 12.;
                let (lines, size) = fit([title, PROGRESS, PROMPT], rows, width, 14., &width_of);
                assert!(size >= 12. && lines.len() <= rows, "{window}: {lines:?}");
                for line in &lines {
                    assert!(width_of(line) * size <= width, "{window}: {line}");
                    assert!(!line.starts_with('·') && !line.ends_with('·'));
                }
                let shown = lines.join(" ");
                assert!(shown.contains("50 in") && shown.ends_with("move."));
            }
        }
    }

    #[test]
    fn short_status_puts_each_part_on_its_own_line() {
        let (lines, size) = fit(["Golf", "35 left", ""], 4, 378., 14., &width_of);
        assert_eq!((lines, size), (vec!["Golf".into(), "35 left".into()], 14.));
        let (lines, _) = fit(["Golf", "35 left", "Play."], 1, 832., 14., &width_of);
        assert_eq!(lines, ["Golf  ·  35 left  ·  Play."]);
    }
}
