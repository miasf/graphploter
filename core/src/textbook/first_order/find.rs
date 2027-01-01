//! 小さい集合の写像・同値関係で、条件が成り立って主張が成り立たないもの（反例）を探す

use super::{Claim, Form, Term};

/// 調べる場合の数の上限（時計でなく数で区切るので、どの機械でも同じ答え）
const MOST: u64 = 400_000;

/// 逆写像 f⁻¹ の、元の写像の番号
fn inverse_of(claim: &Claim, k: usize) -> Option<usize> {
    let name = claim.maps[k].0.strip_suffix("⁻¹")?;
    claim.maps.iter().position(|m| m.0 == name)
}

struct World<'a> {
    claim: &'a Claim,
    size: Vec<usize>,
    maps: Vec<Vec<usize>>,
    /// ∼ の、元ごとの類の番号
    class: Vec<usize>,
    /// 関係ごとの表（左の元 × 右の元の桁）
    rels: Vec<u32>,
    at: Vec<usize>,
}

impl World<'_> {
    fn value(&self, t: &Term) -> usize {
        match t {
            Term::Var(v) => self.at[*v],
            Term::App(f, a) => self.maps[*f][self.value(a)],
        }
    }

    fn holds(&mut self, f: &Form) -> bool {
        match f {
            Form::Equal(a, b) => self.value(a) == self.value(b),
            Form::Related(a, b) => self.class[self.value(a)] == self.class[self.value(b)],
            Form::Holds(r, a, b) => self.rels[*r] >> (self.value(a) * self.size[self.claim.rels[*r].2] + self.value(b)) & 1 == 1,
            Form::Not(a) => !self.holds(a),
            Form::And(v) => v.iter().all(|a| self.holds(a)),
            Form::Or(v) => v.iter().any(|a| self.holds(a)),
            Form::Each(all, v, a) => {
                for k in 0..self.size[self.claim.vars[*v]] {
                    self.at[*v] = k;
                    if self.holds(a) != *all {
                        return !*all;
                    }
                }
                *all
            }
        }
    }

    fn breaks(&mut self) -> bool {
        let claim = self.claim;
        claim.given.iter().all(|g| self.holds(g)) && !self.holds(&claim.goal)
    }

    fn told(&self) -> String {
        let claim = self.claim;
        let set = |n: usize| format!("{{{}}}", (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(", "));
        let mut out: Vec<String> = claim.spaces.iter().zip(&self.size).filter_map(|(n, s)| Some(format!("{} = {}", n.as_ref()?, set(*s)))).collect();
        if let Some(s) = claim.related {
            let n = self.size[s];
            let classes: Vec<String> = (0..n).filter(|k| self.class[*k] == *k).map(|k| format!("{{{}}}", (0..n).filter(|j| self.class[*j] == k).map(|j| (j + 1).to_string()).collect::<Vec<_>>().join(", "))).collect();
            out.push(format!("∼ の類が {}", classes.join("・")));
        }
        for (k, (name, _, to)) in claim.rels.iter().enumerate() {
            let pairs: Vec<String> = (0..32).filter(|j| self.rels[k] >> j & 1 == 1).map(|j| format!("({}, {})", j / self.size[*to] + 1, j % self.size[*to] + 1)).collect();
            out.push(if pairs.is_empty() { format!("{name} = ∅") } else { format!("{name} = {{{}}}", pairs.join(", ")) });
        }
        if out.is_empty() {
            out.push(format!("集合 {} の上", set(self.size.first().copied().unwrap_or(1))));
        } else if !claim.rels.is_empty() && claim.spaces.iter().all(Option::is_none) && claim.spaces.len() == 1 {
            out.insert(0, format!("集合 {} の上の関係", set(self.size[0])));
        }
        for (k, (name, from, to)) in claim.maps.iter().enumerate() {
            if name.ends_with("⁻¹") {
                continue;
            }
            // 名前の無い集合は、大きさも書く
            if claim.spaces[*from].is_none() || claim.spaces[*to].is_none() {
                out.push(format!("{name} は {} から {} への写像", set(self.size[*from]), set(self.size[*to])));
            }
            out.extend(self.maps[k].iter().enumerate().map(|(x, y)| format!("{name}({}) = {}", x + 1, y + 1)));
        }
        out.join("、")
    }
}

/// 番号の並びを 1 つ進める。終われば偽
fn next(v: &mut [usize], most: impl Fn(usize) -> usize) -> bool {
    for k in 0..v.len() {
        v[k] += 1;
        if v[k] < most(k) {
            return true;
        }
        v[k] = 0;
    }
    false
}

/// 類の番号の並びか（自分か、自分より前の代表を指す）
fn classes(v: &[usize]) -> bool {
    v.iter().enumerate().all(|(k, c)| *c <= k && v[*c] == *c)
}

pub(super) fn counter(claim: &Claim) -> Option<String> {
    let spaces = claim.spaces.len();
    let mut left = MOST;
    // 大きさの合計が小さい順
    let mut sizes: Vec<Vec<usize>> = Vec::new();
    let mut at = vec![0; spaces];
    loop {
        sizes.push(at.iter().map(|k| k + 1).collect());
        if !next(&mut at, |_| 3) {
            break;
        }
    }
    sizes.sort_by_key(|s| s.iter().sum::<usize>());
    for size in sizes {
        let cells: Vec<(usize, usize)> = claim.maps.iter().enumerate().filter(|(k, _)| inverse_of(claim, *k).is_none()).flat_map(|(k, (_, from, _))| (0..size[*from]).map(move |x| (k, x))).collect();
        let most = |k: usize| size[claim.maps[cells[k].0].2];
        let ways = (0..cells.len()).fold(1u64, |w, k| w.saturating_mul(most(k) as u64)).saturating_mul(claim.related.map_or(1, |s| [1, 2, 5][size[s] - 1])).saturating_mul(claim.rels.iter().fold(1u64, |w, (_, a, b)| w.saturating_mul(1 << (size[*a] * size[*b]))));
        if ways > left {
            continue;
        }
        left -= ways;
        let wide = claim.related.map_or(0, |s| size[s]);
        let mut class = vec![0; wide];
        loop {
            if classes(&class) {
                let mut w = World { claim, size: size.clone(), maps: claim.maps.iter().map(|m| vec![0; size[m.1]]).collect(), class: class.clone(), rels: vec![0; claim.rels.len()], at: vec![0; claim.vars.len()] };
                let mut all = vec![0; cells.len()];
                loop {
                    cells.iter().zip(&all).for_each(|((f, x), y)| w.maps[*f][*x] = *y);
                    let onto = (0..claim.maps.len()).all(|k| {
                        let Some(f) = inverse_of(claim, k) else { return true };
                        let back: Vec<Option<usize>> = (0..w.maps[k].len()).map(|y| w.maps[f].iter().position(|v| *v == y)).collect();
                        let fine = w.maps[f].len() == back.len() && back.iter().all(Option::is_some);
                        w.maps[k] = back.into_iter().map(|x| x.unwrap_or(0)).collect();
                        fine
                    });
                    loop {
                        if onto && w.breaks() {
                            return Some(w.told());
                        }
                        // 次の関係の組
                        let more = (0..claim.rels.len()).any(|r| {
                            w.rels[r] += 1;
                            let wide = size[claim.rels[r].1] * size[claim.rels[r].2];
                            let over = w.rels[r] >> wide == 1;
                            if over {
                                w.rels[r] = 0;
                            }
                            !over
                        });
                        if !more {
                            break;
                        }
                    }
                    if !next(&mut all, most) {
                        break;
                    }
                }
            }
            if !next(&mut class, |_| wide) {
                break;
            }
        }
    }
    None
}
