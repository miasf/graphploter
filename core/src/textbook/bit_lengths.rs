//! 桁の数 $\lfloor\log_2n\rfloor+1=\lceil\log_2(n+1)\rceil$・$2^{k-1}\le n<2^k\Rightarrow\lfloor\log_2n\rfloor+1=k$。
//!
//! 文字は正の整数 $n$ と整数 $k$。$\lfloor\log_B(B^sn+d)\rfloor$ の値は、$B^j\le n<B^{j+1}$ の間では、両端から $|d|$ の近くを除いて $j$ の 1 次式。
//! そこで、各 $j$ の区間の両端の近くと中ほどの $n$ を整数の計算で全部調べれば、残りの $n$ と先の $j$ でも同じ（両辺の差は $j$ の 1 次式なので、
//! 続いた $j$ で 0 なら、いつも 0）。この形の文だけを読む

use super::open_letters::guarded;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel};

/// 両端から調べる幅（ずれ d の大きさの上限も同じ）
const EDGE: i64 = 9;
/// 調べる $n$ の上限
const TOP: i64 = 40_000;

/// 分数（分母は正）
#[derive(Clone, Copy, PartialEq, Debug)]
struct Q(i128, i128);

impl Q {
    fn new(a: i128, b: i128) -> Option<Q> {
        fn gcd(a: i128, b: i128) -> i128 {
            if b == 0 { a.abs() } else { gcd(b, a % b) }
        }
        (b != 0).then_some(())?;
        let g = gcd(a, b).max(1) * b.signum();
        Some(Q(a / g, b / g))
    }

    fn with(self, o: Q, op: BinOp) -> Option<Q> {
        match op {
            BinOp::Add => Q::new(self.0.checked_mul(o.1)?.checked_add(o.0.checked_mul(self.1)?)?, self.1.checked_mul(o.1)?),
            BinOp::Sub => self.with(Q(-o.0, o.1), BinOp::Add),
            BinOp::Mul => Q::new(self.0.checked_mul(o.0)?, self.1.checked_mul(o.1)?),
            BinOp::Div => Q::new(self.0.checked_mul(o.1)?, self.1.checked_mul(o.0)?),
            BinOp::Pow => {
                (o.1 == 1 && o.0.abs() < 60 && self.0 != 0).then_some(())?;
                let p = (0..o.0.abs()).try_fold(Q(1, 1), |s, _| s.with(self, BinOp::Mul))?;
                if o.0 < 0 { Q::new(p.1, p.0) } else { Some(p) }
            }
        }
    }

    fn below(self, o: Q) -> Option<std::cmp::Ordering> {
        Some(self.0.checked_mul(o.1)?.cmp(&o.0.checked_mul(self.1)?))
    }
}

/// $\frac{\ln x}{\ln B}$ の x と B
fn logarithm(e: &Expr) -> Option<(&Expr, i64)> {
    let Expr::Bin(BinOp::Div, a, b) = e else { return None };
    let (Expr::Call(Func::Ln, x), Expr::Call(Func::Ln, b)) = (&**a, &**b) else { return None };
    let Expr::Num(b) = b.first()? else { return None };
    (b.fract() == 0.0 && (2.0..=100.0).contains(b)).then_some((x.first()?, *b as i64))
}

/// 丸めの中の $\log_BX+c$ の X・B・c
fn rounded(e: &Expr) -> Option<(&Expr, i64, i64)> {
    if let Some((x, b)) = logarithm(e) {
        return Some((x, b, 0));
    }
    let Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, c) = e else { return None };
    let Expr::Num(c) = **c else { return None };
    let (x, b) = logarithm(a)?;
    (c.fract() == 0.0 && c.abs() < 100.0).then_some((x, b, if *op == BinOp::Add { c as i64 } else { -c as i64 }))
}

/// 式の値
fn value(e: &Expr, n: i64, k: i64) -> Option<Q> {
    Some(match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e9 => Q(*v as i128, 1),
        Expr::Var(v) => Q(i128::from(if v == "n" { n } else { k }), 1),
        Expr::Neg(a) => value(a, n, k).map(|q| Q(-q.0, q.1))?,
        Expr::Bin(op, a, b) => value(a, n, k)?.with(value(b, n, k)?, *op)?,
        Expr::Call(f @ (Func::Floor | Func::Ceil), v) => {
            let (x, b, c) = rounded(v.first()?)?;
            let x = value(x, n, k)?;
            (x.0 > 0).then_some(())?;
            // $B^m\le x$ の最大の m
            let base = Q(i128::from(b), 1);
            let mut m: i128 = 0;
            while base.with(Q(m, 1), BinOp::Pow)?.below(x)?.is_gt() {
                m -= 1;
            }
            while base.with(Q(m + 1, 1), BinOp::Pow)?.below(x)?.is_le() {
                m += 1;
            }
            let whole = base.with(Q(m, 1), BinOp::Pow)? == x;
            Q(m + i128::from(*f == Func::Ceil && !whole) + i128::from(c), 1)
        }
        _ => return None,
    })
}

/// 条件の外の値の無い所は None
fn truth(f: &Formula, n: i64, k: i64) -> Option<bool> {
    Some(match f {
        Formula::Chain(c) => {
            let v: Vec<Q> = c.exprs.iter().map(|e| value(e, n, k)).collect::<Option<_>>()?;
            let all: Vec<bool> = c
                .rels
                .iter()
                .enumerate()
                .map(|(j, r)| {
                    let o = v[j].below(v[j + 1])?;
                    Some(match r {
                        Rel::Eq => o.is_eq(),
                        Rel::Lt => o.is_lt(),
                        Rel::Le => o.is_le(),
                        Rel::Gt => o.is_gt(),
                        Rel::Ge => o.is_ge(),
                    })
                })
                .collect::<Option<_>>()?;
            all.into_iter().all(|t| t)
        }
        Formula::And(v) => v.iter().map(|g| truth(g, n, k)).collect::<Option<Vec<_>>>()?.into_iter().all(|t| t),
        Formula::Implies(a, b) => !truth(a, n, k)? || truth(b, n, k)?,
        Formula::Iff(a, b) => truth(a, n, k)? == truth(b, n, k)?,
        _ => return None,
    })
}

/// 式の形
#[derive(Clone, Copy, PartialEq, Debug)]
enum Shape {
    Number,
    /// $n+d$・$B^{k+c}+d$
    Size,
    /// $k$ と丸めた対数の 1 次式
    Digits,
}

#[derive(Default)]
struct Found {
    base: Option<i64>,
    logs: bool,
}

impl Found {
    fn same(&mut self, b: i64) -> Option<()> {
        (*self.base.get_or_insert(b) == b).then_some(())
    }

    /// $an+d$ の (a, d)
    fn line(e: &Expr) -> Option<(Q, Q)> {
        Some(match e {
            Expr::Var(v) if v == "n" => (Q(1, 1), Q(0, 1)),
            Expr::Num(v) if v.fract() == 0.0 => (Q(0, 1), Q(*v as i128, 1)),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let (p, q) = (Found::line(a)?, Found::line(b)?);
                (p.0.with(q.0, *op)?, p.1.with(q.1, *op)?)
            }
            Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
                let (p, q) = (Found::line(a)?, Found::line(b)?);
                match (op, p.0 .0, q.0 .0) {
                    (_, _, 0) => (p.0.with(q.1, *op)?, p.1.with(q.1, *op)?),
                    (BinOp::Mul, 0, _) => (q.0.with(p.1, *op)?, q.1.with(p.1, *op)?),
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    /// 底 B の累乗の倍の n と、小さいずれ
    fn near(&self, (a, d): (Q, Q)) -> Option<()> {
        let b = i128::from(self.base?);
        let (mut p, mut q) = a.0.gt(&0).then_some((a.0, a.1))?;
        while p % b == 0 {
            p /= b;
        }
        while q % b == 0 {
            q /= b;
        }
        // $n$ の側のずれ $\frac da$ も
        let shift = d.with(a, BinOp::Div)?;
        (p == 1 && q == 1 && shift.0.abs() <= i128::from(EDGE - 2) * shift.1 && a.0.max(a.1) <= 1 << 20).then_some(())
    }

    fn shape(&mut self, e: &Expr) -> Option<Shape> {
        Some(match e {
            Expr::Num(v) => (v.fract() == 0.0).then_some(Shape::Number)?,
            Expr::Var(v) => if v == "n" { Shape::Size } else { Shape::Digits },
            Expr::Neg(a) => self.shape(a).filter(|s| *s != Shape::Size)?,
            Expr::Call(Func::Floor | Func::Ceil, v) => {
                let (x, b, _) = rounded(v.first()?)?;
                self.same(b)?;
                self.logs = true;
                self.near(Found::line(x)?)?;
                Shape::Digits
            }
            Expr::Bin(BinOp::Pow, b, k) => {
                let Expr::Num(b) = **b else { return None };
                (b.fract() == 0.0 && b >= 2.0).then_some(())?;
                if !k.uses_var("k") {
                    return matches!(**k, Expr::Num(_)).then_some(Shape::Number);
                }
                self.same(b as i64)?;
                let plain = match &**k {
                    Expr::Var(_) => true,
                    Expr::Bin(BinOp::Add | BinOp::Sub, a, c) => matches!((&**a, &**c), (Expr::Var(_), Expr::Num(c)) if c.fract() == 0.0 && c.abs() < 8.0),
                    _ => false,
                };
                plain.then_some(Shape::Size)?
            }
            Expr::Bin(op, a, b) => {
                let (p, q) = (self.shape(a)?, self.shape(b)?);
                match (op, p, q) {
                    (_, Shape::Number, Shape::Number) => Shape::Number,
                    (BinOp::Add | BinOp::Sub, Shape::Size, Shape::Number) if matches!(**b, Expr::Num(d) if d.abs() <= (EDGE - 3) as f64) => Shape::Size,
                    (BinOp::Add | BinOp::Sub, Shape::Digits | Shape::Number, Shape::Digits | Shape::Number) => Shape::Digits,
                    (BinOp::Mul, Shape::Number, Shape::Digits) | (BinOp::Mul | BinOp::Div, Shape::Digits, Shape::Number) => Shape::Digits,
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    fn formula(&mut self, f: &Formula) -> Option<()> {
        match f {
            Formula::Chain(c) => {
                let shapes: Vec<Shape> = c.exprs.iter().map(|e| self.shape(e)).collect::<Option<_>>()?;
                // 大きさどうし・桁の数どうしだけを比べる。大きさと比べる数は小さいもの
                let pair = |a: usize| match (shapes[a], shapes[a + 1]) {
                    (Shape::Size, Shape::Digits) | (Shape::Digits, Shape::Size) => false,
                    (Shape::Size, Shape::Number) => matches!(c.exprs[a + 1], Expr::Num(v) if v.abs() <= EDGE as f64),
                    (Shape::Number, Shape::Size) => matches!(c.exprs[a], Expr::Num(v) if v.abs() <= EDGE as f64),
                    _ => true,
                };
                (0..c.rels.len()).all(pair).then_some(())
            }
            Formula::And(v) => v.iter().try_for_each(|g| self.formula(g)),
            Formula::Implies(a, b) | Formula::Iff(a, b) => {
                self.formula(a)?;
                self.formula(b)
            }
            _ => None,
        }
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(guarded(told(line.trim(), sheet, notes), line.trim(), sheet, &|_| false))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains("@logbase(") || !t.contains("floor(") && !t.contains("ceil(") {
        return None;
    }
    // 正の整数を動く ∀ の頭
    let mut body = t;
    let mut named: Vec<String> = Vec::new();
    while let Some(rest) = body.strip_prefix("@forall(") {
        let end = "@forall".len() + crate::views::set_of_sets::matching(&body["@forall".len()..])?;
        let head: String = body["@forall(".len()..end].chars().filter(|c| !c.is_whitespace() && !matches!(c, '(' | ')' | '[')).collect();
        let (v, range) = head.split_once('∈')?;
        matches!(range, "ℕ" | "ℕ∩1,∞" | "ℤ∩1,∞" | "ℤ∩0,∞" if v == "n" && range != "ℤ∩0,∞").then_some(())?;
        named.push(v.to_string());
        let _ = rest;
        body = body[end + 1..].trim();
    }
    let f = crate::parser::parse_formula(&crate::views::set_of_sets::bare(body).replace(',', "∧"), &[]).ok().or_else(|| crate::parser::parse_formula(body, &[]).ok())?;
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    (free.iter().any(|n| n == "n") && free.iter().all(|n| (n == "n" || n == "k") && !sheet.params.contains_key(n) && !crate::derivatives::taken(sheet, n))).then_some(())?;
    // 条件の中の累乗が先に来ても、底は対数から決める
    let mut found = Found::default();
    found.formula(&f)?;
    let base = found.base.filter(|_| found.logs)?;
    let uses_k = free.iter().any(|n| n == "k");
    let mut bad = None;
    let mut power = 1i64;
    let mut digits = 0i64;
    while power <= TOP && bad.is_none() {
        let next = power * base;
        let mut places: Vec<i64> = (0..=EDGE * 2).flat_map(|d| [power + d, next - 1 - d]).chain([i64::midpoint(power, next)]).filter(|n| (power..next).contains(n)).collect();
        places.sort_unstable();
        places.dedup();
        'places: for n in places {
            for k in if uses_k { (digits - 12)..=(digits + 12) } else { 0..=0 } {
                match truth(&f, n, k) {
                    Some(true) => {}
                    Some(false) => {
                        bad = Some((n, k));
                        break 'places;
                    }
                    // $n=1$ の $\log_2(n-1)$ のように値の無い所は除く
                    None if n <= EDGE => {}
                    None => return None,
                }
            }
        }
        power = next;
        digits += 1;
    }
    (digits >= 4 || bad.is_some()).then_some(())?;
    if named.is_empty() {
        notes.push(format!("∀ が省かれていると読みました（どの正の整数 n{}でも）", if uses_k { "・どの整数 k " } else { " " }));
    }
    let kind = match bad {
        None => format!("成り立つ（真）（{base}^j ≤ n < {base}^(j+1) の間の端の近くと中ほどを、整数の計算で調べました。間の n とその先の j でも同じです）"),
        Some((n, k)) => format!("成り立たない（偽）。反例: n = {n}{}", if uses_k { format!("、k = {k}") } else { String::new() }),
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
