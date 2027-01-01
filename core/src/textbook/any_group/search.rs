//! 小さい有限群での反例探し。条件を全部満たし、結論だけが成り立たない元の組を、群の小さい順に全部調べる。
//!
//! 見つかった組は、群の演算表でそのまま計算したものなので、確かな反例。見つからなくても、真とは言わない

use std::rc::Rc;

use super::{Exponent, Letters, S, W};
use crate::groups::table::Group;

/// 調べる積の数の上限
const WORK: usize = 4_000_000;

struct Env<'a> {
    g: &'a Group,
    at: Vec<usize>,
    counts: Vec<i64>,
    work: usize,
}

impl Env<'_> {
    fn exponent(&self, p: &Exponent) -> i64 {
        p.iter().map(|(m, c)| c * m.iter().map(|k| self.counts[*k]).product::<i64>()).sum()
    }

    fn value(&mut self, w: &W) -> usize {
        self.work += 1;
        match w {
            W::Unit => self.g.unit,
            W::Letter(k) => self.at[*k],
            W::Mul(v) => v.iter().fold(self.g.unit, |x, w| {
                let y = self.value(w);
                self.g.op(x, y)
            }),
            W::Pow(a, p) => {
                let a = self.value(a);
                let k = self.exponent(p);
                if k == -1 { self.g.inv(a) } else { self.g.power(a, k) }
            }
        }
    }

    fn holds(&mut self, s: &S) -> bool {
        match s {
            S::Eq(a, b) => self.value(a) == self.value(b),
            S::And(v) => v.iter().all(|s| self.holds(s)),
            S::Or(v) => v.iter().any(|s| self.holds(s)),
            S::Not(a) => !self.holds(a),
            S::Implies(a, b) => !self.holds(a) || self.holds(b),
            S::Iff(a, b) => self.holds(a) == self.holds(b),
            S::All(k, b) => (0..self.g.len()).all(|x| {
                self.at[*k] = x;
                self.holds(b)
            }),
            S::Some(k, b) => (0..self.g.len()).any(|x| {
                self.at[*k] = x;
                self.holds(b)
            }),
        }
    }
}

pub(super) fn groups(cyclic: bool) -> Vec<Rc<Group>> {
    let turn = |n: i64| Group::residues(n).ok();
    let small = |k: usize| Group::symmetric(k).ok();
    if cyclic {
        return (2..=8).filter_map(turn).collect();
    }
    let four = turn(2).and_then(|a| Group::product(&a, &a).ok());
    let eight = four.as_ref().and_then(|f| Group::product(f, &turn(2)?).ok());
    let even = small(4).map(|s| {
        let all: Vec<usize> = s.whole().into_iter().filter(|x| s.order(*x) % 2 == 1 || s.whole().iter().any(|y| s.op(*y, *y) == *x && *y != *x)).collect();
        s.restricted(&s.span(&all), "A_4".into())
    });
    // 3 の冪の、交換しない群（対角が 1 の上三角行列。成分は 3 で割った余り）
    let heis = Group::made("𝔽₃ の、対角が 1 の 3 次上三角行列の群".into(), (0..27).map(|k| format!("(x, y, z) = ({}, {}, {})", k % 3, k / 3 % 3, k / 9)).collect(), |a, b| {
        let (x, y, z) = (a % 3, a / 3 % 3, a / 9);
        let (u, v, w) = (b % 3, b / 3 % 3, b / 9);
        (x + u) % 3 + 3 * ((y + v) % 3) + 9 * ((z + w + x * v) % 3)
    });
    [turn(2), turn(3), turn(4), four, turn(5), turn(6), small(3), eight, Group::dihedral(4).ok(), Some(Group::quaternion()), Group::dihedral(5).ok(), even, small(4), Some(heis)].into_iter().flatten().collect()
}

/// 自由な文字（量化していない文字）の番号
fn loose(s: &S, bound: &mut Vec<usize>, out: &mut Vec<usize>) {
    match s {
        S::Eq(a, b) => {
            let mut all = Vec::new();
            super::collect(a, &mut all);
            super::collect(b, &mut all);
            all.into_iter().filter(|k| !bound.contains(k)).for_each(|k| if !out.contains(&k) { out.push(k) });
        }
        S::All(k, b) | S::Some(k, b) => {
            bound.push(*k);
            loose(b, bound, out);
            bound.pop();
        }
        S::Not(b) => loose(b, bound, out),
        S::And(v) | S::Or(v) => v.iter().for_each(|s| loose(s, bound, out)),
        S::Implies(a, b) | S::Iff(a, b) => [a, b].into_iter().for_each(|s| loose(s, bound, out)),
    }
}

/// 反例の文
pub(super) fn against(given: &[S], own: &S, letters: &Letters, cyclic: bool) -> Option<String> {
    // 「ならば」の左は条件に、外の ∀ は自由な文字に
    let (mut given, mut own) = (given.to_vec(), own.clone());
    loop {
        own = match own {
            S::Implies(a, b) => {
                given.push(*a);
                *b
            }
            S::All(_, b) => *b,
            s => {
                own = s;
                break;
            }
        }
    }
    let free = |s: &S| {
        let mut out = Vec::new();
        loose(s, &mut Vec::new(), &mut out);
        out
    };
    let mut names: Vec<usize> = given.iter().chain([&own]).flat_map(free).collect();
    names.sort_unstable();
    names.dedup();
    let (closed, open): (Vec<&S>, Vec<&S>) = given.iter().partition(|s| free(s).is_empty());
    let mut work = 0;
    for g in groups(cyclic) {
        let mut env = Env { g: &g, at: vec![g.unit; letters.names.len()], counts: vec![1; letters.counts.len()], work };
        let counts: Vec<Vec<i64>> = letters.counts.iter().map(|(_, natural)| if *natural { vec![1, 2, 3, 4, 5, 6] } else { vec![2, 3, -1, 1, -2, 4, 5, 6, 0] }).collect();
        let mut pick = vec![0usize; counts.len()];
        'counts: loop {
            env.counts = pick.iter().zip(&counts).map(|(k, v)| v[*k]).collect();
            if closed.iter().all(|s| env.holds(s)) {
                let total = g.len().checked_pow(names.len() as u32)?;
                for code in 0..total {
                    let mut c = code;
                    for k in &names {
                        env.at[*k] = c % g.len();
                        c /= g.len();
                    }
                    if open.iter().all(|s| env.holds(s)) && !env.holds(&own) {
                        // 内側の量化で書き換わった文字を戻す
                        let mut c = code;
                        let mut shown = vec![format!("{} = {}", letters.group, g.name)];
                        for k in &names {
                            let label = &g.labels[c % g.len()];
                            shown.push(format!("{} = {}", crate::expand::screen_name(&letters.names[*k]), if label == "()" { "e" } else { label }));
                            c /= g.len();
                        }
                        shown.extend(letters.counts.iter().zip(&env.counts).map(|((n, _), v)| format!("{} = {v}", crate::expand::screen_name(n))));
                        return Some(shown.join("、"));
                    }
                    if env.work > WORK {
                        return None;
                    }
                }
            }
            for (k, v) in pick.iter_mut().zip(&counts) {
                *k += 1;
                if *k < v.len() {
                    continue 'counts;
                }
                *k = 0;
            }
            break;
        }
        work = env.work;
    }
    None
}
