//! 答えの照らし合わせは、別の道（置換の和・定義の式）で。乱数は固定の種

use super::*;
use crate::canonical::Fp;

struct Z;
impl Ring for Z {
    type E = i64;
    fn zero(&self) -> i64 {
        0
    }
    fn one(&self) -> i64 {
        1
    }
    fn add(&self, a: &i64, b: &i64) -> i64 {
        a + b
    }
    fn neg(&self, a: &i64) -> i64 {
        -a
    }
    fn mul(&self, a: &i64, b: &i64) -> i64 {
        a * b
    }
}

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn small(&mut self) -> i64 {
        (self.next() % 7) as i64 - 3
    }
    fn matrix(&mut self, m: usize, n: usize) -> Matrix<i64> {
        Matrix::new((0..m).map(|_| (0..n).map(|_| self.small()).collect()).collect(), n)
    }
    fn element(&mut self, n: usize, k: usize) -> Ext<i64> {
        let mut out = Ext::zero();
        keys(n, k, 1000).unwrap().into_iter().for_each(|i| out.put(&Z, i, self.small()));
        out
    }
}

/// 番号は 1 から、項は書いた順の組で
fn e(terms: &[(&[usize], i64)]) -> Ext<i64> {
    let mut out = Ext::zero();
    for (i, c) in terms {
        let (key, odd) = sorted(&i.iter().map(|k| k - 1).collect::<Vec<_>>()).unwrap();
        out.put(&Z, key, if odd { -c } else { *c });
    }
    out
}

/// 置換の和で書いた行列式（外積を使わない道）
fn by_permutations(a: &[Vec<i64>]) -> i64 {
    fn go(a: &[Vec<i64>], row: usize, used: &mut Vec<usize>) -> i64 {
        if row == a.len() {
            let odd = (0..used.len()).flat_map(|i| (0..i).map(move |j| (j, i))).filter(|(j, i)| used[*j] > used[*i]).count() % 2 == 1;
            return if odd { -1 } else { 1 };
        }
        let mut sum = 0;
        for j in 0..a.len() {
            if !used.contains(&j) {
                used.push(j);
                sum += a[row][j] * go(a, row + 1, used);
                used.pop();
            }
        }
        sum
    }
    go(a, 0, &mut Vec::new())
}

fn times(a: &Matrix<i64>, b: &Matrix<i64>) -> Matrix<i64> {
    Matrix::new(a.rows.iter().map(|r| (0..b.cols).map(|j| r.iter().zip(&b.rows).map(|(x, y)| x * y[j]).sum()).collect()).collect(), b.cols)
}

#[test]
fn signs_and_dimensions() {
    assert_eq!(merge(&[1, 4], &[0, 2]), Some((vec![0, 1, 2, 4], true)));
    assert_eq!(merge(&[1, 4], &[4]), None);
    assert_eq!(sorted(&[2, 0, 1]), Some((vec![0, 1, 2], false)));
    assert_eq!(sorted(&[2, 1, 0]), Some((vec![0, 1, 2], true)));
    assert_eq!(sorted(&[]), Some((vec![], false)));
    // 番号が機械の語の幅を超えても、折り返さない
    assert_eq!(e(&[(&[90, 2], 1)]), e(&[(&[2, 90], -1)]));
    for n in 0..8 {
        let sizes: Vec<usize> = (0..=n + 1).map(|k| keys(n, k, 1000).unwrap().len()).collect();
        assert_eq!(sizes.iter().sum::<usize>(), 1 << n);
        assert!(sizes.iter().enumerate().all(|(k, s)| binomial(n, k) == Some(*s as u128)), "{n}: {sizes:?}");
    }
    assert_eq!(keys(40, 20, 1000), None);
}

#[test]
fn the_laws_hold_for_random_elements() {
    let mut dice = Dice(20261224);
    for round in 0..60 {
        let n = 3 + round % 4;
        let (p, q, s) = (round % 3, 1 + round % 2, 1 + (round / 3) % 2);
        let (a, b, c) = (dice.element(n, p), dice.element(n, q), dice.element(n, s));
        let w = |x: &Ext<i64>, y: &Ext<i64>| x.wedge(&Z, y).unwrap();
        assert_eq!(w(&w(&a, &b), &c), w(&a, &w(&b, &c)));
        let swapped = w(&b, &a);
        assert_eq!(w(&a, &b), if p * q % 2 == 1 { swapped.neg(&Z) } else { swapped });
        // 縮約は、符号つきの積の規則にしたがい、2 回同じものを入れると 0
        let v: Vec<i64> = (0..n).map(|_| dice.small()).collect();
        let i = |x: &Ext<i64>| x.contract(&Z, &v).unwrap();
        let right = w(&a, &i(&b));
        assert_eq!(i(&w(&a, &b)), w(&i(&a), &b).add(&Z, &if p % 2 == 1 { right.neg(&Z) } else { right }));
        assert!(i(&i(&w(&w(&a, &b), &c))).is_zero());
        // 掛けてから縮約 ＋ 縮約してから掛ける = 値の倍
        let u: Vec<i64> = (0..n).map(|_| dice.small()).collect();
        let by = |x: &Ext<i64>| w(&Ext::vector(&Z, &u), x);
        let value: i64 = u.iter().zip(&v).map(|(x, y)| x * y).sum();
        assert_eq!(i(&by(&b)).add(&Z, &by(&i(&b))), b.scale(&Z, &value));
    }
}

#[test]
fn a_square_is_zero_only_for_some_elements() {
    // 偶数次どうしは交換するので、2 つの面の和の自乗は 0 でない
    let two = e(&[(&[1, 3], 1), (&[2, 5], 4)]);
    assert_eq!(two.power(&Z, 2).unwrap(), e(&[(&[1, 3, 2, 5], 8)]));
    let mixed = e(&[(&[], 2), (&[1], 1)]);
    assert_eq!(mixed.power(&Z, 2).unwrap(), e(&[(&[], 4), (&[1], 4)]));
    assert_eq!(mixed.power(&Z, 0).unwrap(), e(&[(&[], 1)]));
    assert_eq!((mixed.degree(), two.degree(), Ext::<i64>::zero().degree()), (None, Some(Some(2)), Some(None)));
    // 標数 2: 入れ替えても同じだが、同じものの積は 0 のまま
    let f = Fp(2);
    let (a, b) = (Ext::vector(&f, &[1, 0]), Ext::vector(&f, &[0, 1]));
    assert_eq!(a.wedge(&f, &b), b.wedge(&f, &a));
    assert!(a.wedge(&f, &a).unwrap().is_zero() && !a.wedge(&f, &b).unwrap().is_zero());
}

#[test]
fn minors_and_determinants_match_permutations() {
    let mut dice = Dice(7);
    for m in 0..6 {
        for n in 0..6 {
            let (a, b) = (dice.matrix(m, n), dice.matrix(4, m));
            for k in 0..=m.min(n) + 1 {
                let c = compound(&Z, &a, k, 10_000).unwrap();
                for (i, rows) in keys(m, k, 1000).unwrap().iter().enumerate() {
                    for (j, cols) in keys(n, k, 1000).unwrap().iter().enumerate() {
                        let part: Vec<Vec<i64>> = rows.iter().map(|r| cols.iter().map(|c| a.rows[*r][*c]).collect()).collect();
                        assert_eq!(c.rows[i][j], by_permutations(&part));
                    }
                }
                // 合成してから小行列式を取っても、取ってから掛けても同じ（コーシー・ビネ）
                assert_eq!(compound(&Z, &times(&b, &a), k, 10_000).unwrap(), times(&compound(&Z, &b, k, 10_000).unwrap(), &c));
            }
            match determinant(&Z, &a) {
                Ok(d) => assert_eq!((m, d), (n, Some(by_permutations(&a.rows)))),
                Err(why) => assert!(m != n && why.contains("正方行列"), "{why}"),
            }
        }
    }
    assert_eq!(determinant(&Z, &Matrix::new(vec![], 0)), Ok(Some(1)));
    assert_eq!(compound(&Z, &dice.matrix(5, 5), 2, 99), None);
}

#[test]
fn measuring_after_moving_is_measuring_the_pullback() {
    let mut dice = Dice(99);
    for round in 0..40 {
        let (m, n, k) = (2 + round % 3, 2 + round % 4, round % 3);
        let t = dice.matrix(m, n);
        let (form, x) = (dice.element(m, k), dice.element(n, k));
        assert_eq!(pair(&Z, &pullback(&Z, &t, &form).unwrap(), &x), pair(&Z, &form, &induced(&Z, &t, &x).unwrap()));
        // 積の引き戻しは、引き戻しの積
        let other = dice.element(m, 1);
        let back = |w: &Ext<i64>| pullback(&Z, &t, w).unwrap();
        assert_eq!(back(&form.wedge(&Z, &other).unwrap()), back(&form).wedge(&Z, &back(&other)).unwrap());
    }
    // (3e¹ − e²) ∧ (e¹ + 2e²) = 7 e¹²。(1,4) と (2,5) の作る面は −3
    let form = product(&Z, &[vec![3, -1], vec![1, 2]]).unwrap();
    let (u, v) = (vec![1, 4], vec![2, 5]);
    assert_eq!(evaluate(&Z, &form, &[u.clone(), v.clone()]), Ok(Some(-21)));
    assert_eq!(evaluate(&Z, &form, &[v, u.clone()]), Ok(Some(21)));
    assert!(evaluate(&Z, &form, &[u]).unwrap_err().contains("2 本"));
}

#[test]
fn acting_on_one_factor_at_a_time() {
    let mut dice = Dice(5);
    for n in 1..5 {
        let a = dice.matrix(n, n);
        let top = Ext::term(&Z, (0..n).collect(), 1);
        let trace: i64 = (0..n).map(|i| a.rows[i][i]).sum();
        assert_eq!(derivation(&Z, &a, &top).unwrap(), top.scale(&Z, &trace));
        // 1 次では、ただの A
        let v = dice.element(n, 1);
        assert_eq!(derivation(&Z, &a, &v), induced(&Z, &a, &v));
    }
}

#[test]
fn star_follows_its_definition() {
    let mut dice = Dice(31);
    for n in 1..6 {
        // 内積の表は対称なら何でもよい（負の向き・斜めも）
        let half = dice.matrix(n, n);
        let g = Matrix::new((0..n).map(|i| (0..n).map(|j| half.rows[i][j] + half.rows[j][i]).collect()).collect(), n);
        for k in 0..=n {
            let (a, b) = (dice.element(n, k), dice.element(n, k));
            let inner = pair(&Z, &a, &induced(&Z, &g, &b).unwrap());
            let left = a.wedge(&Z, &star(&Z, &g, &3, &b).unwrap()).unwrap();
            assert_eq!(left, Ext::term(&Z, (0..n).collect(), 1).scale(&Z, &(3 * inner)));
        }
    }
    // 標準の内積なら ⋆⋆ = (−1)^{k(n−k)}
    for n in 1..6 {
        let one = Matrix::new((0..n).map(|i| (0..n).map(|j| i64::from(i == j)).collect()).collect(), n);
        for k in 0..=n {
            let a = dice.element(n, k);
            let twice = star(&Z, &one, &1, &star(&Z, &one, &1, &a).unwrap()).unwrap();
            assert_eq!(twice, if k * (n - k) % 2 == 1 { a.neg(&Z) } else { a });
        }
    }
}

#[test]
fn pfaffians_square_to_determinants() {
    let mut dice = Dice(77);
    for n in 0..7 {
        let a = dice.matrix(n, n);
        let b = Matrix::new((0..n).map(|i| (0..n).map(|j| a.rows[i][j] - a.rows[j][i]).collect()).collect(), n);
        let p = pfaffian(&Z, &b).unwrap().unwrap();
        assert_eq!(p * p, by_permutations(&b.rows), "{n}");
        // ω = Σ b_ij e_i∧e_j の m 乗 = m! Pf（偶数次）
        if n % 2 == 0 {
            let mut w = Ext::zero();
            (0..n).for_each(|i| (i + 1..n).for_each(|j| w.put(&Z, vec![i, j], b.rows[i][j])));
            let times: i64 = (1..=n as i64 / 2).product();
            assert_eq!(w.power(&Z, n / 2).unwrap().at(&Z, &(0..n).collect::<Vec<_>>()), times * p);
        }
    }
    assert!(pfaffian(&Z, &Matrix::new(vec![vec![0, 1], vec![1, 0]], 2)).is_err());
    // 標数 2 では 1 = −1 だが、対角が 0 でなければ交代でない
    assert!(pfaffian(&Fp(2), &Matrix::new(vec![vec![1, 1], vec![1, 0]], 2)).is_err());
    assert_eq!(pfaffian(&Fp(2), &Matrix::new(vec![vec![0, 1], vec![1, 0]], 2)), Ok(Some(1)));
}

#[test]
fn one_plane_or_not() {
    let f = Fp(10_007);
    let lift = |x: &Ext<i64>| {
        let mut out = Ext::zero();
        x.terms.iter().for_each(|(k, c)| out.put(&f, k.clone(), c.rem_euclid(10_007) as u64));
        out
    };
    let mut dice = Dice(1234);
    for round in 0..40 {
        let (n, k) = (3 + round % 4, 1 + round % 3);
        let vectors: Vec<Vec<i64>> = (0..k).map(|_| (0..n).map(|_| dice.small()).collect()).collect();
        let x = lift(&product(&Z, &vectors).unwrap());
        match factors(&f, &x, n) {
            Err(why) => assert!(x.is_zero(), "{why}"),
            Ok(Some(Plane::Simple { by, along })) => {
                assert_eq!(product(&f, &along).unwrap().scale(&f, &by), x);
                // もとのベクトルは、全部その平面の中（掛けると 0）
                for v in &vectors {
                    assert!(lift(&Ext::vector(&Z, v)).wedge(&f, &x).unwrap().is_zero());
                }
            }
            other => panic!("{other:?}"),
        }
    }
    // 自乗が 0 でも、1 枚の面に戻せない 3 次の元
    let two = e(&[(&[1, 3, 5], 1), (&[2, 4, 6], 2)]);
    assert!(two.power(&Z, 2).unwrap().is_zero());
    assert!(matches!(factors(&f, &lift(&two), 6), Ok(Some(Plane::Mixed { .. }))));
    assert!(matches!(factors(&f, &lift(&e(&[(&[1, 4], 1), (&[2, 3], 1)])), 4), Ok(Some(Plane::Mixed { .. }))));
    assert!(factors(&f, &Ext::zero(), 3).is_err() && factors(&f, &lift(&e(&[(&[], 1), (&[1], 1)])), 3).is_err());
}

/// 2 乗が 0 の数 a + bε（微分を、割り算も極限も使わずに）
struct Dual;
impl Ring for Dual {
    type E = (i64, i64);
    fn zero(&self) -> (i64, i64) {
        (0, 0)
    }
    fn one(&self) -> (i64, i64) {
        (1, 0)
    }
    fn add(&self, a: &(i64, i64), b: &(i64, i64)) -> (i64, i64) {
        (a.0 + b.0, a.1 + b.1)
    }
    fn neg(&self, a: &(i64, i64)) -> (i64, i64) {
        (-a.0, -a.1)
    }
    fn mul(&self, a: &(i64, i64), b: &(i64, i64)) -> (i64, i64) {
        (a.0 * b.0, a.0 * b.1 + a.1 * b.0)
    }
}

#[test]
fn the_additive_compound_is_a_derivative() {
    let mut dice = Dice(0x51ce);
    for (n, k) in [(2, 1), (3, 2), (4, 2), (4, 3), (4, 4), (5, 3), (3, 0), (2, 3)] {
        let a = dice.matrix(n, n);
        // Λ^k(I+εA) = I + ε A^{[k]}
        let near = Matrix::new((0..n).map(|i| (0..n).map(|j| (i64::from(i == j), a.rows[i][j])).collect()).collect(), n);
        let (big, d) = (compound(&Dual, &near, k, 1000).unwrap(), additive_compound(&Z, &a, k, 1000).unwrap());
        for i in 0..d.cols {
            for j in 0..d.cols {
                assert_eq!(big.rows[i][j], (i64::from(i == j), d.rows[i][j]), "{n} {k}");
            }
        }
        assert_eq!((d.rows.len(), d.cols), (big.rows.len(), big.cols));
    }
}

/// 𝔽_2 の上で、分けられる元を全部作って並べたものと、関係式がすべて 0 の元が一致する
#[test]
fn relations_pick_out_the_products() {
    let f = Fp(2);
    for (n, k) in [(4usize, 2usize), (5, 2), (5, 3), (3, 2), (4, 3)] {
        let all = keys(n, k, 100).unwrap();
        let vector = |bits: usize| (0..n).map(|i| (bits >> i & 1) as u64).collect::<Vec<_>>();
        let mut made = std::collections::BTreeSet::new();
        for code in 0..1usize << (n * k) {
            let v: Vec<_> = (0..k).map(|s| vector(code >> (s * n) & ((1 << n) - 1))).collect();
            made.insert(product(&f, &v).unwrap().terms.into_keys().collect::<Vec<_>>());
        }
        for code in 0..1usize << all.len() {
            let mut x = Ext::zero();
            all.iter().enumerate().filter(|(i, _)| code >> i & 1 == 1).for_each(|(_, key)| x.put(&f, key.clone(), 1));
            let simple = made.contains(&x.terms.keys().cloned().collect::<Vec<_>>());
            // 係数が 0 の番号のまわりの関係式も、分けられる元では 0
            let every = all.iter().all(|i| relations(&f, &x, i, n).unwrap().is_zero());
            assert_eq!(every, simple, "{n} {k} {x:?}");
            if let Some(i) = x.terms.keys().next() {
                assert_eq!(relations(&f, &x, i, n).unwrap().is_zero(), simple, "{x:?}");
                assert_eq!(matches!(factors(&f, &x, n), Ok(Some(Plane::Simple { .. }))), simple, "{x:?}");
            }
        }
    }
}

// ---- クリフォード代数の積 ----

use super::clifford::{conjugate, reversed, Form};

fn mixed(d: &mut Dice, n: usize) -> Ext<i64> {
    (0..=n).fold(Ext::zero(), |x, k| x.add(&Z, &d.element(n, k)))
}

fn metric(d: &mut Dice, n: usize) -> Form<i64> {
    let m = d.matrix(n, n);
    Form { rows: (0..n).map(|i| (0..n).map(|j| m.rows[i.min(j)][i.max(j)]).collect()).collect() }
}

fn diagonal(q: &[i64]) -> Form<i64> {
    Form { rows: (0..q.len()).map(|i| (0..q.len()).map(|j| if i == j { q[i] } else { 0 }).collect()).collect() }
}

/// 直交した基底の積を、決まり e_i²=q_i・e_je_i=−e_ie_j だけで、隣どうしの入れ替えで並べ直す（∧ も縮約も使わない道）
fn by_swaps(q: &[i64], word: &[usize]) -> (Vec<usize>, i64) {
    let (mut w, mut c) = (word.to_vec(), 1);
    while let Some(k) = (1..w.len()).find(|k| w[k - 1] >= w[*k]) {
        if w[k - 1] == w[k] {
            c *= q[w[k]];
            w.drain(k - 1..=k);
        } else {
            w.swap(k - 1, k);
            c = -c;
        }
    }
    (w, c)
}

#[test]
fn clifford_products_of_the_basis_follow_the_rules() {
    for q in [[1, 1, 1, 1], [-1, -1, -1, -1], [1, -1, -1, -1], [2, 0, -3, 1], [0, 0, 0, 0]] {
        let g = diagonal(&q);
        for a in 0..16usize {
            for b in 0..16usize {
                let key = |m: usize| (0..4).filter(|i| m >> i & 1 == 1).collect::<Vec<_>>();
                let (w, c) = by_swaps(&q, &[key(a), key(b)].concat());
                let mut want = Ext::zero();
                want.put(&Z, w, c);
                assert_eq!(g.product(&Z, &Ext::term(&Z, key(a), 1), &Ext::term(&Z, key(b), 1)).unwrap(), want, "{q:?} {a} {b}");
            }
        }
    }
}

#[test]
fn clifford_square_of_a_vector_is_the_metric() {
    let mut d = Dice(7);
    for n in 1..=5 {
        for _ in 0..10 {
            let g = metric(&mut d, n);
            let (u, v) = (d.matrix(1, n).rows.remove(0), d.matrix(1, n).rows.remove(0));
            let by = |u: &[i64], v: &[i64]| (0..n).map(|i| (0..n).map(|j| u[i] * g.rows[i][j] * v[j]).sum::<i64>()).sum::<i64>();
            let (x, y) = (Ext::vector(&Z, &u), Ext::vector(&Z, &v));
            assert_eq!(g.product(&Z, &x, &x).unwrap(), Ext::scalar(&Z, by(&u, &u)));
            // uv = g(u,v) + u∧v
            assert_eq!(g.product(&Z, &x, &y).unwrap(), Ext::scalar(&Z, by(&u, &v)).add(&Z, &x.wedge(&Z, &y).unwrap()));
            let both = g.product(&Z, &x, &y).unwrap().add(&Z, &g.product(&Z, &y, &x).unwrap());
            assert_eq!(both, Ext::scalar(&Z, 2 * by(&u, &v)));
        }
    }
}

#[test]
fn clifford_product_is_associative_and_reversal_turns_it_around() {
    let mut d = Dice(11);
    for n in 1..=4 {
        for _ in 0..6 {
            let g = metric(&mut d, n);
            let (a, b, c) = (mixed(&mut d, n), mixed(&mut d, n), mixed(&mut d, n));
            let p = |x: &Ext<i64>, y: &Ext<i64>| g.product(&Z, x, y).unwrap();
            assert_eq!(p(&p(&a, &b), &c), p(&a, &p(&b, &c)));
            assert_eq!(reversed(&Z, &p(&a, &b)), p(&reversed(&Z, &b), &reversed(&Z, &a)));
            assert_eq!(conjugate(&Z, &p(&a, &b)), p(&conjugate(&Z, &b), &conjugate(&Z, &a)));
            assert_eq!(g.from_products(&Z, &g.to_products(&Z, &a).unwrap()).unwrap(), a);
            // 左から掛ける行列の積は、積の行列
            let table = |x: &Ext<i64>| Matrix::new(g.table(&Z, x, 100).unwrap().1, 1 << n);
            let (s, t) = (table(&a), table(&b));
            let both: Vec<Vec<i64>> = s.rows.iter().map(|r| (0..t.cols).map(|j| r.iter().zip(&t.rows).map(|(x, y)| x * y[j]).sum()).collect()).collect();
            assert_eq!(table(&p(&a, &b)).rows, both);
        }
    }
}

/// 斜めの基底の計量は、直交した基底の計量を行列 P で移したもの。積も P の誘導する写像で移り合う
#[test]
fn clifford_product_does_not_depend_on_the_basis() {
    let mut d = Dice(23);
    for q in [vec![1, 1], vec![1, -1, 2], vec![1, -1, -1, -1]] {
        let n = q.len();
        for _ in 0..6 {
            let p = d.matrix(n, n);
            let g = Form { rows: (0..n).map(|i| (0..n).map(|j| (0..n).map(|k| p.rows[k][i] * q[k] * p.rows[k][j]).sum()).collect()).collect() };
            let (a, b) = (mixed(&mut d, n), mixed(&mut d, n));
            let to = |x: &Ext<i64>| induced(&Z, &p, x).unwrap();
            assert_eq!(to(&g.product(&Z, &a, &b).unwrap()), diagonal(&q).product(&Z, &to(&a), &to(&b)).unwrap());
        }
    }
}

#[test]
fn clifford_product_with_no_metric_is_the_wedge() {
    let mut d = Dice(31);
    for n in 0..=5 {
        let g = diagonal(&vec![0; n]);
        for _ in 0..5 {
            let (a, b) = (mixed(&mut d, n), mixed(&mut d, n));
            assert_eq!(g.product(&Z, &a, &b), a.wedge(&Z, &b));
        }
    }
    // 𝔽_2 でも（割り算が無い）
    let g = Form { rows: vec![vec![1, 0], vec![0, 0]] };
    let x = Ext::vector(&Fp(2), &[1, 1]);
    assert_eq!(g.product(&Fp(2), &x, &x).unwrap(), Ext::scalar(&Fp(2), 1));
}
