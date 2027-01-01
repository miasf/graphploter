//! 点 $p$ を通る向き $v$ の複素の直線で切った根の集合 $\{\lambda\in\mathbb C\mid F(p+\lambda v)=0\}$ に、次数・重複・向きの注を足す。
//!
//! - $F$ の最高次の部分を $F_D$ とすると、$\lambda^D$ の係数は $F_D(v)$。$F_D(v)=0$ の向きでは次数が落ち、根が減る
//! - 重根になる向きは、$\lambda$ の式の判別式が 0 になる $v=(1,m)$ と $(0,1)$（2 つの座標・3 次以下のとき）

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;

use num_complex::Complex64 as C;

use super::phase::{engine, Reader, Wave};
use crate::complex_rows::{Page, Told};
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::logic::conjuncts;
use crate::parser::{Expr, Formula, Rel, SetE};
use crate::varieties::factor::simple_roots;
use crate::varieties::field::{near, shared, trimmed, Poly};
use crate::varieties::pieces::Pc;
use crate::views::set_of_sets::matching;
use crate::views::singular::numbers::{self, Cx};

/// 1 変数の式の、違う根の数と次数
fn distinct(c: &[Cx]) -> Option<(usize, usize)> {
    let d = c.len().checked_sub(1)?;
    if d == 0 {
        return Some((0, 0));
    }
    let slope: Vec<Cx> = c.iter().enumerate().skip(1).map(|(k, x)| x.scale(&Rat::from(k as u32))).collect();
    let g = shared(c, &trimmed(slope))?;
    Some((d + 1 - g.len(), d))
}

/// 判別式（3 次まで。係数は低い次数から）
pub(super) fn discriminant(g: &[Pc]) -> Option<Pc> {
    let k = |p: &Pc, n: i64| p.scale(&Cx::rational(Rat::from(n)));
    match g {
        [c, b, a] => Some(b.mul(b).sub(&k(&a.mul(c), 4))),
        [d, c, b, a] => {
            let (bb, cc) = (b.mul(b), c.mul(c));
            Some(bb.mul(&cc).sub(&k(&a.mul(&cc.mul(c)), 4)).sub(&k(&bb.mul(b).mul(d), 4)).sub(&k(&a.mul(a).mul(&d.mul(d)), 27)).add(&k(&a.mul(b).mul(&c.mul(d)), 18)))
        }
        _ => None,
    }
}

fn line(p: &Pc) -> Vec<Cx> {
    let mut out = vec![Cx::zero(); p.degree() as usize + 1];
    p.t.iter().for_each(|(e, c)| out[e[0] as usize] = c.clone());
    trimmed(out)
}

/// 傾き m の並び（厳密に書けなければ小数）
enum Slope {
    Exact(Cx),
    Near(C),
}

impl Slope {
    fn face(&self) -> String {
        match self {
            Slope::Exact(c) => format!("(1, {})", crate::varieties::pieces::number(c)),
            Slope::Near(c) => format!("≈(1, {})", crate::complex_rows::short(*c)),
        }
    }
}

fn slopes(c: &[Cx]) -> Option<Vec<Slope>> {
    if c.len() < 2 {
        return Some(Vec::new());
    }
    if let Some(v) = numbers::all_roots(c) {
        return Some(v.into_iter().map(Slope::Exact).collect());
    }
    let d: Vec<Cx> = trimmed(c.iter().enumerate().skip(1).map(|(k, x)| x.scale(&Rat::from(k as u32))).collect());
    let g = shared(c, &d)?;
    let own = crate::varieties::field::quotient(c, &g)?.0;
    Some(simple_roots(&own.iter().map(near).collect::<Vec<_>>())?.into_iter().map(Slope::Near).collect())
}

/// $G(\lambda)=F(p+\lambda(1,m))$ の、$\lambda$ の次数ごとの $m$ の式
fn family(f: &Pc, p: &[Cx], v: [Pc; 2]) -> Vec<Pc> {
    // 文字: λ, m
    let l = Poly::<Cx>::var(2, 0);
    let wide = |q: &Pc| Poly { n: 2, t: q.t.iter().map(|(e, c)| (vec![0, e[0]], c.clone())).collect_tree() };
    let at: Vec<Pc> = (0..2).map(|k| Poly::constant(2, p[k].clone()).add(&l.mul(&wide(&v[k])))).collect();
    let g = f.composed(&at, 2);
    let mut out = vec![Poly::zero(1); f.degree() as usize + 1];
    for (e, c) in &g.t {
        out[e[0] as usize].put(vec![e[1]], c.clone());
    }
    out
}

/// 次数が落ちる向きと、重根になる向きの文
fn told_ways(f: &Pc, p: Option<&[Cx]>) -> Vec<String> {
    let d = f.degree();
    let top = Poly { n: 2, t: f.t.iter().filter(|(e, _)| e.iter().sum::<u32>() == d).map(|(e, c)| (e.clone(), c.clone())).collect_tree() };
    let one = Poly::constant(1, Cx::one());
    let m = Poly::<Cx>::var(1, 0);
    let upright = [Cx::zero(), Cx::one()];
    let list = |v: Option<Vec<Slope>>, up: bool| -> Option<Vec<String>> {
        let mut out: Vec<String> = v?.iter().map(Slope::face).collect();
        if up {
            out.push("(0, 1)".into());
        }
        Some(out)
    };
    let falls = list(slopes(&line(&top.composed(&[one.clone(), m.clone()], 1))), top.at(&upright).is_zero());
    let name = |v: &[String]| if v.is_empty() { "ありません".to_string() } else { format!("v = {} と、その定数倍", v.join(", ")) };
    let mut out = vec![match falls {
        Some(v) => format!("次数が {d} より落ちて根が減る向き（F の {d} 次の部分が 0 になる v）は{}{}", if v.is_empty() { "" } else { " " }, name(&v)),
        None => format!("次数が {d} より落ちる向きは、F の {d} 次の部分が 0 になる v です（値は求められませんでした）"),
    }];
    let Some(p) = p else { return out };
    let g = family(f, p, [one.clone(), m]);
    // 向き v での違う根の数が、次数より小さいか
    let double = |g: &[Cx]| distinct(&trimmed(g.to_vec())).is_some_and(|(n, d)| n < d);
    let at = |g: &[Pc], m: &Slope| -> Option<bool> {
        match m {
            Slope::Exact(m) => Some(double(&g.iter().map(|q| q.at(std::slice::from_ref(m))).collect::<Vec<_>>())),
            // 判別式の根なので、次数が落ちていなければ重根
            Slope::Near(m) => Some(near_top(g, *m)),
        }
    };
    let disc = discriminant(&g);
    let up = {
        let g = family(f, p, [Poly::zero(1), one]);
        double(&g.iter().map(|q| q.as_constant().unwrap_or_else(Cx::zero)).collect::<Vec<_>>())
    };
    out.push(match disc {
        None => format!("重根になる向きは、F が {d} 次なので求めていません（3 次まで）"),
        Some(q) if q.is_zero() => "この p を通る直線では、どの向きでも重根になります".into(),
        Some(q) => match slopes(&line(&q)).map(|v| v.into_iter().filter(|m| at(&g, m) == Some(true)).collect::<Vec<_>>()) {
            Some(v) => {
                let v = list(Some(v), up).unwrap_or_default();
                format!("重根になる向き（直線が接するか、特異点を通る v）は{}{}", if v.is_empty() { "" } else { " " }, name(&v))
            }
            None => "重根になる向きは、判別式の根を求められませんでした".into(),
        },
    });
    out
}

fn near_top(g: &[Pc], m: C) -> bool {
    g.last().is_some_and(|q| q.map(&near).at(&[m]).norm() > 1e-9)
}

/// 角（スライダー・$\frac\pi6$）の三角関数・指数のある式か
fn waves(e: &Expr) -> bool {
    use crate::functions::Func;
    use crate::parser::{BinOp, Constant};
    match e {
        Expr::Call(Func::Cos | Func::Sin | Func::Exp, _) => true,
        Expr::Bin(BinOp::Pow, a, _) if matches!(**a, Expr::Const(Constant::E)) => true,
        Expr::Neg(a) => waves(a),
        Expr::Bin(_, a, b) => waves(a) || waves(b),
        _ => false,
    }
}

/// 集合 `⦃λ∣(λ∈ℂ)∧(F(p+λv)=0)⦄` の注と、角の文字が消える式なら、書き直した集合
fn told(set: &str, params: &Params) -> Option<(Option<String>, Option<String>, Vec<String>)> {
    let s = crate::views::complex_sets::written(|| crate::parser::parse_set(set, &crate::expand::names())).ok()?;
    let SetE::Builder { point: Expr::Var(l), cond } = &s else { return None };
    let (mut home, mut eq) = (false, None);
    for c in conjuncts(cond) {
        match c {
            Formula::In(Expr::Var(v), SetE::Numbers('ℂ')) if v == l => home = true,
            Formula::Chain(c) if c.rels == [Rel::Eq] && eq.is_none() => eq = Some((c.exprs[0].clone(), c.exprs[1].clone())),
            _ => return None,
        }
    }
    let (a, b) = eq.filter(|_| home)?;
    let names = [l.clone()];
    let open = RefCell::new(Vec::new());
    let r = Reader { names: &names, params, open: &open };
    let expand = |e: &Expr| crate::expand::expand(e, params).ok();
    let g = r.read(&expand(&a)?)?.sub(&r.read(&expand(&b)?)?);
    // 決めていない角が、式の整理で消える（cos² + sin² = 1）
    let mut text = None;
    // 根を全部正確に書けるとき、主張の行で使う並び
    let mut listed = None;
    let turned = [&a, &b].iter().any(|e| expand(e).is_some_and(|e| waves(&e)));
    let settled = turned && g.t.values().all(|c| c.exact().is_some());
    if !open.borrow().is_empty() || settled {
        let exact: Vec<(u32, Cx)> = g.t.iter().map(|(e, c)| Some((e[0], c.exact()?))).collect::<Option<_>>()?;
        let v = crate::views::written(l);
        let whole = Poly { n: 1, t: exact.iter().filter(|x| !x.1.is_zero()).map(|(k, c)| (vec![*k], c.clone())).collect_tree() };
        if whole.degree() > 0 {
            listed = numbers::all_roots(&line(&whole)).map(|r| format!("⦃{}⦄", r.iter().map(engine).collect::<Vec<_>>().join(",")));
        }
        let sum: Vec<String> = exact.iter().map(|(k, c)| format!("{}* {v} ^({k})", engine(c))).collect();
        text = Some(format!("⦃{v}∣({v}∈ℂ)∧({}=0)⦄", if sum.is_empty() { "0".into() } else { sum.join("+") }));
    }
    let mut notes = Vec::new();
    if !open.borrow().is_empty() {
        notes.push(format!("{} によらない式になります（cos² + sin² = 1 で整理しました）", open.borrow().iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", ")));
    }
    // F(p + λv) の形
    let call = [&a, &b].into_iter().find_map(|e| if let Expr::Apply { name, primes: 0, args } = e { Some((name.clone(), args.clone())) } else { None });
    if let Some((f, args)) = call {
        let at = match &args[..] {
            [one] => r.vector(&super::planes::spread(one, params))?,
            v => v.iter().map(|e| r.read(&expand(e)?)).collect::<Option<Vec<_>>>()?,
        };
        if at.len() < 2 || at.iter().any(|p| p.degree() > 1) || at.iter().all(|p| p.degree() == 0) {
            return text.map(|t| (Some(t), listed, notes));
        }
        let own: Vec<String> = (0..at.len()).map(|k| format!("#c{k}")).collect();
        let whole = Expr::Apply { name: f.clone(), primes: 0, args: own.iter().map(|n| Expr::Var(n.clone())).collect() };
        let other = if matches!(&a, Expr::Apply { name, .. } if *name == f) { &b } else { &a };
        let rf = Reader { names: &own, params, open: &open };
        let whole = rf.read(&expand(&whole)?)?.sub(&rf.read(&expand(other)?)?);
        let whole: Pc = Poly { n: own.len(), t: whole.t.iter().map(|(e, c)| Some((e.clone(), c.exact()?))).collect::<Option<_>>()? };
        let shown = (crate::expand::screen_name(l), crate::expand::screen_name(&f), whole.degree());
        // λ の次数: 0 でない係数の一番高い所
        let mut kept: Vec<(u32, Wave)> = Vec::new();
        for (e, c) in &g.t {
            if !c.is_zero()? {
                kept.push((e[0], c.clone()));
            }
        }
        let d = kept.iter().map(|x| x.0).max();
        let count = match d {
            None => format!("{} は、この直線の上でどこでも 0 です（直線の全体が入ります）", shown.1),
            Some(0) => format!("{} の入らない、0 でない定数になるので、根はありません（{} は {} 次）", shown.0, shown.1, shown.2),
            Some(d) => {
                let exact: Option<Vec<Cx>> = (0..=d).map(|k| kept.iter().find(|x| x.0 == k).map_or(Some(Cx::zero()), |x| x.1.exact())).collect();
                let n = exact.and_then(|c| distinct(&c)).map(|x| x.0);
                let n = match n {
                    Some(n) => format!("違う根は {n} 個"),
                    None => "違う根の数は、係数が小数の近似なので図の点の数で見てください".into(),
                };
                format!("{} の {d} 次方程式（{} は {} 次）: 重複を込めて {d} 個、{n}", shown.0, shown.1, shown.2)
            }
        };
        // 根が無い式は、空集合に（前は「像集合（近似）」と答えていた）
        match d {
            Some(0) => text = Some("∅".into()),
            None => text = Some(format!("⦃{0}∣{0}∈ℂ⦄", crate::views::written(l))),
            _ => {}
        }
        notes.push(count);
        if own.len() == 2 {
            let p: Option<Vec<Cx>> = at.iter().map(|q| q.t.get(&vec![0]).map_or(Some(Cx::zero()), Wave::exact)).collect();
            notes.extend(told_ways(&whole, p.as_deref()));
        }
    }
    (text.is_some() || !notes.is_empty()).then_some((text, listed, notes))
}

/// 行の中の根の集合に、注を足す
pub(super) fn row(page: &Page, line: &str) -> Option<(String, Told)> {
    let (mut now, mut from, mut any) = (line.to_string(), 0, false);
    let mut out = Told::default();
    while let Some(a) = now[from..].find('⦃').map(|k| from + k) {
        let end = a + matching(&now[a..])? + '⦄'.len_utf8();
        let set = now[a..end].to_string();
        let found = if set.contains('ℂ') && set.contains('=') { page.with(&set, |t| Ok(told(t, page.params))).ok().flatten() } else { None };
        from = a + '⦃'.len_utf8();
        if let Some((text, listed, notes)) = found {
            any = true;
            // 向きの注は、集合だけの行に
            let whole = a == 0 && end == now.len();
            let few = if whole { notes.len() } else { 1 };
            notes.into_iter().take(few).for_each(|n| out.note(n));
            if let Some(t) = listed.filter(|_| !whole).or(text) {
                now.replace_range(a..end, &t);
                from = a + t.len();
            }
        }
    }
    out.uses(super::planes::uses(page, line));
    any.then_some((now, out))
}
