//! 複素数の円板・円の上の最大・最小 $\max_{\lvert z\rvert\le1}\lvert e^z\rvert$・$\min_{\lvert z\rvert=1}\lvert z-2\rvert$・$\max_{\lvert z\rvert\le1}\operatorname{Im}z^2$。
//!
//! 条件の $\lvert z\rvert$ と、中身の $\lvert\cdot\rvert$・$\operatorname{Re}$・$\operatorname{Im}$ にだけ出る $z$・$w$・$\zeta$ は複素数（前は実数だけを動かして、$\max\lvert\sin z\rvert=\sin1$ と答えた）。
//!
//! 正確な値になる形:
//!
//! - 1 次式 $\lvert kz+c\rvert$: 中心までの距離に半径を足し引きする
//! - $G(\omega t)$（$\lvert\omega\rvert=1$）の係数が、共通の向きを除いてどれも 0 以上: $\lvert G(z)\rvert\le\sum\lvert a_n\rvert r^n=\lvert G(\omega r)\rvert$ なので、その値が最大。
//!   $e^z$ は $\omega=1$、$\sin z$・$\cos z$ は $\omega=i$（$\sinh r$・$\cosh r$）。$\min\lvert e^u\rvert=\frac1{\max\lvert e^{-u}\rvert}$
//! - $\omega r$ のどれかで $G=0$ なら、$\min\lvert G\rvert=0$
//!
//! ほかは $z=p+iq$ と置いて、2 つの実数を動かす（値は近似）

use super::{Read, Sheet};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::views::set_of_sets::{matching, outside};
use num_complex::Complex64;

const HEADS: [&str; 4] = ["@max(", "@min(", "@sup(", "@inf("];
const LETTERS: [&str; 3] = ["z", "w", "zeta"];

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !HEADS.iter().any(|h| line.contains(h)) {
        return Ok(None);
    }
    let mut out = line.to_string();
    let mut from = 0;
    let mut changed = false;
    while let Some((at, head)) = HEADS.iter().filter_map(|h| Some((out[from..].find(h)? + from, *h))).min() {
        from = at + head.len();
        let Some(end) = matching(&out[from - 1..]).map(|e| e + from - 1) else { continue };
        let Some((new, stop, note)) = one(&out, head, from, end, sheet)? else { continue };
        out.replace_range(at..stop, &new);
        from = at + new.len();
        changed = true;
        notes.push(note);
    }
    Ok(changed.then_some(out))
}

/// 条件の円: 中心・半径（文）と、円周だけか
struct Disc {
    center: Expr,
    radius: Expr,
    rim: bool,
}

/// 頭 1 つの、直した文・終わりの位置・注
fn one(line: &str, head: &str, open: usize, close: usize, sheet: &Sheet) -> Result<Option<(String, usize, String)>, String> {
    let Some(found) = place(line, head, open, close, sheet) else { return Ok(None) };
    if let Some(f) = super::unsettled::inside(&found.body, line, sheet) {
        return Err(format!("{f} がまだ決まっていないので、最大・最小を求められません（{f}({}) = … の行を足してください）", crate::expand::screen_name(&found.name)));
    }
    // 分母が 0 になる点が条件に入れば、値に限りが無い
    if let (Some(d), Some(g)) = (disc(&found.cond, &found.name, true, sheet), parse(&found.body, sheet)) {
        if pole(&g, &d) {
            return Err(format!("条件の中に、分母が 0 になる {} があるので、値に限りがありません（最大・最小は無い）", crate::expand::screen_name(&found.name)));
        }
    }
    Ok(Some((found.text, found.stop, found.note)))
}

/// 直した所
struct Found {
    text: String,
    stop: usize,
    note: String,
    name: String,
    cond: String,
    body: String,
}

/// 割り算の分母のどれかが、円板（円）の中で 0 になるか（格子から、近い所を詰める）
fn pole(e: &Expr, disc: &Disc) -> bool {
    let (Some(c), Some(r)) = (value(&disc.center), value(&disc.radius)) else { return false };
    let mut below: Vec<Expr> = Vec::new();
    fn walk(e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::Neg(a) => walk(a, out),
            Expr::Bin(op, a, b) => {
                walk(a, out);
                walk(b, out);
                if *op == BinOp::Div {
                    out.push((**b).clone());
                }
            }
            Expr::Call(_, v) => v.iter().for_each(|a| walk(a, out)),
            _ => {}
        }
    }
    walk(e, &mut below);
    below.iter().any(|d| {
        let size = |rho: f64, t: f64| at(d, Some(c + Complex64::from_polar(rho * r.re, t))).map_or(f64::INFINITY, |v| v.norm());
        let radii: Vec<f64> = if disc.rim { vec![1.0] } else { (0..=24).map(|k| f64::from(k) / 24.0).collect() };
        let start = radii.iter().flat_map(|rho| (0..96).map(move |k| (*rho, f64::from(k) * std::f64::consts::TAU / 96.0))).min_by(|a, b| size(a.0, a.1).total_cmp(&size(b.0, b.1)));
        let Some((mut rho, mut t)) = start else { return false };
        let (mut step, mut best) = (0.05, size(rho, t));
        while step > 1e-12 {
            let near = [(rho + step, t), (rho - step, t), (rho, t + step), (rho, t - step)].into_iter().filter(|p| if disc.rim { p.0 == 1.0 } else { (0.0..=1.0).contains(&p.0) });
            match near.map(|p| (size(p.0, p.1), p)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|n| n.0 < best) {
                Some((v, p)) => (best, rho, t) = (v, p.0, p.1),
                None => step *= 0.5,
            }
        }
        best < 1e-9
    })
}

fn place(line: &str, head: &str, open: usize, close: usize, sheet: &Sheet) -> Option<Found> {
    let (var, cond) = line[open..close].split_once(';')?;
    let var = var.trim();
    let name = var.trim_matches(['{', '}']);
    let real = ["ℝ", "ℤ", "ℕ", "ℚ"].iter().any(|s| cond.contains(&format!("∈{s}")));
    if !LETTERS.contains(&name) || sheet.params.contains_key(name) || real {
        return None;
    }
    let said = [format!("{var}∈ℂ,"), format!("{var}∈ℂ ,"), format!("{var}∈ℂ∧")].iter().find_map(|t| cond.trim().strip_prefix(t.as_str()).map(str::to_string));
    let cond = said.as_deref().unwrap_or(cond).trim();
    // 中身は、囲む括弧か関係の記号まで
    let rest = &line[close + 1..];
    let stop = outside(rest, |c| "=≠<>≤≥∧∨⇒⇔,;∣".contains(c)).first().map_or(rest.len(), |p| p.0);
    let mut depth = 0i32;
    let stop = rest[..stop].char_indices().find(|(_, c)| {
        depth += i32::from("([⦃⟦{".contains(*c)) - i32::from(")]⦄⟧}".contains(*c));
        depth < 0
    }).map_or(stop, |p| p.0);
    let body = rest[..stop].trim();
    let uses = |t: &str, n: &str| crate::generic::uses(t, n);
    if !uses(cond, name) || !uses(body, name) || ["x", "y"].iter().any(|n| uses(cond, n) || uses(body, n)) {
        return None;
    }
    // z を裸で比べた条件 0≤z≤1 は実数
    let hidden = |t: &str| t.replace(&format!("abs({var})"), "1");
    let bare = |t: &str| crate::generic::Scan::new(t).is_none_or(|s| s.uses(name).any(|k| s.around(k).is_empty()));
    let closed = ["abs(", "Re", "Im", "arg("].iter().any(|w| body.contains(w));
    // 中身も条件も |z| だけなら、実数の半径を動かしても同じ
    let radial = |t: &str| {
        let only = |e: Expr| !e.rewrite(&|x| matches!(x, Expr::Call(Func::Abs, v) if matches!(v.as_slice(), [Expr::Var(n)] if n == name)).then(|| Expr::Num(1.0))).uses_var(name);
        !uses(&hidden(t), name) || parse(t, sheet).is_some_and(only)
    };
    let round = radial(body) && !uses(&hidden(cond), name);
    if !(cond.contains("abs(") || said.is_some()) || bare(cond) || !closed || round {
        return None;
    }
    let after = close + 1 + stop;
    let up = matches!(head, "@max(" | "@sup(");
    let bound = matches!(head, "@sup(" | "@inf(");
    let own = |new: String, note: &str| Some(Found { text: new, stop: after, note: format!("{} は複素数として動かしました{note}", crate::expand::screen_name(name)), name: name.into(), cond: cond.into(), body: body.into() });
    if let Some((v, why)) = exact(body, cond, name, up, bound, sheet) {
        return own(format!(" ({v})"), &format!("。{why}"));
    }
    // z = p + iq
    let taken = |n: &str| uses(line, n) || sheet.params.contains_key(n) || sheet.lines.iter().any(|l| super::laws::left_name(l).as_deref() == Some(n));
    let mut free = ["p", "q", "u", "v", "s", "a", "b"].into_iter().filter(|n| !taken(n));
    let (p, q) = (free.next()?, free.next()?);
    // 円の中心を原点に移す（向きを分けて探す道は、原点から見る）
    if let Some(d) = disc(cond, name, bound, sheet).filter(|d| value(&d.center).is_some_and(|c| c.norm() > 0.0)) {
        let sign = if d.rim { "=" } else { "<=" };
        let moved = super::index_sets::put(body, name, &format!("({}+{p}+i{q})", text(&d.center)?))?;
        return own(format!("{head}{p},{q}; abs({p}+i{q}){sign}{}) {moved}", text(&d.radius)?), "");
    }
    let put = |t: &str| super::index_sets::put(t, name, &format!("({p}+i{q})"));
    own(format!("{head}{p},{q}; {}) {}", put(cond)?, put(body)?), "")
}

fn parse(text: &str, sheet: &Sheet) -> Option<Expr> {
    let names: Vec<String> = sheet.functions().keys().cloned().collect();
    let e = crate::parser::parse_with(text, &names).ok()?;
    opened(&e, sheet, &names, 0)
}

/// 決めた関数を開いた式
fn opened(e: &Expr, sheet: &Sheet, names: &[String], depth: usize) -> Option<Expr> {
    let missing = std::cell::Cell::new(depth > 6);
    let out = e.rewrite(&|x| {
        let Expr::Apply { name, primes: 0, args } = x else { return None };
        let made = (|| {
            let (own, body) = sheet.functions().get(name)?;
            (own.len() == 1 && args.len() == 1 && depth <= 6).then_some(())?;
            let arg = opened(&args[0], sheet, names, depth + 1)?;
            let body = opened(&crate::parser::parse_with(body, names).ok()?, sheet, names, depth + 1)?;
            Some(body.substitute(&|n| (n == own[0]).then(|| arg.clone())))
        })();
        missing.set(missing.get() || made.is_none());
        made.or_else(|| Some(x.clone()))
    });
    (!missing.get()).then_some(out)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 条件 `abs(z-c)<=r`
fn disc(cond: &str, z: &str, bound: bool, sheet: &Sheet) -> Option<Disc> {
    let marks = outside(cond, |c| "=≠<>≤≥,∧∨".contains(c));
    let (at, _) = *marks.first()?;
    let rim = cond[at..].starts_with('=');
    let (len, open) = if cond[at..].starts_with("<=") { (2, false) } else if rim { (1, false) } else if cond[at..].starts_with('<') { (1, true) } else { return None };
    // 開いた円板では、最大・最小はとらない
    if open && !bound || marks.len() > if len == 2 { 2 } else { 1 } {
        return None;
    }
    let Expr::Call(Func::Abs, v) = parse(&cond[..at], sheet)? else { return None };
    let (k, c) = linear(v.first()?, z)?;
    (k == Expr::Num(1.0)).then_some(())?;
    let radius = parse(&cond[at + len..], sheet)?;
    (value(&radius)?.re > 0.0).then_some(())?;
    Some(Disc { center: Expr::Neg(Box::new(c)), radius, rim })
}

/// $kz+c$ の k と c
fn linear(e: &Expr, z: &str) -> Option<(Expr, Expr)> {
    let zero = || Expr::Num(0.0);
    if !e.uses_var(z) {
        return Some((zero(), e.clone()));
    }
    let none = |k: &Expr| *k == Expr::Num(0.0);
    match e {
        Expr::Var(_) => Some((Expr::Num(1.0), zero())),
        Expr::Neg(a) => linear(a, z).map(|(k, c)| (Expr::Neg(Box::new(k)), Expr::Neg(Box::new(c)))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((k, c), (l, d)) = (linear(a, z)?, linear(b, z)?);
            let slope = if none(&l) { k } else { bin(*op, k, l) };
            Some((slope, if none(&d) { c } else { bin(*op, c, d) }))
        }
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(z) => linear(b, z).map(|(k, c)| (bin(BinOp::Mul, (**a).clone(), k), bin(BinOp::Mul, (**a).clone(), c))),
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) if !b.uses_var(z) => linear(a, z).map(|(k, c)| (bin(*op, k, (**b).clone()), bin(*op, c, (**b).clone()))),
        _ => None,
    }
}

/// $kz^n+c$（$n\ge2$）の n と、$kz+c$
fn power(g: &Expr, z: &str) -> Option<(f64, Expr)> {
    let degree = std::cell::Cell::new(0.0);
    let bare = std::cell::Cell::new(0);
    let inner = g.rewrite(&|e| match e {
        Expr::Bin(BinOp::Pow, a, n) if matches!(&**a, Expr::Var(v) if v == z) => {
            let Expr::Num(n) = **n else { return None };
            if degree.get() != 0.0 && degree.get() != n {
                bare.set(bare.get() + 1);
            }
            degree.set(n);
            Some((**a).clone())
        }
        Expr::Var(v) if v == z => {
            bare.set(bare.get() + 1);
            None
        }
        _ => None,
    });
    let n = degree.get();
    (n >= 2.0 && n.fract() == 0.0 && bare.get() == 0 && linear(&inner, z).is_some()).then_some((n, inner))
}

/// 数だけの式の値
fn value(e: &Expr) -> Option<Complex64> {
    at(e, None)
}

/// 文字に `z` を入れた値
fn at(e: &Expr, z: Option<Complex64>) -> Option<Complex64> {
    let go = |e: &Expr| at(e, z);
    let v = match e {
        Expr::Num(v) => Complex64::new(*v, 0.0),
        Expr::Const(Constant::I) => Complex64::i(),
        Expr::Const(Constant::E) => std::f64::consts::E.into(),
        Expr::Const(Constant::Pi) => std::f64::consts::PI.into(),
        Expr::Var(_) => z?,
        Expr::Neg(a) => -go(a)?,
        Expr::Bin(op, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                BinOp::Pow if b.im == 0.0 && b.re.fract() == 0.0 && b.re.abs() < 64.0 => a.powi(b.re as i32),
                BinOp::Pow => a.powc(b),
            }
        }
        Expr::Call(f, v) => {
            let [a] = v.as_slice() else { return None };
            let a = go(a)?;
            match f {
                Func::Sin => a.sin(),
                Func::Cos => a.cos(),
                Func::Tan => a.tan(),
                Func::Sinh => a.sinh(),
                Func::Cosh => a.cosh(),
                Func::Exp => a.exp(),
                Func::Sqrt => a.sqrt(),
                Func::Abs => a.norm().into(),
                _ => return None,
            }
        }
        _ => return None,
    };
    v.is_finite().then_some(v)
}

/// 計算エンジンの文（読めない形なら None）
fn text(e: &Expr) -> Option<String> {
    Some(match e {
        Expr::Num(v) => format!("({v})"),
        Expr::Var(n) => format!("({})", crate::views::written(n)),
        Expr::Const(Constant::I) => "(i)".into(),
        Expr::Const(Constant::E) => "(e)".into(),
        Expr::Const(Constant::Pi) => "(pi)".into(),
        Expr::Neg(a) => format!("(-{})", text(a)?),
        Expr::Bin(op, a, b) => {
            let (a, b) = (text(a)?, text(b)?);
            match op {
                BinOp::Add => format!("({a}+{b})"),
                BinOp::Sub => format!("({a}-{b})"),
                BinOp::Mul => format!("({a}*{b})"),
                BinOp::Div => format!("({a}/{b})"),
                BinOp::Pow => format!("({a}^{b})"),
            }
        }
        Expr::Call(f, v) => {
            let [a] = v.as_slice() else { return None };
            let name = match f {
                Func::Sin => "sin",
                Func::Cos => "cos",
                Func::Tan => "tan",
                Func::Sinh => "sinh",
                Func::Cosh => "cosh",
                Func::Exp => "exp",
                Func::Sqrt => "sqrt",
                Func::Abs => "abs",
                _ => return None,
            };
            format!("({name}({}))", text(a)?)
        }
        _ => return None,
    })
}

/// 円の上の値が、決まった向き×（0 以上の係数の級数）になる式の、向きと、$r$ での級数の値（式と小数）
struct Aligned {
    /// 1 周を [`TURN`] に分けた向き
    turn: u16,
    sum: Expr,
    size: f64,
    /// 文字を含むか
    moving: bool,
}

/// 向きの単位（$z^2$・$z^3$・$z^4$ の向きをそろえる点も選べるように）
const TURN: u16 = 48;
const BACK: u16 = TURN / 2;
const UP: u16 = TURN / 4;
const DOWN: u16 = 3 * TURN / 4;

struct Way<'a> {
    disc: &'a Disc,
    omega: u16,
}

impl Way<'_> {
    fn join(a: Aligned, b: Aligned) -> Option<Aligned> {
        if a.size == 0.0 {
            return Some(b);
        }
        if b.size == 0.0 {
            return Some(a);
        }
        if a.turn == b.turn {
            return Some(Aligned { turn: a.turn, sum: bin(BinOp::Add, a.sum, b.sum), size: a.size + b.size, moving: a.moving || b.moving });
        }
        // 反対向きの数どうしは、引いた数
        if a.moving || b.moving || (a.turn + BACK) % TURN != b.turn {
            return None;
        }
        if (a.size - b.size).abs() < 1e-9 {
            // ちょうど打ち消し合うときだけ 0
            let same = crate::belongs::equal(&a.sum, &b.sum, &crate::eval::Params::new()) == Some(true);
            return same.then_some(Aligned { turn: 0, sum: Expr::Num(0.0), size: 0.0, moving: false });
        }
        let (big, small) = if a.size > b.size { (a, b) } else { (b, a) };
        Some(Aligned { turn: big.turn, size: big.size - small.size, sum: bin(BinOp::Sub, big.sum, small.sum), moving: false })
    }

    fn turned(a: Aligned, by: u16) -> Aligned {
        Aligned { turn: (a.turn + by) % TURN, ..a }
    }

    /// 和の、数の項と文字の項
    fn parts(&self, e: &Expr, sign: u16) -> Option<(Aligned, Aligned)> {
        let zero = || Aligned { turn: 0, sum: Expr::Num(0.0), size: 0.0, moving: false };
        match e {
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let ((c, m), (d, n)) = (self.parts(a, sign)?, self.parts(b, if *op == BinOp::Add { sign } else { sign + BACK })?);
                Some((Self::join(c, d)?, Self::join(m, n)?))
            }
            Expr::Neg(a) => self.parts(a, sign + BACK),
            // z = 中心 + ωt
            Expr::Var(_) => {
                let c = self.read(&self.disc.center).unwrap_or_else(zero);
                let move_ = Aligned { turn: self.omega, sum: self.disc.radius.clone(), size: value(&self.disc.radius)?.re, moving: true };
                (value(&self.disc.center)?.norm() < 1e-300 || c.size > 0.0).then(|| (Self::turned(c, sign), Self::turned(move_, sign)))
            }
            e => {
                let a = Self::turned(self.read(e)?, sign);
                if !a.moving {
                    return Some((a, zero()));
                }
                // 係数の向きがそろっているので、定数項（半径 0 の値）と残りに分けてよい
                let still = Disc { center: self.disc.center.clone(), radius: Expr::Num(0.0), rim: self.disc.rim };
                let c = Self::turned(Way { disc: &still, omega: self.omega }.read(e)?, sign);
                if c.size == 0.0 {
                    return Some((zero(), a));
                }
                (c.turn == a.turn).then(|| {
                    let rest = Aligned { turn: a.turn, sum: bin(BinOp::Sub, a.sum, c.sum.clone()), size: a.size - c.size, moving: true };
                    (Aligned { moving: false, ..c }, rest)
                })
            }
        }
    }

    fn read(&self, e: &Expr) -> Option<Aligned> {
        let still = |turn: u16, e: &Expr, size: f64| Aligned { turn, sum: e.clone(), size, moving: false };
        Some(match e {
            Expr::Num(v) if *v < 0.0 => still(BACK, &Expr::Num(-v), -v),
            Expr::Num(v) => still(0, e, *v),
            Expr::Const(Constant::I) => still(UP, &Expr::Num(1.0), 1.0),
            Expr::Const(_) => still(0, e, value(e)?.re),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let turn = if *op == BinOp::Add { 0 } else { BACK };
                let plain = self.read(a).zip(self.read(b)).and_then(|(a, b)| Self::join(a, Self::turned(b, turn)));
                match plain {
                    Some(a) => a,
                    None => {
                        let (c, m) = self.parts(e, 0)?;
                        Self::join(c, m)?
                    }
                }
            }
            Expr::Var(_) | Expr::Neg(_) => {
                let (c, m) = self.parts(e, 0)?;
                Self::join(c, m)?
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.read(a)?, self.read(b)?);
                Aligned { turn: (a.turn + b.turn) % TURN, sum: bin(BinOp::Mul, a.sum, b.sum), size: a.size * b.size, moving: a.moving || b.moving }
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let a = self.read(a)?;
                // 1/(c − u) は等比級数
                let (c, m) = self.parts(b, 0)?;
                if m.size > 0.0 && ((c.turn + BACK) % TURN != m.turn || c.size <= m.size * (1.0 + 1e-9)) || c.size == 0.0 {
                    return None;
                }
                let below = if m.size > 0.0 { bin(BinOp::Sub, c.sum, m.sum) } else { c.sum };
                Aligned { turn: (a.turn + TURN - c.turn) % TURN, sum: bin(BinOp::Div, a.sum, below), size: a.size / (c.size - m.size), moving: a.moving || m.moving }
            }
            Expr::Bin(BinOp::Pow, a, n) if matches!(**a, Expr::Const(Constant::E)) => return self.exp(n),
            Expr::Bin(BinOp::Pow, a, n) => {
                let Expr::Num(k) = **n else { return None };
                if k.fract() != 0.0 || !(0.0..=64.0).contains(&k) {
                    return None;
                }
                let a = self.read(a)?;
                Aligned { turn: ((u32::from(a.turn) * k as u32) % u32::from(TURN)) as u16, sum: bin(BinOp::Pow, a.sum, Expr::Num(k)), size: a.size.powi(k as i32), moving: a.moving }
            }
            Expr::Call(Func::Exp, v) => return self.exp(v.first()?),
            Expr::Call(f, v) if v.len() == 1 => {
                let a = self.read(&v[0])?;
                let (turn, g) = match (f, a.turn) {
                    (Func::Sin, UP | DOWN) | (Func::Sinh, 0 | BACK) => (a.turn, Func::Sinh),
                    (Func::Cos, UP | DOWN) | (Func::Cosh, 0 | BACK) => (0, Func::Cosh),
                    (Func::Tan, 0 | BACK) if a.size < 1.57 => (a.turn, Func::Tan),
                    (Func::Sqrt, 0) if !a.moving => (0, Func::Sqrt),
                    // 動かない数の sin 1 など
                    _ if !a.moving => {
                        let v = value(e).filter(|v| v.im == 0.0 && v.re != 0.0)?;
                        return Some(if v.re > 0.0 { still(0, e, v.re) } else { still(BACK, &Expr::Neg(Box::new(e.clone())), -v.re) });
                    }
                    _ => return None,
                };
                let sum = Expr::Call(g, vec![a.sum]);
                let size = value(&sum)?.re;
                Aligned { turn, sum, size, moving: a.moving }
            }
            _ => return None,
        })
    }

    fn exp(&self, u: &Expr) -> Option<Aligned> {
        let (c, m) = self.parts(u, 0)?;
        // 数の項は実数、文字の項は係数が 0 以上
        if m.size > 0.0 && m.turn != 0 || c.size > 0.0 && c.turn % BACK != 0 {
            return None;
        }
        let up = match (c.size > 0.0, m.size > 0.0, c.turn) {
            (false, _, _) => m.sum,
            (true, false, 0) => c.sum,
            (true, false, _) => Expr::Neg(Box::new(c.sum)),
            (true, true, 0) => bin(BinOp::Add, c.sum, m.sum),
            (true, true, _) => bin(BinOp::Sub, m.sum, c.sum),
        };
        let sum = bin(BinOp::Pow, Expr::Const(Constant::E), up);
        let size = value(&sum)?.re;
        Some(Aligned { turn: 0, sum, size, moving: m.moving })
    }
}

/// 正確な値の文と、そのわけ
fn exact(body: &str, cond: &str, z: &str, up: bool, bound: bool, sheet: &Sheet) -> Option<(String, &'static str)> {
    let disc = disc(cond, z, bound, sheet)?;
    let whole = parse(body, sheet)?;
    // |G|² は |G| と同じ点で最大
    if let Expr::Bin(BinOp::Pow, a, n) = &whole {
        if matches!((&**a, &**n), (Expr::Call(Func::Abs, _), Expr::Num(k)) if *k > 0.0) {
            let (v, why) = value_of(a, z, &disc, up)?;
            return Some((format!("({v}^({}))", text(n)?), why));
        }
    }
    value_of(&whole, z, &disc, up)
}

fn value_of(body: &Expr, z: &str, disc: &Disc, up: bool) -> Option<(String, &'static str)> {
    let Expr::Call(f, v) = body else { return None };
    let [g] = v.as_slice() else { return None };
    if g.uses_var("x") || !matches!(f, Func::Abs | Func::Re | Func::Im) {
        return None;
    }
    let turn = Expr::Const(Constant::I);
    let way = |omega: u16| Way { disc, omega };
    // kz^n + c は、0 が中心の円の上では、半径 r^n の円を動く 1 次式
    if let (Func::Abs, Some((n, inner))) = (f, power(g, z)) {
        if value(&disc.center)?.norm() == 0.0 {
            let wide = Disc { center: Expr::Num(0.0), radius: bin(BinOp::Pow, disc.radius.clone(), Expr::Num(n)), rim: disc.rim };
            return value_of(&Expr::Call(Func::Abs, vec![inner]), z, &wide, up);
        }
    }
    // |kz + c|: 点 −c/k までの距離
    if let (Func::Abs, Some((k, c))) = (f, linear(g, z)) {
        let size = |e: Expr| Expr::Call(Func::Abs, vec![e]);
        let far = size(bin(BinOp::Add, bin(BinOp::Mul, k.clone(), disc.center.clone()), c));
        let near = bin(BinOp::Mul, size(k), disc.radius.clone());
        let e = if up {
            bin(BinOp::Add, far, near)
        } else {
            let (d, r) = (value(&far)?.re, value(&near)?.re);
            // 境目の近くは、差の大きさのまま（ちょうど同じなら 0）
            if (d - r).abs() < 1e-9 {
                size(bin(BinOp::Sub, far, near))
            } else if d > r {
                bin(BinOp::Sub, far, near)
            } else if disc.rim {
                bin(BinOp::Sub, near, far)
            } else {
                Expr::Num(0.0)
            }
        };
        return Some((text(&e)?, "円の中心からの距離に、半径を足し引きした値です"));
    }
    const SERIES: &str = "中身の級数の、係数の絶対値の和が上限で、その値をとる点があります";
    let sum = |g: &Expr, wanted: Option<u16>| (0..TURN).find_map(|w| way(w).read(g).filter(|a| a.moving && wanted.is_none_or(|t| t == a.turn)));
    // 数を割った |c/G| は、|G| の最小（最大）から
    let ratio = || -> Option<(String, &'static str)> {
        let Expr::Bin(BinOp::Div, c, d) = g else { return None };
        if c.uses_var(z) || !d.uses_var(z) {
            return None;
        }
        let (v, _) = value_of(&Expr::Call(Func::Abs, vec![(**d).clone()]), z, disc, !up)?;
        // 0 で割らないか
        let near = value(&crate::parser::parse(&v).ok()?)?.re;
        let above = text(&Expr::Call(Func::Abs, vec![(**c).clone()]))?;
        (near > 1e-9).then(|| (format!("({above}/{v})"), "分母の絶対値の最小・最大から求めました"))
    };
    match (f, up) {
        (Func::Abs, true) => sum(g, None).and_then(|a| Some((text(&a.sum)?, SERIES))).or_else(ratio),
        (Func::Abs, false) if matches!(g, Expr::Bin(BinOp::Div, c, _) if !c.uses_var(z)) => ratio(),
        (Func::Abs, false) => {
            // |e^u| の最小
            let power = match g {
                Expr::Bin(BinOp::Pow, a, u) if matches!(**a, Expr::Const(Constant::E)) => Some((**u).clone()),
                Expr::Call(Func::Exp, v) => v.first().cloned(),
                _ => None,
            };
            if let Some(u) = power {
                let a = (0..TURN).find_map(|w| way(w).exp(&Expr::Neg(Box::new(u.clone()))))?;
                return Some((text(&bin(BinOp::Div, Expr::Num(1.0), a.sum))?, "1/|e^u| = |e^(−u)| の最大から求めました"));
            }
            // 円を等分した点のどれかで 0
            let (c, r) = (value(&disc.center)?, value(&disc.radius)?);
            let k = (0..i32::from(TURN)).find(|k| at(g, Some(c + r * Complex64::from_polar(1.0, std::f64::consts::TAU * f64::from(*k) / f64::from(TURN)))).is_some_and(|v| v.norm() < 1e-12))?;
            let point = bin(BinOp::Add, disc.center.clone(), bin(BinOp::Mul, disc.radius.clone(), bin(BinOp::Pow, Expr::Const(Constant::E), bin(BinOp::Div, bin(BinOp::Mul, bin(BinOp::Mul, Expr::Num(f64::from(k)), Expr::Const(Constant::Pi)), turn), Expr::Num(f64::from(TURN / 2))))));
            let there = Expr::Call(Func::Abs, vec![g.substitute(&|n| (n == z).then(|| point.clone()))]);
            Some((text(&there)?, "0 になる点があります"))
        }
        (Func::Re, up) => {
            let a = sum(g, Some(if up { 0 } else { BACK }))?;
            Some((text(&if up { a.sum } else { Expr::Neg(Box::new(a.sum)) })?, SERIES))
        }
        (_, up) => {
            let a = sum(g, Some(if up { UP } else { DOWN }))?;
            Some((text(&if up { a.sum } else { Expr::Neg(Box::new(a.sum)) })?, SERIES))
        }
    }
}
