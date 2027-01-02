//! 文字の種類（実数・複素数・整数・自然数・ベクトル・行列・群の元・集合・関数）を、シートの行から**ここ 1 か所で**決める。
//!
//! $z$ は空間の座標（実数）でもあるので、行だけを見ると $|z|^2$ を $z^2$ と書いてよいか分からない。
//! [`crate::generic::install`] の頭で [`reading`] が一覧を読み、どの段も [`of`]・[`is_complex`] で同じ答えを使う。
//!
//! | 種類を決める行 | 例 | 強さ |
//! |---|---|---|
//! | 宣言 | $z\in\mathbb C$・「$z$ は複素数」・$n\in\mathbb N$・$A\in M_2(\mathbb R)$・$v\in\mathbb R^3$ | 1 |
//! | 複素数の記号 | $\bar z=-z$・$\operatorname{Re}z=\operatorname{Im}z$・$\arg z=\frac\pi4$ | 2 |
//! | 値 | $z=1+2i$・$z=re^{i\theta}$・$w=\frac{z-1}{z+1}$（$z$ が複素数） | 2 |
//! | 大小 | $z>0$・$0\le a<1$（実数） | 3 |
//! | 大きさ・累乗根・$z$ と $w$ だけの等式 | $\lvert z\rvert=1$・$\lvert z\rvert=\lvert w\rvert$・$z^n=1$・$z^2+z+1=0$（実数でない解がある）・$zw=1$ | 4 |
//!
//! - 強い方を使う。大きさ・累乗根だけの $z$・$w$ は、$x$・$y$ と並べた行（$x^2+y^2+z^2=1$）があれば空間の座標のまま
//! - $\lvert z\rvert<1$ だけでは決めない（空間の帯でもある）。決まらない文字は [`of`] が None を返し、どの段も今までの読みのまま
//! - 中で小さな一覧をもう一度読む段があるので、いちばん外の一覧だけを覚える

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Rel};
use crate::views::set_of_sets::split;
use num_complex::Complex64 as C;

/// 文字の種類
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Real,
    Complex,
    Integer,
    /// 1 以上の整数
    Natural,
    Vector,
    Matrix,
    /// 群・環・決めた集合の元
    Element,
    Set,
    Function,
}

impl Kind {
    /// 実数か（整数・自然数も）
    pub fn real(self) -> bool {
        matches!(self, Kind::Real | Kind::Integer | Kind::Natural)
    }
}

/// 種類と、決めた行の強さ（小さいほど強い）
type Found = BTreeMap<String, (Kind, u8)>;

/// 正の数と決めた行 $r>0$ のある文字の印（種類と別に持つ）
const POSITIVE: &str = ">0:";

thread_local! {
    static KINDS: RefCell<(usize, Found)> = const { RefCell::new((0, BTreeMap::new())) };
}

/// 一覧を読んでいる間の印
pub(crate) struct Reading;

impl Drop for Reading {
    fn drop(&mut self) {
        KINDS.with(|k| k.borrow_mut().0 -= 1);
    }
}

/// 一覧 `src` の、行 `row` のほかの行から、文字の種類を決める。中で読む小さな一覧では変えない
pub(crate) fn reading(src: &str, row: Option<&String>, params: &Params) -> Reading {
    KINDS.with(|k| {
        let mut k = k.borrow_mut();
        // 定義だけでもう一度呼ばれたとき（読む行が無い）は、覚えたまま
        if k.0 == 0 && row.is_some() {
            k.1 = decide(src, row.map(|r| r.trim()), params);
        }
        k.0 += 1;
    });
    Reading
}

/// 行を読む・計算する間の印（途中でほかの段が小さな一覧を入れても、種類を上書きしない）
pub(crate) fn hold() -> Reading {
    KINDS.with(|k| k.borrow_mut().0 += 1);
    Reading
}

/// 文字 `name` の種類。シートのどの行も決めていなければ None
pub fn of(name: &str) -> Option<Kind> {
    KINDS.with(|k| k.borrow().1.get(name).map(|f| f.0))
}

/// 宣言の行が決めた種類（記号・値・大小から決めたものは None）
pub(crate) fn declared(name: &str) -> Option<Kind> {
    KINDS.with(|k| k.borrow().1.get(name).filter(|f| f.1 == 1).map(|f| f.0))
}

/// シートの行から、複素数と決まる文字か
pub fn is_complex(name: &str) -> bool {
    of(name) == Some(Kind::Complex)
}

/// 文 `line` に、複素数と決まる文字があるか
pub(crate) fn speaks_complex(line: &str) -> bool {
    KINDS.with(|k| k.borrow().1.values().any(|f| f.0 == Kind::Complex)) && crate::generic::Scan::new(line).is_some_and(|s| s.names().iter().any(|n| is_complex(n)))
}

/// 文字を実数・整数と読む段の答え `out`。複素数と決まる文字のある文では、実数の反例の「偽」だけを残す（実数で真でも、複素数で真とは限らない）
pub(crate) fn real_only(line: &str, out: Result<Option<String>, String>) -> Result<Option<String>, String> {
    let Ok(Some(t)) = &out else { return out };
    if !speaks_complex(line) || crate::derivatives::answered(t).is_some_and(|a| a.kind.contains("（偽）")) {
        return out;
    }
    Ok(None)
}

/// 整数の文字か。宣言があれば宣言で、無ければ名前の使い分け（番号の $n$・$k$・$m$）`usual` で
pub(crate) fn whole_or(name: &str, usual: bool) -> bool {
    match declared(name) {
        Some(Kind::Integer | Kind::Natural) => true,
        Some(_) => false,
        None => usual,
    }
}

/// 正の数の文字か。実数・複素数と宣言しただけの $r$ は、名前（`usual`）だけでは正としない
pub(crate) fn positive_or(name: &str, usual: bool) -> bool {
    let stated = KINDS.with(|k| k.borrow().1.contains_key(&format!("{POSITIVE}{name}")));
    stated || match declared(name) {
        Some(Kind::Natural) => true,
        Some(_) => false,
        None => usual,
    }
}

/// 複素数と決まる文字が、式の中に（束縛されずに）あるか
pub(crate) fn complex_in(e: &Expr) -> bool {
    KINDS.with(|k| k.borrow().1.iter().any(|(n, f)| f.0 == Kind::Complex && e.uses_var(n)))
}

/// 複素数の名前によく使う文字 $z$・$w$・$\zeta$・$\omega$（番号つきも）
pub(crate) fn plane(n: &str) -> bool {
    matches!(n.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_'), "z" | "w" | "zeta" | "omega")
}

fn put(found: &mut Found, n: &str, kind: Kind, strength: u8) {
    if found.get(n).is_none_or(|f| strength < f.1) {
        found.insert(n.to_string(), (kind, strength));
    }
}

fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 名前 1 つの文
fn name(t: &str) -> Option<String> {
    match crate::parser::parse(t).ok()? {
        Expr::Var(n) => Some(n),
        _ => None,
    }
}

/// 所属の先の種類と、その種類の全部を動くか（$\mathbb C\setminus\{0\}$・$\mathbb Q$ は一部だけ）
fn home(set: &str) -> Option<(Kind, bool)> {
    let t = tight(set);
    let t = t.strip_prefix('(').and_then(|u| u.strip_suffix(')')).filter(|u| !u.contains([',', '('])).unwrap_or(&t);
    let base = t.split('∖').next().unwrap_or(t).trim_end_matches("^(×)").trim_end_matches("^(∗)");
    let whole = base == t;
    Some(match base {
        "ℂ" => (Kind::Complex, whole),
        "ℝ" | "[-∞,∞]" => (Kind::Real, whole),
        "ℚ" => (Kind::Real, false),
        "ℤ" => (Kind::Integer, whole),
        "ℕ" => (Kind::Natural, whole),
        b if b.starts_with("M_") || b.starts_with("{GL}_") || b.starts_with("{SL}_") => (Kind::Matrix, false),
        // 行列の空間 ℝ^(2×2)
        b if b.starts_with(['ℝ', 'ℂ']) && b.contains('×') && b.contains('^') => (Kind::Matrix, false),
        b if b.starts_with("ℝ^(") || b.starts_with("ℂ^(") || b.starts_with("ℝ×") || b.starts_with("ℂ×") => (Kind::Vector, false),
        b if b.len() == 1 && b.starts_with(|c: char| c.is_ascii_uppercase()) || b.starts_with("S_") || b.starts_with("ℤ/") => (Kind::Element, false),
        // 区間 [0,1]・(0,∞)
        b if b.starts_with(['[', '(']) && b.contains(',') && !b.contains('×') => (Kind::Real, false),
        _ => return None,
    })
}

/// 組の宣言 $(z,w)\in\mathbb C^2$・$(z,t)\in\mathbb C\times\mathbb R$ の、文字ごとの種類
fn tuple(head: &str, set: &str) -> Option<Vec<(String, Kind)>> {
    let head = tight(head);
    let names: Vec<String> = head.strip_prefix('(')?.strip_suffix(')')?.split(',').map(name).collect::<Option<_>>()?;
    let set = tight(set);
    let set = set.replace("[-∞,∞]", "ℝ");
    let fields: Vec<&str> = match set.split_once("^(") {
        Some((field, n)) => vec![field; n.strip_suffix(')')?.parse().ok().filter(|n| *n == names.len())?],
        None => set.split('×').collect(),
    };
    if names.len() < 2 || fields.len() != names.len() {
        return None;
    }
    names.into_iter().zip(fields).map(|(n, f)| home(f).filter(|h| h.1).map(|h| (n, h.0))).collect()
}

/// 文字が、種類の一部だけを動く（$z\in\mathbb C\setminus\{0\}$・$x\in[0,1]$・$n$ は素数）という印
const PART: &str = "∖:";

/// 文字が、種類の一部だけを動くか。全部の値から反例を探さない
pub(crate) fn partial(name: &str) -> bool {
    KINDS.with(|k| k.borrow().1.contains_key(&format!("{PART}{name}")))
}

fn settle(found: &mut Found, n: &str, (kind, whole): (Kind, bool)) {
    put(found, n, kind, 1);
    if !whole {
        put(found, &format!("{PART}{n}"), kind, 1);
    }
}

/// 文字の種類だけを言う行か（条件として読めなくても、漏らした条件ではない）
pub(crate) fn declares(line: &str) -> bool {
    let mut found = Found::new();
    declaration(line.trim(), &mut found) && !found.keys().any(|k| k.starts_with(PART))
}

/// 宣言の行 $a,b\in\mathbb C$・$z\in\mathbb C,\ n\in\mathbb N$・$(z,w)\in\mathbb C^2$・「$z,w$ は複素数」
fn declaration(line: &str, found: &mut Found) -> bool {
    // 画面が、どのまとまりの宣言かを頭に付けた行（declarations.ts）
    let line = line.strip_prefix("@declared(").and_then(|r| r.split_once(')')).map_or(line, |r| r.1.trim());
    if let Some((who, word)) = crate::declaration_rows::said(line) {
        let kind = match word.as_str() {
            "複素数" => (Kind::Complex, true),
            "虚数" | "純虚数" => (Kind::Complex, false),
            "実数" => (Kind::Real, true),
            "有理数" | "無理数" | "正の数" | "負の数" | "正の実数" | "負の実数" => (Kind::Real, false),
            "整数" => (Kind::Integer, true),
            "偶数" | "奇数" => (Kind::Integer, false),
            "自然数" | "正の整数" => (Kind::Natural, true),
            "素数" => (Kind::Natural, false),
            _ => return false,
        };
        let Some(list) = crate::declaration_rows::names(who) else { return false };
        list.iter().for_each(|n| settle(found, n, kind));
        return true;
    }
    if !line.contains('∈') || line.contains(['⇒', '⇔', '∀', '∃', '⦃', '∣', '@', '=']) && !line.contains("∖⦃0⦄") {
        return false;
    }
    let mut waiting: Vec<String> = Vec::new();
    for part in split(line, |c| c == ',') {
        let Some((head, set)) = part.split_once('∈') else {
            let Some(n) = name(part) else { return false };
            waiting.push(n);
            continue;
        };
        if let Some(all) = tuple(head, set).filter(|_| waiting.is_empty()) {
            all.into_iter().for_each(|(n, k)| settle(found, &n, (k, true)));
            continue;
        }
        let (Some(n), Some(kind)) = (name(head), home(set)) else { return false };
        waiting.push(n);
        waiting.drain(..).for_each(|n| settle(found, &n, kind));
    }
    true
}

/// 式の全部の節
fn each(e: &Expr, f: &dyn Fn(&Expr)) {
    let _ = e.rewrite(&|x| {
        f(x);
        None
    });
}

fn letters(e: &Expr) -> Vec<String> {
    let mut out = Vec::new();
    e.collect_vars(&mut out);
    out
}

/// 複素数の記号の中の文字。$\overline{zw}$ の中は、複素数の名前だけ（$\overline{az}$ の $a$ は実数かもしれない）
fn marked(e: &Expr) -> Vec<String> {
    let out = RefCell::new(Vec::new());
    each(e, &|x| {
        if let Expr::Call(Func::Conj | Func::Re | Func::Im | Func::Arg, v) = x {
            match &v[0] {
                Expr::Var(n) => out.borrow_mut().push(n.clone()),
                e => out.borrow_mut().extend(letters(e).into_iter().filter(|n| plane(n))),
            }
        }
    });
    out.into_inner()
}

/// 1 文字の多項式の係数（低い次数から）。多項式でなければ None
fn coefficients(e: &Expr, x: &str) -> Option<Vec<C>> {
    const MOST: usize = 40;
    let zip = |a: Vec<C>, b: Vec<C>, s: f64| (0..a.len().max(b.len())).map(|k| a.get(k).copied().unwrap_or_default() + b.get(k).copied().unwrap_or_default() * s).collect::<Vec<C>>();
    let times = |a: &[C], b: &[C]| {
        let mut out = vec![C::default(); a.len() + b.len() - 1];
        a.iter().enumerate().for_each(|(i, p)| b.iter().enumerate().for_each(|(j, q)| out[i + j] += p * q));
        out
    };
    Some(match e {
        Expr::Num(v) => vec![C::new(*v, 0.0)],
        Expr::Const(Constant::I) => vec![C::i()],
        Expr::Var(n) if n == x => vec![C::default(), C::new(1.0, 0.0)],
        Expr::Neg(a) => zip(Vec::new(), coefficients(a, x)?, -1.0),
        Expr::Bin(BinOp::Add, a, b) => zip(coefficients(a, x)?, coefficients(b, x)?, 1.0),
        Expr::Bin(BinOp::Sub, a, b) => zip(coefficients(a, x)?, coefficients(b, x)?, -1.0),
        Expr::Bin(BinOp::Mul, a, b) => times(&coefficients(a, x)?, &coefficients(b, x)?),
        Expr::Bin(BinOp::Div, a, b) => match coefficients(b, x)?.as_slice() {
            [d] if d.norm() > 0.0 => coefficients(a, x)?.iter().map(|c| c / d).collect(),
            _ => return None,
        },
        Expr::Bin(BinOp::Pow, a, k) => match **k {
            Expr::Num(k) if k >= 0.0 && k.fract() == 0.0 && k <= MOST as f64 => {
                let a = coefficients(a, x)?;
                (0..k as usize).try_fold(vec![C::new(1.0, 0.0)], |out, _| (out.len() + a.len() <= MOST + 2).then(|| times(&out, &a)))?
            }
            _ => return None,
        },
        _ => return None,
    })
}

/// 多項式に、実数でない解があるか（デュラン・ケルナー法）
fn unreal_root(mut p: Vec<C>) -> bool {
    while p.last().is_some_and(|c| c.norm() < 1e-14) {
        p.pop();
    }
    let n = p.len().saturating_sub(1);
    if n == 0 {
        return false;
    }
    let lead = p[n];
    let value = |x: C| p.iter().rev().fold(C::default(), |s, c| s * x + c / lead);
    let size = 1.0 + p.iter().map(|c| (c / lead).norm()).fold(0.0, f64::max);
    let mut at: Vec<C> = (0..n).map(|k| C::from_polar(size.min(4.0), 0.4 + std::f64::consts::TAU * k as f64 / n as f64)).collect();
    for _ in 0..200 {
        for k in 0..n {
            let below = (0..n).filter(|j| *j != k).fold(C::new(1.0, 0.0), |s, j| s * (at[k] - at[j]));
            if below.norm() > 1e-300 {
                let step = value(at[k]) / below;
                at[k] -= step;
            }
        }
    }
    // 重なった実数の解は、1e-5 ほど横にずれる
    at.iter().any(|x| x.im.abs() > 1e-3 * (1.0 + x.norm()))
}

/// 大きさと累乗根の行: $\lvert z\rvert=1$・$\lvert z\rvert=\lvert w\rvert$・$z^n=1$・$z^2+z+1=0$
fn sized(c: &Chain) -> Vec<String> {
    if c.rels.iter().any(|r| *r != Rel::Eq) || c.rels.is_empty() {
        return Vec::new();
    }
    let size = |e: &Expr| match e {
        Expr::Call(Func::Abs, v) => match &v[0] {
            Expr::Var(n) if plane(n) => Some(n.clone()),
            _ => None,
        },
        _ => None,
    };
    // |z| = … の相手は、数・実数の文字・ほかの大きさ
    let plain = |e: &Expr| size(e).is_some() || letters(e).iter().all(|n| !plane(n) && crate::equation::coord_index(n).is_none());
    if c.exprs.iter().any(|e| size(e).is_some()) && c.exprs.iter().all(plain) {
        return c.exprs.iter().filter_map(size).collect();
    }
    let [l, r] = c.exprs.as_slice() else { return Vec::new() };
    let difference = Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()));
    let mut names = letters(&difference);
    names.sort();
    names.dedup();
    match names.as_slice() {
        // zw=1・z=1/w: w は 3 次元までの座標にないので、z・w だけの等式は複素数の式
        [_, _, ..] if names.iter().all(|n| plane(n)) => names.clone(),
        [z] if plane(z) => coefficients(&difference, z).filter(|p| unreal_root(p.clone())).map(|_| vec![z.clone()]).unwrap_or_default(),
        // zⁿ = 1
        _ => match (l, r) {
            (Expr::Bin(BinOp::Pow, z, k), Expr::Num(_)) | (Expr::Num(_), Expr::Bin(BinOp::Pow, z, k)) => match (&**z, &**k) {
                (Expr::Var(z), Expr::Var(n)) if plane(z) && matches!(n.as_str(), "n" | "m" | "k" | "N") => vec![z.clone()],
                _ => Vec::new(),
            },
            _ => Vec::new(),
        },
    }
}

/// 値が実数と、形だけで分かる式（大きさ・実部など）
fn real_valued(e: &Expr) -> bool {
    match e {
        Expr::Num(_) | Expr::Call(Func::Abs | Func::Re | Func::Im | Func::Arg, _) => true,
        Expr::Const(c) => !matches!(c, Constant::I),
        Expr::Neg(a) => real_valued(a),
        Expr::Bin(BinOp::Pow, a, k) => real_valued(a) && matches!(**k, Expr::Num(v) if v.fract() == 0.0),
        Expr::Bin(_, a, b) => real_valued(a) && real_valued(b),
        _ => false,
    }
}

fn decide(src: &str, row: Option<&str>, params: &Params) -> Found {
    let mut found = Found::new();
    let lines: Vec<&str> = src.lines().map(str::trim).filter(|l| !l.is_empty() && row != Some(*l)).collect();
    // ほかの行が無ければ、決めるものも無い
    if lines.is_empty() {
        return found;
    }
    let names: Vec<String> = lines.iter().filter_map(|l| crate::parser::definition_head(l)).map(|h| h.0).collect();
    let mut equations: Vec<Chain> = Vec::new();
    for l in &lines {
        if declaration(l, &mut found) || l.contains(['⇒', '⇔', '∨', '¬', '⦃', '⟦', '∈', '∣', '…', ';', '→', '↦', '\'']) || l.contains("@forall") || l.contains("@exists") {
            continue;
        }
        for part in split(l, |c| c == ',' || c == '∧') {
            let Ok(all) = crate::parser::parse_system_with(part, &names) else { continue };
            equations.extend(all);
        }
    }
    let mut space = false;
    for c in &equations {
        let marks: Vec<String> = c.exprs.iter().flat_map(marked).collect();
        marks.iter().for_each(|n| put(&mut found, n, Kind::Complex, 2));
        // 関数を決める行 f(z)=… の z は、その行の中だけの文字
        let function = matches!(c.exprs.first(), Some(Expr::Apply { .. }));
        let all: Vec<String> = c.exprs.iter().flat_map(letters).collect();
        let sized_only = c.exprs.iter().all(|e| !crate::parser::uses_i(e)) && marks.is_empty();
        space |= !function && sized_only && all.iter().any(|n| plane(n)) && all.iter().any(|n| n == "x" || n == "y");
        // 大小の片側の文字は実数
        if !c.rels.contains(&Rel::Eq) && !c.rels.is_empty() {
            for e in &c.exprs {
                if let Expr::Var(n) = e {
                    put(&mut found, n, Kind::Real, 3);
                }
            }
            for (e, r) in c.exprs.windows(2).zip(&c.rels) {
                match (&e[0], r, &e[1]) {
                    (Expr::Var(n), Rel::Gt, Expr::Num(v)) | (Expr::Num(v), Rel::Lt, Expr::Var(n)) if *v >= 0.0 => put(&mut found, &format!("{POSITIVE}{n}"), Kind::Real, 3),
                    _ => {}
                }
            }
        }
    }
    if !space {
        for c in &equations {
            sized(c).iter().for_each(|n| put(&mut found, n, Kind::Complex, 4));
        }
    }
    // 名前を決めた行 z=1+2i・w=(z-1)/(z+1)。文字を通して伝わるので、変わらなくなるまで
    loop {
        let before = found.len();
        for c in &equations {
            let ([Expr::Var(n), e], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { continue };
            if e.uses_var(n) || matches!(n.as_str(), "x" | "y") || real_valued(e) {
                continue;
            }
            // Σ_{i=1}^n の i は番号で、虚数単位ではない
            let complex = crate::parser::uses_i(e) || letters(e).iter().any(|m| found.get(m).is_some_and(|f| f.0 == Kind::Complex));
            if complex && !found.contains_key(n) {
                put(&mut found, n, Kind::Complex, 2);
            }
        }
        if found.len() == before {
            break;
        }
    }
    found.retain(|n, _| !params.contains_key(n));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(src: &str, n: &str) -> Option<Kind> {
        decide(src, None, &Params::new()).get(n).map(|f| f.0)
    }

    #[test]
    fn rows_that_fix_a_kind() {
        for (src, n, want) in [
            ("z∈ℂ", "z", Some(Kind::Complex)),
            ("a,b∈ℂ", "a", Some(Kind::Complex)),
            ("z∈ℂ, n∈ℕ", "n", Some(Kind::Natural)),
            ("z は複素数", "z", Some(Kind::Complex)),
            ("z は実数", "z", Some(Kind::Real)),
            ("x∈ℤ", "x", Some(Kind::Integer)),
            ("conj(z) =-z", "z", Some(Kind::Complex)),
            ("Re z= Im z", "z", Some(Kind::Complex)),
            ("Re s>1", "s", Some(Kind::Complex)),
            ("abs(z)=1", "z", Some(Kind::Complex)),
            ("abs(z)= abs(w)", "w", Some(Kind::Complex)),
            ("z^(n)=1", "z", Some(Kind::Complex)),
            ("z^(3)=1", "z", Some(Kind::Complex)),
            ("z^(2)+z+1=0", "z", Some(Kind::Complex)),
            ("zw=1", "z", Some(Kind::Complex)),
            ("z=1+2i", "z", Some(Kind::Complex)),
            ("z=x+iy", "z", Some(Kind::Complex)),
            ("z=e^(i theta)\nw=((z-1)/(z+1))", "w", Some(Kind::Complex)),
            ("w=((z-1)/(z+1))\nabs(z)=1", "w", Some(Kind::Complex)),
            ("z∈ℂ\nr= abs(z)", "r", None),
            ("A∈M_(2)(ℝ)", "A", Some(Kind::Matrix)),
            ("v∈ℝ^(3)", "v", Some(Kind::Vector)),
            ("(z,w)∈ℂ^(2)", "w", Some(Kind::Complex)),
            ("(z,t)∈ℂ×ℝ", "t", Some(Kind::Real)),
            ("@declared(1)z∈ℂ", "z", Some(Kind::Complex)),
            ("z∈ℂ∖⦃0⦄", "z", Some(Kind::Complex)),
            ("z∈ℂ∖⦃0⦄", "∖:z", Some(Kind::Complex)),
            ("x∈[0,1]", "∖:x", Some(Kind::Real)),
            ("p は素数", "∖:p", Some(Kind::Natural)),
            ("z∈ℂ", "∖:z", None),
        ] {
            assert_eq!(kind(src, n), want, "{src} の {n}");
        }
    }

    #[test]
    fn a_coordinate_stays_a_coordinate() {
        for (src, n, want) in [
            ("z=x^(2)+y^(2)", "z", None),
            ("x^(2)+y^(2)+z^(2)=1", "z", None),
            ("z>0", "z", Some(Kind::Real)),
            ("abs(z)<1", "z", None),
            // 空間の行があれば、|z|=1 は 2 枚の平面
            ("x^(2)+y^(2)+z^(2)=4\n abs(z)=1", "z", None),
            ("z^(2)=4", "z", None),
            ("x+y+z+w=1\nzw=1", "z", None),
            ("z^(2)-3z+2=0", "z", None),
            ("w=x^(2)+y^(2)+z^(2)", "w", None),
            ("f(z)=z^(2)+i", "z", None),
            ("z∈ℝ\n abs(z)=1", "z", Some(Kind::Real)),
        ] {
            assert_eq!(kind(src, n), want, "{src} の {n}");
        }
    }
}
