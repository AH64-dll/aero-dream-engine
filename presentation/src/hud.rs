//! A tiny original 3×5 bitmap font, overlaid in capture space. Uppercase intentional.
fn glyph(c: char) -> [u8; 5] {
    match c {
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [5, 7, 7, 5, 5],
        'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4],
        'Q' => [2, 5, 5, 7, 3],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [6, 1, 2, 4, 7],
        '3' => [6, 1, 2, 1, 6],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 6, 1, 6],
        '6' => [3, 4, 6, 5, 2],
        '7' => [7, 1, 2, 2, 4],
        '8' => [2, 5, 2, 5, 2],
        '9' => [2, 5, 3, 1, 6],
        ':' => [0, 2, 0, 2, 0],
        '-' => [0, 0, 7, 0, 0],
        '/' => [1, 1, 2, 4, 4],
        _ => [0; 5],
    }
}
#[cfg(test)]
pub fn panel(p: &mut [[u8; 4]], w: u32, h: u32, s: &str) {
    panel_impl(p, w, h, s, false, Style::default())
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Style {
    pub scale: u32,
    pub contrast: bool,
}
pub(super) fn panel_impl(p: &mut [[u8; 4]], w: u32, h: u32, s: &str, mask: bool, style: Style) {
    if s.contains('\n') {
        pause_card(p, w, h, s, style);
        return;
    }
    let sc = if style.scale == 0 {
        (w / 320).clamp(1, 3)
    } else {
        style
            .scale
            .min(5)
            .min((w / 100).max(1))
            .min((h / 30).max(1))
    };
    let x0 = 4 * sc;
    let first_baseline = h.saturating_sub(10 * sc);
    let limit = (w.saturating_sub(2 * x0) / (sc * 4)) as usize;
    if limit == 0 {
        return;
    }
    let row_height = 9 * sc;
    let capacity = (first_baseline / row_height + 1).min(3) as usize;
    let lines = prompt_lines(s, limit, capacity);
    let top = first_baseline.saturating_sub(row_height * lines.len().saturating_sub(1) as u32);
    for (row, line) in lines.iter().enumerate() {
        let y0 = top + row as u32 * row_height;
        for y in y0.saturating_sub(2 * sc)..(y0 + 7 * sc).min(h) {
            for x in 0..((line.len() as u32 * 4 + 7) * sc).min(w) {
                let r = &mut p[(y * w + x) as usize];
                if style.contrast {
                    *r = [0, 0, 0, 255];
                    continue;
                }
                if mask {
                    *r = [0, 0, 0, 128];
                    continue;
                }
                r[0] /= 4;
                r[1] /= 4;
                r[2] /= 3;
            }
        }
        text(
            p,
            (w, h),
            (x0, y0),
            sc,
            line.iter().copied(),
            [213, 247, 241, 255],
        );
    }
}
fn prompt_lines(s: &str, columns: usize, lines: usize) -> Vec<Vec<char>> {
    let mut rest: Vec<_> = s
        .chars()
        .take(columns.saturating_mul(lines).saturating_mul(2))
        .collect();
    let mut out = Vec::new();
    while out.len() < lines && !rest.is_empty() {
        let mut width = columns.min(rest.len());
        if width < rest.len() && !rest[width].is_whitespace() && !rest[width - 1].is_whitespace() {
            if let Some(sep) = rest[..width].iter().rposition(|c| c.is_whitespace()) {
                if sep > 0 {
                    width = sep;
                }
            }
        }
        out.push(rest.drain(..width).collect());
        let indent = rest.iter().take_while(|c| c.is_whitespace()).count();
        rest.drain(..indent);
    }
    out
}
fn text(
    p: &mut [[u8; 4]],
    (w, h): (u32, u32),
    (x0, y0): (u32, u32),
    sc: u32,
    chars: impl Iterator<Item = char>,
    color: [u8; 4],
) {
    for (i, c) in chars.enumerate() {
        for (y, row) in glyph(c.to_ascii_uppercase()).iter().enumerate() {
            for x in 0..3 {
                if row & (4 >> x) != 0 {
                    for b in 0..sc {
                        for a in 0..sc {
                            let px = x0 + (i as u32 * 4 + x) * sc + a;
                            let py = y0 + y as u32 * sc + b;
                            if px < w && py < h {
                                p[(py * w + px) as usize] = color
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A player's semantic view of the encounter. No HP counters or hidden target details.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeartPhase {
    Sealed,
    Open,
    Quiet,
}

/// Draw a fixed position, non-flashing cue even in reduced-motion mode. The lower prompt remains.
pub fn combat_panel(c: &mut crate::Capture, phase: HeartPhase, confirmed: bool) {
    combat_pixels(&mut c.pixels, c.width, c.height, phase, confirmed)
}
pub(super) fn combat_pixels(p: &mut [[u8; 4]], w: u32, h: u32, phase: HeartPhase, confirmed: bool) {
    let s = (w / 200).clamp(1, 5);
    let (x0, y0) = (4 * s, 4 * s);
    let (label, accent) = match phase {
        HeartPhase::Sealed => ("HEART SEALED", [163, 189, 230, 255]),
        HeartPhase::Open => ("HEART OPEN", [141, 255, 218, 255]),
        HeartPhase::Quiet => ("HEART QUIET", [242, 229, 155, 255]),
    };
    let panel_height = if confirmed { 20 } else { 11 };
    let (x1, y1) = ((x0 + 62 * s).min(w), (y0 + panel_height * s).min(h));
    for y in y0..y1 {
        for x in x0..x1 {
            p[(y * w + x) as usize] = if x < x0 + s { accent } else { [9, 21, 36, 255] };
        }
    }
    text(
        p,
        (w, h),
        (x0 + 4 * s, y0 + 3 * s),
        s,
        label.chars(),
        accent,
    );
    if confirmed {
        text(
            p,
            (w, h),
            (x0 + 4 * s, y0 + 12 * s),
            s,
            "STRIKE LANDED".chars(),
            [255, 246, 214, 255],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_bottom_help_unchanged_and_long_key_prompt_wraps() {
        let prompt = "DREAM-LAB | Use the desk to scatter it; leave the footprint and solve the console | F: retry";
        let lines = prompt_lines(prompt, 78, 3);
        let text = lines
            .iter()
            .map(|line| line.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(text, prompt);
        assert!(lines[1].iter().collect::<String>().ends_with("F: retry"));
        assert_eq!(
            prompt_lines("Valve open | J: strike", 78, 3),
            vec!["Valve open | J: strike".chars().collect::<Vec<_>>()]
        );
        let (w, h) = (640, 360);
        let mut p = vec![[222, 200, 180, 255]; (w * h) as usize];
        panel(&mut p, w, h, prompt);
        for y in [322..335, 340..353] {
            assert!(y
                .flat_map(|row| p[(row * w) as usize..((row + 1) * w) as usize].iter())
                .any(|q| *q == [213, 247, 241, 255]));
        }
        assert_eq!(p[100], [222, 200, 180, 255]);
    }
}

/// The same opaque card pixels are used by the CPU capture and GL overlay.
/// Fit long remapped key names even at the smallest supported window size.
fn pause_card(p: &mut [[u8; 4]], w: u32, h: u32, s: &str, style: Style) {
    let lines: Vec<_> = s.lines().collect();
    let widest = lines
        .iter()
        .map(|l| l.chars().count() as u32)
        .max()
        .unwrap_or(0)
        .max(28);
    let card_w = widest * 4 + 16;
    let card_h = lines.len() as u32 * 10 + 16;
    let requested = if style.scale == 0 {
        (w / 260).clamp(2, 5)
    } else {
        style.scale.min(5)
    };
    let sc = requested.min(w / card_w).min(h / card_h).max(1);
    let left = w.saturating_sub(card_w * sc) / 2;
    let top = h.saturating_sub(card_h * sc) / 2;
    let accent = if style.contrast {
        [255, 241, 90, 255]
    } else {
        [100, 237, 209, 255]
    };
    let panel = if style.contrast {
        [0, 0, 0, 255]
    } else {
        [12, 24, 43, 255]
    };
    for y in top..(top + card_h * sc).min(h) {
        let row = (y - top) / sc;
        let color = match row {
            0 => accent,
            15..=24 if !style.contrast => [22, 60, 75, 255],
            _ => panel,
        };
        let start = (y * w + left) as usize;
        let len = (card_w * sc).min(w - left) as usize;
        p[start..start + len].fill(color);
    }
    for (i, line) in lines.iter().enumerate() {
        let y = top + (7 + 10 * i as u32) * sc;
        let ink = if i == 0 { accent } else { [248, 253, 255, 255] };
        text(p, (w, h), (left + 8 * sc, y), sc, line.chars(), ink);
    }
}

#[test]
fn paused_options_fit_small_windows_and_match_gpu_mask() {
    let message="OPTIONS    07 / 26\nDEAD ZONE: 12000\nKEY IN USE OR INVALID - TRY AGAIN\nQ E / LB RB    SELECT\nF / Y    INCREASE\nJ / X    DECREASE\nTAB / BACK    APPLY\nP / START    CANCEL";
    for (w, h) in [(320, 180), (800, 450), (1920, 1080)] {
        let style = Style {
            scale: 5,
            contrast: true,
        };
        let mut pixels = vec![[0; 4]; w * h];
        let mut mask = pixels.clone();
        panel_impl(&mut pixels, w as u32, h as u32, message, false, style);
        panel_impl(&mut mask, w as u32, h as u32, message, true, style);
        assert_eq!(pixels, mask);
        let mut runs = 0;
        let mut lit = false;
        for row in pixels.chunks_exact(w) {
            let white = row.contains(&[248, 253, 255, 255]);
            if white && !lit {
                runs += 1;
            }
            lit = white;
        }
        assert_eq!(runs, 7);
    }
}
