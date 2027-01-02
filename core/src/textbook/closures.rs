//! 閉包・内部・境界を、正確な集合に直す。
//!
//! | 集合 | 直した形 | 確かめること |
//! |---|---|---|
//! | $S=\{s_n\mid n\in\mathbb N\}$ | $\overline S=S\cup L$、$\overline S\setminus S=L\setminus S$（$L$ は部分列の極限） | $s_n$（$(-1)^n$ があれば、偶数番と奇数番に分けたもの）が収束する |
//! | $S=\{(x,y)\mid f>g\}$（$\ge$・$<$・$\le$ も） | $\partial S=\{f=g\}$、$\overline S=\{f\ge g\}$、$S^\circ=\{f>g\}$ | $f=g$ のどの点でも、勾配が 0 でないか、ヘッセ行列式が負。$f>g$ なら、$f-g\ge0$ の多項式でもよい |
//!
//! 下の条件のある点の近くには、$f>g$ の点も $f<g$ の点もある（勾配の向きに進む。鞍点なら上がる向きと下がる向きがある）ので、境界の点。
//! $f=g$ でない点は、連続なので境界の点でない。確かめられなければ、何も直さない（今までの道）

use super::index_sets::put;
use super::{Read, Sheet};
use crate::exact::num::Rat;
use crate::views::set_of_sets::{bare, braced, matching, name_of, outside, split};

/// 文の真偽
fn truth(text: &str, sheet: &Sheet) -> Option<bool> {
    let f = crate::parser::parse_formula(text, &[]).ok()?;
    crate::expand::isolated(|| crate::judge::truth(&f, sheet.params))
}

/// 名前か、そのまま書いた集合の、波括弧の中
fn inner(text: &str, sheet: &Sheet) -> Option<(String, Option<String>)> {
    let t = bare(text);
    if let Some(i) = braced(t) {
        return Some((i.to_string(), None));
    }
    let name = name_of(t)?;
    let right = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_deref() == Some(name.as_str())).map(|(_, r)| r.trim().to_string()))?;
    Some((braced(bare(&right))?.to_string(), Some(name)))
}

// ---------------------------------------------------------------------------
// 数列の値の集合
// ---------------------------------------------------------------------------

/// 番号の式と番号の文字。`n∈ℕ` を書かない $\{(-1)^n(1+\frac1n)\}$ は、ℕ を補う（2 つ目が真）
fn sequence(inner: &str, sheet: &Sheet) -> Option<(String, String, bool)> {
    let parts = split(inner, |c| matches!(c, '∣' | ','));
    let letter = |t: &str| t.len() == 1 && "nmkj".contains(t) && !sheet.params.contains_key(t);
    match parts[..] {
        [e, range] if inner.contains('∣') => {
            let (n, over) = range.split_once('∈')?;
            (letter(n.trim()) && over.trim() == "ℕ").then(|| (e.trim().to_string(), n.trim().to_string(), false))
        }
        [e] => {
            let names = crate::generic::Scan::new(e)?.names();
            let n = names.iter().next()?.clone();
            (letter(&n) && names.iter().all(|m| *m == n) && e.contains('^')).then(|| (e.trim().to_string(), n, true))
        }
        _ => None,
    }
}

/// 有理数の文
fn fraction(v: f64) -> Option<String> {
    let q = (1..=360i64).find(|q| (v * *q as f64 - (v * *q as f64).round()).abs() < 1e-9 * *q as f64)?;
    let r = Rat::from_parts(((v * q as f64).round() as i64).into(), (q as u64).into());
    let (p, q) = (r.numerator().to_string(), r.denominator().to_string());
    Some(if q == "1" { p } else { format!("(({p})/({q}))") })
}

/// 部分列の極限のうち、集合に入らない点（分けた部分列が、どれも有理数に収束すると確かめられたとき）
fn limits(e: &str, n: &str, sheet: &Sheet) -> Option<Vec<String>> {
    let sign = format!("(-1)^({n})");
    let m = ["m", "k", "l"].into_iter().find(|m| *m != n && !e.contains(*m))?;
    let halves = if e.contains(&sign) {
        vec![put(&e.replace(&sign, "(1)"), n, &format!("(2{m})"))?, put(&e.replace(&sign, "(-1)"), n, &format!("(2{m}-1)"))?]
    } else {
        vec![put(e, n, m)?]
    };
    let mut out: Vec<String> = Vec::new();
    for s in &halves {
        // 残った負の数の累乗は、収束しないことがある
        if s.contains("(-") && s.contains(")^(") && s.contains("(-1)^") {
            return None;
        }
        // 大きい番号の値から見当をつけ、極限の文で確かめる
        let at = |v: u64| crate::equation::eval_constant_with(&put(s, m, &v.to_string())?, sheet.params).ok().map(|v| v.0);
        let (a, b) = (at(1 << 20)?, at(1 << 40)?);
        // ±∞ に行く部分列には、集まる点が無い
        if b.abs() > 1e3 && b.abs() > 1.5 * a.abs() {
            (truth(&format!("@lim({m},∞) (1/({s}))=0"), sheet) == Some(true)).then_some(())?;
            continue;
        }
        let l = fraction(b).filter(|_| (a - b).abs() < 1e-3).filter(|l| truth(&format!("@lim({m},∞) ({s})={l}"), sheet) == Some(true))?;
        if !out.contains(&l) {
            out.push(l);
        }
    }
    // 偶数番・奇数番ごとに、その値になる番号があるか
    let mut new = Vec::new();
    for l in out {
        let hits: Vec<bool> = halves.iter().map(|s| truth(&format!("@exists({m}∈ℕ) ({s})={l}"), sheet)).collect::<Option<_>>()?;
        if !hits.contains(&true) {
            new.push(l);
        }
    }
    Some(new)
}

/// $\overline S$ と、$S$ に入らない極限の点
fn closed_sequence(set: &str, sheet: &Sheet) -> Option<(Vec<String>, String, bool)> {
    let (inside, name) = inner(set, sheet)?;
    let (e, n, implied) = sequence(&inside, sheet)?;
    let new = limits(&e, &n, sheet)?;
    let own = name.filter(|_| !implied).unwrap_or_else(|| format!("⦃{e}∣{n}∈ℕ⦄"));
    Some((new, own, implied))
}

fn listed(v: &[String]) -> String {
    if v.is_empty() { "∅".into() } else { format!("⦃{}⦄", v.join(",")) }
}

// ---------------------------------------------------------------------------
// 1 つの不等式の集合
// ---------------------------------------------------------------------------

/// 条件が不等式 1 つの平面・空間の集合: 点の書き方・変数・両辺・不等号
struct Side {
    point: String,
    letters: Vec<String>,
    left: String,
    right: String,
    sign: char,
}

fn inequality(inside: &str, sheet: &Sheet) -> Option<Side> {
    let (point, cond) = match inside.split_once('∣') {
        Some((p, c)) => (Some(p.trim().to_string()), c.trim().to_string()),
        None => (None, inside.trim().to_string()),
    };
    let cond = cond.replace("<=", "≤").replace(">=", "≥");
    let marks = outside(&cond, |c| "=≠<>≤≥∧∨⇒⇔∈∉,¬".contains(c));
    let [(at, sign @ ('<' | '>' | '≤' | '≥'))] = marks[..] else { return None };
    let (left, right) = (cond[..at].trim().to_string(), cond[at + sign.len_utf8()..].trim().to_string());
    // 滑らかな式だけ
    if [&left, &right].iter().any(|s| s.contains(['@', '⦃', '|', '/', '[']) || ["abs", "sqrt", "floor", "max", "min", "sgn", "ln", "log"].iter().any(|w| s.contains(w))) {
        return None;
    }
    let letters: Vec<String> = match &point {
        Some(p) => split(p.strip_prefix('(')?.strip_suffix(')')?, |c| c == ',').iter().map(|v| v.trim().to_string()).collect(),
        None => vec!["x".into(), "y".into()],
    };
    let plain = |v: &String| v.len() == 1 && v.starts_with(|c: char| c.is_ascii_lowercase()) && !sheet.params.contains_key(v);
    let names = crate::generic::Scan::new(&format!("{left}-({right})"))?.names();
    (letters.len() >= 2 && letters.iter().all(plain) && names.iter().all(|n| letters.contains(n))).then_some(Side { point: point.unwrap_or_else(|| "(x,y)".into()), letters, left, right, sign })
}

impl Side {
    /// 境目 f = g のどの点の近くにも、両側の点があるか
    fn regular(&self, sheet: &Sheet) -> bool {
        let f = format!("({}-({}))", self.left, self.right);
        let d = |v: &[&String]| format!("({}{f})", v.iter().map(|v| format!("@diff({v}) ")).collect::<String>());
        let mut ways: Vec<String> = self.letters.iter().map(|v| format!("{}≠0", d(&[v]))).collect();
        let (x, y) = (&self.letters[0], &self.letters[1]);
        ways.push(format!("{}*{}-{}^(2)<0", d(&[x, x]), d(&[y, y]), d(&[x, y])));
        let heads = |q: &str| self.letters.iter().map(|v| format!("@{q}({v}) ")).collect::<String>();
        if truth(&format!("{}({f}=0⇒({}))", heads("forall"), ways.join("∨")), sheet) == Some(true) {
            return true;
        }
        // f − g がどこでも 0 以上（以下）の多項式なら、等号の所には内点が無いので、f > g（f < g）の点が必ず近くにある
        let polynomial = f.chars().all(|c| c.is_ascii_digit() || "+-*^(). ".contains(c) || self.letters.iter().any(|v| v.starts_with(c)));
        let one = match self.sign {
            '>' => ">=",
            '<' => "<=",
            _ => return false,
        };
        polynomial && truth(&format!("{}({f}≠0)", heads("exists")), sheet) == Some(true) && truth(&format!("{}({f}{one}0)", heads("forall")), sheet) == Some(true)
    }

    /// 条件が、どの点でも成り立つ（真）か、どの点でも成り立たない（偽）か
    fn constant(&self, sheet: &Sheet) -> Option<bool> {
        let heads: String = self.letters.iter().map(|v| format!("@forall({v}) ")).collect();
        let sure = |sign: char| truth(&format!("{heads}({}{sign}{})", self.left, self.right), sheet) == Some(true);
        let turned = match self.sign {
            '<' => '≥',
            '≤' => '>',
            '>' => '≤',
            _ => '<',
        };
        if sure(self.sign) { Some(true) } else { sure(turned).then_some(false) }
    }

    fn text(&self, sign: &str) -> String {
        format!("⦃{}∣{}{sign}{}⦄", self.point, self.left, self.right)
    }
}

// ---------------------------------------------------------------------------

/// 位相の印 1 つと、後ろの集合の終わり
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    Closure,
    Interior,
    Boundary,
}

/// 文の中の、印の付いた集合の始まり・終わり・中身
fn marked(row: &str) -> Vec<(usize, usize, Mark, String)> {
    let mut out = Vec::new();
    for (head, mark) in [("@cl", Mark::Closure), ("conj", Mark::Closure), ("@interior", Mark::Interior), ("∂", Mark::Boundary)] {
        for (k, _) in row.match_indices(head) {
            let from = k + head.len();
            let rest = row[from..].trim_start();
            let skip = row.len() - rest.len();
            let end = if rest.starts_with('(') || rest.starts_with('⦃') {
                let open = rest.chars().next().unwrap_or('(');
                if open == '(' { matching(rest).map(|e| e + 1) } else { closing(rest) }
            } else if mark == Mark::Closure {
                None
            } else {
                rest.chars().next().filter(char::is_ascii_uppercase).map(|c| c.len_utf8())
            };
            if let Some(e) = end {
                out.push((k, skip + e, mark, rest[..e].to_string()));
            }
        }
    }
    for (k, w) in row.match_indices("^(°)") {
        let before = row[..k].trim_end();
        let from = if before.ends_with('⦄') { before.rfind('⦃') } else { before.char_indices().last().filter(|c| c.1.is_ascii_uppercase()).map(|c| c.0) };
        if let Some(f) = from {
            out.push((f, k + w.len(), Mark::Interior, before[f..].to_string()));
        }
    }
    out.sort_by_key(|m| m.0);
    out
}

/// 波括弧の閉じの後ろ
fn closing(t: &str) -> Option<usize> {
    let mut depth = 0;
    for (k, c) in t.char_indices() {
        match c {
            '⦃' => depth += 1,
            '⦄' => {
                depth -= 1;
                if depth == 0 {
                    return Some(k + c.len_utf8());
                }
            }
            _ => {}
        }
    }
    None
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    crate::letter_kinds::real_only(line, Ok(told(line.trim(), sheet, notes)))
}

fn told(row: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    // 全部の行で呼ばれるので、記号を見て先に帰る。S = … の定義の行も読まない
    if !["@cl", "conj(", "@interior", "∂", "^(°)"].iter().any(|w| row.contains(w)) || !row.contains(['=', '⊂', '⊆', '≠']) {
        return None;
    }
    // 積分の範囲 ∂Ω（向きのある縁）・∀ の中は、ほかの段のまま
    if row.replace("@cl", "").replace("@interior", "").contains('@') {
        return None;
    }
    // 主張だけ（∂{y≥x²} だけの行は図、λ(cl S) は測度）
    if outside(row, |c| "=≠⊂⊆⊃⊇".contains(c)).is_empty() {
        return None;
    }
    // ∂D = 0 は、向きのある縁の和の文
    if outside(row, |c| "=≠".contains(c)).iter().any(|(k, c)| row[k + c.len_utf8()..].trim() == "0" || row[..*k].trim() == "0") {
        return None;
    }
    let marks = marked(row);
    let called = |k: usize| row[..k].trim_end().strip_suffix('(').is_some_and(|b| b.trim_end().ends_with(|c: char| c.is_alphanumeric() || c == '}'));
    if marks.iter().any(|m| called(m.0)) {
        return None;
    }
    let (from, to, mark, set) = marks.first()?;
    if row.split_once('=').is_some_and(|(l, _)| name_of(l).is_some()) {
        return None;
    }
    let (inside, _) = inner(set, sheet)?;
    let (before, after) = (&row[..*from], &row[*to..]);
    if let Some(side) = inequality(&inside, sheet) {
        if marks.len() > 1 {
            return None;
        }
        // いつも成り立つ（成り立たない）条件は、全体（空集合）
        if let Some(all) = side.constant(sheet) {
            notes.push(if all { "条件は、どの点でも成り立つので、集合は全体です".into() } else { "条件を満たす点は無いので、集合は空集合です".into() });
            let new = if all && *mark != Mark::Boundary { format!("ℝ^({})", side.letters.len()) } else { "∅".into() };
            return Some(format!("{before}{new}{after}"));
        }
        if !side.regular(sheet) {
            return None;
        }
        let above = matches!(side.sign, '>' | '≥');
        let (new, said) = match mark {
            Mark::Boundary => (side.text("="), "境界は、等号の所です"),
            Mark::Closure => (side.text(if above { ">=" } else { "<=" }), "閉包は、等号を付けた所です"),
            Mark::Interior => (side.text(if above { ">" } else { "<" }), "内部は、等号を除いた所です"),
        };
        notes.push(format!("両辺が等しいどの点の近くにも、等しくない点があります（両辺の差の勾配が 0 でないか、鞍点か、差の符号が変わらない多項式）。{said}"));
        return Some(format!("{before}{new}{after}"));
    }
    if marks.iter().any(|m| m.2 == Mark::Interior || bare(&m.3) != bare(set)) {
        return None;
    }
    let (new, mut own, implied) = closed_sequence(set, sheet)?;
    // S = {−1, 1} は S を決める行になるので、中身を書く
    if new.is_empty() && !implied {
        own = format!("⦃{inside}⦄");
    }
    notes.push(if new.is_empty() { "数列の部分列の極限は、どれも集合に入ります".into() } else { format!("数列の部分列の極限のうち、集合に入らない点は {} です", new.join(", ").replace("((", "").replace(")/(", "/").replace("))", "")) });
    if implied {
        notes.push("n は自然数（1, 2, 3, …）と読みました".into());
    }
    // $\overline A=A$・$\partial A=A$: 閉集合か（数列の値は可算個なので、境界は閉包と同じ）
    let same = |t: &str| t.trim_start().strip_prefix('=').is_some_and(|r| bare(r) == bare(set));
    if marks.len() == 1 && before.trim().is_empty() && same(after) {
        let kind = match new.first() {
            None => "成り立つ（真）。集合に入らない、集まる点はありません".to_string(),
            Some(l) => format!("成り立たない（偽）。{} は閉包に入りますが、集合には入りません", l.replace("((", "").replace(")/(", "/").replace("))", "")),
        };
        return Some(crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() }));
    }
    // 後ろから順に、$\overline S\setminus S$ は入らない極限の点だけに、ほかは $S$ とその点に（数列の値は可算個なので、境界は閉包と同じ）
    let mut out = row.to_string();
    for (from, to, mark, set) in marks.iter().rev() {
        let (before, after) = (out[..*from].to_string(), out[*to..].to_string());
        let bare_set = bare(set);
        let rest = after.trim_start().strip_prefix('∖').map(str::trim_start).filter(|_| *mark == Mark::Closure);
        let tail = rest.and_then(|r| r.strip_prefix(bare_set).or_else(|| r.strip_prefix(set.as_str()))).filter(|t| !t.starts_with(|c: char| c.is_alphanumeric() || "_^(".contains(c)));
        out = match tail {
            Some(t) => format!("{before}{}{t}", listed(&new)),
            None if new.is_empty() => format!("{before}{own}{after}"),
            None => format!("{before}({own}∪{}){after}", listed(&new)),
        };
    }
    Some(out)
}
