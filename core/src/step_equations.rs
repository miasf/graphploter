//! 連立の行の中の、床・天井・四捨五入・符号・余りの等式（`equation.rs` の `system` から）。
//!
//! $\lfloor x\rfloor=1$ の解は線でなく帯 $1\le x<2$ で、左辺 − 右辺の符号の変わり目を探す道では見つからない。1 次式の掃き出しに渡すと、
//! 微分が 0 なので「矛盾しています」になる。数との等式なら、先に同じ意味の不等式・等式に開く:
//!
//! | 等式 | 開いた形 |
//! |---|---|
//! | $\lfloor u\rfloor=n$ | $n\le u<n+1$ |
//! | $\lceil u\rceil=n$ | $n-1<u\le n$ |
//! | $\operatorname{sgn}u=1$・$0$・$-1$ | $u>0$・$u=0$・$u<0$ |
//! | $u\bmod m=c$ が同じ文字に 2 本以上 | 全部に入る等差の並び 1 本（中国の剰余定理。無ければ解なし） |
//!
//! 右辺の数が整数でない床などは解が無い。同じ文字の床・天井が 2 本以上あれば、区間の共通部分（$\lfloor x\rfloor=1,\ \lfloor3x\rfloor=4$ は
//! $\frac43\le x<\frac53$）を注に書き、共通部分が無ければ解なし

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Rel};

type Relation = (Expr, Rel, Expr);

const NONE: &str = "解がありません";

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 座標を使わない式の値（実数）
fn constant(e: &Expr, params: &Params) -> Option<f64> {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if vars.iter().any(|v| crate::equation::coord_index(v).is_some()) {
        return None;
    }
    crate::expand::numbers(std::slice::from_ref(e), params)?.first().copied().filter(|v| v.is_finite())
}

/// 座標を引数に取る関数の呼び出し（床・余り・場合分けなど）が式に残っているか。微分が定数でも 1 次式ではない
pub(crate) fn calls_with_coordinates(e: &Expr) -> bool {
    let moving = |e: &Expr| {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        vars.iter().any(|v| crate::equation::coord_index(v).is_some())
    };
    match e {
        Expr::Call(_, args) => args.iter().any(moving),
        Expr::Neg(a) => calls_with_coordinates(a),
        Expr::Bin(_, a, b) => calls_with_coordinates(a) || calls_with_coordinates(b),
        _ => false,
    }
}

/// 連立の関係のうち、数との等式になっている床・符号・余りを開く。解が無ければ誤り
pub(crate) fn open(rels: Vec<Relation>, params: &Params) -> Result<Vec<Relation>, String> {
    let mut out: Vec<Relation> = Vec::new();
    let mut steps: Vec<Progression> = Vec::new();
    // 余りの等式の、もとの形（1 本だけなら、そのまま描く）
    let mut written: Vec<Relation> = Vec::new();
    // 床・天井の等式が決める区間
    let mut spans: Vec<Span> = Vec::new();
    for (l, rel, r) in rels {
        let sides = match (&l, &r) {
            _ if rel != Rel::Eq => None,
            (Expr::Call(f, args), c) | (c, Expr::Call(f, args)) if calls_with_coordinates(&Expr::Call(*f, args.clone())) => {
                constant(c, params).map(|v| (*f, args.clone(), c.clone(), v))
            }
            _ => None,
        };
        let Some((f, args, c, v)) = sides else {
            out.push((l, rel, r));
            continue;
        };
        let whole = || if v.fract() == 0.0 { Ok(()) } else { Err(format!("{NONE}（右辺が整数ではありません）")) };
        let one = || Expr::Num(1.0);
        match (f, args.as_slice()) {
            (Func::Floor, [u]) => {
                whole()?;
                spans.extend(Span::of(u, v, v + 1.0, false, params));
                out.push((c.clone(), Rel::Le, u.clone()));
                out.push((u.clone(), Rel::Lt, bin(BinOp::Add, c, one())));
            }
            (Func::Ceil, [u]) => {
                whole()?;
                spans.extend(Span::of(u, v - 1.0, v, true, params));
                out.push((bin(BinOp::Sub, c.clone(), one()), Rel::Lt, u.clone()));
                out.push((u.clone(), Rel::Le, c));
            }
            (Func::Sign, [u]) => {
                let rel = match v {
                    1.0 => Rel::Gt,
                    0.0 => Rel::Eq,
                    -1.0 => Rel::Lt,
                    _ => return Err(format!("{NONE}（符号は 1・0・−1 のどれかです）")),
                };
                out.push((u.clone(), rel, Expr::Num(0.0)));
            }
            (Func::Mod, [u, m]) => match Progression::of(u, m, v, params)? {
                Some(p) => {
                    steps.push(p);
                    written.push((l, rel, r));
                }
                None => out.push((l, rel, r)),
            },
            _ => out.push((l, rel, r)),
        }
    }
    Span::explain(spans)?;
    // 同じ文字の余りの等式をまとめる。2 つの文字の合同式は格子の点
    let several = steps.iter().any(|p| p.var != steps[0].var);
    while let Some(first) = steps.first().cloned() {
        let (same, rest): (Vec<_>, Vec<_>) = steps.into_iter().zip(written).partition(|(p, _)| p.var == first.var);
        (steps, written) = rest.into_iter().unzip();
        let mut all = Some(first);
        for (b, _) in same.iter().skip(1) {
            let Some(a) = all else { break };
            all = a.meet(b)?;
        }
        match all {
            // 数が大きくて正確にまとめられなければ、書いたまま
            Some(p) if same.len() > 1 || several => {
                if same.len() > 1 {
                    crate::expand::add_note(&p.text());
                }
                out.push(if several { p.smooth() } else { p.relation() });
            }
            _ => out.extend(same.into_iter().map(|(_, w)| w)),
        }
    }
    Ok(out)
}

/// 床・天井の等式が決める、文字 1 つの区間。端は分数（分子・分母 > 0）と、含まないか
struct Span {
    var: String,
    lo: ((i128, i128), bool),
    hi: ((i128, i128), bool),
}

impl Span {
    /// $l\le u<h$（`upper` なら $l<u\le h$）。u が文字 1 つの 1 次式で、数が分数のときだけ
    fn of(u: &Expr, l: f64, h: f64, upper: bool, params: &Params) -> Option<Span> {
        let mut vars = Vec::new();
        u.collect_vars(&mut vars);
        vars.retain(|v| crate::equation::coord_index(v).is_some());
        vars.dedup();
        let [var] = vars.as_slice() else { return None };
        if calls_with_coordinates(u) {
            return None;
        }
        let a = crate::diff::diff(u, var).ok().and_then(|d| constant(&d, params)).filter(|a| *a != 0.0)?;
        let b = constant(&u.substitute(&|v: &str| (v == var).then_some(Expr::Num(0.0))), params)?;
        // (e − b) / a を分数のまま
        let ((p, q), (r, s)) = (fraction(a)?, fraction(b)?);
        let end = |e: f64| {
            let (n, d) = ((e as i128) * s - r, s);
            let (n, d) = (n * q, d * p);
            let g = gcd(n, d).max(1) * if d < 0 { -1 } else { 1 };
            (n / g, d / g)
        };
        let (low, high) = ((end(l), upper), (end(h), !upper));
        let (lo, hi) = if a > 0.0 { (low, high) } else { (high, low) };
        Some(Span { var: var.clone(), lo, hi })
    }

    /// 同じ文字の区間が 2 つ以上あれば、共通部分を注に。無ければ誤り
    fn explain(spans: Vec<Span>) -> Result<(), String> {
        let less = |a: (i128, i128), b: (i128, i128)| (a.0 * b.1).cmp(&(b.0 * a.1));
        let mut done: Vec<(Span, usize)> = Vec::new();
        for s in spans {
            match done.iter_mut().find(|d| d.0.var == s.var) {
                Some((d, n)) => {
                    // 同じ端なら、含まないほう
                    let tighter = |o: std::cmp::Ordering, open: bool| o.is_gt() || o.is_eq() && open;
                    if tighter(less(s.lo.0, d.lo.0), s.lo.1) {
                        d.lo = s.lo;
                    }
                    if tighter(less(d.hi.0, s.hi.0), s.hi.1) {
                        d.hi = s.hi;
                    }
                    *n += 1;
                }
                None => done.push((s, 1)),
            }
        }
        for (d, _) in done.into_iter().filter(|d| d.1 > 1) {
            let gap = less(d.lo.0, d.hi.0);
            if gap.is_gt() || gap.is_eq() && (d.lo.1 || d.hi.1) {
                return Err(format!("{NONE}（{} の区間が重なりません）", d.var));
            }
            let text = |(n, m): (i128, i128)| if m == 1 { n.to_string() } else { format!("{n}/{m}") }.replace('-', "−");
            crate::expand::add_note(&match gap.is_eq() {
                true => format!("{} = {}", d.var, text(d.lo.0)),
                false => format!("{} {} {} {} {}", text(d.lo.0), if d.lo.1 { "<" } else { "≤" }, d.var, if d.hi.1 { "<" } else { "≤" }, text(d.hi.0)),
            });
        }
        Ok(())
    }
}

/// 等差の並び `var = (start + step·k) / den`（k は整数、0 ≤ start < step）
#[derive(Clone)]
struct Progression {
    var: String,
    start: i128,
    step: i128,
    den: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// 有理数（分母は 10⁶ まで）
fn fraction(v: f64) -> Option<(i128, i128)> {
    let den = (1..=1000i128).chain([10_000, 100_000, 1_000_000]).find(|d| {
        let n = v * *d as f64;
        n.abs() < 1e12 && (n - n.round()).abs() <= 1e-12 * n.abs().max(1.0)
    })?;
    Some(((v * den as f64).round() as i128, den))
}

impl Progression {
    /// $u\bmod m=c$ の解。u が 1 つの座標の 1 次式で、数が有理数のときだけ。c が 0 ≤ c < m に無ければ解なし
    fn of(u: &Expr, m: &Expr, c: f64, params: &Params) -> Result<Option<Progression>, String> {
        let Some(m) = constant(m, params).filter(|m| *m > 0.0) else { return Ok(None) };
        if !(0.0..m).contains(&c) {
            return Err(format!("{NONE}（余りは 0 以上 {m} 未満です）"));
        }
        let mut vars = Vec::new();
        u.collect_vars(&mut vars);
        vars.retain(|v| crate::equation::coord_index(v).is_some());
        vars.dedup();
        let [var] = vars.as_slice() else { return Ok(None) };
        if calls_with_coordinates(u) {
            return Ok(None);
        }
        let Some(a) = crate::diff::diff(u, var).ok().and_then(|d| constant(&d, params)).filter(|a| *a != 0.0) else { return Ok(None) };
        let Some(b) = constant(&u.substitute(&|v: &str| (v == var).then_some(Expr::Num(0.0))), params) else { return Ok(None) };
        // a·x + b = c + m·k
        let (Some((p, d)), Some((q, e))) = (fraction((c - b) / a), fraction((m / a).abs())) else { return Ok(None) };
        let den = d / gcd(d, e) * e;
        let step = q * (den / e);
        Ok(Some(Progression { var: var.clone(), start: (p * (den / d)).rem_euclid(step), step, den }))
    }

    /// 同じ並びを零点に持つ滑らかな式 $\sin\frac{\pi(x-p)}q=0$（余りの式は符号が変わらずに跳ぶので、2 本の交点が見つからない）
    fn smooth(&self) -> Relation {
        let (x, start, step) = (Expr::Var(self.var.clone()), self.start as f64 / self.den as f64, self.step as f64 / self.den as f64);
        let turn = bin(BinOp::Mul, Expr::Num(std::f64::consts::PI / step), bin(BinOp::Sub, x, Expr::Num(start)));
        (Expr::Call(Func::Sin, vec![turn]), Rel::Eq, Expr::Num(0.0))
    }

    /// 両方に入る並び。無ければ誤り、小数で正確に書けないほど数が大きければ None
    fn meet(self, other: &Progression) -> Result<Option<Progression>, String> {
        let den = self.den / gcd(self.den, other.den) * other.den;
        let scale = |p: &Progression| (p.start * (den / p.den), p.step * (den / p.den));
        let ((a, m), (b, n)) = (scale(&self), scale(other));
        let g = gcd(m, n);
        if (b - a) % g != 0 {
            return Err(format!("{NONE}（{} の余りの条件が両立しません）", self.var));
        }
        // a + m·s ≡ b (mod n) の s を、拡張ユークリッドで
        let (mut r0, mut r1, mut s0, mut s1) = (m / g, n / g, 1i128, 0i128);
        while r1 != 0 {
            let q = r0 / r1;
            (r0, r1, s0, s1) = (r1, r0 - q * r1, s1, s0 - q * s1);
        }
        let s = ((b - a) / g % (n / g) * s0).rem_euclid(n / g);
        let step = m / g * n;
        if step >= 1 << 53 {
            return Ok(None);
        }
        Ok(Some(Progression { var: self.var, start: (a + m * s).rem_euclid(step), step, den }))
    }

    fn part(&self, n: i128) -> (i128, i128) {
        let g = gcd(n, self.den).max(1);
        (n / g, self.den / g)
    }

    fn text(&self) -> String {
        let show = |n: i128| match self.part(n) {
            (n, 1) => n.to_string(),
            (n, d) => format!("{n}/{d}"),
        };
        format!("{} ≡ {} (mod {})", self.var, show(self.start), show(self.step))
    }

    fn relation(&self) -> Relation {
        let number = |n: i128| {
            let (n, d) = self.part(n);
            Expr::Num(n as f64 / d as f64)
        };
        let u = bin(BinOp::Sub, Expr::Var(self.var.clone()), number(self.start));
        (Expr::Call(Func::Mod, vec![u, number(self.step)]), Rel::Eq, Expr::Num(0.0))
    }
}
