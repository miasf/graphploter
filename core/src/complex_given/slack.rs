//! 余りの積で示す不等式: $\lvert z\rvert<1,\ \lvert a\rvert<1$ の下の $\left\lvert\frac{z-a}{1-\bar az}\right\rvert<1$ は、
//! $\lvert1-\bar az\rvert^2-\lvert z-a\rvert^2=(1-\lvert z\rvert^2)(1-\lvert a\rvert^2)>0$ から。
//! $\operatorname{Im}z>0$ の下の $\left\lvert\frac{z-i}{z+i}\right\rvert<1$、$\operatorname{Re}z>0$ の下の $\operatorname{Re}\frac1z>0$ も同じ。
//!
//! 条件の不等式ごとに、正になる式 $s_j$（$\rho^2-\lvert u\rvert^2$・$z+\bar z$・$-i(z-\bar z)$ など）を作り、結論の「大きい側 − 小さい側」が
//! $c\,\prod s_j$ を、分母の $\lvert d\rvert^2$ の積で割ったもの（$c>0$）になるかを、式の計算だけで見る

use fieldnum::trees::CollectTree as _;
use super::ring::Page;
use super::{Ask, Atom, Sign};
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::textbook::chance::poly::{Frac, Key, Poly};

/// $i^2=-1$ でそろえる
fn reduced(p: &Poly) -> Poly {
    let mut out = Poly::num(Rat::ZERO);
    for (key, c) in &p.0 {
        let mut key: Key = key.clone();
        let times = key.remove("#i").unwrap_or(0);
        if times % 2 == 1 {
            key.insert("#i".into(), 1);
        }
        let c = if times % 4 >= 2 { -c.clone() } else { c.clone() };
        out = out.add(&Poly([(key, c)].into_iter().collect_tree()));
    }
    out
}

/// p = c·q（c は 0 でない数）の c
fn multiple(p: &Poly, q: &Poly) -> Option<Rat> {
    let (key, b) = q.0.iter().next()?;
    let c = p.0.get(key)?.clone() / b.clone();
    p.sub(&q.scale(&c)).is_zero().then_some(c)
}

/// 大小の両辺から、正（`strict` でなければ 0 以上）になる式
fn positive(page: &Page, a: &Atom) -> Option<(Frac, bool)> {
    let (small, large, strict) = match a.sign {
        Sign::Lt => (&a.l, &a.r, true),
        Sign::Le => (&a.l, &a.r, false),
        Sign::Gt => (&a.r, &a.l, true),
        Sign::Ge => (&a.r, &a.l, false),
        _ => return None,
    };
    // どちらも大きさなら、平方の差
    let gap = match page.square(large).zip(page.square(small)) {
        Some((l, s)) => l.sub(&s)?,
        None => page.read(large, false)?.sub(&page.read(small, false)?)?,
    };
    // 分母の i は分子へ（1/i = −i）
    let (mut up, mut down) = (reduced(&gap.0), reduced(&gap.1));
    if !down.0.is_empty() && down.0.keys().all(|k| k.contains_key("#i")) {
        let turn = Poly::var("#i").scale(&Rat::from(-1));
        up = reduced(&up.mul(&turn)?);
        down = reduced(&down.mul(&turn)?);
    }
    Some((Frac(up, down), strict))
}

/// 式の中の分母
fn denominators(e: &Expr) -> Vec<Expr> {
    let found = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        if let Expr::Bin(BinOp::Div, _, b) = x {
            let b: &Expr = if let Expr::Call(Func::Abs, u) = &**b { &u[0] } else { b };
            if !matches!(b, Expr::Num(_)) {
                found.borrow_mut().push(b.clone());
            }
        }
        None
    });
    let mut out = found.into_inner();
    out.dedup();
    out
}

fn shown(page: &Page, a: &Atom) -> Option<bool> {
    let (gap, strict) = positive(page, a)?;
    let mut given: Vec<(Poly, bool)> = Vec::new();
    for g in &page.ask.given {
        let Some((f, strict)) = positive(page, g) else { continue };
        // 条件の式に分母があれば使わない
        if f.1.letters().is_empty() {
            let c = f.1.eval(&|_| None)?;
            let p = f.0.scale(&(Rat::ONE / c));
            // |u| < ρ の平方の差。|u| > ρ も
            given.push((p, strict));
        }
    }
    if given.is_empty() || given.len() > 4 {
        return None;
    }
    let below: Vec<Poly> = denominators(&a.l).iter().chain(&denominators(&a.r)).filter_map(|d| {
        let n = page.read(d, false)?.mul(&page.read(d, true)?)?;
        n.1.letters().is_empty().then(|| reduced(&n.0))
    }).collect();
    let one = || Poly::num(Rat::ONE);
    // 分母が |d|² の積の、正の数の倍か
    let norms: Vec<Poly> = (0..1usize << below.len().min(3)).filter_map(|pick| {
        below.iter().take(3).enumerate().filter(|(k, _)| pick >> k & 1 == 1).try_fold(one(), |p, (_, d)| Some(reduced(&p.mul(d)?)))
    }).collect();
    let side = |p: &Poly, all: &[Poly]| all.iter().any(|q| multiple(p, q).is_some_and(|c| c > Rat::ZERO));
    if !side(&gap.1, &norms) {
        return None;
    }
    for pick in 1..1usize << given.len() {
        let picked: Vec<&(Poly, bool)> = given.iter().enumerate().filter(|(k, _)| pick >> k & 1 == 1).map(|(_, g)| g).collect();
        if strict && picked.iter().any(|g| !g.1) {
            continue;
        }
        let Some(product) = picked.iter().try_fold(one(), |p, g| Some(reduced(&p.mul(&g.0)?))) else { continue };
        let all: Vec<Poly> = norms.iter().filter_map(|n| Some(reduced(&product.mul(n)?))).collect();
        // 分母の |d|² は 0 でない（値のある点だけ）ので、狭い不等号のまま
        if side(&gap.0, &all) {
            return Some(true);
        }
    }
    None
}

pub(super) fn proved(ask: &Ask) -> Option<String> {
    if ask.claim.iter().any(|a| matches!(a.sign, Sign::Eq | Sign::Ne)) {
        return None;
    }
    let page = Page::new(ask);
    ask.claim.iter().all(|a| shown(&page, a) == Some(true)).then(|| "大きい側 − 小さい側が、条件で正になる式の積を、分母の大きさの平方で割ったもの".into())
}
