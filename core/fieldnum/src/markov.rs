//! 有限個の状態のマルコフ連鎖（文書 30 の DF11）: 強くつながったかたまり・周期・定常分布・吸い込まれる確率・平均の歩数・遠い先の分布。
//!
//! 行列はどこでも「行 $i$ の列 $j$ が、$i$ から $j$ へ移る確率」（行の和が 1）。数の型は [`Number`] で、浮動小数点数でも分数でも同じ計算をする
//! （分数なら答えも正確）。引き算を使わない形（消した状態を通る道の確率を足していく）で解くので、浮動小数点数でも桁が落ちない

/// 四則のできる数（浮動小数点数・分数）
pub trait Number: Clone + PartialEq {
    fn zero() -> Self;
    fn one() -> Self;
    fn add(&self, o: &Self) -> Self;
    fn mul(&self, o: &Self) -> Self;
    /// `o` は 0 でない
    fn div(&self, o: &Self) -> Self;
    fn is_zero(&self) -> bool {
        *self == Self::zero()
    }
}

impl Number for f64 {
    fn zero() -> f64 {
        0.0
    }
    fn one() -> f64 {
        1.0
    }
    fn add(&self, o: &f64) -> f64 {
        self + o
    }
    fn mul(&self, o: &f64) -> f64 {
        self * o
    }
    fn div(&self, o: &f64) -> f64 {
        self / o
    }
}

/// 強くつながったかたまり（互いに行き来できる状態の集まり）
#[derive(Debug, Clone, PartialEq)]
pub struct Class {
    /// 状態の番号（小さい順）
    pub states: Vec<usize>,
    /// 入ると出られないか
    pub closed: bool,
    /// 周期（元の状態に戻れる歩数の最大公約数。戻る道が無ければ 0）
    pub period: usize,
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// 強くつながったかたまりに分ける（いちばん小さい番号の順）。`edge(i, j)` は i から j へ移れるか
pub fn classes(n: usize, edge: &dyn Fn(usize, usize) -> bool) -> Vec<Class> {
    let next: Vec<Vec<usize>> = (0..n).map(|i| (0..n).filter(|&j| edge(i, j)).collect()).collect();
    let mut back = vec![Vec::new(); n];
    for (i, l) in next.iter().enumerate() {
        l.iter().for_each(|&j| back[j].push(i));
    }
    let reach = |from: usize, list: &[Vec<usize>]| {
        let mut depth = vec![usize::MAX; n];
        depth[from] = 0;
        let mut queue = vec![from];
        let mut k = 0;
        while k < queue.len() {
            let i = queue[k];
            k += 1;
            for &j in &list[i] {
                if depth[j] == usize::MAX {
                    depth[j] = depth[i] + 1;
                    queue.push(j);
                }
            }
        }
        depth
    };
    let mut out: Vec<Class> = Vec::new();
    let mut done = vec![false; n];
    for s in 0..n {
        if done[s] {
            continue;
        }
        let (go, come) = (reach(s, &next), reach(s, &back));
        let states: Vec<usize> = (0..n).filter(|&i| go[i] != usize::MAX && come[i] != usize::MAX).collect();
        states.iter().for_each(|&i| done[i] = true);
        let inside = |j: &usize| states.binary_search(j).is_ok();
        let closed = states.iter().all(|&i| next[i].iter().all(|j| inside(j)));
        // 周期: かたまりの中の矢印 i → j ごとの、深さの食い違いの最大公約数（かたまりの中への最短の道は、かたまりの外を通らない）
        let period = states
            .iter()
            .flat_map(|&i| next[i].iter().filter(|j| inside(j)).map(move |&j| (i, j)))
            .fold(0, |g, (i, j)| gcd(g, (go[i] + 1).abs_diff(go[j])));
        out.push(Class { states, closed, period });
    }
    out
}

/// 出られないかたまり `states` の中の定常分布（`states` の順）。かたまりは強くつながっていること
pub fn stationary<T: Number>(n: usize, p: &[T], states: &[usize]) -> Vec<T> {
    let m = states.len();
    let mut q: Vec<T> = states.iter().flat_map(|&i| states.iter().map(move |&j| p[i * n + j].clone())).collect();
    // 後ろの状態から順に消す: k を通る道の確率を、残りの状態の間の確率に足す
    for k in (1..m).rev() {
        let s = (0..k).fold(T::zero(), |s, j| s.add(&q[k * m + j]));
        for i in 0..k {
            q[i * m + k] = q[i * m + k].div(&s);
            if q[i * m + k].is_zero() {
                continue;
            }
            for j in 0..k {
                q[i * m + j] = q[i * m + j].add(&q[i * m + k].mul(&q[k * m + j]));
            }
        }
    }
    let mut v = vec![T::one()];
    for k in 1..m {
        v.push((0..k).fold(T::zero(), |s, i| s.add(&v[i].mul(&q[i * m + k]))));
    }
    let total = v.iter().fold(T::zero(), |s, x| s.add(x));
    v.iter().map(|x| x.div(&total)).collect()
}

/// 吸い込まれ方
#[derive(Debug, Clone, PartialEq)]
pub struct Absorption<T> {
    /// いつかは出ていく状態（出られないかたまりに入っていない状態）
    pub transient: Vec<usize>,
    /// 状態 × 出られないかたまり（[`classes`] の順）: そこに行き着く確率。初めから入っている状態は 1 と 0
    pub into: Vec<Vec<T>>,
    /// 状態ごとの、出られないかたまりに入るまでの平均の歩数（初めから入っていれば 0）
    pub steps: Vec<T>,
}

/// 出られないかたまりに入る確率と、入るまでの平均の歩数
pub fn absorption<T: Number>(n: usize, p: &[T], classes: &[Class]) -> Absorption<T> {
    let closed: Vec<&Class> = classes.iter().filter(|c| c.closed).collect();
    let mut transient: Vec<usize> = classes.iter().filter(|c| !c.closed).flat_map(|c| c.states.iter().copied()).collect();
    transient.sort_unstable();
    let (m, w) = (transient.len(), closed.len() + 1);
    let mut q: Vec<T> = transient.iter().flat_map(|&i| transient.iter().map(move |&j| p[i * n + j].clone())).collect();
    // 右辺: かたまりごとの 1 歩で入る確率と、1 歩
    let mut r: Vec<T> = Vec::with_capacity(m * w);
    for &i in &transient {
        r.extend(closed.iter().map(|c| c.states.iter().fold(T::zero(), |s, &j| s.add(&p[i * n + j]))));
        r.push(T::one());
    }
    // 消す: x_k = (Σ_{j<k} q_kj x_j + r_k) / (k から出る確率)。出る確率は 1 − q_kk でなく、残りの和で作る
    for k in (0..m).rev() {
        let leave = (0..k).fold((0..w - 1).fold(T::zero(), |s, c| s.add(&r[k * w + c])), |s, j| s.add(&q[k * m + j]));
        (0..k).for_each(|j| q[k * m + j] = q[k * m + j].div(&leave));
        (0..w).for_each(|c| r[k * w + c] = r[k * w + c].div(&leave));
        for i in 0..k {
            let f = q[i * m + k].clone();
            if f.is_zero() {
                continue;
            }
            for j in 0..k {
                q[i * m + j] = q[i * m + j].add(&f.mul(&q[k * m + j]));
            }
            for c in 0..w {
                r[i * w + c] = r[i * w + c].add(&f.mul(&r[k * w + c]));
            }
        }
    }
    for k in 1..m {
        for c in 0..w {
            r[k * w + c] = (0..k).fold(r[k * w + c].clone(), |s, j| s.add(&q[k * m + j].mul(&r[j * w + c])));
        }
    }
    let mut into = vec![vec![T::zero(); w - 1]; n];
    let mut steps = vec![T::zero(); n];
    for (k, c) in closed.iter().enumerate() {
        c.states.iter().for_each(|&i| into[i][k] = T::one());
    }
    for (k, &i) in transient.iter().enumerate() {
        into[i] = r[k * w..(k + 1) * w - 1].to_vec();
        steps[i] = r[(k + 1) * w - 1].clone();
    }
    Absorption { transient, into, steps }
}

/// 1 歩後の分布
pub fn step<T: Number>(n: usize, p: &[T], v: &[T]) -> Vec<T> {
    let mut out = vec![T::zero(); n];
    for i in (0..n).filter(|&i| !v[i].is_zero()) {
        for (j, o) in out.iter_mut().enumerate() {
            if !p[i * n + j].is_zero() {
                *o = o.add(&v[i].mul(&p[i * n + j]));
            }
        }
    }
    out
}

fn product<T: Number>(n: usize, a: &[T], b: &[T]) -> Vec<T> {
    (0..n).flat_map(|i| step(n, b, &a[i * n..(i + 1) * n])).collect()
}

/// 遠い先の分布: `L` 歩ごとに見たときに近づく先（`L` は出られないかたまりの周期の最小公倍数）。1 周期分の `L` 個を順に並べる。
/// 1 個だけなら（または全部同じなら）1 つの分布に落ち着く
pub fn long_run<T: Number>(n: usize, p: &[T], classes: &[Class], start: &[T]) -> Vec<Vec<T>> {
    let cycle = classes.iter().filter(|c| c.closed).fold(1, |l, c| l / gcd(l, c.period) * c.period);
    // L 歩を 1 歩と見れば、どのかたまりも周期 1 で、行き着く確率 × 定常分布に近づく
    let mut power = p.to_vec();
    if cycle > 1 {
        let mut out: Option<Vec<T>> = None;
        let mut k = cycle;
        loop {
            if k & 1 == 1 {
                out = Some(out.map_or_else(|| power.clone(), |o| product(n, &o, &power)));
            }
            k >>= 1;
            if k == 0 {
                break;
            }
            power = product(n, &power, &power);
        }
        power = out.unwrap_or(power);
    }
    let parts = self::classes(n, &|i, j| !power[i * n + j].is_zero());
    let sink = absorption(n, &power, &parts);
    let mut first = vec![T::zero(); n];
    for (k, c) in parts.iter().filter(|c| c.closed).enumerate() {
        let mass = (0..n).fold(T::zero(), |s, i| s.add(&start[i].mul(&sink.into[i][k])));
        if mass.is_zero() {
            continue;
        }
        for (&i, v) in c.states.iter().zip(stationary(n, &power, &c.states)) {
            first[i] = mass.mul(&v);
        }
    }
    let mut out = vec![first];
    for k in 1..cycle {
        out.push(step(n, p, &out[k - 1]));
    }
    out
}

/// 分布 `v` から、一様な数 $u\in(0,1)$ で選んだ状態（足りない分は、確率のある最後の状態）
pub fn draw(v: &[f64], u: f64) -> usize {
    let mut sum = 0.0;
    let mut last = 0;
    for (k, p) in v.iter().enumerate().filter(|(_, p)| **p > 0.0) {
        sum += p;
        last = k;
        if u < sum {
            break;
        }
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(n: usize, p: &[f64]) -> Vec<Class> {
        classes(n, &|i, j| p[i * n + j] > 0.0)
    }

    fn near(a: &[f64], b: &[f64]) {
        assert!(a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-12), "{a:?} と {b:?}");
    }

    #[test]
    fn components_and_periods() {
        // 0 → 1 → 2 → 1、3 は自分だけ。0 は戻れない
        let p = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        let c = parts(4, &p);
        assert_eq!(c.iter().map(|c| (c.states.clone(), c.closed, c.period)).collect::<Vec<_>>(), [(vec![0], false, 0), (vec![1, 2], true, 2), (vec![3], true, 1)]);
        // 3 歩の輪に 2 歩の近道を足すと、周期 1
        assert_eq!(parts(3, &[0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0])[0].period, 3);
        assert_eq!(parts(3, &[0.0, 1.0, 0.0, 0.5, 0.0, 0.5, 1.0, 0.0, 0.0])[0].period, 1);
    }

    #[test]
    fn small_chains_by_hand() {
        near(&stationary(2, &[0.9, 0.1, 0.5, 0.5], &[0, 1]), &[5.0 / 6.0, 1.0 / 6.0]);
        // 出る確率がとても小さくても、比が正確に出る
        near(&stationary(2, &[1.0, 1e-20, 2e-20, 1.0], &[0, 1]), &[2.0 / 3.0, 1.0 / 3.0]);
        // 酔歩 0..3（両端で止まる）: 1 からは 2/3 で 0 へ、平均 1·2 歩
        let p = [1.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.5, 0.0, 0.0, 0.5, 0.0, 0.5, 0.0, 0.0, 0.0, 1.0];
        let a = absorption(4, &p, &parts(4, &p));
        assert_eq!(a.transient, [1, 2]);
        near(&a.into[1], &[2.0 / 3.0, 1.0 / 3.0]);
        near(&a.steps, &[0.0, 2.0, 2.0, 0.0]);
        near(&long_run(4, &p, &parts(4, &p), &[0.0, 1.0, 0.0, 0.0])[0], &[2.0 / 3.0, 0.0, 0.0, 1.0 / 3.0]);
    }

    #[test]
    fn periodic_chains_go_around() {
        let p = [0.0, 1.0, 1.0, 0.0];
        let r = long_run(2, &p, &parts(2, &p), &[0.75, 0.25]);
        near(&r[0], &[0.75, 0.25]);
        near(&r[1], &[0.25, 0.75]);
        assert_eq!(draw(&[0.0, 0.5, 0.5, 0.0], 0.999), 2);
        assert_eq!(draw(&[0.0, 0.5, 0.5, 0.0], 0.2), 1);
    }
}
