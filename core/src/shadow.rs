//! 4 次元以上の等式・不等式の連立の「範囲で重ねる」影 $\{p\mid\exists h\in[h_0,h_1]\ (p,h)\in X\}$（文書 44 の CN9・CN10 の残り）。
//!
//! 重ねる文字を 1 つずつ消し、残った関係を、範囲も回転も無い空間の連立として今までの道で描く（回転は、消す前に式に入れてある）。
//! 重ねる文字を使わない関係は $h$ を動かしても同じなので、そのまま残す。使う関係は、次の順で消す:
//!
//! - 整数の条件 $h\in\mathbb Z$（$\sin(\pi h)=0$）: 範囲の中の整数を 1 つずつ入れる
//! - 不等式だけ $G_1\le0,\dots,G_m\le0$: $\min_h\max_iG_i(p,h)\le0$（[`crate::sweep::sharp_minimum`]）
//! - 等式がある: 差の傾き $\partial_hE_2=\lambda\,\partial_hE_1$（$\lambda$ は定数）なら $E_2-\lambda E_1$ は $h$ を含まない。
//!   等式が $h$ の 1 次式（係数は定数）なら、解いた $h=g(p)$ をほかの関係に入れて $h_0\le g\le h_1$ を足す。
//!   等式 1 本だけが残れば $\min_hE\le0\le\max_hE$（中間値の定理。$E$ は $h$ について連続）
//! - どれにも当てはまらない連立（2 つの関係が同じ $h$ で成り立つかを決められない）は、断る

use crate::diff::sub;
use crate::equation::{coord_name, rotate_coords, Plot, Space};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Rel};
use crate::sweep::constant;

pub(crate) type Relation = (Expr, Rel, Expr);

/// 整数を 1 つずつ入れる数の上限（1 つの式に全部を入れるので、計算が止まらない守り）
const MOST_WHOLE: f64 = 400.0;

/// 影の関係の並び（いくつもあれば、その和集合）と、それを描く空間
pub(crate) struct Shadow {
    pub parts: Vec<Vec<Relation>>,
    pub space: Space,
}

/// 重ねる文字 1 つと、その範囲
struct Swept<'a> {
    name: &'a str,
    lo: f64,
    hi: f64,
    samples: usize,
}

pub(crate) fn uses(r: &Relation, name: &str) -> bool {
    r.0.uses_var(name) || r.2.uses_var(name)
}

/// 差 $G$（不等式は $G\le0$ の向き）
pub(crate) fn side((l, rel, r): &Relation) -> Expr {
    if matches!(rel, Rel::Gt | Rel::Ge) { sub(r.clone(), l.clone()) } else { sub(l.clone(), r.clone()) }
}

fn strict(rel: Rel) -> bool {
    matches!(rel, Rel::Lt | Rel::Gt)
}

fn put(e: &Expr, name: &str, v: &Expr) -> Expr {
    e.substitute(&|n: &str| (n == name).then(|| v.clone()))
}

const NEVER: Relation = (Expr::Num(1.0), Rel::Le, Expr::Num(0.0));

/// 整数の条件 $u\in\mathbb Z$ を書き直した $\sin(\pi u)=0$ の $u$
pub(crate) fn whole(l: &Expr, r: &Expr) -> Option<Expr> {
    let Expr::Call(Func::Sin, args) = l else { return None };
    let pi = |e: &Expr| matches!(e, Expr::Const(Constant::Pi));
    match (args.as_slice(), r) {
        ([Expr::Bin(BinOp::Mul, a, b)], Expr::Num(z)) if *z == 0.0 => pi(a).then(|| (**b).clone()).or_else(|| pi(b).then(|| (**a).clone())),
        _ => None,
    }
}

/// 散らした点での値。文字 `s` は範囲の中を、座標はいろいろな大きさで動かす。値の無い点は NaN。
/// 使わない座標も数えて、どの式でも k 番目は同じ点にする（2 つの式の値を比べるため）
fn scattered(e: &Expr, s: &Swept, consts: &Params) -> Option<Vec<f64>> {
    let mut names: Vec<String> = (0..12).map(coord_name).filter(|c| c != s.name && !consts.contains_key(c)).collect();
    names.push(s.name.to_string());
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    const N: usize = 48;
    let wave = |c: usize, k: usize| ((k as f64 + 0.37) * (2.399_963 + 0.271_828 * c as f64)).sin();
    let last = names.len() - 1;
    let col = |c: usize| (0..N).map(|k| if c == last { 0.5 * (s.lo + s.hi) + 0.499 * (s.hi - s.lo) * wave(c, k) } else { [0.3, 3.0, 30.0, 300.0][(k + c) % 4] * wave(c, k) + 0.041 }).collect();
    let cols: Vec<Vec<f64>> = (0..=last).map(col).collect();
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); N];
    Program::compile_with(e, &refs, consts).ok()?.eval_batch(&cols.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
    Some(out.into_iter().map(crate::eval::as_real).collect())
}

/// 差 e が、式の形から 1 次式 $ah+b(p)$ と分かり、a が 0 でない数なら (a, b)
fn affine(e: &Expr, name: &str, consts: &Params) -> Option<(f64, Expr)> {
    if crate::sweep::degree(e, name) != Some(1) {
        return None;
    }
    let a = constant(&crate::diff::diff(e, name).ok()?, consts).filter(|a| *a != 0.0)?;
    Some((a, put(e, name, &Expr::Num(0.0))))
}

/// $\partial_he_2=\lambda\,\partial_he_1$ となる定数 λ があれば、h を含まない $e_2-\lambda e_1$
fn combined(e1: &Expr, e2: &Expr, s: &Swept, consts: &Params) -> Option<Expr> {
    let d = [e1, e2].map(|e| crate::diff::diff(e, s.name).ok().and_then(|d| scattered(&d, s, consts)));
    let [Some(d1), Some(d2)] = d else { return None };
    // 値の無い点・桁のあふれた点は外して、十分な数で見る
    let (d1, d2): (Vec<f64>, Vec<f64>) = d1.into_iter().zip(d2).filter(|(a, b)| a.is_finite() && b.is_finite()).unzip();
    if d1.len() < 16 {
        return None;
    }
    let size = d1.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let k = d1.iter().position(|v| v.abs() >= 0.5 * size && size > 0.0)?;
    let raw = d2[k] / d1[k];
    let near = (raw * 12.0).round() / 12.0;
    let by = if (raw - near).abs() <= 1e-11 * raw.abs().max(1.0) { near } else { raw };
    if by == 0.0 || !d1.iter().zip(&d2).all(|(a, b)| (b - by * a).abs() <= 1e-11 * (b.abs() + (by * a).abs()) + 1e-300) {
        return None;
    }
    let g = sub(e2.clone(), if by == 1.0 { e1.clone() } else { Expr::Bin(BinOp::Mul, Box::new(Expr::Num(by)), Box::new(e1.clone())) });
    let free = put(&g, s.name, &Expr::Num(if s.lo <= 0.0 && s.hi >= 0.0 { 0.0 } else { 0.5 * (s.lo + s.hi) }));
    let (a, b, size) = (scattered(&g, s, consts)?, scattered(&free, s, consts)?, scattered(e2, s, consts)?);
    a.iter().zip(&b).zip(&size).filter(|((a, _), _)| a.is_finite()).all(|((a, b), s)| (a - b).abs() <= 1e-10 * (1.0 + s.abs())).then_some(free)
}

/// 左 − 右が、どの点でも（丸めの大きさの中で）0 か。$2x^2-2\cdot x^2$ のように、同じ式を差し引いた残り
fn balanced(e: &Expr, consts: &Params) -> bool {
    let Expr::Bin(BinOp::Sub, l, r) = e else { return false };
    let none = Swept { name: "", lo: 0.0, hi: 1.0, samples: 1 };
    let (Some(l), Some(r)) = (scattered(l, &none, consts), scattered(r, &none, consts)) else { return false };
    let seen: Vec<(f64, f64)> = l.into_iter().zip(r).filter(|(a, b)| a.is_finite() && b.is_finite() && a.abs() + b.abs() > 0.0).collect();
    seen.len() >= 24 && seen.iter().all(|(a, b)| (a - b).abs() <= 1e-12 * (a.abs() + b.abs()))
}

/// 文字 1 つを消した関係の並び（和集合）。消せなければ None
fn without(rels: &[Relation], s: &Swept, consts: &Params, rough: &mut bool) -> Option<Vec<Vec<Relation>>> {
    let (moving, mut out): (Vec<Relation>, Vec<Relation>) = rels.iter().cloned().partition(|r| uses(r, s.name));
    let only = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.iter().all(|n| n == s.name || crate::equation::coord_index(n).is_none() || consts.contains_key(n))
    };
    let (lattice, moving): (Vec<Relation>, Vec<Relation>) = moving.into_iter().partition(|r| r.1 == Rel::Eq && whole(&r.0, &r.2).is_some());
    if !lattice.is_empty() {
        // 重ねる文字だけの整数の条件 $ah+b\in\mathbb Z$: 入る値を並べる
        let mut hs: Option<Vec<f64>> = None;
        for r in &lattice {
            let u = whole(&r.0, &r.2).filter(&only)?;
            let (a, b) = affine(&u, s.name, consts)?;
            let b = constant(&b, consts)?;
            let near = |v: f64| (v - v.round()).abs() <= 1e-9 * (1.0 + v.abs());
            hs = Some(match hs {
                Some(v) => v.into_iter().filter(|h| near(a * h + b)).collect(),
                None => {
                    let (p, q) = (a * s.lo + b, a * s.hi + b);
                    let (p, q) = ((p.min(q) - 1e-9).ceil(), (p.max(q) + 1e-9).floor());
                    if q - p >= MOST_WHOLE {
                        return None;
                    }
                    (0..=((q - p).max(-1.0) as i64)).filter(|_| q >= p).map(|k| (p + k as f64 - b) / a).collect()
                }
            });
        }
        let hs = hs.unwrap_or_default();
        if hs.is_empty() {
            return Some(vec![vec![NEVER]]);
        }
        if moving.is_empty() {
            return Some(vec![out]);
        }
        let at = |h: f64| moving.iter().map(move |(l, rel, r)| (put(l, s.name, &Expr::Num(h)), *rel, put(r, s.name, &Expr::Num(h))));
        if moving.iter().any(|r| r.1 == Rel::Eq) {
            return Some(hs.into_iter().map(|h| out.iter().cloned().chain(at(h)).collect()).collect());
        }
        // 不等式だけなら $\min_h\max_iG_i$ の 1 本
        let all = hs.into_iter().map(|h| at(h).map(|r| side(&r)).reduce(|a, b| Expr::Call(Func::Max, vec![a, b]))).collect::<Option<Vec<_>>>()?;
        let g = halves(all, Func::Min)?;
        out.push((g, if moving.iter().all(|r| strict(r.1)) { Rel::Lt } else { Rel::Le }, Expr::Num(0.0)));
        return Some(vec![out]);
    }
    if moving.is_empty() {
        return Some(vec![out]);
    }
    if moving.iter().all(|r| r.1 != Rel::Eq) {
        let closed = moving.iter().any(|r| !strict(r.1));
        let wrap = moving.len() > 1;
        // 値の無い所は外（max でまとめると、値の無い条件が捨てられるため）
        let g = moving.iter().map(|r| if wrap { crate::diff::nan_outside(side(r), true) } else { side(r) }).reduce(|a, b| Expr::Call(Func::Max, vec![a, b]))?;
        let m = crate::sweep::sharp_minimum(&g, s.name, (s.lo, s.hi), s.samples, consts);
        *rough |= !m.exact;
        out.push((m.expr, if closed { Rel::Le } else { Rel::Lt }, Expr::Num(0.0)));
        return Some(vec![out]);
    }
    // 等式がある。差は、等式も不等式も「左 − 右」（不等式は ≤ 0 の向き）
    let mut left: Vec<(Expr, Rel)> = moving.iter().map(|r| (side(r), match r.1 { Rel::Eq => Rel::Eq, o if strict(o) => Rel::Lt, _ => Rel::Le })).collect();
    let zero = |e: Expr, rel: Rel| (e, rel, Expr::Num(0.0));
    // 1 次式の等式があれば、解いて入れる
    if let Some((k, (a, b))) = left.iter().enumerate().filter(|(_, e)| e.1 == Rel::Eq).find_map(|(k, e)| Some((k, affine(&e.0, s.name, consts)?))) {
        left.remove(k);
        let h = if a == -1.0 { b } else { Expr::Bin(BinOp::Div, Box::new(crate::diff::neg(b)), Box::new(Expr::Num(a))) };
        out.extend(left.into_iter().map(|(e, rel)| zero(put(&e, s.name, &h), rel)));
        out.push((Expr::Num(s.lo), Rel::Le, h.clone()));
        out.push((h, Rel::Le, Expr::Num(s.hi)));
        return Some(vec![out]);
    }
    // 重ねる文字だけの 1 次の不等式 $w>0$ は、重ねる範囲を狭める（含まない端は、影の縁の線だけの違いなので描き分けない）
    let (mut lo, mut hi, mut open) = (s.lo, s.hi, [false; 2]);
    left.retain(|(e, rel)| {
        let Some((a, b)) = Some(e).filter(|e| *rel != Rel::Eq && only(e)).and_then(|e| affine(e, s.name, consts)).and_then(|(a, b)| Some((a, constant(&b, consts)?))) else { return true };
        let t = -b / a;
        if a > 0.0 && t <= hi {
            (hi, open[1]) = (t, *rel == Rel::Lt);
        } else if a < 0.0 && t >= lo {
            (lo, open[0]) = (t, *rel == Rel::Lt);
        }
        false
    });
    if lo > hi || lo == hi && open != [false; 2] {
        return Some(vec![vec![NEVER]]);
    }
    let s = &Swept { name: s.name, lo, hi, samples: s.samples };
    // 差の傾きが比例する関係から、文字を消す
    for k in 0..left.len() {
        if left[k].1 != Rel::Eq {
            continue;
        }
        let rest: Option<Vec<Relation>> = left.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, (e, rel))| Some(zero(combined(&left[k].0, e, s, consts)?, *rel))).collect();
        let Some(rest) = rest else { continue };
        let e = &left[k].0;
        let low = crate::sweep::sharp_minimum(e, s.name, (s.lo, s.hi), s.samples, consts);
        let high = crate::sweep::sharp_minimum(&crate::diff::neg(e.clone()), s.name, (s.lo, s.hi), s.samples, consts);
        *rough |= !(low.exact && high.exact);
        out.extend(rest);
        out.extend([zero(low.expr, Rel::Le), zero(high.expr, Rel::Le)]);
        return Some(vec![out]);
    }
    None
}

/// 式の並びを、深さが浅くなるように 2 つずつまとめる
fn halves(mut v: Vec<Expr>, f: Func) -> Option<Expr> {
    while v.len() > 1 {
        v = v.chunks(2).map(|p| if let [a, b] = p { Expr::Call(f, vec![a.clone(), b.clone()]) } else { p[0].clone() }).collect();
    }
    v.pop()
}

/// 連立の関係が重ねる文字（回した後の、表示していない座標かスライダー）を使っていれば、消した関係。使っていなければ None
pub(crate) fn of(rels: &[Relation], params: &Params, space: &Space) -> Result<Option<Shadow>, String> {
    let ranged = space.ranged();
    if ranged.is_empty() {
        return Ok(None);
    }
    let rot = space.rotation_matrix();
    let turned = |e: &Expr| rot.as_ref().map_or_else(|| e.clone(), |m| rotate_coords(e, m, space));
    let first: Vec<Relation> = rels.iter().map(|(l, rel, r)| (turned(l), *rel, turned(r))).collect();
    if !first.iter().any(|r| ranged.iter().any(|(n, _, _)| uses(r, n))) {
        return Ok(None);
    }
    // 消す文字のほかの、表示していない座標の値
    let mut consts = space.with_hidden(params);
    for (n, lo, hi) in &ranged {
        consts.remove(n);
        if !(lo.is_finite() && hi.is_finite() && lo <= hi) {
            return Err(format!("{} を重ねる範囲は、小さいほうから大きいほうへ、有限の数で書いてください", crate::expand::screen_name(n)));
        }
    }
    let mut rough = Vec::new();
    let mut parts = vec![first];
    let mut left: Vec<_> = ranged.iter().collect();
    while !left.is_empty() {
        // 消せる文字から消す（1 つを消すと、ほかが消せるようになることがある）
        let done = left.iter().enumerate().find_map(|(k, (n, lo, hi))| {
            let mut near = false;
            let s = Swept { name: n, lo: *lo, hi: *hi, samples: space.samples };
            let next = parts.iter().map(|p| without(p, &s, &consts, &mut near)).collect::<Option<Vec<_>>>()?;
            Some((k, next.concat(), near))
        });
        let Some((k, next, near)) = done else {
            return Err("この等式の連立の射影は、まだ描けません（重ねる文字を消せませんでした。断面にしてください）".into());
        };
        if near {
            rough.push(crate::expand::screen_name(&left[k].0).to_string());
        }
        parts = next;
        left.remove(k);
    }
    if !rough.is_empty() {
        crate::expand::add_note(&format!("{} の範囲を {} 等分した点と、その間の放物線での近似", rough.join("・"), space.samples));
    }
    // 数だけになった関係（x + y = w, 2x + 2y = 2w の 0 = 0 など）は、ここで決める
    for p in &mut parts {
        let mut never = false;
        p.retain(|r| match constant(&side(r), &consts).or_else(|| balanced(&side(r), &consts).then_some(0.0)) {
            Some(v) => {
                let holds = match r.1 {
                    Rel::Eq => v.abs() <= 1e-12,
                    o if strict(o) => v < 0.0,
                    _ => v <= 1e-12,
                };
                never |= !holds;
                false
            }
            None => true,
        });
        if never {
            *p = vec![NEVER];
        }
    }
    Ok(Some(Shadow { parts, space: unturned(space) }))
}

/// 重ねる文字のうち、1 次の等式（係数は定数）で決まるものだけを消した連立と、残りの文字だけを重ねる空間。有限の範囲は、決まった値の不等式として残す。
/// 範囲が無限でもよい。1 つも消せなければ None
pub(crate) fn straight(rels: &[Relation], params: &Params, space: &Space) -> Option<(Vec<Relation>, Space)> {
    let rot = space.rotation_matrix();
    let turned = |e: &Expr| rot.as_ref().map_or_else(|| e.clone(), |m| rotate_coords(e, m, space));
    let mut left: Vec<Relation> = rels.iter().map(|(l, rel, r)| (turned(l), *rel, turned(r))).collect();
    let mut ranged = space.ranged();
    let mut consts = space.with_hidden(params);
    ranged.iter().for_each(|(n, _, _)| {
        consts.remove(n);
    });
    let before = ranged.len();
    while let Some((j, k, (a, b))) = ranged.iter().enumerate().find_map(|(j, (n, _, _))| {
        left.iter().enumerate().filter(|(_, r)| r.1 == Rel::Eq && whole(&r.0, &r.2).is_none()).find_map(|(k, r)| Some((j, k, affine(&side(r), n, &consts)?)))
    }) {
        let (name, lo, hi) = ranged.remove(j);
        left.remove(k);
        let h = if a == -1.0 { b } else { Expr::Bin(BinOp::Div, Box::new(crate::diff::neg(b)), Box::new(Expr::Num(a))) };
        for r in left.iter_mut().filter(|r| uses(r, &name)) {
            *r = (put(&r.0, &name, &h), r.1, put(&r.2, &name, &h));
        }
        if lo.is_finite() {
            left.push((Expr::Num(lo), Rel::Le, h.clone()));
        }
        if hi.is_finite() {
            left.push((h, Rel::Le, Expr::Num(hi)));
        }
    }
    if ranged.len() == before || left.is_empty() {
        return None;
    }
    let mut less = unturned(space);
    for (n, lo, hi) in ranged {
        match crate::equation::coord_index(&n).filter(|&k| k < less.ranges.len()) {
            Some(k) => less.ranges[k] = Some((lo, hi)),
            None => less.param_ranges.push((n, lo, hi)),
        }
    }
    Some((left, less))
}

/// 回転も重ねる範囲も無い空間（影の式に、もう入れてある）
fn unturned(space: &Space) -> Space {
    let mut plain = space.clone();
    plain.rotation.iter_mut().for_each(|a| *a = 0.0);
    plain.ranges.iter_mut().for_each(|r| *r = None);
    plain.param_ranges.clear();
    plain
}

/// [`of`] で消せない連立の影を、多項式の消去（[`crate::complex_shadow::swept`]）で。消せなければ None
pub(crate) fn exact(rels: &[Relation], params: &Params, space: &Space) -> Option<Shadow> {
    let rot = space.rotation_matrix();
    let turned = |e: &Expr| rot.as_ref().map_or_else(|| e.clone(), |m| rotate_coords(e, m, space));
    let own: Vec<Relation> = rels.iter().map(|(l, rel, r)| (turned(l), *rel, turned(r))).collect();
    let ranged = space.ranged();
    let mut consts = space.with_hidden(params);
    ranged.iter().for_each(|(n, _, _)| {
        consts.remove(n);
    });
    let s = crate::complex_shadow::swept::of(&own, &ranged, &consts)?;
    if s.loose {
        crate::expand::add_note("境目の点・線だけの違いは、描き分けていません");
    }
    if s.rounded {
        crate::expand::add_note("係数を小数に丸めた式の射影");
    }
    Some(Shadow { parts: s.parts, space: unturned(space) })
}

/// 影の図は、回転を式に入れてある。回す前の形・元の座標の式で描く道（画面が回転をもう一度かける）を外す
pub(crate) fn settled(plot: Plot) -> Plot {
    match plot {
        Plot::System { base, eqs, cuts, strict, faces, exact, scene, subst, .. } => {
            Plot::System { base, eqs, cuts, strict, faces, exact, gpu: None, local: None, scene, subst }
        }
        Plot::Multi(parts) => Plot::Multi(parts.into_iter().map(settled).collect()),
        p => p,
    }
}
