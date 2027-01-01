//! 値を決めていないデータ $x_1,\dots,x_n$ と重み $\lambda_1,\dots,\lambda_n$ の、イェンセンの不等式とギブスの不等式。
//!
//! | 書き方 | 決め方 |
//! |---|---|
//! | $\left(\frac1n\sum x_i\right)^2\le\frac1n\sum x_i^2$・$\sum\lambda_i=1$ の下の $\exp(\sum\lambda_ix_i)\le\sum\lambda_ie^{x_i}$ | 片側が $\varphi(\text{平均})$、もう片側が $\varphi$ の平均で、$\varphi$ の凹凸が分かる |
//! | $\sum p_i=\sum q_i=1$ の下の $\sum p_i\log\frac{p_i}{q_i}\ge0$・$-\sum p_i\log p_i\le\log n$ | $\sum p_i\log\frac{p_i}{r_i}\ge0$（$\sum r_i=1$）の形か |
//! | $\frac d{dc}\sum(x_i-c)^2=-2\sum(x_i-c)$・$\operatorname{argmin}_c\sum(x_i-c)^2=\bar x$ | 項ごとに微分する |
//!
//! 偽は、小さいデータを入れた反例があるときだけ（反例は、どの番号にも共通の端数の誤差よりずっと大きい差で）。

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, BTreeSet};

use super::open_letters::guarded;
use super::samples::apart;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::views::set_of_sets::outside;

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// $\sum_{i=1}^nb$ の番号・端・中身
fn sum(e: &Expr) -> Option<(&str, &str, &Expr)> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    match (op.as_str(), args.as_slice()) {
        ("sum", [Expr::Num(lo), Expr::Var(n)]) if *lo == 1.0 => Some((var, n, body)),
        _ => None,
    }
}

/// $\prod_{i=1}^nb$ の番号・端・中身
fn prod(e: &Expr) -> Option<(&str, &str, &Expr)> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    match (op.as_str(), args.as_slice()) {
        ("prod", [Expr::Num(lo), Expr::Var(n)]) if *lo == 1.0 => Some((var, n, body)),
        _ => None,
    }
}

fn each(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    let held = std::cell::RefCell::new(f);
    let _ = e.rewrite(&|x| {
        (held.borrow_mut())(x);
        None
    });
}

/// 式の中の、データの文字と個数の文字
fn found(e: &Expr, names: &mut BTreeSet<String>, counts: &mut BTreeSet<String>) {
    each(e, &mut |x| {
        let Some((i, n, body)) = sum(x).or_else(|| prod(x)) else { return };
        counts.insert(n.to_string());
        each(body, &mut |y| {
            if let Expr::Index { name, index } = y {
                if matches!(&**index, Expr::Var(k) if k == i) {
                    names.insert(name.clone());
                }
            }
        });
    });
}

/// データ 1 組
struct Data {
    n: usize,
    values: BTreeMap<String, Vec<f64>>,
    letters: BTreeMap<String, f64>,
}

fn value(e: &Expr, at: &Data, open: &[(&str, usize)], count: &str) -> Option<f64> {
    let go = |e: &Expr| value(e, at, open, count);
    if let Some((i, _, body)) = sum(e) {
        return (0..at.n).map(|k| value(body, at, &open.iter().copied().chain([(i, k)]).collect::<Vec<_>>(), count)).sum();
    }
    if let Some((i, _, body)) = prod(e) {
        return (0..at.n).map(|k| value(body, at, &open.iter().copied().chain([(i, k)]).collect::<Vec<_>>(), count)).product();
    }
    Some(match e {
        Expr::Num(v) => *v,
        Expr::Const(Constant::E) => std::f64::consts::E,
        Expr::Const(Constant::Pi) => std::f64::consts::PI,
        Expr::Var(n) if n == count => at.n as f64,
        Expr::Var(n) => *at.letters.get(n)?,
        Expr::Index { name, index } => {
            let Expr::Var(i) = &**index else { return None };
            at.values.get(name)?[open.iter().find(|o| o.0 == i)?.1]
        }
        Expr::Neg(a) => -go(a)?,
        Expr::Bin(op, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                BinOp::Pow => a.powf(b),
            }
        }
        // $\sqrt[n]{\prod x_i}$
        Expr::Call(Func::Surd, v) => {
            let [a, k] = v.as_slice() else { return None };
            let (a, k) = (go(a)?, go(k)?);
            (a >= 0.0).then(|| a.powf(1.0 / k))?
        }
        Expr::Call(f, v) => {
            let [a] = v.as_slice() else { return None };
            let a = go(a)?;
            match f {
                Func::Ln => a.ln(),
                Func::Log10 => a.log10(),
                Func::Exp => a.exp(),
                Func::Sqrt => a.sqrt(),
                Func::Abs => a.abs(),
                _ => return None,
            }
        }
        _ => return None,
    })
    .filter(|v| v.is_finite())
}

/// 1 つの項の式に（番号の付いた文字を、ふつうの文字に）
fn flat(e: &Expr) -> Expr {
    e.rewrite(&|x| if let Expr::Index { name, .. } = x { Some(Expr::Var(format!("{name}0"))) } else { None })
}

fn same(a: &Expr, b: &Expr, sheet: &Sheet) -> bool {
    let mut free = Vec::new();
    a.collect_vars(&mut free);
    b.collect_vars(&mut free);
    a == b || crate::discrete::letters::proved(a, b, &free, &[], sheet.params)
}

struct Page<'a> {
    count: String,
    /// 和が 1 のデータ
    unit: BTreeSet<String>,
    /// 正か 0 以上のデータ
    positive: BTreeSet<String>,
    sheet: &'a Sheet<'a>,
}

/// 重みつきの平均: 重みの式と、平均する式（どちらも 1 つの項の式）
struct Mean {
    weight: Expr,
    item: Expr,
}

/// 積の因子（真なら割る因子）
fn factors(e: &Expr, under: bool, out: &mut Vec<(Expr, bool)>) {
    match e {
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
            factors(a, under, out);
            factors(b, under != (*op == BinOp::Div), out);
        }
        e => out.push((e.clone(), under)),
    }
}

fn product(v: impl IntoIterator<Item = (Expr, bool)>) -> Expr {
    v.into_iter().fold(Expr::Num(1.0), |p, (f, under)| if under { crate::diff::div(p, f) } else { crate::diff::mul(p, f) })
}

/// 凹凸の分かっている関数
#[derive(Clone, Copy, PartialEq)]
enum Curve {
    Power(f64),
    Exp,
    /// 底の自然対数の値で割った対数
    Log(f64),
    Sqrt,
    Abs,
}

impl Curve {
    fn convex(self, positive: bool) -> Option<bool> {
        match self {
            Curve::Exp | Curve::Abs => Some(true),
            Curve::Log(b) => (b > 0.0).then_some(false),
            Curve::Sqrt => Some(false),
            Curve::Power(k) if k >= 2.0 && k % 2.0 == 0.0 => Some(true),
            Curve::Power(k) if positive => if k >= 1.0 || k < 0.0 { Some(true) } else { Some(false) },
            Curve::Power(_) => None,
        }
    }

    fn at(self, x: Expr) -> Expr {
        match self {
            Curve::Power(k) => bin(BinOp::Pow, x, Expr::Num(k)),
            Curve::Exp => Expr::Call(Func::Exp, vec![x]),
            Curve::Log(b) => bin(BinOp::Div, Expr::Call(Func::Ln, vec![x]), Expr::Num(b)),
            Curve::Sqrt => Expr::Call(Func::Sqrt, vec![x]),
            Curve::Abs => Expr::Call(Func::Abs, vec![x]),
        }
    }

    /// $\varphi(M)$ の形の式から
    fn outer(e: &Expr) -> Option<(Curve, &Expr)> {
        Some(match e {
            Expr::Bin(BinOp::Pow, b, m) if **b == Expr::Const(Constant::E) => (Curve::Exp, m),
            Expr::Bin(BinOp::Pow, m, k) => match &**k {
                Expr::Num(k) => (Curve::Power(*k), m),
                Expr::Neg(k) => if let Expr::Num(k) = **k { (Curve::Power(-k), m) } else { return None },
                _ => return None,
            },
            Expr::Bin(BinOp::Div, a, b) => match (&**a, &**b) {
                (Expr::Num(one), m) if *one == 1.0 => (Curve::Power(-1.0), m),
                (Expr::Call(Func::Ln, v), Expr::Call(Func::Ln, b)) => {
                    let Expr::Num(b) = b.first()? else { return None };
                    (Curve::Log(b.ln()), v.first()?)
                }
                _ => return None,
            },
            Expr::Call(f, v) => {
                let m = v.first()?;
                match f {
                    Func::Exp => (Curve::Exp, m),
                    Func::Ln => (Curve::Log(1.0), m),
                    Func::Log10 => (Curve::Log(std::f64::consts::LN_10), m),
                    Func::Sqrt => (Curve::Sqrt, m),
                    Func::Abs => (Curve::Abs, m),
                    _ => return None,
                }
            }
            _ => return None,
        })
    }
}

/// 対数の書き方を自然対数にそろえる（$\log_{10}x=\frac{\ln x}{\ln 10}$。底の対数は数に）
fn natural(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Pow, b, m) if **b == Expr::Const(Constant::E) => Some(Expr::Call(Func::Exp, vec![natural(m)])),
        Expr::Call(Func::Log10, v) => Some(bin(BinOp::Div, Expr::Call(Func::Ln, vec![natural(v.first()?)]), Expr::Num(std::f64::consts::LN_10))),
        Expr::Bin(BinOp::Div, a, b) => match (&**a, &**b) {
            (Expr::Call(Func::Ln, v), Expr::Call(Func::Ln, c)) => {
                let Expr::Num(c) = c.first()? else { return None };
                Some(bin(BinOp::Div, Expr::Call(Func::Ln, vec![natural(v.first()?)]), Expr::Num(c.ln())))
            }
            _ => None,
        },
        _ => None,
    })
}

impl Page<'_> {
    /// 式の全体が 1 つの和の定数倍なら、定数と 1 つの項の式の積
    fn single(&self, e: &Expr) -> Option<Expr> {
        let mut fs = Vec::new();
        factors(e, false, &mut fs);
        let at = fs.iter().position(|(f, under)| !under && sum(f).is_some())?;
        let (s, _) = fs.remove(at);
        let (_, n, body) = sum(&s)?;
        (n == self.count && !fs.iter().any(|(f, _)| has_sum(f))).then_some(())?;
        Some(product(fs.into_iter().chain([(flat(body), false)])))
    }

    /// 平均 $\frac1n\sum x_i$・$\sum\lambda_ix_i$
    fn mean(&self, e: &Expr) -> Option<Mean> {
        let item = self.single(e)?;
        let mut fs = Vec::new();
        factors(&item, false, &mut fs);
        fs.retain(|(f, _)| *f != Expr::Num(1.0));
        if let Some(k) = fs.iter().position(|(f, under)| *under && *f == Expr::Var(self.count.clone())) {
            fs.remove(k);
            return Some(Mean { weight: bin(BinOp::Div, Expr::Num(1.0), Expr::Var(self.count.clone())), item: product(fs) });
        }
        let k = fs.iter().position(|(f, under)| !under && matches!(f, Expr::Var(v) if self.unit.iter().any(|u| *v == format!("{u}0"))))?;
        let (w, _) = fs.remove(k);
        Some(Mean { weight: w, item: product(fs) })
    }

    /// $\varphi(\text{平均})$ と $\varphi$ の平均の向き: 左が小さいか大きいか
    fn jensen(&self, curve: &Expr, average: &Expr) -> Option<bool> {
        let (phi, inner) = Curve::outer(curve)?;
        let m = self.mean(inner)?;
        let other = natural(&self.single(average)?);
        let expect = crate::diff::mul(m.weight.clone(), phi.at(m.item.clone()));
        let positive = matches!(&m.item, Expr::Var(v) if self.positive.iter().any(|p| *v == format!("{p}0")));
        let convex = phi.convex(positive)?;
        let expect = natural(&expect);
        same(&other, &expect, self.sheet).then_some(convex)
    }

    /// 相乗平均 $\prod x_i^{w_i}$・$\sqrt[n]{\prod x_i}$ が、同じ重みの相加平均の小さい側にあるか
    fn geometric(&self, small: &Expr, big: &Expr) -> bool {
        let root = bin(BinOp::Div, Expr::Num(1.0), Expr::Var(self.count.clone()));
        let (body, outer) = match small {
            Expr::Call(Func::Surd, v) => match v.as_slice() {
                [p, k] if *k == Expr::Var(self.count.clone()) => (p, Some(root)),
                _ => return false,
            },
            Expr::Bin(BinOp::Pow, p, k) if prod(p).is_some() => (&**p, Some((**k).clone())),
            e => (e, None),
        };
        let (Some((_, n, item)), Some(m)) = (prod(body), self.mean(big)) else { return false };
        // 平均する数は、正のデータか、どれでも（根号・累乗のある相乗平均の文字は正と読む）
        let item = flat(item);
        let (base, power) = match (&item, outer) {
            (x, Some(k)) => (x.clone(), k),
            (Expr::Bin(BinOp::Pow, x, w), None) => ((**x).clone(), (**w).clone()),
            _ => return false,
        };
        n == self.count && matches!(base, Expr::Var(_)) && same(&base, &m.item, self.sheet) && same(&power, &m.weight, self.sheet)
    }

    /// 差を $\sum p_i\log M_i$ の形に。文字ごとの次数（個数の文字も）と p
    fn logs(&self, big: &Expr, small: &Expr) -> Option<(String, BTreeMap<String, Rat>)> {
        fn terms(e: &Expr, by: Rat, out: &mut Vec<(Expr, Rat)>) -> Option<()> {
            match e {
                Expr::Num(z) if *z == 0.0 => {}
                Expr::Neg(a) => terms(a, -by, out)?,
                Expr::Bin(BinOp::Add, a, b) => {
                    terms(a, by.clone(), out)?;
                    terms(b, by, out)?;
                }
                Expr::Bin(BinOp::Sub, a, b) => {
                    terms(a, by.clone(), out)?;
                    terms(b, -by, out)?;
                }
                Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
                    (Expr::Num(k), e) | (e, Expr::Num(k)) => terms(e, by * rat_of_literal(*k)?, out)?,
                    _ => out.push((e.clone(), by)),
                },
                e => out.push((e.clone(), by)),
            }
            Some(())
        }
        // 対数の中身を、文字の累乗の積に
        fn monomial(e: &Expr, by: Rat, out: &mut BTreeMap<String, Rat>) -> Option<()> {
            match e {
                Expr::Num(v) if *v == 1.0 => {}
                Expr::Var(n) => *out.entry(n.clone()).or_insert(Rat::ZERO) += by,
                Expr::Bin(BinOp::Mul, a, b) => {
                    monomial(a, by.clone(), out)?;
                    monomial(b, by, out)?;
                }
                Expr::Bin(BinOp::Div, a, b) => {
                    monomial(a, by.clone(), out)?;
                    monomial(b, -by, out)?;
                }
                Expr::Bin(BinOp::Pow, a, k) => {
                    let Expr::Num(k) = **k else { return None };
                    monomial(a, by * rat_of_literal(k)?, out)?;
                }
                _ => return None,
            }
            Some(())
        }
        // $\log u$ と、底（自然対数は 0）
        fn log(e: &Expr) -> Option<(&Expr, u64)> {
            match e {
                Expr::Call(Func::Ln, v) => Some((v.first()?, 0)),
                Expr::Call(Func::Log10, v) => Some((v.first()?, 10f64.to_bits())),
                Expr::Bin(BinOp::Div, a, b) => match (&**a, &**b) {
                    (Expr::Call(Func::Ln, v), Expr::Call(Func::Ln, b)) => if let Expr::Num(b) = b.first()? { (*b > 1.0).then_some((v.first()?, b.to_bits())) } else { None },
                    _ => None,
                },
                _ => None,
            }
        }
        let mut all = Vec::new();
        terms(big, Rat::ONE, &mut all)?;
        terms(small, -Rat::ONE, &mut all)?;
        let (mut p, mut base, mut out) = (None::<String>, None::<u64>, BTreeMap::new());
        for (t, by) in all {
            let (body, inside) = match sum(&t) {
                Some((_, n, body)) if n == self.count => (flat(body), true),
                Some(_) => return None,
                None => (t, false),
            };
            // 積の中の和 $p_i(\log p_i-\log q_i)$ も
            let mut fs = Vec::new();
            factors(&body, false, &mut fs);
            // $\frac{\ln u}{\ln b}$ を 1 つの因子に戻す
            if let Some(k) = fs.iter().position(|(f, under)| *under && matches!(f, Expr::Call(Func::Ln, _))) {
                let (b, _) = fs.remove(k);
                let j = fs.iter().position(|(f, under)| !under && matches!(f, Expr::Call(Func::Ln, _)))?;
                let (a, _) = fs.remove(j);
                fs.push((bin(BinOp::Div, a, b), false));
            }
            let k = fs.iter().position(|(f, _)| has_log(f))?;
            let (l, under) = fs.remove(k);
            (!under).then_some(())?;
            let weight: Vec<Expr> = fs.into_iter().map(|(f, under)| (!under).then_some(f)).collect::<Option<_>>()?;
            if inside {
                let [Expr::Var(w)] = weight.as_slice() else { return None };
                (p.get_or_insert_with(|| w.clone()) == w).then_some(())?;
            } else if !weight.is_empty() {
                return None;
            }
            let mut parts = Vec::new();
            terms(&l, by, &mut parts)?;
            for (l, by) in parts {
                let (u, b) = log(&l)?;
                (*base.get_or_insert(b) == b).then_some(())?;
                let mut more = BTreeMap::new();
                monomial(u, by, &mut more)?;
                if !inside && more.keys().any(|n| *n != self.count) {
                    return None;
                }
                for (n, k) in more {
                    *out.entry(n).or_insert(Rat::ZERO) += k;
                }
            }
        }
        out.retain(|_, k| *k != Rat::ZERO);
        Some((p?, out))
    }

    /// $\sum p_i\log\frac{p_i}{r_i}\ge0$ の形か
    fn gibbs(&self, big: &Expr, small: &Expr) -> Option<&'static str> {
        let (p, mut exps) = self.logs(big, small)?;
        let name = |v: &str| v.strip_suffix('0').map(str::to_string);
        self.unit.contains(&name(&p)?).then_some(())?;
        let a = exps.remove(&p)?;
        if exps.is_empty() {
            return (a < Rat::ZERO).then_some("確率は 1 以下なので、log の値は 0 以下です");
        }
        (a > Rat::ZERO && exps.len() == 1).then_some(())?;
        let (r, k) = exps.into_iter().next()?;
        if r == self.count {
            return (k == a).then_some("ギブスの不等式 Σ pᵢ log(pᵢ/qᵢ) ≥ 0 の、qᵢ = 1/n の場合です");
        }
        (k == -a && self.unit.contains(&name(&r)?)).then_some("ギブスの不等式（log が上に凸なので、イェンセンの不等式から出ます）")
    }
}

fn has_sum(e: &Expr) -> bool {
    let mut hit = false;
    each(e, &mut |x| hit |= matches!(x, Expr::Binder { .. }));
    hit
}

fn has_log(e: &Expr) -> bool {
    let mut hit = false;
    each(e, &mut |x| hit |= matches!(x, Expr::Call(Func::Ln | Func::Log10, _)));
    hit
}

/// 調べるデータ。`unit` は和を 1 に
fn samples(names: &BTreeSet<String>, unit: &BTreeSet<String>, letters: &[String]) -> Vec<Data> {
    const RAW: [[f64; 4]; 8] = [[1.0, 3.0, 2.0, 5.0], [2.0, 1.0, 5.0, 3.0], [4.0, 1.0, 1.0, 2.0], [1.0, 2.0, 4.0, 1.0], [3.0, 5.0, 1.0, 2.0], [0.5, 2.5, 1.5, 4.0], [1.0, 1.0, 6.0, 2.0], [2.0, 2.0, 2.0, 2.0]];
    let mut out = Vec::new();
    for turn in 0..RAW.len() {
        for n in [2usize, 3, 4] {
            for minus in [false, true] {
                let mut values = BTreeMap::new();
                for (k, name) in names.iter().enumerate() {
                    // 最後の回は、どのデータも同じ値
                    let row = if turn + 1 == RAW.len() { RAW[turn] } else { RAW[(turn + 2 * k) % (RAW.len() - 1)] };
                    let mut v: Vec<f64> = row[..n].to_vec();
                    if unit.contains(name) {
                        let s: f64 = v.iter().sum();
                        v.iter_mut().for_each(|x| *x /= s);
                    } else if minus {
                        v[0] = -v[0];
                    }
                    values.insert(name.clone(), v);
                }
                let letters = letters.iter().enumerate().map(|(k, l)| (l.clone(), [0.7, 1.9, 2.6, 0.4, 3.3][(turn + k) % 5])).collect_tree();
                out.push(Data { n, values, letters });
            }
        }
    }
    out
}

fn shown(v: f64) -> String {
    let r = (v * 1e4).round() / 1e4;
    if (r - v).abs() < 1e-12 { format!("{r}") } else { format!("{r}…") }
}

fn written(d: &Data) -> String {
    let all: Vec<String> = d.values.iter().map(|(n, v)| format!("{} = ({})", crate::expand::screen_name(n), v.iter().map(|x| shown(*x)).collect::<Vec<_>>().join(", "))).collect();
    all.into_iter().chain(d.letters.iter().map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n)))).collect::<Vec<_>>().join("、")
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // 番号の付いた文字の行は、`told` が読む（読めない行があれば偽と言わない）
    let out = guarded(told(line.trim(), sheet, notes), line.trim(), sheet, &|l| l.contains("_("));
    Ok(crate::derivatives::elsewhere::settled(out, &[super::sequence_laws::read, super::chance::data_alone], line, sheet, notes))
}

/// [`read`] の、ほかの段に聞かない答え
pub(super) fn alone(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(guarded(told(line.trim(), sheet, notes), line.trim(), sheet, &|l| l.contains("_(")))
}

/// 平均 $\bar x$ を和に
fn means(e: &Expr, names: &BTreeSet<String>, count: &str) -> Expr {
    e.rewrite(&|x| {
        let n = match x {
            Expr::Call(Func::Conj, v) => if let [Expr::Var(n)] = v.as_slice() { n.as_str() } else { return None },
            Expr::Var(n) => n.strip_prefix("bar_")?,
            _ => return None,
        };
        names.contains(n).then(|| {
            let body = Expr::Index { name: n.into(), index: Box::new(Expr::Var("i#".into())) };
            bin(BinOp::Div, Expr::Binder { op: "sum".into(), var: "i#".into(), args: vec![Expr::Num(1.0), Expr::Var(count.into())], body: Box::new(body) }, Expr::Var(count.into()))
        })
    })
}

/// 番号の付いた文字 $x_i$ の番号が、どれも、囲んでいる Σ・Π の番号の文字か（$\sum_{k=1}^nx_i$ の $x_i$ は、1 つの数）
fn numbered(e: &Expr, around: &[String]) -> bool {
    let fine = std::cell::Cell::new(true);
    let _ = e.rewrite(&|x| match x {
        Expr::Binder { op, var, body, .. } if op == "sum" || op == "prod" => {
            let inside: Vec<String> = around.iter().cloned().chain([var.clone()]).collect();
            fine.set(fine.get() && numbered(body, &inside));
            Some(Expr::Num(0.0))
        }
        Expr::Index { index, .. } => {
            // 束縛していない i は、虚数単位の字句
            let held = match &**index {
                Expr::Var(v) => around.contains(v),
                Expr::Const(_) => false,
                _ => true,
            };
            fine.set(fine.get() && held);
            None
        }
        _ => None,
    });
    fine.get()
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains("@sum(") && !t.contains("@prod(") || t.contains(['⦃', '⟦', '[', ';', '⇒', '⇔', '∧', '∨', '…']) || t.contains("@forall") || t.contains("@exists") {
        return None;
    }
    let (argument, rest) = match ["{argmin}_(", "{argmax}_("].into_iter().find(|h| t.starts_with(h)) {
        Some(h) => {
            let open = h.len() - 1;
            let end = open + crate::views::set_of_sets::matching(&t[open..])?;
            let v = t[open + 1..end].trim().trim_end_matches('ℝ').trim().trim_end_matches('∈').trim().to_string();
            (v.len() == 1 && v.starts_with(|c: char| c.is_ascii_lowercase())).then_some(())?;
            (Some((h == "{argmax}_(", v)), t[end + 1..].trim())
        }
        None => (None, t),
    };
    let signs = outside(rest, |c| "=<>≤≥≠≈∈∼,".contains(c));
    let (at, end, sign) = match signs.as_slice() {
        [(k, '=')] => (*k, k + 1, '='),
        [(k, c @ ('<' | '>'))] => (*k, k + 1, *c),
        [(k, c @ ('≤' | '≥'))] => (*k, k + c.len_utf8(), *c),
        [(k, c @ ('<' | '>')), (j, '=')] if *j == k + 1 => (*k, k + 2, if *c == '<' { '≤' } else { '≥' }),
        _ => return None,
    };
    let differentiated = rest.contains("@diff(");
    // 条件の無い等式は、どの数列でも成り立つかを見る道（`discrete/any_sequence.rs`）で
    let under = sheet.others.iter().any(|l| l.trim() != t && l.contains("@sum(") && l.replace(' ', "").ends_with("=1"));
    if sign == '=' && argument.is_none() && !differentiated && !under {
        return None;
    }
    // `p log p` の命令（0 log 0 = 0 の約束。`views/tensor_uses/entropy.rs` が先に作る）は、もとの積に
    let side = |x: &str| {
        let e = crate::parser::parse(&apart(x.trim())).ok()?;
        Some(e.rewrite(&|e| match e {
            Expr::Op { op, args } if op == crate::views::plogp_name() => {
                let [p, b] = args.as_slice() else { return None };
                let ln = |e: &Expr| Expr::Call(Func::Ln, vec![e.clone()]);
                let log = if *b == Expr::Const(Constant::E) { ln(p) } else { bin(BinOp::Div, ln(p), ln(b)) };
                Some(bin(BinOp::Mul, p.clone(), log))
            }
            _ => None,
        }))
    };
    let (l, r) = (side(&rest[..at])?, side(&rest[end..])?);
    if !numbered(&l, &[]) || !numbered(&r, &[]) {
        return None;
    }
    let (mut names, mut counts) = (BTreeSet::new(), BTreeSet::new());
    found(&l, &mut names, &mut counts);
    found(&r, &mut names, &mut counts);
    let count = counts.iter().next().filter(|_| counts.len() == 1)?.clone();
    let set = |n: &String| sheet.params.contains_key(n) || crate::derivatives::taken(sheet, n);
    if names.is_empty() || names.len() > 4 || names.iter().any(set) || set(&count) {
        return None;
    }
    let (l, r) = (means(&l, &names, &count), means(&r, &names, &count));
    // 条件の行
    let mut page = Page { count: count.clone(), unit: BTreeSet::new(), positive: BTreeSet::new(), sheet };
    let mut unread = false;
    for row in sheet.others.iter().map(|l| l.trim()).filter(|l| *l != t) {
        let squeezed: String = row.chars().filter(|c| !c.is_whitespace()).collect();
        let about = names.iter().any(|n| squeezed.contains(&format!("{}_(", crate::generic::written(n))));
        if !about {
            continue;
        }
        let all = crate::views::set_of_sets::split(&squeezed, |c| c == ',');
        for part in all {
            let name = names.iter().find(|n| part.contains(&format!("{}_(", crate::generic::written(n))));
            let Some(n) = name else {
                unread = true;
                continue;
            };
            let w = crate::generic::written(n);
            let unit = part.strip_suffix("=1").and_then(|s| crate::parser::parse(s).ok()).is_some_and(|e| matches!(sum(&e), Some((i, c, Expr::Index { name, index })) if c == count && name == n && **index == Expr::Var(i.into())));
            let bound = part.strip_prefix(&format!("{w}_(")).and_then(|s| s.split_once(')')).map(|x| x.1);
            if unit {
                page.unit.insert(n.clone());
            } else if matches!(bound, Some(">=0" | ">0" | "≥0" | "∈[0,1]" | "∈(0,1)" | "∈(0,1]")) {
                page.positive.insert(n.clone());
            } else {
                unread = true;
            }
        }
    }
    let mut letters = Vec::new();
    l.collect_vars(&mut letters);
    r.collect_vars(&mut letters);
    letters.retain(|n| *n != count && !names.contains(n));
    if letters.len() > 3 || letters.iter().any(|n| sheet.params.contains_key(n) || crate::derivatives::taken(sheet, n)) {
        return None;
    }
    let all = samples(&names, &page.unit, &letters);
    let done = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    let data = names.iter().map(|n| format!("{0}₁, …, {0}ₙ", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、");

    // 項ごとの微分
    let slope = |e: &Expr, v: &str| -> Option<Expr> {
        let Expr::Binder { op, var, args, body } = e else { return None };
        sum(e)?;
        let held = flat(body);
        let d = crate::diff::diff(&held, v).ok()?;
        let back = d.rewrite(&|x| if let Expr::Var(n) = x { n.strip_suffix('0').filter(|n| names.contains(*n)).map(|n| Expr::Index { name: n.into(), index: Box::new(Expr::Var(var.clone())) }) } else { None });
        Some(Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(back) })
    };
    if let Some((most, v)) = argument {
        (sign == '=' && !r.uses_var(&v) && !has_bad(&r)).then_some(())?;
        // 定数倍の付いた和も
        let mut fs = Vec::new();
        factors(&l, false, &mut fs);
        let k = fs.iter().position(|(f, _)| sum(f).is_some())?;
        let (s, _) = fs.remove(k);
        let rest = product(fs);
        let d = slope(&s, &v)?;
        let dd = slope(&d, &v)?;
        let bend = |x: &Expr| crate::diff::mul(rest.clone(), x.clone());
        let (d, dd) = (bend(&d), bend(&dd));
        // 2 階の導関数に v が無く、符号が決まる: 極値は 1 つ
        let mut plain = Vec::new();
        dd.collect_vars(&mut plain);
        (!plain.contains(&v)).then_some(())?;
        let (mut good, mut bad) = (0, None);
        for x in &all {
            let (Some(m), Some(b)) = (value(&r, x, &[], &count), value(&dd, x, &[], &count)) else { continue };
            if (b > 0.0) == most || b.abs() < 1e-9 {
                return None;
            }
            let held = Data { n: x.n, values: x.values.clone(), letters: x.letters.iter().map(|(a, b)| (a.clone(), *b)).chain([(v.clone(), m)]).collect_tree() };
            let s = value(&d, &held, &[], &count)?;
            if s.abs() > 1e-7 * (1.0 + b.abs() * (1.0 + m.abs())) {
                bad = bad.or(Some(format!("{} のとき、最{}にする値は {} ではなく {}", written(x), if most { "大" } else { "小" }, shown(m), shown(m - s / b))));
            }
            good += 1;
        }
        if let Some(why) = bad {
            return done(format!("成り立たない（偽）。反例: {why}"));
        }
        (good >= 12).then_some(())?;
        return done(format!("成り立つ（真）。どのデータ {data} でも（{v} の 2 次式で、導関数が 0 になるただ 1 つの値です）"));
    }
    if differentiated {
        let open = |e: &Expr| -> Option<Expr> {
            let failed = std::cell::Cell::new(false);
            let out = e.rewrite(&|x| {
                let (v, body) = match x {
                    Expr::Binder { op, var, args, body } if op == "diff" && args.is_empty() => (var, body),
                    _ => return None,
                };
                let d = slope(body, v);
                failed.set(failed.get() || d.is_none());
                d
            });
            (!failed.get()).then_some(out)
        };
        let (p, q) = (open(&l)?, open(&r)?);
        for x in &all {
            let (Some(a), Some(b)) = (value(&p, x, &[], &count), value(&q, x, &[], &count)) else { continue };
            if (a - b).abs() > 1e-6 * (1.0 + a.abs() + b.abs()) {
                return done(format!("成り立たない（偽）。反例: {} のとき、左辺 {}・右辺 {}", written(x), shown(a), shown(b)));
            }
        }
        let (p, q) = (page.single(&p)?, page.single(&q)?);
        return same(&p, &q, sheet).then(|| done(format!("成り立つ（真）。どのデータ {data} でも（項ごとに微分しました）")))?;
    }

    // 和が 1 の条件の下の等式
    if sign == '=' {
        if page.unit.is_empty() || unread || matches!(sum(&l), Some((_, _, Expr::Index { .. }))) && r == Expr::Num(1.0) {
            return None;
        }
        for x in &all {
            let (Some(a), Some(b)) = (value(&l, x, &[], &count), value(&r, x, &[], &count)) else { continue };
            if (a - b).abs() > 1e-7 * (1.0 + a.abs() + b.abs()) {
                return done(format!("成り立たない（偽）。反例: {} のとき、左辺 {}・右辺 {}", written(x), shown(a), shown(b)));
            }
        }
        // $\sum(\alpha p_i+\beta)=\alpha+n\beta$
        let failed = std::cell::Cell::new(false);
        let closed = |e: &Expr| {
            e.rewrite(&|x| {
                let (_, _, body) = sum(x)?;
                let body = flat(body);
                let out = page.unit.iter().find_map(|u| {
                    let v = format!("{u}0");
                    let a = crate::diff::diff(&body, &v).ok()?;
                    let b = body.substitute(&|n| (n == v).then_some(Expr::Num(0.0)));
                    let free = |e: &Expr| names.iter().all(|n| !e.uses_var(&format!("{n}0")));
                    (free(&a) && free(&b)).then(|| bin(BinOp::Add, a, bin(BinOp::Mul, Expr::Var(count.clone()), b)))
                });
                failed.set(failed.get() || out.is_none());
                out
            })
        };
        let (p, q) = (closed(&l), closed(&r));
        return done(if !failed.get() && same(&p, &q, sheet) {
            format!("成り立つ（真）。条件を満たすどのデータ {data} でも（Σ に条件を入れて比べました）")
        } else {
            "真か偽か、この方法では決められません（調べたデータでは成り立ちます）".into()
        });
    }

    // 不等式
    let (small, big) = if matches!(sign, '≤' | '<') { (&l, &r) } else { (&r, &l) };
    let strict = matches!(sign, '<' | '>');
    let multiplied = { let mut hit = false; each(&bin(BinOp::Add, l.clone(), r.clone()), &mut |x| hit |= prod(x).is_some()); hit };
    let curved = multiplied || has_log(&l) || has_log(&r) || Curve::outer(&l).is_some() || Curve::outer(&r).is_some();
    if !curved {
        return None;
    }
    // 対数・重みの文字は正
    let held: BTreeSet<&String> = names.iter().filter(|n| page.positive.contains(*n) || page.unit.contains(*n)).collect();
    let rule = page.gibbs(big, small).map(str::to_string).or_else(|| {
        let why = |convex: bool| format!("イェンセンの不等式。関数が{}に凸です", if convex { "下" } else { "上" });
        if page.geometric(small, big) {
            return Some("相加平均と相乗平均の不等式（log が上に凸）。データは正の数です".into());
        }
        page.jensen(small, big).filter(|c| *c).or_else(|| page.jensen(big, small).filter(|c| !*c)).map(why)
    });
    if let (Some(why), false) = (&rule, strict) {
        if !page.unit.is_empty() && page.unit.iter().any(|u| !page.positive.contains(u)) {
            notes.push(format!("和が 1 の {} は、0 以上の数と読みました", page.unit.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・")));
        }
        return done(format!("成り立つ（真）。どのデータ {data} でも（{why}）"));
    }
    if !unread {
        for x in &all {
            if x.values.iter().any(|(n, v)| (multiplied || held.contains(n)) && v.iter().any(|v| *v < 0.0)) {
                continue;
            }
            let (Some(a), Some(b)) = (value(small, x, &[], &count), value(big, x, &[], &count)) else { continue };
            let gap = 1e-7 * (1.0 + a.abs() + b.abs());
            if a - b > gap || strict && (a - b).abs() < 1e-13 * (1.0 + a.abs()) && x.values.values().all(|v| v.windows(2).all(|w| w[0] == w[1])) {
                // 条件の行が無い分布の式は、条件を求める
                let missing: Vec<String> = names.iter().filter(|n| !page.unit.contains(*n) && matches!(n.as_str(), "p" | "q" | "lambda" | "w")).map(|n| format!("Σ {0}ᵢ = 1", crate::expand::screen_name(n))).collect();
                if !missing.is_empty() {
                    return done(format!("条件 {} の行が無いので、決められません（この条件が無いと、{} のとき成り立ちません）", missing.join("・"), written(x)));
                }
                let (a, b) = if matches!(sign, '≤' | '<') { (a, b) } else { (b, a) };
                return done(format!("成り立たない（偽）。反例: {} のとき、左辺 {}・右辺 {}", written(x), shown(a), shown(b)));
            }
        }
    }
    done("真か偽か、この方法では決められません".into())
}

/// 和・四則・番号の付いた文字のほかのある式か
fn has_bad(e: &Expr) -> bool {
    let mut bad = false;
    each(e, &mut |x| bad |= matches!(x, Expr::Op { .. } | Expr::Apply { .. } | Expr::Tuple(_) | Expr::Matrix { .. }));
    bad
}
