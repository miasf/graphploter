//! ルベーグ積分 $\int_A f\,d\mu$・ほとんど至る所（a.e.）・$L^p$ ノルム・ess sup・不連続点の集合（文書 28 の 2.7・2.7a・RL5）。
//!
//! `measure.rs` の子（集合の読み・測度の値・大きさの計算をそのまま使う）。命令の入口は `measure.rs` の `lebint`・`over_region`・`lpnorm`・`esssup` など。
//!
//! - `lebesgue/integral.rs`: $f$ の正の部分・負の部分の積分 [`Sides`]（密度・点の重み・数える測度・写した測度・積）と、水準集合の大きさ
//! - `lebesgue/cloud.rs`: 平面・空間の領域で、限りなく大きくなる所と遠くを標本で調べる
//! - `lebesgue/steps.rs`: 分布関数を、密度と跳びに分ける
//! - `lebesgue/almost.rs`: `f=g a.e.` の行と、不連続点の集合
//! - `lebesgue/iterated.rs`: 中身にほかの文字が残る積分と、くり返しの積分（文書 41 の CG9）
//! - `lebesgue/norms.rs`: $L^p$ ノルム・ess sup・ess inf
//! - `lebesgue/draw.rs`: 集合の上だけを塗る絵
//! - `lebesgue/slices.rs`: 値域を刻む和と、その絵（RL7）
//! - `lebesgue/converge.rs`: 収束の種類を見比べる表（RL7）
//! - `lebesgue/layers.rs`: 層の積み重ね $\mu(\{f>t\})$ を $t$ の式に（RL7）
//!
//! # ほかの機能から引く入口（値域を刻む絵・層の積み重ね。RL7）
//!
//! - [`asked`]: 行の式から、積分の頼み [`Ask`]（`f`・測度・範囲・次元）
//! - [`Ask::sides`]: 正の部分・負の部分・差（[`Sides`]）。[`Ask::value`]: 値と知らせる文（できなければ誤り）
//! - [`Ask::level`]: $\mu(\{x\in A\mid f(x)>t\})$（関係は `Rel`。t は式）
//! - [`Ask::almost`]: 測度 0 の点を除いた $f$ の式（$\mathbf1_{\mathbb Q}$ は 0）
//!
//! # 決まり
//!
//! - 関数は**展開する前の式**で持つ。有理数かどうかの答えが、長さで積分するとき（ほとんどすべての点は無理数）と、点の重みでの値（$\delta_{1/3}$）で違うため
//! - $dx$ と書いた積分は今までどおり広義の積分（正の部分と負の部分に分けない）。$\mathbf1_{\mathbb Q}$ があれば測度 0 の点を除いた値にして、
//!   リーマン積分では値が無いことを添える（D3）
//! - 有限か ∞ かが決まらなければ、「数値では決められません」

use super::exprs::{self, num, var};
use super::mass::{Mass, Measure, Meter, COORDS};
use super::sets::{self, Sets};
use super::{short, tail};
use crate::eval::Params;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::views::choice::reach::classed;

#[path = "lebesgue/almost.rs"]
pub(super) mod almost;
#[path = "lebesgue/cloud.rs"]
mod cloud;
#[path = "lebesgue/converge.rs"]
pub(in crate::views) mod converge;
#[path = "lebesgue/draw.rs"]
pub(super) mod draw;
#[path = "lebesgue/integral.rs"]
mod integral;
#[path = "lebesgue/iterated.rs"]
pub(in crate::views) mod iterated;
#[path = "lebesgue/layers.rs"]
pub(super) mod layers;
#[path = "lebesgue/norms.rs"]
pub(super) mod norms;
#[path = "lebesgue/slices.rs"]
pub(super) mod slices;
#[path = "lebesgue/steps.rs"]
pub(super) mod steps;

pub(crate) use integral::Sides;

/// 両側が ∞ のときの誤り
pub(super) const NOT_INTEGRABLE: &str = "ルベーグ積分できません（正の部分も負の部分も ∞）";

// ---------------------------------------------------------------------------
// 式の道具
// ---------------------------------------------------------------------------

/// 座標 x, y, z に、一度に式を入れる
fn put_coords(e: &Expr, at: &[Expr]) -> Expr {
    e.substitute(&|v| COORDS.iter().position(|c| *c == v).and_then(|k| at.get(k).cloned()))
}

fn uses_coords(e: &Expr, dim: usize) -> bool {
    COORDS[..dim.min(3)].iter().any(|n| e.uses_var(n))
}

/// 短い小数で書ける数なら分数の式、ほかは数のまま
pub(super) fn exactly(v: f64) -> Expr {
    if v.fract() == 0.0 || !v.is_finite() {
        return num(v);
    }
    for q in 2..=1000u32 {
        let p = v * f64::from(q);
        if (p - p.round()).abs() <= 4.0 * f64::EPSILON * p.abs() && p.abs() < 1e6 {
            return exprs::div(num(p.round()), num(f64::from(q)));
        }
    }
    num(v)
}

/// 式に、計算の途中で丸めた数（1.5707963…）が入っているか（厳密値の道へ渡さない）
pub(super) fn rounded(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|n| {
        if let Expr::Num(v) = n {
            found.set(found.get() || v.fract() != 0.0 && format!("{}", v.abs()).len() > 10);
        }
        None
    });
    found.get()
}

/// 場合分けを、点の集まりだけの場合（$x=1$）を除き、数だけの条件を決めて、短くしたもの。`names` が空なら、点での値
fn simple(e: &Expr, names: &[&str], params: &Params) -> Expr {
    let go = |e: &Expr| simple(e, names, params);
    let e = match e {
        Expr::Neg(a) => return crate::diff::neg(go(a)),
        Expr::Bin(op, a, b) => {
            let (a, b) = (go(a), go(b));
            return match op {
                BinOp::Add => crate::diff::add(a, b),
                BinOp::Sub => crate::diff::sub(a, b),
                BinOp::Mul => crate::diff::mul(a, b),
                BinOp::Div => crate::diff::div(a, b),
                BinOp::Pow => Expr::Bin(*op, Box::new(a), Box::new(b)),
            };
        }
        Expr::Call(f, args) if *f != Func::Piece => return Expr::Call(*f, args.iter().map(go).collect()),
        e => e,
    };
    let Expr::Call(Func::Piece, args) = e else { return e.clone() };
    let free = |m: &Expr| names.iter().any(|n| m.uses_var(n));
    // 点の集まりの上でだけ 0 になる −|d|・|d|
    let thin = |m: &Expr| match m {
        Expr::Neg(a) => matches!(&**a, Expr::Call(Func::Abs, d) if free(&d[0]) && sets::thin(&d[0], names, params)),
        _ => false,
    };
    let away = |m: &Expr| matches!(m, Expr::Call(Func::Abs, d) if free(&d[0]) && sets::thin(&d[0], names, params));
    let mut out: Vec<Expr> = Vec::new();
    let mut k = 0;
    while k + 2 < args.len() {
        let (Expr::Num(n), Expr::Num(strict)) = (&args[k], &args[k + 1]) else { return e.clone() };
        let (n, strict) = (*n as usize, *strict as u64);
        let Some(value) = args.get(k + 2 + n) else { return e.clone() };
        let mut left = Vec::new();
        let mut never = false;
        for (j, m) in args[k + 2..k + 2 + n].iter().enumerate() {
            let m = &go(m);
            let open = strict >> j & 1 == 1;
            if thin(m) || !free(m) && exprs::value(m, params).is_some_and(|v| if open { v <= 0.0 } else { v < 0.0 }) {
                never = true;
            } else if !(away(m) || !free(m) && exprs::value(m, params).is_some()) {
                left.push((m.clone(), open));
            }
        }
        k += n + 3;
        if never {
            continue;
        }
        if left.is_empty() && out.is_empty() {
            return go(value);
        }
        let bits = left.iter().enumerate().fold(0u64, |b, (j, l)| b | u64::from(l.1) << j);
        out.extend([num(left.len() as f64), num(bits as f64)]);
        let last = left.is_empty();
        out.extend(left.into_iter().map(|l| l.0));
        out.push(go(value));
        if last {
            break;
        }
    }
    if out.is_empty() { num(f64::NAN) } else { Expr::Call(Func::Piece, out) }
}

/// 数だけの場合分けを決めたもの
fn settled(e: &Expr, params: &Params) -> Expr {
    simple(e, &[], params)
}

/// 座標が無理数のとき（ほとんどすべての点）の、展開した式
fn generic(x: &Expander, e: &Expr, dim: usize) -> Result<Expr, String> {
    classed(x, e, &COORDS[..dim.min(3)], false)
}

/// 座標が有理数のときの、展開した式
fn at_rationals(x: &Expander, e: &Expr, dim: usize) -> Result<Expr, String> {
    classed(x, e, &COORDS[..dim.min(3)], true)
}

/// 測度 0 の点を除いた式（長さ・面積で積分するときに使う）
pub(super) fn almost(x: &Expander, e: &Expr, dim: usize) -> Result<Expr, String> {
    Ok(simple(&generic(x, e, dim)?, &COORDS[..dim.min(3)], x.params))
}

/// 有理数かどうかで値が変わる式か
fn asks_rational(x: &Expander, e: &Expr, dim: usize) -> Result<bool, String> {
    Ok(generic(x, e, dim)? != at_rationals(x, e, dim)?)
}

/// 番号 n の式の値が、いつも有理数か（四則と整数乗だけ）
fn rational_terms(e: &Expr, n: &str) -> bool {
    match e {
        Expr::Var(v) => v == n,
        Expr::Num(v) => v.is_finite() && !rounded(e),
        Expr::Neg(a) => rational_terms(a, n),
        Expr::Bin(BinOp::Pow, a, b) => rational_terms(a, n) && matches!(**b, Expr::Num(k) if k.fract() == 0.0),
        Expr::Bin(_, a, b) => rational_terms(a, n) && rational_terms(b, n),
        _ => false,
    }
}

/// 番号で並べた点の集合 $\{a(n)\mid n\in\mathbb N\}$ の、番号の名前・初め・差・点の式。同じ値が 2 度出ないと分かるときだけ
fn numbered_points(s: &SetE, sets: &Sets, params: &Params) -> Option<(String, i64, i64, Expr)> {
    let s = sets::resolved(s, params);
    let SetE::Builder { point, cond } = &s else { return None };
    if matches!(point, Expr::Var(_)) {
        return None;
    }
    let l = sets.listed(&s).filter(|l| l.endless && l.fraction)?;
    let steady = |up: bool| l.values.iter().chain(&l.far).collect::<Vec<_>>().windows(2).all(|w| if up { w[0] < w[1] } else { w[0] > w[1] });
    if !steady(true) && !steady(false) {
        return None;
    }
    let names = crate::bound::names(point, cond, &crate::expand::is_slider);
    let [n] = names.as_slice() else { return None };
    let (from, step) = tail::endless_count(n, cond, params)?;
    Some((n.clone(), from, step, point.clone()))
}

/// 1 次元の並び `A=[0,1]` で決めた名前を、集合の位置では閉区間に
pub(in crate::views) fn named(s: &SetE) -> SetE {
    let two = |a: &SetE, b: &SetE, f: fn(Box<SetE>, Box<SetE>) -> SetE| f(Box::new(named(a)), Box::new(named(b)));
    match s {
        SetE::Named(n) if crate::expand::set_def(n).is_none() => interval_row(n).unwrap_or_else(|| s.clone()),
        SetE::Union(a, b) => two(a, b, SetE::Union),
        SetE::Inter(a, b) => two(a, b, SetE::Inter),
        SetE::Diff(a, b) => two(a, b, SetE::Diff),
        SetE::SymDiff(a, b) => two(a, b, SetE::SymDiff),
        SetE::Complement(a) => SetE::Complement(Box::new(named(a))),
        SetE::Product(v) => SetE::Product(v.iter().map(named).collect()),
        // 漸化式の段 C_k（文書 26 の SN17）
        SetE::Class(k, r) if crate::views::recursion::carrier(r) => crate::views::recursion::last(k, r).unwrap_or_else(|e| crate::expand::cycles::broken(&e)),
        s => s.clone(),
    }
}

/// 行 `A=[a,b]`（数 2 つの並び）の閉区間
fn interval_row(name: &str) -> Option<SetE> {
    let defs = crate::expand::current_defs();
    let line = defs.views.lines().into_iter().find(|l| l.split_once('=').is_some_and(|(n, _)| crate::expand::set_def_name(n) == name))?.to_string();
    let right = line.split_once('=')?.1.trim();
    match crate::parser::parse_with(right, &crate::expand::names()).ok()? {
        Expr::List(v, ..) if v.len() == 2 => {
            crate::expand::note_used(name);
            Some(SetE::closed(v[0].clone(), v[1].clone()))
        }
        _ => None,
    }
}

/// 関数の名前だけの所（$\int f\,d\mu$・$\lvert f-g\rvert$・$\mathbf1_A$）に、座標を入れる
fn spelled(x: &mut Expander, f: &Expr, dim: usize) -> Result<Expr, String> {
    let at = || COORDS[..dim].iter().map(|n| var(n)).collect::<Vec<Expr>>();
    let wrong = std::cell::Cell::new(None);
    let own = |v: &str| !x.params.contains_key(v);
    let out = f.rewrite(&|n| match n {
        Expr::Var(v) if own(v) => match crate::expand::function_arity(v) {
            Some(k) => {
                if k != dim {
                    wrong.set(Some(k));
                }
                Some(Expr::Apply { name: v.clone(), primes: 0, args: at() })
            }
            None => {
                let set = v.strip_prefix("one_").filter(|_| x.defs.get(v).is_none())?;
                let set = match set {
                    "Q" => "ℚ".to_string(),
                    "Z" => "ℤ".into(),
                    "N" => "ℕ".into(),
                    "R" => "ℝ".into(),
                    s => crate::views::written(s),
                };
                let point = if dim == 1 { "x".to_string() } else { format!("({})", COORDS[..dim].join(",")) };
                crate::parser::parse_with(&format!("@indicator(@cases(1,{point}∈{set};0))"), &crate::expand::names()).ok()
            }
        },
        // f ∘ g・f + g の書き方
        Expr::Op { op, .. } if op == "compose" || op == "rnd" => match crate::expand::isolated(|| Expander::new(x.defs, x.params).val(n)) {
            Ok(Val::Fn { arity, body }) if arity == dim => Some(crate::expand::apply_body(&body, &at())),
            _ => None,
        },
        _ => None,
    });
    if let Some(k) = wrong.get() {
        return Err(format!("関数は {k} 変数ですが、積分する集合は {} です", ["", "数直線", "平面", "空間"][dim]));
    }
    Ok(out)
}

/// 式・スライダーに出てこない、Σ の番号の名前
fn letters(e: &Expr, params: &Params) -> Vec<&'static str> {
    ["n", "m", "k", "j", "p", "q", "r", "s"].into_iter().filter(|v| !e.uses_var(v) && !params.contains_key(*v)).chain(["lebindexa", "lebindexb"]).collect()
}

// ---------------------------------------------------------------------------
// 積分の頼み
// ---------------------------------------------------------------------------

/// $\int_A f\,d\mu$ の頼み
#[derive(Debug, Clone)]
pub(crate) struct Ask {
    /// 座標 x, y, z の式（展開する前）
    pub f: Expr,
    pub on: SetE,
    pub measure: Measure,
    /// 集合の次元
    pub dim: usize,
}

impl Ask {
    /// 動く文字 `v` の式か関数 `f` を、集合 `on` の上で
    pub fn of(x: &mut Expander, f: &Expr, v: &str, on: &SetE, measure: Measure) -> Result<Ask, String> {
        let mut on = named(on);
        let own = measure.dim();
        // 範囲を書かない ∫ f dμ は ℝ で届く。平面の測度なら ℝ²
        let wide = if let Expr::Var(n) = f { crate::expand::function_arity(n).unwrap_or(own) } else { own };
        if on == SetE::Numbers('ℝ') && wide > 1 && (own == wide || own == 0) {
            on = SetE::Product(vec![SetE::Numbers('ℝ'); wide]);
        }
        let dim = match (Meter { x }).arity(&on)? {
            0 => own.max(1),
            d => d,
        };
        let name = |k: usize| ["", "数直線", "平面", "空間"].get(k).copied().unwrap_or("高い次元");
        if own != 0 && own != dim {
            return Err(format!("この測度は{}の測度なので、{}の集合の上では積分できません", name(own), name(dim)));
        }
        if dim > 3 {
            return Err("4 次元以上の集合の上の積分は、まだ計算できません".into());
        }
        let f = if dim == 1 && v != "x" { exprs::put(f, v, &var("x")) } else { f.clone() };
        let f = spelled(x, &f, dim)?;
        // 値が数 1 つか（有理数かどうかは尋ねられない所なので、無理数のときの式で）
        let open = generic(x, &f, dim)?;
        if matches!(open, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
            return Err("測度で積分する関数は、値が数 1 つのものにしてください".into());
        }
        if let Some(e) = crate::eval::param_error_in(&open, &COORDS[..dim], x.params) {
            return Err(e);
        }
        Ok(Ask { f, on, measure, dim })
    }

    /// 正の部分・負の部分・差
    pub fn sides(&self, x: &mut Expander) -> Result<Sides, String> {
        (Meter { x }).sides_of(&self.measure, &self.on, &self.f, self.dim)
    }

    /// $\mu(\{x\in A\mid f(x)\mathrel{r}t\})$
    pub fn level(&self, x: &mut Expander, r: Rel, t: &Expr) -> Result<Mass, String> {
        (Meter { x }).level(&self.measure, &self.on, &self.f, r, t, self.dim)
    }

    /// 測度 0 の点を除いた関数の式
    pub fn almost(&self, x: &Expander) -> Result<Expr, String> {
        almost(x, &self.f, self.dim)
    }

    /// 積分の値と、知らせる文
    pub fn value(&self, x: &mut Expander) -> Result<Mass, String> {
        let s = self.sides(x)?;
        if s.plus.value.is_infinite() && s.minus.value.is_infinite() {
            return Err(NOT_INTEGRABLE.into());
        }
        let mut out = s.total;
        if s.plus.value.is_infinite() {
            out = Mass { notes: out.notes, ..Mass::infinite() };
        } else if s.minus.value.is_infinite() {
            out = Mass { expr: num(f64::NEG_INFINITY), value: f64::NEG_INFINITY, exact: true, notes: out.notes };
        }
        let (p, m) = (s.plus.value, s.minus.value);
        if out.value.is_finite() && out.value.abs() <= 1e-12 * (p + m) {
            out.value = 0.0;
        }
        if p != 0.0 && m != 0.0 && !p.is_nan() && !m.is_nan() {
            out.notes.insert(0, format!("正の部分 {}・負の部分 {} の差", short(p), short(m)));
        }
        if let Some(name) = &self.measure.assumed {
            out.notes.insert(0, format!("{}で測りました（{name} を決めていないとき）", ["長さ", "長さ", "面積", "体積"][self.dim]));
        }
        if asks_rational(x, &self.f, self.dim).unwrap_or(false) && self.measure.parts.iter().any(|p| matches!(p.kind, super::mass::Kind::Density(_))) {
            out.notes.push("有理数の点は可算個なので、そこでの値は長さの積分に関わらない".into());
        }
        if let SetE::Interval { lo, hi, .. } = &self.on {
            if let (Some(a), Some(b)) = (exprs::value(lo, x.params), exprs::value(hi, x.params)) {
                if a > b {
                    out.notes.push(format!("範囲 [{0}, {1}] は空の集合なので 0（∫ の上下を逆にした積分は、[{1}, {0}] の積分に − を付けて書いてください）", short(a), short(b)));
                }
            }
        }
        out.notes.dedup();
        Ok(out)
    }
}

/// 積分を書いた行の式（$\int_Af\,d\mu$ だけ）から、頼みを作る。$dx$ と書いたものと、ほかの式は `None`
pub(crate) fn asked(x: &mut Expander, e: &Expr) -> Option<Result<Ask, String>> {
    match e {
        Expr::Binder { op, var, args, body } if op == "lebint" => {
            let [set, m] = args.as_slice() else { return None };
            if matches!(m, Expr::Var(m) if m == "dx") {
                return None;
            }
            let set = super::set_of(set)?;
            // 端に座標を使う ∫_{[0,x]} は曲線（running）
            if matches!(set, SetE::Interval { lo, hi, .. } if [lo, hi].iter().any(|e| uses_coords(e, 3))) {
                return None;
            }
            Some(super::measure_value(x, m).and_then(|m| Ask::of(x, body, var, set, m)))
        }
        Expr::Op { op, args } if op == "intset" => {
            let m = args.iter().find_map(by)?;
            Some(super::measure_value(x, &var(&m)).and_then(|m| {
                let (set, f) = region(args)?;
                Ask::of(x, f, "x", &set, m)
            }))
        }
        _ => None,
    }
}

/// 印 `mode:by_mu` の測度の名前
fn by(e: &Expr) -> Option<String> {
    match e {
        Expr::Op { op, .. } => op.strip_prefix("mode:by_").map(String::from),
        _ => None,
    }
}

/// `@intset` の引数 [変数の組, 条件…, 印…, 中身] の、集合と中身
fn region(args: &[Expr]) -> Result<(SetE, &Expr), String> {
    let (Some(point), Some(body)) = (args.first(), args.last()) else { return Err("内部エラー: 領域の積分の形".into()) };
    let conds: Vec<&Expr> = args[1..args.len() - 1].iter().filter(|a| !matches!(a, Expr::Op { op, .. } if op.starts_with("mode:"))).collect();
    // 点 ∈ A だけなら、集合そのもの（A が数直線の集合のこともある）
    if let [Expr::Cond(f)] = conds.as_slice() {
        if let Formula::In(p, s) = &**f {
            if p == point {
                return Ok((s.clone(), body));
            }
        }
    }
    let one = |e: &Expr| match e {
        Expr::Cond(f) => Ok((**f).clone()),
        Expr::Op { op, .. } if op.starts_with("rel:") => Ok(Formula::Chain(crate::parser::chain_of_rel(e.clone()))),
        _ => Err("積分する範囲の条件を読めません".to_string()),
    };
    let f = conds.into_iter().map(one).collect::<Result<Vec<_>, _>>()?;
    Ok((SetE::Builder { point: point.clone(), cond: Box::new(Formula::And(f)) }, body))
}

// ---------------------------------------------------------------------------
// dx と書いた積分
// ---------------------------------------------------------------------------

/// $d$ の後の名前が、決めた関数 F なら、増分の測度 $\mu_F$（積む文字・座標なら `None`。文書 41 の D2）
fn increment(x: &mut Expander, v: &str, f: &Expr) -> Result<Option<Measure>, String> {
    if !crate::expand::is_defined(v) || f.uses_var(v) || matches!(v, "x" | "y" | "z") {
        return Ok(None);
    }
    super::increment::of_name(x, v).map(Some)
}

/// 決めた曲線の合併の上の $\int_{C_1\cup C_2}P\,dx$（$dy$・$dz$ も）: 曲線ごとの線積分の和。名前だけの合併でなければ None
fn along_curves(x: &mut Expander, f: &Expr, v: &str, on: &SetE, dim: usize) -> Option<Result<Mass, String>> {
    fn names(s: &SetE, out: &mut Vec<String>) -> bool {
        match s {
            SetE::Named(n) => {
                if !out.contains(n) {
                    out.push(n.clone());
                }
                true
            }
            SetE::Union(a, b) => names(a, out) && names(b, out),
            _ => false,
        }
    }
    let mut curves = Vec::new();
    let point = ["(x)", "(x,y)", "(x,y,z)"].get(dim.checked_sub(1)?)?;
    if !matches!(v, "x" | "y" | "z") || !names(on, &mut curves) || curves.len() < 2 {
        return None;
    }
    let one = |n: &String| {
        let e = crate::parser::parse_with(&format!("@intset({point},{point}∈{}; {{d_{v}}})(1)", crate::views::written(n)), &crate::expand::names());
        let Expr::Op { op, mut args } = e.ok()? else { return None };
        *args.last_mut()? = f.clone();
        Some(Expr::Op { op, args })
    };
    let sum = curves.iter().map(one).collect::<Option<Vec<_>>>()?.into_iter().reduce(|a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b)))?;
    let value = crate::expand::isolated(|| x.scalar(&sum)).and_then(|e| {
        let v = x.constant_value(&e).map(|v| v.re).filter(|v| v.is_finite()).ok_or("曲線の上の積分を数にできません")?;
        let told = format!("曲線ごとの線積分の和（{}。向きは、それぞれの曲線の書き方のとおり。重なる所は、曲線ごとに数える）", curves.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・"));
        Ok(Mass { expr: e, value: v, notes: vec![told], ..Mass::zero() })
    });
    Some(value)
}

/// $dx$ と書いた、数直線の集合の上の積分（広義の積分。正と負に分けない）
fn plain(x: &mut Expander, f: &Expr, v: &str, on: &SetE) -> Result<Mass, String> {
    // ∫_{(0,3]} x dF（F は決めた関数）の dF は、長さでなく F の増分。長さで測ると違う値になる
    if let Some(m) = increment(x, v, f)? {
        return Ask::of(x, f, "x", on, m)?.value(x);
    }
    // δ(g(x)) は、点ごとの重みにする（長さで積む道では、0 と見落とす。文書 41 の CG1）
    let opened = crate::expand::isolated(|| x.scalar(&if v == "x" { f.clone() } else { exprs::put(f, v, &var("x")) }));
    if let Some(e) = opened.ok().filter(crate::expand::has_dirac) {
        return super::spikes::on_set(x, &e, on);
    }
    let q = Ask::of(x, f, v, on, Measure::lebesgue())?;
    if q.dim != 1 {
        if let Some(m) = along_curves(x, f, v, on, q.dim) {
            return m;
        }
        return Err("dx は、数直線の集合の上の積分に使ってください（平面の集合なら dA）".into());
    }
    let e = q.almost(x)?;
    let part = super::mass::Part::new(super::mass::Kind::Density(e), 1);
    let mut out = (Meter { x }).part(&part, &q.on, 1)?;
    out.notes.retain(|n| !n.contains("長さに関わらない"));
    if asks_rational(x, &q.f, 1)? {
        out.notes.push(no_riemann(x, &q));
    }
    Ok(out)
}

/// $\mathbf1_{\mathbb Q}$ を使う関数の、リーマン積分についての 1 行
fn no_riemann(x: &mut Expander, q: &Ask) -> String {
    let spans = Sets::new(x.params).line(&q.on).map(|c| c.reach()).unwrap_or_default();
    let ends = spans.filter(|(a, b)| a.is_finite() && b.is_finite() && a < b);
    let found = ends.and_then(|(a, b)| crate::expand::isolated(|| crate::views::darboux::integrable(x, &q.f, "x", &num(a), &num(b))).ok());
    riemann_line(found)
}

fn riemann_line(found: Option<crate::views::darboux::Integrable>) -> String {
    let side = |v: Option<f64>| v.map_or("分かりません".into(), short);
    match found {
        Some(r) if r.equal == Some(false) => format!("測度 0 の点（有理数）を除いた値。リーマン積分では値がありません（上積分 {}・下積分 {}）", side(r.upper), side(r.lower)),
        Some(r) if r.equal == Some(true) => "リーマン積分でも同じ値です".into(),
        _ => "測度 0 の点（有理数）を除いた値".into(),
    }
}

/// 式に ℚ の条件か、ℚ を使う関数があるか（早く返すための、式の形だけの確かめ）
fn mentions_rational(e: &Expr, deep: usize) -> bool {
    let found = std::cell::Cell::new(false);
    fn in_set(s: &SetE) -> bool {
        match s {
            SetE::Numbers('ℚ') => true,
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => in_set(a) || in_set(b),
            SetE::Complement(a) => in_set(a),
            SetE::Named(n) => sets::rational_inside(&Formula::Set(SetE::Named(n.clone())), 0),
            _ => false,
        }
    }
    fn in_formula(f: &Formula) -> bool {
        match f {
            Formula::In(_, s) => in_set(s),
            Formula::Not(a) => in_formula(a),
            Formula::And(v) | Formula::Or(v) => v.iter().any(in_formula),
            _ => false,
        }
    }
    let defs = crate::expand::current_defs();
    e.rewrite(&|n| {
        let hit = match n {
            Expr::Cond(f) => in_formula(f),
            Expr::Var(v) if v == "one_Q" => true,
            Expr::Var(name) | Expr::Apply { name, .. } if deep < 8 => match defs.get(name) {
                Some(crate::expand::Def::Function { body, .. }) => mentions_rational(body, deep + 1),
                _ => false,
            },
            _ => false,
        };
        found.set(found.get() || hit);
        None
    });
    found.get()
}

/// 引数の無い指示関数 $\mathbf1_{\mathbb Q}$ をそのまま書いた $\int_a^b\mathbf1_{\mathbb Q}\,dx$ の中身に、積分の文字を入れたもの（`expand.rs` の積分から。
/// 今までは「決めていない文字」の誤り）。ほかの式は `None`
pub(crate) fn spelled_body(x: &mut Expander, v: &str, body: &Expr) -> Option<Expr> {
    let bare = |n: &str| n.starts_with("one_") && x.defs.get(n).is_none() && !x.params.contains_key(n);
    let mut vars = Vec::new();
    body.collect_vars(&mut vars);
    if !vars.iter().any(|n| bare(n)) {
        return None;
    }
    let f = spelled(x, body, 1).ok()?;
    Some(if v == "x" { f } else { exprs::put(&f, "x", &var(v)) })
}

/// 今までの $\int_a^bf\,dx$ が計算できなかった式が $\mathbf1_{\mathbb Q}$ を使うものなら、測度 0 の点を除いた値の式（`expand.rs` の積分から）
pub(crate) fn rational_integral(x: &mut Expander, v: &str, args: &[Expr], body: &Expr) -> Option<Result<Expr, String>> {
    // リーマン和の行の「∫ との差」（文字 `#riemann`）には使わない: 比べる相手のリーマン積分の値が無い
    if v.starts_with('#') {
        return None;
    }
    let (form, f) = rational_form(x, v, args, body)?;
    let value = form.and_then(|form| x.scalar(&form));
    if value.is_ok() {
        let found = crate::expand::isolated(|| crate::views::darboux::integrable(x, &f, v, &args[0], &args[1])).ok();
        crate::expand::add_note(&riemann_line(found));
    }
    Some(value)
}

/// [`rational_integral`] の、今までの節だけの式（厳密値の道にも渡す）と、関数の式
fn rational_form(x: &mut Expander, v: &str, args: &[Expr], body: &Expr) -> Option<(Result<Expr, String>, Expr)> {
    let [lo, hi] = args else { return None };
    if !mentions_rational(body, 0) {
        return None;
    }
    // 関数の名前だけの所には、積分の文字を入れる
    let f = match spelled(x, body, 1) {
        Ok(f) if v == "x" || f == *body => f,
        _ => spelled(x, &exprs::put(body, v, &var("x")), 1).ok().map(|f| exprs::put(&f, "x", &var(v)))?,
    };
    let g = classed(x, &f, &[v], false).map(|g| simple(&g, &[v], x.params));
    let int = |g: Expr| Expr::Binder { op: "int".into(), var: v.into(), args: vec![lo.clone(), hi.clone()], body: Box::new(g) };
    Some((g.map(int), f))
}

/// 厳密値の道の $\int_a^b$ が答えられなかった式の、$\mathbf1_{\mathbb Q}$ を除いた形
pub(crate) fn exact_integral(v: &str, args: &[Expr], body: &Expr, params: &Params) -> Option<Expr> {
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, params);
    rational_form(&mut x, v, args, body)?.0.ok()
}

/// 厳密値の道の、高さの動く集合の大きさ $\nu(\{f\ge t\})$ を積む $\int_a^b$ を、大きさの式の切れ目ごとに分けた形（文書 41 の CG8）
pub(crate) fn exact_levels(v: &str, args: &[Expr], body: &Expr, params: &Params) -> Option<Expr> {
    let defs = crate::expand::current_defs();
    super::capacity::by_levels(&mut Expander::new(&defs, params), v, args, body)
}

// ---------------------------------------------------------------------------
// 命令
// ---------------------------------------------------------------------------

/// 命令 `lebint` の値（絵・厳密値の欄も同じもの）。引数は [動く文字, 集合, 測度の式, 中身]
fn lebint_mass(x: &mut Expander, args: &[Expr]) -> Result<Mass, String> {
    let [Expr::Var(v), set, m, f] = args else { return Err("内部エラー: 測度の積分の形".into()) };
    // 加法性を満たさない集合関数での積分・(C)∫・(S)∫（文書 41 の CG8）
    if let Some(r) = super::capacity::mass(x, args) {
        return r;
    }
    let set = super::set_of(set).ok_or("内部エラー: 集合の引数の形")?;
    if matches!(m, Expr::Var(m) if m == "dx") {
        return plain(x, f, v, set);
    }
    let m = super::measure_value(x, m)?;
    Ask::of(x, f, v, set, m)?.value(x)
}

/// 大きさを、式の中の値にする
pub(super) fn told(x: &mut Expander, m: Mass) -> Result<Val, String> {
    m.notes.iter().for_each(|n| crate::expand::add_note(n));
    if !m.exact {
        crate::expand::mark_numeric();
    }
    // 0 は、丸めの残り（10⁻¹⁷）を出さない
    if m.value.is_infinite() || m.value == 0.0 || rounded(&m.expr) {
        return Ok(Val::S(num(m.value)));
    }
    x.val(&m.expr)
}

/// $\int_A f\,d\mu$
pub(super) fn lebint(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    if let Some(v) = running(x, args) {
        return v.map(Val::S);
    }
    if let Some(e) = iterated::value(x, args) {
        // 数値の積分なので、等式は誤差を見込んで比べる
        crate::expand::mark_numeric();
        // 内側の積分の「変数の端の積分は近似です」は、外側の値の説明ではない
        let (out, notes) = crate::expand::isolated(|| (e.and_then(|e| x.scalar(&e)), crate::expand::notes()));
        let inner = args.last().is_some_and(iterated::nested);
        notes.iter().filter(|n| !(inner && n.starts_with("変数の端の積分は近似"))).for_each(|n| crate::expand::add_note(n));
        return out.map(Val::S);
    }
    let m = lebint_mass(x, args)?;
    told(x, m)
}

/// 測度 μ を決めた図の $\int_Af\,d\mu$（`@intset` の引数）
pub(super) fn over_region(x: &mut Expander, args: &[Expr]) -> Result<Expr, String> {
    let m = over_region_mass(x, args)?;
    match told(x, m)? {
        Val::S(e) => Ok(e),
        Val::Fn { .. } => Err("内部エラー: 積分の値の形".into()),
    }
}

fn over_region_mass(x: &mut Expander, args: &[Expr]) -> Result<Mass, String> {
    let whole = Expr::Op { op: "intset".into(), args: args.to_vec() };
    asked(x, &whole).ok_or("内部エラー: 測度の積分の形")??.value(x)
}

/// $\int_Af\,dx$・$\int_Af\,d\mu$（μ を決めていない）の A が、行で決めた数直線の集合のとき（`expand.rs` の領域の積分から）。ほかは `None`
pub(crate) fn over_line(x: &mut Expander, args: &[Expr]) -> Option<Result<Expr, String>> {
    let m = line_mass(x, args)?;
    Some(m.and_then(|m| told(x, m)).and_then(|v| match v {
        Val::S(e) => Ok(e),
        Val::Fn { .. } => Err("内部エラー: 積分の値の形".into()),
    }))
}

fn line_mass(x: &mut Expander, args: &[Expr]) -> Option<Result<Mass, String>> {
    let (set, f, letter) = line_range(args)?;
    Some(match letter {
        None => line_ask(x, f, "x", &set).and_then(|q| q.value(x)),
        Some(v) => plain(x, f, &v, &set),
    })
}

/// 決めていない μ での積分の頼み
fn line_ask(x: &mut Expander, f: &Expr, v: &str, set: &SetE) -> Result<Ask, String> {
    Ask::of(x, f, v, set, Measure { assumed: Some("μ".into()), ..Measure::lebesgue() })
}

/// `@intset` の範囲が、行で決めた数直線の集合の名前なら、その集合・中身・$dx$ の文字（$d\mu$ なら `None`）
fn line_range(args: &[Expr]) -> Option<(SetE, &Expr, Option<String>)> {
    let mode = |a: &Expr| match a {
        Expr::Op { op, .. } => op.strip_prefix("mode:").map(String::from),
        _ => None,
    };
    let modes: Vec<String> = args.iter().filter_map(mode).collect();
    let [d] = modes.as_slice() else { return None };
    let letter = d.strip_prefix("d_").filter(|d| *d == "A" || crate::expand::function_arity(d) == Some(1) || d.len() == 1 && d.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(*d, "z" | "s"))?;
    let (set, f) = region(args).ok()?;
    // 番号・点ごとの集合の 1 つ F(2)・漸化式の段 C_2 は、読むときに中身になっている（点が組なのに数直線の集合なのは、名前で書いた範囲だけ。文書 26 の SN16・SN17）
    let whole = |s: &SetE| matches!(s, SetE::Builder { .. } | SetE::Interval { .. } | SetE::Finite(_) | SetE::Union(..) | SetE::Class(..)) && (matches!(args.first(), Some(Expr::Tuple(_))) || d.strip_prefix("d_").is_some_and(|d| d.chars().count() > 1 || d.starts_with(char::is_uppercase)));
    if !matches!(set, SetE::Named(_)) && !whole(&set) {
        return None;
    }
    let set = named(&set);
    (crate::logic::arity(&set, &crate::expand::set_def) == Ok(1)).then(|| (set, f, (letter != "A").then(|| letter.to_string())))
}

/// 塗りを重ねる行（$\int_Af\,d\mu$ と、数直線の集合の上の $\int_Af\,dx$）の、頼みと種類の文
pub(super) fn painted(x: &mut Expander, e: &Expr) -> Option<(Ask, &'static str)> {
    const LINE: &str = "数直線の集合の上の積分の値";
    const INCREMENT: &str = "関数の増分で測る積分の値";
    if let Some(q) = asked(x, e) {
        let grown = matches!(e, Expr::Binder { args, .. } if matches!(args.get(1), Some(Expr::Binder { op, .. }) if op == "increment"));
        return Some((q.ok()?, if grown { INCREMENT } else { "ルベーグ積分の値" }));
    }
    match e {
        Expr::Binder { op, var, args, body } if op == "lebint" => {
            let set = super::set_of(args.first()?)?;
            let moves = matches!(set, SetE::Interval { lo, hi, .. } if [lo, hi].iter().any(|e| uses_coords(e, 3)));
            if moves {
                return None;
            }
            if let Some(m) = increment(x, var, body).ok()? {
                return Some((Ask::of(x, body, "x", set, m).ok()?, INCREMENT));
            }
            Some((Ask::of(x, body, var, set, Measure::lebesgue()).ok()?, LINE))
        }
        Expr::Op { op, args } if op == "intset" => {
            let (set, f, letter) = line_range(args)?;
            if let Some(m) = letter.as_deref().and_then(|v| increment(x, v, f).transpose()) {
                return Some((Ask::of(x, f, "x", &set, m.ok()?).ok()?, INCREMENT));
            }
            let kind = if letter.is_some() { LINE } else { "ルベーグ積分の値" };
            Some((line_ask(x, f, letter.as_deref().unwrap_or("x"), &set).ok()?, kind))
        }
        _ => None,
    }
}

/// 端が動かない、中身にほかの文字が残る積分・くり返しの積分の式（厳密値の道から）
pub(super) fn spread_out(x: &mut Expander, args: &[Expr]) -> Option<Result<Expr, String>> {
    if crate::expand::isolated(|| running(x, args)).is_some() {
        return None;
    }
    iterated::value(x, args)
}

/// 端に座標を使う $\int_{[0,x]}f\,d\mu$: 密度は ∫、点の重みは越えた所から足す。ほかの形は `None`
fn running(x: &mut Expander, args: &[Expr]) -> Option<Result<Expr, String>> {
    let [Expr::Var(v), set, m, f] = args else { return None };
    let SetE::Interval { lo, hi, lo_open, hi_open } = super::set_of(set)? else { return None };
    if super::capacity::pointed(x, args) {
        return None;
    }
    let (a, b) = (x.scalar(lo).ok()?, x.scalar(hi).ok()?);
    // 座標のほか、定義の引数（F(x) = ∫_{[0,x]} の x）・くり返しの積分の外側の文字でも
    let moves = |e: &Expr| COORDS.iter().any(|n| e.uses_var(n)) || iterated::loose(e, x.params).iter().any(|n| n.starts_with('#') || n.starts_with("leb"));
    if !moves(&a) && !moves(&b) {
        return None;
    }
    let own = |x: &mut Expander| -> Result<Expr, String> {
        let dx = matches!(m, Expr::Var(m) if m == "dx");
        let named = if dx { increment(x, v, f)? } else { None };
        let v = if named.is_some() { "x" } else { v };
        // 増分だけで、積む関数が定数なら、跳びの前後の値の差
        let whole = match (&named, dx) {
            (Some(m), _) => Some(m.clone()),
            (None, false) => super::measure_value(x, m).ok(),
            _ => None,
        };
        // 中身に外から来た座標があれば、よけてから（∫_{[0,x]} (x − t) dλ(t)）
        let c = iterated::Parked::of(x, f, v).map_or_else(|_| if v == "x" { f.clone() } else { exprs::put(f, v, &var("x")) }, |p| p.0);
        if let Some(e) = whole.and_then(|m| moved_ends(x, &m, &c, [&a, &b], [*lo_open, *hi_open])) {
            return Ok(iterated::Parked::back(&e));
        }
        let measure = if let Some(m) = named {
            m
        } else if dx { Measure::lebesgue() } else { super::measure_value(x, m)? };
        // 増分の測度は、数直線の全部の上で密度と点の重みに分けておく
        let measure = super::jordan::lowered(x, &measure)?;
        let q = iterated::parked_ask(x, f, v, measure)?;
        let letter = &iterated::letter(&q.f);
        let e = q.almost(x)?;
        let mut terms = Vec::new();
        for p in &q.measure.parts {
            let on = p.on.clone().unwrap_or(SetE::Numbers('ℝ'));
            let inner = match &p.kind {
                super::mass::Kind::Density(g) => {
                    let h = exprs::put(&exprs::mul(e.clone(), g.clone()), "x", &var(letter));
                    // 台の区間ごとに、端を [lo, hi] で切る
                    let sets = Sets::new(x.params);
                    let c = sets.line(&on).ok_or_else(|| sets.unknown(&on))?;
                    sets.learn(&on);
                    let mut all = Vec::new();
                    for s in c.irrational.spans.iter().filter(|s| s.hi > s.lo) {
                        let clip = |end: &Expr, f: Func, v: f64| if v.is_infinite() { end.clone() } else { Expr::Call(f, vec![end.clone(), sets.end(v).0]) };
                        let keep = |end: &Expr| {
                            let one = clip(end, Func::Max, s.lo);
                            if s.hi.is_infinite() { one } else { Expr::Call(Func::Min, vec![one, sets.end(s.hi).0]) }
                        };
                        all.push(Expr::Binder { op: "int".into(), var: letter.into(), args: vec![keep(&a), keep(&b)], body: Box::new(h.clone()) });
                    }
                    exprs::total(all)
                }
                super::mass::Kind::Point(at) => {
                    if !(Meter { x }).inside(at, &on)? {
                        continue;
                    }
                    // よけた名前の残る値は、式のまま
                    let here = exprs::put(&q.f, "x", &at[0]);
                    let v = if iterated::loose(&here, x.params).is_empty() { (Meter { x }).value_at(&q.f, at)?.expr } else { x.scalar(&here)? };
                    let bits = f64::from(u8::from(*lo_open)) + 2.0 * f64::from(u8::from(*hi_open));
                    let inside = [exprs::sub(at[0].clone(), a.clone()), exprs::sub(b.clone(), at[0].clone())];
                    let [l, r] = inside;
                    Expr::Call(Func::Piece, vec![num(2.0), num(bits), l, r, v, num(0.0), num(0.0), num(0.0)])
                }
                _ => return Err("端の動く測度の積分は、密度と点の重みの測度で描けます".into()),
            };
            terms.push(exprs::mul(p.scale.clone(), inner));
        }
        x.scalar(&iterated::Parked::back(&exprs::total(terms)))
    };
    Some(own(x))
}

/// 端の動く $\int_{(a,b]}c\,dF=c\,(F(b+)-F(a+))$（含む左の端は $F(a-)$、含まない右の端は $F(b-)$。$b<a$ なら 0）。測度が増分 1 つで、c が定数のときだけ
fn moved_ends(x: &mut Expander, m: &Measure, c: &Expr, ends: [&Expr; 2], open: [bool; 2]) -> Option<Expr> {
    let [super::mass::Part { kind: super::mass::Kind::Increment { f, weight: Expr::Num(1.0), .. }, scale, on: None, .. }] = m.parts.as_slice() else { return None };
    let c = x.scalar(c).ok().filter(|c| !uses_coords(c, 3))?;
    let at = |right: bool, e: &Expr| crate::views::onesided::sided(f, "x", right).ok().map(|f| exprs::put(&f, "x", e));
    let size = exprs::sub(at(!open[1], ends[1])?, at(open[0], ends[0])?);
    let empty = exprs::sub(ends[1].clone(), ends[0].clone());
    let strict = f64::from(u8::from(open[0] || open[1]));
    Some(exprs::mul(exprs::mul(scale.clone(), c), Expr::Call(Func::Piece, vec![num(1.0), num(strict), empty, size, num(0.0), num(0.0), num(0.0)])))
}

/// 厳密値の道に渡す、命令の値の式（[`super::exact_form`] から）
pub(super) fn exact_form(x: &mut Expander, op: &str, args: &[Expr]) -> Option<Result<Mass, String>> {
    Some(match op {
        "lebint" => {
            if running(x, args).is_some() {
                return None;
            }
            lebint_mass(x, args)
        }
        "intset" => {
            if args.iter().any(|a| by(a).is_some()) {
                over_region_mass(x, args)
            } else {
                line_mass(x, args)?
            }
        }
        "lpnorm" | "lpnormon" | "esssup" | "essinf" => norms::mass(x, op, args),
        _ => return None,
    }
    .map(|m| Mass { exact: m.exact && !rounded(&m.expr), ..m }))
}
