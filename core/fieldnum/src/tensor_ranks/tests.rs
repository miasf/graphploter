//! テンソルの階数の芯のテスト。答えは手計算か、別の道（掛け戻し・小行列式・判別式と束の突き合わせ）で確かめる

use super::numeric as num;
use super::*;
use crate::canonical::Polys;
use crate::decompose::C;

/// 分数（テスト用。i128）
#[derive(Clone, Copy, Debug)]
struct Q;
type E = (i128, i128);

fn reduce((a, b): E) -> E {
    let (mut x, mut y) = (a.abs(), b.abs());
    while y != 0 {
        (x, y) = (y, x % y);
    }
    let s = if b < 0 { -1 } else { 1 };
    (s * a / x, s * b / x)
}

impl Ring for Q {
    type E = E;
    fn zero(&self) -> E {
        (0, 1)
    }
    fn one(&self) -> E {
        (1, 1)
    }
    fn add(&self, a: &E, b: &E) -> E {
        reduce((a.0 * b.1 + b.0 * a.1, a.1 * b.1))
    }
    fn neg(&self, a: &E) -> E {
        (-a.0, a.1)
    }
    fn mul(&self, a: &E, b: &E) -> E {
        reduce((a.0 * b.0, a.1 * b.1))
    }
}
impl Field for Q {
    fn inv(&self, a: &E) -> E {
        reduce((a.1, a.0))
    }
}
impl Number for Q {
    fn sign(&self, a: &E) -> Option<i32> {
        Some(a.0.signum() as i32)
    }
    fn root(&self, a: &E) -> Option<E> {
        let s = |n: i128| (n >= 0).then(|| (n as f64).sqrt().round() as i128).filter(|r| r * r == n);
        Some((s(a.0)?, s(a.1)?))
    }
    fn approx(&self, a: &E) -> (f64, f64) {
        (a.0 as f64 / a.1 as f64, 0.0)
    }
}

fn q(v: &[i64]) -> Vec<E> {
    v.iter().map(|n| (i128::from(*n), 1)).collect()
}

fn floats(v: &[E]) -> Vec<C> {
    v.iter().map(|x| C(Q.approx(x).0, 0.0)).collect()
}

/// 決まった並びの小さな整数
struct Dice(i64);
impl Dice {
    fn ints(&mut self, n: usize, size: i64) -> Vec<E> {
        (0..n)
            .map(|_| {
                self.0 += 1;
                let u = crate::rng::unit(7, 0, self.0, 0, 0);
                (((u * (2 * size + 1) as f64) as i64 - size) as i128, 1)
            })
            .collect()
    }
    fn terms(&mut self, shape: &[usize], r: usize) -> Vec<Simple<E>> {
        (0..r).map(|_| shape.iter().map(|n| self.ints(*n, 3)).collect()).collect()
    }
}

fn ranks(over: Over, shape: &[usize], t: &[E]) -> Bounds {
    cp_bounds(&Q, over, shape, t).unwrap()
}

const CUBE: [usize; 3] = [2, 2, 2];
/// $e_1\otimes e_1\otimes e_2+e_1\otimes e_2\otimes e_1+e_2\otimes e_1\otimes e_1$
const W: [i64; 8] = [0, 1, 1, 0, 1, 0, 0, 0];

#[test]
fn unfoldings_keep_the_last_index_fastest() {
    // t_{ijk} = 100i + 10j + k、形 2×3×2
    let shape = [2, 3, 2];
    let t: Vec<i64> = (0..12).map(|n| { let a = index(&shape, n); 100 * (a[0] as i64 + 1) + 10 * (a[1] as i64 + 1) + a[2] as i64 + 1 }).collect();
    assert_eq!(unfolding(&shape, &t, 0).a, [111, 112, 121, 122, 131, 132, 211, 212, 221, 222, 231, 232]);
    let two = unfolding(&shape, &t, 1);
    assert_eq!((two.rows, two.cols), (3, 4));
    assert_eq!(two.a, [111, 112, 211, 212, 121, 122, 221, 222, 131, 132, 231, 232]);
    assert_eq!(unfolding(&shape, &t, 2).a, [111, 121, 131, 211, 221, 231, 112, 122, 132, 212, 222, 232]);
    assert_eq!(columns_of(&shape, 1), [[1, 1], [1, 2], [2, 1], [2, 2]]);
    assert_eq!(flat(&shape, &index(&shape, 7)), 7);
}

#[test]
fn the_expanded_hyperdeterminant_has_24_terms() {
    assert_eq!(two::TERMS.iter().map(|t| t.0.abs()).sum::<i64>(), 24);
    let mut dice = Dice(0);
    for _ in 0..200 {
        let t = dice.ints(8, 9);
        let sum = two::TERMS.iter().fold((0, 1), |s, (c, at)| Q.add(&s, &at.iter().fold((i128::from(*c), 1), |p, k| Q.mul(&p, &t[*k]))));
        assert_eq!(two::hyperdeterminant(&Q, &t), sum);
        // どの軸で断面を取っても同じ
        for k in 1..3 {
            let rest: Vec<usize> = (0..3).filter(|j| *j != k).collect();
            assert_eq!(two::hyperdeterminant(&Q, &matricize(&CUBE, &t, &[k], &rest).a), sum);
        }
    }
}

#[test]
fn the_sign_alone_does_not_decide() {
    let table: [(&[i64; 8], usize, usize, [usize; 3]); 9] = [
        (&[1, 0, 0, 0, 0, 0, 0, 1], 2, 2, [2, 2, 2]),
        // A = I, B = 90° の回転: u² + v²
        (&[1, 0, 0, 1, 0, -1, 1, 0], 3, 2, [2, 2, 2]),
        (&W, 3, 3, [2, 2, 2]),
        (&[1, 0, 0, 0, 0, 0, 0, 0], 1, 1, [1, 1, 1]),
        (&[1, 2, 2, 4, 3, 6, 6, 12], 1, 1, [1, 1, 1]),
        (&[0; 8], 0, 0, [0, 0, 0]),
        // e1 ⊗ I（展開の階数 (1,2,2)。判別式 0）
        (&[1, 0, 0, 1, 0, 0, 0, 0], 2, 2, [1, 2, 2]),
        (&[1, 0, 0, 0, 0, 1, 0, 0], 2, 2, [2, 1, 2]),
        (&[1, 0, 0, 0, 0, 0, 1, 0], 2, 2, [2, 2, 1]),
    ];
    for (t, real, complex, multi) in table {
        let t = q(t);
        assert_eq!(multilinear(&Q, &CUBE, &t), multi);
        assert_eq!(ranks(Over::Real, &CUBE, &t).exact(), Some(real), "{t:?}");
        assert_eq!(ranks(Over::Complex, &CUBE, &t).exact(), Some(complex), "{t:?}");
    }
}

#[test]
fn the_pencil_agrees_with_the_discriminant() {
    let mut dice = Dice(1000);
    let mut seen = [0; 4];
    for _ in 0..600 {
        let t = dice.ints(8, 2);
        if multilinear(&Q, &CUBE, &t) != [2, 2, 2] {
            continue;
        }
        let part = |k: usize| Mat::new(2, 2, t[4 * k..4 * k + 4].to_vec());
        let p = pencil::invariants(&Q, &part(0), &part(1)).unwrap();
        for over in [Over::Real, Over::Complex] {
            let r = 4 - p.normal + p.heavy(&Q, over).unwrap();
            assert_eq!(ranks(over, &CUBE, &t).exact(), Some(r), "{t:?}");
            seen[r] += 1;
        }
    }
    assert!(seen[2] > 50 && seen[3] > 50, "{seen:?}");
}

/// $2\times m\times n$ を、断面 2 枚から
fn sheets(a: &[i64], b: &[i64]) -> Vec<E> {
    q(&[a, b].concat())
}

#[test]
fn two_sheets_of_any_size() {
    let r = |shape: [usize; 3], t: &[E]| [Over::Real, Over::Complex].map(|o| ranks(o, &shape, t).exact().unwrap());
    // 恒等と diag(1,2,3): 3 つの違う固有値
    let eye = [1, 0, 0, 0, 1, 0, 0, 0, 1];
    assert_eq!(r([2, 3, 3], &sheets(&eye, &[1, 0, 0, 0, 2, 0, 0, 0, 3])), [3, 3]);
    // ジョルダンの塊 1 つ: 4
    assert_eq!(r([2, 3, 3], &sheets(&eye, &[0, 1, 0, 0, 0, 1, 0, 0, 0])), [4, 4]);
    // 回転 ⊕ 1: 実 4・複素 3
    assert_eq!(r([2, 3, 3], &sheets(&eye, &[0, -1, 0, 1, 0, 0, 0, 0, 1])), [4, 3]);
    // L1 ⊕ L1ᵀ: ふつうの階数 2、CP 階数 4（A=e1⊗e1 の形）
    assert_eq!(r([2, 3, 3], &sheets(&[1, 0, 0, 0, 0, 1, 0, 0, 0], &[0, 1, 0, 0, 0, 0, 0, 0, 1])), [4, 4]);
    // 2×2×3・2×2×4 は、展開の階数がそろえば 3・4
    assert_eq!(r([2, 2, 3], &sheets(&[1, 0, 0, 0, 1, 0], &[0, 1, 0, 0, 0, 1])), [3, 3]);
    assert_eq!(r([2, 2, 4], &sheets(&[1, 0, 0, 0, 0, 1, 0, 0], &[0, 0, 1, 0, 0, 0, 0, 1])), [4, 4]);
    // 回転 ⊕ 回転: 不変因子が 2 つとも t²+1 なので、実 6・複素 4
    let four = |b: [i64; 16]| { let mut e = [0; 16]; (0..4).for_each(|i| e[5 * i] = 1); sheets(&e, &b) };
    assert_eq!(r([2, 4, 4], &four([0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, -1, 0, 0, 1, 0])), [6, 4]);
    // 速さの違う回転 2 つ: 不変因子は 1 つにまとまり、実 5
    assert_eq!(r([2, 4, 4], &four([0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, -2, 0, 0, 2, 0])), [5, 4]);
    // 軸の順を変えても同じ
    let t = sheets(&eye, &[0, -1, 0, 1, 0, 0, 0, 0, 1]);
    let turned = matricize(&[2, 3, 3], &t, &[1], &[2, 0]).a;
    assert_eq!(r([3, 3, 2], &turned), [4, 3]);
}

#[test]
fn pencil_ranks_never_exceed_a_written_decomposition() {
    // 書いた r 項の和の階数は、r 以下で、展開の階数以上
    let mut dice = Dice(5000);
    for shape in [[2, 3, 3], [2, 3, 4], [3, 2, 3], [4, 4, 2]] {
        for r in 1..6 {
            for _ in 0..12 {
                let small: Vec<Simple<E>> = (0..r).map(|_| shape.iter().map(|n| dice.ints(*n, 1)).collect()).collect();
                let t = sum_of(&Q, &shape, &small);
                let b = ranks(Over::Real, &shape, &t);
                let c = ranks(Over::Complex, &shape, &t);
                let low = *multilinear(&Q, &shape, &t).iter().max().unwrap();
                assert!(b.exact().unwrap() <= r && low <= c.low && c.high <= b.low, "{shape:?} {r} {b:?} {c:?}");
            }
        }
    }
}

#[test]
fn compressing_and_lifting_give_the_tensor_back() {
    let mut dice = Dice(9000);
    for shape in [vec![3, 4, 5], vec![2, 3, 2, 3], vec![4, 4]] {
        let t = sum_of(&Q, &shape, &dice.terms(&shape, 2));
        let core = compress(&Q, &shape, &t);
        assert_eq!(core.shape, multilinear(&Q, &shape, &t));
        // 切り詰めたものを、成分ごとの単純テンソルの和にして戻す
        let terms: Vec<Simple<E>> = core.items.iter().enumerate().map(|(n, c)| index(&core.shape, n).iter().zip(&core.shape).enumerate().map(|(k, (i, n))| (0..*n).map(|j| if j != *i { (0, 1) } else if k == 0 { *c } else { (1, 1) }).collect()).collect()).collect();
        assert_eq!(sum_of(&Q, &shape, &lifted(&Q, &core, &terms)), t);
    }
}

#[test]
fn written_witnesses_have_the_right_number_of_terms() {
    let mut dice = Dice(20_000);
    let mut made = 0;
    for _ in 0..400 {
        let t = dice.ints(8, 2);
        let b = ranks(Over::Real, &CUBE, &t);
        if let Some(terms) = two::decomposition(&Q, Over::Real, &CUBE, &t) {
            assert_eq!(terms.len(), b.low, "{t:?}");
            assert_eq!(sum_of(&Q, &CUBE, &terms), t);
            made += 1;
        }
    }
    assert!(made > 150, "{made}");
    // 判別式が 0 のものは、いつも作れる（根が有理数）
    assert_eq!(two::decomposition(&Q, Over::Complex, &CUBE, &q(&W)).unwrap().len(), 3);
    // 大きい形・軸が 4 本でも、切り詰めて同じ
    let shape = [2, 3, 3, 2];
    let t = sum_of(&Q, &shape, &[vec![q(&[1, 2]), q(&[1, 0, 1]), q(&[0, 1, 1]), q(&[1, 1])], vec![q(&[1, 2]), q(&[1, 1, 0]), q(&[1, 0, 0]), q(&[1, -1])]]);
    assert_eq!(two::decomposition(&Q, Over::Real, &shape, &t).unwrap().len(), 2);
    assert_eq!(ranks(Over::Real, &shape, &t).exact(), Some(2));
}

#[test]
fn rank_three_as_a_limit_of_rank_two() {
    let mut dice = Dice(30_000);
    for shape in [[2, 2, 2], [3, 2, 4]] {
        for _ in 0..20 {
            let v = dice.terms(&shape, 2);
            let t = sum_of(&Q, &shape, &two::Tangent { base: v[0].clone(), moved: v[1].clone() }.terms());
            if multilinear(&Q, &shape, &t) != [2, 2, 2] {
                continue;
            }
            assert_eq!(ranks(Over::Real, &shape, &t).exact(), Some(3));
            let near = two::approach(&Q, &shape, &t).unwrap();
            for h in [(1, 2), (1, 10), (-1, 1000)] {
                let s = sum_of(&Q, &shape, &near.near(&Q, &h));
                // 差は、1 次と 2 次の係数で書いたものとちょうど同じ
                let [one, two] = near.error(&Q, &shape);
                for k in 0..t.len() {
                    let e = Q.add(&Q.mul(&h, &one[k]), &Q.mul(&Q.mul(&h, &h), &two[k]));
                    assert_eq!(Q.add(&s[k], &Q.neg(&t[k])), e);
                }
            }
        }
    }
    // 階数 2・1 のテンソルには、接ベクトルの形を言わない
    assert!(two::approach(&Q, &CUBE, &q(&[1, 0, 0, 0, 0, 0, 0, 1])).is_none());
    assert!(two::approach(&Q, &CUBE, &q(&[1, 0, 0, 0, 0, 0, 0, 0])).is_none());
}

#[test]
fn bounds_of_larger_tensors() {
    // 2×2 の行列の積のテンソル（4×4×4）: 展開の階数は 4、断面で作れる分解は 8
    let mut t = vec![(0, 1); 64];
    for (i, j, k) in (0..8).map(|n| (n / 4, n / 2 % 2, n % 2)) {
        t[flat(&[4, 4, 4], &[2 * i + j, 2 * j + k, 2 * k + i])] = (1, 1);
    }
    let b = ranks(Over::Real, &[4, 4, 4], &t);
    // 展開の階数は 4、∧ の行列の階数 16 を 3 で割って 6 以上（本当の階数は 7）
    assert_eq!((split_bound(&Q, &[4, 4, 4], &t).0, b.low, b.high, b.exact()), (4, 6, 8, None));
    // 4 本の軸: 2 本ずつに分けると 4。e_i⊗e_j⊗e_i⊗e_j の和
    let mut t = vec![(0, 1); 16];
    (0..4).for_each(|n| t[flat(&[2, 2, 2, 2], &[n / 2, n % 2, n / 2, n % 2])] = (1, 1));
    let b = ranks(Over::Real, &[2, 2, 2, 2], &t);
    assert_eq!((b.exact(), b.rows.clone()), (Some(4), vec![0, 1]));
    assert_eq!(multilinear(&Q, &[2, 2, 2, 2], &t), [2, 2, 2, 2]);
    assert_eq!(train_ranks(&Q, &[2, 2, 2, 2], &t), [2, 4, 2]);
}

#[test]
fn slices_always_add_up() {
    let mut dice = Dice(90_000);
    for shape in [vec![3, 3, 3], vec![2, 3, 2, 2], vec![4], vec![2, 5], vec![2, 1, 3, 1, 2]] {
        for _ in 0..10 {
            let t = dice.ints(shape.iter().product(), 2);
            assert_eq!(sum_of(&Q, &shape, &sliced(&Q, &shape, &t)), t);
        }
    }
    // e_ij ⊗ e_ij の 4 項は、ちょうどの分解として返る
    let mut t = vec![(0, 1); 16];
    (0..4).for_each(|n| t[flat(&[2, 2, 2, 2], &[n / 2, n % 2, n / 2, n % 2])] = (1, 1));
    assert_eq!(two::decomposition(&Q, Over::Real, &[2, 2, 2, 2], &t).unwrap().len(), 4);
}

#[test]
fn wedges_give_better_lower_bounds() {
    // ε_ijk（本当の階数も境界階数も 5）
    let mut t = vec![(0, 1); 27];
    for (at, s) in [([0, 1, 2], 1), ([1, 2, 0], 1), ([2, 0, 1], 1), ([0, 2, 1], -1), ([2, 1, 0], -1), ([1, 0, 2], -1)] {
        t[flat(&[3, 3, 3], &at)] = (s, 1);
    }
    let b = ranks(Over::Real, &[3, 3, 3], &t);
    assert_eq!((b.low, b.high), (5, 6), "{b:?}");
    // 書いた r 項の和の下界は、r を超えない
    let mut dice = Dice(110_000);
    for shape in [[3, 3, 3], [3, 4, 4], [4, 4, 4], [5, 3, 3]] {
        for r in 1..8 {
            for _ in 0..4 {
                let t = sum_of(&Q, &shape, &(0..r).map(|_| shape.iter().map(|n| dice.ints(*n, 1)).collect()).collect::<Vec<_>>());
                for k in 0..3 {
                    assert!(wedge_bound(&Q, &shape, &t, k).unwrap().1 <= r, "{shape:?} {r}");
                }
                assert!(ranks(Over::Complex, &shape, &t).low <= r);
            }
        }
    }
}

#[test]
fn symmetric_tensors_are_forms() {
    // x³ + 3x²y の判別式と -27 Det
    let mut dice = Dice(40_000);
    for _ in 0..50 {
        let c = dice.ints(4, 5);
        let p: symmetric::Form<E> = (0..4).filter(|i| c[*i].0 != 0).map(|i| (vec![3 - i, i], c[i])).collect();
        let t = symmetric::tensor(&Q, 2, 3, &p).unwrap();
        assert!(symmetric::symmetric(&Q, &CUBE, &t).is_ok());
        assert_eq!(symmetric::polynomial(&Q, &CUBE, &t), p);
        assert_eq!(symmetric::cubic_discriminant(&Q, &p), Q.mul(&(-27, 1), &two::hyperdeterminant(&Q, &t)));
    }
    assert_eq!(symmetric::symmetric(&Q, &CUBE, &q(&[0, 1, 0, 0, 0, 0, 0, 0])), Err(Some([vec![0, 0, 1], vec![0, 1, 0]])));
    assert_eq!(symmetric::symmetric(&Q, &[2, 3], &q(&[0; 6])), Err(None));
    // 3 変数の 2 次形式は、対称行列
    let p: symmetric::Form<E> = [(vec![1, 1, 0], (4, 1)), (vec![0, 0, 2], (5, 1))].into_iter().collect();
    assert_eq!(symmetric::tensor(&Q, 3, 2, &p).unwrap(), q(&[0, 2, 0, 2, 0, 0, 0, 0, 5]));
    assert!(symmetric::tensor(&Q, 3, 3, &p).is_none());
}

#[test]
fn pluecker_relation_is_the_same_as_simple() {
    let mut dice = Dice(50_000);
    for n in [4, 5] {
        for _ in 0..30 {
            let v = dice.terms(&[n, n], 2);
            let wedge = |u: &[E], v: &[E]| sum_of(&Q, &[n, n], &[vec![u.to_vec(), v.to_vec()], vec![v.iter().map(|x| Q.neg(x)).collect(), u.to_vec()]]);
            let p = wedge(&v[0][0], &v[0][1]);
            assert!(symmetric::alternating(&Q, &[n, n], &p).is_ok());
            assert!(symmetric::pluecker(&Q, n, &p).is_none());
            if let Some((a, b)) = symmetric::plane(&Q, n, &p) {
                assert_eq!(wedge(&a, &b), p);
            }
            let s: Vec<E> = p.iter().zip(wedge(&v[1][0], &v[1][1])).map(|(a, b)| Q.add(a, &b)).collect();
            assert_eq!(symmetric::pluecker(&Q, n, &s).is_none(), canon::rank(&Q, &Mat::new(n, n, s.clone())) <= 2);
        }
    }
    // e1∧e2 + e3∧e4: p12 p34 = 1
    let p = q(&[0, 1, 0, 0, -1, 0, 0, 0, 0, 0, 0, 1, 0, 0, -1, 0]);
    assert_eq!(symmetric::pluecker(&Q, 4, &p), Some(([0, 1, 2, 3], (1, 1))));
}

#[test]
fn hosvd_multiplies_back_and_bounds_the_distance() {
    let mut dice = Dice(60_000);
    for shape in [vec![2, 3, 4], vec![3, 3, 3], vec![2, 2, 3, 2], vec![3, 4]] {
        let t = floats(&dice.ints(shape.iter().product(), 5));
        let size = num::norm(&t);
        let s = num::singular(&shape, &t).unwrap();
        // どの展開でも、特異値の 2 乗の和は長さの 2 乗
        s.iter().for_each(|x| assert!((x.s.iter().map(|v| v * v).sum::<f64>() - size * size).abs() < 1e-9 * size * size));
        assert!(num::hosvd(&shape, &t, &shape).unwrap().residual < 1e-10 * size);
        let ranks: Vec<usize> = shape.iter().map(|n| (n - 1).max(1)).collect();
        let (first, better) = (num::hosvd(&shape, &t, &ranks).unwrap(), num::nearer(&shape, &t, &ranks, 6, 200).unwrap());
        let low = num::distance_bound(&s, &ranks);
        assert!(better.residual <= first.residual + 1e-12 && low <= better.residual + 1e-9, "{low} {} {}", better.residual, first.residual);
        // HOSVD の残差は、いちばん近いものの √d 倍以下
        assert!(first.residual <= (shape.len() as f64).sqrt() * better.residual + 1e-9);
        if shape.len() == 2 {
            let (near, left) = num::nearest_matrix([3, 4], &t, 2).unwrap();
            assert!((num::distance(&t, &near) - left).abs() < 1e-9 && (better.residual - left).abs() < 1e-6);
        }
    }
    // W のいちばん近い階数 1: x⊗x⊗x との内積の最大は 2/√3（x = (√2, 1)/√3）なので、残差は √(3 − 4/3)
    let near = num::nearer(&CUBE, &floats(&q(&W)), &[1, 1, 1], 6, 300).unwrap();
    assert!((near.residual - (5.0f64 / 3.0).sqrt()).abs() < 1e-9, "{}", near.residual);
    // e1³ + e2³ の特異値は重なる。2 e1³ + e2³ は重ならない
    let s = |a: i64| num::singular(&CUBE, &floats(&q(&[a, 0, 0, 0, 0, 0, 0, 1]))).unwrap().iter().map(|x| num::clusters(&x.s, 1e-9)).collect::<Vec<_>>();
    assert_eq!((s(1), s(2)), (vec![vec![2]; 3], vec![vec![1, 1]; 3]));
}

#[test]
fn trains_join_back() {
    let mut dice = Dice(70_000);
    for shape in [vec![2, 3, 4], vec![2, 2, 2, 2, 2], vec![3, 4], vec![5]] {
        for r in [1, 2, 9] {
            let t = sum_of(&Q, &shape, &dice.terms(&shape, r));
            let ranks = train_ranks(&Q, &shape, &t);
            let x = floats(&t);
            let c = num::train(&shape, &x, &ranks).unwrap();
            assert!(num::distance(&num::joined(&c), &x) <= 1e-10 * (1.0 + num::norm(&x)), "{shape:?} {ranks:?}");
        }
    }
}

#[test]
fn searching_finds_easy_decompositions_and_shows_the_escape() {
    let mut dice = Dice(80_000);
    let shape = [3, 3, 3];
    let t = floats(&sum_of(&Q, &shape, &dice.terms(&shape, 2)));
    let f = num::search(&shape, &t, 2, 8, 2000).unwrap();
    assert!(f.relative < 1e-8, "{f:?}");
    assert!((num::distance(&num::sum(&shape, &f.terms), &t) / num::norm(&t) - f.relative).abs() < 1e-9);
    // W は 3 項なら届き、2 項では残差は小さくなるが、項が大きくなっていく
    let w = floats(&q(&W));
    assert!(num::search(&CUBE, &w, 3, 8, 2000).unwrap().relative < 1e-6);
    let two = num::search(&CUBE, &w, 2, 4, 3000).unwrap();
    assert!(two.relative < 0.1 && two.relative > 1e-12 && two.largest > 3.0, "{} {}", two.relative, two.largest);
}

/// 束の不変因子から出した実の階数と、数値の探索（別の方法）: その項の数なら届き、1 つ少ないと届かないか、項が大きくなり続ける
#[test]
fn searching_agrees_with_the_pencil_theorem() {
    let eye = |n: usize| (0..n * n).map(|k| i64::from(k / n == k % n)).collect::<Vec<_>>();
    let three = eye(3);
    let four = eye(4);
    let table: Vec<([usize; 3], Vec<E>, usize)> = vec![
        ([2, 3, 3], sheets(&three, &[0, -1, 0, 1, 0, 0, 0, 0, 1]), 4),
        ([2, 3, 3], sheets(&three, &[1, 0, 0, 0, 2, 0, 0, 0, 3]), 3),
        ([2, 3, 3], sheets(&[1, 0, 0, 0, 0, 1, 0, 0, 0], &[0, 1, 0, 0, 0, 0, 0, 0, 1]), 4),
        ([2, 2, 3], sheets(&[1, 0, 0, 0, 1, 0], &[0, 1, 0, 0, 0, 1]), 3),
        ([2, 4, 4], sheets(&four, &[0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, -2, 0, 0, 2, 0]), 5),
        ([2, 4, 4], sheets(&four, &[0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 0, -1, 0, 0, 1, 0]), 6),
    ];
    for (shape, t, r) in table {
        assert_eq!(ranks(Over::Real, &shape, &t).exact(), Some(r));
        let x = floats(&t);
        let (at, below) = (num::search(&shape, &x, r, 12, 3000).unwrap(), num::search(&shape, &x, r - 1, 6, 1500).unwrap());
        println!("{shape:?} {r}: {:.1e} ({:.1}) / {:.1e} ({:.1})", at.relative, at.largest, below.relative, below.largest);
        assert!(at.relative < 1e-6, "{shape:?} {r}: {}", at.relative);
        assert!(below.relative > 1e-6, "{shape:?} {}: {}", r - 1, below.relative);
    }
}

#[test]
fn repeated_roots_are_counted_exactly() {
    // (t−1)²(t−2)(t−3)²
    let p = Polys(&Q);
    let line = |a: i64| q(&[-a, 1]);
    let all = [1, 1, 2, 3, 3].iter().fold(p.one(), |s, a| p.mul(&s, &line(*a)));
    let m = pencil::multiplicities(&Q, &all);
    assert_eq!(m, vec![(line(2), 1), (p.mul(&line(1), &line(3)), 2)]);
    assert_eq!(pencil::real_roots(&Q, &all), Some(3));
    assert_eq!(pencil::real_roots(&Q, &q(&[1, 0, 0, 0, 1])), Some(0));
    assert_eq!(pencil::real_roots(&Q, &q(&[-2, 0, 1])), Some(2));
}
