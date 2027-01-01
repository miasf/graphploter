//! 図形の書き方: 決めた点 $A=(0,0),\ B=(4,0)$ の線分の長さ $AB$・$\overline{AB}$・$|AB|$、ベクトル $\overrightarrow{AB}$、三角形 $\triangle ABC$（1 行なら図、式の中なら面積）、
//! 合同 $\equiv$・相似 $\sim$、垂直 $AB\perp CD$・平行 $AB\parallel CD$、比 $AB:AC=1:2$。
//!
//! 前は、文字の並び $AB$ が「A × B」（点どうしなら内積）と読まれ、$|AB|=5$ が偽だった。内積は $A\cdot B$ と書く。
//! 点と読むのは、大文字 1 文字の名前で、右辺が組・点から作った式・作図の命令の行だけ（行列・集合・数の名前の積 $AB$ は、今までどおり）。
//! 頂点だけの角 $\angle A$ は、決めた点がちょうど 3 つのときの、三角形の内角（$\angle BAC$）。
//! 決めていない $O$ は、原点（$\overrightarrow{OA}$ のように、決めた点と並ぶとき）。

use super::{Read, Sheet};

/// 作図の命令（値が点になるもの）
const MADE: [&str; 9] = ["@mid(", "@divide(", "@centroid(", "@foot(", "@reflect(", "@rotate(", "@circumcenter(", "@incenter(", "@orthocenter("];

/// 組の文 `(1,2)` か
fn tuple(s: &str) -> bool {
    let s = s.trim();
    s.starts_with('(') && crate::views::set_of_sets::matching(s) == Some(s.len() - 1) && !crate::views::set_of_sets::outside(&s[1..s.len() - 1], |c| c == ',').is_empty()
}

/// 大文字 1 文字の名前で決めた点
fn points(sheet: &Sheet) -> Vec<char> {
    let rows: Vec<(char, &str)> = sheet
        .lines
        .iter()
        .filter_map(|l| {
            let (head, body) = l.split_once('=')?;
            let mut cs = head.trim().chars();
            let name = cs.next().filter(char::is_ascii_uppercase)?;
            cs.next().is_none().then_some((name, body.trim()))
        })
        .collect();
    let mut out: Vec<char> = rows.iter().filter(|(_, b)| tuple(b) || MADE.iter().any(|m| b.starts_with(m))).map(|(n, _)| *n).collect();
    // 点から作った点 M=((A+B)/(2))
    for _ in 0..rows.len() {
        let before = out.len();
        for (n, b) in &rows {
            let plain = b.chars().all(|c| c.is_ascii_alphanumeric() || " +-*/().".contains(c)) && !b.contains("abs");
            let runs: Vec<&str> = b.split(|c: char| !c.is_ascii_alphabetic()).filter(|r| !r.is_empty()).collect();
            let known = |r: &&str| r.len() == 1 && r.starts_with(|c| out.contains(&c));
            let apart = !b.contains('*') || b.split('*').all(|p| !p.trim().ends_with(|c| out.contains(&c)));
            if !out.contains(n) && plain && apart && runs.iter().any(known) && runs.iter().all(|r| known(r) || r.chars().all(|c| c.is_ascii_lowercase())) {
                out.push(*n);
            }
        }
        if out.len() == before {
            break;
        }
    }
    out
}

struct Reader<'a> {
    points: Vec<char>,
    sheet: &'a Sheet<'a>,
    segment: bool,
    origin: bool,
    area: bool,
}

impl Reader<'_> {
    /// `XY…` の全部が点（決めていない O は原点。少なくとも 1 つは決めた点）
    fn all(&self, s: &str) -> bool {
        let free = !self.sheet.params.contains_key("O") && !self.sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| h.trim() == "O"));
        s.chars().all(|c| self.points.contains(&c) || c == 'O' && free) && s.chars().any(|c| self.points.contains(&c)) && !s.is_empty()
    }

    /// 点の文。決めていない O は 0 ベクトル（`other` は一緒に出てくる点）
    fn at(&mut self, c: char, with: &str) -> String {
        if self.points.contains(&c) {
            return c.to_string();
        }
        self.origin = true;
        let p = with.chars().find(|c| self.points.contains(c)).unwrap_or(c);
        format!("({p}-{p})")
    }

    fn vector(&mut self, s: &str) -> String {
        let (a, b) = (s.chars().next().unwrap_or('O'), s.chars().last().unwrap_or('O'));
        let (p, q) = (self.at(a, s), self.at(b, s));
        format!("({q}-{p})")
    }

    fn length(&mut self, a: char, b: char, with: &str) -> String {
        let (p, q) = (self.at(a, with), self.at(b, with));
        format!("@dist({p},{q})")
    }

    /// 三角形の 2 倍の面積の 2 乗 $|u|^2|v|^2-(u\cdot v)^2$（平面でも空間でも）
    fn triangle(&mut self, s: &str) -> String {
        self.area = true;
        let v: Vec<char> = s.chars().collect();
        let pair = |a: char, b: char| format!("{a}{b}");
        let u = self.length(v[0], v[1], s);
        let w = self.length(v[0], v[2], s);
        let (p, q) = (self.vector_of(&pair(v[0], v[1]), s), self.vector_of(&pair(v[0], v[2]), s));
        format!("(sqrt(({u})^(2)*({w})^(2)-(({p})*({q}))^(2))/2)")
    }

    fn vector_of(&mut self, s: &str, with: &str) -> String {
        let (a, b) = (s.chars().next().unwrap_or('O'), s.chars().last().unwrap_or('O'));
        let (p, q) = (self.at(a, with), self.at(b, with));
        format!("{q}-{p}")
    }
}

/// 頭の空白と三角形の印の後の、3 つの点の名前
fn corners(s: &str) -> Option<(&str, &str)> {
    let s = s.trim_start().strip_prefix('△')?.trim_start();
    let name = s.get(..3)?;
    (name.chars().all(|c| c.is_ascii_uppercase()) && !s[3..].starts_with(|c: char| c.is_ascii_alphabetic())).then_some((name, &s[3..]))
}

/// 合同・相似 `△ABC≅△DEF` を、対応する辺の等式に
fn related(line: &str, r: &mut Reader, notes: &mut Vec<String>) -> Option<String> {
    let mut out = String::new();
    let mut rest = line;
    let mut hit = false;
    while let Some(k) = rest.find('△') {
        out += &rest[..k];
        let step = corners(&rest[k..]).and_then(|(a, after)| {
            let sign = after.trim_start().chars().next().filter(|c| "≅∼~".contains(*c))?;
            let (b, after) = corners(&after.trim_start()[sign.len_utf8()..])?;
            (r.all(a) && r.all(b)).then_some((a, sign, b, after))
        });
        let Some((a, sign, b, after)) = step else {
            out.push('△');
            rest = &rest[k + '△'.len_utf8()..];
            continue;
        };
        let (p, q): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
        let sides = |v: &[char], r: &mut Reader, s: &str| [(0, 1), (1, 2), (2, 0)].map(|(i, j)| r.length(v[i], v[j], s));
        let (u, v) = (sides(&p, r, a), sides(&q, r, b));
        if sign == '≅' {
            out += &format!("({}={}∧{}={}∧{}={})", u[0], v[0], u[1], v[1], u[2], v[2]);
            notes.push(format!("△{a} と △{b} の合同: 対応する 3 つの辺の長さが等しい（頂点は、書いた順に対応）"));
        } else {
            out += &format!("({}*{}={}*{}∧{}*{}={}*{})", u[0], v[1], u[1], v[0], u[1], v[2], u[2], v[1]);
            notes.push(format!("△{a} と △{b} の相似: 対応する 3 つの辺の比が等しい（頂点は、書いた順に対応）"));
        }
        hit = true;
        rest = after;
    }
    hit.then(|| out + rest)
}

/// 比の等式 `p:q=r:s`・`a:b:c=3:4:5` を、外側の積と内側の積の等式に
fn ratios(line: &str) -> Option<String> {
    use crate::views::set_of_sets::{outside, split};
    if !line.contains(':') || line.contains(|c| "→↦⦃∣∈≤≥<>≠∧∨⇒⇔".contains(c)) || line.contains("::") || line.contains(":=") {
        return None;
    }
    let sides = split(line, |c| c == '=');
    let [l, r] = sides.as_slice() else { return None };
    if outside(line, |c| c == ',').first().is_some() {
        return None;
    }
    let (l, r) = (split(l, |c| c == ':'), split(r, |c| c == ':'));
    if l.len() < 2 || l.len() != r.len() || l.iter().chain(&r).any(|t| t.trim().is_empty()) {
        return None;
    }
    let all: Vec<String> = (1..l.len()).map(|k| format!("({})*({})=({})*({})", l[k - 1].trim(), r[k].trim(), l[k].trim(), r[k - 1].trim())).collect();
    Some(all.join("∧"))
}

/// 括弧で囲んだ 2 つの向き `(B-A) ⟂ (C-A)`・`(B-A) ∥ (D-C)` を、内積と長さの等式に
pub(crate) fn signs(mut out: String) -> String {
    use crate::views::set_of_sets::matching;
    let mut from = 0;
    while let Some((k, sign)) = out[from..].char_indices().find(|(_, c)| "⟂∥".contains(*c)).map(|(k, c)| (from + k, c)) {
        let next = k + sign.len_utf8();
        let left = out[..k].trim_end();
        let right = next + (out[next..].len() - out[next..].trim_start().len());
        // 左の括弧の始まり
        let start = left.ends_with(')').then(|| left.match_indices('(').map(|(s, _)| s).find(|s| matching(&left[*s..]) == Some(left.len() - s - 1))).flatten();
        let end = out[right..].starts_with('(').then(|| matching(&out[right..])).flatten();
        let (Some(s), Some(e)) = (start, end) else {
            from = next;
            continue;
        };
        let (a, b) = (&out[s..left.len()], &out[right..right + e + 1]);
        let new = if sign == '⟂' { format!("({a}*{b}=0)") } else { format!("(({a}*{a})*({b}*{b})=({a}*{b})^(2))") };
        let whole = out[..s].trim().is_empty() && out[right + e + 1..].trim().is_empty();
        let new = if whole { new[1..new.len() - 1].to_string() } else { new };
        out.replace_range(s..right + e + 1, &new);
        from = s + new.len();
    }
    out
}

/// 頂点だけの角 `@angle A`・`@angle (A)` の場所（始まり・終わり・頂点）
fn corner_angle(line: &str) -> Option<(usize, usize, char)> {
    line.match_indices("@angle").find_map(|(k, w)| {
        let rest = &line[k + w.len()..];
        let inner = rest.trim_start();
        let (closed, inner) = inner.strip_prefix('(').map_or((false, inner), |i| (true, i.trim_start()));
        let vertex = inner.chars().next().filter(char::is_ascii_uppercase)?;
        let after = &inner[1..];
        let after = if closed { after.trim_start().strip_prefix(')')? } else { after };
        (!after.starts_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '(' | '′' | '\''))).then_some((k, line.len() - after.len(), vertex))
    })
}

/// 頂点だけの角を、三角形の内角に
fn corner_angles(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut out = line.to_string();
    let mut changed = false;
    while let Some((from, to, vertex)) = corner_angle(&out) {
        let points = points(sheet);
        if !points.contains(&vertex) {
            break;
        }
        let others: Vec<char> = points.iter().copied().filter(|p| *p != vertex).collect();
        let [a, b] = others[..] else {
            return Err(format!("∠{vertex} は、決めた点がちょうど 3 つのときの三角形の角です（今は {} 個）。∠BAC のように、3 つの点で書いてください", points.len()));
        };
        notes.push(format!("∠{vertex} は、三角形の角 ∠{a}{vertex}{b}"));
        out.replace_range(from..to, &format!("@angle({a},{vertex},{b}) "));
        changed = true;
    }
    Ok(changed.then_some(out))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let angled = if line.contains("@angle") { corner_angles(line, sheet, notes)? } else { None };
    let line = angled.as_deref().unwrap_or(line);
    let ratio = ratios(line).or_else(|| angled.clone());
    let line = ratio.as_deref().unwrap_or(line);
    let pairs = line.as_bytes().windows(2).any(|w| w[0].is_ascii_uppercase() && w[1].is_ascii_uppercase());
    if !pairs {
        return Ok(ratio);
    }
    let points = points(sheet);
    if points.is_empty() {
        return Ok(ratio);
    }
    let mut r = Reader { points, sheet, segment: false, origin: false, area: false };
    // 線分の印（上の線・絶対値）は、長さの前では同じ
    let mut text = line.to_string();
    let sets = line.contains(['⦃', '∈', '∉', '∩', '∪', '⊂', '⊆', '∖', '∅']) && !line.contains(['@', '⇒', '⇔']);
    for head in ["conj(", "abs(", "@norm("] {
        while let Some(k) = text.match_indices(head).map(|(k, _)| k).find(|k| {
            let inner = &text[k + head.len()..];
            inner.find(')').is_some_and(|e| e == 2 && r.all(&inner[..2]))
        }) {
            let name = text[k + head.len()..k + head.len() + 2].to_string();
            // 1 行に上の線の線分だけなら、線分の図。集合の記号と並べば、点の集合
            if head == "conj(" && (sets || text.trim().len() == head.len() + 3) {
                let (a, b) = (name.chars().next().unwrap_or('O'), name.chars().last().unwrap_or('O'));
                let (p, q) = (r.at(a, &name), r.at(b, &name));
                notes.push(format!("線分 {name}（点の集合）"));
                text.replace_range(k..k + head.len() + 3, &format!("({{conv}}(⦃{p},{q}⦄))"));
                continue;
            }
            text.replace_range(k..k + head.len() + 3, &format!(" {name} "));
        }
    }
    // 1 行だけの三角形と、集合の記号と並んだ三角形は、中も含む点の集合
    if sets || corners(&text).is_some_and(|(_, rest)| rest.trim().is_empty()) {
        while let Some((k, name, after)) = text.match_indices('△').find_map(|(k, _)| corners(&text[k..]).filter(|(n, _)| r.all(n)).map(|(n, a)| (k, n.to_string(), a.len()))) {
            let at: Vec<String> = name.chars().map(|c| r.at(c, &name)).collect();
            notes.push(format!("三角形 {name}（中も含む点の集合）"));
            let end = text.len() - after;
            text.replace_range(k..end, &format!("({{conv}}(⦃{}⦄))", at.join(",")));
        }
    }
    if let Some(new) = related(&text, &mut r, notes) {
        text = new;
    }
    let mut out = String::new();
    let mut k = 0;
    while let Some(c) = text[k..].chars().next() {
        let rest = &text[k..];
        // 直前の、空白でない字
        let before = out.trim_end().chars().last();
        if c == '{' {
            let end = rest.find('}').map_or(rest.len(), |e| e + 1);
            let name = rest[..end].strip_prefix("{vec_").and_then(|n| n.strip_suffix('}'));
            match name.filter(|n| n.len() == 2 && r.all(n)) {
                Some(n) => out += &r.vector(n),
                None => out += &rest[..end],
            }
            k += end;
        } else if c == '△' {
            match corners(rest).filter(|(n, _)| r.all(n)) {
                Some((n, after)) => {
                    out += &r.triangle(n);
                    k = text.len() - after.len();
                }
                None => {
                    out.push(c);
                    k += c.len_utf8();
                }
            }
        } else if c.is_ascii_alphabetic() || c == '@' {
            let end = rest[1..].find(|c: char| !c.is_ascii_alphabetic()).map_or(rest.len(), |e| e + 1);
            let (word, after) = (&rest[..end], rest[end..].trim_start());
            let joined = before == Some('_') || rest[end..].starts_with(['_', '(', '′', '\'']);
            if word.len() == 2 && !joined && r.all(word) && (before.is_some_and(|c| "⟂∥".contains(c)) || after.starts_with(['⟂', '∥'])) {
                // 垂直・平行の印の隣なら、向き
                out += &r.vector(word);
            } else if joined || !word.starts_with(|c: char| c.is_ascii_alphabetic()) {
                out += word;
            } else {
                // kAB・ABCD（長さの積）は、大文字の続きを 2 つずつ
                let mut from = 0;
                while from < word.len() {
                    let upper = word[from..].starts_with(|c: char| c.is_ascii_uppercase());
                    let to = word[from..].find(|c: char| c.is_ascii_uppercase() != upper).map_or(word.len(), |e| from + e);
                    let run = &word[from..to];
                    if upper && run.len() % 2 == 0 && r.all(run) {
                        for j in (0..run.len()).step_by(2) {
                            r.segment = true;
                            let cs: Vec<char> = run[j..j + 2].chars().collect();
                            out += &r.length(cs[0], cs[1], &run[j..j + 2]);
                        }
                    } else {
                        out += run;
                    }
                    from = to;
                }
            }
            k += end;
        } else {
            out.push(c);
            k += c.len_utf8();
        }
    }
    // 向きどうしの垂直・平行は、内積と長さの式に（条件の中でも）
    out = signs(out);
    if out == line {
        return Ok(ratio);
    }
    if r.segment {
        notes.push("2 つの点を並べた AB は、線分の長さと読みました（内積は A·B と書いてください）".into());
    }
    if r.area {
        notes.push("式の中の △ABC は、三角形の面積".into());
    }
    if r.origin {
        notes.push("O を決めていないので、原点と読みました".into());
    }
    Ok(Some(out))
}
