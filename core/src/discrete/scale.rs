//! 時間尺度 $\mathbb T$（実数の閉じた部分集合）の上の微分 $f^\Delta(t)$ と積分 $\int_a^bf\,\Delta t$。
//!
//! 次の点 $\sigma(t)=\inf\{s\in\mathbb T\mid s>t\}$ と間 $\mu(t)=\sigma(t)-t$ で決まる:
//!
//! - $f^\Delta(t)=\frac{f(\sigma(t))-f(t)}{\mu(t)}$（$\mu(t)>0$）、右に点が続いていれば $f'(t)$
//! - $\int_a^bf\,\Delta t$ は、離れた点では $\mu(t)f(t)$（$a\le t<b$）を足し、区間の上ではふつうの積分。$\int_{\mathbb T}$ は端から端まで（いちばん右の点は $\mu=0$）
//!
//! $\mathbb T=\mathbb R$ ならふつうの微積分、$\mathbb T=\mathbb Z$ なら差分と和になる。
//!
//! 𝕋 は、有限集合・$h\mathbb Z$・$h\mathbb N$・$q^{\mathbb N}$・$q^{\mathbb Z}$・閉区間・$\mathbb R$・それらの ∪ と、区間との ∩。式の一覧の $\mathbb T=\dots$ の行
//! （[`super::scale_row`]）か、積分の下に直に書いた集合の文を [`read`] が読む。閉じていない集合（$(0,1)$・0 の無い $\{2^{-n}\}$）は断る

use super::{bin, num, put, shown, value, var};
use crate::diff::{add, diff, mul, neg, sub};
use crate::expand::Expander;
use crate::parser::{BinOp, Expr};
use crate::scene::{Layer, Role, Scene};

/// 𝕋 の部品
#[derive(Debug, Clone)]
enum Piece {
    /// 点か閉区間（端の式と値。点は両端が同じ。端は ±∞ でもよい）
    Span { lo: Expr, hi: Expr, l: f64, h: f64 },
    /// $c+hk$（k ≥ from。None なら全部の整数）
    Lattice { c: Expr, h: Expr, cv: f64, hv: f64, from: Option<i64> },
    /// $q^k$（同じ）
    Powers { q: Expr, qv: f64, from: Option<i64> },
}

#[derive(Debug, Clone)]
struct Scale {
    pieces: Vec<Piece>,
    /// ∩ の区間（端の値）
    window: (f64, f64),
}

/// 並べて足す点の数の上限（これより多ければ Σ の節にする。Σ にできない形なら断る）
const LISTED: usize = 400;
const MOST: usize = 2_000;

const CLOSE: f64 = 1e-9;

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= CLOSE * a.abs().max(1.0)
}

// ---------------------------------------------------------------------------
// 読み取り
// ---------------------------------------------------------------------------

/// いちばん外の括弧の外にある `mark` で分ける
fn split(text: &str, mark: char) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut depth = 0;
    for c in text.chars() {
        match c {
            '(' | '[' | '⦃' | '{' => depth += 1,
            ')' | ']' | '⦄' | '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 && c == mark {
            out.push(String::new());
        } else if let Some(s) = out.last_mut() {
            s.push(c);
        }
    }
    out.iter().map(|s| s.trim().to_string()).collect()
}

/// 全体を包む括弧を外す（区間 (0,1) のコンマのあるものは外さない）
fn bare(text: &str) -> &str {
    let mut t = text.trim();
    while let Some(inner) = t.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        let mut depth = 0;
        let closed = inner.chars().all(|c| {
            match c {
                '(' | '[' | '⦃' => depth += 1,
                ')' | ']' | '⦄' => depth -= 1,
                _ => {}
            }
            depth >= 0
        });
        if !closed || split(inner, ',').len() > 1 {
            break;
        }
        t = inner.trim();
    }
    t
}

const FORMS: &str = "時間尺度 𝕋 は、{1, 2, 4}・hℤ・q^ℕ・[0, 1]・ℝ と、それらの ∪ で書いてください";

impl Scale {
    fn read(x: &mut Expander, text: &str, depth: usize) -> Result<Scale, String> {
        if depth > 8 {
            return Err("𝕋 の行が、自分自身を使っています".into());
        }
        let text = bare(text);
        let mut out = Scale { pieces: Vec::new(), window: (f64::NEG_INFINITY, f64::INFINITY) };
        let parts = split(text, '∪');
        if parts.len() > 1 {
            for p in parts {
                let s = Scale::read(x, &p, depth + 1)?;
                if s.window != out.window {
                    // 部品ごとに切り取った点の並び
                    out.pieces.extend(s.components(x)?.into_iter().map(|(lo, hi, l, h)| Piece::Span { lo, hi, l, h }));
                } else {
                    out.pieces.extend(s.pieces);
                }
            }
            return Ok(out);
        }
        let parts = split(text, '∩');
        if parts.len() > 1 {
            for p in parts {
                let s = Scale::read(x, &p, depth + 1)?;
                match s.pieces.as_slice() {
                    [Piece::Span { l, h, .. }] if l < h && s.window == (f64::NEG_INFINITY, f64::INFINITY) => out.window = (out.window.0.max(*l), out.window.1.min(*h)),
                    _ if out.pieces.is_empty() => {
                        out.pieces = s.pieces;
                        out.window = (out.window.0.max(s.window.0), out.window.1.min(s.window.1));
                    }
                    _ => return Err("∩ は、区間とだけ使えます（例: 𝕋 ∩ [0, 4]）".into()),
                }
            }
            if out.pieces.is_empty() {
                let (l, h) = out.window;
                out.pieces.push(Piece::Span { lo: num(l), hi: num(h), l, h });
                out.window = (f64::NEG_INFINITY, f64::INFINITY);
            }
            return Ok(out);
        }
        out.pieces = Scale::atom(x, text, depth)?;
        Ok(out)
    }

    fn atom(x: &mut Expander, text: &str, depth: usize) -> Result<Vec<Piece>, String> {
        let read = |x: &mut Expander, t: &str| -> Result<(Expr, f64), String> {
            let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
            let v = if let Some(s) = e.infinity_sign() { f64::from(s) * f64::INFINITY } else { x.number(&e, "時間尺度 𝕋 の数")? };
            Ok((e, v))
        };
        // {1, 2, 4}・{2^n ∣ n ∈ ℕ}・{x ∣ x ∈ (…)}
        if let Some(inner) = text.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')) {
            if let [point, cond] = split(inner, '∣').as_slice() {
                let Some((name, set)) = cond.split_once('∈').map(|(a, b)| (a.trim(), b.trim())) else { return Err(FORMS.into()) };
                if point == name {
                    let s = Scale::read(x, set, depth + 1)?;
                    return s.unclipped();
                }
                return Scale::family(x, point, name, bare(set));
            }
            let mut v = Vec::new();
            for t in split(inner, ',') {
                let (e, p) = read(x, &t)?;
                v.push(Piece::Span { lo: e.clone(), hi: e, l: p, h: p });
            }
            return Ok(v);
        }
        if let (Some(open), Some(shut)) = (text.chars().next().filter(|c| "[(".contains(*c)), text.chars().last().filter(|c| "])".contains(*c))) {
            if let [a, b] = split(&text[1..text.len() - 1], ',').as_slice() {
                let ((lo, l), (hi, h)) = (read(x, a)?, read(x, b)?);
                if l > h {
                    return Err(format!("区間 {text} の端の順が逆です"));
                }
                if open == '(' && l.is_finite() || shut == ')' && h.is_finite() {
                    return Err(format!("時間尺度 𝕋 は閉じた集合です。{text} は端の点を含まないので、[ ] で書いてください"));
                }
                return Ok(vec![Piece::Span { lo, hi, l, h }]);
            }
        }
        match text {
            "ℝ" => return Ok(vec![Piece::Span { lo: num(f64::NEG_INFINITY), hi: num(f64::INFINITY), l: f64::NEG_INFINITY, h: f64::INFINITY }]),
            "ℤ" | "ℕ" => return Scale::family(x, "k", "k", text),
            _ => {}
        }
        // q^(ℕ)・2^((ℤ∩[0,∞)))
        if let Some((q, set)) = text.rsplit_once('^') {
            if set.contains(['ℕ', 'ℤ']) {
                return Scale::family(x, &format!("({q})^(k)"), "k", bare(set));
            }
        }
        // hℤ・hℕ・h(ℤ∩[0,∞))
        if let Some(at) = text.find(['ℤ', 'ℕ']) {
            let at = if text[..at].ends_with('(') { at - 1 } else { at };
            let factor = text[..at].trim();
            if !factor.is_empty() {
                return Scale::family(x, &format!("({factor})*k"), "k", bare(&text[at..]));
            }
        }
        // ほかの行で決めた集合の名前
        let line = crate::expand::current_defs().views.lines().iter().find_map(|l| l.split_once('=').filter(|(n, _)| n.trim() == text).map(|(_, r)| r.to_string()));
        match line {
            Some(r) => {
                crate::expand::note_used(text.trim_matches(['{', '}']));
                Scale::read(x, &r, depth + 1)?.unclipped()
            }
            None => Err(format!("{FORMS}（{text} は読めません）")),
        }
    }

    fn unclipped(self) -> Result<Vec<Piece>, String> {
        if self.window == (f64::NEG_INFINITY, f64::INFINITY) { Ok(self.pieces) } else { Err(FORMS.into()) }
    }

    /// $\{\text{point}\mid k\in\mathbb N\}$: k の 1 次式か、$q^k$
    fn family(x: &mut Expander, point: &str, k: &str, set: &str) -> Result<Vec<Piece>, String> {
        let from = match set.replace(' ', "").as_str() {
            "ℤ" => None,
            // ℕ は 1 から（この画面のほかの集合と同じ）
            "ℕ" => Some(1),
            "ℤ∩[0,∞)" | "ℤ∩([0,∞))" | "ℕ∪⦃0⦄" | "⦃0⦄∪ℕ" => Some(0),
            _ => return Err(FORMS.into()),
        };
        let e = crate::parser::parse_with(point, &crate::expand::names()).map_err(|e| e.to_string())?;
        let e = x.scalar(&e.substitute(&|n| (n == k).then(|| var("#k"))))?;
        if let Expr::Bin(BinOp::Pow, q, p) = &e {
            if **p == var("#k") && !q.uses_var("#k") {
                let qv = x.number(q, "q^ℕ の q")?;
                if qv <= 0.0 || qv == 1.0 {
                    return Err(format!("q^ℕ の q は、1 でない正の数にしてください（今は {}）", shown(qv)));
                }
                return Ok(vec![Piece::Powers { q: (**q).clone(), qv, from }]);
            }
        }
        let h = diff(&e, "#k")?;
        if h.uses_var("#k") {
            return Err(FORMS.into());
        }
        let c = put(&e, "#k", &num(0.0));
        let (hv, cv) = (x.number(&h, "hℤ の h")?, x.number(&c, "hℤ のずれ")?);
        if hv == 0.0 || hv < 0.0 && from.is_some() {
            return Err("hℤ の間 h は、正の数にしてください".into());
        }
        let (h, hv) = if hv < 0.0 { (neg(h), -hv) } else { (h, hv) };
        Ok(vec![Piece::Lattice { c, h, cv, hv, from }])
    }

    /// 0 に集まる点の並びが 0 を含むか（閉じているか）を確かめる
    fn closed(mut self) -> Result<Scale, String> {
        let gathers = self.pieces.iter().any(|p| match p {
            Piece::Powers { qv, from, .. } => from.is_none() || *qv < 1.0,
            _ => false,
        });
        let zero = self.pieces.iter().any(|p| matches!(p, Piece::Span { l, h, .. } if *l <= 0.0 && 0.0 <= *h));
        if gathers && !zero && self.window.0 <= 0.0 {
            // q^ℤ は、いつも 0 を足して閉じたもの（教科書の上線）として使う
            if self.window.1 >= 0.0 && self.pieces.iter().any(|p| matches!(p, Piece::Powers { from: None, .. })) {
                crate::expand::add_note("q^ℤ の点は 0 に集まるので、0 も入れて閉じた集合にしました");
                self.pieces.push(Piece::Span { lo: num(0.0), hi: num(0.0), l: 0.0, h: 0.0 });
                return Ok(self);
            }
            return Err("時間尺度 𝕋 は閉じた集合です。点が 0 に集まるので、0 も入れてください（𝕋 = q^ℕ ∪ {0}）".into());
        }
        Ok(self)
    }

    // -----------------------------------------------------------------------
    // 点の並び
    // -----------------------------------------------------------------------

    /// 並べた点の、`t` より大きい最小の点（式と値）。`t` の右に区間が続けば None を中に入れる
    fn next(&self, t: f64, up: bool) -> Jump {
        let inside = |v: f64| (v >= self.window.0 - CLOSE) && (v <= self.window.1 + CLOSE);
        let mut best: Option<(Expr, f64)> = None;
        let mut keep = |e: Expr, v: f64| {
            let beyond = if up { v > t && !same(v, t) } else { v < t && !same(v, t) };
            if beyond && inside(v) && best.as_ref().is_none_or(|(_, b)| if up { v < *b } else { v > *b }) {
                best = Some((e, v));
            }
        };
        for p in &self.pieces {
            match p {
                Piece::Span { lo, hi, l, h } => {
                    let end = if up { h.min(self.window.1) } else { l.max(self.window.0) };
                    let within = *l <= t + CLOSE && t <= *h + CLOSE;
                    if within && l < h && !same(t, end) {
                        return Jump::Dense;
                    }
                    keep(lo.clone(), *l);
                    keep(hi.clone(), *h);
                }
                Piece::Lattice { c, h, cv, hv, from } => {
                    let k = (t - cv) / hv;
                    let k = if up { (k + CLOSE).floor() + 1.0 } else { (k - CLOSE).ceil() - 1.0 };
                    let k = if up { k.max(from.map_or(f64::NEG_INFINITY, |f| f as f64)) } else { k };
                    if from.is_none_or(|f| k >= f as f64) {
                        keep(add(c.clone(), mul(num(k), h.clone())), cv + k * hv);
                    }
                }
                Piece::Powers { q, qv, from } => {
                    let first = from.map(|f| qv.powi(f as i32));
                    if t <= 0.0 {
                        if up && *qv > 1.0 {
                            if let (Some(f), Some(v)) = (from, first) {
                                keep(power(q, *f), v);
                                continue;
                            }
                        }
                        if up {
                            // 0 に集まる並び
                            return if t == 0.0 { Jump::Gathers } else { continue };
                        }
                        continue;
                    }
                    let k = t.ln() / qv.ln();
                    let grow = up == (*qv > 1.0);
                    let mut k = if grow { (k + 1e-9).floor() + 1.0 } else { (k - 1e-9).ceil() - 1.0 };
                    if let Some(f) = from {
                        if k < *f as f64 {
                            if !grow {
                                continue;
                            }
                            k = *f as f64;
                        }
                    }
                    keep(power(q, k as i64), qv.powf(k));
                }
            }
        }
        best.map_or(Jump::End, |(e, _)| Jump::To(e))
    }

    fn contains(&self, t: f64) -> bool {
        if t < self.window.0 - CLOSE || t > self.window.1 + CLOSE {
            return false;
        }
        let whole = |k: f64, from: &Option<i64>| (k - k.round()).abs() < 1e-7 && from.is_none_or(|f| k.round() >= f as f64);
        self.pieces.iter().any(|p| match p {
            Piece::Span { l, h, .. } => (*l <= t || same(*l, t)) && (t <= *h || same(*h, t)),
            Piece::Lattice { cv, hv, from, .. } => whole((t - cv) / hv, from),
            Piece::Powers { qv, from, .. } => t > 0.0 && whole(t.ln() / qv.ln(), from),
        })
    }

    /// 点と区間を、左から順に（重なりはまとめる）。数えきれなければ誤り
    fn components(&self, x: &mut Expander) -> Result<Vec<(Expr, Expr, f64, f64)>, String> {
        let _ = &x;
        let many = || format!("計算が大きすぎます（𝕋 の点が {MOST} 個より多くなります。積分の範囲 a, b を有限の数で書いてください）");
        let (w0, w1) = self.window;
        let mut v: Vec<(Expr, Expr, f64, f64)> = Vec::new();
        for p in &self.pieces {
            match p {
                Piece::Span { lo, hi, l, h } => {
                    if *h < w0 - CLOSE || *l > w1 + CLOSE {
                        continue;
                    }
                    let (lo, l) = if *l < w0 { (num(w0), w0) } else { (lo.clone(), *l) };
                    let (hi, h) = if *h > w1 { (num(w1), w1) } else { (hi.clone(), *h) };
                    v.push((lo, hi, l, h));
                }
                Piece::Lattice { c, h, cv, hv, from } => {
                    let first = ((w0 - cv) / hv - 1e-7).ceil().max(from.map_or(f64::NEG_INFINITY, |f| f as f64));
                    let last = ((w1 - cv) / hv + 1e-7).floor();
                    if last - first > MOST as f64 || !first.is_finite() || !last.is_finite() {
                        return Err(many());
                    }
                    for k in first as i64..=last as i64 {
                        let e = add(c.clone(), mul(num(k as f64), h.clone()));
                        v.push((e.clone(), e, cv + k as f64 * hv, cv + k as f64 * hv));
                    }
                }
                Piece::Powers { q, qv, from } => {
                    if w1 <= 0.0 {
                        continue;
                    }
                    let place = |t: f64| t.ln() / qv.ln();
                    let (a, b) = if *qv > 1.0 { (place(w0.max(0.0)), place(w1)) } else { (place(w1), place(w0.max(0.0))) };
                    let first = (a - 1e-7).ceil().max(from.map_or(f64::NEG_INFINITY, |f| f as f64));
                    let last = (b + 1e-7).floor();
                    if last - first > MOST as f64 || !first.is_finite() || !last.is_finite() {
                        return Err(many());
                    }
                    for k in first as i64..=last as i64 {
                        v.push((power(q, k), power(q, k), qv.powi(k as i32), qv.powi(k as i32)));
                    }
                }
            }
        }
        v.sort_by(|a, b| a.2.total_cmp(&b.2));
        let mut out: Vec<(Expr, Expr, f64, f64)> = Vec::new();
        for (lo, hi, l, h) in v {
            match out.last_mut() {
                Some(p) if l <= p.3 || same(l, p.3) => {
                    if h > p.3 {
                        p.1 = hi;
                        p.3 = h;
                    }
                }
                _ => out.push((lo, hi, l, h)),
            }
        }
        Ok(out)
    }
}

enum Jump {
    /// すぐ右（左）に区間が続く
    Dense,
    /// 点が集まる所
    Gathers,
    /// 次の点
    To(Expr),
    /// 端
    End,
}

fn power(q: &Expr, k: i64) -> Expr {
    match k {
        0 => num(1.0),
        1 => q.clone(),
        _ => bin(BinOp::Pow, q.clone(), num(k as f64)),
    }
}

/// 使う時間尺度: 𝕋 の行か、書いた集合の文
fn current(x: &mut Expander, text: Option<&str>) -> Result<Scale, String> {
    let row = || super::scale_row().ok_or("時間尺度 𝕋 を決める行がありません（𝕋 = {1, 2, 4, 8}・𝕋 = hℤ・𝕋 = [0, 1] ∪ {2, 3} のような行を足してください）");
    let text = match text {
        // 引用符の中の波括弧は ⟨ ⟩ で届く（行の頭の集合の見分けに当たらないように）
        Some(t) => t.replace('⟨', "⦃").replace('⟩', "⦄").replace("{vec_T}", &format!("({})", if t.contains("{vec_T}") { row()? } else { String::new() })),
        None => row()?,
    };
    crate::expand::note_used("vec_T");
    crate::views::note_sliders(&text, x.params);
    Scale::read(x, &text, 0)?.closed()
}

/// 1 つだけの部品の番号の式（文字の端も使える形）
enum Plain<'a> {
    Real,
    Lattice(&'a Expr, &'a Expr, Option<i64>),
    Powers(&'a Expr, f64, Option<i64>),
}

impl Scale {
    fn plain(&self) -> Option<Plain<'_>> {
        if self.window != (f64::NEG_INFINITY, f64::INFINITY) {
            return None;
        }
        match self.pieces.as_slice() {
            [Piece::Span { l, h, .. }] if l.is_infinite() && h.is_infinite() => Some(Plain::Real),
            [Piece::Lattice { c, h, from, .. }] => Some(Plain::Lattice(c, h, *from)),
            [Piece::Powers { q, qv, from }] => Some(Plain::Powers(q, *qv, *from)),
            // {0} を足して閉じたもの
            [Piece::Powers { q, qv, from }, Piece::Span { l, h, .. }] | [Piece::Span { l, h, .. }, Piece::Powers { q, qv, from }] if *l == 0.0 && *h == 0.0 => Some(Plain::Powers(q, *qv, *from)),
            _ => None,
        }
    }
}

pub(super) fn form(x: &mut Expander, op: &str, args: &[Expr], exact: bool) -> Result<Expr, String> {
    match (op, args) {
        ("tsint", [Expr::Var(t), Expr::Text(set), body]) => {
            let s = current(x, Some(set))?;
            whole(x, &s, t, body, exact)
        }
        ("tsint", [Expr::Var(t), a, b, body]) => {
            let s = current(x, None)?;
            between(x, s, t, (a, b), body, exact)
        }
        ("tsdiff", [Expr::Var(t), at, body]) => {
            let s = current(x, None)?;
            derivative(x, &s, t, at, body)
        }
        ("tsnext" | "tsprev" | "tsgrain", [t]) => {
            let s = current(x, None)?;
            let e = jump(x, &s, t, op != "tsprev")?;
            Ok(if op == "tsgrain" { bin(BinOp::Sub, e, t.clone()) } else { e })
        }
        _ => Err("時間尺度の書き方が違います".into()),
    }
}

/// $\sigma(t)$（`up`）か $\rho(t)$。端では t 自身
fn jump(x: &mut Expander, s: &Scale, t: &Expr, up: bool) -> Result<Expr, String> {
    if let Some(v) = value(x, t) {
        member(s, v)?;
        return Ok(match s.next(v, up) {
            Jump::To(e) => e,
            _ => t.clone(),
        });
    }
    let step = |e: &Expr| if up { bin(BinOp::Add, t.clone(), e.clone()) } else { bin(BinOp::Sub, t.clone(), e.clone()) };
    match s.plain() {
        Some(Plain::Real) => Ok(t.clone()),
        Some(Plain::Lattice(_, h, from)) if up || from.is_none() => Ok(step(h)),
        Some(Plain::Powers(q, qv, _)) if up && qv > 1.0 => Ok(bin(BinOp::Mul, q.clone(), t.clone())),
        _ => Err("この 𝕋 では、t に 𝕋 の点の数を入れてください".into()),
    }
}

fn member(s: &Scale, v: f64) -> Result<(), String> {
    if s.contains(v) { Ok(()) } else { Err(format!("{} は時間尺度 𝕋 の点ではありません", shown(v))) }
}

fn derivative(x: &mut Expander, s: &Scale, t: &str, at: &Expr, body: &Expr) -> Result<Expr, String> {
    let ordinary = |x: &mut Expander| -> Result<Expr, String> {
        let f = x.scalar(body)?;
        let p = x.scalar(at)?;
        Ok(put(&crate::diff::diff_n_marked(&f, t, 1)?, t, &p))
    };
    if let Some(v) = value(x, at) {
        member(s, v)?;
        return match s.next(v, true) {
            Jump::Dense => ordinary(x),
            Jump::To(next) => Ok(quotient(body, t, at, &next)),
            Jump::Gathers => Err(format!("{} は 𝕋 の点が集まる所なので、f^Δ はそこでの極限になり、まだ計算できません", shown(v))),
            // 右の端: 左から点が続いていれば f′、離れていれば決まらない
            Jump::End => match s.next(v, false) {
                Jump::Dense => ordinary(x),
                _ => Err(format!("{} は 𝕋 のいちばん右の離れた点なので、f^Δ は決まりません（次の点がありません）", shown(v))),
            },
        };
    }
    match s.plain() {
        Some(Plain::Real) => ordinary(x),
        Some(Plain::Lattice(..)) | Some(Plain::Powers(..)) => {
            let next = jump(x, s, at, true)?;
            crate::expand::add_note("この式は、𝕋 の点の上だけで f^Δ(t) の値です");
            Ok(quotient(body, t, at, &next))
        }
        None => Err("この 𝕋 では、f^Δ(t) の t に 𝕋 の点の数を入れてください".into()),
    }
}

/// $\frac{f(\sigma)-f(t)}{\sigma-t}$
fn quotient(body: &Expr, t: &str, at: &Expr, next: &Expr) -> Expr {
    let f = |p: &Expr| put(body, t, p);
    bin(BinOp::Div, bin(BinOp::Sub, f(next), f(at)), bin(BinOp::Sub, next.clone(), at.clone()))
}

const K: &str = "k′";

/// $\sum_{k=lo}^{hi}$
fn series(lo: Expr, hi: Expr, body: Expr) -> Expr {
    Expr::Binder { op: "sum".into(), var: K.into(), args: vec![lo, hi], body: Box::new(body) }
}

/// 𝕋 の全体の上の積分
fn whole(x: &mut Expander, s: &Scale, t: &str, body: &Expr, exact: bool) -> Result<Expr, String> {
    let f = |p: &Expr| put(body, t, p);
    let inf = || Expr::Num(f64::INFINITY);
    let k = || var(K);
    match s.plain() {
        Some(Plain::Lattice(c, h, from)) => {
            let at = |k: Expr| add(c.clone(), mul(h.clone(), k));
            let up = |from: i64| series(num(from as f64), inf(), bin(BinOp::Mul, h.clone(), f(&at(k()))));
            return Ok(match from {
                Some(n) => up(n),
                None => bin(BinOp::Add, up(0), series(num(1.0), inf(), bin(BinOp::Mul, h.clone(), f(&at(neg(k())))))),
            });
        }
        Some(Plain::Powers(q, qv, from)) => {

            return match from {
                Some(n) if qv > 1.0 => {
                    Ok(rising(x, q, n, &f, exact))
                }
                // 点は q^n から 0 へ下がる。左の点 q^{k+1} の右の間は q^k − q^{k+1}
                Some(n) => Ok(falling(q, n, &f)),
                None => {
                    // 1 から右と、0 から 1 まで。どちらも、大きいほうの q で
                    let (big, small) = if qv > 1.0 { (q.clone(), bin(BinOp::Div, num(1.0), q.clone())) } else { (bin(BinOp::Div, num(1.0), q.clone()), q.clone()) };
                    Ok(bin(BinOp::Add, rising(x, &big, 0, &f, exact), falling(&small, 0, &f)))
                }
            };
        }
        _ => {}
    }
    let parts = s.components(x)?;
    Ok(accumulate(&parts, t, body))
}

/// $\{q^k\}\cup\{0\}$（0 < q < 1）の、0 から $q^n$ までの積分 $\sum_{k\ge n}(q^k-q^{k+1})f(q^{k+1})$
fn falling(q: &Expr, n: i64, f: &dyn Fn(&Expr) -> Expr) -> Expr {
    let at = |k: Expr| bin(BinOp::Pow, q.clone(), k);
    let next = at(bin(BinOp::Add, var(K), num(1.0)));
    let gap = bin(BinOp::Mul, bin(BinOp::Sub, num(1.0), q.clone()), at(var(K)));
    series(num(n as f64), Expr::Num(f64::INFINITY), bin(BinOp::Mul, gap, f(&next)))
}

/// q > 1 の、$q^n$ から ∞ までの積分 $\sum_{k\ge n}(q-1)q^kf(q^k)$
fn rising(x: &mut Expander, q: &Expr, n: i64, f: &dyn Fn(&Expr) -> Expr, exact: bool) -> Expr {
    let at = bin(BinOp::Pow, q.clone(), var(K));
    let gap = bin(BinOp::Mul, bin(BinOp::Sub, q.clone(), num(1.0)), at.clone());
    super::endless_sum(x, K, n, bin(BinOp::Mul, gap, f(&at)), exact)
}

/// 左から順の点と区間の上の和
fn accumulate(parts: &[(Expr, Expr, f64, f64)], t: &str, body: &Expr) -> Expr {
    let mut out: Vec<Expr> = Vec::new();
    for (i, (lo, hi, l, h)) in parts.iter().enumerate() {
        if l < h {
            out.push(Expr::Binder { op: "int".into(), var: t.into(), args: vec![lo.clone(), hi.clone()], body: Box::new(body.clone()) });
        }
        if let Some((next, ..)) = parts.get(i + 1) {
            out.push(bin(BinOp::Mul, bin(BinOp::Sub, next.clone(), hi.clone()), put(body, t, hi)));
        }
    }
    super::sum(out)
}

/// $\int_a^bf\,\Delta t$
fn between(x: &mut Expander, mut s: Scale, t: &str, (a, b): (&Expr, &Expr), body: &Expr, exact: bool) -> Result<Expr, String> {
    if matches!(s.plain(), Some(Plain::Real)) {
        return Ok(Expr::Binder { op: "int".into(), var: t.into(), args: vec![a.clone(), b.clone()], body: Box::new(body.clone()) });
    }
    let mut end = |e: &Expr| match e.infinity_sign() {
        Some(s) => Some(f64::from(s) * f64::INFINITY),
        None => value(x, e),
    };
    let f = |p: &Expr| put(body, t, p);
    let (Some(av), Some(bv)) = (end(a), end(b)) else {
        // 文字の端: c + hk の形の番号の和
        let Some(Plain::Lattice(c, h, _)) = s.plain() else { return Err("この 𝕋 では、積分の端を 𝕋 の点の数で書いてください".into()) };
        let place = |e: &Expr| {
            let d = if super::literal(c) == Some(0.0) { e.clone() } else { sub(e.clone(), c.clone()) };
            if super::literal(h) == Some(1.0) { d } else { bin(BinOp::Div, d, h.clone()) }
        };
        crate::expand::add_note("端の文字は、𝕋 の点（a ≤ b）とします");
        let at = add(c.clone(), mul(h.clone(), var(K)));
        let last = bin(BinOp::Sub, place(b), num(1.0));
        return Ok(series(place(a), last, mul(h.clone(), f(&at))));
    };
    for v in [av, bv] {
        if v.is_finite() {
            member(&s, v)?;
        }
    }
    if av > bv {
        return Ok(Expr::Neg(Box::new(between(x, s, t, (b, a), body, exact)?)));
    }
    if av == bv {
        return Ok(Expr::Num(0.0));
    }
    let index = |k: f64| num(k.round());
    match s.plain() {
        Some(Plain::Lattice(c, h, from)) => {
            let Piece::Lattice { cv, hv, .. } = s.pieces[0] else { return Err("内部エラー: 時間尺度".into()) };
            let (lo, hi) = ((av - cv) / hv, (bv - cv) / hv - 1.0);
            if hi - lo > LISTED as f64 {
                let at = add(c.clone(), mul(h.clone(), var(K)));
                if lo.is_infinite() && from.is_none() {
                    return Err("−∞ からの Δ 積分は、まだ計算できません（端を有限の数で書いてください）".into());
                }
                let last = if hi.is_infinite() { Expr::Num(f64::INFINITY) } else { index(hi) };
                return Ok(series(index(lo), last, mul(h.clone(), f(&at))));
            }
        }
        Some(Plain::Powers(q, qv, _)) => {
            let place = |v: f64| v.ln() / qv.ln();
            if qv > 1.0 && bv.is_infinite() && av > 0.0 {
                return Ok(rising(x, q, place(av).round() as i64, &f, exact));
            }
            if bv.is_infinite() && matches!(s.plain(), Some(Plain::Powers(_, _, None))) {
                if av == 0.0 {
                    return whole(x, &s, t, body, exact);
                }
                if qv < 1.0 {
                    return Ok(rising(x, &bin(BinOp::Div, num(1.0), q.clone()), -place(av).round() as i64, &f, exact));
                }
            }
            if av == 0.0 {
                // 0 に集まる並び（q > 1 なら、1/q の並びとして）
                let (q, k) = if qv < 1.0 { (q.clone(), place(bv)) } else { (bin(BinOp::Div, num(1.0), q.clone()), -place(bv)) };
                if qv < 1.0 || matches!(s.plain(), Some(Plain::Powers(_, _, None))) {
                    return Ok(falling(&q, k.round() as i64, &f));
                }
            }
        }
        _ => {}
    }
    s.window = (s.window.0.max(av), s.window.1.min(bv));
    let parts = s.components(x)?;
    Ok(accumulate(&parts, t, body))
}

/// $\int f\,\Delta t$ の図（`views/scale_steps.rs`）の材料: 積む範囲の点と区間
pub(crate) struct Walk {
    /// 左から順の (左の端, 右の端)。点は両端が同じ
    pub parts: Vec<(f64, f64)>,
    pub letter: String,
    pub body: Expr,
    /// 上の端のほうが小さく、符号が逆か
    pub back: bool,
    /// 表示範囲で切ったか、点の集まる所のそばを省いたか（足した数が値と同じにならない）
    pub partial: bool,
}

/// 積分の引数（[`form`] の `tsint` と同じ）から。`view` は、終わりの無い範囲を切る表示範囲
pub(crate) fn walk(x: &mut Expander, args: &[Expr], view: (f64, f64)) -> Result<Walk, String> {
    let (mut s, t, ends, body) = match args {
        [Expr::Var(t), Expr::Text(set), body] => (current(x, Some(set))?, t, None, body),
        [Expr::Var(t), a, b, body] => {
            let mut end = |e: &Expr| e.infinity_sign().map(|s| f64::from(s) * f64::INFINITY).or_else(|| value(x, e));
            let ends = end(a).zip(end(b)).ok_or("端が数でない積分は、図にしません")?;
            (current(x, None)?, t, Some(ends), body)
        }
        _ => return Err("時間尺度の書き方が違います".into()),
    };
    let mut back = false;
    if let Some((a, b)) = ends {
        for v in [a, b].into_iter().filter(|v| v.is_finite()) {
            member(&s, v)?;
        }
        back = a > b;
        s.window = (s.window.0.max(a.min(b)), s.window.1.min(a.max(b)));
    }
    let (lo, hi) = s.window;
    let endless = |p: &Piece, right: bool| match p {
        Piece::Span { l, h, .. } => if right { *h > view.1 } else { *l < view.0 },
        Piece::Lattice { from, .. } => right || from.is_none(),
        Piece::Powers { qv, from, .. } => right && (*qv > 1.0 || from.is_none()),
    };
    // 終わりの無い側は、画面の端まで
    let mut partial = false;
    if lo == f64::NEG_INFINITY && s.pieces.iter().any(|p| endless(p, false)) {
        s.window.0 = view.0;
        partial = true;
    }
    if hi == f64::INFINITY && s.pieces.iter().any(|p| endless(p, true)) {
        s.window.1 = view.1;
        partial = true;
    }
    // 0 に点が集まる並びは、画面で見分けられる細かさまで
    let near = (view.1 - view.0) * 1e-3;
    let gathers = s.window.0 <= 0.0 && s.window.1 > 0.0 && s.pieces.iter().any(|p| matches!(p, Piece::Powers { qv, from, .. } if from.is_none() || *qv < 1.0));
    let mut parts = Vec::new();
    if gathers {
        partial = true;
        for (a, b) in [(s.window.0, 0.0), (near, s.window.1)] {
            parts.extend(Scale { window: (a, b), ..s.clone() }.components(x)?);
        }
    } else {
        parts = s.components(x)?;
    }
    Ok(Walk { parts: parts.into_iter().map(|p| (p.2, p.3)).collect(), letter: t.clone(), body: body.clone(), back, partial })
}

/// 𝕋 の行の右辺が、機能の図 [`scene`] で描く時間尺度の書き方か
fn is_scale_text(t: &str) -> bool {
    let known = !t.contains('∪') && (t.starts_with(['⦃', '[', '(']) && t.ends_with(['⦄', ']', ')']) || matches!(t, "ℝ" | "ℤ" | "ℕ"));
    !known && t.contains(['ℤ', 'ℕ', '∪', '∩'])
}

/// 式の一覧の 𝕋 の行が、時間尺度の書き方か（種類の文の名前を「ベクトル T」にしない）
pub(crate) fn is_row_text() -> bool {
    super::scale_row().is_some_and(|t| is_scale_text(bare(&t)))
}

/// 𝕋 の行 `{vec_T}=…` の図: 点と区間を数直線の上に。今までの集合の行で読める有限集合・ℝ などは None（今までの図）
pub(super) fn scene(row: &crate::views::Row) -> Option<Result<Scene, String>> {
    let (name, text) = row.source.split_once('=')?;
    if name.trim() != "{vec_T}" || text.contains('=') {
        return None;
    }
    let t = bare(text);
    if !is_scale_text(t) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    crate::views::note_sliders(text, row.params);
    Some(picture(&mut x, row, t))
}

fn picture(x: &mut Expander, row: &crate::views::Row, text: &str) -> Result<Scene, String> {
    let mut s = Scale::read(x, text, 0)?.closed()?;
    // 見えている範囲の点。集まる所では、画面で見分けられる細かさまで
    let (l, h) = (row.view[0], row.view[1]);
    let near = (h - l) * 1e-3;
    let gathers = s.pieces.iter().any(|p| matches!(p, Piece::Powers { .. }));
    let own = s.window;
    s.window = (own.0.max(l), own.1.min(h));
    let mut parts = Vec::new();
    if gathers {
        // 0 のそばを除いて並べる
        for (a, b) in [(s.window.0, 0.0f64.min(s.window.1)), (near.max(s.window.0), s.window.1)] {
            if a <= b {
                parts.extend(Scale { window: (a, b), ..s.clone() }.components(x)?);
            }
        }
    } else {
        parts = s.components(x)?;
    }
    let at = |v: f64| row.place(&[v]);
    let points: Vec<_> = parts.iter().filter(|p| p.2 == p.3).map(|p| at(p.2)).collect();
    let mut out = Scene::new("時間尺度 𝕋（画面に入る点と区間）");
    for p in parts.iter().filter(|p| p.2 < p.3) {
        out.line(Layer::new(Role::Main, &[at(p.2), at(p.3)]));
        out.point(Layer::new(Role::Closed, &[at(p.2), at(p.3)]));
    }
    if !points.is_empty() {
        out.point(Layer::new(Role::Main, &points));
    }
    Ok(out)
}
