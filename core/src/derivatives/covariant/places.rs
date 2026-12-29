//! 計量の、成分の決まらない所と退化する所。**座標の取り方のせい**か、曲率も発散する所かを、分けて言う。
//!
//! - 退化: $\det g=0$ の所（逆 $g^{ij}$ が無い）。発散: 成分の分母が 0 の所
//! - 曲率は、2 次元なら $K$、3 次元以上なら $R_{abcd}R^{abcd}$ の、その座標の値での極限で見る。曲率が有限なら座標の取り方のせいのことがある
//!   （円錐の先のように、有限でも滑らかでない点はあるので、言い切らない）
//! - 計算できない所は、何も言わずに飛ばす（「無い」とは言わない）

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use super::{Calc, Chart, Eval, R};
use crate::derivatives::show;
use crate::eval::Params;
use crate::exact::solve::{collect_syms, contains, solve_zero};
use crate::exact::term::{add, mul, Term};
use crate::exact::{num, Budget};
use crate::expand::screen_name;
use crate::forms::{Book, Metric};
use crate::textbook::Sheet;

/// 1 つの所: 座標・値・文
struct Place {
    coord: String,
    at: Term,
    text: String,
}

thread_local! {
    /// 計量の文ごとの答え（スライダーを動かすたびに計算し直さない）
    static KEPT: RefCell<HashMap<String, Vec<String>>> = RefCell::default();
}

/// 式の中の、負の累乗の底（分母）と、正の因子の底
fn bases(t: &Term, below: &mut Vec<Term>) {
    match t {
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().for_each(|x| bases(x, below)),
        Term::Pow(b, e) => {
            if e.as_rat().is_some_and(|q| *q < num::Rat::from(num::Int::ZERO)) && !below.contains(b) {
                below.push((**b).clone());
            }
            bases(b, below);
        }
        _ => {}
    }
}

/// 積の因子の底（指数が正のもの）
fn factors(t: &Term) -> Vec<Term> {
    match t {
        Term::Mul(v) => v.iter().flat_map(factors).collect(),
        Term::Pow(b, e) if e.as_rat().is_some_and(|q| *q > num::Rat::from(num::Int::ZERO)) => factors(b),
        Term::Pow(..) | Term::Num(_) | Term::Atom(_) => Vec::new(),
        t => vec![t.clone()],
    }
}

/// 計量の行の下に書く文
pub(crate) fn told(metric: &Metric, lines: &[&str], params: &Params) -> Vec<String> {
    let mut names: Vec<&String> = params.keys().collect();
    names.sort();
    let key = format!("{:?}|{:?}|{names:?}", metric.rows, metric.names);
    if let Some(v) = KEPT.with(|k| k.borrow().get(&key).cloned()) {
        return v;
    }
    let none: Vec<String> = Vec::new();
    let owned: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    let sheet = Sheet::new(params, &owned, &none);
    let chart = Chart { names: metric.names.iter().map(|c| c.name()).collect(), metric: metric.rows.clone(), inverse: metric.inverse().to_vec(), label: String::new(), root: None, gamma: Default::default(), riemann: Default::default() };
    let e = Eval { sheet: &sheet, calc: Calc::new(params, Default::default()), book: Book::new(lines.to_vec(), params), chart, index: Default::default(), used: Default::default(), kept: Default::default(), curve: None, change: None };
    let out = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || e.places()).0.unwrap_or_default();
    KEPT.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() > 200 {
            k.clear();
        }
        k.insert(key, out.clone());
    });
    out
}

impl Eval<'_> {
    /// 退化する所・成分の発散する所と、そこでの曲率
    fn places(&self) -> R<Vec<String>> {
        let det = self.determinant();
        let mut below = Vec::new();
        self.chart.metric.iter().flatten().for_each(|t| bases(t, &mut below));
        let mut above = factors(&det);
        // 1 − 2M/r のような因子の中の分母は、下で見る
        above.retain(|t| !below.contains(t));
        let mut groups: Vec<(String, String, Vec<Place>)> = Vec::new();
        for (what, list) in [("成分が発散する所", below), ("退化する所（det g = 0）", above)] {
            for base in list {
                let mut syms = Vec::new();
                collect_syms(&base, &mut syms);
                let moving: Vec<&String> = self.chart.names.iter().filter(|n| syms.contains(n)).collect();
                let Some(coord) = moving.first() else { continue };
                let found = self.zeros(&base, coord, moving.len() == 1);
                for p in found {
                    if groups.iter().any(|g| g.2.iter().any(|q| q.text == p.text)) {
                        continue;
                    }
                    match groups.iter_mut().find(|g| g.0 == what) {
                        Some(g) => g.2.push(p),
                        None => groups.push((what.to_string(), String::new(), vec![p])),
                    }
                }
            }
        }
        if groups.is_empty() {
            return Ok(Vec::new());
        }
        let (curvature, name) = self.measure_of_curvature()?;
        let mut out = Vec::new();
        for (what, _, places) in groups {
            for p in places {
                let end = if contains(&curvature, &p.coord) { self.calc.limit(&curvature, &p.coord, &p.at, 0).ok() } else { Some(curvature.clone()) };
                let end = end.filter(|t| !t.has_division_by_zero());
                let said = match end {
                    Some(t) => format!("{} は {name} {}で有限なので、座標の取り方のせいのことがあります（円錐の先のように、有限でも滑らかでない点もあります）", p.text, show::words(&self.tex(&t)).map(|w| format!("→ {w} ")).unwrap_or_default()),
                    None if self.blows_up(&curvature, &p) => format!("{} は {name} も発散するので、座標を替えても除けません", p.text),
                    None => format!("{} での {name} の極限は計算できませんでした", p.text),
                };
                out.push(format!("{what}: {said}"));
            }
        }
        Ok(out)
    }

    /// 曲率の大きさの目安と、その名前
    fn measure_of_curvature(&self) -> R<(Term, &'static str)> {
        let n = self.chart.n();
        if n == 2 {
            return Ok((self.named_curvature(super::curvature::Curved::Gauss)?.c[0].clone(), "ガウス曲率 K"));
        }
        let r = self.curvature()?;
        let mut low = r.clone();
        low = self.lowered(&low, 0)?;
        let mut high = r;
        for k in 1..4 {
            high = self.moved(&high, k)?;
        }
        let parts = low.c.iter().zip(&high.c).filter(|(a, b)| !a.is_zero() && !b.is_zero()).map(|(a, b)| mul(vec![a.clone(), b.clone()])).collect();
        Ok((self.calc.simple(&add(parts)), "曲率の 2 乗の和 R_{abcd}R^{abcd}"))
    }

    /// 因子 `base` が 0 になる、座標 `x` の値。1 つの座標の式でなければ、式のまま
    fn zeros(&self, base: &Term, x: &str, alone: bool) -> Vec<Place> {
        let words = |t: &Term| show::words(&self.tex(t));
        let place = |at: Term| words(&at).map(|w| Place { coord: x.into(), at, text: format!("{} = {w}", screen_name(x)) });
        if !alone {
            return Vec::new();
        }
        let budget = Budget::new(200_000);
        // 1 − 2M/r は r を掛けて
        let mut below = Vec::new();
        bases(base, &mut below);
        let whole = below.iter().filter(|b| contains(b, x)).fold(base.clone(), |t, b| crate::exact::commands::expand(&mul(vec![t, b.clone()])));
        let Ok(s) = solve_zero(&self.calc.simple(&whole), x, &budget, 0) else { return Vec::new() };
        if s.all || !s.spans.is_empty() {
            return Vec::new();
        }
        // sin θ = 0 のような周期の並びは、0 に近い 1 つと、式で
        let mut out: Vec<Place> = s.points.into_iter().filter(|t| crate::derivatives::real(t) || !t.is_number()).filter(|t| !crate::exact::term::has_i(t)).filter_map(place).collect();
        if let Some((b, _, _)) = s.families.first() {
            if let Some(w) = words(base) {
                out.push(Place { coord: x.into(), at: b.clone(), text: format!("{w} = 0") });
            }
        }
        out
    }

    /// 座標の値の近くで、大きさが限りなく増えるか（スライダーの今の値で、近い 4 点）
    fn blows_up(&self, t: &Term, p: &Place) -> bool {
        let value = |k: i32| -> Option<f64> {
            let at = add(vec![p.at.clone(), Term::rat(1, 10u64.pow(k as u32))]);
            let mut t = self.calc.put(t, &p.coord, &at).ok()?;
            for (j, n) in self.chart.names.iter().enumerate().filter(|(_, n)| **n != p.coord) {
                t = self.calc.put(&t, n, &Term::rat(7 + 2 * j as i64, 10)).ok()?;
            }
            let t = crate::exact::vanish::at_sliders(&t, self.sheet.params)?;
            crate::exact::ball::eval(&t, 120).ok().map(|v| v.to_f64().0.abs())
        };
        let v: Option<Vec<f64>> = (1..=4).map(value).collect();
        v.is_some_and(|v| v.windows(2).all(|w| w[1] > 3.0 * w[0]) && v[3] > 100.0)
    }

    /// 曲率・接続の行に添える文: その式が意味を持たない座標の値
    pub(super) fn excluded(&self) -> Vec<String> {
        let mut below = Vec::new();
        self.chart.metric.iter().chain(&self.chart.inverse).flatten().for_each(|t| bases(t, &mut below));
        let mut out: BTreeMap<String, ()> = BTreeMap::new();
        for b in below {
            let mut syms = Vec::new();
            collect_syms(&b, &mut syms);
            let moving: Vec<&String> = self.chart.names.iter().filter(|n| syms.contains(n)).collect();
            if let [x] = moving[..] {
                self.zeros(&b, x, true).into_iter().for_each(|p| {
                    out.insert(p.text, ());
                });
            }
        }
        out.into_keys().collect()
    }
}
