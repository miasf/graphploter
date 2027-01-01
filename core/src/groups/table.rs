//! 有限の群の演算表と、表だけで決まる計算（部分群・剰余類・共役類・中心・交換子・同型）。式の書き方は知らない。
//!
//! 元は番号 0, 1, …, n−1。部分集合は、小さい順に並べた番号の列 [`Part`]。

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::permutation as perm;

/// 演算表を作る元の数の上限（表は元の数の 2 乗の大きさ）
pub(crate) const MOST: usize = 2000;
/// 部分群の全部を数える元の数の上限
pub(crate) const LATTICE: usize = 360;

pub(crate) type Part = Vec<usize>;

/// 群の種類
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Kind {
    /// $\mathbb Z/n\mathbb Z$（和）
    Residues(i64),
    /// $(\mathbb Z/n\mathbb Z)^\times$（積）
    Units(i64),
    /// $\{1,-1\}$（積）
    Signs,
    /// $S_n$
    Symmetric(usize),
    /// 正 n 角形の回転と裏返し $D_n$（$2n$ 個）
    Dihedral(usize),
    /// 四元数群
    Quaternion,
    Product(Rc<Group>, Rc<Group>),
    /// 商群
    Quotient,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Group {
    /// 書き方（$S_3$・ℤ/6ℤ）
    pub name: String,
    pub kind: Kind,
    pub labels: Vec<String>,
    mul: Vec<u16>,
    inverse: Vec<u16>,
    pub unit: usize,
}

/// 元が多すぎるときの文
pub(crate) fn too_many(name: &str, n: f64) -> String {
    let n = if n < 9e15 { format!("{n}") } else { format!("およそ {n:.2e}") };
    format!("計算が大きすぎます: {name} の元は {n} 個あります（演算の表を作れるのは {MOST} 個まで）")
}

pub(crate) fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Group {
    fn new(name: String, kind: Kind, labels: Vec<String>, op: impl Fn(usize, usize) -> usize) -> Rc<Group> {
        let n = labels.len();
        let mut mul = Vec::with_capacity(n * n);
        for a in 0..n {
            mul.extend((0..n).map(|b| op(a, b) as u16));
        }
        let unit = (0..n).find(|e| (0..n).all(|a| mul[e * n + a] as usize == a)).unwrap_or(0);
        let inverse = (0..n).map(|a| (0..n).find(|b| mul[a * n + b] as usize == unit).unwrap_or(0) as u16).collect();
        Rc::new(Group { name, kind, labels, mul, inverse, unit })
    }

    /// 名前・元の書き方・演算で決めた群
    pub fn made(name: String, labels: Vec<String>, op: impl Fn(usize, usize) -> usize) -> Rc<Group> {
        Group::new(name, Kind::Quotient, labels, op)
    }

    /// 書き方の決まった群。表は覚えておく
    fn kept(name: String, make: impl FnOnce(String) -> Result<Rc<Group>, String>) -> Result<Rc<Group>, String> {
        thread_local! {
            static KEPT: RefCell<BTreeMap<String, Rc<Group>>> = const { RefCell::new(BTreeMap::new()) };
        }
        if let Some(g) = KEPT.with(|k| k.borrow().get(&name).cloned()) {
            return Ok(g);
        }
        let g = make(name.clone())?;
        KEPT.with(|k| {
            let mut k = k.borrow_mut();
            if k.len() > 40 {
                k.clear();
            }
            k.insert(name, g.clone());
        });
        Ok(g)
    }

    pub fn residues(n: i64) -> Result<Rc<Group>, String> {
        Group::kept(format!("ℤ/{n}ℤ"), |name| {
            let k = usize::try_from(n).ok().filter(|k| (1..=MOST).contains(k)).ok_or_else(|| too_many(&name, n as f64))?;
            Ok(Group::new(name, Kind::Residues(n), (0..k).map(|v| v.to_string()).collect(), |a, b| (a + b) % k))
        })
    }

    pub fn units(n: i64) -> Result<Rc<Group>, String> {
        Group::kept(format!("(ℤ/{n}ℤ)^×"), |name| {
            let all: Vec<i64> = (0..n).filter(|v| gcd(*v, n) == 1).collect();
            if all.len() > MOST {
                return Err(too_many(&name, all.len() as f64));
            }
            Ok(Group::new(name, Kind::Units(n), all.iter().map(ToString::to_string).collect(), |a, b| all.binary_search(&(all[a] * all[b] % n)).unwrap_or(0)))
        })
    }

    pub fn signs() -> Rc<Group> {
        Group::new("{1, −1}".into(), Kind::Signs, vec!["1".into(), "−1".into()], |a, b| a ^ b)
    }

    pub fn symmetric(n: usize) -> Result<Rc<Group>, String> {
        Group::kept(format!("S_{n}"), |name| {
            if n == 0 || n > perm::MAX {
                return Err(format!("{name} の番号は 1 から {} までにしてください", perm::MAX));
            }
            let size = perm::factorial(n);
            if size > MOST as u64 {
                return Err(too_many(&name, size as f64));
            }
            let all: Vec<Vec<usize>> = (1..=size).filter_map(|r| perm::unrank(n, r)).collect();
            let index: BTreeMap<&[usize], usize> = all.iter().enumerate().map(|(k, p)| (p.as_slice(), k)).collect_tree();
            Ok(Group::new(name, Kind::Symmetric(n), all.iter().map(|p| cycles(p)).collect(), |a, b| {
                let c: Vec<usize> = all[b].iter().map(|v| all[a][v - 1]).collect();
                index[c.as_slice()]
            }))
        })
    }

    /// 番号 k は $r^k$、n + k は $r^ks$（$sr=r^{-1}s$）
    pub fn dihedral(n: usize) -> Result<Rc<Group>, String> {
        Group::kept(format!("D_{n}"), |name| {
            if n == 0 || 2 * n > MOST {
                return Err(if n == 0 { "D_n の n は 1 以上の整数にしてください".into() } else { too_many(&name, 2.0 * n as f64) });
            }
            let turn = |k: usize, flip: bool| match (k, flip) {
                (0, false) => "e".into(),
                (0, true) => "s".into(),
                (1, f) => format!("r{}", if f { "s" } else { "" }),
                (k, f) => format!("r{}{}", raised(k), if f { "s" } else { "" }),
            };
            let labels = (0..2 * n).map(|k| turn(k % n, k >= n)).collect();
            Ok(Group::new(name, Kind::Dihedral(n), labels, |a, b| {
                let (i, f, j, g) = (a % n, a >= n, b % n, b >= n);
                let k = if f { (i + n - j) % n } else { (i + j) % n };
                k + if f != g { n } else { 0 }
            }))
        })
    }

    /// 1, −1, i, −i, j, −j, k, −k
    pub fn quaternion() -> Rc<Group> {
        let labels = ["1", "−1", "i", "−i", "j", "−j", "k", "−k"].map(String::from).to_vec();
        Group::new("Q_8".into(), Kind::Quaternion, labels, |a, b| {
            let (x, y) = (a / 2, b / 2);
            // ij = k・jk = i・ki = j、逆の順なら符号が替わる
            let (z, minus) = match (x, y) {
                (0, v) | (v, 0) => (v, false),
                (x, y) if x == y => (0, true),
                (x, y) => (6 - x - y, (x % 3) + 1 != y),
            };
            2 * z + ((a + b + usize::from(minus)) % 2)
        })
    }

    pub fn product(a: &Rc<Group>, b: &Rc<Group>) -> Result<Rc<Group>, String> {
        let name = format!("{} × {}", a.name, b.name);
        let n = a.len() * b.len();
        if n > MOST {
            return Err(too_many(&name, n as f64));
        }
        let m = b.len();
        let labels = (0..n).map(|k| format!("({}, {})", a.labels[k / m], b.labels[k % m].trim_matches(['(', ')']).to_string())).collect::<Vec<_>>();
        // 置換は括弧つきのまま
        let labels = if labels.iter().any(|l| l.contains(' ') && matches!(b.kind, Kind::Symmetric(_))) { (0..n).map(|k| format!("({}, {})", a.labels[k / m], b.labels[k % m])).collect() } else { labels };
        Ok(Group::new(name, Kind::Product(a.clone(), b.clone()), labels, |x, y| a.op(x / m, y / m) * m + b.op(x % m, y % m)))
    }

    pub fn len(&self) -> usize {
        self.labels.len()
    }

    pub fn op(&self, a: usize, b: usize) -> usize {
        self.mul[a * self.len() + b] as usize
    }

    pub fn inv(&self, a: usize) -> usize {
        self.inverse[a] as usize
    }

    /// 演算を + で書く群か
    pub fn additive(&self) -> bool {
        match &self.kind {
            Kind::Residues(_) => true,
            Kind::Product(a, b) => a.additive() && b.additive(),
            _ => false,
        }
    }

    /// 単位元の書き方
    pub fn unit_text(&self) -> &str {
        &self.labels[self.unit]
    }

    pub fn power(&self, a: usize, k: i64) -> usize {
        let base = if k < 0 { self.inv(a) } else { a };
        let steps = k.unsigned_abs() % self.order(a) as u64;
        (0..steps).fold(self.unit, |x, _| self.op(x, base))
    }

    /// 位数
    pub fn order(&self, a: usize) -> usize {
        let (mut x, mut k) = (a, 1);
        while x != self.unit {
            x = self.op(x, a);
            k += 1;
        }
        k
    }

    pub fn whole(&self) -> Part {
        (0..self.len()).collect()
    }

    pub fn conjugate(&self, g: usize, h: usize) -> usize {
        self.op(self.op(g, h), self.inv(g))
    }

    /// 元ごとの積の集合 $AB$
    pub fn times(&self, a: &[usize], b: &[usize]) -> Part {
        let mut on = vec![false; self.len()];
        a.iter().for_each(|x| b.iter().for_each(|y| on[self.op(*x, *y)] = true));
        (0..self.len()).filter(|k| on[*k]).collect()
    }

    /// 生成する部分群
    pub fn span(&self, gens: &[usize]) -> Part {
        let mut on = vec![false; self.len()];
        on[self.unit] = true;
        let mut queue = vec![self.unit];
        while let Some(x) = queue.pop() {
            for g in gens {
                let y = self.op(x, *g);
                if !on[y] {
                    on[y] = true;
                    queue.push(y);
                }
            }
        }
        (0..self.len()).filter(|k| on[*k]).collect()
    }

    /// 部分群でない理由（部分群なら None）
    pub fn defect(&self, h: &[usize]) -> Option<Defect> {
        if h.is_empty() {
            return Some(Defect::Empty);
        }
        let on = self.marks(h);
        for a in h {
            if let Some(b) = h.iter().find(|b| !on[self.op(*a, **b)]) {
                return Some(Defect::Product(*a, *b));
            }
        }
        h.iter().find(|a| !on[self.inv(**a)]).map(|a| Defect::Inverse(*a))
    }

    pub fn is_subgroup(&self, h: &[usize]) -> bool {
        self.defect(h).is_none()
    }

    pub fn marks(&self, h: &[usize]) -> Vec<bool> {
        let mut on = vec![false; self.len()];
        h.iter().for_each(|k| on[*k] = true);
        on
    }

    /// $ghg^{-1}\notin H$ となる g, h（正規なら None）
    pub fn abnormal(&self, h: &[usize], g: &[usize]) -> Option<(usize, usize)> {
        let on = self.marks(h);
        g.iter().find_map(|g| h.iter().find(|h| !on[self.conjugate(*g, **h)]).map(|h| (*g, *h)))
    }

    /// 剰余類の全部（`left` なら $gH$、違えば $Hg$）。小さい元の順
    pub fn cosets(&self, g: &[usize], h: &[usize], left: bool) -> Vec<Part> {
        let mut seen = vec![false; self.len()];
        let mut out = Vec::new();
        for x in std::iter::once(&self.unit).filter(|u| g.contains(u)).chain(g) {
            if seen[*x] {
                continue;
            }
            let c = if left { self.times(&[*x], h) } else { self.times(h, &[*x]) };
            c.iter().for_each(|k| seen[*k] = true);
            out.push(c);
        }
        out
    }

    /// 共役類の全部
    pub fn classes(&self, g: &[usize]) -> Vec<Part> {
        let mut seen = vec![false; self.len()];
        let mut out = Vec::new();
        for x in g {
            if !seen[*x] {
                let c = self.class(*x, g);
                c.iter().for_each(|k| seen[*k] = true);
                out.push(c);
            }
        }
        out
    }

    /// $\{gxg^{-1}\mid g\in G\}$
    pub fn class(&self, x: usize, g: &[usize]) -> Part {
        g.iter().map(|g| self.conjugate(*g, x)).collect::<BTreeSet<_>>().into_iter().collect()
    }

    /// S のどの元とも交換する G の元
    pub fn centralizer(&self, s: &[usize], g: &[usize]) -> Part {
        g.iter().copied().filter(|g| s.iter().all(|x| self.op(*g, *x) == self.op(*x, *g))).collect()
    }

    /// $gHg^{-1}=H$ となる G の元
    pub fn normalizer(&self, h: &[usize], g: &[usize]) -> Part {
        let on = self.marks(h);
        g.iter().copied().filter(|g| h.iter().all(|x| on[self.conjugate(*g, *x)])).collect()
    }

    pub fn commutator(&self, a: usize, b: usize) -> usize {
        self.op(self.op(a, b), self.op(self.inv(a), self.inv(b)))
    }

    /// 交換子 $aba^{-1}b^{-1}$ の生成する部分群
    pub fn commutators(&self, a: &[usize], b: &[usize]) -> Part {
        let gens: BTreeSet<usize> = a.iter().flat_map(|x| b.iter().map(|y| self.commutator(*x, *y))).collect();
        self.span(&gens.into_iter().collect::<Vec<_>>())
    }

    /// 少ない数の生成元（大きい位数の元から順に）
    pub fn generators(&self, h: &[usize]) -> Part {
        let mut out = Vec::new();
        let mut have = vec![self.unit];
        while have.len() < h.len() {
            let on = self.marks(&have);
            let next = h.iter().copied().filter(|k| !on[*k]).map(|k| (self.span(&out.iter().copied().chain([k]).collect::<Vec<_>>()), k)).max_by_key(|(s, k)| (s.len(), usize::MAX - k));
            let Some((s, k)) = next else { break };
            out.push(k);
            have = s;
        }
        out
    }

    /// 部分群の全部（元の数、番号の順）
    pub fn subgroups(&self, g: &[usize]) -> Result<Vec<Part>, String> {
        if g.len() > LATTICE {
            return Err(format!("計算が大きすぎます: 元が {} 個あるので、部分群をすべては数えられません（{LATTICE} 個まで）。1 つずつなら ⟨a, b⟩ と書いてください", g.len()));
        }
        let cyclic: BTreeSet<Part> = g.iter().map(|x| self.span(&[*x])).collect();
        let gens: Vec<(usize, Vec<bool>)> = cyclic.iter().map(|c| (c.iter().copied().find(|x| self.order(*x) == c.len()).unwrap_or(self.unit), self.marks(c))).collect();
        let mut found: BTreeSet<Part> = cyclic.clone();
        let mut queue: Vec<Part> = cyclic.into_iter().collect();
        while let Some(h) = queue.pop() {
            let on = self.marks(&h);
            let own = self.generators(&h);
            for (x, _) in gens.iter().filter(|(x, _)| !on[*x]) {
                let j = self.span(&own.iter().copied().chain([*x]).collect::<Vec<_>>());
                if found.insert(j.clone()) {
                    queue.push(j);
                }
            }
        }
        let mut out: Vec<Part> = found.into_iter().collect();
        out.sort_by(|a, b| (a.len(), a).cmp(&(b.len(), b)));
        Ok(out)
    }

    /// 部分群 `h` を、それだけの群と見る（元の番号は `h` の並びの順）
    pub fn restricted(&self, h: &[usize], name: String) -> Rc<Group> {
        let mut at = vec![0; self.len()];
        h.iter().enumerate().for_each(|(k, x)| at[*x] = k);
        Group::new(name, Kind::Quotient, h.iter().map(|x| self.labels[*x].clone()).collect(), |a, b| at[self.op(h[a], h[b])])
    }

    /// 正規部分群の剰余類の群
    pub fn quotient(&self, cosets: &[Part], name: String, labels: Vec<String>) -> Rc<Group> {
        let mut at = vec![0; self.len()];
        cosets.iter().enumerate().for_each(|(k, c)| c.iter().for_each(|x| at[*x] = k));
        Group::new(name, Kind::Quotient, labels, |a, b| at[self.op(cosets[a][0], cosets[b][0])])
    }

    /// 同型写像の 1 つ（元の番号の対応）。無ければ None。生成元の行き先を全部試す
    pub fn isomorphism(&self, other: &Group) -> Result<Option<Part>, String> {
        Ok(self.isomorphisms(other, true)?.1)
    }

    /// 自己同型の個数 $\lvert\operatorname{Aut}(G)\rvert$
    pub fn automorphisms(&self) -> Result<usize, String> {
        Ok(self.isomorphisms(self, false)?.0)
    }

    /// 同型写像の個数と、初めに見つけたもの（`first` なら 1 つ見つけたら止める）
    fn isomorphisms(&self, other: &Group, first: bool) -> Result<(usize, Option<Part>), String> {
        let mut count = 0;
        let mut found = None;
        let orders = |g: &Group| (0..g.len()).map(|a| g.order(a)).collect::<Vec<_>>();
        let (mine, theirs) = (orders(self), orders(other));
        let sorted = |v: &[usize]| { let mut v = v.to_vec(); v.sort_unstable(); v };
        if sorted(&mine) != sorted(&theirs) {
            return Ok((0, None));
        }
        let gens = self.generators(&self.whole());
        // 元の全部を、生成元を右から掛けて作る順
        let mut made = vec![(self.unit, usize::MAX, 0)];
        let mut seen = vec![false; self.len()];
        seen[self.unit] = true;
        let mut at = 0;
        while at < made.len() {
            let x = made[at].0;
            for (j, g) in gens.iter().enumerate() {
                let y = self.op(x, *g);
                if !seen[y] {
                    seen[y] = true;
                    made.push((y, x, j));
                }
            }
            at += 1;
        }
        let choices: Vec<Vec<usize>> = gens.iter().map(|g| (0..other.len()).filter(|k| theirs[*k] == mine[*g]).collect()).collect();
        let mut pick = vec![0; gens.len()];
        let mut work = 0usize;
        loop {
            let images: Vec<usize> = pick.iter().zip(&choices).map(|(k, c)| c[*k]).collect();
            work += self.len() * gens.len().max(1);
            if work > 60_000_000 {
                return Err("計算が大きすぎます: 同型かどうかを、すべての対応で調べることはできません".into());
            }
            let mut to = vec![usize::MAX; self.len()];
            let mut hit = vec![false; other.len()];
            let mut good = true;
            for (y, x, j) in &made {
                let v = if *x == usize::MAX { other.unit } else { other.op(to[*x], images[*j]) };
                good = !std::mem::replace(&mut hit[v], true);
                if !good {
                    break;
                }
                to[*y] = v;
            }
            if good && (0..self.len()).all(|x| gens.iter().zip(&images).all(|(g, i)| to[self.op(x, *g)] == other.op(to[x], *i))) {
                count += 1;
                found.get_or_insert(to);
                if first {
                    return Ok((count, found));
                }
            }
            let Some(k) = (0..pick.len()).find(|k| pick[*k] + 1 < choices[*k].len()) else { return Ok((count, found)) };
            pick[k] += 1;
            pick[..k].iter_mut().for_each(|p| *p = 0);
        }
    }
}

/// 部分群でない理由
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Defect {
    Empty,
    Product(usize, usize),
    Inverse(usize),
}

/// 置換の書き方（恒等置換は e）
pub(crate) fn cycles(p: &[usize]) -> String {
    let t = perm::cycles(p);
    if t == "id" { "e".into() } else { t }
}

/// 上付きの数
pub(crate) fn raised(k: usize) -> String {
    k.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c as usize - '0' as usize).unwrap_or(c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axioms(g: &Group) {
        let n = g.len();
        for a in 0..n {
            assert_eq!(g.op(a, g.unit), a, "{}", g.name);
            assert_eq!(g.op(a, g.inv(a)), g.unit, "{}", g.name);
            for b in 0..n {
                for c in 0..n {
                    assert_eq!(g.op(g.op(a, b), c), g.op(a, g.op(b, c)), "{}", g.name);
                }
            }
        }
    }

    #[test]
    fn tables_are_groups() {
        let (s3, z2) = (Group::symmetric(3).unwrap(), Group::residues(2).unwrap());
        for g in [Group::quaternion(), Group::dihedral(1).unwrap(), Group::dihedral(4).unwrap(), Group::dihedral(5).unwrap(), s3.clone(), Group::units(15).unwrap(), Group::signs(), Group::product(&s3, &z2).unwrap()] {
            axioms(&g);
        }
        let q = Group::quaternion();
        // ij = k、ji = −k、i² = −1
        assert_eq!((q.op(2, 4), q.op(4, 2), q.op(2, 2), q.op(4, 6), q.op(6, 2)), (6, 7, 1, 2, 4));
        // 右から合成: (1 2 3)(1 2) = (1 3)
        let at = |t: &str| s3.labels.iter().position(|l| l == t).unwrap();
        assert_eq!(s3.op(at("(1 2 3)"), at("(1 2)")), at("(1 3)"));
    }

    /// 部分群の数: ℤ/12 は約数の数 6、S_3 は 6、D_4 は 10、Q_8 は 6、S_4 は 30、ℤ/2×ℤ/2 は 5
    #[test]
    fn subgroups_are_counted() {
        let z2 = Group::residues(2).unwrap();
        for (g, n, normal) in [
            (Group::residues(12).unwrap(), 6, 6),
            (Group::symmetric(3).unwrap(), 6, 3),
            (Group::dihedral(4).unwrap(), 10, 6),
            (Group::quaternion(), 6, 6),
            (Group::symmetric(4).unwrap(), 30, 4),
            (Group::product(&z2, &z2).unwrap(), 5, 5),
            (Group::symmetric(5).unwrap(), 156, 3),
        ] {
            let all = g.subgroups(&g.whole()).unwrap();
            assert_eq!(all.len(), n, "{}", g.name);
            assert_eq!(all.iter().filter(|h| g.abnormal(h, &g.whole()).is_none()).count(), normal, "{}", g.name);
        }
        assert!(Group::symmetric(6).unwrap().subgroups(&(0..720).collect::<Vec<_>>()).unwrap_err().contains("720"));
    }

    #[test]
    fn isomorphic_or_not() {
        let z = |n| Group::residues(n).unwrap();
        let p = |a, b| Group::product(&z(a), &z(b)).unwrap();
        for (a, b, same) in [
            (z(6), p(2, 3), true),
            (z(4), p(2, 2), false),
            (Group::units(8).unwrap(), p(2, 2), true),
            (Group::units(5).unwrap(), z(4), true),
            (Group::dihedral(3).unwrap(), Group::symmetric(3).unwrap(), true),
            (Group::dihedral(4).unwrap(), Group::quaternion(), false),
            (z(6), Group::symmetric(3).unwrap(), false),
            (p(4, 4), Group::product(&p(2, 2), &z(4)).unwrap(), false),
        ] {
            let found = a.isomorphism(&b).unwrap();
            assert_eq!(found.is_some(), same, "{} {}", a.name, b.name);
            if let Some(f) = found {
                assert!((0..a.len()).all(|x| (0..a.len()).all(|y| f[a.op(x, y)] == b.op(f[x], f[y]))));
            }
        }
    }
}
