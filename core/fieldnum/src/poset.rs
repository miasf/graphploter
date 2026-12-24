//! 有限の半順序・束・補元・演算から作れる関数（文書 32 の BA5）。式を知らない純粋な関数だけを置く。
//!
//! 元は番号 0, 1, …, n−1。順序は [`Order`]（$a \le b$ の表）、束の演算は [`Finite`] の番号の表。名前と番号の行き来は、計算エンジンの
//! `algebra`・`views/order` がする

use crate::finite_algebra::Finite;

/// 順序の表（64 個ずつの語の集合）
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Order {
    pub n: usize,
    words: usize,
    /// 元ごとの、上にある元の集合（自分も）
    up: Vec<u64>,
    /// 元ごとの、下にある元の集合（自分も）
    down: Vec<u64>,
}

/// 半順序でない理由（元の番号）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Broken {
    /// $a \le a$ でない
    Reflexive(usize),
    /// $a \le b$、$b \le a$ なのに違う元
    Antisymmetric(usize, usize),
    /// $a \le b$、$b \le c$ なのに $a \le c$ でない
    Transitive(usize, usize, usize),
}

/// 束でない理由: `a`・`b` の界（`up` なら上界）に、いちばん小さい（大きい）ものが無い。`best` は、その中の極小（極大）の元
#[derive(Debug, Clone, PartialEq)]
pub struct NoBound {
    pub a: usize,
    pub b: usize,
    pub up: bool,
    pub best: Vec<usize>,
}

fn ones(set: &[u64]) -> impl Iterator<Item = usize> + '_ {
    set.iter().enumerate().flat_map(|(w, &x)| {
        let mut x = x;
        std::iter::from_fn(move || {
            (x != 0).then(|| {
                let k = x.trailing_zeros() as usize;
                x &= x - 1;
                64 * w + k
            })
        })
    })
}

fn within(a: &[u64], b: &[u64]) -> bool {
    a.iter().zip(b).all(|(x, y)| x & !y == 0)
}

impl Order {
    pub fn new(n: usize, le: &mut dyn FnMut(usize, usize) -> bool) -> Order {
        let words = n.div_ceil(64);
        let mut out = Order { n, words, up: vec![0; n * words], down: vec![0; n * words] };
        for a in 0..n {
            for b in 0..n {
                if le(a, b) {
                    out.up[a * words + b / 64] |= 1 << (b % 64);
                    out.down[b * words + a / 64] |= 1 << (a % 64);
                }
            }
        }
        out
    }

    /// 演算 ∧ の決める順序 $a \land b = a$
    pub fn of(f: &Finite) -> Order {
        Order::new(f.n, &mut |a, b| f.le(a as u32, b as u32))
    }

    pub fn le(&self, a: usize, b: usize) -> bool {
        self.up[a * self.words + b / 64] >> (b % 64) & 1 == 1
    }

    fn up(&self, a: usize) -> &[u64] {
        &self.up[a * self.words..(a + 1) * self.words]
    }

    fn down(&self, a: usize) -> &[u64] {
        &self.down[a * self.words..(a + 1) * self.words]
    }

    /// 半順序でなければ、その理由（番号の小さい順の最初のもの）
    pub fn broken(&self) -> Option<Broken> {
        let n = self.n;
        if let Some(a) = (0..n).find(|&a| !self.le(a, a)) {
            return Some(Broken::Reflexive(a));
        }
        for a in 0..n {
            if let Some(b) = ones(self.up(a)).find(|&b| b != a && self.le(b, a)) {
                return Some(Broken::Antisymmetric(a, b));
            }
        }
        for a in 0..n {
            for b in ones(self.up(a)) {
                if !within(self.up(b), self.up(a)) {
                    let c = ones(self.up(b)).find(|&c| !self.le(a, c)).unwrap_or(b);
                    return Some(Broken::Transitive(a, b, c));
                }
            }
        }
        None
    }

    /// 被覆の組（下, 上）: 間に元が無い $a < b$
    pub fn covers(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for a in 0..self.n {
            for b in ones(self.up(a)).filter(|&b| b != a) {
                let between: u32 = self.up(a).iter().zip(self.down(b)).map(|(x, y)| (x & y).count_ones()).sum();
                if between == 2 {
                    out.push((a, b));
                }
            }
        }
        out
    }

    /// 段（下にある、いちばん長い鎖の長さ）
    pub fn levels(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.n).collect();
        order.sort_by_key(|&a| self.down(a).iter().map(|w| w.count_ones()).sum::<u32>());
        let mut out = vec![0; self.n];
        for a in order {
            out[a] = ones(self.down(a)).filter(|&b| b != a).map(|b| out[b] + 1).max().unwrap_or(0);
        }
        out
    }

    /// 元の集まりの中の極大の元（`up` が偽なら極小の元）
    pub fn extremal(&self, set: &[usize], up: bool) -> Vec<usize> {
        set.iter().copied().filter(|&a| set.iter().all(|&b| b == a || !(if up { self.le(a, b) } else { self.le(b, a) }))).collect()
    }

    /// 元の集まりの中の、ほかの全部の上にある元（`up` が偽なら下）
    pub fn best(&self, set: &[usize], up: bool) -> Option<usize> {
        set.iter().copied().find(|&a| set.iter().all(|&b| if up { self.le(b, a) } else { self.le(a, b) }))
    }

    /// 最大の下界・最小の上界の表。無い組があれば、番号の小さい順の最初の組
    pub fn lattice(&self) -> Result<Finite, NoBound> {
        let n = self.n;
        let mut f = Finite { n, ..Finite::default() };
        for a in 0..n {
            for b in 0..n {
                for up in [false, true] {
                    let side = |k| if up { self.up(k) } else { self.down(k) };
                    let common: Vec<u64> = side(a).iter().zip(side(b)).map(|(x, y)| x & y).collect();
                    // いちばん良い界があれば、その界の全部を下（上）に持つ
                    let size: u32 = common.iter().map(|w| w.count_ones()).sum();
                    let found = ones(&common).find(|&k| side(k).iter().map(|w| w.count_ones()).sum::<u32>() == size && within(&common, side(k)));
                    match found {
                        Some(k) if up => f.join.push(k as u32),
                        Some(k) => f.meet.push(k as u32),
                        None => {
                            let set: Vec<usize> = ones(&common).collect();
                            return Err(NoBound { a, b, up, best: self.extremal(&set, !up) });
                        }
                    }
                }
            }
        }
        (f.zero, f.one) = f.bounds();
        f.designated = (0..n as u32).map(|k| Some(k) == f.one).collect();
        Ok(f)
    }

    /// `a` から上の `b` へ、線を 1 本ずつ上がる道（いちばん短いもの。$a \le b$ でなければ空）
    pub fn climb(&self, a: usize, b: usize, covers: &[(usize, usize)]) -> Vec<usize> {
        if !self.le(a, b) {
            return Vec::new();
        }
        let mut from = vec![usize::MAX; self.n];
        let mut queue = std::collections::VecDeque::from([a]);
        from[a] = a;
        while let Some(k) = queue.pop_front() {
            if k == b {
                break;
            }
            for (_, up) in covers.iter().filter(|c| c.0 == k && self.le(c.1, b)) {
                if from[*up] == usize::MAX {
                    from[*up] = k;
                    queue.push_back(*up);
                }
            }
        }
        let mut path = vec![b];
        while path[path.len() - 1] != a {
            path.push(from[path[path.len() - 1]]);
        }
        path.reverse();
        path
    }
}

/// $\{z \mid a \land z \le b\}$
pub fn below(f: &Finite, a: u32, b: u32) -> Vec<usize> {
    (0..f.n as u32).filter(|&z| f.le(f.meet(a, z), b)).map(|z| z as usize).collect()
}

/// 含意 $a \Rightarrow b = \max\{z \mid a \land z \le b\}$ の表。最大の元が無い組があれば、最初の組
pub fn implication(f: &Finite) -> Result<Vec<u32>, (u32, u32)> {
    let n = f.n as u32;
    let mut out = Vec::with_capacity(f.n * f.n);
    for a in 0..n {
        for b in 0..n {
            out.push(f.residual(a, b).ok_or((a, b))?);
        }
    }
    Ok(out)
}

/// 擬補元 $a \Rightarrow 0$ の表。最大の元が無ければ、その元
pub fn pseudo(f: &Finite) -> Result<Vec<u32>, u32> {
    let Some(zero) = f.zero else { return Err(0) };
    (0..f.n as u32).map(|a| f.residual(a, zero).ok_or(a)).collect()
}

/// 補元（$a \land b = 0$、$a \lor b = 1$ の $b$）の全部
pub fn complements(f: &Finite, a: u32) -> Vec<u32> {
    let (Some(zero), Some(one)) = (f.zero, f.one) else { return Vec::new() };
    (0..f.n as u32).filter(|&b| f.meet(a, b) == zero && f.join(a, b) == one).collect()
}

/// 原子（$0$ のすぐ上の元）
pub fn atoms(f: &Finite) -> Vec<u32> {
    let Some(zero) = f.zero else { return Vec::new() };
    (0..f.n as u32).filter(|&a| a != zero && (0..f.n as u32).all(|z| !f.le(z, a) || z == zero || z == a)).collect()
}

/// 3 つの元の法則の反例を数える。`more()` が偽なら途中でやめる
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Triples {
    /// 初めのほうの反例
    pub found: Vec<[u32; 3]>,
    pub count: u64,
    /// 調べた組の数
    pub tried: u64,
    pub whole: bool,
}

/// 覚えておく反例の数
const KEPT: usize = 1000;

fn triples(f: &Finite, bad: &dyn Fn(u32, u32, u32) -> bool, more: &mut dyn FnMut() -> bool) -> Triples {
    let n = f.n as u32;
    let mut out = Triples::default();
    for a in 0..n {
        for b in 0..n {
            if out.tried > 0 && !more() {
                return out;
            }
            for c in 0..n {
                out.tried += 1;
                if bad(a, b, c) {
                    out.count += 1;
                    if out.found.len() < KEPT {
                        out.found.push([a, b, c]);
                    }
                }
            }
        }
    }
    out.whole = true;
    out
}

/// 分配の法則 $a \land (b \lor c) = (a \land b) \lor (a \land c)$ の反例
pub fn not_distributive(f: &Finite, more: &mut dyn FnMut() -> bool) -> Triples {
    triples(f, &|a, b, c| f.meet(a, f.join(b, c)) != f.join(f.meet(a, b), f.meet(a, c)), more)
}

/// モジュラーの法則（$a \le c$ なら $a \lor (b \land c) = (a \lor b) \land c$）の反例
pub fn not_modular(f: &Finite, more: &mut dyn FnMut() -> bool) -> Triples {
    triples(f, &|a, b, c| f.le(a, c) && f.join(a, f.meet(b, c)) != f.meet(f.join(a, b), c), more)
}

// ---------------------------------------------------------------------------
// 演算の組から作れる関数
// ---------------------------------------------------------------------------

/// 0・1 の演算 1 つ: 引数の数と、真理値の表（先頭の引数がいちばん上のビットの番号の順。`table >> 番号 & 1`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    pub arity: usize,
    pub table: u64,
}

/// 作れた関数 1 つ
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    /// 真理値の表（番号の順のビット。[`Gate::table`] と同じ並び）
    pub table: u64,
    /// 何段目で初めて作れたか（変数は 0）
    pub stage: usize,
    /// 使った演算の番号と、引数の関数の番号（変数なら None）
    pub from: Option<(usize, Vec<usize>)>,
}

/// 変数 k（先頭が 0）だけの関数の表
fn projection(vars: usize, k: usize) -> u64 {
    (0..1usize << vars).filter(|c| c >> (vars - 1 - k) & 1 == 1).fold(0, |m, c| m | 1 << c)
}

fn applied(vars: usize, g: &Gate, args: &[u64]) -> u64 {
    (0..1usize << vars)
        .filter(|c| {
            let code = args.iter().fold(0, |n, t| n << 1 | (t >> c & 1) as usize);
            g.table >> code & 1 == 1
        })
        .fold(0, |m, c| m | 1 << c)
}

/// 変数 `vars` 個（6 個まで）から、演算 `gates` をくり返し使って作れる関数の全部。段ごとに、前の段までの関数の全部に演算を 1 回ずつ使う。
/// `more()` が偽なら途中でやめる（2 つ目が偽）
pub fn generated(vars: usize, gates: &[Gate], more: &mut dyn FnMut() -> bool) -> (Vec<Made>, bool) {
    let mut out: Vec<Made> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for k in 0..vars {
        let table = projection(vars, k);
        if seen.insert(table) {
            out.push(Made { table, stage: 0, from: None });
        }
    }
    let mut old = 0;
    for stage in 1.. {
        let known = out.len();
        for (j, g) in gates.iter().enumerate() {
            if g.arity == 0 {
                let table = applied(vars, g, &[]);
                if stage == 1 && seen.insert(table) {
                    out.push(Made { table, stage, from: Some((j, Vec::new())) });
                }
                continue;
            }
            let mut at = vec![0usize; g.arity];
            let mut steps = 0u32;
            // 前の段でもう試した組（どれも古い関数）は飛ばす
            'all: while known > 0 {
                if at.iter().any(|k| *k >= old) {
                    steps += 1;
                    if steps % 4096 == 0 && !more() {
                        return (out, false);
                    }
                    let args: Vec<u64> = at.iter().map(|k| out[*k].table).collect();
                    let table = applied(vars, g, &args);
                    if seen.insert(table) {
                        out.push(Made { table, stage, from: Some((j, at.clone())) });
                    }
                }
                for k in (0..at.len()).rev() {
                    at[k] += 1;
                    if at[k] < known {
                        continue 'all;
                    }
                    at[k] = 0;
                }
                break;
            }
        }
        if out.len() == known {
            break;
        }
        old = known;
    }
    (out, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gcd(a: usize, b: usize) -> usize {
        if b == 0 { a } else { gcd(b, a % b) }
    }

    fn divisors(n: usize) -> (Vec<usize>, Order) {
        let at: Vec<usize> = (1..=n).filter(|d| n % d == 0).collect();
        let o = Order::new(at.len(), &mut |a, b| at[b] % at[a] == 0);
        (at, o)
    }

    /// 被覆の組（下, 上）から作った順序
    fn from_lines(n: usize, lines: &[(usize, usize)]) -> Order {
        let mut le = vec![vec![false; n]; n];
        (0..n).for_each(|a| le[a][a] = true);
        lines.iter().for_each(|(a, b)| le[*a][*b] = true);
        for k in 0..n {
            for a in 0..n {
                for b in 0..n {
                    le[a][b] |= le[a][k] && le[k][b];
                }
            }
        }
        Order::new(n, &mut |a, b| le[a][b])
    }

    fn whole(t: Triples) -> (u64, Vec<[u32; 3]>) {
        assert!(t.whole);
        (t.count, t.found)
    }

    #[test]
    fn divisor_lattices() {
        for (n, elements, lines) in [(12, 6, 7), (30, 8, 12), (36, 9, 12), (8, 4, 3), (1, 1, 0), (7, 2, 1)] {
            let (at, o) = divisors(n);
            assert_eq!((at.len(), o.covers().len(), o.broken()), (elements, lines, None), "{n}");
            let f = o.lattice().unwrap();
            for (a, x) in at.iter().enumerate() {
                for (b, y) in at.iter().enumerate() {
                    let g = gcd(*x, *y);
                    assert_eq!(at[f.meet(a as u32, b as u32) as usize], g);
                    assert_eq!(at[f.join(a as u32, b as u32) as usize], x * y / g);
                }
            }
            assert_eq!(whole(not_distributive(&f, &mut || true)).0, 0);
            assert_eq!(Order::of(&f), o);
        }
        let (at, o) = divisors(12);
        let f = o.lattice().unwrap();
        let none: Vec<usize> = (0..6).filter(|a| complements(&f, *a).is_empty()).map(|a| at[a as usize]).collect();
        assert_eq!(none, [2, 6]);
        assert_eq!(atoms(&f).iter().map(|a| at[*a as usize]).collect::<Vec<_>>(), [2, 3]);
        assert_eq!(o.levels(), [0, 1, 1, 2, 2, 3]);
    }

    #[test]
    fn implication_uses_the_order() {
        let (at, o) = divisors(36);
        let f = o.lattice().unwrap();
        let k = |v: usize| at.iter().position(|x| *x == v).unwrap();
        let imp = implication(&f).unwrap();
        let value = |a: usize, b: usize| at[imp[k(a) * 9 + k(b)] as usize];
        assert_eq!((value(6, 2), value(6, 1), value(1, 1), value(4, 2)), (4, 1, 36, 18));
        assert_eq!(below(&f, k(6) as u32, k(2) as u32).iter().map(|z| at[*z]).collect::<Vec<_>>(), [1, 2, 4]);
        let not = pseudo(&f).unwrap();
        assert_eq!((at[not[k(6)] as usize], at[not[not[k(6)] as usize] as usize], at[not[k(4)] as usize]), (1, 36, 9));
        // 逆向きの順序では、数の大小の最大と違う: 上が 1、下が 36
        let r = Order::new(9, &mut |a, b| at[a] % at[b] == 0);
        let g = r.lattice().unwrap();
        let imp = implication(&g).unwrap();
        // 6 ⇒ 12: 12 ∣ lcm(6, z) の z = 4, 12, 36 のうち、約数の関係でいちばん下の 4
        assert_eq!(at[imp[k(6) * 9 + k(12)] as usize], 4);
    }

    #[test]
    fn lattices_without_the_laws() {
        // 0 < a, b, c < 1
        let m = from_lines(5, &[(0, 1), (0, 2), (0, 3), (1, 4), (2, 4), (3, 4)]).lattice().unwrap();
        let (n, found) = whole(not_distributive(&m, &mut || true));
        assert_eq!((n, found[0]), (6, [1, 2, 3]));
        assert_eq!(whole(not_modular(&m, &mut || true)).0, 0);
        assert_eq!(complements(&m, 1), [2, 3]);
        assert_eq!((implication(&m), pseudo(&m)), (Err((1, 0)), Err(1)));
        // 0 < a < c < 1、0 < b < 1（a = 1、b = 2、c = 3）
        let p = from_lines(5, &[(0, 1), (1, 3), (3, 4), (0, 2), (2, 4)]).lattice().unwrap();
        assert_eq!(whole(not_distributive(&p, &mut || true)), (2, vec![[3, 1, 2], [3, 2, 1]]));
        assert_eq!(whole(not_modular(&p, &mut || true)), (1, vec![[1, 2, 3]]));
        assert_eq!((pseudo(&p), implication(&p)), (Ok(vec![4, 2, 3, 2, 0]), Err((3, 1))));
        // 鎖 0 < a < 1
        let c = from_lines(3, &[(0, 1), (1, 2)]).lattice().unwrap();
        assert_eq!(pseudo(&c), Ok(vec![2, 0, 0]));
        assert_eq!(complements(&c, 1), Vec::<u32>::new());
    }

    #[test]
    fn orders_that_are_not_lattices() {
        // a, b < c, d
        let o = from_lines(4, &[(0, 2), (0, 3), (1, 2), (1, 3)]);
        assert_eq!(o.lattice().unwrap_err(), NoBound { a: 0, b: 1, up: false, best: vec![] });
        let o = from_lines(5, &[(0, 1), (0, 2), (1, 3), (1, 4), (2, 3), (2, 4)]);
        assert_eq!(o.lattice().unwrap_err(), NoBound { a: 1, b: 2, up: true, best: vec![3, 4] });
        let raw = |p: &'static [(usize, usize)]| Order::new(3, &mut |a, b| p.contains(&(a, b))).broken();
        assert_eq!(raw(&[(0, 0), (1, 1)]), Some(Broken::Reflexive(2)));
        assert_eq!(raw(&[(0, 0), (1, 1), (2, 2), (0, 1), (1, 0)]), Some(Broken::Antisymmetric(0, 1)));
        assert_eq!(raw(&[(0, 0), (1, 1), (2, 2), (0, 1), (1, 2)]), Some(Broken::Transitive(0, 1, 2)));
        assert_eq!(Order::new(0, &mut |_, _| true).lattice().unwrap().n, 0);
    }

    #[test]
    fn paths_go_along_the_lines() {
        let (at, o) = divisors(36);
        let c = o.covers();
        let path = o.climb(0, 8, &c);
        assert_eq!(path.len(), 5);
        assert!(path.windows(2).all(|w| c.contains(&(w[0], w[1]))));
        assert_eq!(o.climb(1, 1, &c), [1]);
        // 2 から 9 へは上がれない
        assert_eq!((at[1], at[5], o.climb(1, 5, &c)), (2, 9, vec![]));
    }

    const AND: Gate = Gate { arity: 2, table: 0b1000 };
    const OR: Gate = Gate { arity: 2, table: 0b1110 };
    const XOR: Gate = Gate { arity: 2, table: 0b0110 };
    /// 00・01・10・11 の順に 1, 1, 0, 1
    const IMP: Gate = Gate { arity: 2, table: 0b1011 };
    const NOT: Gate = Gate { arity: 1, table: 0b01 };
    const NAND: Gate = Gate { arity: 2, table: 0b0111 };

    fn count(vars: usize, gates: &[Gate]) -> usize {
        let (v, whole) = generated(vars, gates, &mut || true);
        assert!(whole);
        v.len()
    }

    #[test]
    fn functions_made_from_operations() {
        assert_eq!(count(2, &[AND, OR]), 4);
        assert_eq!(count(2, &[IMP]), 6);
        assert_eq!(count(2, &[AND, XOR]), 8);
        assert_eq!(count(2, &[XOR, NOT]), 8);
        assert_eq!(count(2, &[NAND]), 16);
        assert_eq!(count(2, &[AND, NOT]), 16);
        assert_eq!(count(2, &[]), 2);
        assert_eq!(count(3, &[AND, OR]), 18);
        assert_eq!(count(3, &[NAND]), 256);
        assert_eq!(count(1, &[Gate { arity: 0, table: 1 }]), 2);
        // 演算を並べる順では変わらない。段は少ない順
        let (v, _) = generated(2, &[NAND], &mut || true);
        assert!(v.windows(2).all(|w| w[0].stage <= w[1].stage) && v[0].table == 0b1100 && v[1].table == 0b1010);
        // 途中でやめる
        assert!(!generated(3, &[NAND], &mut || false).1);
    }
}
