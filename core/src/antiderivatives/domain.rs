//! 中身 $f$ の定義域 $D$ が、いくつの区間に分かれるか。積分定数は、区間ごとに 1 つずつ決まる。
//!
//! 区切り（分母が 0・対数の中が 0 など）を求める道は、方程式の解の範囲と同じ [`crate::exact::spans`]。$\tan x$ のように無限個に分かれるものは、
//! 区切りの点の族 $b+pn$ を持つ。どちらでもなければ「分からない」（None）で、1 つの区間だとは言わない

use crate::eval::Params;
use crate::exact::solve::{solve_zero, verify};
use crate::exact::spans::{find, needs_of_expr, Need, Span};
use crate::exact::term::Term;
use crate::exact::vanish::{at_sliders, expr_with};
use crate::exact::{ball, Budget, Stop, DEFAULT_WORK};
use crate::parser::Expr;

/// 定義域
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Domain {
    /// 有限個の区間（左から）
    Spans(Vec<Span>),
    /// 点の族 $b+pn$（$n$ は整数）で区切られた、無限個の区間
    Periodic(Vec<(Term, Term)>),
}

pub(super) fn near(t: &Term) -> Option<f64> {
    let (re, im) = ball::value(t, 64).ok()?.to_f64();
    (im.abs() < 1e-12 && re.is_finite()).then_some(re)
}

/// 区間の両端（限りがなければ ±∞）
pub(super) fn ends(s: &Span) -> Option<(f64, f64)> {
    let end = |e: &Option<(Term, bool)>, none: f64| e.as_ref().map_or(Some(none), |e| near(&e.0));
    Some((end(&s.lo, f64::NEG_INFINITY)?, end(&s.hi, f64::INFINITY)?))
}

/// 式 `e`（文字 `x`）の、実数の値を持つ範囲。区切りを全部は求められなければ None
pub(super) fn of(e: &Expr, x: &str, params: &Params) -> Option<Domain> {
    let free = [x.to_string()];
    let mut term = |e: &Expr| -> Result<Term, Stop> {
        let (t, _) = expr_with(e, params, &free).map_err(Stop::NotFound)?;
        at_sliders(&t, params).ok_or_else(|| Stop::NotFound(String::new()))
    };
    let mut needs: Vec<Need> = Vec::new();
    needs_of_expr(e, x, &mut term, &mut needs).ok()?;
    for n in &mut needs {
        if let Need::Positive(Term::Fn(crate::functions::Func::Abs, v)) = n {
            *n = Need::NonZero(v[0].clone());
        }
    }
    // 折れ目は、定義域を狭めない
    needs.retain(|n| !matches!(n, Need::Fold(_)));
    let budget = Budget::new(DEFAULT_WORK);
    let mut families: Vec<(Term, Term)> = Vec::new();
    let mut points = false;
    for n in &needs {
        let t = n.term();
        let s = verify(t, x, solve_zero(t, x, &budget, 1).ok()?).ok()?;
        if s.families.iter().any(|f| !f.2.is_all()) {
            return None;
        }
        // 周期で並ぶ点が、√sin x のように「正の所だけ」の端なら、区間は 1 つおき
        if !s.families.is_empty() && !matches!(n, Need::NonZero(_)) {
            return None;
        }
        points |= !s.points.is_empty() && s.families.is_empty();
        for (b, p, _) in s.families {
            if !families.iter().any(|f| f.0 == b && f.1 == p) {
                families.push((b, p));
            }
        }
    }
    if !families.is_empty() {
        return (!points && families.iter().all(|(b, p)| near(b).is_some() && near(p).is_some_and(|p| p > 0.0))).then_some(Domain::Periodic(families));
    }
    let (spans, _) = find(&Term::zero(), x, &needs, &budget).ok()?;
    (!spans.is_empty() && spans.iter().all(|s| ends(s).is_some())).then_some(Domain::Spans(spans))
}

impl Domain {
    /// `other` の区間のどれかに、この定義域の区間が 1 つずつ入るか（原始関数の式が、$D$ の区間の途中で切れないか）
    pub(super) fn within(&self, other: &Domain) -> bool {
        match (self, other) {
            (Domain::Spans(a), Domain::Spans(b)) => {
                let b: Vec<(f64, f64)> = b.iter().filter_map(ends).collect();
                a.iter().filter_map(ends).all(|(lo, hi)| b.iter().any(|(l, h)| *l <= lo + 1e-9 && hi - 1e-9 <= *h))
            }
            (Domain::Periodic(_), Domain::Spans(b)) => matches!(b.as_slice(), [s] if s.lo.is_none() && s.hi.is_none()),
            (Domain::Periodic(a), Domain::Periodic(b)) => b.iter().all(|(c, q)| {
                let (Some(c), Some(q)) = (near(c), near(q)) else { return false };
                // b の区切りが、どれも a の区切り
                (0..12).all(|n| {
                    let at = c + q * n as f64;
                    a.iter().any(|(b, p)| near(b).zip(near(p)).is_some_and(|(b, p)| (((at - b) / p) - ((at - b) / p).round()).abs() < 1e-9))
                })
            }),
            (Domain::Spans(_), Domain::Periodic(_)) => false,
        }
    }

    /// 表示する範囲 `lo`〜`hi` にかかる区間
    pub(super) fn shown(&self, lo: f64, hi: f64) -> Vec<(f64, f64)> {
        match self {
            Domain::Spans(v) => v.iter().filter_map(ends).map(|(a, b)| (a.max(lo), b.min(hi))).filter(|(a, b)| a < b).collect(),
            Domain::Periodic(v) => {
                let mut cuts = vec![lo, hi];
                for (b, p) in v.iter().filter_map(|(b, p)| near(b).zip(near(p))) {
                    let (from, to) = (((lo - b) / p).ceil(), ((hi - b) / p).floor());
                    // 画面に入りきらないほど細かければ、区切りを並べない（線も描けない）
                    if to - from > 4000.0 {
                        return Vec::new();
                    }
                    cuts.extend((0..=(to - from).max(-1.0) as i64).map(|k| b + p * (from + k as f64)).filter(|c| to >= from && *c > lo && *c < hi));
                }
                cuts.sort_by(f64::total_cmp);
                cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
                cuts.windows(2).map(|w| (w[0], w[1])).collect()
            }
        }
    }

    /// 区間ごとの文「x < 0」（無限個なら空）
    pub(super) fn words(&self, x: &str) -> Vec<String> {
        let Domain::Spans(v) = self else { return Vec::new() };
        v.iter().map(|s| span_words(s, x)).collect()
    }

    /// 「区間ごとに別の C でよい」の 1 行（区間が 1 つなら None）
    pub(super) fn note(&self, x: &str) -> Option<String> {
        match self {
            Domain::Spans(v) if v.len() < 2 => None,
            Domain::Spans(_) => Some(format!("{}で別の C でよい（定義域が分かれているので、定数は区間ごとに選べます）", self.words(x).join(" と ") + " ")),
            Domain::Periodic(v) => {
                let at: Vec<String> = v.iter().map(|(b, p)| family_words(b, p)).collect();
                Some(format!("{x} = {}（n は整数）で区切られた区間ごとに、別の C でよい", at.join("、")))
            }
        }
    }
}

fn family_words(b: &Term, p: &Term) -> String {
    let step = crate::views::forms::words(&crate::exact::latex::to_latex(&crate::exact::term::mul(vec![p.clone(), Term::Sym("n".into())]), &Default::default()));
    if b.is_zero() { step } else { format!("{} + {step}", crate::views::forms::term_words(b)) }
}

fn span_words(s: &Span, x: &str) -> String {
    let say = |t: &Term| crate::views::forms::value_words(t);
    let sign = |closed: bool| if closed { "≤" } else { "<" };
    match (&s.lo, &s.hi) {
        (None, None) => format!("すべての {x}"),
        (Some((a, c)), None) => format!("{x} {} {}", if *c { "≥" } else { ">" }, say(a)),
        (None, Some((b, c))) => format!("{x} {} {}", sign(*c), say(b)),
        (Some((a, c)), Some((b, d))) => format!("{} {} {x} {} {}", say(a), sign(*c), sign(*d), say(b)),
    }
}

/// 区間に入る条件の、計算エンジンの文
pub(super) fn condition(s: &Span, x: &str) -> Option<String> {
    let say = |t: &Term| crate::forms::engine_text(t);
    let sign = |closed: bool| if closed { "<=" } else { "<" };
    Some(match (&s.lo, &s.hi) {
        (None, None) => format!("{x}={x}"),
        (Some((a, c)), None) => format!("{x}{}{}", if *c { ">=" } else { ">" }, say(a)?),
        (None, Some((b, c))) => format!("{x}{}{}", sign(*c), say(b)?),
        (Some((a, c)), Some((b, d))) => format!("{}{}{x}{}{}", say(a)?, sign(*c), sign(*d), say(b)?),
    })
}
