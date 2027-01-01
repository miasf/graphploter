//! 複素数の曲線 $f(z,w)=0$ と球面 $\lvert z\rvert^2+\lvert w\rvert^2=r^2$ の交わり（特異点のリンク）を、立体射影して 3D の曲線に描く。
//!
//! 成分の数・軸のまわりを回る回数・絡み数は、たどった曲線から数える（[`fieldnum::links`]）。
//! 全部の項の重みがそろう式（$z^p+w^q$・同次の式）では、どの成分も円の作用の軌道なので見落としが無い。ほかの式では、見つけた分だと書く

use fieldnum::trees::CollectTree as _;
use fieldnum::links::{link_with, linking, pole, windings, Loop, Point, Poly2, C};
use num_complex::Complex64;
use std::collections::BTreeMap;

use super::words::decimal;
use crate::eval::{Params, Program};
use crate::parser::{BinOp, Constant, Expr};
use crate::scene::{Layer, Role, Scene, P3};
use crate::views::Row;

/// 2 つの文字の多項式（指数の組 → 係数）
pub(super) type Terms = BTreeMap<(usize, usize), Complex64>;

/// 2 つの文字の複素数の係数の多項式
pub(super) fn polynomial(e: &Expr, vars: &[String; 2], params: &Params) -> Option<Terms> {
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    if !used.iter().any(|v| vars.contains(v)) {
        let mut out = [Complex64::new(0.0, 0.0)];
        let p = Program::compile_with(e, &[], params).ok()?;
        p.eval_batch(&[], &mut out);
        return out[0].is_finite().then(|| [((0, 0), out[0])].into());
    }
    let add = |mut a: Terms, b: Terms, k: f64| {
        for (e, c) in b {
            *a.entry(e).or_default() += c * k;
        }
        a
    };
    let mul = |a: &Terms, b: &Terms| {
        let mut out = Terms::new();
        for (e, c) in a {
            for (f, d) in b {
                *out.entry((e.0 + f.0, e.1 + f.1)).or_default() += c * d;
            }
        }
        out
    };
    let sub = |e: &Expr| polynomial(e, vars, params);
    let mut out = match e {
        Expr::Var(v) => [(if *v == vars[0] { (1, 0) } else { (0, 1) }, Complex64::new(1.0, 0.0))].into(),
        Expr::Neg(a) => add(Terms::new(), sub(a)?, -1.0),
        Expr::Bin(op, a, b) => match op {
            BinOp::Add => add(sub(a)?, sub(b)?, 1.0),
            BinOp::Sub => add(sub(a)?, sub(b)?, -1.0),
            BinOp::Mul => mul(&sub(a)?, &sub(b)?),
            BinOp::Div => {
                let d = sub(b)?;
                let c = d.get(&(0, 0)).filter(|c| d.len() == 1 && c.norm() > 0.0)?.inv();
                mul(&sub(a)?, &[((0, 0), c)].into())
            }
            BinOp::Pow => {
                let k = sub(b)?;
                let k = k.get(&(0, 0)).filter(|c| k.len() == 1 && c.im == 0.0 && c.re >= 0.0 && c.re.fract() == 0.0)?.re as u32;
                let a = sub(a)?;
                // 1 つの項のべきは、指数と係数だけで。項が 2 つ以上なら、指数より多くの項になる
                if let (1, Some((e, c))) = (a.len(), a.iter().next()) {
                    let c = c.powu(k);
                    let e = (e.0.checked_mul(k as usize)?, e.1.checked_mul(k as usize)?);
                    return c.is_finite().then(|| [(e, c)].into());
                }
                if k >= 20_000 {
                    return None;
                }
                (0..k).try_fold(Terms::from([((0, 0), Complex64::new(1.0, 0.0))]), |p, _| {
                    crate::exact::spend((p.len() * a.len()) as u64);
                    (p.len() < 20_000).then(|| mul(&p, &a))
                })?
            }
        },
        _ => return None,
    };
    out.retain(|_, c| c.norm() > 0.0);
    Some(out)
}

/// 等式「左 − 右 = 0」が球面 $\lvert z\rvert^2+\lvert w\rvert^2=r^2$ と同じ集合か。`Some(None)` は、球面の式だが半径が正でない
pub(super) fn radius(e: &Expr, vars: &[String; 2], params: &Params) -> Option<Option<f64>> {
    let number = |c: Complex64| Expr::Bin(BinOp::Add, Box::new(Expr::Num(c.re)), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(c.im)), Box::new(Expr::Const(Constant::I)))));
    let at = |z: Complex64, w: Complex64| -> Option<f64> {
        let e = e.substitute(&|v| (*v == vars[0]).then(|| number(z)).or_else(|| (*v == vars[1]).then(|| number(w))));
        let mut out = [Complex64::new(0.0, 0.0)];
        Program::compile_with(&e, &[], params).ok()?.eval_batch(&[], &mut out);
        let v = out[0];
        (v.is_finite() && v.im.abs() <= 1e-9 * (1.0 + v.re.abs())).then_some(v.re)
    };
    let ways = [(0.3, 0.2, 1.7), (0.9, 1.1, -0.4), (0.0, 0.0, 0.8), (0.5, -2.0, 2.9), (1.0, 0.7, 0.0), (0.7, 3.0, 0.3)].map(|(a, s, t): (f64, f64, f64)| {
        let a = a * std::f64::consts::FRAC_PI_2;
        (Complex64::from_polar(a.cos(), s), Complex64::from_polar(a.sin(), t))
    });
    // どの向きでも、原点からの距離の 2 乗の 1 次式 aN + b
    let sizes = [0.5, 1.3, 3.1];
    let mut line: Option<(f64, f64)> = None;
    for (z, w) in ways {
        let v: Vec<f64> = sizes.iter().map(|t| at(z * *t, w * *t)).collect::<Option<_>>()?;
        let n = sizes.map(|t| t * t);
        let a = (v[1] - v[0]) / (n[1] - n[0]);
        let b = v[0] - a * n[0];
        let scale = v.iter().fold(a.abs(), |m, x| m.max(x.abs()));
        if a == 0.0 || (a * n[2] + b - v[2]).abs() > 1e-9 * scale || line.is_some_and(|(p, q)| (p - a).abs() > 1e-9 * scale || (q - b).abs() > 1e-9 * scale) {
            return None;
        }
        line = Some((a, b));
    }
    let (a, b) = line?;
    Some(Some(-b / a).filter(|n| *n > 0.0).map(f64::sqrt))
}

/// 重み $(a,b)$ で全部の項がそろうか（$ai+bj$ が一定の正の整数 a, b があるか）
pub(super) fn weighted(t: &Terms) -> bool {
    let keys: Vec<(i64, i64)> = t.keys().map(|k| (k.0 as i64, k.1 as i64)).collect();
    let first = keys[0];
    let mut way: Option<(i64, i64)> = None;
    keys.iter().all(|k| {
        let d = (k.0 - first.0, k.1 - first.1);
        if d == (0, 0) {
            return true;
        }
        match way {
            // 指数の差は、いつも同じ向きで、左右の符号が逆
            None => {
                way = Some(d);
                d.0.signum() * d.1.signum() < 0
            }
            Some(w) => w.0 * d.1 == w.1 * d.0,
        }
    })
}

/// $z^p+cw^q$ の形なら、その p と q
fn pair(t: &Terms) -> Option<(usize, usize)> {
    let keys: Vec<&(usize, usize)> = t.keys().collect();
    match keys[..] {
        [(0, q), (p, 0)] if *p > 0 && *q > 0 => Some((*p, *q)),
        _ => None,
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// 回る回数 (m, n) の結び目の名前
fn knot(m: i64, n: i64) -> String {
    let (a, b) = (m.abs().min(n.abs()), m.abs().max(n.abs()));
    match (a, b) {
        (2, 3) => "三葉結び目（三つ葉。ほどけない輪）".into(),
        (0 | 1, _) => "ほどける輪（自明な結び目）".into(),
        _ => format!("({a}, {b}) 型のトーラス結び目"),
    }
}

/// 2 つの等式（左 − 右）が、曲線と球面なら、その絵。`letters` は文字の名前
pub(super) fn scene(row: &Row, eqs: &[Expr; 2], vars: &[String; 2]) -> Option<Scene> {
    let read = |a: usize, b: usize| -> Option<(Terms, Option<f64>)> {
        let r = radius(&eqs[b], vars, row.params)?;
        let t = polynomial(&eqs[a], vars, row.params)?;
        t.keys().any(|k| *k != (0, 0)).then_some((t, r))
    };
    let (t, r) = read(0, 1).or_else(|| read(1, 0))?;
    let Some(r) = r else {
        let mut s = Scene::new(KIND);
        s.note("成分の数: 球面の半径が正でないので、交わりの曲線はありません");
        s.note("絡み数: 曲線が無いので、ありません");
        s.note("立体射影: 曲線が無いので、していません");
        // 半径を動かしても注の数が変わらないように
        if let Some(f) = rational(&t) {
            s.note(crate::varieties::shells::note(crate::varieties::shells::table(&f).as_ref(), "ρ"));
        }
        return Some(s);
    };
    let lens = super::around::Lens::new(row);
    let place = |p: Point, n: Point| lens.stereo(p, n, r);
    let exact = rational(&t);
    let more = if exact.is_some() { crate::varieties::shells::seeds(r) } else { Vec::new() };
    let mut s = picture(&t, r, vars, &place, &more).0;
    // 本数の変わる半径の表（係数が有理数の式だけ）
    if let Some(f) = exact {
        shells(&mut s, &f, r, &place);
    }
    Some(s)
}

/// 球面の半径と本数の表を注に足し、今の半径が境目にあるときの文と図を直す
fn shells(s: &mut Scene, f: &crate::exact::mpoly::MPoly, r: f64, place: &dyn Fn(Point, Point) -> P3) {
    use crate::varieties::shells::{note, table, Place, Table};
    let t = table(f);
    let own = match t.as_ref().map(|t| t.place(r)) {
        Some(Place::Between(0)) => Some("成分の数: 0 本。球面は曲線と交わりません（厳密）".to_string()),
        Some(Place::On(l, a, b)) => {
            if let Some([p, q]) = l.circle {
                let ring: Loop = (0..=180).map(|k| {
                    let (c, d) = (std::f64::consts::TAU * f64::from(k) / 180.0).sin_cos();
                    let x = [0, 1, 2, 3].map(|i| p[i] * d + q[i] * c);
                    [[x[0], x[1]], [x[2], x[3]]]
                }).collect();
                let way = pole(std::slice::from_ref(&ring), r);
                let line: Vec<P3> = ring.iter().map(|x| place(*x, way)).collect();
                s.lines = vec![Layer::new(Role::Main, &line)];
            }
            Some(format!("成分の数: {}。半径が境目の値 {} なので、球面が曲線に接しています", Table::at(l, a, b), l.text))
        }
        _ => None,
    };
    if let (Some(own), Some(first)) = (own, s.notes.first_mut()) {
        *first = own;
    }
    s.note(note(t.as_ref(), "ρ"));
}

const KIND: &str = "絡み目（複素数の曲線と球面の交わりの立体射影）";

/// 輪と、その立体射影
type Loops = (Vec<Loop>, Vec<Vec<[f64; 3]>>);

/// 半径 r の球面で切った絵。`place` は、球面の点と極の向きから画面の点。たどれなければ、輪は None
pub(super) fn picture(t: &Terms, r: f64, vars: &[String; 2], place: &dyn Fn(Point, Point) -> P3, more: &[Point]) -> (Scene, Option<Loops>) {
    let [z, w] = [&vars[0], &vars[1]].map(|v| crate::expand::screen_name(v));
    let mut s = Scene::new(KIND);
    // 重なった成分は、1 つにしてからたどる
    let list: Vec<(usize, usize, C)> = simple(t).iter().map(|(k, c)| (k.0, k.1, [c.re, c.im])).collect();
    let job = crate::timing::job();
    let Some(loops) = link_with(&Poly2::new(&list), r, more, &|| job.out_of_time()) else {
        s.note("成分の数: 決められませんでした（球面が曲線に接しているか、特異点を通っています。半径を変えてください）");
        s.note("絡み数: 曲線をたどれなかったので、決められません");
        s.note("立体射影: 曲線をたどれなかったので、していません");
        return (s, None);
    };
    let way = pole(&loops, r);
    let pole = way.map(|c| [c[0] * r, c[1] * r]);
    let flat: Vec<Vec<[f64; 3]>> = loops.iter().map(|l| l.iter().map(|p| fieldnum::links::flat(*p, way, r)).collect()).collect();
    for (k, l) in loops.iter().enumerate() {
        let mut p: Vec<P3> = l.iter().map(|q| place(*q, way)).collect();
        p.extend(p.first().copied());
        s.line(Layer::new(Role::Main, &p).tone(k as u8).named(&if flat.len() > 1 { format!("成分 {}", k + 1) } else { String::new() }));
    }
    let n = loops.len();
    let turns: Vec<Option<(i64, i64)>> = loops.iter().map(|l| match windings(l) { [Some(a), Some(b)] => Some((a, b)), _ => None }).collect();
    let how = match pair(t) {
        Some((p, q)) => format!("（たどった曲線から数えた。gcd({p}, {q}) = {} と{}）", gcd(p as i64, q as i64), if gcd(p as i64, q as i64) == n as i64 { "同じ" } else { "違うので、近似が足りません" }),
        None if weighted(t) => "（たどった曲線から数えた）".into(),
        None => "（12 本の半直線から探して、たどれた分。小さい輪を見落としているかもしれません）".into(),
    };
    let mut first = format!("成分の数: {n} 本{how}");
    if let Some(Some((a, b))) = turns.first().filter(|t| n > 0 && turns.iter().all(|u| u == *t)) {
        first.push_str(&format!("。{}{z} = 0 の軸のまわりを {a} 回、{w} = 0 の軸のまわりを {b} 回まわる", if n > 1 { "どの成分も、" } else { "" }));
        if gcd(*a, *b) == 1 && weighted(t) {
            first.push_str(&format!("{}", if n > 1 { format!("（1 本だけなら {}）", knot(*a, *b)) } else { format!("、{}", knot(*a, *b)) }));
        }
    }
    s.note(first);
    let mut numbers: Vec<(usize, usize, Option<i64>)> = Vec::new();
    for a in 0..n {
        for b in a + 1..n {
            numbers.push((a, b, linking(&flat[a], &flat[b])));
        }
    }
    let same = numbers.first().map(|x| x.2).filter(|v| v.is_some() && numbers.iter().all(|y| y.2 == *v)).flatten();
    s.note(match (n, same) {
        (0, _) => "絡み数: 曲線が見つからないので、ありません".into(),
        (1, _) => "絡み数: 成分が 1 本なので、ありません".into(),
        (2, Some(v)) => format!("絡み数: {v}（図の交わりを符号つきで数えた。向きは、球の中の曲線の縁の向き）"),
        (_, Some(v)) => format!("絡み数: どの 2 本の間も {v}（図の交わりを符号つきで数えた。向きは、球の中の曲線の縁の向き）"),
        _ => {
            let one = |(a, b, v): &(usize, usize, Option<i64>)| format!("{} と {} は {}", a + 1, b + 1, v.map_or("決められません".into(), |v| v.to_string()));
            format!("絡み数: 成分 {}", numbers.iter().map(one).collect::<Vec<_>>().join("、"))
        }
    });
    let show = |c: C| {
        let part = |v: f64| if v.abs() < 1e-12 { 0.0 } else { v };
        match (part(c[0]), part(c[1])) {
            (a, 0.0) => decimal(a),
            (0.0, b) if decimal(b) == "1" => "i".into(),
            (0.0, b) => format!("{}i", decimal(b)),
            (a, b) => format!("{} + ({}i)", decimal(a), decimal(b)),
        }
    };
    s.note(format!("球面の点 ({}, {}) からの立体射影です（半径 {} の球面の赤道は、大きさが変わりません）", show(pole[0]), show(pole[1]), decimal(r)));
    (s, Some((loops, flat)))
}

/// 係数が有理数で書ける式
fn rational(t: &Terms) -> Option<crate::exact::mpoly::MPoly> {
    let mut p = crate::exact::mpoly::MPoly::zero(2);
    for (k, c) in t {
        if c.im != 0.0 {
            return None;
        }
        p.t.insert(vec![k.0 as u32, k.1 as u32], crate::exact::num::rat_of_literal(c.re)?);
    }
    Some(p)
}

/// 重なった因数を 1 つにした式（係数が有理数で書けるときだけ。ほかは、そのまま）
fn simple(t: &Terms) -> Terms {
    let exact = || -> Option<Terms> {
        let q = super::zeros::squarefree(&rational(t)?)?;
        Some(q.t.iter().map(|(e, c)| ((e[0] as usize, e[1] as usize), Complex64::new(c.to_f64().value(), 0.0))).collect_tree())
    };
    exact().unwrap_or_else(|| t.clone())
}
