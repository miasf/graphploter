//! $2\times2\times2$ のテンソル。2 枚の断面 $A=(t_{1jk})$・$B=(t_{2jk})$ の $\det(uA+vB)=pu^2+quv+rv^2$ と、その判別式
//! $q^2-4pr$（ケーリーの超行列式）、階数を作る分解、階数 2 のテンソルで近づく列。
//!
//! 判別式の符号だけで階数を決めない: 階数 1 のテンソルも 0 も判別式が 0。先に [`super::compress`] で、どの軸の断面も 1 次独立なものに
//! 絞る（[`super::cp_bounds`]）。ここの分解は、その絞ったテンソルを受ける

use super::{compress, first_difference, lifted, sum_of, Number, Over, Simple};
use crate::canonical::{self as canon, Field, Mat, Ring};

const SHAPE: [usize; 3] = [2, 2, 2];

/// 係数 $(p,q,r)$: $\det(uA+vB)=pu^2+quv+rv^2$。断面は 1 本目の軸
pub fn form<R: Ring>(f: &R, t: &[R::E]) -> [R::E; 3] {
    let m = |i: usize, j: usize| f.mul(&t[i], &t[j]);
    [f.sub(&m(0, 3), &m(1, 2)), f.sub(&f.add(&m(0, 7), &m(3, 4)), &f.add(&m(1, 6), &m(2, 5))), f.sub(&m(4, 7), &m(5, 6))]
}

/// 超行列式 $\operatorname{Det}(T)=q^2-4pr$
pub fn hyperdeterminant<R: Ring>(f: &R, t: &[R::E]) -> R::E {
    let [p, q, r] = form(f, t);
    let pr = f.mul(&p, &r);
    let two = f.add(&pr, &pr);
    f.sub(&f.mul(&q, &q), &f.add(&two, &two))
}

/// 展開した式の項（係数と、4 つの成分の平らな番号）。係数の大きさを足すと $4\cdot1+6\cdot2+2\cdot4=24$
pub const TERMS: [(i64, [usize; 4]); 12] = [
    (1, [0, 0, 7, 7]),
    (1, [1, 1, 6, 6]),
    (1, [2, 2, 5, 5]),
    (1, [4, 4, 3, 3]),
    (-2, [0, 7, 1, 6]),
    (-2, [0, 7, 2, 5]),
    (-2, [0, 7, 4, 3]),
    (-2, [1, 6, 2, 5]),
    (-2, [1, 6, 4, 3]),
    (-2, [2, 5, 4, 3]),
    (4, [0, 3, 5, 6]),
    (4, [7, 4, 2, 1]),
];

/// 階数 1 の $2\times n$ などの行列 $M=x\otimes y$ の 2 本（0 なら None）
fn factors<F: Field>(f: &F, m: &[F::E]) -> Option<(Vec<F::E>, Vec<F::E>)> {
    let k = m.iter().position(|x| !f.is_zero(x))?;
    let (i, j) = (k / 2, k % 2);
    let inv = f.inv(&m[k]);
    Some((vec![m[j].clone(), m[2 + j].clone()], vec![f.mul(&m[2 * i], &inv), f.mul(&m[2 * i + 1], &inv)]))
}

/// 向きだけの使うベクトルを、初めの 0 でない成分が 1 の形に
fn tidy<F: Field>(f: &F, v: Vec<F::E>) -> Vec<F::E> {
    let Some(inv) = v.iter().find(|x| !f.is_zero(x)).map(|x| f.inv(x)) else { return v };
    v.iter().map(|x| f.mul(x, &inv)).collect()
}

fn combine<F: Field>(f: &F, u: &F::E, v: &F::E, t: &[F::E]) -> Vec<F::E> {
    (0..4).map(|k| f.add(&f.mul(u, &t[k]), &f.mul(v, &t[4 + k]))).collect()
}

/// 判別式が 0 でない $2\times2\times2$ の、2 項の分解。判別式の平方根が同じ書き方で表せないときは None
fn pair<F: Number>(f: &F, t: &[F::E]) -> Option<Vec<Simple<F::E>>> {
    let [p, q, r] = form(f, t);
    let d = hyperdeterminant(f, t);
    if f.is_zero(&d) {
        return None;
    }
    // 根 (u:v)
    let roots = if f.is_zero(&p) {
        [[f.one(), f.zero()], [f.neg(&r), q]]
    } else {
        let s = f.root(&d)?;
        let twice = f.add(&p, &p);
        [[f.sub(&s, &q), twice.clone()], [f.neg(&f.add(&s, &q)), twice]]
    };
    let roots = roots.map(|r| tidy(f, r.to_vec()));
    let parts = roots.iter().map(|r| factors(f, &combine(f, &r[0], &r[1], t))).collect::<Option<Vec<_>>>()?;
    let back = canon::inverse(f, &Mat::new(2, 2, roots.iter().flatten().cloned().collect()))?;
    Some(parts.into_iter().enumerate().map(|(k, (x, y))| vec![vec![back.at(0, k).clone(), back.at(1, k).clone()], x, y]).collect())
}

/// 接ベクトルの形 $a'\otimes b\otimes c+a\otimes b'\otimes c+a\otimes b\otimes c'$。`base` が $a,b,c$、`moved` が $a',b',c'$
#[derive(Debug, Clone, PartialEq)]
pub struct Tangent<E> {
    pub base: Vec<Vec<E>>,
    pub moved: Vec<Vec<E>>,
}

impl<E: Clone + PartialEq + std::fmt::Debug> Tangent<E> {
    /// 3 つの項
    pub fn terms(&self) -> Vec<Simple<E>> {
        (0..3).map(|k| (0..3).map(|j| if j == k { self.moved[j].clone() } else { self.base[j].clone() }).collect()).collect()
    }

    /// $h$ での 2 項 $\frac1h(a+ha')\otimes(b+hb')\otimes(c+hc')-\frac1h\,a\otimes b\otimes c$
    pub fn near<F: Field<E = E>>(&self, f: &F, h: &E) -> [Simple<E>; 2] {
        let k = f.inv(h);
        let line = |j: usize| -> Vec<E> { self.base[j].iter().zip(&self.moved[j]).map(|(x, y)| f.add(x, &f.mul(h, y))).collect() };
        let times = |v: Vec<E>, c: &E| -> Vec<E> { v.iter().map(|x| f.mul(x, c)).collect() };
        [vec![times(line(0), &k), line(1), line(2)], vec![times(self.base[0].clone(), &f.neg(&k)), self.base[1].clone(), self.base[2].clone()]]
    }

    /// 誤差のテンソルの、h の 1 次と 2 次の係数: $h(a'\otimes b'\otimes c+a'\otimes b\otimes c'+a\otimes b'\otimes c')+h^2a'\otimes b'\otimes c'$
    pub fn error<F: Field<E = E>>(&self, f: &F, shape: &[usize]) -> [Vec<E>; 2] {
        let one: Vec<Simple<E>> = (0..3).map(|k| (0..3).map(|j| if j == k { self.base[j].clone() } else { self.moved[j].clone() }).collect()).collect();
        [sum_of(f, shape, &one), sum_of(f, shape, &[self.moved.clone()])]
    }
}

/// 判別式が 0 で、展開の階数が全部 2 の $2\times2\times2$ を、接ベクトルの形に
fn tangent<F: Number>(f: &F, t: &[F::E]) -> Option<Tangent<F::E>> {
    // 軸 k の断面の束の重根 φ では φ(a)=0 で、φ·T = φ(a') b⊗c は階数 1
    let mut base: Vec<Vec<F::E>> = Vec::new();
    for k in 0..3 {
        let rest: Vec<usize> = (0..3).filter(|j| *j != k).collect();
        let m = super::matricize(&SHAPE, t, &[k], &rest);
        let [p, q, r] = form(f, &m.a);
        // pu² + quv + rv² の重根は (−q : 2p) = (2r : −q)
        let root = if f.is_zero(&p) && f.is_zero(&q) { [f.one(), f.zero()] } else if f.is_zero(&p) { return None } else { [f.neg(&q), f.add(&p, &p)] };
        if f.is_zero(&p) && f.is_zero(&r) {
            return None;
        }
        // φ(a)=0 の a
        base.push(tidy(f, vec![f.neg(&root[1]), root[0].clone()]));
    }
    // a',b',c' の 6 つの成分の連立 1 次方程式（8 本）
    let cols: Vec<Vec<F::E>> = (0..6)
        .map(|n| {
            let (k, i) = (n / 2, n % 2);
            let unit: Vec<F::E> = (0..2).map(|j| if j == i { f.one() } else { f.zero() }).collect();
            sum_of(f, &SHAPE, &[(0..3).map(|j| if j == k { unit.clone() } else { base[j].clone() }).collect()])
        })
        .chain([t.to_vec()])
        .collect();
    let (r, pivots) = canon::rref(f, &Mat::of_cols(&cols));
    if pivots.contains(&6) {
        return None;
    }
    let mut x = vec![f.zero(); 6];
    pivots.iter().enumerate().for_each(|(row, p)| x[*p] = r.at(row, 6).clone());
    Some(Tangent { base, moved: x.chunks(2).map(<[_]>::to_vec).collect() })
}

/// 展開の階数が $(2,2,2)$ で判別式が 0 のテンソル（形は何でもよい。軸は 3 本）の、階数 2 で近づく列のもと。確かめてから返す
pub fn approach<F: Number>(f: &F, shape: &[usize], items: &[F::E]) -> Option<Tangent<F::E>> {
    let core = compress(f, shape, items);
    if core.shape != SHAPE || !f.is_zero(&hyperdeterminant(f, &core.items)) {
        return None;
    }
    let t = tangent(f, &core.items)?;
    let up = |v: Vec<Vec<F::E>>| lifted(f, &core, &[v]).remove(0);
    let t = Tangent { base: up(t.base), moved: up(t.moved) };
    first_difference(f, shape, &sum_of(f, shape, &t.terms()), items).is_none().then_some(t)
}

/// 階数ちょうどの項の数の分解（手で確かめられる証拠）。作れたものは、全部の成分で確かめてから返す。
/// 作れるのは、0・単純テンソル・行列と同じ形・切り詰めると $2\times2\times2$ になるもの。根が同じ書き方で表せなければ None
pub fn decomposition<F: Number>(f: &F, over: Over, shape: &[usize], items: &[F::E]) -> Option<Vec<Simple<F::E>>> {
    let core = compress(f, shape, items);
    let long: Vec<usize> = (0..core.shape.len()).filter(|k| core.shape[*k] > 1).collect();
    let small: Vec<Simple<F::E>> = if core.items.is_empty() {
        Vec::new()
    } else if long.is_empty() {
        vec![core.shape.iter().enumerate().map(|(k, _)| vec![if k == 0 { core.items[0].clone() } else { f.one() }]).collect()]
    } else if let [p, q] = long[..] {
        // 切り詰めた行列は正方で逆がある: M = Σ e_i ⊗ (i 行)
        let n = core.shape[p];
        (0..n)
            .map(|i| {
                let axis = |k: usize| match k {
                    k if k == p => (0..n).map(|j| if j == i { f.one() } else { f.zero() }).collect(),
                    k if k == q => core.items[i * n..(i + 1) * n].to_vec(),
                    _ => vec![f.one()],
                };
                (0..core.shape.len()).map(axis).collect()
            })
            .collect()
    } else if long.len() == 3 && long.iter().all(|k| core.shape[*k] == 2) {
        let d = hyperdeterminant(f, &core.items);
        let three = match (f.is_zero(&d), over) {
            (true, _) => tangent(f, &core.items)?.terms(),
            (false, Over::Real) if f.sign(&d)? < 0 => triple(f, &core.items)?,
            _ => pair(f, &core.items)?,
        };
        three.into_iter().map(|t| { let mut t = t.into_iter(); core.shape.iter().map(|n| if *n == 1 { vec![f.one()] } else { t.next().unwrap_or_default() }).collect() }).collect()
    } else {
        // 断面ごとに分けた和が、証明できた階数とちょうど同じ数の項なら、それ
        let b = super::cp_bounds(f, over, shape, items)?;
        Some(super::sliced(f, &core.shape, &core.items)).filter(|s| b.exact() == Some(s.len()))?
    };
    let out = lifted(f, &core, &small);
    first_difference(f, shape, &sum_of(f, shape, &out), items).is_none().then_some(out)
}

/// 判別式が負の実の $2\times2\times2$ を 3 項に: 単純テンソルを 1 つ引いて、判別式を正にする
fn triple<F: Number>(f: &F, t: &[F::E]) -> Option<Vec<Simple<F::E>>> {
    let units = [[1, 0], [0, 1], [1, 1], [1, -1]].map(|v| v.map(|n| f.int(n)).to_vec());
    let mut found = None;
    for scale in [1, -1, 2, -2, 4, -4, 16, -16, 256, -256] {
        for n in 0..64 {
            let mut one: Simple<F::E> = [n / 16, n / 4 % 4, n % 4].iter().map(|k| units[*k].clone()).collect();
            one[0] = one[0].iter().map(|x| f.mul(x, &f.int(scale))).collect();
            let x = sum_of(f, &SHAPE, &[one.clone()]);
            let rest: Vec<F::E> = t.iter().zip(&x).map(|(a, b)| f.sub(a, b)).collect();
            if f.sign(&hyperdeterminant(f, &rest)) != Some(1) {
                continue;
            }
            let Some(mut two) = pair(f, &rest) else { continue };
            two.push(one);
            // 根号の無い分解があれば、そちらを
            let [p, ..] = form(f, &rest);
            if f.is_zero(&p) {
                return Some(two);
            }
            found = found.or(Some(two));
        }
        if found.is_some() {
            break;
        }
    }
    found
}
