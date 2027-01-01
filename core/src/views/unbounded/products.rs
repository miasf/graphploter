//! 可算個の直積 $\prod_{n=1}^{\infty}X_n$・$X^{\mathbb N}$ の行（文書 42 の ST9）。
//!
//! - 所属は定義のまま: 数列 $(a_n)\in\prod X_n$ は $\forall n\in\mathbb N,\ a_n\in X_n$ に書き直して、前からある道が答える
//! - 開いているか（$\mathbb R^{\mathbb N}$ の中で）: **箱の位相**は、どの $X_n$ も開いていれば開。**積の位相**は、そのうえで有限個を除いて
//!   $X_n=\mathbb R$ のときだけ開。$\prod X_n\in\mathcal T_{\mathrm{box}}$・$\mathcal T_{\mathrm{prod}}$ と書けば真偽になる
//! - $f(x)=(x,x,\dots)$ の逆像 $f^{-1}(\prod X_n)$ は $\bigcap_nX_n$ に直す（`textbook/unbounded.rs`）。$f$ が積の位相で連続、箱の位相で連続でないことの元
//! - 図は、選んだ 2 つの座標の影（長方形）と、座標ごとの棒。棒が全体なら自由、一部なら制限つき。残りの座標は描けないので、そう書く（D6）

use super::{open, truth};
use crate::scene::{Frames, Label, Layer, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::textbook::index_sets::{interval, put, Ratio};
use crate::views::set_of_sets::{bare, matching, name_of, outside, split};
use crate::views::setmath::shape::Seg;
use crate::views::{Row, Shaped};

/// 頭 `@prodsets(n;1)`・`@prod(n,1,∞)`・`@prodset(n; n∈ℕ)`・肩 `X^(ℕ)` の、（番号の文字・始まり）と因数の文。全体がこの形のときだけ
pub(crate) fn head(text: &str, lines: &[&str]) -> Option<((String, i64), String)> {
    let t = bare(text);
    if let Some(base) = t.strip_suffix("^(ℕ)") {
        let base = base.trim();
        // ひとかたまりの集合だけ
        return (outside(base, |c| "∪∩∖×".contains(c)).is_empty() && set_like(base, "", lines)).then(|| (("n".into(), 1), base.into()));
    }
    let (open, letter, from) = ["@prodsets", "@prodset", "@prod"].iter().find_map(|h| {
        let r = t.strip_prefix(h)?.strip_prefix('(')?;
        let end = matching(&t[h.len()..])? + h.len();
        let inner = &t[h.len() + 1..end];
        let _ = r;
        let (n, from) = match *h {
            "@prodsets" => {
                let (n, a) = inner.split_once(';')?;
                (n.trim(), a.trim().parse().ok()?)
            }
            "@prodset" => {
                let (n, c) = inner.split_once(';')?;
                (c.trim() == format!("{}∈ℕ", n.trim())).then_some((n.trim(), 1))?
            }
            _ => {
                let [n, a, "∞"] = split(inner, |c| c == ',')[..] else { return None };
                (n, a.parse().ok()?)
            }
        };
        Some((end + 1, n.to_string(), from))
    })?;
    let body = t[open..].trim();
    set_like(body, &letter, lines).then(|| ((letter, from), body.to_string()))
}

/// 集合と分かる書き方か（数の積 $\prod(1+\frac1{n^2})$ と間違えない）
fn set_like(body: &str, letter: &str, lines: &[&str]) -> bool {
    let b = body.trim();
    if matches!(b, "ℝ" | "ℤ" | "ℕ" | "ℚ") || b.starts_with(['⦃', '[']) && matching(b).is_some_and(|e| b[e..].chars().count() == 1) {
        return true;
    }
    // 開いた区間 (a, b)
    if b.starts_with('(') && matching(b) == Some(b.len() - 1) && split(&b[1..b.len() - 1], |c| c == ',').len() == 2 {
        return true;
    }
    // 族 X_(n)・名前 A
    let own = |h: &str| lines.iter().find_map(|l| l.split_once('=').filter(|(a, _)| a.trim().strip_prefix(h).is_some_and(|r| r.is_empty() || r.starts_with("_("))).map(|(_, r)| r.trim().to_string()));
    match b.strip_suffix(&format!("_({letter})")).and_then(name_of) {
        Some(h) if !letter.is_empty() => own(&h).is_some_and(|r| r.starts_with(['⦃', '[', '(', 'ℝ', 'ℤ']) || r.ends_with(')') && r.contains(',')),
        _ => name_of(b).filter(|n| n.starts_with(|c: char| c.is_uppercase())).and_then(|n| own(&n)).is_some_and(|r| r.starts_with(['⦃', '[', '(', 'ℝ', 'ℤ'])),
    }
}

fn lines() -> Vec<String> {
    crate::expand::current_defs().views.lines().iter().map(|l| l.trim().to_string()).collect()
}

/// 直積: 初めの有限個の因数と、その先の族
pub(in crate::views) struct Product {
    pub letter: String,
    pub from: i64,
    pub first: Vec<String>,
    pub body: String,
}

/// `(0,1)×@prod(n,2,∞) ℝ`・`@prodsets(n;1) [0,1]`
pub(in crate::views) fn product(text: &str) -> Option<Product> {
    let parts = split(bare(text), |c| c == '×');
    let (last, first) = parts.split_last()?;
    let all = lines();
    let ((letter, from), body) = head(last, &all.iter().map(String::as_str).collect::<Vec<_>>())?;
    Some(Product { letter, from, first: first.iter().map(|s| s.to_string()).collect(), body })
}

/// 番号の付いた族の直積（因数が ℤ/2ⁿℤ・決めた族 X_(n) でも）
pub(in crate::views) fn product_of(text: &str) -> Option<Product> {
    if let Some(p) = product(text) {
        return Some(p);
    }
    let t = bare(text);
    let (letter, from, end) = if let Some(r) = t.strip_prefix("@prodsets") {
        let e = crate::views::set_of_sets::round(r)?;
        let (n, a) = r[1..e].split_once(';')?;
        (n.trim().to_string(), a.trim().parse().ok()?, "@prodsets".len() + e + 1)
    } else {
        let r = t.strip_prefix("@prod").filter(|r| r.starts_with('('))?;
        let e = crate::views::set_of_sets::thin(r)?;
        let [n, a, "∞"] = split(&r[1..e], |c| c == ',')[..] else { return None };
        (n.to_string(), a.parse().ok()?, "@prod".len() + e + 1)
    };
    let body = t[end..].trim().to_string();
    (body.starts_with("ℤ/") || body.starts_with(char::is_uppercase)).then(|| Product { letter, from, first: Vec::new(), body })
}

/// 因数 1 つについて分かること
pub(in crate::views) struct Factor {
    pub segs: Vec<Seg>,
    whole: bool,
    open: bool,
}

pub(in crate::views) fn factor(text: &str) -> Option<Factor> {
    let s = crate::views::setmath::read(text).ok()?;
    let v = crate::views::setmath::shape::segments(&s).or_else(|| (bare(text) == "ℝ").then(|| vec![Seg { lo: None, hi: None }]))?;
    let v = crate::views::setmath::shape::merged(v);
    let whole = v.len() == 1 && v[0].lo.is_none() && v[0].hi.is_none();
    let open = v.iter().all(|s| s.as_point().is_none() && [&s.lo, &s.hi].iter().all(|e| e.as_ref().is_none_or(|e| e.1)));
    Some(Factor { segs: v, whole, open })
}

impl Product {
    /// 座標 `k`（1 から）の因数の文
    fn at(&self, k: usize) -> Option<String> {
        match self.first.get(k - 1) {
            Some(t) => Some(t.clone()),
            None => put(&self.body, &self.letter, &(self.from + (k - 1 - self.first.len()) as i64).to_string()),
        }
    }

    pub fn constant(&self) -> bool {
        put(&self.body, &self.letter, "7") == put(&self.body, &self.letter, "8")
    }

    /// その先の因数が、どれも（ℝ の全体か・開いているか・空でないか）
    fn tail(&self) -> Option<(bool, bool)> {
        if self.constant() {
            let f = factor(&self.body)?;
            return Some((f.whole, f.open));
        }
        let [(a, ao), (b, bo)] = interval(&self.body, &lines())?;
        let infinite = [&a, &b].map(|e| e.infinity_sign().is_some());
        let low = |v: &str| if v == self.letter { self.from } else { 1 };
        // 空の区間が混ざると、直積の全体が空になる。空でないと示せるときだけ
        let filled = infinite.contains(&true) || Ratio::of(&b)?.sub(&Ratio::of(&a)?).positive(&low, ao || bo);
        filled.then_some((infinite == [true, true], (ao || infinite[0]) && (bo || infinite[1])))
    }

    /// 箱の位相・積の位相で開いているか
    fn opened(&self) -> Option<(bool, bool)> {
        let first: Vec<Factor> = self.first.iter().map(|t| factor(t)).collect::<Option<_>>()?;
        if first.iter().any(|f| f.segs.is_empty()) || self.constant() && factor(&self.body)?.segs.is_empty() {
            return Some((true, true));
        }
        let (whole, open) = self.tail()?;
        let boxed = open && first.iter().all(|f| f.open);
        Some((boxed, boxed && whole))
    }

    pub fn text(&self) -> String {
        let shown = |t: &str| crate::views::unbounded::tidy(t);
        let first: String = self.first.iter().map(|t| format!("{} × ", shown(t))).collect();
        format!("{first}∏ {}", shown(&self.body))
    }
}

/// 全部の成分が同じ列 $f(x)=(x,x,\dots)$ と決めた関数の、文字
pub(crate) fn diagonal(name: &str, lines: &[&str]) -> Option<String> {
    lines.iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        let h = h.trim();
        let v = h.strip_prefix(name)?.strip_prefix('(')?.strip_suffix(')')?;
        let r = r.trim();
        same(r, v).then(|| v.to_string())
    })
}

/// 右辺 `(x,x,…)`・`@seqof(n) (x)` が、文字 v だけの列か
fn same(r: &str, v: &str) -> bool {
    if let Some(body) = r.strip_prefix("@seqof(").and_then(|r| r.split_once(')')).map(|p| p.1) {
        return bare(body) == v;
    }
    let Some(inner) = r.strip_prefix('(').and_then(|r| r.strip_suffix(')')) else { return false };
    let items = split(inner, |c| c == ',');
    matches!(items.as_slice(), [head @ .., "…"] if head.len() >= 2 && head.iter().all(|i| *i == v))
}

const PLACE: &str = "ℝ^ℕ（実数の列の全体）の部分集合として見ています";

pub(in crate::views) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if !text.contains("@prod") && !text.contains("^(ℕ)") && !text.contains('…') && !text.contains("@seqof(") {
        return Ok(Shaped::No);
    }
    // f(x)=(x,x,…)
    if let Some((h, r)) = text.split_once('=') {
        let h = h.trim();
        if let Some((name, v)) = h.strip_suffix(')').and_then(|h| h.split_once('(')) {
            if v.chars().count() == 1 && same(r.trim(), v) {
                crate::expand::mark_def_line(name, None);
                let mut s = Scene::new(format!("{name}: ℝ → ℝ^ℕ の定義（どの座標も {v}）"));
                s.note("積の位相では連続です（座標ごとの写像がどれも連続なので）");
                s.note(format!("箱の位相では連続でありません: {name}⁻¹(∏(−1/n, 1/n)) = {{0}} は開いていません"));
                return Ok(Shaped::Scene(s));
            }
        }
    }
    let marks = outside(text, |c| "=≠∈∉⊆⊇∧∨⇒⇔<>≤≥".contains(c));
    match marks[..] {
        [] => {
            let Some(p) = product(text) else { return Ok(Shaped::No) };
            // 数列の集まり X^ℕ だけの行は、前からある説明の行
            if text.contains("^(ℕ)") && p.first.is_empty() {
                return Ok(Shaped::No);
            }
            alone(row, &p).map(Shaped::Scene)
        }
        [(k, sign @ ('∈' | '∉'))] => {
            let (l, r) = (text[..k].trim(), text[k + sign.len_utf8()..].trim());
            // 開いているか
            if let Some(boxed) = topology(r) {
                let Some(p) = product(l) else { return Ok(Shaped::No) };
                let Some((b, t)) = p.opened() else { return Ok(Shaped::Scene(open("因数の区間が開いているか・空でないかを、番号の式から示せません"))) };
                let v = if boxed { b } else { t };
                let mut s = truth(v == (sign == '∈'), &reason(&p, boxed, b, t));
                s.note(PLACE);
                if row.draw {
                    picture(row, &mut s, &p);
                }
                return Ok(Shaped::Scene(s));
            }
            member(l, sign, r)
        }
        _ => Ok(Shaped::No),
    }
}

/// 位相の名前 $\mathcal T_{\mathrm{box}}$・$\mathcal T_{\mathrm{prod}}$（箱なら真）
pub(in crate::views) fn topology(text: &str) -> Option<bool> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let sub = t.strip_prefix("{cal_T}_(")?.strip_suffix(')')?;
    match sub.trim_matches(['{', '}']) {
        "box" | "箱" => Some(true),
        "prod" | "product" | "積" => Some(false),
        _ => None,
    }
}

fn reason(p: &Product, boxed: bool, b: bool, t: bool) -> String {
    match (boxed, b, t) {
        (true, true, _) => "箱の位相の開集合は、どの因数も開いた直積（の合併）です".into(),
        (_, false, _) => "開いていない因数があります。その座標だけを見ても、端の点のまわりがはみ出します".into(),
        (false, _, true) => "制限のある座標が有限個で、残りは ℝ の全体なので、積の位相の基本の開集合です".into(),
        (false, true, false) => format!("積の位相の開集合は、有限個の座標しか制限できません。{} は限りなく多くの座標を制限しています", p.text()),
    }
}

/// 所属を、番号ごとの所属に
fn member(l: &str, sign: char, r: &str) -> Result<Shaped, String> {
    let Some(p) = product(r) else { return Ok(Shaped::No) };
    if !p.first.is_empty() {
        return Ok(Shaped::Scene(open("直積の初めの因数が別に書いてあるときの所属は、番号ごとに書いてください（∀n∈ℕ, aₙ∈Xₙ）")));
    }
    let defs = lines();
    // 一般項: (1/n)・a_(n)・決めた数列の名前 a・@seqof(n) (1/n)
    let (own, term) = match l.strip_prefix("@seqof(").and_then(|t| t.split_once(')')) {
        Some((n, body)) => (n.trim().to_string(), body.trim().to_string()),
        None => {
            let t = bare(l);
            let listed = |a: &str| defs.iter().any(|d| d.trim().starts_with(&format!("{a}_(")));
            // 名前 1 つは、決めた数列。番号の文字 n だけなら、一般項 n
            match name_of(t).filter(|a| !t.contains('_') && (listed(a) || !["n", "k", "m", "j", "i"].contains(&a.as_str()))) {
                Some(a) => {
                    let Some(n) = defs.iter().find_map(|d| d.split_once('=').and_then(|(h, _)| h.trim().strip_prefix(&a)?.strip_prefix("_(")?.strip_suffix(')').map(|n| n.trim().to_string()))) else {
                        return Err(format!("{} は、どの数列か決まっていません（{0}_n = … の行を足してください）", crate::expand::pretty_name(&a)));
                    };
                    crate::expand::note_used(&a);
                    (n.clone(), format!("{a}_({n})"))
                }
                // 式の中の番号の文字（1 つだけ）
                None => {
                    let mut vars = Vec::new();
                    match crate::parser::parse_with(t, &crate::expand::names()) {
                        Ok(e) => e.collect_vars(&mut vars),
                        Err(_) => return Ok(Shaped::No),
                    }
                    let inner = ["n", "k", "m", "j", "i"].iter().find(|v| vars.iter().any(|w| w == *v) || t.contains(&format!("_({v})")));
                    match inner {
                        Some(n) => (n.to_string(), format!("({t})")),
                        None => return Ok(Shaped::Scene(open("数列を、番号 n の式（一般項）で書いてください（例 (1/n)）"))),
                    }
                }
            }
        }
    };
    let n = &p.letter;
    let Some(body) = put(&p.body, n, &own) else { return Ok(Shaped::No) };
    let low = if p.from == 1 { format!("{own}∈ℕ") } else { format!("{own}∈ℤ∩[{},∞)", p.from) };
    crate::expand::add_note(&format!("数列が直積に入るとは、どの番号 {own} でも、{own} 番の項が {own} 番の因数に入ること"));
    let all = format!("@forall({low}) {term}∈{body}");
    Ok(Shaped::Rewrite(if sign == '∈' { all } else { format!("@exists({low}) {term}∉{body}") }))
}

/// 直積だけの行
fn alone(row: &Row, p: &Product) -> Result<Scene, String> {
    let mut s = Scene::new(format!("可算個の直積 {}（数列 (x₁, x₂, x₃, …) の集まり）", p.text()));
    match p.opened() {
        Some((b, t)) => {
            let say = |v: bool| if v { "開いている" } else { "開いていない" };
            s.note(format!("箱の位相では{}、積の位相では{}", say(b), say(t)));
            s.note(reason(p, false, b, t));
            s.note(PLACE);
        }
        None => s.note("開いているかは、因数の形から示せませんでした"),
    }
    if row.draw {
        picture(row, &mut s, p);
    }
    Ok(s)
}

/// 影と棒
fn picture(row: &Row, s: &mut Scene, p: &Product) {
    let bars = row.settings.number("ubbars", 8.0).round().clamp(3.0, 30.0) as usize;
    let Some(factors) = (1..=bars).map(|k| p.at(k).and_then(|t| factor(&t))).collect::<Option<Vec<Factor>>>() else {
        s.note("因数が区間と点の並びでないので、図は描けません");
        return;
    };
    let put = |x: f64, y: f64| -> P3 { if row.flat { row.place(&[x, y, 0.0]) } else { row.place(&[x, 0.0, y]) } };
    let px = crate::views::numbers::pixel(row);
    // 値の範囲（端のある所が全部入る）
    let ends: Vec<f64> = factors.iter().flat_map(|f| f.segs.iter().flat_map(|s| [&s.lo, &s.hi])).flatten().map(|e| e.0.v).filter(|v| v.abs() < 1e6).collect();
    let reach = ends.iter().fold(0.0f64, |m, v| m.max(v.abs())).max(0.5) * 1.25;
    let scale = 2.0 / reach;
    let clip = |s: &Seg| [s.lo.as_ref().map_or(-reach, |e| e.0.v.max(-reach)), s.hi.as_ref().map_or(reach, |e| e.0.v.min(reach))];
    // 左: 選んだ 2 つの座標の影
    let pick = |key: &str, other: usize| (row.settings.number(key, other as f64).round() as usize).clamp(1, bars);
    let (i, j) = (pick("ubi", 1), pick("ubj", 2));
    let left = -3.6;
    let shadow = |a: usize, b: usize| -> Vec<P3> {
        let mut out = Vec::new();
        for u in &factors[a - 1].segs {
            for v in &factors[b - 1].segs {
                let ([x0, x1], [y0, y1]) = (clip(u), clip(v));
                let thin = |a: f64, b: f64| if b - a < 4.0 * px / scale { [(a + b) / 2.0 - 2.0 * px / scale, (a + b) / 2.0 + 2.0 * px / scale] } else { [a, b] };
                let ([x0, x1], [y0, y1]) = (thin(x0, x1), thin(y0, y1));
                let q = |x: f64, y: f64| put(left + scale * x, scale * y);
                out.extend([q(x0, y0), q(x1, y0), q(x1, y1), q(x0, y0), q(x1, y1), q(x0, y1)]);
            }
        }
        out
    };
    let frame = [[-2.0, -2.0], [2.0, -2.0], [2.0, 2.0], [-2.0, 2.0], [-2.0, -2.0]].map(|q| put(left + q[0], q[1]));
    s.line(Layer::new(Role::Aux, &frame));
    s.line(Layer::new(Role::Faint, &[put(left - 2.0, 0.0), put(left + 2.0, 0.0), BREAK, put(left, -2.0), put(left, 2.0)]));
    let fill = s.fill(Layer::new(Role::Main, &shadow(i, j)));
    // 右: 座標ごとの棒
    let (from, step) = (0.5, 5.4 / bars as f64);
    let place = |k: usize| from + step * k as f64;
    let (mut free, mut bound, mut rails, mut dots): (Vec<P3>, Vec<P3>, Vec<P3>, Vec<P3>) = Default::default();
    for (k, f) in factors.iter().enumerate() {
        let x = place(k);
        rails.extend([put(x, -2.0), put(x, 2.0), BREAK]);
        for g in &f.segs {
            let [a, b] = clip(g);
            if g.as_point().is_some() {
                dots.push(put(x, scale * a));
                continue;
            }
            for t in [-1.0, 0.0, 1.0] {
                (if f.whole { &mut free } else { &mut bound }).extend([put(x + t * 1.6 * px, scale * a), put(x + t * 1.6 * px, scale * b), BREAK]);
            }
        }
        if step / px > 14.0 {
            s.labels.push(Label { at: put(x - 4.0 * px, -2.0 - 24.0 * px), text: (k + 1).to_string(), role: if k + 1 == i || k + 1 == j { Role::Main } else { Role::Aux } });
        }
    }
    s.line(Layer::new(Role::Faint, &rails));
    if !free.is_empty() {
        s.line(Layer::new(Role::Main, &free).tone(2).named("自由（ℝ の全体）"));
    }
    if !bound.is_empty() {
        s.line(Layer::new(Role::Main, &bound).tone(1).named("制限つき"));
    }
    if !dots.is_empty() {
        s.point(Layer::new(Role::Closed, &dots).tone(1));
    }
    s.labels.push(Label { at: put(left - 2.0, 2.0 + 10.0 * px), text: format!("横が座標 {i} への射影"), role: Role::Main });
    s.labels.push(Label { at: put(from, 2.0 + 10.0 * px), text: "座標ごとの因数".into(), role: Role::Main });
    s.labels.push(Label { at: put(place(bars), 0.0), text: "…".into(), role: Role::Aux });
    // ▶: 縦の座標を 1 つずつ先へ
    let size = s.fills[fill].len();
    let each: Vec<(usize, Vec<P3>)> = (1..=bars).filter(|k| *k != i).map(|k| (k, shadow(i, k))).filter(|f| f.1.len() == size).collect();
    if each.len() > 1 {
        let now = each.iter().position(|f| f.0 == j).unwrap_or(0);
        s.frames = Some(Frames {
            name: "座標".into(),
            times: each.iter().map(|f| f.0 as f64).collect(),
            at: now,
            tracks: vec![Track { target: Target::Fills(fill), part: Part::All, data: each.iter().flat_map(|f| f.1.iter().flatten().copied()).collect() }],
            texts: each.iter().map(|f| format!("座標 {i} と {}への射影", f.0)).collect(),
        });
    }
    s.note(format!("図は、座標 {i} ともう 1 つの座標への射影と、初めの {bars} 個の座標の棒だけです。残りの座標は、この先に限りなくあります"));
}
