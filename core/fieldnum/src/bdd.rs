//! 決定図（変数の順を決めて、同じ部分をまとめる）（文書 32 の BA9）。式を知らない純粋な関数だけを置く。
//!
//! 値の表は番号の順の 2ⁿ 個（先頭の変数が最上位のビット。`cube.rs` と同じ）。順 `order` は、上の段から使う変数の番号。
//!
//! - 節 = 上の段の変数を決めて残る関数のうち、その段の変数で値の変わるもの。**同じ関数は 1 つにまとめ、変数によらない所は飛ばす**
//!   （f = (¬x ∧ f|ₓ₌₀) ∨ (x ∧ f|ₓ₌₁) を 1 段ずつ開いたもの）。0・1 の箱は節に数えない
//! - どの順がいちばん少ないかは [`extremes`]（上に置く変数の集まりごとに 1 回だけ数えるので、n! 通りを並べない）
//! - 図の置き場所は [`layout`]（段をまたぐ線は、間の段に自分の通り道を取る。ほかの節に重ならない）

use std::collections::HashMap;

use crate::cube::bit;

/// 行き先: 0・1 の箱か、節の番号
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ref {
    Leaf(bool),
    Node(usize),
}

/// 節 1 つ: 段（`order` の何番目か）と、変数が 0・1 のときの行き先
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub level: usize,
    pub to: [Ref; 2],
}

/// 決定図。節は上の段から順（同じ段は、上から 0 の側を先にたどって出てきた順）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagram {
    pub order: Vec<usize>,
    pub nodes: Vec<Node>,
    pub root: Ref,
}

/// 並べ替えた番号（`order` の先頭が最上位のビット）から、元の番号へ
fn original(n: usize, order: &[usize], code: usize) -> usize {
    order.iter().enumerate().filter(|(j, _)| code & bit(n, *j) != 0).map(|(_, k)| bit(n, *k)).sum()
}

/// 順 `order`（0〜n−1 の並べ替え）の決定図
pub fn build(values: &[bool], order: &[usize]) -> Diagram {
    let n = order.len();
    // 0 と 1 は箱、2 からが節（下の段から番号を付ける）
    let mut ids: Vec<usize> = (0..values.len()).map(|c| usize::from(values[original(n, order, c)])).collect();
    let mut found: Vec<(usize, usize, usize)> = Vec::new();
    for level in (0..n).rev() {
        let mut same: HashMap<(usize, usize), usize> = HashMap::new();
        ids = ids
            .chunks_exact(2)
            .map(|p| {
                if p[0] == p[1] {
                    return p[0];
                }
                *same.entry((p[0], p[1])).or_insert_with(|| {
                    found.push((level, p[0], p[1]));
                    found.len() + 1
                })
            })
            .collect();
    }
    let mut out = Diagram { order: order.to_vec(), nodes: Vec::new(), root: Ref::Leaf(ids[0] == 1) };
    if ids[0] < 2 {
        return out;
    }
    // 上の段から、出てきた順に番号を付け直す
    let mut by_level: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut seen = vec![false; found.len()];
    let mut place = vec![0; found.len()];
    let mut count = 0;
    let top = ids[0] - 2;
    by_level[found[top].0].push(top);
    seen[top] = true;
    for level in 0..n {
        for i in std::mem::take(&mut by_level[level]) {
            place[i] = count;
            count += 1;
            for to in [found[i].1, found[i].2] {
                if to >= 2 && !std::mem::replace(&mut seen[to - 2], true) {
                    by_level[found[to - 2].0].push(to - 2);
                }
            }
        }
    }
    let to = |id: usize| if id < 2 { Ref::Leaf(id == 1) } else { Ref::Node(place[id - 2]) };
    out.nodes = vec![Node { level: 0, to: [Ref::Leaf(false); 2] }; found.len()];
    for (i, (level, low, high)) in found.iter().enumerate() {
        out.nodes[place[i]] = Node { level: *level, to: [to(*low), to(*high)] };
    }
    out.root = to(ids[0]);
    out
}

impl Diagram {
    /// 割り当て `code`（元の変数の番号の順）でたどる道: 通る節と、選んだ枝（1 の側か）。最後の箱
    pub fn path(&self, code: usize) -> (Vec<(usize, bool)>, bool) {
        let n = self.order.len();
        let (mut at, mut out) = (self.root, Vec::new());
        loop {
            match at {
                Ref::Leaf(v) => return (out, v),
                Ref::Node(i) => {
                    let one = code & bit(n, self.order[self.nodes[i].level]) != 0;
                    out.push((i, one));
                    at = self.nodes[i].to[usize::from(one)];
                }
            }
        }
    }

    /// 節 `i` から下が表す関数の値（残りの変数 `order[level..]` の、元の番号の順に並べ直した表と、その変数の番号）
    pub fn function(&self, i: usize) -> (Vec<usize>, Vec<bool>) {
        let mut vars: Vec<usize> = self.order[self.nodes[i].level..].to_vec();
        vars.sort_unstable();
        let m = vars.len();
        let n = self.order.len();
        let values = (0..1usize << m)
            .map(|c| {
                let code: usize = vars.iter().enumerate().filter(|(j, _)| c & bit(m, *j) != 0).map(|(_, k)| bit(n, *k)).sum();
                let mut at = Ref::Node(i);
                loop {
                    match at {
                        Ref::Leaf(v) => return v,
                        Ref::Node(i) => at = self.nodes[i].to[usize::from(code & bit(n, self.order[self.nodes[i].level]) != 0)],
                    }
                }
            })
            .collect();
        (vars, values)
    }
}

/// 節の数がいちばん少ない順と、いちばん多い順（それぞれの節の数）。同じ数の順がいくつかあれば、元の順に近いほう。
///
/// ある段の節の数は、上に置いた変数の**集まり**だけで決まり、上の中での順によらない。それで集まり 2ⁿ 個について 1 回ずつ数えればよい
/// （手間は 3ⁿ·n ほど）
pub fn extremes(values: &[bool]) -> [(Vec<usize>, usize); 2] {
    let n = values.len().trailing_zeros() as usize;
    // 集まり S（上に置いた変数のビット）→ S の割り当てごとの、残りの関数の番号
    let full = (1usize << n) - 1;
    let mut layer: HashMap<usize, Vec<usize>> = HashMap::from([(full, values.iter().map(|v| usize::from(*v)).collect())]);
    // 集まり S から下の段の節の数の [最小, 最大] と、次に置く変数
    let mut best: Vec<[(usize, usize); 2]> = vec![[(0, n); 2]; 1 << n];
    for size in (0..n).rev() {
        let mut next = HashMap::new();
        for s in (0..1usize << n).filter(|s| s.count_ones() as usize == size) {
            let mut names = Vec::new();
            let mut choice = [(usize::MAX, n), (0, n)];
            for k in (0..n).filter(|k| s & bit(n, *k) == 0) {
                let b = bit(n, k);
                let below = &layer[&(s | b)];
                // S ∪ {k} の割り当ての番号の中で、k が何番目のビットか
                let low = ((s | b) & (b - 1)).count_ones();
                let at = |a: usize, one: usize| below[(a >> low) << (low + 1) | one << low | a & ((1 << low) - 1)];
                let mut same = HashMap::new();
                let mut count = 0;
                let ids: Vec<usize> = (0..1usize << size)
                    .map(|a| {
                        let pair = (at(a, 0), at(a, 1));
                        let new = same.len();
                        *same.entry(pair).or_insert_with(|| {
                            count += usize::from(pair.0 != pair.1);
                            new
                        })
                    })
                    .collect();
                let rest = &best[s | b];
                if count + rest[0].0 < choice[0].0 {
                    choice[0] = (count + rest[0].0, k);
                }
                if choice[1].1 == n || count + rest[1].0 > choice[1].0 {
                    choice[1] = (count + rest[1].0, k);
                }
                if names.is_empty() {
                    names = ids;
                }
            }
            best[s] = choice;
            next.insert(s, names);
        }
        layer = next;
    }
    [0, 1].map(|w| {
        let (mut s, mut order) = (0, Vec::new());
        while order.len() < n {
            let k = best[s][w].1;
            order.push(k);
            s |= bit(n, k);
        }
        (order, best[0][w].0)
    })
}

/// 図の置き場所。縦は段（上の段から 0, 1, …。箱は n 段目）、横は中心が 0
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub nodes: Vec<f64>,
    /// 0・1 の箱の横の位置
    pub leaves: [f64; 2],
    /// 節 i の枝（0 の側・1 の側）が通る (横, 段)。始めは節、終わりは行き先
    pub edges: Vec<[Vec<(f64, usize)>; 2]>,
}

/// 段の中の 1 つ: 節・箱・線の通り道（節, 枝）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Node(usize),
    Leaf(bool),
    Way(usize, usize),
}

/// 節どうし・線の通り道の間隔
const NODE_GAP: f64 = 1.0;
const WAY_GAP: f64 = 0.4;
/// 並べ替えの回数
const SWEEPS: usize = 12;

pub fn layout(d: &Diagram) -> Layout {
    let n = d.order.len();
    let level_of = |r: Ref| match r {
        Ref::Leaf(_) => n,
        Ref::Node(i) => d.nodes[i].level,
    };
    let mut rows: Vec<Vec<Item>> = vec![Vec::new(); n + 1];
    for (i, node) in d.nodes.iter().enumerate() {
        rows[node.level].push(Item::Node(i));
        for (side, to) in node.to.iter().enumerate() {
            (node.level + 1..level_of(*to)).for_each(|l| rows[l].push(Item::Way(i, side)));
        }
    }
    rows[n] = vec![Item::Leaf(false), Item::Leaf(true)];
    // 隣の段とのつながり（段 l の a 番目 — 段 l+1 の b 番目を、項目で）
    let find = |rows: &[Vec<Item>]| -> Vec<HashMap<(u8, usize), usize>> { rows.iter().map(|r| r.iter().enumerate().map(|(p, i)| (key(*i), p)).collect()).collect() };
    let mut links: Vec<Vec<(Item, Item)>> = vec![Vec::new(); n];
    for (i, node) in d.nodes.iter().enumerate() {
        for (side, to) in node.to.iter().enumerate() {
            let end = level_of(*to);
            for (l, link) in links.iter_mut().enumerate().take(end).skip(node.level) {
                let a = if l == node.level { Item::Node(i) } else { Item::Way(i, side) };
                let b = if l + 1 < end { Item::Way(i, side) } else { leaf_or_node(*to) };
                link.push((a, b));
            }
        }
    }
    let crossings = |rows: &[Vec<Item>]| -> usize {
        let at = find(rows);
        links
            .iter()
            .enumerate()
            .map(|(l, list)| {
                let mut p: Vec<(usize, usize)> = list.iter().map(|(a, b)| (at[l][&key(*a)], at[l + 1][&key(*b)])).collect();
                p.sort_unstable();
                (0..p.len()).map(|i| p[i + 1..].iter().filter(|q| q.0 > p[i].0 && q.1 < p[i].1).count()).sum::<usize>()
            })
            .sum()
    };
    // 隣の段の真ん中（重心）の順に並べ直すことを、上から・下からくり返す
    let small = links.iter().all(|l| l.len() <= 400);
    let mut best = (if small { crossings(&rows) } else { 0 }, rows.clone());
    for turn in 0..if small { SWEEPS } else { 2 } {
        let down = turn % 2 == 0;
        for step in 0..n {
            // 動かす段 l と、見る段
            let (l, seen) = if down { (step + 1, step) } else { (n - 1 - step, n - step) };
            let at: HashMap<(u8, usize), usize> = rows[seen].iter().enumerate().map(|(p, i)| (key(*i), p)).collect();
            let mut sums: HashMap<(u8, usize), (f64, f64)> = HashMap::new();
            for (a, b) in &links[l.min(seen)] {
                let (mine, other) = if down { (b, a) } else { (a, b) };
                let e = sums.entry(key(*mine)).or_default();
                *e = (e.0 + at[&key(*other)] as f64, e.1 + 1.0);
            }
            if l < n {
                let mut row: Vec<(f64, Item)> = rows[l].iter().enumerate().map(|(p, i)| (sums.get(&key(*i)).map_or(p as f64, |s| s.0 / s.1), *i)).collect();
                row.sort_by(|a, b| a.0.total_cmp(&b.0));
                rows[l] = row.into_iter().map(|r| r.1).collect();
            }
        }
        if small {
            let c = crossings(&rows);
            if c < best.0 {
                best = (c, rows.clone());
            }
        } else {
            best.1.clone_from(&rows);
        }
    }
    let rows = best.1;
    // 横の位置: 間隔を守ったまま、つながる相手の平均に近づける
    let half = |i: Item| if matches!(i, Item::Way(..)) { 0.5 * WAY_GAP } else { 0.5 * NODE_GAP };
    let gaps: Vec<Vec<f64>> = rows
        .iter()
        .map(|r| {
            let mut x = 0.0;
            r.iter()
                .enumerate()
                .map(|(p, i)| {
                    if p > 0 {
                        x += half(r[p - 1]) + half(*i);
                    }
                    x
                })
                .collect()
        })
        .collect();
    let at = find(&rows);
    let mut x: Vec<Vec<f64>> = gaps.iter().map(|g| g.iter().map(|v| v - 0.5 * g.last().unwrap_or(&0.0)).collect()).collect();
    for turn in 0..2 * SWEEPS {
        let down = turn % 2 == 0;
        for step in 0..=n {
            let l = if down { step } else { n - step };
            let mut sums = vec![(0.0, 0.0); rows[l].len()];
            if l > 0 {
                for (a, b) in &links[l - 1] {
                    let s = &mut sums[at[l][&key(*b)]];
                    *s = (s.0 + x[l - 1][at[l - 1][&key(*a)]], s.1 + 1.0);
                }
            }
            if l < n {
                for (a, b) in &links[l] {
                    let s = &mut sums[at[l][&key(*a)]];
                    *s = (s.0 + x[l + 1][at[l + 1][&key(*b)]], s.1 + 1.0);
                }
            }
            let want: Vec<f64> = sums.iter().enumerate().map(|(p, s)| if s.1 > 0.0 { s.0 / s.1 } else { x[l][p] }).collect();
            x[l] = spaced(&want, &gaps[l]);
        }
    }
    // 真ん中を 0 に
    let (low, high) = x.iter().flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
    let middle = if low.is_finite() { 0.5 * (low + high) } else { 0.0 };
    let of = |l: usize, i: Item| x[l][at[l][&key(i)]] - middle;
    Layout {
        nodes: d.nodes.iter().enumerate().map(|(i, v)| of(v.level, Item::Node(i))).collect(),
        leaves: [false, true].map(|v| of(n, Item::Leaf(v))),
        edges: d
            .nodes
            .iter()
            .enumerate()
            .map(|(i, node)| {
                [0, 1].map(|side| {
                    let end = level_of(node.to[side]);
                    let mut p = vec![(of(node.level, Item::Node(i)), node.level)];
                    p.extend((node.level + 1..end).map(|l| (of(l, Item::Way(i, side)), l)));
                    p.push((of(end, leaf_or_node(node.to[side])), end));
                    p
                })
            })
            .collect(),
    }
}

fn leaf_or_node(r: Ref) -> Item {
    match r {
        Ref::Leaf(v) => Item::Leaf(v),
        Ref::Node(i) => Item::Node(i),
    }
}

/// 項目の鍵
fn key(i: Item) -> (u8, usize) {
    match i {
        Item::Node(i) => (0, i),
        Item::Leaf(v) => (1, usize::from(v)),
        Item::Way(i, side) => (2, 2 * i + side),
    }
}

/// 置きたい所 `want` に近く（二乗の和が最小）、左からの間隔が `gaps` の差より狭くならない並び
fn spaced(want: &[f64], gaps: &[f64]) -> Vec<f64> {
    // 間隔の分を引けば「小さい順のまま、いちばん近い列」。逆になった隣を、平均にまとめていく
    let mut blocks: Vec<(f64, usize)> = Vec::new();
    for (w, g) in want.iter().zip(gaps) {
        let mut now = (w - g, 1);
        while let Some(last) = blocks.last().filter(|b| b.0 > now.0).copied() {
            blocks.pop();
            let m = last.1 + now.1;
            now = ((last.0 * last.1 as f64 + now.0 * now.1 as f64) / m as f64, m);
        }
        blocks.push(now);
    }
    blocks.iter().flat_map(|(v, m)| std::iter::repeat_n(*v, *m)).zip(gaps).map(|(v, g)| v + g).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(n: usize, f: impl Fn(&[bool]) -> bool) -> Vec<bool> {
        (0..1usize << n).map(|c| f(&(0..n).map(|k| c & bit(n, k) != 0).collect::<Vec<_>>())).collect()
    }

    fn size(v: &[bool], order: &[usize]) -> usize {
        build(v, order).nodes.len()
    }

    fn permutations(n: usize) -> Vec<Vec<usize>> {
        if n == 0 {
            return vec![Vec::new()];
        }
        permutations(n - 1).into_iter().flat_map(|p| (0..n).map(move |i| { let mut q = p.clone(); q.insert(i, n - 1); q })).collect()
    }

    /// 定義のとおりに数える: 上の段の変数を決めて残る関数のうち、その段の変数で値の変わる、違うものの数
    fn by_definition(v: &[bool], order: &[usize]) -> usize {
        let n = order.len();
        (0..n)
            .map(|l| {
                let mut seen: Vec<Vec<bool>> = (0..1usize << l).map(|a| (0..1usize << (n - l)).map(|r| v[original(n, order, a << (n - l) | r)]).collect()).collect();
                seen.sort();
                seen.dedup();
                seen.iter().filter(|s| s[..s.len() / 2] != s[s.len() / 2..]).count()
            })
            .sum()
    }

    #[test]
    fn known_sizes() {
        let f = table(3, |b| b[0] && !b[1] || b[2]);
        assert_eq!([[0, 1, 2], [2, 0, 1], [0, 2, 1]].map(|o| size(&f, &o)), [3, 3, 4]);
        for o in permutations(3) {
            assert_eq!(size(&table(3, |b| u8::from(b[0]) + u8::from(b[1]) + u8::from(b[2]) >= 2), &o), 4);
            assert_eq!(size(&table(3, |b| b[0] ^ b[1] ^ b[2]), &o), 5);
        }
        let pairs = table(6, |b| b[0] && b[1] || b[2] && b[3] || b[4] && b[5]);
        assert_eq!(size(&pairs, &[0, 1, 2, 3, 4, 5]), 6);
        assert_eq!(size(&pairs, &[0, 2, 4, 1, 3, 5]), 14);
        // 定数・使わない変数
        assert_eq!(build(&[true; 4], &[0, 1]), Diagram { order: vec![0, 1], nodes: vec![], root: Ref::Leaf(true) });
        assert_eq!(size(&table(3, |b| b[1]), &[0, 1, 2]), 1);
        assert_eq!(build(&[false], &[]).root, Ref::Leaf(false));
    }

    /// 3 変数の 256 個の関数と 6 通りの順の全部: 定義の数と同じ・道の終わりが値・いちばん少ない順と多い順
    #[test]
    fn every_function_of_three() {
        for f in 0..256u32 {
            let v: Vec<bool> = (0..8).map(|k| f >> k & 1 == 1).collect();
            let mut sizes = Vec::new();
            for o in permutations(3) {
                let d = build(&v, &o);
                assert_eq!(d.nodes.len(), by_definition(&v, &o));
                (0..8).for_each(|c| assert_eq!(d.path(c).1, v[c]));
                assert!(d.nodes.iter().all(|x| x.to[0] != x.to[1]));
                assert!(d.nodes.windows(2).all(|w| w[0].level <= w[1].level));
                sizes.push(d.nodes.len());
            }
            let [few, many] = extremes(&v);
            assert_eq!((few.1, many.1), (*sizes.iter().min().unwrap(), *sizes.iter().max().unwrap()));
            assert_eq!((size(&v, &few.0), size(&v, &many.0)), (few.1, many.1));
        }
    }

    #[test]
    fn extremes_of_five() {
        // 5 変数の、規則の無い表で、120 通りの全部と比べる
        let mut s = 12345u64;
        for _ in 0..12 {
            let v: Vec<bool> = (0..32).map(|_| { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); s >> 60 < 6 }).collect();
            let sizes: Vec<usize> = permutations(5).iter().map(|o| size(&v, o)).collect();
            let [few, many] = extremes(&v);
            assert_eq!((few.1, many.1), (*sizes.iter().min().unwrap(), *sizes.iter().max().unwrap()));
            assert_eq!(size(&v, &few.0), few.1);
        }
        // もう少ない順なら、書いた順のまま
        assert_eq!(extremes(&table(3, |b| b[0] && !b[1] || b[2]))[0], (vec![0, 1, 2], 3));
        assert_eq!(extremes(&[true]), [(vec![], 0), (vec![], 0)]);
    }

    #[test]
    fn functions_below_a_node() {
        let d = build(&table(3, |b| b[0] && !b[1] || b[2]), &[0, 1, 2]);
        // 上: x、x = 1 の側: ¬y ∨ z、下: z
        assert_eq!(d.nodes[0].level, 0);
        assert_eq!(d.nodes[1].level, 1);
        assert_eq!(d.function(1), (vec![1, 2], vec![true, true, false, true]));
        assert_eq!(d.function(2), (vec![2], vec![false, true]));
        assert_eq!(d.path(0b110), (vec![(0, true), (1, true), (2, false)], false));
        assert_eq!(d.path(0b100), (vec![(0, true), (1, false)], true));
    }

    /// 節・箱・通り道は、同じ段で重ならない。線は 1 段ずつ下りる
    #[test]
    fn nothing_overlaps() {
        let pairs = table(6, |b| b[0] && b[1] || b[2] && b[3] || b[4] && b[5]);
        for o in [[0, 1, 2, 3, 4, 5], [0, 2, 4, 1, 3, 5], [5, 0, 3, 2, 1, 4]] {
            let d = build(&pairs, &o);
            let l = layout(&d);
            let mut at: Vec<(usize, f64, f64)> = d.nodes.iter().zip(&l.nodes).map(|(n, x)| (n.level, *x, 0.5)).collect();
            at.extend(l.leaves.iter().map(|x| (6, *x, 0.5)));
            for p in l.edges.iter().flatten() {
                assert!(p.windows(2).all(|w| w[1].1 == w[0].1 + 1));
                at.extend(p[1..p.len() - 1].iter().map(|(x, r)| (*r, *x, 0.2)));
            }
            for (i, a) in at.iter().enumerate() {
                for b in &at[i + 1..] {
                    assert!(a.0 != b.0 || (a.1 - b.1).abs() > a.2 + b.2 - 1e-9, "{a:?} と {b:?}");
                }
            }
            let (low, high) = at.iter().fold((0.0f64, 0.0f64), |(p, q), a| (p.min(a.1), q.max(a.1)));
            assert!((low + high).abs() < 1e-9 && l.leaves[0] < l.leaves[1]);
        }
        let l = layout(&build(&[true, true], &[0]));
        assert!(l.nodes.is_empty() && l.edges.is_empty());
    }
}
