//! 標準形の芯のテスト。答えは、掛け戻した式（$AP=PC$・$UMV=D$）と、別の道（置換の和・小行列式の最大公約数）で確かめる。

use super::*;

/// 決まった並びの乱数
struct Rng(u64, i64);
impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed, 0)
    }
    fn uniform(&mut self) -> f64 {
        self.1 += 1;
        crate::rng::unit(self.0, 0, self.1, 0, 0)
    }
}

/// 分数（テスト用。i128）
#[derive(Clone, Copy, Debug)]
struct Q;

fn reduce((a, b): (i128, i128)) -> (i128, i128) {
    let (mut x, mut y) = (a.abs(), b.abs());
    while y != 0 {
        (x, y) = (y, x % y);
    }
    let s = if b < 0 { -1 } else { 1 };
    (s * a / x, s * b / x)
}

impl Ring for Q {
    type E = (i128, i128);
    fn zero(&self) -> Self::E {
        (0, 1)
    }
    fn one(&self) -> Self::E {
        (1, 1)
    }
    fn add(&self, a: &Self::E, b: &Self::E) -> Self::E {
        reduce((a.0 * b.1 + b.0 * a.1, a.1 * b.1))
    }
    fn neg(&self, a: &Self::E) -> Self::E {
        (-a.0, a.1)
    }
    fn mul(&self, a: &Self::E, b: &Self::E) -> Self::E {
        reduce((a.0 * b.0, a.1 * b.1))
    }
}
impl Field for Q {
    fn inv(&self, a: &Self::E) -> Self::E {
        reduce((a.1, a.0))
    }
}

/// 整数
struct Z;
impl Ring for Z {
    type E = i128;
    fn zero(&self) -> i128 {
        0
    }
    fn one(&self) -> i128 {
        1
    }
    fn add(&self, a: &i128, b: &i128) -> i128 {
        a + b
    }
    fn neg(&self, a: &i128) -> i128 {
        -a
    }
    fn mul(&self, a: &i128, b: &i128) -> i128 {
        a * b
    }
}
impl Euclid for Z {
    fn divrem(&self, a: &i128, b: &i128) -> (i128, i128) {
        (a.div_euclid(*b), a.rem_euclid(*b))
    }
    fn smaller(&self, a: &i128, b: &i128) -> bool {
        a.abs() < b.abs()
    }
    fn unit(&self, a: &i128) -> (i128, i128) {
        (a.signum(), a.signum())
    }
}

fn ints(rows: usize, a: &[i128]) -> Mat<i128> {
    Mat::new(rows, a.len() / rows, a.to_vec())
}
fn q(rows: usize, a: &[i128]) -> Mat<(i128, i128)> {
    ints(rows, a).map(|x| (*x, 1))
}
fn poly(c: &[i128]) -> Vec<(i128, i128)> {
    c.iter().map(|x| (*x, 1)).collect()
}
fn random(rng: &mut Rng, rows: usize, cols: usize, top: i128) -> Mat<i128> {
    Mat::new(rows, cols, (0..rows * cols).map(|_| (rng.uniform() * (2 * top + 1) as f64).floor() as i128 - top).collect())
}

/// 行列式（置換の和。別の道）
fn det<R: Ring>(r: &R, m: &Mat<R::E>) -> R::E {
    fn go<R: Ring>(r: &R, m: &Mat<R::E>, row: usize, used: &mut Vec<usize>) -> R::E {
        if row == m.rows {
            return r.one();
        }
        let mut s = r.zero();
        for j in 0..m.cols {
            if used.contains(&j) {
                continue;
            }
            let odd = used.iter().filter(|&&u| u > j).count() % 2 == 1;
            used.push(j);
            let t = r.mul(m.at(row, j), &go(r, m, row + 1, used));
            used.pop();
            s = r.add(&s, &if odd { r.neg(&t) } else { t });
        }
        s
    }
    go(r, m, 0, &mut Vec::new())
}

#[test]
fn characteristic_and_minimal_polynomials() {
    // (t−2)²(t−3): 対角 (2,2,3) の最小多項式は (t−2)(t−3)、細胞があれば固有多項式と同じ
    let diagonal = q(3, &[2, 0, 0, 0, 2, 0, 0, 0, 3]);
    assert_eq!(charpoly(&Q, &diagonal), poly(&[-12, 16, -7, 1]));
    assert_eq!(minpoly(&Q, &diagonal), poly(&[6, -5, 1]));
    let block = q(3, &[2, 1, 0, 0, 2, 0, 0, 0, 3]);
    assert_eq!(minpoly(&Q, &block), charpoly(&Q, &block));
    // 1 本のベクトルの最小多項式
    assert_eq!(vector_minpoly(&Q, &block, &poly(&[1, 0, 0])), poly(&[-2, 1]));
    assert_eq!(vector_minpoly(&Q, &block, &poly(&[0, 1, 0])), poly(&[4, -4, 1]));
    assert_eq!(vector_minpoly(&Q, &block, &poly(&[0, 0, 0])), poly(&[1]));
    // 零行列の最小多項式は t、単位行列は t − 1
    assert_eq!(minpoly(&Q, &q(2, &[0; 4])), poly(&[0, 1]));
    assert_eq!(minpoly(&Q, &identity(&Q, 4)), poly(&[-1, 1]));
}

#[test]
fn charpoly_agrees_with_permutations_and_vanishes_at_the_matrix() {
    let mut rng = Rng::new(7);
    for n in 1..=5 {
        let a = random(&mut rng, n, n, 5);
        let p = charpoly(&Z, &a);
        // det(tI − A) を t = −3..3 で
        for t in -3..=3 {
            assert_eq!(eval(&Z, &p, &t), det(&Z, &shifted(&Z, &a, &t).map(|x| -x)), "{n} 次 t = {t}");
        }
        assert!(at_matrix(&Z, &p, &a).a.iter().all(|x| *x == 0), "ケーリー・ハミルトン");
        let m = minpoly(&Q, &a.map(|x| (*x, 1)));
        assert!(at_matrix(&Q, &m, &a.map(|x| (*x, 1))).a.iter().all(|x| x.0 == 0));
        assert!(divrem(&Q, &p.iter().map(|x| (*x, 1)).collect::<Vec<_>>(), &m).1.is_empty(), "最小多項式は固有多項式を割る");
    }
}

#[test]
fn powers_and_inverses_as_polynomials() {
    // フィボナッチ: A^k = F_k A + F_{k−1} I
    let a = q(2, &[1, 1, 1, 0]);
    let m = minpoly(&Q, &a);
    assert_eq!(power_mod(&Q, 10, &m), poly(&[34, 55]));
    assert_eq!(power_mod(&Q, 0, &m), poly(&[1]));
    let inv = inverse_polynomial(&Q, &m).unwrap();
    assert_eq!(mul(&Q, &a, &at_matrix(&Q, &inv, &a)), identity(&Q, 2));
    assert_eq!(inverse(&Q, &a), Some(at_matrix(&Q, &inv, &a)));
    // 正則でない行列には無い
    let s = q(2, &[1, 2, 2, 4]);
    assert_eq!(inverse_polynomial(&Q, &minpoly(&Q, &s)), None);
    assert_eq!(inverse(&Q, &s), None);
}

#[test]
fn smith_forms_of_integers() {
    // 小行列式の最大公約数: d₁ = 2、d₁d₂ = 12、d₁d₂d₃ = 144 → 2, 6, 12
    let m = ints(3, &[2, 4, 4, -6, 6, 12, 10, -4, -16]);
    let s = smith(&Z, &m).unwrap();
    assert_eq!(s.diagonal(), [2, 6, 12]);
    // 対角 (4, 6) は、割り切るように 2, 12 になる（4, 6 のままではない）
    assert_eq!(smith(&Z, &ints(2, &[4, 0, 0, 6])).unwrap().diagonal(), [2, 12]);
    let mut rng = Rng::new(3);
    for (rows, cols) in [(2, 2), (3, 3), (2, 4), (4, 3), (4, 4)] {
        let m = random(&mut rng, rows, cols, 6);
        let s = smith(&Z, &m).unwrap();
        assert_eq!(mul(&Z, &mul(&Z, &s.u, &m), &s.v), s.d);
        assert_eq!(mul(&Z, &s.u, &s.u_inv), identity(&Z, rows));
        assert_eq!(det(&Z, &s.v).abs(), 1);
        let d = s.diagonal();
        assert!(d.windows(2).all(|w| w[0] >= 0 && (w[1] == 0 || w[0] != 0 && w[1] % w[0] == 0)), "{d:?}");
        assert!((0..rows * cols).all(|k| k / cols == k % cols || s.d.a[k] == 0));
    }
}

#[test]
fn hermite_forms() {
    let m = ints(3, &[2, 3, 6, 4, 4, 4, 7, 1, 0]);
    let (u, h) = hermite(&Z, &m).unwrap();
    assert_eq!(mul(&Z, &u, &m), h);
    assert_eq!(det(&Z, &u).abs(), 1);
    assert_eq!((h.at(1, 0), h.at(2, 0), h.at(2, 1)), (&0, &0, &0));
    assert!((0..3).all(|i| *h.at(i, i) > 0 && (0..i).all(|k| (0..*h.at(i, i)).contains(h.at(k, i)))), "{h:?}");
    // 階数が落ちた長方形: 0 の行は下
    let m = ints(3, &[0, 2, 4, 0, 3, 6, 0, 5, 10]);
    let (u, h) = hermite(&Z, &m).unwrap();
    assert_eq!(h, ints(3, &[0, 1, 2, 0, 0, 0, 0, 0, 0]));
    assert_eq!(mul(&Z, &u, &m), h);
}

#[test]
fn rational_forms_over_two_fields() {
    let check = |a: &[i128], n: usize, factors: &[&[i128]]| {
        let a = q(n, a);
        let r = rational(&Q, &a).unwrap();
        assert_eq!(mul(&Q, &a, &r.p), mul(&Q, &r.p, &r.c));
        assert!(inverse(&Q, &r.p).is_some());
        assert_eq!(r.factors, factors.iter().map(|f| poly(f)).collect::<Vec<_>>());
        assert_eq!(r.factors.last(), Some(&minpoly(&Q, &a)), "最後の不変因子は最小多項式");
    };
    check(&[2, 0, 0, 0, 2, 0, 0, 0, 3], 3, &[&[-2, 1], &[6, -5, 1]]);
    check(&[2, 1, 0, 0, 2, 0, 0, 0, 3], 3, &[&[-12, 16, -7, 1]]);
    check(&[5, 0, 0, 5], 2, &[&[-5, 1], &[-5, 1]]);
    check(&[0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, -1, 0, 0, 1, 0], 4, &[&[1, 0, 1], &[1, 0, 1]]);
    // 𝔽₂ では、1 と −1 の対角行列が単位行列になる
    let f = Fp(2);
    let r = rational(&f, &Mat::new(2, 2, vec![1, 0, 0, 1])).unwrap();
    assert_eq!(r.factors, [[1, 1], [1, 1]]);
    let mut rng = Rng::new(11);
    for p in [2, 3, 7, 101] {
        let f = Fp(p);
        for n in 2..=5 {
            let a = random(&mut rng, n, n, 20).map(|x| x.rem_euclid(p as i128) as u64);
            let r = rational(&f, &a).unwrap();
            assert_eq!(mul(&f, &a, &r.p), mul(&f, &r.p, &r.c));
            assert_eq!(rank(&f, &r.p), n);
        }
    }
}

#[test]
fn chains_of_a_disguised_nilpotent_matrix() {
    // 細胞 3, 2, 2, 1 を、行列式 1 の整数の行列で取り替えたもの（8 次）
    let mut j = vec![0; 64];
    for k in [0, 1, 3, 5] {
        j[k * 8 + k + 1] = 1;
    }
    let lower: Vec<i128> = (0..64).map(|k| if k / 8 == k % 8 { 1 } else if k / 8 > k % 8 { ((k * 7) % 3) as i128 - 1 } else { 0 }).collect();
    let (p, j) = (q(8, &lower), q(8, &j));
    let a = mul(&Q, &mul(&Q, &p, &j), &inverse(&Q, &p).unwrap());
    assert_eq!(nullities(&Q, &a), [4, 7, 8]);
    let chains = jordan_basis(&Q, &a);
    assert_eq!(chains.iter().map(Vec::len).collect::<Vec<_>>(), [3, 2, 2, 1]);
    for c in &chains {
        assert!(apply(&Q, &a, &c[0]).iter().all(|x| x.0 == 0));
        assert!((1..c.len()).all(|k| apply(&Q, &a, &c[k]) == c[k - 1]));
    }
    assert_eq!(rank(&Q, &Mat::of_cols(&chains.concat())), 8);
}

#[test]
fn eigenvalues_mod_p() {
    // t² + 1 は 𝔽₅ で (t − 2)(t − 3)、𝔽₂ で (t − 1)²、𝔽₇ で根が無い
    assert_eq!(roots_mod_p(&Fp(5), &[1, 0, 1]), [(2, 1), (3, 1)]);
    assert_eq!(roots_mod_p(&Fp(2), &[1, 0, 1]), [(1, 2)]);
    assert_eq!(roots_mod_p(&Fp(7), &[1, 0, 1]), []);
    assert!(is_prime(2) && is_prime(101) && !is_prime(1) && !is_prime(91));
}

#[test]
fn schur_forms() {
    let mut rng = Rng::new(5);
    let real = |a: &[f64]| a.iter().map(|x| (*x, 0.0)).collect::<Vec<_>>();
    for n in 2..=6 {
        for _ in 0..20 {
            let a: Vec<f64> = (0..n * n).map(|_| rng.uniform() * 10.0 - 5.0).collect();
            // 掛け戻しは schur の中で確かめてある（合わなければ None）
            let s = schur::schur(n, &real(&a), false, None).expect("複素のシュア分解");
            assert!((0..n * n).all(|k| k / n <= k % n || s.t[k] == (0.0, 0.0)));
            let s = schur::schur(n, &real(&a), true, None).expect("実シュア分解");
            assert!(s.q.iter().chain(&s.t).all(|z| z.1 == 0.0));
            // 2 次のブロックは続かない
            let sub: Vec<bool> = (0..n - 1).map(|k| s.t[(k + 1) * n + k] != (0.0, 0.0)).collect();
            assert!(sub.windows(2).all(|w| !(w[0] && w[1])), "{sub:?}");
        }
    }
    // 重なって足りない固有値（細胞 1 つ）。固有値を教えれば、対角がそのまま並ぶ
    let a = [3.0, 1.0, 0.0, -1.0, 1.0, 1.0, 0.0, 0.0, 2.0];
    let s = schur::schur(3, &real(&a), true, Some(&[(2.0, 0.0); 3])).expect("重なった固有値");
    assert!((0..3).all(|k| (s.t[4 * k].0 - 2.0).abs() < 1e-7));
    assert!(schur::schur(2, &real(&[f64::NAN, 0.0, 0.0, 1.0]), true, None).is_none());
}
