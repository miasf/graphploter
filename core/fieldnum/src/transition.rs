//! 有限の状態の図（固定点・周期・流れ込む木・更新の順番）（文書 32 の BA8）。式を知らない純粋な関数だけを置く。
//!
//! 状態は番号 0 〜 N−1、行き先は番号の表 `to[s]`。0・1 の n 個の組の番号は、先頭の変数が最上位のビット（[`crate::cube::bit`] と同じ）。
//!
//! - 行き先が 1 つの表は [`flow`]（どの状態も、有限の歩数で周期に入る）
//! - 更新の順番は [`in_order`]（1 つずつ順に。次の成分は、替えた後の値で計算する）と [`one_at_a_time`]（どれか 1 つだけ。行き先が枝分かれする）
//! - 行き先が何個もある図は [`trapped`]（入ったら出られない集まり）
//! - 輪と木の置き場所は [`rings`]

use crate::cube::bit;

/// 行き先が 1 つの表の、動きの全部
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Flow {
    /// 周期の全部。どれも、いちばん小さい番号から、進む順。並びは、その番号の順
    pub cycles: Vec<Vec<u32>>,
    /// 状態ごとの、行き着く周期の番号
    pub basin: Vec<u32>,
    /// 状態ごとの、周期に入るまでの歩数（周期の上なら 0）
    pub steps: Vec<u32>,
    /// 行き先に現れる状態の数
    pub image: usize,
    /// 行き先が同じ、別の 2 つの状態（番号の組の小さいもの）。無ければ 1 対 1
    pub clash: Option<(u32, u32)>,
}

impl Flow {
    /// 固定点の全部
    pub fn fixed(&self) -> impl Iterator<Item = u32> + '_ {
        self.cycles.iter().filter(|c| c.len() == 1).map(|c| c[0])
    }

    /// 1 対 1（だから可逆）か
    pub fn reversible(&self) -> bool {
        self.clash.is_none()
    }

    /// 周期に入るまでの、いちばん長い歩数
    pub fn longest(&self) -> u32 {
        self.steps.iter().copied().max().unwrap_or(0)
    }

    /// 何回ですべての状態が元に戻るか（1 対 1 のときだけ。周期の長さの最小公倍数。大きすぎれば None）
    pub fn returns(&self) -> Option<u128> {
        if !self.reversible() {
            return None;
        }
        self.cycles.iter().try_fold(1u128, |m, c| {
            let n = c.len() as u128;
            (m / gcd(m, n)).checked_mul(n)
        })
    }
}

fn gcd(a: u128, b: u128) -> u128 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// 表の動きを調べる（`to` の値は、どれも表の中）
pub fn flow(to: &[u32]) -> Flow {
    const NONE: u32 = u32::MAX;
    let n = to.len();
    let mut out = Flow { basin: vec![NONE; n], steps: vec![0; n], ..Default::default() };
    // 今たどっている道の、何歩目か
    let mut seen = vec![NONE; n];
    for start in 0..n {
        let mut path = Vec::new();
        let mut s = start;
        while out.basin[s] == NONE && seen[s] == NONE {
            seen[s] = path.len() as u32;
            path.push(s);
            s = to[s] as usize;
        }
        let mut tail = path.len();
        if out.basin[s] == NONE {
            // 今の道に戻ってきた: 新しい周期
            tail = seen[s] as usize;
            let id = out.cycles.len() as u32;
            path[tail..].iter().for_each(|&c| out.basin[c] = id);
            out.cycles.push(path[tail..].iter().map(|&c| c as u32).collect());
        }
        for k in (0..tail).rev() {
            let next = to[path[k]] as usize;
            out.basin[path[k]] = out.basin[next];
            out.steps[path[k]] = out.steps[next] + 1;
        }
    }
    // 番号の順にそろえる
    for c in &mut out.cycles {
        let least = (0..c.len()).min_by_key(|&k| c[k]).unwrap_or(0);
        c.rotate_left(least);
    }
    let mut order: Vec<usize> = (0..out.cycles.len()).collect();
    order.sort_by_key(|&k| out.cycles[k][0]);
    let mut place = vec![0u32; order.len()];
    order.iter().enumerate().for_each(|(k, &old)| place[old] = k as u32);
    out.basin.iter_mut().for_each(|b| *b = place[*b as usize]);
    out.cycles.sort_by_key(|c| c[0]);
    let mut first = vec![NONE; n];
    for (s, &t) in to.iter().enumerate() {
        match first[t as usize] {
            NONE => {
                first[t as usize] = s as u32;
                out.image += 1;
            }
            f => out.clash = Some(out.clash.map_or((f, s as u32), |c| c.min((f, s as u32)))),
        }
    }
    out
}

/// 同時の更新の表 `to`（0・1 の n 個の組）から、成分を `order` の順に 1 つずつ替えた 1 回分の表。後の成分は、**替えた後の値**で計算する
pub fn in_order(n: usize, to: &[u32], order: &[usize]) -> Vec<u32> {
    (0..to.len())
        .map(|s| {
            order.iter().fold(s, |now, &k| {
                let b = bit(n, k);
                now & !b | to[now] as usize & b
            }) as u32
        })
        .collect()
}

/// どれか 1 つの成分だけを替えたときの行き先: 状態ごとに (行き先, 替えた成分)。値の変わらない成分は、同じ状態への行き先になる
pub fn one_at_a_time(n: usize, to: &[u32], s: usize) -> Vec<(u32, usize)> {
    (0..n).map(|k| ((s & !bit(n, k) | to[s] as usize & bit(n, k)) as u32, k)).collect()
}

/// 行き先が何個もある図 `next` の、入ったら出られない、これ以上小さくできない集まりの全部（番号の順）
pub fn trapped(next: &[Vec<u32>]) -> Vec<Vec<u32>> {
    // 強連結成分（Tarjan。深い道でもあふれないように、再帰を使わない）
    const NONE: usize = usize::MAX;
    let n = next.len();
    let (mut index, mut low, mut of) = (vec![NONE; n], vec![0; n], vec![NONE; n]);
    let (mut stack, mut groups): (Vec<usize>, Vec<Vec<u32>>) = (Vec::new(), Vec::new());
    let mut count = 0;
    for root in 0..n {
        if index[root] != NONE {
            continue;
        }
        let mut work = vec![(root, 0usize)];
        while let Some(&mut (v, ref mut at)) = work.last_mut() {
            if *at == 0 {
                index[v] = count;
                low[v] = count;
                count += 1;
                stack.push(v);
            }
            if let Some(&w) = next[v].get(*at) {
                *at += 1;
                let w = w as usize;
                if index[w] == NONE {
                    work.push((w, 0));
                } else if of[w] == NONE {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            // 行き先の無い状態も、ここで 1 回だけ片付く
            work.pop();
            if let Some(&(u, _)) = work.last() {
                low[u] = low[u].min(low[v]);
            }
            if low[v] == index[v] {
                let cut = stack.iter().rposition(|&w| w == v).unwrap_or(0);
                let mut group: Vec<u32> = stack.drain(cut..).map(|w| w as u32).collect();
                group.iter().for_each(|&w| of[w as usize] = groups.len());
                group.sort_unstable();
                groups.push(group);
            }
        }
    }
    let mut out: Vec<Vec<u32>> = (0..groups.len())
        .filter(|&g| groups[g].iter().all(|&s| next[s as usize].iter().all(|&t| of[t as usize] == g)))
        .map(|g| groups[g].clone())
        .collect();
    out.sort();
    out
}

/// `from` から行ける状態（自分も。番号の順）
pub fn reachable(next: &[Vec<u32>], from: usize) -> Vec<u32> {
    let mut seen = vec![false; next.len()];
    let mut work = vec![from];
    seen[from] = true;
    while let Some(s) = work.pop() {
        for &t in &next[s] {
            if !std::mem::replace(&mut seen[t as usize], true) {
                work.push(t as usize);
            }
        }
    }
    (0..next.len()).filter(|&s| seen[s]).map(|s| s as u32).collect()
}

/// 値の並びの、くり返しの長さ: 初めから p 個ずつ同じで、3 回以上くり返しているいちばん小さい p（見えている分だけの話）
pub fn repeats(list: &[u32]) -> Option<usize> {
    (1..=list.len() / 3).find(|&p| list[p..].iter().zip(list).all(|(a, b)| a == b))
}

/// 隣の点との間隔
const GAP: f64 = 0.9;

/// 輪と木の置き場所: 周期を輪に、流れ込む状態をその外側に、段ごとに並べる。周期ごとのまとまりは、大きい順に左上から並べ、
/// いちばん大きい輪の中に残りの全部が入るなら、その中に置く。全体の真ん中を原点にする
pub fn rings(to: &[u32], flow: &Flow) -> Vec<[f64; 2]> {
    let n = to.len();
    let mut children: Vec<Vec<u32>> = vec![Vec::new(); n];
    for (s, &t) in to.iter().enumerate() {
        if flow.steps[s] > 0 {
            children[t as usize].push(s as u32);
        }
    }
    // 木の端の数（段の深いほうから足す）
    let mut order: Vec<u32> = (0..n as u32).collect();
    order.sort_by_key(|&s| std::cmp::Reverse(flow.steps[s as usize]));
    let mut width = vec![0usize; n];
    for &s in &order {
        let s = s as usize;
        width[s] = children[s].iter().map(|&c| width[c as usize]).sum::<usize>().max(1);
    }
    let mut at = vec![[0.0; 2]; n];
    let mut parts: Vec<(f64, Vec<u32>)> = Vec::new();
    for cycle in &flow.cycles {
        let total: usize = cycle.iter().map(|&s| width[s as usize]).sum();
        let need = GAP * total as f64 / std::f64::consts::TAU;
        // 段 d の半径（1 点の周期は真ん中）
        let radius = |d: u32| match (cycle.len(), d) {
            (1, 0) => 0.0,
            (1, d) => need.max(GAP) + (d - 1) as f64 * GAP,
            (_, d) => need.max(0.5 * GAP) + d as f64 * GAP,
        };
        // 上から時計回り。扇の幅は、木の端の数に比例
        let mut work = Vec::new();
        let mut angle = 0.0;
        for &s in cycle {
            let w = std::f64::consts::TAU * width[s as usize] as f64 / total as f64;
            work.push((s, angle, w));
            angle += w;
        }
        // 初めの状態が真上に来るように
        let turn = work.first().map_or(0.0, |w| w.2 / 2.0);
        let (mut members, mut deepest) = (Vec::new(), 0);
        while let Some((s, a, w)) = work.pop() {
            let depth = flow.steps[s as usize];
            deepest = deepest.max(depth);
            let (r, mid) = (radius(depth), a + w / 2.0 - turn);
            at[s as usize] = [r * mid.sin(), r * mid.cos()];
            members.push(s);
            let mut a = a;
            for &c in &children[s as usize] {
                let own = w * width[c as usize] as f64 / width[s as usize] as f64;
                work.push((c, a, own));
                a += own;
            }
        }
        parts.push((radius(deepest) + 0.75 * GAP, members));
    }
    parts.sort_by(|a, b| b.0.total_cmp(&a.0));
    if let Some((_, first)) = parts.first().filter(|_| parts.len() > 1) {
        let hole = first.iter().map(|&s| at[s as usize][0].hypot(at[s as usize][1])).fold(f64::INFINITY, f64::min) - GAP;
        let mut inside = at.clone();
        let (w, h) = shelve(&mut inside, &parts[1..]);
        if 0.5 * w.hypot(h) < hole {
            return inside;
        }
    }
    shelve(&mut at, &parts);
    at
}

/// まとまり（半径と、原点を中心に置いた点）を、左上から棚に並べて、全体の真ん中を原点にする。全体の幅と高さを返す
fn shelve(at: &mut [[f64; 2]], parts: &[(f64, Vec<u32>)]) -> (f64, f64) {
    let area: f64 = parts.iter().map(|p| 4.0 * p.0 * p.0).sum();
    let across = area.sqrt().max(parts.first().map_or(0.0, |p| 2.0 * p.0)) * 1.15;
    let (mut x, mut y, mut tall, mut right) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for (r, members) in parts {
        if x > 0.0 && x + 2.0 * r > across {
            y -= tall;
            (x, tall) = (0.0, 0.0);
        }
        tall = tall.max(2.0 * r);
        for &s in members {
            let p = &mut at[s as usize];
            *p = [p[0] + x + r, p[1] + y - r];
        }
        x += 2.0 * r;
        right = right.max(x);
    }
    let (w, h) = (right, tall - y);
    for &s in parts.iter().flat_map(|p| &p.1) {
        let p = &mut at[s as usize];
        *p = [p[0] - 0.5 * w, p[1] + 0.5 * h];
    }
    (w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// n 個の成分の式から表を作る
    fn table(n: usize, f: impl Fn(&[bool]) -> Vec<bool>) -> Vec<u32> {
        (0..1usize << n)
            .map(|s| {
                let v: Vec<bool> = (0..n).map(|k| s & bit(n, k) != 0).collect();
                f(&v).iter().enumerate().map(|(k, b)| if *b { bit(n, k) as u32 } else { 0 }).sum()
            })
            .collect()
    }

    #[test]
    fn exclusive_or_shift() {
        let f = flow(&table(2, |v| vec![v[0] ^ v[1], v[0]]));
        assert_eq!(f.cycles, [vec![0b00], vec![0b01, 0b10, 0b11]]);
        assert!(f.reversible() && f.image == 4 && f.returns() == Some(3) && f.longest() == 0);
    }

    #[test]
    fn and_or_merges() {
        let to = table(2, |v| vec![v[0] && v[1], v[0] || v[1]]);
        let f = flow(&to);
        assert_eq!(f.fixed().collect::<Vec<_>>(), [0b00, 0b01, 0b11]);
        assert_eq!((f.steps[0b10], f.basin[0b10], f.image), (1, 1, 3));
        assert_eq!((f.clash, f.returns()), (Some((0b01, 0b10)), None));
        // どれか 1 つ: 10 から 00（x を替える）か 11（y を替える）
        assert_eq!(one_at_a_time(2, &to, 0b10), [(0b00, 0), (0b11, 1)]);
        assert_eq!(one_at_a_time(2, &to, 0b01), [(0b01, 0), (0b01, 1)]);
    }

    /// (y, x): 同時なら入れ替わり、順に替えると同じ値にそろう（替えた後の値で計算する）
    #[test]
    fn order_of_updates() {
        let to = table(2, |v| vec![v[1], v[0]]);
        assert_eq!(flow(&to).cycles, [vec![0b00], vec![0b01, 0b10], vec![0b11]]);
        assert_eq!(in_order(2, &to, &[0, 1])[0b01], 0b11);
        assert_eq!(in_order(2, &to, &[1, 0])[0b01], 0b00);
        // 入ったら出られない集まり: 00 と 11 だけ（01 と 10 は抜け出す）
        let next: Vec<Vec<u32>> = (0..4).map(|s| one_at_a_time(2, &to, s).iter().map(|e| e.0).collect()).collect();
        assert_eq!(trapped(&next), [vec![0b00], vec![0b11]]);
        assert_eq!(reachable(&next, 0b01), [0b00, 0b01, 0b11]);
        assert_eq!(reachable(&next, 0b11), [0b11]);
    }

    #[test]
    fn long_tail_into_a_pair() {
        // (b∧c, a∨c, a⊕b): 固定点 000 と 2 周期 {001, 010}、像 6 個、いちばん長い流れ込みは 4 歩
        let f = flow(&table(3, |v| vec![v[1] && v[2], v[0] || v[2], v[0] ^ v[1]]));
        assert_eq!(f.cycles, [vec![0b000], vec![0b001, 0b010]]);
        assert_eq!((f.image, f.longest()), (6, 4));
        assert_eq!(f.basin.iter().filter(|b| **b == 0).count(), 1);
    }

    #[test]
    fn several_lengths() {
        // (¬c, a, b): 6 周期と 2 周期
        let f = flow(&table(3, |v| vec![!v[2], v[0], v[1]]));
        assert_eq!(f.cycles, [vec![0b000, 0b100, 0b110, 0b111, 0b011, 0b001], vec![0b010, 0b101]]);
        assert_eq!(f.returns(), Some(6));
        // 状態が 1 個（変数 0 個）
        assert_eq!(flow(&[0]).cycles, [vec![0]]);
        assert_eq!(flow(&[]), Flow::default());
    }

    /// 行き先が何個もある図: 輪になった集まり
    #[test]
    fn trapped_loops() {
        assert_eq!(trapped(&[vec![1], vec![2], vec![1], vec![0, 3]]), [vec![1, 2]]);
        assert_eq!(trapped(&[vec![], vec![0]]), [vec![0]]);
        // 長い一本道でもあふれない
        let n = 200_000u32;
        assert_eq!(trapped(&(0..n).map(|k| vec![(k + 1).min(n - 1)]).collect::<Vec<_>>()), [vec![n - 1]]);
    }

    #[test]
    fn repeating_lists() {
        assert_eq!(repeats(&[0, 1, 0, 0, 1, 0, 0, 1, 0]), Some(3));
        assert_eq!(repeats(&[0, 0, 0]), Some(1));
        // 2 回だけでは、くり返しと言わない
        assert_eq!(repeats(&[0, 1, 0, 1]), None);
        assert_eq!(repeats(&[1, 0, 0, 0, 0, 0]), None);
        assert_eq!(repeats(&[]), None);
    }

    /// 長い輪が 1 つと固定点だけなら、固定点は輪の真ん中
    #[test]
    fn short_ones_go_inside_a_long_ring() {
        let to = table(5, |v| vec![v[4] ^ v[1], v[0], v[1], v[2], v[3]]);
        let f = flow(&to);
        assert_eq!(f.cycles.iter().map(Vec::len).collect::<Vec<_>>(), [1, 31]);
        let at = rings(&to, &f);
        assert!(at[0][0].hypot(at[0][1]) < 1e-9);
        assert!(at[1..].iter().all(|p| p[0].hypot(p[1]) > 4.0));
    }

    /// 輪と木: 点が重ならない
    #[test]
    fn rings_keep_points_apart() {
        let tables = [
            table(5, |v| vec![v[1], v[2], v[3], v[4], v[0]]),
            table(5, |v| vec![v[0] && v[1], v[0] || v[2], v[3] ^ v[4], v[1], v[0] && v[4]]),
            table(4, |_| vec![false; 4]),
            table(6, |v| vec![v[5] ^ v[4], v[0], v[1], v[2], v[3], v[4]]),
        ];
        for to in tables {
            let at = rings(&to, &flow(&to));
            assert!(at.iter().flatten().all(|v| v.is_finite()));
            for i in 0..at.len() {
                for j in 0..i {
                    let d = (at[i][0] - at[j][0]).hypot(at[i][1] - at[j][1]);
                    assert!(d > 0.45, "{} 個: {i} と {j} が {d}", to.len());
                }
            }
        }
    }
}
