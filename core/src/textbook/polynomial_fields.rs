//! 条件の行（$\nabla\cdot\mathbf E=0$・$\nabla\times\mathbf E=-\frac{\partial\mathbf B}{\partial t}$ などの、導関数の 1 次の等式）を全部満たし、確かめる等式を満たさない場を、
//! 多項式の中から探す。係数を未知数とした連立 1 次方程式を有理数で解くので、見つけた場は条件を正確に満たす。
//! 見つからないときは何も言わない（ほかの場が反例かもしれない）

use std::collections::BTreeMap;

use super::jets::{symbols, Ring};
use crate::eval::Params;
use crate::exact::diff::{diff, subst_checked};
use crate::exact::num::{rat_of_literal, Rat};
use crate::exact::term::{add, mul, pow, Term};

/// 多項式の次数（低い方から試す）
const DEGREES: [u8; 3] = [1, 2, 3];
/// 未知数の数の上限
const MOST: usize = 420;
/// 決めていない定数に入れる数
const VALUES: [i64; 8] = [2, 3, 5, 7, 11, 13, 17, 19];
const POINT: [i64; 4] = [1, 2, 3, 1];

type Powers = Vec<u8>;

fn monomials(axes: usize, degree: u8) -> Vec<Powers> {
    let mut out: Vec<Powers> = vec![Vec::new()];
    for _ in 0..axes {
        out = out.into_iter().flat_map(|p| {
            let left = degree - p.iter().sum::<u8>();
            (0..=left).map(move |k| {
                let mut p = p.clone();
                p.push(k);
                p
            })
        }).collect();
    }
    out.sort_by_key(|p| p.iter().sum::<u8>());
    out
}

/// 単項式の導関数: 係数と、残りの累乗
fn derived(p: &Powers, order: &[u8]) -> Option<(i64, Powers)> {
    let mut scale = 1i64;
    let mut left = p.clone();
    for (e, o) in left.iter_mut().zip(order) {
        if *e < *o {
            return None;
        }
        (0..*o).for_each(|k| scale *= i64::from(*e - k));
        *e -= *o;
    }
    Some((scale, left))
}

/// 連立 1 次方程式（右辺 0）の解の基底
fn kernel(mut rows: Vec<Vec<Rat>>, width: usize) -> Vec<Vec<Rat>> {
    let mut pivots: Vec<usize> = Vec::new();
    let mut done = 0;
    for c in 0..width {
        let Some(k) = (done..rows.len()).find(|&k| rows[k][c] != Rat::ZERO) else { continue };
        rows.swap(done, k);
        let head = rows[done][c].clone();
        rows[done].iter_mut().for_each(|v| *v = v.clone() / head.clone());
        let pivot = rows[done].clone();
        for (k, row) in rows.iter_mut().enumerate() {
            if k == done || row[c] == Rat::ZERO {
                continue;
            }
            let by = row[c].clone();
            for (v, p) in row.iter_mut().zip(&pivot).skip(c) {
                if *p != Rat::ZERO {
                    *v = v.clone() - by.clone() * p.clone();
                }
            }
        }
        pivots.push(c);
        done += 1;
    }
    (0..width).filter(|c| !pivots.contains(c)).map(|free| {
        let mut v = vec![Rat::ZERO; width];
        v[free] = Rat::ONE;
        for (k, p) in pivots.iter().enumerate() {
            v[*p] = Rat::ZERO - rows[k][free].clone();
        }
        v
    }).collect()
}

/// `laws` が全部 0 で、`gaps` のどれかが 0 でない場の文
pub(super) fn counterexample(ring: &Ring, laws: &[Term], gaps: &[Term], params: &Params) -> Option<String> {
    let all: Vec<&Term> = laws.iter().chain(gaps).collect();
    let mut names: Vec<String> = all.iter().flat_map(|t| symbols(t)).collect();
    names.sort();
    names.dedup();
    if names.iter().any(|n| ring.outer_of(n).is_some()) {
        return None;
    }
    let constants: Vec<(String, Term)> = names.iter().filter(|n| ring.jet_of(n).is_none() && !ring.axes.contains(n)).enumerate().map(|(k, n)| {
        let v = match params.get(n) {
            Some(c) => Term::Num(rat_of_literal(c.re).filter(|_| c.im == 0.0)?),
            None => Term::int(*VALUES.get(k)?),
        };
        Some((n.clone(), v))
    }).collect::<Option<_>>()?;
    let fixed = |t: &Term| -> Option<Term> { constants.iter().try_fold(t.clone(), |t, (n, v)| subst_checked(&t, n, v).ok()) };
    let mut functions: Vec<(String, usize)> = names.iter().filter_map(|n| ring.jet_of(n)).map(|j| (j.name, j.part)).collect();
    functions.sort();
    functions.dedup();
    // 条件を、導関数の 1 次式（係数は数）と、定数の項に
    let mut read: Vec<(Vec<(usize, Vec<u8>, Rat)>, Rat)> = Vec::new();
    for law in laws {
        let law = fixed(law)?;
        let (mut parts, mut rest) = (Vec::new(), law.clone());
        for s in symbols(&law) {
            let j = ring.jet_of(&s)?;
            let c = crate::exact::commands::expand(&diff(&law, &s).ok()?);
            parts.push((functions.iter().position(|f| f.0 == j.name && f.1 == j.part)?, j.order, c.as_rat()?.clone()));
            rest = subst_checked(&rest, &s, &Term::zero()).ok()?;
        }
        read.push((parts, rest.as_rat()?.clone()));
    }
    let shifted = read.iter().any(|r| r.1 != Rat::ZERO);
    DEGREES.into_iter().find_map(|degree| {
        let shapes = monomials(ring.axes.len(), degree);
        let width = functions.len() * shapes.len() + 1;
        if width > MOST {
            return None;
        }
        // 最後の未知数は、定数の項に掛かる 1
        let mut rows: Vec<Vec<Rat>> = Vec::new();
        for (parts, rest) in &read {
            let mut by: BTreeMap<Powers, Vec<Rat>> = BTreeMap::new();
            let mut put = |p: Powers, at: usize, v: Rat| {
                let row = by.entry(p).or_insert_with(|| vec![Rat::ZERO; width]);
                row[at] = row[at].clone() + v;
            };
            put(vec![0; ring.axes.len()], width - 1, rest.clone());
            for (f, order, c) in parts {
                for (k, p) in shapes.iter().enumerate() {
                    if let Some((scale, left)) = derived(p, order) {
                        put(left, f * shapes.len() + k, c.clone() * Rat::from(scale));
                    }
                }
            }
            rows.extend(by.into_values());
        }
        let basis = kernel(rows, width);
        let (one, flat): (Vec<Vec<Rat>>, Vec<Vec<Rat>>) = basis.into_iter().partition(|v| v[width - 1] != Rat::ZERO);
        let sum = |a: &[Rat], b: &[Rat]| a.iter().zip(b).map(|(a, b)| a.clone() + b.clone()).collect::<Vec<Rat>>();
        // 1 つずつ → 2 つの和 → 全部の和
        let whole = flat.iter().enumerate().fold(vec![Rat::ZERO; width], |a, (k, b)| a.iter().zip(b).map(|(a, b)| a.clone() + b.clone() * Rat::from((k % 5 + 1) as i64)).collect());
        let mut tries: Vec<Vec<Rat>> = flat.clone();
        tries.extend(flat.iter().enumerate().flat_map(|(k, a)| flat[k + 1..].iter().take(6).map(|b| sum(a, b)).collect::<Vec<_>>()).take(200));
        tries.push(whole);
        if shifted {
            let base: Vec<Rat> = one.first().map(|v| v.iter().map(|a| a.clone() / v[width - 1].clone()).collect())?;
            tries = std::iter::once(base.clone()).chain(tries.iter().map(|t| sum(&base, t))).collect();
        }
        let gaps: Vec<Term> = gaps.iter().map(&fixed).collect::<Option<_>>()?;
        tries.into_iter().find_map(|v| {
            let value = |f: usize, order: &[u8]| -> Rat {
                shapes.iter().enumerate().fold(Rat::ZERO, |a, (k, p)| {
                    let c = &v[f * shapes.len() + k];
                    match derived(p, order).filter(|_| *c != Rat::ZERO) {
                        Some((scale, left)) => a + c.clone() * Rat::from(left.iter().zip(POINT).fold(scale, |a, (e, x)| a * x.pow(u32::from(*e)))),
                        None => a,
                    }
                })
            };
            let gap = gaps.iter().find_map(|g| {
                let mut t = g.clone();
                for s in symbols(g) {
                    let to = match ring.jet_of(&s) {
                        Some(j) => value(functions.iter().position(|f| f.0 == j.name && f.1 == j.part)?, &j.order),
                        None => Rat::from(POINT[ring.axes.iter().position(|a| *a == s)?]),
                    };
                    t = subst_checked(&t, &s, &Term::Num(to)).ok()?;
                }
                crate::exact::commands::expand(&t).as_rat().filter(|q| **q != Rat::ZERO).cloned()
            })?;
            let polynomial = |f: usize| -> Option<String> {
                let t = add(shapes.iter().enumerate().map(|(k, p)| mul(std::iter::once(Term::Num(v[f * shapes.len() + k].clone())).chain(ring.axes.iter().zip(p).map(|(a, e)| pow(Term::Sym(a.clone()), Term::int(i64::from(*e))))).collect())).collect());
                crate::exact::plain::text(&t)
            };
            let mut shown: Vec<String> = constants.iter().filter(|c| !params.contains_key(&c.0)).map(|(n, v)| Some(format!("{} = {}", crate::expand::screen_name(n), crate::exact::plain::text(v)?))).collect::<Option<_>>()?;
            let mut done: Vec<&String> = Vec::new();
            for (name, _) in &functions {
                if done.contains(&name) {
                    continue;
                }
                done.push(name);
                let face = crate::expand::screen_name(name);
                if ring.vectors.contains(name) {
                    let parts: Vec<String> = (0..if ring.flat { 2 } else { 3 }).map(|k| match functions.iter().position(|f| f.0 == *name && f.1 == k) {
                        Some(f) => polynomial(f),
                        None => Some("0".into()),
                    }).collect::<Option<_>>()?;
                    shown.push(format!("{face} = ({})", parts.join(", ")));
                } else {
                    shown.push(format!("{face} = {}", polynomial(functions.iter().position(|f| f.0 == *name)?)?));
                }
            }
            let point: Vec<String> = POINT.iter().take(ring.axes.len()).map(i64::to_string).collect();
            Some(format!("{} なら、({}) = ({}) で 左 − 右 = {}", shown.join("、"), ring.axes.join(", "), point.join(", "), crate::exact::plain::text(&Term::Num(gap))?))
        })
    })
}
