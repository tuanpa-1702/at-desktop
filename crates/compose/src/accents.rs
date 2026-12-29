//! No handwriting typeface of Windows has all the letters of Vietnamese. What is missing is taken apart
//! here, into a letter it does have and strokes over or under it.

/// How thick the strokes are, as a part of the size of the type.
pub const PEN: f32 = 0.055;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accent {
    Grave,
    Acute,
    Hook,
    Tilde,
    Dot,
    Horn,
}
use Accent::*;

/// The letter at `at` (in UTF-16) needs these.
#[derive(Debug, PartialEq)]
pub struct Mark {
    pub at: u32,
    pub base: char,
    pub accents: Vec<Accent>,
}
/// Where the ink of a letter is. `bottom` is the line it stands on.
#[derive(Clone, Copy)]
pub struct Ink {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

const TONES: [Accent; 5] = [Grave, Acute, Hook, Tilde, Dot];
const LETTERS: [&str; 12] = ["aàáảãạ", "ăằắẳẵặ", "âầấẩẫậ", "eèéẻẽẹ", "êềếểễệ", "iìíỉĩị", "oòóỏõọ", "ôồốổỗộ", "ơờớởỡợ", "uùúủũụ", "ưừứửữự", "yỳýỷỹỵ"];

fn apart(c: char) -> Option<(char, Accent)> {
    let low = c.to_lowercase().next()?;
    let (base, a) = match low {
        'ơ' => ('o', Horn),
        'ư' => ('u', Horn),
        _ => LETTERS.iter().find_map(|l| {
            let i = l.chars().skip(1).position(|x| x == low)?;
            Some((l.chars().next()?, TONES[i]))
        })?,
    };
    Some((if low == c { base } else { base.to_uppercase().next()? }, a))
}
/// Accents that are typed after their letter become one with it.
fn together(s: &str) -> Vec<char> {
    let mut out: Vec<char> = vec![];
    for c in s.chars() {
        let joined = out.last().and_then(|l| {
            let tone = match c {
                '\u{300}' => Grave,
                '\u{301}' => Acute,
                '\u{309}' => Hook,
                '\u{303}' => Tilde,
                '\u{323}' => Dot,
                _ => {
                    let (from, to) = match c {
                        '\u{302}' => ("aeoAEO", "âêôÂÊÔ"),
                        '\u{306}' => ("aA", "ăĂ"),
                        '\u{31b}' => ("ouOU", "ơưƠƯ"),
                        _ => return None,
                    };
                    return to.chars().nth(from.chars().position(|x| x == *l)?);
                }
            };
            let low = l.to_lowercase().next()?;
            let row = LETTERS.iter().find(|r| r.starts_with(low))?;
            let j = row.chars().nth(1 + TONES.iter().position(|t| *t == tone)?)?;
            if low == *l { Some(j) } else { j.to_uppercase().next() }
        });
        match joined {
            Some(j) => *out.last_mut().expect("it was joined to something") = j,
            None => out.push(c),
        }
    }
    out
}

/// The words in letters that are there, and what has to be drawn.
pub fn split(s: &str, has: impl Fn(char) -> bool) -> (String, Vec<Mark>) {
    let (mut out, mut marks, mut at) = (String::new(), vec![], 0);
    for whole in together(s) {
        let (mut c, mut accents) = (whole, vec![]);
        while !has(c) {
            let Some((base, a)) = apart(c) else { break };
            c = base;
            accents.insert(0, a);
        }
        if !has(c) {
            (c, accents) = (whole, vec![]);
        }
        // Its own dot would be in the way.
        if c == 'i' && accents.iter().any(|a| *a != Dot) && has('ı') {
            c = 'ı';
        }
        if !accents.is_empty() {
            marks.push(Mark { at, base: c, accents });
        }
        out.push(c);
        at += c.len_utf16() as u32;
    }
    (out, marks)
}

type Stroke = ((f32, f32), Vec<[f32; 6]>);
/// The strokes for one letter, in type of that size.
pub fn strokes(m: &Mark, i: Ink, size: f32) -> Vec<Stroke> {
    let hat = "âêôăÂÊÔĂ".contains(m.base);
    // The stroke that leads to the next letter is not part of the body, so its width comes from its height.
    let tall = (i.bottom - i.top) / if !hat { 1.0 } else if m.base.is_uppercase() { 1.3 } else { 1.5 };
    let wide = (tall * if "iıI".contains(m.base) { 0.4 } else { 0.95 }).min(i.right - i.left);
    let (mid, lean) = (i.left + wide / 2.0, 0.1 * tall);
    m.accents
        .iter()
        .map(|a| {
            // Beside a hat there is room, above it there is none.
            let (x, y) = match a {
                Horn => (i.left + wide * 0.93, i.top + 0.1 * tall),
                Dot => (mid - lean * 0.5, i.bottom + 0.17 * size),
                Acute | Hook if hat => (mid + lean + 0.17 * size, i.top + 0.05 * size),
                Grave if hat => (mid + lean - 0.13 * size, i.top + 0.05 * size),
                _ => (mid + lean, i.top - 0.09 * size),
            };
            let line = |x1: f32, y1: f32, x2: f32, y2: f32| ((x1, y1), vec![[x1, y1, x2, y2, x2, y2]]);
            let (from, curves) = match a {
                Acute => line(-0.03, 0.0, 0.08, -0.13),
                Grave => line(0.04, 0.0, -0.07, -0.13),
                Hook => ((-0.05, -0.13), vec![[-0.03, -0.2, 0.08, -0.19, 0.06, -0.11], [0.05, -0.07, 0.0, -0.06, 0.0, 0.0]]),
                Tilde => ((-0.11, -0.02), vec![[-0.06, -0.13, 0.03, 0.03, 0.11, -0.08]]),
                Dot => line(0.0, 0.0, 0.012, 0.004),
                Horn => ((0.0, 0.0), vec![[0.07, 0.01, 0.13, -0.05, 0.1, -0.13]]),
            };
            let p = |v: f32, o: f32| o + v * size;
            ((p(from.0, x), p(from.1, y)), curves.iter().map(|c| [p(c[0], x), p(c[1], y), p(c[2], x), p(c[3], y), p(c[4], x), p(c[5], y)]).collect())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As in Segoe Script.
    fn has(c: char) -> bool {
        c.is_ascii() || "ăâêôđàáãèéìíĩòóõùúũỳýıÂÊÔĂĐ".contains(c)
    }
    #[test]
    fn what_is_missing_is_drawn() {
        let (s, m) = split("Tuấn đợi ở Huế, tỉnh lẻ", has);
        assert_eq!(s, "Tuân đoi o Huê, tınh le");
        let got: Vec<_> = m.iter().map(|m| (m.at, m.base, m.accents.clone())).collect();
        assert_eq!(got, [(2, 'â', vec![Acute]), (6, 'o', vec![Horn, Dot]), (9, 'o', vec![Horn, Hook]), (13, 'ê', vec![Acute]), (17, 'ı', vec![Hook]), (22, 'e', vec![Hook])]);
    }
    #[test]
    fn every_letter_of_vietnamese_can_be_written() {
        for l in LETTERS.iter().flat_map(|l| l.chars()) {
            for c in [l, l.to_uppercase().next().unwrap()] {
                let (s, m) = split(&c.to_string(), has);
                assert!(s.chars().all(has), "{c} {s}");
                for m in m {
                    assert_eq!(strokes(&m, Ink { left: 0.0, right: 10.0, top: 0.0, bottom: 10.0 }, 20.0).len(), m.accents.len());
                }
            }
        }
    }
    #[test]
    fn it_does_not_matter_how_they_were_typed() {
        assert_eq!(split("a\u{302}\u{301} o\u{31b}\u{323} E\u{302}\u{300}", |_| true).0, "ấ ợ Ề");
        assert_eq!(split("こんにちは 1", has), ("こんにちは 1".to_string(), vec![]));
    }
}
