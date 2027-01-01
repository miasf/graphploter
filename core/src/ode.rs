//! 常微分方程式の解法（計画 `docs/plan-math-notation.md` の M9）。ドルマン・プリンス法（5 次・4 次の組、刻み幅は自動）。
//!
//! $$\frac{d\mathbf y}{dt} = \mathbf f(t, \mathbf y), \qquad \text{成分 } i \text{ の 1 歩の誤差の見積もり} \le 10^{-9} + 10^{-6}\,\lvert y_i\rvert$$
//!
//! 同じ入力なら同じ出力になるように、時間ではなく歩数だけで打ち切る

use crate::parser::{Chain, Expr, Rel};

// ---- 行に書いた独立変数の範囲 y' = f(x, y), 0 ≤ x ≤ 3（文書 33 の残りの組 2） ----

/// 範囲の文 `x∈[0,3]` を、不等式の連鎖 `0<=x<=3` に（ほかの所は変えない）。変わらなければ None
pub(crate) fn opened_ranges(source: &str) -> Option<String> {
    if !source.contains('∈') {
        return None;
    }
    let mut depth = 0;
    let mut parts = vec![String::new()];
    for c in source.chars() {
        depth += i32::from("([⦃".contains(c)) - i32::from(")]⦄".contains(c));
        if c == ',' && depth == 0 {
            parts.push(String::new());
        } else if let Some(p) = parts.last_mut() {
            p.push(c);
        }
    }
    let mut changed = false;
    for p in &mut parts {
        let Some((name, set)) = p.split_once('∈') else { continue };
        let (name, mut set) = (name.trim(), set.trim());
        // 打った行は、集合を ( ) で包んで届く
        while let Some(inner) = set.strip_prefix('(').and_then(|s| s.strip_suffix(')')).filter(|s| s.starts_with(['[', '(']) && s.ends_with([']', ')'])) {
            set = inner.trim();
        }
        let (Some(open), Some(shut)) = (set.chars().next().filter(|c| "[(".contains(*c)), set.chars().last().filter(|c| ")]".contains(*c))) else { continue };
        let inner = &set[1..set.len() - 1];
        let mut depth = 0;
        let commas: Vec<usize> = inner
            .char_indices()
            .filter(|(_, c)| {
                depth += i32::from("([⦃".contains(*c)) - i32::from(")]⦄".contains(*c));
                *c == ',' && depth == 0
            })
            .map(|p| p.0)
            .collect();
        let [k] = commas.as_slice() else { continue };
        if name.is_empty() || !name.chars().all(char::is_alphabetic) {
            continue;
        }
        let (a, b) = (inner[..*k].trim(), inner[k + 1..].trim());
        let below = if open == '[' { "<=" } else { "<" };
        let above = if shut == ']' { "<=" } else { "<" };
        *p = match (a.contains('∞'), b.contains('∞')) {
            (false, false) => format!("{a}{below}{name}{above}{b}"),
            (false, true) => format!("{a}{below}{name}"),
            (true, false) => format!("{name}{above}{b}"),
            _ => continue,
        };
        changed = true;
    }
    changed.then(|| parts.join(","))
}

/// 文字 1 つの不等式 `t>0`・`0<=p<=1` を、所属の文 `t∈(0,∞)`・`p∈[0,1]` に
pub(crate) fn as_interval(text: &str) -> Option<String> {
    let t: String = text.chars().filter(|c| *c != ' ').collect::<String>().replace('≤', "<=").replace('≥', ">=");
    let down = t.contains('>');
    if down && t.contains('<') || t.contains('∈') {
        return None;
    }
    let sign = if down { '>' } else { '<' };
    // 区切りごとの、等号の有無
    let mut parts: Vec<(String, bool)> = Vec::new();
    for (k, p) in t.split(sign).enumerate() {
        let (closed, p) = p.strip_prefix('=').map_or((false, p), |p| (true, p));
        parts.push((p.to_string(), k > 0 && closed));
    }
    if down {
        // 大きいほうから書いたものを、小さいほうから
        let marks: Vec<bool> = parts.iter().skip(1).map(|p| p.1).rev().collect();
        parts = parts.iter().rev().enumerate().map(|(k, p)| (p.0.clone(), k > 0 && marks[k - 1])).collect();
    }
    let letter = |s: &str| !s.is_empty() && s.chars().all(char::is_alphabetic);
    let (lo, hi) = (|closed: bool| if closed { '[' } else { '(' }, |closed: bool| if closed { ']' } else { ')' });
    match parts.as_slice() {
        [(v, _), (b, c)] if letter(v) => Some(format!("{v}∈((-∞,{b}{})", hi(*c))),
        [(a, _), (v, c)] if letter(v) => Some(format!("{v}∈({}{a},∞))", lo(*c))),
        [(a, _), (v, c), (b, d)] if letter(v) => Some(format!("{v}∈({}{a},{b}{})", lo(*c), hi(*d))),
        _ => None,
    }
}

/// 未知関数の名前と、`(pu')'` の形を、y の行に直した文（文書 36 の RG2）
pub(crate) struct Prepared {
    pub text: String,
    /// 書いてあった未知関数の名前
    pub name: String,
}

/// 式 1 本の微分方程式の行 `-u''=1,u(0)=0,u(1)=0` の未知関数 u を y に、`(p u')'` を `p u''+p' u'` に直す。直す所が無ければ None。
/// 受けるのは、プライムの付いた名前が 1 つだけで、それが y か「スライダー・定義・座標のどれでもない名前」のとき
/// （定義した関数の f'・連立の x'=…, y'=… は今までどおり）
pub(crate) fn prepared(source: &str, params: &crate::eval::Params) -> Option<Prepared> {
    use crate::parser::Tok;
    if !source.contains(['\'', '′']) || !source.contains('=') || source.contains(['∀', '∃', '@']) || source.contains(|c| crate::parser::LOGIC_CHARS.contains(c)) || crate::generic::definition(source).is_some() {
        return None;
    }
    let toks: Vec<crate::parser::Token> = crate::parser::tokenize(source).ok()?.into_iter().filter(|t| t.tok != Tok::Eof).collect();
    let n = toks.len();
    let tok = |k: usize| toks.get(k).map(|t| &t.tok);
    let var = |k: usize| if let Some(Tok::Var(v)) = tok(k) { Some(v.as_str()) } else { None };
    let mut names: Vec<&str> = (1..n).filter(|k| toks[*k].tok == Tok::Prime).filter_map(|k| var(k - 1)).collect();
    names.dedup();
    let [name] = names[..] else { return None };
    // `i'=-i` のような、名前でないもののプライムがあれば、今までの道が説明する
    if (1..n).any(|k| toks[k].tok == Tok::Prime && var(k - 1).is_none() && !matches!(toks[k - 1].tok, Tok::Prime | Tok::RParen)) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let book = crate::forms::Book::new(lines, params);
    let own = name == "y";
    // 条件 u(a)=… の点。4 番目からの座標 w は、2 つの点の条件があるときだけ未知関数の名前（1 つなら、時間 t の式 w'=… の書き方）
    let mut points: Vec<String> = crate::views::split_args(source)?
        .iter()
        .filter_map(|p| {
            let (l, _) = p.text.split_once('=')?;
            let rest = l.trim().strip_prefix(crate::views::written(name).as_str())?.trim_start_matches(['\'', '′']);
            Some(rest.strip_prefix('(')?.strip_suffix(')')?.trim().to_string())
        })
        .collect();
    points.sort();
    points.dedup();
    let coordinate = crate::equation::coord_index(name).is_some_and(|k| k < 3 || points.len() < 2);
    if !own && (coordinate || params.contains_key(name) || book.sides(name).is_some() || crate::expand::is_defined(name) || defs.views.get(name).is_some()) {
        return None;
    }
    let grouped = (1..n).any(|k| toks[k].tok == Tok::Prime && toks[k - 1].tok == Tok::RParen);
    if own && !grouped || !own && (0..n).any(|k| var(k) == Some("y")) {
        return None;
    }
    // 名前の自由な系 `u'=-u, u(0)=1`（文書 25 の FV18）は、解いた形で、条件の点が 1 つまで。それは今までどおり時間 t の図。
    // ここで受けるのは、解いていない形 `-u''=1`・`u''+u=0` と、条件の点が 2 つのもの
    let first = toks.iter().position(|t| t.tok == Tok::Rel(Rel::Eq))?;
    let left: Vec<&Tok> = toks[..first].iter().map(|t| &t.tok).collect();
    let solved = matches!(left.first(), Some(Tok::Var(v)) if v == name) && left.len() > 1 && left[1..].iter().all(|t| **t == Tok::Prime);
    let unknown = left.iter().any(|t| matches!(t, Tok::Var(v) if v == name)) || !left.iter().any(|t| matches!(t, Tok::Var(_)));
    if !own && (solved && points.len() < 2 || !unknown) {
        return None;
    }
    // 独立変数: x。x が無くて t だけがあれば t
    let has = |v: &str| (0..n).any(|k| var(k) == Some(v));
    let time = !has("x") && has("t") && !params.contains_key("t");
    let x = if time { "t" } else { "x" };
    let chars: Vec<char> = source.chars().collect();
    let slice = |k: usize| -> String { chars[toks[k].pos..toks.get(k + 1).map_or(chars.len(), |t| t.pos)].iter().collect::<String>().trim().to_string() };
    let close = |k: usize| -> Option<usize> {
        let mut depth = 0;
        (k..n).find(|j| {
            depth += i32::from(toks[*j].tok == Tok::LParen) - i32::from(toks[*j].tok == Tok::RParen);
            depth == 0
        })
    };
    // 字句 a..b を y・x の文に。(…)' は中を微分する
    struct Write<'a> {
        slice: &'a dyn Fn(usize) -> String,
        close: &'a dyn Fn(usize) -> Option<usize>,
        tok: &'a dyn Fn(usize) -> Option<&'a Tok>,
        /// 引数の文字 1 つの関数の名前か
        function: &'a dyn Fn(&str) -> bool,
        name: &'a str,
        x: &'a str,
    }
    impl Write<'_> {
        fn text(&self, a: usize, b: usize) -> Option<String> {
            let mut out: Vec<String> = Vec::new();
            let mut k = a;
            while k < b {
                match (self.tok)(k)? {
                    Tok::LParen => {
                        let end = (self.close)(k)?;
                        let primes = (end + 1..b).take_while(|j| (self.tok)(*j) == Some(&Tok::Prime)).count();
                        if primes > 0 {
                            out.push(self.derivative(k + 1, end, primes)?);
                        } else {
                            out.push(format!("({})", self.text(k + 1, end)?));
                        }
                        k = end + primes + 1;
                        continue;
                    }
                    Tok::Var(v) if v == self.name => {
                        let primes = (k + 1..b).take_while(|j| (self.tok)(*j) == Some(&Tok::Prime)).count();
                        out.push(format!("y{}", "'".repeat(primes)));
                        k += primes + 1;
                        // u(x) と、独立変数を書いた形
                        if (self.tok)(k) == Some(&Tok::LParen) && (self.tok)(k + 1) == Some(&Tok::Var(self.x.into())) && (self.tok)(k + 2) == Some(&Tok::RParen) {
                            k += 3;
                        }
                        continue;
                    }
                    Tok::Var(v) if v == self.x => out.push("x".into()),
                    Tok::Var(v) if (self.function)(v) && (self.tok)(k + 1) != Some(&Tok::LParen) => out.push(format!("{}(x)", (self.slice)(k))),
                    _ => out.push((self.slice)(k)),
                }
                k += 1;
            }
            Some(out.join(" "))
        }

        /// `(p u')'`: 項ごとに、u の導関数 1 つと残りの積の微分
        fn derivative(&self, a: usize, b: usize, times: usize) -> Option<String> {
            if times != 1 {
                return None;
            }
            let mut depth = 0;
            let mut cuts = Vec::new();
            for k in a..b {
                let t = (self.tok)(k)?;
                if depth == 0 && matches!(t, Tok::Plus | Tok::Minus) {
                    cuts.push(k);
                }
                depth += i32::from(*t == Tok::LParen) - i32::from(*t == Tok::RParen);
            }
            let mut starts = cuts.clone();
            if starts.first() != Some(&a) {
                starts.insert(0, a);
            }
            let mut out = String::new();
            for (i, &from) in starts.iter().enumerate() {
                let to = starts.get(i + 1).copied().unwrap_or(b);
                let signed = cuts.contains(&from);
                let minus = signed && (self.tok)(from) == Some(&Tok::Minus);
                let from = from + usize::from(signed);
                let mut depth = 0;
                let mut at = None;
                for k in from..to {
                    let t = (self.tok)(k)?;
                    if matches!(t, Tok::Var(v) if v == self.name) {
                        // 2 つ以上・括弧の中・割る側・べきは、積の形でない
                        if at.is_some() || depth != 0 || k > from && matches!((self.tok)(k - 1), Some(Tok::Slash | Tok::Caret | Tok::Func(_))) {
                            return None;
                        }
                        at = Some(k);
                    }
                    depth += i32::from(*t == Tok::LParen) - i32::from(*t == Tok::RParen);
                }
                let at = at?;
                let end = (at + 1..to).find(|j| (self.tok)(*j) != Some(&Tok::Prime)).unwrap_or(to);
                if matches!((self.tok)(end), Some(Tok::Caret)) && end < to {
                    return None;
                }
                let k = end - at - 1;
                let star = |s: String| s.trim().trim_matches('*').trim().to_string();
                let (l, r) = (star(self.text(from, at)?), self.text(end, to)?);
                let r = r.trim().to_string();
                let coef = match (l.is_empty(), r.is_empty()) {
                    (true, true) => "1".to_string(),
                    (true, false) => format!("1 {r}"),
                    _ => format!("{l} {r}"),
                };
                let (now, next) = ("'".repeat(k), "'".repeat(k + 1));
                out.push_str(&format!("{}(({coef})*y{next}+(@diff(x) ({coef}))*y{now})", if minus { "-" } else { "+" }));
            }
            Some(format!("({})", out.trim_start_matches('+')))
        }
    }
    let function = |v: &str| book.sides(v).is_some_and(|(a, _)| a.len() == 1);
    let text = Write { slice: &slice, close: &close, tok: &tok, function: &function, name, x }.text(0, n)?;
    Some(Prepared { text: text.replace(" ,", ","), name: name.to_string() })
}

/// 連鎖が、文字 1 つの範囲 a ≤ x ≤ b・x ≥ a・b > x なら、その文字と、下の端・上の端の式（無い側は None）。導関数・ほかの座標のある行は None
pub(crate) fn range_of(c: &Chain) -> Option<(String, Option<Expr>, Option<Expr>)> {
    let name = |e: &Expr| if let Expr::Var(v) = e { (v == "t" || crate::equation::coord_index(v).is_some()).then(|| v.clone()) } else { None };
    let fixed = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        e.primes().is_empty() && !v.iter().any(|v| v == "t" || crate::equation::coord_index(v).is_some())
    };
    let less = |r: &Rel| match r {
        Rel::Lt | Rel::Le => Some(true),
        Rel::Gt | Rel::Ge => Some(false),
        Rel::Eq => None,
    };
    match (c.exprs.as_slice(), c.rels.as_slice()) {
        ([a, m, b], [r, s]) if fixed(a) && fixed(b) && less(r)? == less(s)? => {
            let (lo, hi) = if less(r)? { (a, b) } else { (b, a) };
            Some((name(m)?, Some(lo.clone()), Some(hi.clone())))
        }
        ([a, b], [r]) => {
            let (v, e, below) = match (name(a), name(b)) {
                (Some(v), None) if fixed(b) => (v, b, less(r)?),
                (None, Some(v)) if fixed(a) => (v, a, !less(r)?),
                _ => return None,
            };
            Some(if below { (v, None, Some(e.clone())) } else { (v, Some(e.clone()), None) })
        }
        _ => None,
    }
}

/// 1 本の解の歩数の上限
pub const MAX_STEPS: usize = 200_000;

/// 解き方
#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// 状態がこの箱（成分ごとの [最小, 最大]）を出たら止める。None なら止めない
    pub limit: f64,
    /// 歩の弦がこれより長ければ、エルミートの 3 次補間で間を埋める（出力の点の間隔の目安）
    pub chord: f64,
    /// 弧長（状態の先頭 `arc_dims` 成分の）の上限。無限大なら制限なし
    pub max_arc: f64,
    pub arc_dims: usize,
    /// 歩数の上限
    pub max_steps: usize,
}

/// 解の点と、歩数の上限で打ち切ったか
#[derive(Debug, Clone)]
pub struct Solution {
    /// 点ごとの (t, 状態)
    pub points: Vec<(f64, Vec<f64>)>,
    pub truncated: bool,
}

// ドルマン・プリンス法の係数（`flowmap.rs` と共有する）
pub(crate) const C: [f64; 7] = [0.0, 1.0 / 5.0, 3.0 / 10.0, 4.0 / 5.0, 8.0 / 9.0, 1.0, 1.0];
pub(crate) const A: [[f64; 6]; 7] = [
    [0.0; 6],
    [1.0 / 5.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [3.0 / 40.0, 9.0 / 40.0, 0.0, 0.0, 0.0, 0.0],
    [44.0 / 45.0, -56.0 / 15.0, 32.0 / 9.0, 0.0, 0.0, 0.0],
    [19372.0 / 6561.0, -25360.0 / 2187.0, 64448.0 / 6561.0, -212.0 / 729.0, 0.0, 0.0],
    [9017.0 / 3168.0, -355.0 / 33.0, 46732.0 / 5247.0, 49.0 / 176.0, -5103.0 / 18656.0, 0.0],
    [35.0 / 384.0, 0.0, 500.0 / 1113.0, 125.0 / 192.0, -2187.0 / 6784.0, 11.0 / 84.0],
];
/// 5 次の重み（A の最後の行と同じ）と、4 次との差
pub(crate) const B5: [f64; 7] = [35.0 / 384.0, 0.0, 500.0 / 1113.0, 125.0 / 192.0, -2187.0 / 6784.0, 11.0 / 84.0, 0.0];
pub(crate) const E: [f64; 7] = [
    71.0 / 57600.0,
    0.0,
    -71.0 / 16695.0,
    71.0 / 1920.0,
    -17253.0 / 339200.0,
    22.0 / 525.0,
    -1.0 / 40.0,
];

/// 受け入れた 1 歩（[`solve_with`] が歩ごとに渡す）。両端の時刻・状態・右辺の値と、歩の 7 段の右辺の値。
/// 歩の中は、ドルマン・プリンス法の密な出力（4 次）[`Step::at`] か、エルミートの 3 次補間 [`Step::hermite`] で表す
pub struct Step<'a> {
    pub t0: f64,
    /// 刻み（`t1 - t0` を計算し直すと丸めで変わるので、解法が使った値そのもの）
    pub h: f64,
    pub y0: &'a [f64],
    pub f0: &'a [f64],
    pub t1: f64,
    pub y1: &'a [f64],
    pub f1: &'a [f64],
    /// 歩の 7 段の右辺の値（`k[0]` は `f0`、`k[6]` は `f1`）
    pub k: &'a [Vec<f64>],
}

/// 密な出力の係数（Hairer・Nørsett・Wanner の dopri5 の `contd5`）
const D: [f64; 7] = [
    -12715105075.0 / 11282082432.0,
    0.0,
    87487479700.0 / 32700410799.0,
    -10690763975.0 / 1880347072.0,
    701980252875.0 / 199316789632.0,
    -1453857185.0 / 822651844.0,
    69997945.0 / 29380423.0,
];

impl Step<'_> {
    /// 歩の中の時刻 `t0 + θh`（$0 \le \theta \le 1$）の状態を、ドルマン・プリンス法の密な出力（4 次。歩の誤差と同じくらいの精度）で `out` に書く。
    /// θ = 0・1 では歩の両端の状態そのもの
    pub fn at(&self, s: f64, out: &mut [f64]) {
        let h = self.h;
        let s1 = 1.0 - s;
        for (i, o) in out.iter_mut().enumerate() {
            let diff = self.y1[i] - self.y0[i];
            let bspl = h * self.f0[i] - diff;
            let c5 = h * (0..7).map(|j| D[j] * self.k[j][i]).sum::<f64>();
            *o = self.y0[i] + s * (diff + s1 * (bspl + s * (diff - h * self.f1[i] - bspl + s1 * c5)));
        }
    }

    /// 歩の中の状態を、エルミートの 3 次補間で `out` に書く（[`solve`] の弦の補間）
    pub fn hermite(&self, s: f64, out: &mut [f64]) {
        let (h00, h10, h01, h11) = (2.0 * s.powi(3) - 3.0 * s * s + 1.0, s.powi(3) - 2.0 * s * s + s, -2.0 * s.powi(3) + 3.0 * s * s, s.powi(3) - s * s);
        let h = self.h;
        for (i, o) in out.iter_mut().enumerate() {
            *o = h00 * self.y0[i] + h10 * h * self.f0[i] + h01 * self.y1[i] + h11 * h * self.f1[i];
        }
    }
}

/// 刻みの下限: 区間の長さの 10⁻¹⁴ と、時刻 t の ulp の 4 倍の大きいほう（#316。t が大きいと 10⁻¹⁴·区間 は ulp より小さく、
/// 時刻が進まないまま歩を重ねる）。やり直しで刻みがこれより小さくなったら止める（`flowmap.rs` も同じ）
pub(crate) fn min_step(span: f64, t: f64) -> f64 {
    (1e-14 * span.max(1.0)).max(4.0 * f64::EPSILON * t.abs())
}

/// 絶対の床（[`TOL`] の 10⁻⁹）に掛ける倍率: 初めの状態の成分の絶対値の最大 m が 0 < m < 1 なら m（10⁻¹⁵ まで）、ほかは 1。
/// 床は大きさ 1 ほどの状態を前提にしているので、小さい状態（y″ = 100y、y(0) = 0、y′(0) = 1.87 × 10⁻¹² など。#312）では
/// 状態に合わせて縮め、y → cy（c < 1）と大きさを変えても同じ相対の精度で解く。状態がすべて 0 なら 1（今までどおり）
pub(crate) fn floor_scale(y0: &[f64]) -> f64 {
    let m = y0.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    if m > 0.0 && m < 1.0 {
        m.max(1e-15)
    } else {
        1.0
    }
}

/// `y0` から、時刻 `t0` から `t1` へ（t1 < t0 なら過去へ）解く。`f(t, y, dy)` は dy に右辺を書く
pub fn solve(f: &mut dyn FnMut(f64, &[f64], &mut [f64]), t0: f64, y0: &[f64], t1: f64, opt: Options) -> Solution {
    solve_tol(f, t0, y0, t1, opt, TOL)
}

/// [`solve`] と同じで、1 歩の誤差の許し（絶対, 相対）を変えられる（対数の軸では、小さい値の桁も見えるので床を下げる）
pub fn solve_tol(f: &mut dyn FnMut(f64, &[f64], &mut [f64]), t0: f64, y0: &[f64], t1: f64, opt: Options, tol: (f64, f64)) -> Solution {
    let n = y0.len();
    let mut points = vec![(t0, y0.to_vec())];
    let truncated = solve_with_tol(f, t0, y0, t1, opt, tol, &mut |s: &Step| {
        // 弦が長いか、歩の中で弦から離れて曲がっていれば、密な出力で間を埋める（y′ = cos x の山は、両端の高さが同じでも曲がっている）
        let chord = (0..opt.arc_dims.min(n)).map(|i| (s.y1[i] - s.y0[i]).powi(2)).sum::<f64>().sqrt();
        let bend = if opt.chord > 0.0 { bend(s, opt.arc_dims.min(n)) } else { 0.0 };
        if opt.chord > 0.0 && (chord > opt.chord || bend > BEND * opt.chord) {
            let m = ((chord / opt.chord).ceil() as usize).min(64).max(((bend / (BEND * opt.chord)).sqrt().ceil() as usize).min(200));
            for j in 1..m {
                let theta = j as f64 / m as f64;
                let mut p = vec![0.0; n];
                s.at(theta, &mut p);
                points.push((s.t0 + theta * s.h, p));
            }
        }
        points.push((s.t1, s.y1.to_vec()));
        true
    });
    Solution { points, truncated }
}

/// 弦からの離れの許し（[`Options::chord`] に対する割合。弦の目安が画面の 1/400 なら、画面の 1/8000）
const BEND: f64 = 0.05;

/// 歩の中の点が、両端を結ぶ線（時刻にも比例して進む点）から離れる大きさ
fn bend(s: &Step, dims: usize) -> f64 {
    let mut p = vec![0.0; s.y0.len()];
    [0.25, 0.5, 0.75]
        .iter()
        .map(|&a| {
            s.at(a, &mut p);
            (0..dims).map(|i| (p[i] - s.y0[i] - a * (s.y1[i] - s.y0[i])).powi(2)).sum::<f64>().sqrt()
        })
        .filter(|v| v.is_finite())
        .fold(0.0, f64::max)
}

/// [`solve`] と同じ解き方で、受け入れた歩ごとに `on_step` を呼ぶ（false を返したら、そこで止める）。
/// 歩数の上限で打ち切ったら true を返す
pub fn solve_with(f: &mut dyn FnMut(f64, &[f64], &mut [f64]), t0: f64, y0: &[f64], t1: f64, opt: Options, on_step: &mut dyn FnMut(&Step) -> bool) -> bool {
    solve_with_tol(f, t0, y0, t1, opt, TOL, on_step)
}

/// 解の点の並びを、途中の点 `start`（時刻と、そこまで解いた状態）から始める。`start` が無い（そこまで届かなかった）なら、そのまま
pub fn cut_before(points: &mut Vec<(f64, Vec<f64>)>, start: Option<(f64, Vec<f64>)>) {
    let (Some(start), Some(end)) = (start, points.last().map(|p| p.0)) else { return };
    let dir = end - points[0].0;
    let from = points.iter().position(|p| (p.0 - start.0) * dir > 0.0).unwrap_or(points.len());
    points.splice(..from, [start]);
}

/// ふだんの許し（絶対, 相対）: 成分 i の 1 歩の誤差の見積もり ≤ 10⁻⁹·[`floor_scale`] + 10⁻⁶|y_i|
pub const TOL: (f64, f64) = (1e-9, 1e-6);

/// 解曲線を描くときの許し。ふだんの許しでは、カオスの方程式（強制ダフィング・ローレンツ）の線が、画面で見えるほど早く本当の解から離れる
pub const DRAWN: (f64, f64) = (1e-11, 1e-9);

/// [`solve_with`] と同じで、1 歩の誤差の許し（絶対, 相対）を変えられる（境界値問題の線形の撃ちで、解法の誤差を見積もるのに使う）
pub fn solve_with_tol(
    f: &mut dyn FnMut(f64, &[f64], &mut [f64]),
    t0: f64,
    y0: &[f64],
    t1: f64,
    opt: Options,
    (atol, rtol): (f64, f64),
    on_step: &mut dyn FnMut(&Step) -> bool,
) -> bool {
    let n = y0.len();
    if t1 == t0 || n == 0 {
        return false;
    }
    let atol = atol * floor_scale(y0);
    let dir = (t1 - t0).signum();
    let span = (t1 - t0).abs();
    let mut t = t0;
    let mut y = y0.to_vec();
    let mut k: Vec<Vec<f64>> = vec![vec![0.0; n]; 7];
    f(t, &y, &mut k[0]);
    let mut h = (span / 100.0).min(0.01 * span.max(1.0)) * dir;
    let mut tmp = vec![0.0; n];
    let mut y5 = vec![0.0; n];
    let mut arc = 0.0;
    let mut steps = 0;
    let finite = |v: &[f64]| v.iter().all(|x| x.is_finite());
    if !finite(&k[0]) {
        return false;
    }
    while (t1 - t) * dir > 0.0 {
        if steps >= opt.max_steps {
            return true;
        }
        steps += 1;
        if (t + h - t1) * dir > 0.0 {
            h = t1 - t;
        }
        for s in 1..7 {
            for i in 0..n {
                tmp[i] = y[i] + h * (0..s).map(|j| A[s][j] * k[j][i]).sum::<f64>();
            }
            let (head, tail) = k.split_at_mut(s);
            let _ = head;
            f(t + C[s] * h, &tmp, &mut tail[0]);
        }
        // 5 次の解（k[6] は、その点での右辺。次の歩の k[0] に使う）
        for i in 0..n {
            y5[i] = y[i] + h * (0..7).map(|j| B5[j] * k[j][i]).sum::<f64>();
        }
        // 誤差の許しは成分ごと（#315。大きい成分に合わせると、小さい成分の誤差を見逃す）
        let err = (0..n)
            .map(|i| (h * (0..7).map(|j| E[j] * k[j][i]).sum::<f64>()).abs() / (atol + rtol * 0.0f64.max(y[i].abs()).max(y5[i].abs())))
            .fold(0.0, f64::max);
        if !err.is_finite() || !finite(&y5) {
            // 値が有限でない: 刻みを小さくしてやり直す。小さくしすぎたら、そこで止める
            h *= 0.25;
            if h.abs() < min_step(span, t) {
                break;
            }
            continue;
        }
        if err > 1.0 {
            h *= (0.9 * err.powf(-0.2)).max(0.2);
            if h.abs() < min_step(span, t) {
                break;
            }
            continue;
        }
        // 受け入れる
        let chord = (0..opt.arc_dims.min(n)).map(|i| (y5[i] - y[i]).powi(2)).sum::<f64>().sqrt();
        let go_on = on_step(&Step { t0: t, h, y0: &y, f0: &k[0], t1: t + h, y1: &y5, f1: &k[6], k: &k });
        arc += chord;
        t += h;
        y.copy_from_slice(&y5);
        k.swap(0, 6);
        if !go_on || y.iter().any(|v| v.abs() > opt.limit) || arc > opt.max_arc {
            break;
        }
        h *= (0.9 * err.max(1e-10).powf(-0.2)).min(5.0);
        // 刻みが時刻の丸めより小さい（t + h = t）: 進めないので止める（#316。`flowmap.rs` も同じ）
        if (t1 - t) * dir > 0.0 && t + h == t {
            break;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opt() -> Options {
        Options { limit: 1e9, chord: 0.0, max_arc: f64::INFINITY, arc_dims: 2, max_steps: MAX_STEPS }
    }

    #[test]
    fn exponential() {
        let s = solve(&mut |_, y, dy| dy[0] = y[0], 0.0, &[1.0], 5.0, opt());
        let (t, y) = s.points.last().unwrap();
        assert_eq!(*t, 5.0);
        assert!((y[0] / 5f64.exp() - 1.0).abs() < 1e-5, "{}", y[0]);
        // 過去へ
        let s = solve(&mut |_, y, dy| dy[0] = y[0], 0.0, &[1.0], -3.0, opt());
        assert!((s.points.last().unwrap().1[0] / (-3f64).exp() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn circle_stays_on_circle_and_is_deterministic() {
        let run = || solve(&mut |_, y, dy| {
            dy[0] = -y[1];
            dy[1] = y[0];
        }, 0.0, &[1.0, 0.0], 20.0 * std::f64::consts::PI, Options { chord: 0.05, ..opt() });
        let a = run();
        assert!(a.points.iter().all(|(_, p)| (p[0] * p[0] + p[1] * p[1] - 1.0).abs() < 1e-4));
        let b = run();
        assert_eq!(a.points.len(), b.points.len());
        assert!(a.points.iter().zip(&b.points).all(|(x, y)| x.0.to_bits() == y.0.to_bits() && x.1.iter().zip(&y.1).all(|(u, v)| u.to_bits() == v.to_bits())));
    }

    #[test]
    fn blow_up_stops_at_the_box() {
        // y' = y²、y(0) = 1 は t = 1 で発散する
        let s = solve(&mut |_, y, dy| dy[0] = y[0] * y[0], 0.0, &[1.0], 5.0, Options { limit: 100.0, ..opt() });
        let (t, y) = s.points.last().unwrap();
        assert!(*t < 1.0 && y[0] > 100.0 && !s.truncated);
    }
}
