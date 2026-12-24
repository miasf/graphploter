//! t ノルムと、その含意・双対・関係の合成（文書 32 の BA7）。式を知らない純粋な関数だけを置く。
//!
//! 値の型は `V`（分数でも `f64` でも）。演算は `op(a, b)` で受け、値が無い所は `None` にする（その組は数えない）。
//! ここで調べるのは**渡した点の組だけ**なので、反例が無くても「成り立つ」とは言えない（言い方は呼ぶ側が決める）

/// t ノルムの条件
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    /// $T(a, b) = T(b, a)$
    Commutes,
    /// $T(T(a, b), c) = T(a, T(b, c))$
    Associates,
    /// $a \le b$ なら $T(a, c) \le T(b, c)$ と $T(c, a) \le T(c, b)$
    Monotone,
    /// $T(a, 1) = a$ と $T(1, a) = a$
    Unit,
}

pub const CONDITIONS: [Condition; 4] = [Condition::Commutes, Condition::Associates, Condition::Monotone, Condition::Unit];

/// 点の組を調べた答え
#[derive(Debug, Clone, PartialEq)]
pub struct Tried<V> {
    /// 値のあった組の数（反例があれば、そこまで）
    pub count: u64,
    /// 反例: 組と、比べた 2 つの値
    pub counter: Option<(Vec<V>, V, V)>,
}

/// `points`（小さい順。1 を含めなくてよい）の組の全部で、条件を調べる。`differs(p, q)` は「p = q でない」、`above(p, q)` は「p > q」
/// （丸めのある数では、呼ぶ側が余裕を入れる）
pub fn check<V: Clone + PartialOrd>(what: Condition, points: &[V], one: &V, op: &mut dyn FnMut(&V, &V) -> Option<V>, differs: &dyn Fn(&V, &V) -> bool, above: &dyn Fn(&V, &V) -> bool) -> Tried<V> {
    let mut out = Tried { count: 0, counter: None };
    // 1 組を数えて、違えば反例にする
    let mut see = |at: &[&V], pair: Option<(V, V)>, bad: &dyn Fn(&V, &V) -> bool| -> bool {
        let Some((p, q)) = pair else { return false };
        out.count += 1;
        if bad(&p, &q) {
            out.counter = Some((at.iter().map(|v| (*v).clone()).collect(), p, q));
        }
        out.counter.is_some()
    };
    match what {
        Condition::Commutes => {
            for (i, a) in points.iter().enumerate() {
                for b in &points[i + 1..] {
                    let pair = op(a, b).zip(op(b, a));
                    if see(&[a, b], pair, differs) {
                        return out;
                    }
                }
            }
        }
        Condition::Associates => {
            for a in points {
                for b in points {
                    let Some(ab) = op(a, b) else { continue };
                    for c in points {
                        let left = op(&ab, c);
                        let right = op(b, c).and_then(|bc| op(a, &bc));
                        if see(&[a, b, c], left.zip(right), differs) {
                            return out;
                        }
                    }
                }
            }
        }
        Condition::Monotone => {
            // 隣どうしで増えていれば、離れた組でも増えている
            for w in points.windows(2) {
                for c in points {
                    for flip in [false, true] {
                        let pair = if flip { op(c, &w[0]).zip(op(c, &w[1])) } else { op(&w[0], c).zip(op(&w[1], c)) };
                        if see(&[&w[0], &w[1], c], pair, above) {
                            return out;
                        }
                    }
                }
            }
        }
        Condition::Unit => {
            for a in points {
                for flip in [false, true] {
                    let v = if flip { op(one, a) } else { op(a, one) };
                    if see(&[a], v.map(|v| (v, a.clone())), differs) {
                        return out;
                    }
                }
            }
        }
    }
    out
}

/// 随伴 $T(a, b) \le c \iff b \le (a \Rightarrow c)$ を、`points` の 3 つ組の全部で調べる。返すのは、組の数と、食い違う組の全部
pub fn adjoint<V: Clone + PartialOrd>(points: &[V], t: &dyn Fn(&V, &V) -> V, imp: &dyn Fn(&V, &V) -> V) -> (u64, Vec<[V; 3]>) {
    let mut count = 0;
    let mut bad = Vec::new();
    for a in points {
        for b in points {
            let ab = t(a, b);
            for c in points {
                count += 1;
                if (ab <= *c) != (*b <= imp(a, c)) {
                    bad.push([a.clone(), b.clone(), c.clone()]);
                }
            }
        }
    }
    (count, bad)
}

/// 関係の合成の 1 マス: 値と、その値になる真ん中の番号の全部
#[derive(Debug, Clone, PartialEq)]
pub struct Joined {
    pub value: f64,
    pub through: Vec<usize>,
}

/// $\max_k T(R_{ik}, S_{kj})$（`least` なら $\min_k$）。`cells` は `m × k × n` 個の $T(R_{ik}, S_{kj})$（i, j, k の順）。
/// 値の無いものがあるマスは、値なし（道も無し）
pub fn joined(cells: &[f64], middle: usize, least: bool) -> Vec<Joined> {
    if middle == 0 {
        return Vec::new();
    }
    cells
        .chunks_exact(middle)
        .map(|c| {
            if c.iter().any(|v| v.is_nan()) {
                return Joined { value: f64::NAN, through: Vec::new() };
            }
            let value = c.iter().copied().reduce(|a, b| if least { a.min(b) } else { a.max(b) }).unwrap_or(f64::NAN);
            Joined { value, through: (0..middle).filter(|k| (c[*k] - value).abs() <= 1e-12 * value.abs().max(1.0)).collect() }
        })
        .collect()
}

/// 分母が `n` 以下の、0 から 1 までの分数の全部（小さい順。(分子, 分母)）
pub fn fractions(n: u32) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = (1..=n).flat_map(|q| (0..=q).filter(move |p| gcd(*p, q) == 1).map(move |p| (p, q))).collect();
    out.sort_by_key(|(p, q)| (u64::from(*p) << 32) / u64::from(*q));
    out
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4 倍した整数 0..4 で、5 個の数 {0, 1/4, 1/2, 3/4, 1} を表す
    const FIVE: [i32; 5] = [0, 1, 2, 3, 4];

    fn luk(a: &i32, b: &i32) -> i32 {
        (a + b - 4).max(0)
    }

    #[test]
    fn residua_on_five_values() {
        let own = |a: &i32, c: &i32| (4 - a + c).min(4);
        let godel = |a: &i32, c: &i32| if a <= c { 4 } else { *c };
        let min = |a: &i32, b: &i32| *a.min(b);
        assert_eq!(adjoint(&FIVE, &luk, &own), (125, vec![]));
        assert_eq!(adjoint(&FIVE, &min, &godel), (125, vec![]));
        // max(0, a+b−1) に min の含意を混ぜると、10 組で食い違う。初めは a = b = 1/4, c = 0
        let (n, bad) = adjoint(&FIVE, &luk, &godel);
        assert_eq!((n, bad.len(), bad[0]), (125, 10, [1, 1, 0]));
        // 逆に混ぜても食い違う
        assert!(!adjoint(&FIVE, &min, &own).1.is_empty());
    }

    fn all(op: impl Fn(f64, f64) -> f64) -> Vec<bool> {
        let points: Vec<f64> = fractions(6).iter().map(|(p, q)| f64::from(*p) / f64::from(*q)).collect();
        CONDITIONS.iter().map(|c| check(*c, &points, &1.0, &mut |a, b| Some(op(*a, *b)), &|p, q| (p - q).abs() > 1e-9, &|p, q| *p > q + 1e-9).counter.is_none()).collect()
    }

    /// 交換・結合・単調・単位元の順
    #[test]
    fn conditions() {
        assert_eq!(all(|a, b| a.min(b)), [true; 4]);
        assert_eq!(all(|a, b| a * b), [true; 4]);
        assert_eq!(all(|a, b| (a + b - 1.0).max(0.0)), [true; 4]);
        assert_eq!(all(|a, b| if a + b > 1.0 { a.min(b) } else { 0.0 }), [true; 4]);
        // 平均: 結合しない・1 が単位元でない
        assert_eq!(all(|a, b| (a + b) / 2.0), [true, false, true, false]);
        // a b²: 交換しない・結合しない・T(1, b) = b² ≠ b
        assert_eq!(all(|a, b| a * b * b), [false, false, true, false]);
        // 左だけ: 交換しない・T(1, b) = 1 ≠ b
        assert_eq!(all(|a, _| a), [false, true, true, false]);
        // |a − b| は単調でない
        assert_eq!(all(|a, b| (a - b).abs()), [true, false, false, false]);
    }

    #[test]
    fn counterexamples_are_the_first_ones() {
        let r = check(Condition::Unit, &[0.0, 0.5, 1.0], &1.0, &mut |a: &f64, b| Some((a + b) / 2.0), &|p, q| p != q, &|p, q| p > q);
        assert_eq!((r.count, r.counter), (1, Some((vec![0.0], 0.5, 0.0))));
        // 値の無い組は数えない
        let r = check(Condition::Commutes, &[0.0, 0.5, 1.0], &1.0, &mut |a: &f64, b| (a * b != 0.0).then(|| a * b), &|p, q| p != q, &|p, q| p > q);
        assert_eq!((r.count, r.counter), (1, None));
    }

    #[test]
    fn compositions() {
        // R = (0.4 0.9; 0.7 0.2), S = (0.6 0.3; 0.5 0.8)
        let (r, s) = ([[0.4f64, 0.9], [0.7, 0.2]], [[0.6f64, 0.3], [0.5, 0.8]]);
        let cells: Vec<f64> = (0..2).flat_map(|i| (0..2).flat_map(move |j| (0..2).map(move |k| r[i][k].min(s[k][j])))).collect();
        let q = joined(&cells, 2, false);
        assert_eq!(q.iter().map(|c| c.value).collect::<Vec<_>>(), [0.5, 0.8, 0.6, 0.3]);
        assert_eq!(q.iter().map(|c| c.through.clone()).collect::<Vec<_>>(), [vec![1], vec![1], vec![0], vec![0]]);
        // 同じ値の道は全部
        assert_eq!(joined(&[0.5, 0.5, 0.1], 3, false)[0].through, [0, 1]);
        assert_eq!(joined(&[0.5, 0.5, 0.1], 3, true), [Joined { value: 0.1, through: vec![2] }]);
        assert!(joined(&[0.5, f64::NAN], 2, false)[0].value.is_nan());
        assert!(joined(&[], 0, false).is_empty());
    }

    #[test]
    fn fraction_lists() {
        assert_eq!(fractions(3), [(0, 1), (1, 3), (1, 2), (2, 3), (1, 1)]);
        assert_eq!(fractions(1), [(0, 1), (1, 1)]);
        assert_eq!(fractions(5).len(), 11);
    }
}
