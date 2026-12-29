//! 数直線の無限集合（区間・ℝ・ℤ・ℕ）からの写像 $f:X\to Y$ の、値の入る所・単射・全射（文書 42 の ST3）。示せるものだけ答える:
//!
//! - 値が入る・全射: 集合の包含 $f(X)\subseteq Y$・$Y\subseteq f(X)$ が、はっきり決まるときだけ（`claim::includes`。標本で調べた真は None になる）
//! - 単射（区間）: $f$ が解析的な式で $f'\ge0$（$\le0$）なら、狭い意味で単調。偽は、値が正確に等しい 2 点か、$f'$ の符号が両方あること
//!   （連続なら、中間値の定理で同じ値を 2 回取る）
//! - 整数からの多項式: 係数から決める限りを使い、限りの中を全部調べる（[`Whole`]）
//!
//! 示せないものは [`Answer::Open`]。調べた範囲だけの答えから、真とは言わない

use super::{Answer, Declared, Finite, Judged, Rule};
use crate::exact::num::Rat;
use crate::exact::poly::Poly;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::scene::Scene;
use crate::views::set_of_sets::{self, Item, Set};
use crate::views::{Row, SetNum};

/// 束縛する文字
const LETTER: &str = "#map";
/// 整数からの多項式で、1 つずつ調べる数の限り
const MOST: f64 = 20_000.0;

/// 名前の先の集合
fn resolved(s: &SetE) -> SetE {
    let mut s = s.clone();
    for _ in 0..32 {
        let SetE::Named(n) = &s else { break };
        let Some(t) = crate::expand::set_def(n) else { break };
        s = t;
    }
    s
}

/// 整数の集合 ℤ・ℕ（1 から）・ℕ₀ なら、下の端（無ければ None）
fn whole_numbers(s: &SetE) -> Option<Option<i64>> {
    match resolved(s) {
        SetE::Numbers('ℤ') => Some(None),
        SetE::Numbers('ℕ') => Some(Some(1)),
        // ℕ₀ = ℤ∩[0,∞)
        SetE::Inter(a, b) => {
            let (z, i) = if whole_numbers(&a) == Some(None) { (a, b) } else { (b, a) };
            (whole_numbers(&z) == Some(None)).then_some(())?;
            let [((lo, _, open), (hi, _, _))] = crate::views::line_ends(&i, &crate::expand::sliders())?[..].to_vec().try_into().ok()?;
            (lo.is_finite() && hi == f64::INFINITY).then(|| Some(if open { lo.floor() as i64 + 1 } else { lo.ceil() as i64 }))
        }
        _ => None,
    }
}

/// f(x) を展開した式
fn body(name: &str) -> Result<Expr, String> {
    // 矢印の写像・制限は、書いた式 y=… から（写像の値には、定義域の条件が付くことがある）
    let written = super::lines().iter().find_map(|l| {
        let (h, r) = l.strip_prefix("@arrow")?.split_once('=')?;
        let inner = set_of_sets::braced(set_of_sets::bare(r))?.strip_prefix("(x,y)∣")?;
        let [_, rule] = set_of_sets::conjuncts(inner)[..] else { return None };
        let rule = set_of_sets::bare(rule).strip_prefix("y=")?.to_string();
        (set_of_sets::name_of(h)? == name).then_some(rule)
    });
    if let Some(e) = written.and_then(|t| crate::parser::parse_with(&t, &crate::expand::names()).ok()) {
        return crate::expand::expand(&e.substitute(&|n: &str| (n == "x").then(|| Expr::Var(LETTER.into()))), &crate::expand::sliders());
    }
    crate::expand::expand(&Expr::Apply { name: name.into(), primes: 0, args: vec![Expr::Var(LETTER.into())] }, &crate::expand::sliders())
}

/// 有理数の係数の多項式なら、その多項式
fn polynomial(e: &Expr) -> Option<Poly> {
    let sliders = crate::expand::sliders();
    let defs = crate::expand::current_defs();
    let t = crate::exact::convert::Converter::new(&defs, &sliders).term_with(vec![(LETTER.into(), crate::exact::term::Term::Sym(LETTER.into()))], e).ok()?;
    crate::exact::poly::to_poly(&t, LETTER)
}

/// 区間の上で解析的（端では連続）な式か。定義されるかは別に見る
fn analytic(e: &Expr) -> bool {
    use crate::functions::Func::*;
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => analytic(a),
        Expr::Bin(BinOp::Pow, a, b) => analytic(a) && (matches!(**b, Expr::Num(k) if k.fract() == 0.0) || matches!(**a, Expr::Num(v) if v > 0.0) && analytic(b) || matches!(**a, Expr::Const(_)) && analytic(b)),
        Expr::Bin(_, a, b) => analytic(a) && analytic(b),
        Expr::Call(Sin | Cos | Tan | Exp | Ln | Sqrt | Atan | Asin | Acos | Sinh | Cosh | Tanh | Asinh, args) => args.iter().all(analytic),
        _ => false,
    }
}

fn chain(l: Expr, rel: Rel, r: Expr) -> Formula {
    Formula::Chain(crate::parser::Chain { exprs: vec![l, r], rels: vec![rel], pos: vec![0, 0] })
}

/// {x ∈ X ∣ 条件}
fn chosen(from: &SetE, cond: Formula) -> SetE {
    let x = Expr::Var(LETTER.into());
    SetE::Builder { point: x.clone(), cond: Box::new(Formula::And(vec![Formula::In(x, from.clone()), cond])) }
}

/// 調べる点の候補（読みやすい順）: 小さい整数・半整数・π の倍数・区間の端と真ん中
fn candidates(from: &SetE) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::new();
    for k in 0..=12 {
        for k in [k, -k] {
            out.push(set_of_sets::whole_item(k));
        }
    }
    out.extend((0..=8).flat_map(|k| [f64::from(k) + 0.5, -f64::from(k) - 0.5]).map(set_of_sets::real_item));
    let pi = |n: f64, d: f64| {
        let e = Expr::Bin(BinOp::Div, Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(n)), Box::new(Expr::Const(crate::parser::Constant::Pi)))), Box::new(Expr::Num(d)));
        Item::Point(vec![SetNum::new(e, n * std::f64::consts::PI / d, None)])
    };
    out.extend([(1.0, 1.0), (2.0, 1.0), (1.0, 2.0), (3.0, 2.0), (1.0, 4.0), (3.0, 4.0)].into_iter().flat_map(|(n, d)| [pi(n, d), pi(-n, d)]));
    // 端と真ん中（0.3 と 0.7 のような、細い区間でも 2 点が取れるように）
    for ((a, _, _), (b, _, _)) in crate::views::line_ends(from, &crate::expand::sliders()).unwrap_or_default() {
        if a.is_finite() && b.is_finite() {
            out.extend((0..=8).map(|k| a + (b - a) * f64::from(k) / 8.0).map(set_of_sets::real_item));
        }
    }
    out
}

fn number(i: &Item) -> Option<&SetNum> {
    if let Item::Point(p) = i { p.first().filter(|_| p.len() == 1) } else { None }
}

/// 集合どうしの包含の文 `a⊆b` の真偽（はっきり決まるときだけ）。初めに式の形の包含、決まらなければ、行に書いたときと同じ道
fn inside(a: (&SetE, &str), b: (&SetE, &str)) -> Option<bool> {
    let sliders = crate::expand::sliders();
    crate::claim::includes(a.0, b.0, &sliders).or_else(|| {
        crate::expand::isolated(|| {
            crate::claim::subset_row(&format!("{}⊆{}", a.1, b.1), &sliders)?.ok()?;
            let kind = crate::expand::kind_label()?;
            if kind.starts_with("成り立つ（真）") { Some(true) } else { kind.starts_with("成り立たない（偽）").then_some(false) }
        })
    })
}

/// 値が正確に等しいか（分数どうしか、差が恒等的に 0）
fn equal(a: &Item, b: &Item) -> bool {
    let (Some(a), Some(b)) = (number(a), number(b)) else { return a.same(b) == Some(true) };
    match (&a.q, &b.q) {
        (Some(p), Some(q)) => p == q,
        _ => (a.v - b.v).abs() < 1e-9 && crate::belongs::order(&a.expr(), &b.expr(), &crate::expand::sliders()) == Some(0),
    }
}

/// 区間からの写像
fn real(d: &Declared, rule: &Rule, from: &Set, to: &Set, e: Option<&Expr>) -> Judged {
    let name = d.name.as_str();
    let sliders = crate::expand::sliders();
    let label = crate::expand::pretty_name(name);
    let undecided = || Answer::Open("式の形からは示せず、調べた範囲だけでは言い切れません".into());
    let (Some(x), Some(y)) = (from.region(), to.region()) else { return Judged { into: undecided(), injective: undecided(), surjective: undecided() } };
    let image = SetE::Image(name.into(), Box::new(x.clone()));
    let texts = (format!("{}[{}]", crate::views::written(name), d.from), d.to.clone());
    let into_y = inside((&image, &texts.0), (&y, &texts.1));
    let onto_y = inside((&y, &texts.1), (&image, &texts.0));
    // 点ごとの値
    let points: Vec<(Item, Result<Item, String>)> = candidates(&x).into_iter().filter(|c| from.has(c) == Some(true)).map(|c| (c.clone(), super::value(name, rule, &c))).collect();
    let whole = matches!(resolved(&y), SetE::Numbers('ℝ')) || matches!(crate::views::line_ends(&y, &sliders).as_deref(), Some([((a, _, _), (b, _, _))]) if a.is_infinite() && b.is_infinite());
    // 式がどこでも計算できるか
    let everywhere = e.is_some_and(|e| crate::claim::defined_everywhere(e)) || set_of_sets::defined_on(name, &x) == Some(true);
    let outside = points.iter().find_map(|(p, v)| match v {
        Ok(v) => (to.has(v) == Some(false)).then(|| format!("{label}({}) = {} は {} に入りません", p.text(), v.text(), to.text())),
        Err(_) => (set_of_sets::defined_on(name, &SetE::Finite(vec![number(p)?.expr()])) == Some(false)).then(|| format!("{label}({}) の値がありません", p.text())),
    });
    let into = match outside {
        Some(t) => Answer::No(t),
        None if everywhere && (whole || into_y == Some(true)) => Answer::Yes(String::new()),
        None => match into_y {
            Some(false) => Answer::No(match set_of_sets::missing(&image, &y) {
                Some(n) => format!("値 {} は {} に入りません", Item::Point(vec![n]).text(), to.text()),
                None => format!("{label} の値の全部は {} に入りません", to.text()),
            }),
            _ => undecided(),
        },
    };
    let good: Vec<(&Item, &Item)> = points.iter().filter_map(|(p, v)| Some((p, v.as_ref().ok()?))).collect();
    let same = good.iter().enumerate().find_map(|(j, b)| good[..j].iter().find(|a| a.0.same(b.0) == Some(false) && equal(a.1, b.1)).map(|a| (a.0, b.0, a.1)));
    let injective = match same {
        Some((a, b, v)) => Answer::No(format!("{label}({}) = {label}({}) = {}", a.text(), b.text(), v.text())),
        None => e.and_then(|e| monotone(e, &x, everywhere)).unwrap_or_else(undecided),
    };
    let surjective = match onto_y {
        Some(true) => Answer::Yes(String::new()),
        Some(false) => {
            let near = candidates(&y).into_iter().filter(|c| to.has(c) == Some(true));
            let gone = set_of_sets::missing(&y, &image).map(|n| Item::Point(vec![n])).or_else(|| near.into_iter().find(|c| number(c).is_some_and(|n| crate::claim::includes(&SetE::Finite(vec![n.expr()]), &image, &sliders) == Some(false))));
            Answer::No(gone.map_or("値の届かない所がある".into(), |n| format!("{} に届く元がありません", n.text())))
        }
        // 奇数次の多項式は、両側の無限大へ行くので、連続性から全部の値を取る
        None => match e.and_then(polynomial) {
            Some(p) if whole && matches!(resolved(&x), SetE::Numbers('ℝ')) && p.deg() % 2 == 1 => Answer::Yes("奇数次の多項式。中間値の定理".into()),
            _ => undecided(),
        },
    };
    Judged { into, injective, surjective }
}

/// 導関数の符号から、狭い意味で単調か
fn monotone(e: &Expr, x: &SetE, everywhere: bool) -> Option<Answer> {
    let sliders = crate::expand::sliders();
    if !analytic(e) || !everywhere {
        return None;
    }
    // 区間 1 つのときだけ（離れた 2 つでは、それぞれで単調でも同じ値を取れる）
    let spans = crate::views::line_ends(x, &sliders)?;
    let [((lo, _, _), (hi, _, _))] = spans.as_slice() else { return None };
    let d = crate::diff::diff_n_marked(e, LETTER, 1).ok()?;
    let zero = || Expr::Num(0.0);
    let holds = |rel: Rel| crate::claim::includes(x, &chosen(x, chain(d.clone(), rel, zero())), &sliders);
    let value = |v: f64| {
        let p = crate::eval::Program::compile_with(&d, &[LETTER], &sliders).ok()?;
        let mut out = [f64::NAN];
        p.eval_batch_real(&[&[v]], &mut out);
        Some(out[0])
    };
    // f′ が恒等的に 0 でないこと（定数は単射でない）は、上で同じ値の 2 点が見つかるので、ここには来ない
    let inside: Vec<f64> = (1..40).map(|k| f64::from(k) / 40.0).map(|t| match (lo.is_finite(), hi.is_finite()) {
        (true, true) => lo + (hi - lo) * t,
        (true, false) => lo + t / (1.0 - t),
        (false, true) => hi - t / (1.0 - t),
        _ => (t - 0.5) / (t * (1.0 - t)),
    }).collect();
    let signs: Vec<(f64, f64)> = inside.iter().filter_map(|v| Some((*v, value(*v)?))).filter(|s| s.1.is_finite()).collect();
    let big = signs.iter().fold(0.0f64, |m, s| m.max(s.1.abs()));
    let up = signs.iter().find(|s| s.1 > 1e-6 * big.max(1e-300));
    let down = signs.iter().find(|s| s.1 < -1e-6 * big.max(1e-300));
    if let (Some(a), Some(b)) = (up, down) {
        let t = |v: f64| crate::sig3(v).replace('-', "−");
        return Some(Answer::No(format!("x = {} では増え、x = {} では減る。連続なので、同じ値を 2 回取る", t(a.0), t(b.0))));
    }
    if up.is_some() && holds(Rel::Ge) == Some(true) {
        return Some(Answer::Yes("狭い意味で増える".into()));
    }
    if down.is_some() && holds(Rel::Le) == Some(true) {
        return Some(Answer::Yes("狭い意味で減る".into()));
    }
    None
}

/// 分数の近い値
fn near(r: &Rat) -> f64 {
    r.to_f64().value()
}

/// 整数（下の端 `low` から）からの多項式
struct Whole {
    p: Poly,
    low: Option<i64>,
}

impl Whole {
    fn at(&self, n: i64) -> Rat {
        self.p.eval(&Rat::from(crate::exact::num::Int::from(n)))
    }

    /// この外では、p − c（|c| ≤ `level`）も p′ も根を持たない限り（コーシーの限り）
    fn bound(&self, level: f64) -> Option<i64> {
        let cauchy = |p: &Poly, extra: f64| {
            let lead = near(&p.lc()).abs();
            (0..p.deg()).map(|k| near(&p.coefficient(k as usize)).abs() + if k == 0 { extra } else { 0.0 }).fold(0.0f64, f64::max) / lead + 1.0
        };
        let b = cauchy(&self.p, level).max(cauchy(&self.p.deriv(), 0.0)).ceil() + 1.0;
        (b.is_finite() && b <= MOST).then_some(b as i64)
    }

    /// 0, 1, −1, 2, … の順の、限りの中の整数
    fn within(&self, b: i64) -> impl Iterator<Item = i64> + '_ {
        (0..=b).flat_map(|k| if k == 0 { vec![0] } else { vec![k, -k] }).filter(|n| self.low.is_none_or(|l| *n >= l))
    }

    fn judge(&self, label: &str, to: &Set, target: Option<Option<i64>>) -> Judged {
        let text = |r: &Rat| r.to_string().replace('-', "−");
        let sign = |n: i64| n.to_string().replace('-', "−");
        let undecided = || Answer::Open("係数が大きく、調べ切れません".into());
        let start = self.low.unwrap_or(0);
        let whole = |r: &Rat| crate::exact::num::as_int(r).is_some();
        let into = match target {
            // 整数値の多項式か: 続く deg + 1 個の整数で整数なら、いつも整数
            Some(least) => {
                let run = start..=start + self.p.deg().max(0);
                let bad = run.clone().find(|n| !whole(&self.at(*n)));
                let low = least.map(|l| (l, self.bound(l.unsigned_abs() as f64)));
                match (bad, low) {
                    (Some(n), _) => Answer::No(format!("{label}({}) = {} は {} に入りません", sign(n), text(&self.at(n)), to.text())),
                    (None, None) => Answer::Yes(format!("続く {} 個の整数で整数になる {} 次の多項式は、いつも整数", self.p.deg().max(0) + 1, self.p.deg().max(0))),
                    (None, Some((_, None))) => undecided(),
                    (None, Some((l, Some(b)))) => match self.within(b).find(|n| near(&self.at(*n)) < l as f64) {
                        Some(n) => Answer::No(format!("{label}({}) = {} は {} に入りません", sign(n), text(&self.at(n)), to.text())),
                        // 限りの外では符号が変わらないので、限りの上の値で決まる
                        None => Answer::Yes(String::new()),
                    },
                }
            }
            None => match to.region().map(|y| resolved(&y)) {
                Some(SetE::Numbers('ℝ' | 'ℚ')) => Answer::Yes(String::new()),
                Some(_) => match self.within(200).find(|n| to.has(&set_of_sets::real_item(near(&self.at(*n)))) == Some(false)) {
                    Some(n) => Answer::No(format!("{label}({}) = {} は {} に入りません", sign(n), text(&self.at(n)), to.text())),
                    None => undecided(),
                },
                None => undecided(),
            },
        };
        Judged { into, injective: self.injective(label), surjective: self.surjective(target, to) }
    }

    fn injective(&self, label: &str) -> Answer {
        let sign = |n: i64| n.to_string().replace('-', "−");
        let same = |m: i64, n: i64| Answer::No(format!("{label}({}) = {label}({}) = {}", sign(m), sign(n), self.at(m).to_string().replace('-', "−")));
        let start = self.low.unwrap_or(0);
        match self.p.deg() {
            d if d <= 0 => return same(start, start + 1),
            1 => return Answer::Yes("1 次式".into()),
            // p(m) = p(n) は m + n = −b/a
            2 if self.low.is_none() => {
                let k = self.p.coefficient(1) / self.p.coefficient(2) * -Rat::ONE;
                return match crate::exact::num::as_int(&k).and_then(|k| i64::try_from(k).ok()) {
                    Some(k) => {
                        let m = k.div_euclid(2) + 1;
                        same(k - m, m)
                    }
                    None => Answer::Yes("p(m) = p(n) なら m + n が整数でない数になる".into()),
                };
            }
            _ => {}
        }
        // 限りの外は両側とも狭い意味で単調。中の値を外でも取るかもしれない所まで広げて、全部比べる
        let Some(b) = self.bound(0.0) else { return Answer::Open("係数が大きく、調べ切れません".into()) };
        let most = self.within(b).map(|n| near(&self.at(n)).abs()).fold(0.0f64, f64::max);
        let Some(b) = self.bound(most) else { return Answer::Open("係数が大きく、調べ切れません".into()) };
        let mut seen: std::collections::BTreeMap<Rat, i64> = Default::default();
        for n in self.within(b) {
            if let Some(m) = seen.insert(self.at(n), n) {
                return same(m, n);
            }
        }
        // 両側で同じ向きへ行く（偶数次・下の端なし）と、遠くの 2 つが同じ値を取るかもしれない
        if self.low.is_none() && self.p.deg() % 2 == 0 {
            return Answer::Open(format!("−{b} から {b} までには同じ値がありませんが、その外は示せません"));
        }
        Answer::Yes(format!("絶対値が {b} より大きい所では単調で、その内側はすべて調べた"))
    }

    fn surjective(&self, target: Option<Option<i64>>, to: &Set) -> Answer {
        let Some(least) = target else {
            return Answer::No(format!("値は離れた数だけで、{} のすべてには届かない", to.text()));
        };
        // 1 次式 ±n + c は、ℤ の全部に届く
        if self.p.deg() == 1 && self.low.is_none() && least.is_none() && near(&self.p.lc()).abs() == 1.0 {
            return Answer::Yes("傾きが ±1 の 1 次式".into());
        }
        if let (1, Some(a), Some(l)) = (self.p.deg(), self.low, least) {
            if near(&self.p.lc()) == 1.0 && near(&self.at(a)) <= l as f64 {
                return Answer::Yes("傾きが 1 の 1 次式".into());
            }
        }
        // 小さい数から、届かないものを探す（根の限りの中を全部見るので、届かないことは確か）
        let Some(b) = self.bound(40.0) else { return Answer::Open("係数が大きく、調べ切れません".into()) };
        let hit: std::collections::BTreeSet<Rat> = self.within(b).map(|n| self.at(n)).collect();
        let goals = (0..=40i64).flat_map(|k| if k == 0 { vec![0] } else { vec![k, -k] }).filter(|k| least.is_none_or(|l| *k >= l));
        for k in goals {
            if !hit.contains(&Rat::from(crate::exact::num::Int::from(k))) {
                return Answer::No(format!("{} に届く元がありません", k.to_string().replace('-', "−")));
            }
        }
        Answer::Open("−40 から 40 までには届きますが、その外は示せません".into())
    }
}

/// 宣言の行
pub(super) fn declared(row: &Row, d: &Declared, rule: &Rule, head: &str, from: &Set, to: &Set) -> Result<Scene, String> {
    let label = crate::expand::pretty_name(&d.name);
    let e = if matches!(rule, Rule::Formula) { body(&d.name).ok() } else { None };
    if let Rule::Table(t) = rule {
        return Err(format!("{head}: 値の表は {} 個の元だけで、{} の元は無限個あります。式 {label}(x) = … で決めてください", t.len(), from.text()));
    }
    let of = from.region();
    let target = to.region().and_then(|y| whole_numbers(&y));
    let judged = match of.as_ref().and_then(whole_numbers) {
        Some(low) => match e.as_ref().and_then(polynomial) {
            Some(p) => Whole { p, low }.judge(&label, to, target),
            None => sampled(&d.name, rule, low, to),
        },
        None => real(d, rule, from, to, e.as_ref()),
    };
    let mut s = Scene::new(judged.kind(head));
    judged.tell(&mut s);
    if row.draw {
        super::draw::graph(row, &mut s, d, from, to, e.as_ref(), of.as_ref().is_some_and(|x| whole_numbers(x).is_some()));
    }
    Ok(s)
}

/// 整数からの、多項式でない式: 反例だけを探す（見つからないことからは何も言わない）
fn sampled(name: &str, rule: &Rule, low: Option<i64>, to: &Set) -> Judged {
    let xs: Vec<Item> = (0..=30).flat_map(|k| if k == 0 { vec![0] } else { vec![k, -k] }).filter(|n| low.is_none_or(|l| i64::from(*n) >= l)).map(set_of_sets::whole_item).collect();
    let f = Finite::of(name, rule, &xs, to.clone());
    let j = f.judged(&crate::expand::pretty_name(name));
    let open = || Answer::Open(format!("{} から {} までには反例が無い。その外は示せません", low.map_or("−30".into(), |l| l.to_string()), 30));
    let keep = |a: Answer| if matches!(a, Answer::No(_)) { a } else { open() };
    Judged { into: keep(j.into), injective: keep(j.injective), surjective: Answer::Open("値の届かない数があるかは、有限個の元からは示せません".into()) }
}
