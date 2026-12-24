//! 小数のシュア分解 $A=QTQ^*$（文書 37 の LN4）。固有ベクトル（実の形では、共役な組の張る平面）を 1 つずつ外していく。
//!
//! 近似の道。最後に $QTQ^*$ を掛け戻して、合わなければ None（黙って違う答えを出さない）。

/// 複素数 (実部, 虚部)
type Z = (f64, f64);

fn add(a: Z, b: Z) -> Z {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: Z, b: Z) -> Z {
    (a.0 - b.0, a.1 - b.1)
}
fn mul(a: Z, b: Z) -> Z {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
fn conj(a: Z) -> Z {
    (a.0, -a.1)
}
fn abs(a: Z) -> f64 {
    a.0.hypot(a.1)
}
fn div(a: Z, b: Z) -> Z {
    let d = b.0 * b.0 + b.1 * b.1;
    let n = mul(a, conj(b));
    (n.0 / d, n.1 / d)
}
/// $x^*y$
fn inner(x: &[Z], y: &[Z]) -> Z {
    x.iter().zip(y).fold((0.0, 0.0), |s, (a, b)| add(s, mul(conj(*a), *b)))
}
fn norm(x: &[Z]) -> f64 {
    x.iter().map(|z| z.0 * z.0 + z.1 * z.1).sum::<f64>().sqrt()
}
fn times(n: usize, a: &[Z], b: &[Z]) -> Vec<Z> {
    (0..n * n).map(|k| (0..n).fold((0.0, 0.0), |s, l| add(s, mul(a[k / n * n + l], b[l * n + k % n])))).collect()
}
fn star(n: usize, a: &[Z]) -> Vec<Z> {
    (0..n * n).map(|k| conj(a[k % n * n + k / n])).collect()
}
fn unit(n: usize) -> Vec<Z> {
    (0..n * n).map(|k| if k / n == k % n { (1.0, 0.0) } else { (0.0, 0.0) }).collect()
}

/// シュア分解の答え（行の順）
pub struct Schur {
    pub q: Vec<Z>,
    pub t: Vec<Z>,
}

/// $(B-\lambda I)x=b$ を、枢軸を選んで解く（0 に近い枢軸は小さい数に置き換える。逆反復に使う）
fn solve(n: usize, b: &[Z], lambda: Z, rhs: &[Z], small: f64) -> Vec<Z> {
    let mut m = b.to_vec();
    let mut x = rhs.to_vec();
    for i in 0..n {
        m[i * n + i] = sub(m[i * n + i], lambda);
    }
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| abs(m[i * n + c]).total_cmp(&abs(m[j * n + c]))).unwrap_or(c);
        for j in 0..n {
            m.swap(p * n + j, c * n + j);
        }
        x.swap(p, c);
        if abs(m[c * n + c]) < small {
            m[c * n + c] = (small, 0.0);
        }
        for i in c + 1..n {
            let f = div(m[i * n + c], m[c * n + c]);
            for j in c..n {
                m[i * n + j] = sub(m[i * n + j], mul(f, m[c * n + j]));
            }
            x[i] = sub(x[i], mul(f, x[c]));
        }
    }
    for i in (0..n).rev() {
        for j in i + 1..n {
            x[i] = sub(x[i], mul(m[i * n + j], x[j]));
        }
        x[i] = div(x[i], m[i * n + i]);
    }
    x
}

/// 固有値 λ の固有ベクトル（長さ 1）。$M=B-\lambda I$ の最小の特異値のベクトルとして、$(M^*M)^{-1}$ をくり返し掛けて求める
/// （固有ベクトルの足りない行列では、$M^{-1}$ だけのくり返しは丸めの平方根・立方根の分だけずれる）
fn eigenvector(n: usize, b: &[Z], lambda: Z, size: f64) -> Vec<Z> {
    let other = star(n, b);
    // 決まった初めのベクトル（どの座標の向きにも偏らない）
    let mut x: Vec<Z> = (0..n).map(|k| (1.0 + 0.37 * k as f64, if lambda.1 == 0.0 { 0.0 } else { 0.21 * k as f64 })).collect();
    for _ in 0..4 {
        let y = solve(n, &other, conj(lambda), &x, f64::EPSILON * size);
        x = solve(n, b, lambda, &y, f64::EPSILON * size);
        let s = norm(&x);
        x.iter_mut().for_each(|z| *z = (z.0 / s, z.1 / s));
    }
    x
}

/// `first`（独立なベクトル）の直交化から始まる、正規直交の並び
fn complete(n: usize, first: &[Vec<Z>]) -> Option<Vec<Vec<Z>>> {
    let mut out: Vec<Vec<Z>> = Vec::new();
    let units = (0..n).map(|j| (0..n).map(|i| if i == j { (1.0, 0.0) } else { (0.0, 0.0) }).collect::<Vec<Z>>());
    for (k, mut w) in first.iter().cloned().chain(units).enumerate() {
        let before = norm(&w);
        for _ in 0..2 {
            for u in &out {
                let c = inner(u, &w);
                w.iter_mut().zip(u).for_each(|(x, y)| *x = sub(*x, mul(c, *y)));
            }
        }
        let s = norm(&w);
        let given = k < first.len();
        if given && s < 1e-8 * before {
            return None;
        }
        // 座標の向きは順に取り、ほとんど残らなかったものは飛ばす（まだ n 本無ければ、残りが 1/√n 以上の向きが必ずある）
        if out.len() < n && (given || s > 0.5 / (n as f64).sqrt()) {
            w.iter_mut().for_each(|z| *z = (z.0 / s, z.1 / s));
            out.push(w);
        }
    }
    (out.len() == n).then_some(out)
}

/// 固有値の並ぶ順: 実数を小さい順に、続けて実数でないもの（虚部が正のものから）
fn order(x: &Z, y: &Z) -> std::cmp::Ordering {
    (y.1 == 0.0).cmp(&(x.1 == 0.0)).then(x.0.total_cmp(&y.0)).then(y.1.total_cmp(&x.1))
}

/// シュア分解。`real` なら実の形（A の成分は実数。T は対角に 1 次と、共役な固有値の 2 次のブロックが並ぶ）、そうでなければ T は上三角。
/// `known` は分かっている固有値の全部（重複度の分だけ並べる。重なった固有値を、丸めで割れたものと取り違えないため）
pub fn schur(n: usize, a: &[Z], real: bool, known: Option<&[Z]>) -> Option<Schur> {
    if a.iter().any(|z| !(z.0.is_finite() && z.1.is_finite())) || real && a.iter().any(|z| z.1 != 0.0) {
        return None;
    }
    let size = a.iter().fold(0.0f64, |s, z| s.max(abs(*z)));
    let near = 1e-7 * size;
    let mut left = known.map(<[Z]>::to_vec);
    if let Some(l) = &mut left {
        l.sort_by(order);
    }
    let mut t = a.to_vec();
    let mut q = unit(n);
    let mut at = 0;
    while at + 1 < n && size > 0.0 {
        let m = n - at;
        let b: Vec<Z> = (0..m * m).map(|k| t[(at + k / m) * n + at + k % m]).collect();
        let lambda = match &mut left {
            Some(l) if !l.is_empty() => l.remove(0),
            _ => {
                let mut ev = crate::matrices::eigenvalues(m, &b)?;
                if real {
                    // 実数に近い固有値は実数とみなす
                    ev.iter_mut().for_each(|z| if z.1.abs() < near { z.1 = 0.0 });
                }
                ev.sort_by(order);
                *ev.first()?
            }
        };
        let pair = real && lambda.1 != 0.0;
        if pair {
            if let Some(l) = &mut left {
                // 共役の相手
                let k = (0..l.len()).min_by(|&i, &j| abs(sub(l[i], conj(lambda))).total_cmp(&abs(sub(l[j], conj(lambda)))))?;
                l.remove(k);
            }
            if m == 2 {
                break;
            }
        }
        let step = if pair { 2 } else { 1 };
        let v = eigenvector(m, &b, lambda, size);
        let first = if pair { vec![v.iter().map(|z| (z.0, 0.0)).collect(), v.iter().map(|z| (z.1, 0.0)).collect()] } else { vec![v] };
        let basis = complete(m, &first)?;
        // Q と T に掛ける、右下だけの直交行列
        let mut w = unit(n);
        for (j, u) in basis.iter().enumerate() {
            for (i, z) in u.iter().enumerate() {
                w[(at + i) * n + at + j] = *z;
            }
        }
        t = times(n, &star(n, &w), &times(n, &t, &w));
        q = times(n, &q, &w);
        for i in at + step..n {
            for j in at..at + step {
                if abs(t[i * n + j]) > near {
                    return None;
                }
                t[i * n + j] = (0.0, 0.0);
            }
        }
        at += step;
    }
    // 掛け戻して確かめる
    let back = times(n, &q, &times(n, &t, &star(n, &q)));
    let ok = back.iter().zip(a).all(|(x, y)| abs(sub(*x, *y)) <= 1e-9 * size.max(f64::MIN_POSITIVE)) && times(n, &star(n, &q), &q).iter().zip(unit(n)).all(|(x, y)| abs(sub(*x, y)) < 1e-10);
    ok.then_some(Schur { q, t })
}
