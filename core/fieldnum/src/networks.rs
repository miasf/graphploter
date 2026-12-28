//! テンソルネットワークの計算の芯: 縮約の順ごとの掛け算の数・途中の大きさ、いちばん少ない順、値、図の置き場所。
//!
//! 行列の積 $ABC$ も $\sum_{j,k}A_{ij}B_{jk}C_{kl}$ も、テンソルごとの番号の並びと、外に出る番号だけの [`Net`] で表す。
//!
//! # 数え方
//!
//! - 1 手は、2 つのテンソルを 1 つにする。残すのは、外に出る番号と、まだ残っているテンソルにもある番号。ほかの番号は、その手で足し合わせる
//! - 掛け算の数は、2 つの番号を合わせたもの（同じ番号は 1 つ）の大きさの積。足し算は数えない
//! - 1 つのテンソルだけにあって外に出ない番号は、掛ける前に、そのテンソルの中で足す（掛け算は 0 回）
//! - 途中の最大は、途中にできるテンソルの成分の数の最大。はじめのテンソルと、最後の答えは入れない
//! - 同時に持つ数は、1 手ごとの「まだ残っているテンソルの成分 + その手でできる成分」の最大。はじめのテンソルも入れる
//!
//! 同じ集まりをまとめた結果の番号は、まとめた順に依らない。だから、部分集合ごとの最小をつないで厳密な最小が出る（[`Net::best`]）

use std::collections::{BTreeMap, HashMap, VecDeque};

/// 部分集合を全部調べて厳密な最小を出す、テンソルの数の上限（$3^{14}/2$ 通りの分け方）。これより多ければ [`Net::greedy`] の候補
pub const EXACT: usize = 14;
/// 順を全部書き並べる、テンソルの数の上限（6 個で 945 通り）
pub const LISTED: usize = 6;

/// 正確な個数。`u128` と、使う側の多倍長の整数
pub trait Count: Clone + Ord {
    fn of(v: u128) -> Self;
    fn plus(&self, o: &Self) -> Self;
    fn times(&self, o: &Self) -> Self;
}

/// あふれないと分かっているときだけ使う（[`fits`]）
impl Count for u128 {
    fn of(v: u128) -> u128 {
        v
    }
    fn plus(&self, o: &u128) -> u128 {
        self + o
    }
    fn times(&self, o: &u128) -> u128 {
        self * o
    }
}

/// `u128` で数えてあふれないか（番号の大きさの全部の積を、手の数だけ足しても収まるか。同じ番号を 2 つ持つテンソルの成分も数える）
pub fn fits(sizes: &[u128], axes: &[Vec<usize>]) -> bool {
    let product = |v: Vec<u128>| v.into_iter().try_fold(1u128, |p, s| p.checked_mul(s.max(1)));
    let room = 4 * (axes.len() as u128 + 1);
    let all = product(sizes.to_vec());
    axes.iter().map(|a| product(a.iter().map(|i| sizes[*i]).collect())).chain([all]).all(|p| p.and_then(|p| p.checked_mul(room)).is_some())
}

/// テンソルネットワーク
#[derive(Debug, Clone, PartialEq)]
pub struct Net<C> {
    /// テンソルごとの、軸の番号（$A_{ii}$ なら同じ番号が 2 つ）
    pub axes: Vec<Vec<usize>>,
    /// 番号ごとの大きさ
    pub sizes: Vec<C>,
    /// 外に出る番号（答えの軸の順）
    pub open: Vec<usize>,
}

/// 縮約の順
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tree {
    Leaf(usize),
    Join(Box<Tree>, Box<Tree>),
}

impl Tree {
    pub fn join(a: Tree, b: Tree) -> Tree {
        Tree::Join(Box::new(a), Box::new(b))
    }

    /// 入っているテンソル（書く順）
    pub fn leaves(&self) -> Vec<usize> {
        match self {
            Tree::Leaf(k) => vec![*k],
            Tree::Join(a, b) => a.leaves().into_iter().chain(b.leaves()).collect(),
        }
    }

    /// 番号の若いテンソルを左に書いた形（掛ける組は同じ）
    pub fn sorted(&self) -> Tree {
        match self {
            Tree::Leaf(k) => Tree::Leaf(*k),
            Tree::Join(a, b) => {
                let (a, b) = (a.sorted(), b.sorted());
                if a.leaves().iter().min() <= b.leaves().iter().min() { Tree::join(a, b) } else { Tree::join(b, a) }
            }
        }
    }

    /// 左から順に $((A_1A_2)A_3)\cdots$
    pub fn from_left(n: usize) -> Option<Tree> {
        (1..n).fold((n > 0).then_some(Tree::Leaf(0)), |t, k| t.map(|t| Tree::join(t, Tree::Leaf(k))))
    }
}

/// 1 手
#[derive(Debug, Clone, PartialEq)]
pub struct Step<C> {
    /// まとめる 2 つ（入っているテンソルの番号）
    pub left: Vec<usize>,
    pub right: Vec<usize>,
    /// この手で足し合わせる番号
    pub closed: Vec<usize>,
    /// できるテンソルの番号
    pub result: Vec<usize>,
    pub products: C,
    /// できるテンソルの成分の数
    pub size: C,
    /// この手の間に持っている成分の数
    pub held: C,
    /// ここまでの掛け算
    pub total: C,
}

/// 1 つの順の費用
#[derive(Debug, Clone, PartialEq)]
pub struct Plan<C> {
    pub steps: Vec<Step<C>>,
    pub products: C,
    /// 途中にできるテンソルの成分の数の最大（1 手で終わるなら無し）
    pub largest: Option<C>,
    pub held: C,
}

/// 値の計算に使う足し算と掛け算
pub struct Ring<'a, T> {
    pub zero: T,
    pub add: &'a dyn Fn(&T, &T) -> T,
    pub mul: &'a dyn Fn(&T, &T) -> T,
}

impl<C: Count> Net<C> {
    fn product(&self, axes: &[usize]) -> C {
        axes.iter().fold(C::of(1), |p, i| p.times(&self.sizes[*i]))
    }

    /// 集まり `set` をまとめた後に残る番号（出てくる順）
    pub fn kept(&self, set: &[usize]) -> Vec<usize> {
        let outside = |i: usize| self.open.contains(&i) || self.axes.iter().enumerate().any(|(k, a)| !set.contains(&k) && a.contains(&i));
        let mut out = Vec::new();
        for i in set.iter().flat_map(|k| &self.axes[*k]) {
            if !out.contains(i) && outside(*i) {
                out.push(*i);
            }
        }
        out
    }

    /// 1 手の費用
    fn step(&self, left: &[usize], right: &[usize]) -> Step<C> {
        let (a, b) = (self.kept(left), self.kept(right));
        let all: Vec<usize> = a.iter().chain(b.iter().filter(|i| !a.contains(i))).copied().collect();
        let set: Vec<usize> = left.iter().chain(right).copied().collect();
        let result = if set.len() == self.axes.len() { self.open.clone() } else { self.kept(&set) };
        let closed = all.iter().filter(|i| !result.contains(i)).copied().collect();
        let (products, size) = (self.product(&all), self.product(&result));
        Step { left: left.to_vec(), right: right.to_vec(), closed, result, held: C::of(0), total: C::of(0), products, size }
    }

    /// 1 手ずつの並び（子を先に）
    fn walk(&self, t: &Tree, out: &mut Vec<Step<C>>) {
        if let Tree::Join(a, b) = t {
            self.walk(a, out);
            self.walk(b, out);
            out.push(self.step(&a.leaves(), &b.leaves()));
        }
    }

    /// `set` のテンソルから始めて、手の並びの間に持つ成分の数を入れる。最大を返す
    fn hold(&self, set: &[usize], steps: &mut [Step<C>]) -> C {
        // 残っているテンソルの成分の数（引き算をしないように、毎回足し直す）
        let mut live: Vec<(Vec<usize>, C)> = set.iter().map(|k| (vec![*k], self.product(&self.axes[*k]))).collect();
        let mut peak = live.iter().fold(C::of(0), |s, x| s.plus(&x.1));
        for s in steps {
            s.held = live.iter().fold(s.size.clone(), |t, x| t.plus(&x.1));
            peak = peak.max(s.held.clone());
            live.retain(|x| x.0 != s.left && x.0 != s.right);
            live.push((s.left.iter().chain(&s.right).copied().collect(), s.size.clone()));
        }
        peak
    }

    /// 順の費用。手は、書いた順に子から
    pub fn plan(&self, t: &Tree) -> Plan<C> {
        let mut steps = Vec::new();
        self.walk(t, &mut steps);
        let set: Vec<usize> = (0..self.axes.len()).collect();
        let held = self.hold(&set, &mut steps);
        let mut products = C::of(0);
        for s in &mut steps {
            products = products.plus(&s.products);
            s.total = products.clone();
        }
        let middle = steps.len().saturating_sub(1);
        let largest = steps[..middle].iter().map(|s| s.size.clone()).max();
        Plan { steps, products, largest, held }
    }

    /// 掛ける組を変えずに、どちらの枝を先に計算するかだけを選んで、同時に持つ数を減らした順
    pub fn eased(&self, t: &Tree) -> Tree {
        let Tree::Join(a, b) = t else { return t.clone() };
        let (a, b) = (self.eased(a), self.eased(b));
        let set = t.leaves();
        let peak = |t: &Tree| {
            let mut steps = Vec::new();
            self.walk(t, &mut steps);
            self.hold(&set, &mut steps)
        };
        let (one, two) = (Tree::join(a.clone(), b.clone()), Tree::join(b, a));
        if peak(&two) < peak(&one) { two } else { one }
    }

    /// 掛け算が最小の順（途中の成分の数を `limit` 以下に限れる）。同じ掛け算の数なら、途中の最大が小さいほう。
    /// 部分集合ごとの動的計画法。[`EXACT`] 個を超えれば None。`limit` を守れる順が無くても None
    pub fn best(&self, limit: Option<&C>) -> Option<Tree> {
        self.search(limit, false)
    }

    /// 途中の最大がいちばん小さい順の、その最大（1 手で終わるなら None）
    pub fn narrowest(&self) -> Option<C> {
        if self.axes.len() < 3 {
            return None;
        }
        self.plan(&self.search(None, true)?).largest
    }

    fn search(&self, limit: Option<&C>, narrow: bool) -> Option<Tree> {
        let n = self.axes.len();
        if n == 0 || n > EXACT {
            return None;
        }
        // 同じテンソルの組にある番号は、1 つの太い番号にまとめる
        let mut bonds: BTreeMap<(usize, bool), C> = BTreeMap::new();
        for (i, size) in self.sizes.iter().enumerate() {
            let on = (0..n).filter(|k| self.axes[*k].contains(&i)).fold(0usize, |m, k| m | 1 << k);
            if on != 0 {
                let e = bonds.entry((on, self.open.contains(&i))).or_insert_with(|| C::of(1));
                *e = e.times(size);
            }
        }
        let bonds: Vec<(usize, bool, C)> = bonds.into_iter().map(|((m, o), s)| (m, o, s)).collect();
        let words = bonds.len().div_ceil(64);
        let full = (1usize << n) - 1;
        // 部分集合ごとの、残る番号（ビットの並び）と成分の数
        let bits: Vec<Vec<u64>> = (0..=full)
            .map(|set| {
                let mut v = vec![0u64; words];
                for (b, (on, open, _)) in bonds.iter().enumerate() {
                    if on & set != 0 && (*open || on & !set != 0) {
                        v[b / 64] |= 1 << (b % 64);
                    }
                }
                v
            })
            .collect();
        let mut known: HashMap<Vec<u64>, C> = HashMap::new();
        let mut size = |v: Vec<u64>| -> C {
            if let Some(c) = known.get(&v) {
                return c.clone();
            }
            let c = bonds.iter().enumerate().filter(|(b, _)| v[b / 64] >> (b % 64) & 1 == 1).fold(C::of(1), |p, (_, x)| p.times(&x.2));
            known.insert(v, c.clone());
            c
        };
        let sizes: Vec<C> = bits.iter().map(|v| size(v.clone())).collect();
        // (比べる数, その次に比べる数, 片方の集まり)
        let mut table: Vec<Option<(C, C, usize)>> = vec![None; full + 1];
        for k in 0..n {
            table[1 << k] = Some((C::of(0), C::of(0), 0));
        }
        for set in 1..=full {
            if set & (set - 1) == 0 || set != full && limit.is_some_and(|l| sizes[set] > *l) {
                continue;
            }
            let low = set & set.wrapping_neg();
            let rest = set ^ low;
            let mut best: Option<(C, C, usize)> = None;
            // 同じ費用なら、並びを変えない分け方（左の全部が右より前）
            let split = |l: usize| l.ilog2() < (set ^ l).trailing_zeros();
            // いちばん若いテンソルのある側だけを動かす（左右を入れ替えた組は同じ）
            let mut part = rest;
            loop {
                part = part.wrapping_sub(1) & rest;
                let (l, r) = (part | low, set ^ (part | low));
                if let (Some(a), Some(b)) = (&table[l], &table[r]) {
                    let cost = size(bits[l].iter().zip(&bits[r]).map(|(x, y)| x | y).collect());
                    let (ca, cb, ma, mb) = if narrow { (&a.1, &b.1, &a.0, &b.0) } else { (&a.0, &b.0, &a.1, &b.1) };
                    let count = ca.plus(cb).plus(&cost);
                    let mut wide = ma.max(mb).clone();
                    if set != full {
                        wide = wide.max(sizes[set].clone());
                    }
                    let key = if narrow { (wide, count) } else { (count, wide) };
                    if best.as_ref().is_none_or(|b| (&key.0, &key.1, !split(l)) < (&b.0, &b.1, !split(b.2))) {
                        best = Some((key.0, key.1, l));
                    }
                }
                if part == 0 {
                    break;
                }
            }
            table[set] = best;
        }
        fn read<C>(table: &[Option<(C, C, usize)>], set: usize) -> Option<Tree> {
            if set & (set - 1) == 0 {
                return Some(Tree::Leaf(set.trailing_zeros() as usize));
            }
            let l = table[set].as_ref()?.2;
            Some(Tree::join(read(table, l)?, read(table, set ^ l)?))
        }
        read(&table, full)
    }

    /// 並びを変えずに括弧だけを付ける順の中で、掛け算が最小のもの（同じなら、途中の最大が小さいほう）
    pub fn best_brackets(&self) -> Option<Tree> {
        let n = self.axes.len();
        let mut table: Vec<Vec<Option<(C, C, Tree)>>> = vec![vec![None; n + 1]; n];
        for (k, row) in table.iter_mut().enumerate() {
            row[k + 1] = Some((C::of(0), C::of(0), Tree::Leaf(k)));
        }
        for len in 2..=n {
            for a in 0..=n - len {
                let b = a + len;
                let mut best: Option<(C, C, Tree)> = None;
                for m in a + 1..b {
                    let s = self.step(&(a..m).collect::<Vec<_>>(), &(m..b).collect::<Vec<_>>());
                    let (l, r) = (table[a][m].as_ref()?, table[m][b].as_ref()?);
                    let count = l.0.plus(&r.0).plus(&s.products);
                    let mut wide = (&l.1).max(&r.1).clone();
                    if len < n {
                        wide = wide.max(s.size);
                    }
                    if best.as_ref().is_none_or(|x| (&count, &wide) < (&x.0, &x.1)) {
                        best = Some((count, wide, Tree::join(l.2.clone(), r.2.clone())));
                    }
                }
                table[a][b] = best;
            }
        }
        table.first()?.last()?.as_ref().map(|x| x.2.clone())
    }

    /// 1 手ずつ、できるテンソルがいちばん小さい組をまとめた候補（最小とは限らない）
    pub fn greedy(&self) -> Option<Tree> {
        let mut parts: Vec<Tree> = (0..self.axes.len()).map(Tree::Leaf).collect();
        while parts.len() > 1 {
            let sets: Vec<Vec<usize>> = parts.iter().map(Tree::leaves).collect();
            let kept: Vec<Vec<usize>> = sets.iter().map(|s| self.kept(s)).collect();
            let mut best: Option<((bool, C, C), usize, usize)> = None;
            for a in 0..parts.len() {
                for b in a + 1..parts.len() {
                    let apart = !kept[a].iter().any(|i| kept[b].contains(i));
                    let s = self.step(&sets[a], &sets[b]);
                    let key = (apart, s.size, s.products);
                    if best.as_ref().is_none_or(|x| key < x.0) {
                        best = Some((key, a, b));
                    }
                }
            }
            let (_, a, b) = best?;
            let right = parts.remove(b);
            let left = std::mem::replace(&mut parts[a], Tree::Leaf(0));
            parts[a] = Tree::join(left, right);
        }
        parts.pop()
    }
}

/// n 個のテンソルをまとめる順の全部（左右の入れ替えは同じ）。`brackets` なら、並びを変えない括弧の付け方だけ
pub fn trees(n: usize, brackets: bool) -> Vec<Tree> {
    fn of(set: &[usize], brackets: bool) -> Vec<Tree> {
        if let [k] = set {
            return vec![Tree::Leaf(*k)];
        }
        let mut out = Vec::new();
        let mut split = |l: Vec<usize>, r: Vec<usize>| {
            let right = of(&r, brackets);
            for a in of(&l, brackets) {
                out.extend(right.iter().map(|b| Tree::join(a.clone(), b.clone())));
            }
        };
        if brackets {
            (1..set.len()).rev().for_each(|m| split(set[..m].to_vec(), set[m..].to_vec()));
        } else {
            for m in (0..(1usize << (set.len() - 1)) - 1).rev() {
                let left = |j: usize| j == 0 || m >> (j - 1) & 1 == 1;
                let side = |want: bool| (0..set.len()).filter(|j| left(*j) == want).map(|j| set[j]).collect();
                split(side(true), side(false));
            }
        }
        out
    }
    if n == 0 { Vec::new() } else { of(&(0..n).collect::<Vec<_>>(), brackets) }
}

/// 順の数: 全部なら $(2n-3)!!$、括弧の付け方だけならカタラン数。`u128` に収まらなければ None
pub fn count_trees(n: usize, brackets: bool) -> Option<u128> {
    if brackets {
        // C(m) = C(m-1)·2(2m-1)/(m+1)
        return (1..n as u128).try_fold(1u128, |c, m| Some(c.checked_mul(2 * (2 * m - 1))? / (m + 1)));
    }
    (2..n as u128).try_fold(1u128, |c, m| c.checked_mul(2 * m - 1))
}

// ---------------------------------------------------------------------------
// 値
// ---------------------------------------------------------------------------

/// 番号の付いた成分（行優先）
#[derive(Debug, Clone)]
struct Block<T> {
    axes: Vec<usize>,
    data: Vec<T>,
}

/// 番号 `axes` の、番号の値 `at` での成分の位置（行優先）
fn place_of(axes: &[usize], sizes: &[usize], at: &[usize]) -> usize {
    axes.iter().fold(0, |p, i| p * sizes[*i] + at[*i])
}

/// 番号 `axes` の値の組を、後ろがいちばん速く動く順に
fn each(axes: &[usize], sizes: &[usize], at: &mut [usize], f: &mut dyn FnMut(&mut [usize])) {
    match axes.split_first() {
        None => f(at),
        Some((i, rest)) => {
            for v in 0..sizes[*i] {
                at[*i] = v;
                each(rest, sizes, at, f);
            }
        }
    }
}

/// `parts` を掛けて、`keep` のほかの番号で足した成分
fn summed<T: Clone>(parts: &[&Block<T>], keep: &[usize], sizes: &[usize], ring: &Ring<T>) -> Block<T> {
    let mut gone: Vec<usize> = Vec::new();
    for i in parts.iter().flat_map(|p| &p.axes) {
        if !keep.contains(i) && !gone.contains(i) {
            gone.push(*i);
        }
    }
    let mut data = Vec::new();
    let mut at = vec![0; sizes.len()];
    each(keep, sizes, &mut at, &mut |at| {
        let mut total: Option<T> = None;
        each(&gone, sizes, at, &mut |at| {
            let mut term: Option<T> = None;
            for p in parts {
                let v = &p.data[place_of(&p.axes, sizes, at)];
                term = Some(term.map_or_else(|| v.clone(), |t| (ring.mul)(&t, v)));
            }
            if let Some(t) = term {
                total = Some(total.take().map_or_else(|| t.clone(), |s| (ring.add)(&s, &t)));
            }
        });
        data.push(total.unwrap_or_else(|| ring.zero.clone()));
    });
    Block { axes: keep.to_vec(), data }
}

impl Net<u128> {
    fn blocks<T: Clone>(&self, data: &[Vec<T>]) -> Option<(Vec<usize>, Vec<Block<T>>)> {
        let sizes: Vec<usize> = self.sizes.iter().map(|s| usize::try_from(*s).ok()).collect::<Option<_>>()?;
        let blocks: Vec<Block<T>> = self.axes.iter().zip(data).map(|(a, d)| Block { axes: a.clone(), data: d.clone() }).collect();
        let whole = |b: &Block<T>| b.axes.iter().try_fold(1usize, |p, i| p.checked_mul(sizes[*i])) == Some(b.data.len());
        (data.len() == self.axes.len() && blocks.iter().all(whole)).then_some((sizes, blocks))
    }

    /// 順 `t` のとおりにまとめた答えの成分（外に出る番号の行優先）。成分の数が合わなければ None
    pub fn value<T: Clone>(&self, t: &Tree, data: &[Vec<T>], ring: &Ring<T>) -> Option<Vec<T>> {
        let (sizes, blocks) = self.blocks(data)?;
        let made = self.gather(t, &blocks, &sizes, ring);
        Some(summed(&[&made], &self.open, &sizes, ring).data)
    }

    fn gather<T: Clone>(&self, t: &Tree, blocks: &[Block<T>], sizes: &[usize], ring: &Ring<T>) -> Block<T> {
        match t {
            Tree::Leaf(k) => summed(&[&blocks[*k]], &self.kept(&[*k]), sizes, ring),
            Tree::Join(a, b) => {
                let (x, y) = (self.gather(a, blocks, sizes, ring), self.gather(b, blocks, sizes, ring));
                summed(&[&x, &y], &self.kept(&t.leaves()), sizes, ring)
            }
        }
    }

    /// まとめずに、定義の和のまま計算した成分
    pub fn direct<T: Clone>(&self, data: &[Vec<T>], ring: &Ring<T>) -> Option<Vec<T>> {
        let (sizes, blocks) = self.blocks(data)?;
        Some(summed(&blocks.iter().collect::<Vec<_>>(), &self.open, &sizes, ring).data)
    }
}

/// 形 `shape` の成分の、軸 `axis` に行列 `m`（`shape[axis]` 行 × `cols` 列、行優先）を掛けたもの: $T'_{\dots s\dots}=\sum_rT_{\dots r\dots}M_{rs}$。
/// 鎖の隣どうしに $R$ と $R^{-1}$ を挟むときは、左の軸に $R$、右の軸に $(R^{-1})^{\mathsf T}$ を掛ける
pub fn along<T: Clone>(shape: &[usize], data: &[T], axis: usize, m: &[T], cols: usize, ring: &Ring<T>) -> Option<Vec<T>> {
    let rows = *shape.get(axis)?;
    if m.len() != rows * cols || data.len() != shape.iter().product::<usize>() {
        return None;
    }
    let mut sizes = shape.to_vec();
    sizes.push(cols);
    let new = shape.len();
    let keep: Vec<usize> = (0..shape.len()).map(|k| if k == axis { new } else { k }).collect();
    let (t, m) = (Block { axes: (0..shape.len()).collect(), data: data.to_vec() }, Block { axes: vec![axis, new], data: m.to_vec() });
    Some(summed(&[&t, &m], &keep, &sizes, ring).data)
}

// ---------------------------------------------------------------------------
// 図の置き場所
// ---------------------------------------------------------------------------

/// 辺でつないだ数の点を、つながりの近さが画面の近さになるように置く（1 本の辺の長さがおよそ 1）。同じ入力なら、いつも同じ場所
pub fn spots(n: usize, edges: &[(usize, usize)]) -> Vec<[f64; 2]> {
    if n < 2 {
        return vec![[0.0; 2]; n];
    }
    let mut near = vec![Vec::new(); n];
    for (a, b) in edges.iter().filter(|(a, b)| a != b) {
        near[*a].push(*b);
        near[*b].push(*a);
    }
    // 1 本の道なら、横にまっすぐ
    if let Some(line) = path(&near) {
        let mut out = vec![[0.0; 2]; n];
        line.iter().enumerate().for_each(|(k, v)| out[*v] = [k as f64, 0.0]);
        return out;
    }
    let far: Vec<Vec<Option<usize>>> = (0..n).map(|a| steps_from(a, &near)).collect();
    let longest = far.iter().flatten().flatten().max().copied().unwrap_or(1);
    let gap = |a: usize, b: usize| far[a][b].map_or(longest as f64 + 1.0, |d| d as f64);
    // 近い点から順に並べた円・番号順の円・渦巻きから始めて、ずれのいちばん小さいもの
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|v| (far[0][*v].unwrap_or(n), *v));
    let turn = std::f64::consts::TAU / n as f64;
    let ring = |list: &[usize]| {
        let mut p = vec![[0.0; 2]; n];
        list.iter().enumerate().for_each(|(k, v)| p[*v] = [longest as f64 * 0.5 * (turn * k as f64).cos(), longest as f64 * 0.5 * (turn * k as f64).sin()]);
        p
    };
    let swirl = |list: &[usize]| {
        let mut p = vec![[0.0; 2]; n];
        list.iter().enumerate().for_each(|(k, v)| p[*v] = [(k as f64).sqrt() * (2.4 * k as f64).cos() * 0.7, (k as f64).sqrt() * (2.4 * k as f64).sin() * 0.7]);
        p
    };
    let natural: Vec<usize> = (0..n).collect();
    let mut best: Option<(f64, Vec<[f64; 2]>)> = None;
    for mut p in [ring(&natural), ring(&order), swirl(&order), swirl(&natural)] {
        for _ in 0..200 {
            for a in 0..n {
                let (mut sum, mut weight) = ([0.0; 2], 0.0);
                for b in (0..n).filter(|b| *b != a) {
                    let d = gap(a, b);
                    let w = 1.0 / (d * d);
                    let v = [p[a][0] - p[b][0], p[a][1] - p[b][1]];
                    let l = v[0].hypot(v[1]).max(1e-9);
                    for k in 0..2 {
                        sum[k] += w * (p[b][k] + d * v[k] / l);
                    }
                    weight += w;
                }
                p[a] = [sum[0] / weight, sum[1] / weight];
            }
        }
        let mut off = 0.0;
        for a in 0..n {
            for b in 0..a {
                let d = gap(a, b);
                off += ((p[a][0] - p[b][0]).hypot(p[a][1] - p[b][1]) - d).powi(2) / (d * d);
            }
        }
        if best.as_ref().is_none_or(|x| off < x.0 - 1e-6) {
            best = Some((off, p));
        }
    }
    let mut p = best.map(|b| b.1).unwrap_or_default();
    // 辺がなるべく横か縦になるように回し、横長に、初めの点を左上に
    let (mut c, mut s) = (0.0, 0.0);
    for (a, b) in edges.iter().filter(|(a, b)| a != b) {
        let t = 4.0 * (p[*b][1] - p[*a][1]).atan2(p[*b][0] - p[*a][0]);
        c += t.cos();
        s += t.sin();
    }
    let t = if c.hypot(s) < 1e-3 { 0.0 } else { -s.atan2(c) / 4.0 };
    p.iter_mut().for_each(|v| *v = [v[0] * t.cos() - v[1] * t.sin(), v[0] * t.sin() + v[1] * t.cos()]);
    let span = |p: &[[f64; 2]], k: usize| p.iter().map(|v| v[k]).fold(f64::MIN, f64::max) - p.iter().map(|v| v[k]).fold(f64::MAX, f64::min);
    if span(&p, 1) > span(&p, 0) + 1e-6 {
        p.iter_mut().for_each(|v| *v = [-v[1], v[0]]);
    }
    let middle = |p: &[[f64; 2]], k: usize| p.iter().map(|v| v[k]).sum::<f64>() / n as f64;
    if p[0][0] > middle(&p, 0) + 1e-6 {
        p.iter_mut().for_each(|v| v[0] = -v[0]);
    }
    if p[0][1] < middle(&p, 1) - 1e-6 {
        p.iter_mut().for_each(|v| v[1] = -v[1]);
    }
    p
}

/// 点 `a` からの、辺の数（届かなければ None）
fn steps_from(a: usize, near: &[Vec<usize>]) -> Vec<Option<usize>> {
    let mut far = vec![None; near.len()];
    far[a] = Some(0);
    let mut queue = VecDeque::from([(a, 0)]);
    while let Some((v, d)) = queue.pop_front() {
        for w in &near[v] {
            if far[*w].is_none() {
                far[*w] = Some(d + 1);
                queue.push_back((*w, d + 1));
            }
        }
    }
    far
}

/// 全部の点を 1 本につなぐ道なら、その順（番号の若い端から）
fn path(near: &[Vec<usize>]) -> Option<Vec<usize>> {
    let neighbours = |v: usize| {
        let mut l = near[v].clone();
        l.sort_unstable();
        l.dedup();
        l
    };
    let ends: Vec<usize> = (0..near.len()).filter(|v| neighbours(*v).len() == 1).collect();
    let [first, _] = ends[..] else { return None };
    let mut out = vec![first];
    while let Some(next) = neighbours(*out.last()?).into_iter().find(|w| !out.contains(w)) {
        if neighbours(next).len() > 2 {
            return None;
        }
        out.push(next);
    }
    (out.len() == near.len()).then_some(out)
}

#[cfg(test)]
mod tests;
