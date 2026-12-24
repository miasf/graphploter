//! 有理数の係数の多項式の連立方程式を、文字を 1 つずつ消して解く（点・行列の写像の値。文書 36 の RG5）。
//!
//! $\lVert u\rVert$・$\sqrt u$・$\lvert u\rvert$ は新しい文字 $s$（$s^2=u$）に替える。1 次の文字を消す → 2 次の項をほかの式から落とす →
//! 文字が 1 つの式の有理数の根で分ける、をくり返す。返すのは、解の**全部を含む**有理数の候補（$s\ge0$ や大小の条件は、使う側が入れて確かめる）

use crate::exact::mpoly::MPoly;
use crate::exact::num::{self, Int, Rat};
use crate::exact::poly::{self, Poly};
use crate::exact::{roots, Budget};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 新しい文字の数の上限
const EXTRA: usize = 10;
/// 1 回の仕事の量
const WORK: u64 = 2_000_000;

/// 解けない理由
#[derive(Debug, Clone, PartialEq)]
pub(super) enum No {
    /// 多項式・長さの等式でない
    Shape,
    /// 決まらない文字が残る
    Free,
    /// 有理数で書けない根がある
    Irrational,
    Big,
}

struct System {
    /// 文字の数（求める文字と、足す文字の置き場所）
    n: usize,
    /// もう足した文字
    used: usize,
    eqs: Vec<MPoly>,
}

/// 等式 `eqs`（どれも = 0）を、文字 `unknowns` について解いた候補
pub(super) fn solve(eqs: &[Expr], unknowns: &[String]) -> Result<Vec<Vec<Rat>>, No> {
    let mut s = System { n: unknowns.len() + EXTRA, used: unknowns.len(), eqs: Vec::new() };
    for e in eqs {
        let p = s.poly(e, unknowns)?;
        s.eqs.push(p);
    }
    let mut out = Vec::new();
    let eqs = std::mem::take(&mut s.eqs);
    eliminate(eqs, vec![None; s.n], unknowns.len(), s.used, 0, &mut out)?;
    out.sort();
    out.dedup();
    Ok(out)
}

impl System {
    fn poly(&mut self, e: &Expr, unknowns: &[String]) -> Result<MPoly, No> {
        let big = |_| No::Big;
        Ok(match e {
            Expr::Num(v) => MPoly::constant(self.n, num::rat_of_literal(*v).ok_or(No::Shape)?),
            Expr::Var(v) => MPoly::var(self.n, unknowns.iter().position(|u| u == v).ok_or(No::Shape)?),
            Expr::Const(Constant::Pi | Constant::E | Constant::I | Constant::EulerGamma | Constant::Catalan) => return Err(No::Irrational),
            Expr::Neg(a) => self.poly(a, unknowns)?.neg(),
            Expr::Bin(op, a, b) => {
                let p = self.poly(a, unknowns)?;
                let q = self.poly(b, unknowns)?;
                match op {
                    BinOp::Add => p.add(&q).map_err(big)?,
                    BinOp::Sub => p.sub(&q).map_err(big)?,
                    BinOp::Mul => p.mul(&q).map_err(big)?,
                    BinOp::Div => {
                        let c = q.as_constant().filter(|c| !c.is_zero()).ok_or(No::Shape)?;
                        p.scale(&(Rat::ONE / c))
                    }
                    BinOp::Pow => {
                        let k = q.as_constant().and_then(|c| num::as_int(&c)).and_then(|k| u32::try_from(k).ok()).filter(|k| *k <= 12).ok_or(No::Shape)?;
                        p.pow(k).map_err(big)?
                    }
                }
            }
            Expr::Call(f @ (Func::Sqrt | Func::Abs), args) if args.len() == 1 => {
                let u = self.poly(&args[0], unknowns)?;
                if let Some(c) = u.as_constant() {
                    if *f == Func::Abs {
                        return Ok(MPoly::constant(self.n, if num::sign(&c) < 0 { -c } else { c }));
                    }
                    let part = |v: Int| if v < Int::ZERO { None } else { num::exact_root(&v, 2) };
                    if let (Some(p), Some(q)) = (part(c.numerator().clone()), part(Int::from(c.denominator().clone()))) {
                        return Ok(MPoly::constant(self.n, Rat::from(p) / Rat::from(q)));
                    }
                }
                let inner = if *f == Func::Abs { u.pow(2).map_err(big)? } else { u };
                let square = |s: usize, me: &System| MPoly::var(me.n, s).pow(2);
                // 同じ長さは、同じ文字
                for s in unknowns.len()..self.used {
                    let p = square(s, self).map_err(big)?.sub(&inner).map_err(big)?;
                    if self.eqs.contains(&p) {
                        return Ok(MPoly::var(self.n, s));
                    }
                }
                if self.used >= self.n {
                    return Err(No::Big);
                }
                let s = self.used;
                self.used += 1;
                let p = square(s, self).map_err(big)?.sub(&inner).map_err(big)?;
                self.eqs.push(p);
                MPoly::var(self.n, s)
            }
            _ => return Err(No::Shape),
        })
    }
}

/// $c\,x_i^k+\dots$（$k$ 乗の係数が数）の等式から、$x_i^k$ を表す式
fn leading(p: &MPoly, i: usize, k: u32) -> Option<MPoly> {
    let mut top = Rat::ZERO;
    let mut rest = MPoly::zero(p.n);
    for (e, c) in &p.t {
        if e[i] == k {
            if e.iter().enumerate().any(|(j, d)| j != i && *d > 0) {
                return None;
            }
            top = c.clone();
        } else {
            rest.t.insert(e.clone(), c.clone());
        }
    }
    (!top.is_zero()).then(|| rest.scale(&(-Rat::ONE / top)))
}

/// `known[i]`: もう消した文字の式（残りの文字の式）
fn eliminate(mut eqs: Vec<MPoly>, mut known: Vec<Option<MPoly>>, wanted: usize, used: usize, depth: usize, out: &mut Vec<Vec<Rat>>) -> Result<(), No> {
    let big = |_| No::Big;
    if depth > 24 {
        return Err(No::Big);
    }
    // 2 次の項を落とすのに使った（文字, 式）。同じことをくり返さない
    let mut reduced: Vec<(usize, MPoly)> = Vec::new();
    for _ in 0..200 {
        eqs.retain(|p| !p.is_zero());
        eqs.dedup();
        if eqs.iter().any(|p| p.as_constant().is_some()) {
            return Ok(());
        }
        // 1 次の文字を消す
        let linear = eqs.iter().enumerate().find_map(|(k, p)| (0..used).rev().find_map(|i| if p.deg_in(i) == 1 { leading(p, i, 1).map(|r| (k, i, r)) } else { None }));
        if let Some((k, i, r)) = linear {
            eqs.remove(k);
            for p in eqs.iter_mut().chain(known.iter_mut().flatten()) {
                *p = p.reduce(i, 1, &r).map_err(big)?;
                if p.len() > 4000 {
                    return Err(No::Big);
                }
            }
            known[i] = Some(r);
            reduced.clear();
            continue;
        }
        // 求める文字が全部決まれば、残りの式（長さの文字の値）は、候補を条件に入れて確かめるときに見る
        if let Some(v) = known[..wanted].iter().map(|p| p.as_ref().and_then(MPoly::as_constant)).collect::<Option<Vec<Rat>>>() {
            out.push(v);
            return Ok(());
        }
        // 文字が 1 つの式の根で分ける（分数でない根があれば、後回し）
        let mut irrational = false;
        let mut single = None;
        for p in &eqs {
            let mut v = (0..used).filter(|&i| p.deg_in(i) > 0);
            let Some(i) = v.next().filter(|_| v.next().is_none()) else { continue };
            let mut c = vec![Rat::ZERO; p.deg_in(i) as usize + 1];
            p.t.iter().for_each(|(e, k)| c[e[i] as usize] = k.clone());
            let q = Poly::new(c);
            let budget = Budget::new(WORK);
            let found = poly::rational_roots(&q, &budget).map_err(|_| No::Big)?;
            let all = roots::real_roots_f64(&poly::squarefree(&q).into_iter().fold(Poly::constant(Rat::ONE), |a, (f, _)| a.mul(&f)), &budget).map_err(|_| No::Big)?;
            if all.len() == found.len() {
                single = Some((i, p.clone(), found));
                break;
            }
            irrational = true;
        }
        if let Some((i, p, found)) = single {
            for r in found {
                let at = MPoly::constant(p.n, r);
                let mut e2 = Vec::new();
                for q in &eqs {
                    e2.push(q.reduce(i, 1, &at).map_err(big)?);
                }
                let mut k2 = known.clone();
                for q in k2.iter_mut().flatten() {
                    *q = q.reduce(i, 1, &at).map_err(big)?;
                }
                k2[i] = Some(at);
                eliminate(e2, k2, wanted, used, depth + 1, out)?;
            }
            return Ok(());
        }
        if eqs.is_empty() {
            return Err(No::Free);
        }
        // 2 次の項を、ほかの式から落とす
        let mut step = None;
        'look: for (k, p) in eqs.iter().enumerate() {
            for i in 0..used {
                let d = p.deg_in(i);
                if d < 2 || reduced.iter().any(|(j, q)| *j == i && q == p) || !eqs.iter().enumerate().any(|(j, q)| j != k && q.deg_in(i) >= d) {
                    continue;
                }
                if let Some(r) = leading(p, i, d) {
                    step = Some((k, i, d, r));
                    break 'look;
                }
            }
        }
        let Some((k, i, d, r)) = step else { return Err(if irrational { No::Irrational } else { No::Free }) };
        reduced.push((i, eqs[k].clone()));
        for (j, p) in eqs.iter_mut().enumerate() {
            if j != k {
                *p = p.reduce(i, d, &r).map_err(big)?;
            }
        }
    }
    Err(No::Big)
}
