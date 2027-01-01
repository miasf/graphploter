//! 11 本から 100 本までの軸を持つ空間（記録は `docs/record-many-axes.md`）。
//!
//! - 回転は、**使っている平面の角だけ**を持つ。[`Space::rotation`] は、[`DENSE`] 次元までは今までどおり組の順に全部並べ、
//!   それより上では 3 個ずつの `[i, j, 角, …]`（i < j。書いた順ではなく組の順）にする
//! - 射影は、画面の 3 行と奥行きの 1 行だけを、回転を後ろから掛けて作る（$n\times n$ の行列を作らない）
//! - 2 次式 $q(x)=0$ の影（隠れた座標をどう取ってもよいときに見える範囲）は、式から正確に求める（[`shadow_relation`]）

use fieldnum::trees::CollectTree as _;
use crate::equation::{coord_index, coord_name, Space, World};
use crate::mesh::ViewRow;
use crate::parser::{BinOp, Constant, Expr, Rel};
use std::collections::BTreeMap;

/// 回転角を組の順に全部並べる次元の上限
pub const DENSE: usize = 10;
/// 軸の数の上限（画面の `MOST_AXES` と同じ）
pub const MOST: usize = 100;

/// 回転角の並び（平たい `[i, j, 角, …]`）の長さが、次元に合っているか
pub fn rotation_fits(dims: usize, rotation: &[f64]) -> bool {
    if dims <= DENSE {
        let m = crate::equation::rot_dims(dims);
        return rotation.len() == m * (m - 1) / 2;
    }
    let whole = |v: f64| v >= 0.0 && v.fract() == 0.0 && v < dims as f64;
    rotation.len() % 3 == 0 && rotation.chunks_exact(3).all(|t| whole(t[0]) && whole(t[1]) && t[2].is_finite() && (t[0] < t[1] || t[2] == 0.0))
}

/// 0 でない回転（座標の組と角。掛ける順）
pub fn turns(space: &Space) -> Vec<(usize, usize, f64)> {
    if space.dims > DENSE {
        return space.rotation.chunks_exact(3).filter(|t| t[2] != 0.0).map(|t| (t[0] as usize, t[1] as usize, t[2])).collect();
    }
    let n = crate::equation::rot_dims(space.dims);
    let pairs = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j)));
    pairs.zip(&space.rotation).filter(|(_, a)| **a != 0.0).map(|((i, j), a)| (i, j, *a)).collect()
}

/// 回した後の座標の 1 次式 $w\cdot(c+R(p-c))$ を、元の点 p の 1 次式にする。$w^TR$ は、最後の回転から順に掛けて作る。
/// `turns` は座標の組と、角の正弦・余弦（掛ける順）
fn pulled(mut w: Vec<f64>, turns: &[(usize, usize, (f64, f64))], center: &[f64]) -> ViewRow {
    let at = |w: &[f64]| w.iter().zip(center).map(|(a, c)| if *a == 0.0 { 0.0 } else { a * c }).sum::<f64>();
    let before = at(&w);
    for &(i, j, (s, c)) in turns.iter().rev() {
        (w[i], w[j]) = (c * w[i] + s * w[j], c * w[j] - s * w[i]);
    }
    (before - at(&w), w)
}

/// 世界の見方の射影（[`DENSE`] より上の次元）。作るのは、画面の 3 行・奥行きの 1 行と、範囲のある座標の行だけ
pub fn world_view(space: &Space, w: &World) -> crate::mesh::View {
    let n = space.dims;
    let turns: Vec<_> = turns(space).into_iter().map(|(i, j, a)| (i, j, a.sin_cos())).collect();
    let unit = |k: usize| (0..n).map(|j| f64::from(u8::from(j == k))).collect::<Vec<_>>();
    let own = |k: usize| pulled(unit(k), &turns, &space.center);
    let turned = |a: usize| {
        let mut row = unit(a);
        if let Some(r) = w.turn.get(a).filter(|r| !r.is_empty()) {
            row.iter_mut().zip(r).for_each(|(v, x)| *v = *x);
        }
        pulled(row, &turns, &space.center)
    };
    let mut clip: Vec<_> = w.range.iter().take(n).enumerate().filter(|(_, (a, b))| a.is_finite() || b.is_finite()).map(|(k, &(a, b))| (own(k), a, b)).collect();
    let depth = turned(w.depth);
    if w.dist > 0.0 {
        clip.push((depth.clone(), f64::NEG_INFINITY, w.dist * (1.0 - 1.0001 * crate::mesh::NEAR)));
    }
    crate::mesh::View {
        rows: space.axes.map(turned),
        center: [0.0; 3],
        hidden: if w.dist > 0.0 { vec![(depth, 0.0)] } else { Vec::new() },
        dist: w.dist,
        clip,
        near: Vec::new(),
        region: crate::clip_region::placed(own, n, n),
        own: Some(space.axes.map(own)),
    }
}

/// 番号で書いた座標の名前 $x_{100}$（軸が多いときの説明の文に使う）
pub fn numbered_name(k: usize) -> String {
    format!("x{}", crate::numbered::subscript(k + 1))
}

// ---- 2 次式の図形の射影 ----

/// 座標の 2 次式 $\sum a_{ij}x_ix_j+\sum b_ix_i+c$（i ≤ j）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Quadratic {
    pub square: BTreeMap<(usize, usize), f64>,
    pub linear: BTreeMap<usize, f64>,
    pub constant: f64,
}

impl Quadratic {
    fn number(v: f64) -> Quadratic {
        Quadratic { constant: v, ..Default::default() }
    }
    fn fixed(&self) -> Option<f64> {
        (self.square.is_empty() && self.linear.is_empty()).then_some(self.constant)
    }
    fn scaled(mut self, k: f64) -> Quadratic {
        self.square.values_mut().chain(self.linear.values_mut()).for_each(|v| *v *= k);
        self.constant *= k;
        self.tidy()
    }
    fn plus(mut self, o: Quadratic) -> Quadratic {
        o.square.into_iter().for_each(|(k, v)| *self.square.entry(k).or_default() += v);
        o.linear.into_iter().for_each(|(k, v)| *self.linear.entry(k).or_default() += v);
        self.constant += o.constant;
        self.tidy()
    }
    fn tidy(mut self) -> Quadratic {
        self.square.retain(|_, v| *v != 0.0);
        self.linear.retain(|_, v| *v != 0.0);
        self
    }
    /// 積。3 次以上になるなら None
    fn times(self, o: Quadratic) -> Option<Quadratic> {
        match (self.fixed(), o.fixed()) {
            (Some(k), _) => return Some(o.scaled(k)),
            (_, Some(k)) => return Some(self.scaled(k)),
            _ if !self.square.is_empty() || !o.square.is_empty() => return None,
            _ => {}
        }
        let mut out = Quadratic { constant: self.constant * o.constant, ..Default::default() };
        for (&i, a) in &self.linear {
            *out.linear.entry(i).or_default() += a * o.constant;
            for (&j, b) in &o.linear {
                *out.square.entry((i.min(j), i.max(j))).or_default() += a * b;
            }
        }
        o.linear.iter().for_each(|(&j, b)| *out.linear.entry(j).or_default() += b * self.constant);
        Some(out.tidy())
    }
}

/// 式を座標の 2 次式として読む。`value` は座標でない文字の値。3 次以上・ほかの関数があれば None
pub fn quadratic(e: &Expr, value: &dyn Fn(&str) -> Option<f64>) -> Option<Quadratic> {
    Some(match e {
        Expr::Num(v) => Quadratic::number(*v),
        Expr::Const(Constant::Pi) => Quadratic::number(std::f64::consts::PI),
        Expr::Const(Constant::E) => Quadratic::number(std::f64::consts::E),
        // 同じ名前なら、値の決まった文字を先に見る（座標の名前のスライダーは作れない）
        Expr::Var(v) => match (value(v), coord_index(v)) {
            (Some(c), _) => Quadratic::number(c),
            (None, Some(k)) => Quadratic { linear: BTreeMap::from([(k, 1.0)]), ..Default::default() },
            _ => return None,
        },
        Expr::Neg(a) => quadratic(a, value)?.scaled(-1.0),
        Expr::Bin(op, a, b) => {
            let (a, b) = (quadratic(a, value)?, quadratic(b, value)?);
            match op {
                BinOp::Add => a.plus(b),
                BinOp::Sub => a.plus(b.scaled(-1.0)),
                BinOp::Mul => a.times(b)?,
                BinOp::Div => a.scaled(1.0 / b.fixed().filter(|v| *v != 0.0)?),
                BinOp::Pow => match (a.fixed(), b.fixed()?) {
                    (Some(x), p) => Quadratic::number(x.powf(p)),
                    (None, 0.0) => Quadratic::number(1.0),
                    (None, 1.0) => a,
                    (None, 2.0) => a.clone().times(a)?,
                    _ => return None,
                },
            }
        }
        _ => return None,
    })
}

/// 影の答え
#[derive(Debug, Clone, PartialEq)]
pub enum Shadow {
    /// 画面の 3 座標 y について $(y,1)^TC(y,1)\le0$（C は 4 × 4 の対称行列）
    Region([[f64; 4]; 4]),
    /// 同じ形の式で、閉じた楕円体
    Ellipsoid([[f64; 4]; 4]),
    /// どの点も入る
    Whole,
    /// どの点も入らない（図形が空）
    Empty,
}

type Dense = Vec<Vec<f64>>;

/// 正定値の対称行列のコレスキー分解。正定値と言えなければ None
fn cholesky(a: &Dense) -> Option<Dense> {
    let n = a.len();
    let top = (0..n).map(|i| a[i][i].abs()).fold(0.0, f64::max);
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let s = a[i][j] - (0..j).map(|k| l[i][k] * l[j][k]).sum::<f64>();
            if i == j {
                if s.is_nan() || s <= 1e-12 * top {
                    return None;
                }
                l[i][i] = s.sqrt();
            } else {
                l[i][j] = s / l[j][j];
            }
        }
    }
    Some(l)
}

/// $L^{-1}b$
fn forward(l: &Dense, b: &[f64]) -> Vec<f64> {
    let mut y: Vec<f64> = Vec::with_capacity(b.len());
    for (i, row) in l.iter().enumerate() {
        y.push((b[i] - row[..i].iter().zip(&y).map(|(a, v)| a * v).sum::<f64>()) / row[i]);
    }
    y
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// 4 × 4 の逆行列（掃き出し）
fn inverse4(m: [[f64; 4]; 4]) -> Option<[[f64; 4]; 4]> {
    let mut a = m;
    let mut b = [[0.0; 4]; 4];
    (0..4).for_each(|k| b[k][k] = 1.0);
    for c in 0..4 {
        let p = (c..4).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c] == 0.0 {
            return None;
        }
        a.swap(p, c);
        b.swap(p, c);
        let d = a[c][c];
        for k in 0..4 {
            a[c][k] /= d;
            b[c][k] /= d;
        }
        for r in (0..4).filter(|r| *r != c) {
            let f = a[r][c];
            for k in 0..4 {
                a[r][k] -= f * a[c][k];
                b[r][k] -= f * b[c][k];
            }
        }
    }
    Some(b)
}

/// 2 次式の関係 `q rel 0`（rel は = か ≤）の、画面の 3 座標への影。`view` は元の点から画面への写し方
/// （行の回転・世界の回転・透視）。隠れた座標には範囲を付けない（図形の全体の影）。決められない形は Err（理由）
pub fn shadow(q: &Quadratic, rel: Rel, view: &crate::mesh::View, dims: usize) -> Result<Shadow, String> {
    let deep = view.hidden.first().filter(|_| view.dist > 0.0).map(|(r, _)| r);
    // 式にも画面の 4 行にも出てこない座標は、どの値でも同じなので外す
    let shown = |k: usize| view.rows.iter().chain(deep).chain(&view.near).any(|r| r.1.get(k).is_some_and(|c| *c != 0.0));
    let squared: std::collections::BTreeSet<usize> = q.square.keys().flat_map(|&(i, j)| [i, j]).collect();
    let written = |k: usize| q.linear.contains_key(&k) || squared.contains(&k);
    let kept: Vec<usize> = (0..dims).filter(|&k| shown(k) || written(k)).collect();
    let n = kept.len();
    let place: BTreeMap<usize, usize> = kept.iter().enumerate().map(|(a, k)| (*k, a)).collect_tree();
    let (mut a, mut b) = (vec![vec![0.0; n]; n], vec![0.0; n]);
    for (&(i, j), v) in &q.square {
        let (Some(&i), Some(&j)) = (place.get(&i), place.get(&j)) else { return Err("式の座標が次元を超えています".into()) };
        a[i][j] += v / 2.0;
        a[j][i] += v / 2.0;
    }
    for (k, v) in &q.linear {
        b[*place.get(k).ok_or("式の座標が次元を超えています")?] = v / 2.0;
    }
    let row = |r: &ViewRow| -> Vec<f64> { kept.iter().map(|&k| r.1.get(k).copied().unwrap_or(0.0)).collect() };
    let mut c = q.constant;
    // 等式は −1 倍しても同じ
    let flip = |a: &mut Dense, b: &mut Vec<f64>, c: &mut f64| {
        a.iter_mut().flatten().chain(b.iter_mut()).for_each(|v| *v = -*v);
        *c = -*c;
    };
    let mut factor = cholesky(&a);
    if rel == Rel::Eq && factor.is_none() {
        let turned: Dense = a.iter().map(|r| r.iter().map(|v| -v).collect()).collect();
        factor = cholesky(&turned);
        if factor.is_some() {
            flip(&mut a, &mut b, &mut c);
        }
    }
    if let Some(l) = factor {
        // 楕円体 (x − m)ᵀA(x − m) ≤ ρ。写した先の双対の 2 次曲面 S − μμᵀ の逆が、影の境目
        let lb = forward(&l, &b);
        let rho = dot(&lb, &lb) - c;
        if rho < 0.0 {
            return Ok(Shadow::Empty);
        }
        let zero = (1.0, vec![0.0; dims]);
        let fourth = deep.map_or(zero, |r| (1.0 - r.0 / view.dist, r.1.iter().map(|v| -v / view.dist).collect()));
        let rows = [&view.rows[0], &view.rows[1], &view.rows[2], &fourth];
        let half = rows.map(|r| forward(&l, &row(r)));
        let mu: [f64; 4] = std::array::from_fn(|i| rows[i].0 - dot(&half[i], &lb));
        let s = |i: usize, j: usize| rho * dot(&half[i], &half[j]);
        // 2 段の透視は、段ごとの分母でも
        let behind = view.near.iter().any(|r| {
            let half = forward(&l, &row(r));
            r.0 - dot(&half, &lb) - (rho * dot(&half, &half)).sqrt() < 0.0
        });
        if deep.is_some() && (behind || mu[3] - s(3, 3).sqrt() < crate::mesh::NEAR) {
            return Err("図形が視点の手前にかかるので、透視の射影は出せません（透視を弱くするか、［座標を保つ］にしてください）".into());
        }
        if rho == 0.0 {
            return Err("図形が 1 点なので、射影も 1 点です".into());
        }
        let dual = std::array::from_fn(|i| std::array::from_fn(|j| s(i, j) - mu[i] * mu[j]));
        return inverse4(dual).map(Shadow::Ellipsoid).ok_or_else(|| "射影の境界を決められませんでした".into());
    }
    if deep.is_some() {
        return Err("有界でない 2 次式の図形の射影は、透視では出せません（［座標を保つ］にしてください）".into());
    }
    // 画面の 3 座標 v を止めた残りの方向 h（x = Pᵀ(v − c₀) + N h）で、q の最小を取る
    let p = view.rows.each_ref().map(row);
    let mut basis: Dense = p.to_vec();
    if (0..3).any(|i| (0..3).any(|j| (dot(&p[i], &p[j]) - f64::from(u8::from(i == j))).abs() > 1e-9)) {
        return Err("内部エラー: 画面の向きが直交していません".into());
    }
    for k in 0..n {
        let mut v = vec![0.0; n];
        v[k] = 1.0;
        for _ in 0..2 {
            for r in &basis {
                let d = dot(r, &v);
                if d != 0.0 {
                    v.iter_mut().zip(r).for_each(|(x, y)| *x -= d * y);
                }
            }
        }
        let long = dot(&v, &v).sqrt();
        if long > 1e-7 && basis.len() < n {
            basis.push(v.iter().map(|x| x / long).collect());
        }
    }
    let hidden = &basis[3..];
    let times = |v: &[f64]| -> Vec<f64> { a.iter().map(|r| dot(r, v)).collect() };
    let an: Dense = hidden.iter().map(|v| times(v)).collect();
    let ap: Dense = p.iter().map(|v| times(v)).collect();
    // q = [v,1]ᵀ G [v,1] + 2 hᵀ(K [v,1]) + hᵀ H h。x の定数分は −Pᵀc₀
    let base: Vec<f64> = (0..n).map(|k| -(0..3).map(|i| p[i][k] * view.rows[i].0).sum::<f64>()).collect();
    let abase = times(&base);
    let mut g = [[0.0; 4]; 4];
    for i in 0..3 {
        for j in 0..3 {
            g[i][j] = dot(&p[i], &ap[j]);
        }
        g[i][3] = dot(&p[i], &abase) + dot(&p[i], &b);
        g[3][i] = g[i][3];
    }
    g[3][3] = dot(&base, &abase) + 2.0 * dot(&b, &base) + c;
    let mut h: Dense = hidden.iter().map(|u| an.iter().map(|v| dot(u, v)).collect()).collect();
    let mut k: Vec<[f64; 4]> = hidden.iter().map(|u| [dot(u, &ap[0]), dot(u, &ap[1]), dot(u, &ap[2]), dot(u, &abase) + dot(u, &b)]).collect();
    // 式が使わない向き（H も K も 0）は、動かしても値が変わらない
    let size = a.iter().flatten().chain(&b).fold(0.0f64, |m, v| m.max(v.abs()));
    let live: Vec<usize> = (0..h.len()).filter(|&i| h[i].iter().chain(&k[i]).any(|v| v.abs() > 1e-12 * size)).collect();
    h = live.iter().map(|&i| live.iter().map(|&j| h[i][j]).collect()).collect();
    k = live.iter().map(|&i| k[i]).collect();
    if rel == Rel::Eq {
        let turned: Dense = h.iter().map(|r| r.iter().map(|v| -v).collect()).collect();
        if h.is_empty() {
            return Err("式が隠れた座標を使わないので、射影は断面と同じです".into());
        }
        if cholesky(&h).is_none() && cholesky(&turned).is_some() {
            h = turned;
            k.iter_mut().flatten().chain(g.iter_mut().flatten()).for_each(|v| *v = -*v);
        }
    }
    if let Some(l) = cholesky(&h) {
        let kl: Vec<Vec<f64>> = (0..4).map(|j| forward(&l, &k.iter().map(|r| r[j]).collect::<Vec<_>>())).collect();
        for i in 0..4 {
            for j in 0..4 {
                g[i][j] -= dot(&kl[i], &kl[j]);
            }
        }
        return Ok(Shadow::Region(g));
    }
    // 隠れた向きだけで、いくらでも小さくも大きくもなる: 値は途切れないので、どの点の上にも解がある
    let falls = (0..h.len()).any(|i| h[i][i] < -1e-9 * size);
    let rises = (0..h.len()).any(|i| h[i][i] > 1e-9 * size);
    if falls && (rises || rel != Rel::Eq) {
        return Ok(Shadow::Whole);
    }
    Err("この形の 2 次式の図形の射影は、まだ式から決められません".into())
}

/// 影の式 $(y,1)^TC(y,1)\le0$。変数は、画面に出している 3 つの座標の名前
fn region_expr(c: &[[f64; 4]; 4], axes: [usize; 3]) -> Expr {
    let size = c.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    let var = |k: usize| Expr::Var(coord_name(axes[k]));
    let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let mut terms: Vec<Expr> = Vec::new();
    for i in 0..4 {
        for j in i..4 {
            let v = if i == j { c[i][i] } else { c[i][j] + c[j][i] } / size;
            // 丸めの残りの項は書かない
            if v.abs() < 1e-14 {
                continue;
            }
            terms.push(match (i, j) {
                (3, 3) => Expr::Num(v),
                (i, 3) => bin(BinOp::Mul, Expr::Num(v), var(i)),
                (i, j) if i == j => bin(BinOp::Mul, Expr::Num(v), bin(BinOp::Pow, var(i), Expr::Num(2.0))),
                (i, j) => bin(BinOp::Mul, Expr::Num(v), bin(BinOp::Mul, var(i), var(j))),
            });
        }
    }
    terms.into_iter().reduce(|a, b| bin(BinOp::Add, a, b)).unwrap_or(Expr::Num(0.0))
}

/// 影で描く行の答え
pub(crate) enum Drawn {
    /// この不等式を、回転の無い空間で描く
    Relation(Expr),
    /// 左辺 = 0 の閉じた面（影の境目）
    Surface(Expr),
    /// 図は無く、この文だけ
    Text(String),
}

/// ⚙「2 次式を影で描く」のときの、等式 l = r・不等式 l ≤ r。今までどおり断面を描くなら None（わけは説明に足す）
pub(crate) fn shadow_relation(l: &Expr, rel: Rel, r: &Expr, params: &crate::eval::Params, space: &Space) -> Option<Drawn> {
    if space.dims <= 3 || !crate::views::settings().on("quadricShadow", false) {
        return None;
    }
    let value = |v: &str| params.get(v).filter(|c| c.im == 0.0 && coord_index(v).is_none()).map(|c| c.re);
    let side = |e: &Expr| quadratic(e, &value);
    let found = side(l).zip(side(r)).map(|(a, b)| a.plus(b.scaled(-1.0)));
    let Some(mut q) = found.filter(|q| !q.square.is_empty()) else {
        crate::expand::add_note("射影を式から決められるのは 2 次式だけなので、断面を描いています");
        return None;
    };
    let rel = match rel {
        Rel::Eq => Rel::Eq,
        Rel::Gt | Rel::Ge => {
            q = q.scaled(-1.0);
            Rel::Le
        }
        _ => Rel::Le,
    };
    match shadow(&q, rel, &space.view(0.0), space.dims) {
        // 閉じた影の、等式の行は、境目の面だけを描く（塗った立体より軽い）
        Ok(Shadow::Ellipsoid(c)) if rel == Rel::Eq => {
            crate::mesh::set_placed();
            crate::expand::add_note("2 次式の図形の射影の境界。内部の点もすべて射影に入る。隠れた座標のすべての値について、式から求めた");
            Some(Drawn::Surface(region_expr(&c, space.axes)))
        }
        Ok(Shadow::Region(c) | Shadow::Ellipsoid(c)) => {
            crate::mesh::set_placed();
            crate::expand::add_note("2 次式の図形の射影。隠れた座標のすべての値について、式から求めた");
            Some(Drawn::Relation(region_expr(&c, space.axes)))
        }
        Ok(Shadow::Whole) => Some(Drawn::Text("2 次式の図形の射影（どの点も入ります。塗っていません）".into())),
        Ok(Shadow::Empty) => Some(Drawn::Text("2 次式の図形の射影（図形が空なので、射影もありません）".into())),
        Err(why) => {
            crate::expand::add_note(&format!("{why}。断面を描いています"));
            None
        }
    }
}
