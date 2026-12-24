//! IFS（反復関数系。写像の並びの点群。文書 3 `docs/plan-fractal-hyperbolic.md` の I1）。
//!
//! 図形を縮める写像を何個か決め、点に写像を次々に当てると、点がある図形（写像の組の「引き寄せる集合」）の上に集まる。
//! 書き方は、写像を関数で定義して（`f(x, y) = (x/2, y/2)` など。D5）
//!
//! - `@ifs(f, g, h)`: カオス・ゲームの点群（写像を重みに比例した確率で選んでは当てる。点の数は ⚙。既定 10 万。上限は置かない:
//!   利用者が決めた数を減らさず、入れる場所が取れなければ誤りにする（画面は前の数に戻して理由を出す。2026-12-11 に利用者が決めた）
//! - `@ifs(f, g, h, n)`: 深さ $n$ の点（始点の 1 点に、全部の写像を $n$ 回当てた $m^n$ 個。$m$ は写像の数）
//!
//! 写像は引数 1〜3 個で、値も同じ数の組（1 次元は数）。1 次元の点は横の座標に置く。
//! 数の爆発（6 章）に備えて、深さ $n$ の点の数 $m^n$ を作る前に数え、上限を超えたら作らずに誤りにする。

use crate::eval::{Params, Program};
use crate::parser::{parse_with, Expr};
use num_complex::Complex64 as C;
use std::cell::Cell;

/// カオス・ゲームの点の数の既定
pub const DEFAULT_POINTS: usize = 100_000;
/// 深さ $n$ の点の数 $m^n$ の上限
pub const MAX_LEVEL_POINTS: usize = 1_000_000;
/// 深さ $n$ の上限（写像が 1 個なら $m^n = 1$ で数は増えないが、回数で固まらないように）
pub const MAX_DEPTH: u32 = 64;
/// 始点: 原点から 1 つ目の写像を当てる回数（不動点の近くへ）
const START_STEPS: usize = 50;
/// カオス・ゲームの初めに捨てる点の数
const WARMUP: usize = 100;
/// カオス・ゲームを並べて進める鎖の数（1 本の鎖で引き込んだ点から分かれる。写像ごとにまとめて計算するため）
const CHAINS: usize = 1024;
/// 写像を選ぶ確率の最小（行列式の小さい写像も選ばれるように）
const MIN_WEIGHT: f64 = 0.01;
/// 座標の大きさの上限（これより大きい点は「飛んでいった」とみなして除く。縮まない写像の始点も誤りにする）
const MAX_COORD: f64 = 1e12;
/// カオス・ゲームの乱数の種（同じ式なら同じ絵）
pub const SEED: u64 = 0x1F5_5EED;

const COORDS: [&str; 3] = ["x", "y", "z"];
const USAGE: &str = "IFS は ifs(f, g, h)（カオス・ゲーム）か ifs(f, g, h, n)（深さ n）の形で、写像を定義した関数の名前で書いてください";
const TOO_MANY: &str = "IFS の点が多すぎます（深さ n を小さく）";

thread_local! {
    /// 次の行のカオス・ゲームの点の数（[`set_points`]。0 なら既定）
    static POINTS: Cell<usize> = const { Cell::new(0) };
    /// 最後に描いた行の写像の並び（相似次元を測るため。I4 の [`take_last`]）
    static LAST: std::cell::RefCell<Option<Ifs>> = const { std::cell::RefCell::new(None) };
    /// 最後に描いた行の点ごとの色の位置（文書 3 の F8。[`take_shades`]）
    static SHADES: std::cell::RefCell<Vec<f32>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 最後に描いた `@ifs` の行の、点ごとの色の位置（0〜1。点の並びと同じ順。文書 3 の F8）を取り出す。
/// 写像の番号の並びで決める: 写像 $k$（$m$ 個の中）を当てるたびに $s \leftarrow \frac{1}{2}\left(s + \frac{k}{m-1}\right)$
/// （最後に当てた写像ほど重い。$m = 1$ なら 0）。`plot` が、コンパイルの前に空にする
pub fn take_shades() -> Vec<f32> {
    SHADES.with(|s| std::mem::take(&mut *s.borrow_mut()))
}

/// 色の位置を 1 回進める（[`take_shades`] の式）
fn shade_step(s: f64, k: usize, m: usize) -> f64 {
    if m > 1 {
        0.5 * (s + k as f64 / (m - 1) as f64)
    } else {
        0.0
    }
}

/// 最後に描いた `@ifs` の行の写像の並びを取り出す（`plot` が、コンパイルの前に空にし、後で相似次元に使う。文書 3 の I4）
pub fn take_last() -> Option<Ifs> {
    LAST.with(|l| l.borrow_mut().take())
}

/// カオス・ゲームの点の数を決める（`lib.rs` の `ifs_style` が `plot` の前に呼ぶ。0 なら既定の 10 万。上限は置かない）
pub fn set_points(n: usize) {
    POINTS.with(|p| p.set(n));
}

/// 入れる場所が取れないときの誤りの文（画面はこの文を見て点の数を前の値に戻す）
pub const NO_ROOM: &str = "IFS の点を入れる場所が取れません";

/// 今のカオス・ゲームの点の数
pub fn points() -> usize {
    match POINTS.with(Cell::get) {
        0 => DEFAULT_POINTS,
        n => n,
    }
}

/// 写像の並び。`maps[k][j]` は k 番目の写像の j 成分（変数は `x, y, z` の先頭 `dim` 個）
#[derive(Debug, Clone)]
pub struct Ifs {
    pub maps: Vec<Vec<Program>>,
    pub dim: usize,
}

/// 点の並び（成分ごとの列。`cols[j][i]` は i 番目の点の j 成分）
type Cols = Vec<Vec<f64>>;

impl Ifs {
    /// 写像の数
    pub fn len(&self) -> usize {
        self.maps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.maps.is_empty()
    }

    /// k 番目の写像を、点の列 `cols` の全部に当てる
    fn apply(&self, k: usize, cols: &[Vec<f64>]) -> Cols {
        let n = cols.first().map_or(0, Vec::len);
        let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        self.maps[k]
            .iter()
            .map(|p| {
                let mut out = vec![0.0; n];
                p.eval_batch_real(&inputs, &mut out);
                out
            })
            .collect()
    }

    /// k 番目の写像を 1 点に当てる
    fn apply1(&self, k: usize, p: &[f64]) -> Vec<f64> {
        let cols: Cols = p.iter().map(|&v| vec![v]).collect();
        self.apply(k, &cols).into_iter().map(|c| c[0]).collect()
    }

    /// k 番目の写像のヤコビ行列（点 `p` での中心差分。`j[a][b]` = ∂成分 a / ∂変数 b）
    fn jacobian(&self, k: usize, p: &[f64]) -> Vec<Vec<f64>> {
        let d = self.dim;
        let h = 1e-5;
        // 2d 個の点（変数 b を ±h ずらした点）をまとめて計算する
        let mut cols: Cols = vec![Vec::with_capacity(2 * d); d];
        for b in 0..d {
            for s in [h, -h] {
                for (a, col) in cols.iter_mut().enumerate() {
                    col.push(p[a] + if a == b { s } else { 0.0 });
                }
            }
        }
        let f = self.apply(k, &cols);
        (0..d).map(|a| (0..d).map(|b| (f[a][2 * b] - f[a][2 * b + 1]) / (2.0 * h)).collect()).collect()
    }

    /// ヤコビ行列を調べる点（原点と、座標の向きの単位の点。2 次元なら原点・(1, 0)・(0, 1)）
    fn probe_points(&self) -> Vec<Vec<f64>> {
        let d = self.dim;
        let mut pts = vec![vec![0.0; d]];
        for b in 0..d {
            let mut e = vec![0.0; d];
            e[b] = 1.0;
            pts.push(e);
        }
        pts
    }

    /// 写像を選ぶ確率（ヤコビ行列式の絶対値の、[`Ifs::probe_points`] での平均に比例。最小 1%）
    pub fn weights(&self) -> Vec<f64> {
        let m = self.len();
        let raw: Vec<f64> = (0..m)
            .map(|k| {
                let ds: Vec<f64> = self.probe_points().iter().map(|p| det(&self.jacobian(k, p)).abs()).filter(|v| v.is_finite()).collect();
                if ds.is_empty() { f64::NAN } else { ds.iter().sum::<f64>() / ds.len() as f64 }
            })
            .collect();
        let finite: Vec<f64> = raw.iter().copied().filter(|v| v.is_finite()).collect();
        let total: f64 = finite.iter().sum();
        let mut w: Vec<f64> = raw
            .iter()
            .map(|&v| if total > 0.0 && v.is_finite() { v / total } else { 1.0 / m as f64 })
            .map(|v| v.max(MIN_WEIGHT))
            .collect();
        let s: f64 = w.iter().sum();
        for v in &mut w {
            *v /= s;
        }
        w
    }

    /// 始点（原点から 1 つ目の写像を 50 回当てた点。縮小写像なら不動点の近く）
    pub fn start(&self) -> Result<Vec<f64>, String> {
        let mut p = vec![0.0; self.dim];
        for _ in 0..START_STEPS {
            p = self.apply1(0, &p);
        }
        if p.iter().all(|v| v.abs() <= MAX_COORD) {
            Ok(p)
        } else {
            Err("IFS の始点が求まりません（原点から 1 つ目の写像をくり返し当てると、値が飛んでいくか定義されません。縮める写像にしてください）".into())
        }
    }
}

/// 正方行列（1〜3 次）の行列式
fn det(j: &[Vec<f64>]) -> f64 {
    match j.len() {
        1 => j[0][0],
        2 => j[0][0] * j[1][1] - j[0][1] * j[1][0],
        3 => {
            j[0][0] * (j[1][1] * j[2][2] - j[1][2] * j[2][1]) - j[0][1] * (j[1][0] * j[2][2] - j[1][2] * j[2][0])
                + j[0][2] * (j[1][0] * j[2][1] - j[1][1] * j[2][0])
        }
        _ => f64::NAN,
    }
}

/// 乱数（splitmix64。種を決めれば同じ列）
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }

    /// 累積の確率 `cum`（最後は 1）から 1 つ選ぶ
    fn pick(&mut self, cum: &[f64]) -> usize {
        let u = self.next();
        cum.iter().position(|&c| u < c).unwrap_or(cum.len() - 1)
    }
}

/// 点を `[x, y, z]` にする（1 次元は横の座標に置く）
fn point3(p: &[f64]) -> [f64; 3] {
    [p[0], p.get(1).copied().unwrap_or(0.0), p.get(2).copied().unwrap_or(0.0)]
}

/// カオス・ゲームの点群（`points` 個。値の決まらない点・飛んだ点（座標が $10^{12}$ を超える点）は除く）。
/// 始点（[`Ifs::start`]）から 1 本の鎖で 100 点を捨てて引き寄せる集合の上に入り、続く点から 1024 本の鎖に分かれて、
/// 1 回ごとに鎖ごとの写像を選び、同じ写像を選んだ鎖をまとめて計算する。乱数の種 `seed` が同じなら、点の列もビットまで同じ
pub fn chaos_game(ifs: &Ifs, points: usize, seed: u64) -> Result<Vec<[f64; 3]>, String> {
    chaos_game_shaded(ifs, points, seed).map(|(p, _)| p)
}

/// [`chaos_game`] と同じ点と、点ごとの色の位置（[`take_shades`] の式。文書 3 の F8）
pub fn chaos_game_shaded(ifs: &Ifs, points: usize, seed: u64) -> Result<(Vec<[f64; 3]>, Vec<f32>), String> {
    let m = ifs.len();
    let mut cum = ifs.weights();
    for k in 1..m {
        cum[k] += cum[k - 1];
    }
    cum[m - 1] = 1.0;
    let mut rng = Rng(seed);
    let mut p = ifs.start()?;
    let mut s = 0.5;
    for _ in 0..WARMUP {
        let k = rng.pick(&cum);
        p = ifs.apply1(k, &p);
        s = shade_step(s, k, m);
    }
    // 点の数は減らさない。入れる場所（点 24 バイト・色 4 バイト）が取れなければ誤り
    let mut out: Vec<[f64; 3]> = Vec::new();
    let mut shade: Vec<f32> = Vec::new();
    if out.try_reserve_exact(points).is_err() || shade.try_reserve_exact(points).is_err() {
        let mb = points as f64 * 28.0 / 1e6;
        return Err(format!("{NO_ROOM}（{points} 点 = {mb:.0} MB）"));
    }
    // 1 本の鎖で、鎖の数だけの点を作る（どれも引き寄せる集合の上）
    let chains = CHAINS.min(points);
    let mut cols: Cols = vec![Vec::with_capacity(chains); ifs.dim];
    let mut ss: Vec<f64> = Vec::with_capacity(chains);
    for _ in 0..chains {
        let k = rng.pick(&cum);
        p = ifs.apply1(k, &p);
        s = shade_step(s, k, m);
        ss.push(s);
        shade.push(s as f32);
        out.push(point3(&p));
        for (col, &v) in cols.iter_mut().zip(&p) {
            col.push(v);
        }
    }
    // 鎖を並べて進める
    while out.len() < points {
        let choice: Vec<usize> = (0..chains).map(|_| rng.pick(&cum)).collect();
        for (s, &k) in ss.iter_mut().zip(&choice) {
            *s = shade_step(*s, k, m);
        }
        for k in 0..m {
            let idx: Vec<usize> = (0..chains).filter(|&i| choice[i] == k).collect();
            if idx.is_empty() {
                continue;
            }
            let sub: Cols = cols.iter().map(|col| idx.iter().map(|&i| col[i]).collect()).collect();
            let img = ifs.apply(k, &sub);
            for (col, new) in cols.iter_mut().zip(&img) {
                for (&i, &v) in idx.iter().zip(new) {
                    col[i] = v;
                }
            }
        }
        let take = chains.min(points - out.len());
        out.extend((0..take).map(|i| point3(&cols.iter().map(|c| c[i]).collect::<Vec<_>>())));
        shade.extend(ss[..take].iter().map(|&s| s as f32));
    }
    keep_near(out, shade)
}

/// 飛んだ点・値の決まらない点を、色の位置と一緒に除く（残らなければ誤り）
fn keep_near(out: Vec<[f64; 3]>, shade: Vec<f32>) -> Result<(Vec<[f64; 3]>, Vec<f32>), String> {
    let (out, shade): (Vec<_>, Vec<_>) = out.into_iter().zip(shade).filter(|(p, _)| p.iter().all(|v| v.abs() <= MAX_COORD)).unzip();
    if out.is_empty() {
        return Err("IFS の点が求まりません（写像の値が飛んでいくか、定義されません）".into());
    }
    Ok((out, shade))
}

/// 深さ $n$ の点（始点の 1 点に、全部の写像を $n$ 回当てた $m^n$ 個。並びは写像の番号の順）。$m^n$ が上限を超えるなら、作る前に誤り
pub fn level_points(ifs: &Ifs, n: u32) -> Result<Vec<[f64; 3]>, String> {
    level_points_shaded(ifs, n).map(|(p, _)| p)
}

/// [`level_points`] と同じ点と、点ごとの色の位置（[`take_shades`] の式。文書 3 の F8）
pub fn level_points_shaded(ifs: &Ifs, n: u32) -> Result<(Vec<[f64; 3]>, Vec<f32>), String> {
    let m = ifs.len();
    let count = u32::try_from(m).ok().and_then(|m| (m as usize).checked_pow(n)).filter(|&c| c <= MAX_LEVEL_POINTS);
    if count.is_none() {
        return Err(TOO_MANY.into());
    }
    let mut cols: Cols = ifs.start()?.into_iter().map(|v| vec![v]).collect();
    let mut ss: Vec<f64> = vec![0.5];
    for _ in 0..n {
        let mut next: Cols = vec![Vec::with_capacity(cols[0].len() * m); ifs.dim];
        let mut nss: Vec<f64> = Vec::with_capacity(ss.len() * m);
        for k in 0..m {
            for (col, img) in next.iter_mut().zip(ifs.apply(k, &cols)) {
                col.extend(img);
            }
            nss.extend(ss.iter().map(|&s| shade_step(s, k, m)));
        }
        cols = next;
        ss = nss;
    }
    let out: Vec<[f64; 3]> = (0..cols[0].len()).map(|i| point3(&cols.iter().map(|c| c[i]).collect::<Vec<_>>())).collect();
    keep_near(out, ss.into_iter().map(|s| s as f32).collect())
}

/// 全部の写像が相似変換（ヤコビ行列が「定数 × 回転・鏡映」と $10^{-9}$ で一致し、原点と座標の向きの単位の点で同じ）なら、
/// その縮小率 $r_i$ の並び（相似次元の材料。I4 の `boxdim::moran` に渡す）。1 つでも違えば None
pub fn similarity_ratios(ifs: &Ifs) -> Option<Vec<f64>> {
    let d = ifs.dim;
    (0..ifs.len())
        .map(|k| {
            let js: Vec<Vec<Vec<f64>>> = ifs.probe_points().iter().map(|p| ifs.jacobian(k, p)).collect();
            let j0 = &js[0];
            // どの点でも同じ行列
            let same = js.iter().all(|j| j.iter().flatten().zip(j0.iter().flatten()).all(|(a, b)| (a - b).abs() <= 1e-9));
            // JᵀJ = r² I
            let jtj = |a: usize, b: usize| (0..d).map(|c| j0[c][a] * j0[c][b]).sum::<f64>();
            let r2 = (0..d).map(|a| jtj(a, a)).sum::<f64>() / d as f64;
            let conformal = (0..d).all(|a| (0..d).all(|b| (jtj(a, b) - if a == b { r2 } else { 0.0 }).abs() <= 1e-9 * r2.max(1.0)));
            // 1 次式（どの点でも同じ行列）と分かったので、縮小率は差分の刻みの丸めを含まない単位の差 f(e_b) − f(0) から求める
            // （中心差分のままだと 10⁻¹² ほどずれ、相似次元を 10⁻¹² で確かめられないため。I4）
            (same && conformal && r2.is_finite()).then(|| {
                let o = ifs.apply1(k, &vec![0.0; d]);
                let unit = (0..d)
                    .map(|b| {
                        let mut e = vec![0.0; d];
                        e[b] = 1.0;
                        ifs.apply1(k, &e).iter().zip(&o).map(|(a, c)| (a - c).powi(2)).sum::<f64>()
                    })
                    .sum::<f64>()
                    / d as f64;
                if unit.is_finite() { unit.sqrt() } else { r2.sqrt() }
            })
        })
        .collect()
}

/// 数とパラメータだけの式の値（実数）
fn number(e: &Expr, params: &Params, what: &str) -> Result<f64, String> {
    let p = Program::compile_with(&crate::expand::expand(e, params)?, &[], params).map_err(|err| crate::eval::param_error(err, || format!("IFS の{what}は、数とパラメータだけで書いてください")))?;
    crate::expand::note_params(p.used_params());
    let mut o = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut o);
    if o[0].im.abs() > 1e-12 || !o[0].re.is_finite() {
        return Err(format!("IFS の{what}は実数にしてください"));
    }
    Ok(o[0].re)
}

/// 定義した関数 `name` を写像にする（成分ごとの命令列と、引数の数）
fn map_of(name: &str, params: &Params) -> Result<(Vec<Program>, usize), String> {
    let arity = crate::expand::function_arity(name).ok_or_else(|| format!("IFS の写像 {name} が関数として定義されていません（{name}(x, y) = (x/2, y/2) のように定義してください）"))?;
    if !(1..=3).contains(&arity) {
        return Err(format!("IFS の写像 {name} の引数は 1〜3 個にしてください（{arity} 個あります）"));
    }
    let vars = &COORDS[..arity];
    let call = Expr::Apply { name: name.to_string(), primes: 0, args: vars.iter().map(|v| Expr::Var(v.to_string())).collect() };
    let parts = match crate::expand::expand(&call, params)? {
        Expr::Tuple(items) => items,
        e => vec![e],
    };
    if parts.len() != arity {
        return Err(format!("IFS の写像 {name} の値は、引数と同じ {arity} 個の組にしてください（値が {} 個です）", parts.len()));
    }
    let progs = parts
        .iter()
        .map(|e| Program::compile_with(e, vars, params))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("IFS の写像 {name}: {e}"))?;
    for p in &progs {
        crate::expand::note_params(p.used_params());
    }
    Ok((progs, arity))
}

/// 行 `@ifs(f, g, h)`・`@ifs(f, g, h, n)` の写像の並びと深さ（カオス・ゲームなら None）
pub fn ifs_of_line(source: &str, params: &Params) -> Result<(Ifs, Option<u32>), String> {
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(USAGE.into()) };
    if op != "ifs" || args.is_empty() {
        return Err(USAGE.into());
    }
    let is_map = |e: &Expr| matches!(e, Expr::Var(v) if crate::expand::function_arity(v).is_some());
    // 最後の引数が関数の名前でなければ深さ n。決まっていない名前は、深さのスライダーか、定義していない写像
    // （画面は「変数 'n' はここでは使えません」でスライダーを足すボタンを出す）
    let (maps, depth) = match args.split_last() {
        Some((last, rest)) if !is_map(last) => match last {
            Expr::Var(v) if !params.contains_key(v.as_str()) => {
                return Err(format!("変数 '{v}' はここでは使えません（IFS の深さ n ならスライダーに、写像なら {v}(x, y) = (x/2, y/2) のように定義してください）"));
            }
            _ => (rest, Some(last)),
        },
        _ => (args.as_slice(), None),
    };
    if maps.is_empty() {
        return Err(USAGE.into());
    }
    let mut progs = Vec::with_capacity(maps.len());
    let mut dim = None;
    for e in maps {
        let Expr::Var(name) = e else { return Err(USAGE.into()) };
        let (p, d) = map_of(name, params)?;
        match dim {
            None => dim = Some(d),
            Some(d0) if d0 != d => return Err(format!("IFS の写像の引数の数がそろっていません（{d0} 個と {d} 個）")),
            _ => {}
        }
        progs.push(p);
    }
    let depth = match depth {
        None => None,
        Some(e) => {
            let n = number(e, params, "深さ n")?;
            if (n - n.round()).abs() > 1e-9 || n.round() < 0.0 || n.round() > f64::from(MAX_DEPTH) {
                return Err(format!("IFS の深さ n は 0〜{MAX_DEPTH} の整数にしてください"));
            }
            Some(n.round() as u32)
        }
    };
    Ok((Ifs { maps: progs, dim: dim.unwrap_or(2) }, depth))
}

/// 行 `@ifs(…)` を点群（`Plot::Points { line: false }`）にする
pub(crate) fn ifs_line(source: &str, params: &Params) -> Result<crate::equation::Plot, String> {
    let (ifs, depth) = ifs_of_line(source, params)?;
    let ((points, shades), how) = match depth {
        Some(n) => {
            let pts = level_points_shaded(&ifs, n)?;
            let c = pts.0.len();
            (pts, format!("深さ {n}・{c} 点"))
        }
        None => {
            let pts = chaos_game_shaded(&ifs, points(), SEED)?;
            let c = pts.0.len();
            (pts, format!("カオス・ゲーム {c} 点"))
        }
    };
    SHADES.with(|s| *s.borrow_mut() = shades);
    let dim = if ifs.dim == 2 { String::new() } else { format!("{} 次元・", ifs.dim) };
    crate::expand::set_kind(format!("IFS（{dim}写像 {} 個・{how}）", ifs.len()));
    LAST.with(|l| *l.borrow_mut() = Some(ifs));
    Ok(crate::equation::Plot::Points { points, line: false, sequence: None })
}
