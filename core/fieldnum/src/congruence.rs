//! イデアル・フィルター・合同と商・準同型・表現（文書 32 の BA6）。式を知らない純粋な関数だけを置く。
//!
//! 代数は番号の表 [`Finite`]。元の集まりは番号の小さい順の並びで返す。
//!
//! - 有限の束のイデアル（下に閉じ、∨ に閉じ、空でない集まり）は、どれも「1 つの元の下の全部」になる: 有限個の元の ∨ が、その集まりのいちばん上の元。
//!   だから候補は元の数だけで、2ⁿ 個の部分集合を調べなくてよい。候補が本当にイデアルかは、[`is_ideal`] が定義の条件で確かめる
//! - 商は、同じ類の元で演算しても同じ類になるか（合同か）を全部の組で確かめてから、類の代表の番号で表を作る

use crate::finite_algebra::Finite;

/// 同値関係でない理由（番号）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Broken {
    Reflexive(usize),
    /// a ∼ b だが b ∼ a でない
    Symmetric(usize, usize),
    /// a ∼ b・b ∼ c だが a ∼ c でない
    Transitive(usize, usize, usize),
}

/// 関係の表 `t[a][b]` が同値関係でない、最初の理由（同値関係なら None）
pub fn not_equivalence(t: &[Vec<bool>]) -> Option<Broken> {
    let n = t.len();
    if let Some(a) = (0..n).find(|&a| !t[a][a]) {
        return Some(Broken::Reflexive(a));
    }
    let pairs = || (0..n).flat_map(|a| (0..n).map(move |b| (a, b)));
    if let Some((a, b)) = pairs().find(|&(a, b)| t[a][b] && !t[b][a]) {
        return Some(Broken::Symmetric(a, b));
    }
    // 対称で反射的なら、a ∼ b のとき 2 つの行が全部同じことが、推移と同じ
    pairs().filter(|&(a, b)| t[a][b]).find_map(|(a, b)| (0..n).find(|&c| t[b][c] && !t[a][c]).map(|c| Broken::Transitive(a, b, c)))
}

fn members(f: &Finite, keep: impl Fn(u32) -> bool) -> Vec<u32> {
    (0..f.n as u32).filter(|&x| keep(x)).collect()
}

fn marks(f: &Finite, set: &[u32]) -> Vec<bool> {
    let mut m = vec![false; f.n];
    set.iter().for_each(|&x| m[x as usize] = true);
    m
}

/// イデアルでない理由
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotIdeal {
    /// 0 が入っていない（空の集まりも）
    NoZero,
    /// a, b は入るが a ∨ b（フィルターなら a ∧ b）が入らない
    Join(u32, u32),
    /// a は入るが、その下（上）の b が入らない
    Down(u32, u32),
}

/// 集まり `set` が、下に閉じて（`b ≤ a` なら入る）∨ に閉じ、0 を含むか。含まなければ、最初の理由。`zero` はいちばん下の元
pub fn not_ideal(f: &Finite, set: &[u32], zero: u32) -> Option<NotIdeal> {
    closed(f, set, zero, &|a, b| f.join(a, b), &|b, a| f.le(b, a))
}

/// 集まり `set` が、上に閉じて ∧ に閉じ、1 を含むか。含まなければ、最初の理由
pub fn not_filter(f: &Finite, set: &[u32], one: u32) -> Option<NotIdeal> {
    closed(f, set, one, &|a, b| f.meet(a, b), &|b, a| f.le(a, b))
}

fn closed(f: &Finite, set: &[u32], end: u32, op: &dyn Fn(u32, u32) -> u32, toward: &dyn Fn(u32, u32) -> bool) -> Option<NotIdeal> {
    let m = marks(f, set);
    if !m[end as usize] {
        return Some(NotIdeal::NoZero);
    }
    let pairs = || set.iter().flat_map(|&a| set.iter().map(move |&b| (a, b)));
    if let Some((a, b)) = pairs().find(|&(a, b)| !m[op(a, b) as usize]) {
        return Some(NotIdeal::Join(a, b));
    }
    set.iter().find_map(|&a| (0..f.n as u32).find(|&b| toward(b, a) && !m[b as usize]).map(|b| NotIdeal::Down(a, b)))
}

/// 束でない理由: $a\land b=a$ で決めた順序で、∧ が最大の下界（∨ が最小の上界）でない最初の組。束なら None。
/// 束の法則（交換・結合・吸収・べき等）を全部みたすことと同じ
pub fn not_lattice(f: &Finite) -> Option<(char, u32, u32)> {
    let words = f.n.div_ceil(64);
    let set = |keep: &dyn Fn(u32) -> bool| {
        let mut m = vec![0u64; words];
        (0..f.n as u32).filter(|&x| keep(x)).for_each(|x| m[x as usize / 64] |= 1 << (x % 64));
        m
    };
    let down: Vec<Vec<u64>> = (0..f.n as u32).map(|a| set(&|x| f.le(x, a))).collect();
    let up: Vec<Vec<u64>> = (0..f.n as u32).map(|a| set(&|x| f.le(a, x))).collect();
    // 2 つの元の下界の全部が、a ∧ b の下の全部と同じ
    let both = |s: &[Vec<u64>], a: usize, b: usize, m: u32| s[a].iter().zip(&s[b]).zip(&s[m as usize]).all(|((x, y), z)| x & y == *z);
    let pairs = || (0..f.n).flat_map(|a| (0..f.n).map(move |b| (a, b)));
    // 順序が反対称: 下の全部が同じ元は 1 つだけ
    let twice = pairs().find(|&(a, b)| a < b && down[a] == down[b]);
    if let Some((a, b)) = twice.or_else(|| pairs().find(|&(a, b)| !both(&down, a, b, f.meet(a as u32, b as u32)))) {
        return Some(('∧', a as u32, b as u32));
    }
    pairs().find(|&(a, b)| !both(&up, a, b, f.join(a as u32, b as u32))).map(|(a, b)| ('∨', a as u32, b as u32))
}

/// 束のイデアルの全部（元の少ない順）。0 が無ければ空
pub fn ideals(f: &Finite) -> Vec<Vec<u32>> {
    let Some(zero) = f.zero else { return Vec::new() };
    sorted((0..f.n as u32).map(|a| members(f, |x| f.le(x, a))).filter(|s| not_ideal(f, s, zero).is_none()).collect())
}

/// 束のフィルターの全部（元の少ない順。全体も入る）。1 が無ければ空
pub fn filters(f: &Finite) -> Vec<Vec<u32>> {
    let Some(one) = f.one else { return Vec::new() };
    sorted((0..f.n as u32).map(|a| members(f, |x| f.le(a, x))).filter(|s| not_filter(f, s, one).is_none()).collect())
}

/// 超フィルターの全部: 0 を含まないフィルターで、どの x についても x か ¬x が入るもの。¬ が無ければ None
pub fn ultrafilters(f: &Finite) -> Option<Vec<Vec<u32>>> {
    let not = f.not.as_ref()?;
    let zero = f.zero?;
    Some(
        filters(f)
            .into_iter()
            .filter(|s| {
                let m = marks(f, s);
                !m[zero as usize] && (0..f.n).all(|x| m[x] || m[not[x] as usize])
            })
            .collect(),
    )
}

fn sorted(mut v: Vec<Vec<u32>>) -> Vec<Vec<u32>> {
    v.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    v.dedup();
    v
}

/// $a\oplus b=(a\land\lnot b)\lor(\lnot a\land b)$。¬ が無ければ None
pub fn xor(f: &Finite, a: u32, b: u32) -> Option<u32> {
    let not = f.not.as_ref()?;
    Some(f.join(f.meet(a, not[b as usize]), f.meet(not[a as usize], b)))
}

/// $x\sim y\iff x\oplus y\in I$ の類。元ごとの類の番号（類は、いちばん小さい元の順）。¬ が無ければ None、同値関係でなければ、その理由
pub fn cosets(f: &Finite, ideal: &[u32]) -> Option<Result<Vec<u32>, Broken>> {
    let m = marks(f, ideal);
    let table: Vec<Vec<bool>> = (0..f.n as u32).map(|a| (0..f.n as u32).map(|b| xor(f, a, b).map(|x| m[x as usize])).collect()).collect::<Option<_>>()?;
    if let Some(w) = not_equivalence(&table) {
        return Some(Err(w));
    }
    let mut of = vec![u32::MAX; f.n];
    let mut next = 0;
    for a in 0..f.n {
        if of[a] == u32::MAX {
            (a..f.n).filter(|&b| table[a][b]).for_each(|b| of[b] = next);
            next += 1;
        }
    }
    Some(Ok(of))
}

/// 商を作れない理由: 同じ類の元 a・b と、c を演算した結果が違う類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clash {
    pub sign: char,
    pub a: u32,
    pub b: u32,
    pub c: u32,
}

/// 類 `of`（元ごとの番号）の上の代数。演算が類で決まらなければ、その組
pub fn quotient(f: &Finite, of: &[u32]) -> Result<Finite, Clash> {
    let n = of.iter().max().map_or(0, |m| *m as usize + 1);
    // 類の、最初の元
    let first: Vec<u32> = (0..n as u32).map(|c| of.iter().position(|x| *x == c).unwrap_or(0) as u32).collect();
    let binary = |sign: char, t: &[u32]| -> Result<Vec<u32>, Clash> {
        let at = |a: u32, b: u32| of[t[a as usize * f.n + b as usize] as usize];
        for b in 0..f.n as u32 {
            let a = first[of[b as usize] as usize];
            for c in 0..f.n as u32 {
                if at(a, c) != at(b, c) || at(c, a) != at(c, b) {
                    return Err(Clash { sign, a, b, c });
                }
            }
        }
        Ok(first.iter().flat_map(|a| first.iter().map(|b| at(*a, *b)).collect::<Vec<_>>()).collect())
    };
    let not = match &f.not {
        None => None,
        Some(t) => {
            for b in 0..f.n as u32 {
                let a = first[of[b as usize] as usize];
                if of[t[a as usize] as usize] != of[t[b as usize] as usize] {
                    return Err(Clash { sign: '¬', a, b, c: a });
                }
            }
            Some(first.iter().map(|a| of[t[*a as usize] as usize]).collect())
        }
    };
    let mut designated = vec![false; n];
    f.designated.iter().zip(of).filter(|d| *d.0).for_each(|(_, c)| designated[*c as usize] = true);
    Ok(Finite {
        n,
        meet: binary('∧', &f.meet)?,
        join: binary('∨', &f.join)?,
        not,
        imp: f.imp.as_ref().map(|t| binary('⇒', t)).transpose()?,
        zero: f.zero.map(|z| of[z as usize]),
        one: f.one.map(|o| of[o as usize]),
        designated,
    })
}

/// 直積（元の番号は $a\cdot m+b$。$m$ は 2 つ目の元の数）。片方にしか無い演算は、無しにする
pub fn product(f: &Finite, g: &Finite) -> Finite {
    let m = g.n as u32;
    let all: Vec<(u32, u32)> = (0..f.n as u32).flat_map(|a| (0..m).map(move |b| (a, b))).collect();
    let binary = |s: &[u32], t: &[u32]| -> Vec<u32> {
        all.iter().flat_map(|(a, b)| all.iter().map(|(c, d)| s[*a as usize * f.n + *c as usize] * m + t[*b as usize * g.n + *d as usize]).collect::<Vec<_>>()).collect()
    };
    let end = |x: Option<u32>, y: Option<u32>| Some(x? * m + y?);
    Finite {
        n: all.len(),
        meet: binary(&f.meet, &g.meet),
        join: binary(&f.join, &g.join),
        not: f.not.as_ref().zip(g.not.as_ref()).map(|(s, t)| all.iter().map(|(a, b)| s[*a as usize] * m + t[*b as usize]).collect()),
        imp: f.imp.as_ref().zip(g.imp.as_ref()).map(|(s, t)| binary(s, t)),
        zero: end(f.zero, g.zero),
        one: end(f.one, g.one),
        designated: all.iter().map(|(a, b)| f.designated[*a as usize] && g.designated[*b as usize]).collect(),
    }
}

/// 写像が保つか、1 つの条件の答え
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kept {
    /// 保つ（調べた組の数）
    Yes(u64),
    /// 最初の反例の元
    No(Vec<u32>),
    /// 片方の代数に、その演算が無い
    Missing,
}

/// 写像 `h`（元ごとの行き先）が保つか: ∧・∨・¬・0・1 の順
pub fn preserved(f: &Finite, g: &Finite, h: &[u32]) -> [(char, Kept); 5] {
    let binary = |s: &[u32], t: &[u32]| {
        let at = |a: usize, b: usize| (h[s[a * f.n + b] as usize], t[h[a] as usize * g.n + h[b] as usize]);
        match (0..f.n * f.n).map(|k| (k / f.n, k % f.n)).find(|&(a, b)| at(a, b).0 != at(a, b).1) {
            Some((a, b)) => Kept::No(vec![a as u32, b as u32]),
            None => Kept::Yes((f.n * f.n) as u64),
        }
    };
    let not = match (&f.not, &g.not) {
        (Some(s), Some(t)) => (0..f.n).find(|&a| h[s[a] as usize] != t[h[a] as usize]).map_or(Kept::Yes(f.n as u64), |a| Kept::No(vec![a as u32])),
        _ => Kept::Missing,
    };
    let end = |x: Option<u32>, y: Option<u32>| match (x, y) {
        (Some(x), Some(y)) if h[x as usize] == y => Kept::Yes(1),
        (Some(x), Some(_)) => Kept::No(vec![x]),
        _ => Kept::Missing,
    };
    [('∧', binary(&f.meet, &g.meet)), ('∨', binary(&f.join, &g.join)), ('¬', not), ('0', end(f.zero, g.zero)), ('1', end(f.one, g.one))]
}

/// 原子: 0 のすぐ上の元
pub fn atoms(f: &Finite) -> Vec<u32> {
    let Some(zero) = f.zero else { return Vec::new() };
    members(f, |a| a != zero && (0..f.n as u32).all(|x| !f.le(x, a) || x == a || x == zero))
}

/// 元ごとの、下にある原子の印（`atoms` の番号のビット）。原子が 64 個より多ければ None
pub fn beneath(f: &Finite, atoms: &[u32]) -> Option<Vec<u64>> {
    (atoms.len() <= 64).then(|| (0..f.n as u32).map(|x| atoms.iter().enumerate().filter(|(_, a)| f.le(**a, x)).fold(0, |m, (k, _)| m | 1 << k)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 部分集合の代数（元は 0, 1, …, 2ⁿ−1 のビットの組）
    fn power(n: u32) -> Finite {
        let size = 1u32 << n;
        let table = |op: &dyn Fn(u32, u32) -> u32| (0..size).flat_map(|a| (0..size).map(|b| op(a, b)).collect::<Vec<_>>()).collect();
        let mut designated = vec![false; size as usize];
        designated[size as usize - 1] = true;
        Finite { n: size as usize, meet: table(&|a, b| a & b), join: table(&|a, b| a | b), not: Some((0..size).map(|a| size - 1 - a).collect()), imp: None, zero: Some(0), one: Some(size - 1), designated }
    }

    fn gcd(a: u32, b: u32) -> u32 {
        if b == 0 { a } else { gcd(b, a % b) }
    }

    fn divisors(n: u32) -> (Vec<u32>, Finite) {
        let at: Vec<u32> = (1..=n).filter(|d| n % d == 0).collect();
        let index = |v: u32| at.iter().position(|x| *x == v).unwrap() as u32;
        let table = |op: &dyn Fn(u32, u32) -> u32| at.iter().flat_map(|a| at.iter().map(|b| index(op(*a, *b))).collect::<Vec<_>>()).collect();
        let last = at.len() - 1;
        let f = Finite { n: at.len(), meet: table(&gcd), join: table(&|a, b| a / gcd(a, b) * b), not: Some(at.iter().map(|a| index(n / a)).collect()), imp: None, zero: Some(0), one: Some(last as u32), designated: (0..at.len()).map(|k| k == last).collect() };
        (at, f)
    }

    /// 定義の条件を、部分集合の全部で調べた答えと同じ
    fn by_definition(f: &Finite) -> (Vec<Vec<u32>>, Vec<Vec<u32>>, Vec<Vec<u32>>) {
        let all: Vec<Vec<u32>> = (0u64..1 << f.n).map(|m| (0..f.n as u32).filter(|k| m >> k & 1 == 1).collect()).collect();
        let (zero, one) = (f.zero.unwrap(), f.one.unwrap());
        let ideals: Vec<_> = all.iter().filter(|s| not_ideal(f, s, zero).is_none()).cloned().collect();
        let filters: Vec<_> = all.iter().filter(|s| not_filter(f, s, one).is_none()).cloned().collect();
        let not = f.not.clone().unwrap();
        let ultra = filters.iter().filter(|s| !s.contains(&zero) && (0..f.n as u32).all(|x| s.contains(&x) || s.contains(&not[x as usize]))).cloned().collect();
        (sorted(ideals), sorted(filters), sorted(ultra))
    }

    #[test]
    fn ideals_and_filters_by_definition() {
        for f in [power(0), power(1), power(2), power(3), divisors(12).1, divisors(30).1, divisors(36).1, divisors(8).1] {
            let (i, u, x) = by_definition(&f);
            assert_eq!((ideals(&f), filters(&f), ultrafilters(&f).unwrap()), (i, u, x), "{} 元", f.n);
        }
        // 𝒫({a,b,c}): イデアル 8、真のフィルター 7、超フィルター 3（各 4 元）
        let p = power(3);
        assert_eq!((ideals(&p).len(), filters(&p).iter().filter(|s| s.len() < 8).count()), (8, 7));
        assert_eq!(ultrafilters(&p).unwrap().iter().map(Vec::len).collect::<Vec<_>>(), [4, 4, 4]);
        // 12 の約数では、2 の上の全部と 3 の上の全部の 2 つ
        assert_eq!(ultrafilters(&divisors(12).1).unwrap().len(), 2);
    }

    #[test]
    fn reasons_for_not_being_an_ideal() {
        let p = power(2);
        assert_eq!(not_ideal(&p, &[], 0), Some(NotIdeal::NoZero));
        assert_eq!(not_ideal(&p, &[1], 0), Some(NotIdeal::NoZero));
        assert_eq!(not_ideal(&p, &[0, 1, 2], 0), Some(NotIdeal::Join(1, 2)));
        assert_eq!(not_ideal(&p, &[0, 3], 0), Some(NotIdeal::Down(3, 1)));
        assert_eq!(not_ideal(&p, &[0, 2], 0), None);
        assert_eq!(not_filter(&p, &[1, 2, 3], 3), Some(NotIdeal::Join(1, 2)));
    }

    #[test]
    fn quotients_by_ideals() {
        // {∅, {b}} で割ると 4 類、各 2 元
        let p = power(3);
        let of = cosets(&p, &[0, 2]).unwrap().unwrap();
        assert_eq!(of, [0, 1, 0, 1, 2, 3, 2, 3]);
        let q = quotient(&p, &of).unwrap();
        assert_eq!((q.n, q.zero, q.one), (4, Some(0), Some(3)));
        assert_eq!(atoms(&q), [1, 2]);
        // 全体で割ると 1 類、{0} で割ると元のまま
        let all: Vec<u32> = (0..8).collect();
        assert_eq!(quotient(&p, &cosets(&p, &all).unwrap().unwrap()).unwrap().n, 1);
        assert_eq!(quotient(&p, &cosets(&p, &[0]).unwrap().unwrap()).unwrap(), p);
        // イデアルでない集まり {∅, {a}, {b}}: ∅ ∼ {a} と ∅ ∼ {b} から {a} ∼ {b} にならない
        assert_eq!(cosets(&p, &[0, 1, 2]).unwrap(), Err(Broken::Transitive(0, 1, 3)));
        // 合同でない分け方: {∅, {a,b}} をまとめると、∧{a} で ∅ と {a} に分かれる
        assert_eq!(quotient(&power(2), &[0, 1, 2, 0]), Err(Clash { sign: '∧', a: 0, b: 3, c: 1 }));
    }

    #[test]
    fn products_and_maps() {
        let two = power(1);
        assert_eq!(product(&two, &two).meet, power(2).meet);
        assert_eq!(product(&two, &power(2)), power(3));
        // S ↦ S∩{1,2}（{1,2,3} の部分集合から {1,2} の部分集合へ）
        let (p, q) = (power(3), power(2));
        let h: Vec<u32> = (0..8).map(|s| s & 3).collect();
        assert!(preserved(&p, &q, &h).iter().all(|k| matches!(k.1, Kept::Yes(_))));
        // S ↦ S∪{3}
        let h: Vec<u32> = (0..8).map(|s| s | 4).collect();
        let k = preserved(&p, &p, &h);
        assert_eq!((&k[0].1, &k[1].1), (&Kept::Yes(64), &Kept::Yes(64)));
        assert_eq!((&k[2].1, &k[3].1, &k[4].1), (&Kept::No(vec![0]), &Kept::No(vec![0]), &Kept::Yes(1)));
    }

    /// 30 の約数の表現: 6 ↦ {2, 3}。12 の約数では 1 対 1 でない
    #[test]
    fn atoms_beneath() {
        let (at, f) = divisors(30);
        let a = atoms(&f);
        assert_eq!(a.iter().map(|k| at[*k as usize]).collect::<Vec<_>>(), [2, 3, 5]);
        let b = beneath(&f, &a).unwrap();
        assert_eq!((b[at.iter().position(|v| *v == 6).unwrap()], b[7]), (0b011, 0b111));
        assert!(preserved(&f, &power(3), &b.iter().map(|m| *m as u32).collect::<Vec<_>>()).iter().all(|k| matches!(k.1, Kept::Yes(_))));
        // 6 ⊕ 10 = 15
        let i = |v: u32| at.iter().position(|x| *x == v).unwrap() as u32;
        assert_eq!(xor(&f, i(6), i(10)), Some(i(15)));
        let (at, f) = divisors(12);
        let a = atoms(&f);
        let b = beneath(&f, &a).unwrap();
        // 1, 2, 3, 4, 6, 12
        assert_eq!((at.len(), b), (6, vec![0, 1, 2, 1, 3, 3]));
    }

    #[test]
    fn lattices() {
        for f in [power(0), power(3), divisors(12).1, divisors(36).1] {
            assert_eq!(not_lattice(&f), None);
        }
        // ∧ と ∨ を入れ替えると、a ∧ b = a の順序が逆になるだけで、束のまま。∨ だけを ∧ にすると束でない
        let p = power(2);
        assert_eq!(not_lattice(&Finite { meet: p.join.clone(), join: p.meet.clone(), ..p.clone() }), None);
        assert_eq!(not_lattice(&Finite { join: p.meet.clone(), ..p.clone() }), Some(('∨', 0, 1)));
        // 3 で割った余りの足し算
        let sum: Vec<u32> = (0..9).map(|k| (k / 3 + k % 3) % 3).collect();
        assert!(not_lattice(&Finite { n: 3, meet: sum.clone(), join: sum, ..Finite::default() }).is_some());
        assert_eq!(not_lattice(&Finite::default()), None);
    }

    #[test]
    fn broken_relations() {
        let t = |rows: [&str; 3]| rows.map(|r| r.chars().map(|c| c == '1').collect::<Vec<_>>()).to_vec();
        assert_eq!(not_equivalence(&t(["110", "110", "001"])), None);
        assert_eq!(not_equivalence(&t(["100", "000", "001"])), Some(Broken::Reflexive(1)));
        assert_eq!(not_equivalence(&t(["110", "010", "001"])), Some(Broken::Symmetric(0, 1)));
        assert_eq!(not_equivalence(&t(["110", "111", "011"])), Some(Broken::Transitive(0, 1, 2)));
        assert_eq!(not_equivalence(&[]), None);
    }
}
