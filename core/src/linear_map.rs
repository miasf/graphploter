//! 線形写像の図の数値の土台（文書 14 `docs/plan-linear-maps.md` の LX0）。
//!
//! 行列の式から「鍵の行列」（$3 \times 3$ にそろえた行列。2.2）を作り、図と文に要る数
//! （行列式・階数・種類の名前・固有値と固有ベクトル・特異値分解・核と像・途中で潰れる $s$）を 1 か所で求める。
//! 図（部品）と記法 `\vec{x}\mapsto A\vec{x}` は LX1、合成の段への分け方は LX7、回転として動かす道は LX9、
//! $3 \times 3$ と正方でない $3 \times 2$・$2 \times 3$ の部品と文は LX6

use crate::equation::{coord_name, det_text, equation_text, format_number, matrix_label, nice_vector, rank_note, vector_text};
use crate::eval::Params;
use crate::linalg::{orthonormalize, Matrix, RankHow, Svd};
use crate::parser::{BinOp, Expr};

/// 鍵の行列（$3 \times 3$ を行ごと）。$2 \times 2$ の $A$ は左上に入れ、右下は 1（$z$ はそのまま）。
/// 正方でない行列（LX6）は足りない所を 0 で埋める
pub type Key = [f64; 9];

/// 単位行列の鍵（$K_0$）
pub const IDENTITY: Key = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// 線形写像の行の行列（段に分けたもの）
#[derive(Debug, Clone, PartialEq)]
pub struct LinearMap {
    /// 元の行列の大きさ（2 か 3）
    pub rows: usize,
    pub cols: usize,
    /// 写す順（右の因子から）。段が 1 つなら 1 個
    pub factors: Vec<Matrix>,
    /// $K_1, \dots, K_k$（$K_j = M_j \cdots M_1$。$K_0 = I$ は入れない）
    pub keys: Vec<Key>,
    /// 段ごとの「回転として」の数（D2・LX9 の `turns_of`。det ≤ 0 の段・正方でない段は None）
    pub turns: Vec<Option<Turn>>,
    /// 説明に出す名前（「A」「A B」）
    pub label: String,
    /// 積・べきを因子に分けたときの因子の名前（写す順。「B」「A」。LX7）。分けられなければ空。
    /// 「順に写す」を外していても入れる（画面が ⚙「順に写す」を出すか決める）。[`MAX_STAGES`] を超えると、段は 1 つにまとめる
    pub stages: Vec<String>,
}

/// 段の「回転として」動かす道の数（極分解 $M = QS$。LX9）
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    /// 回す角（ラジアン）
    pub angle: f64,
    /// 回す軸（2D は (0, 0, 1)）
    pub axis: [f64; 3],
    /// $S$（対称で正定値）
    pub stretch: Key,
    /// 自動で回転として動かすか
    pub auto: bool,
}

/// 固有値 1 つと、実数なら固有空間の正規直交基底
#[derive(Debug, Clone, PartialEq)]
pub struct EigenDir {
    pub re: f64,
    pub im: f64,
    pub mult: usize,
    /// 実数の固有値だけ（固有空間の正規直交基底。3 成分にそろえる）
    pub vectors: Vec<[f64; 3]>,
}

/// 行列の種類（説明に出す名前。[`kind_text`]）
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    /// すべて 0
    Zero,
    /// 単位行列
    Identity,
    /// $kI$
    Scale(f64),
    /// 回転（角は度。2D は $(-180, 180]$、3D は $[0, 180]$。軸は 2D では (0, 0, 1)）
    Rotation { angle: f64, axis: [f64; 3] },
    /// 鏡映。`normal` は鏡の直線（2D）・平面（3D）の単位法線
    Reflection { normal: [f64; 3] },
    /// 回転 `angle`（度）と `scale` 倍（2D だけ）
    RotationScale { angle: f64, scale: f64 },
    /// 射影（$A^2 = A$、階数 1。2D だけ）
    Projection { orthogonal: bool },
    /// 階数が落ちた（2D の階数 1、3D の階数 1・2）
    LowRank(usize),
    /// 対角（軸の向きへの拡大・縮小）
    Axes,
    /// せん断（$(A - I)^2 = 0$。2D だけ）
    Shear,
    /// 対称（直交する向きへの拡大・縮小）
    Symmetric,
    /// そのほか（名前なし）
    General,
}

/// 行列から読める数（[`analyze`]）
#[derive(Debug, Clone, PartialEq)]
pub struct Analysis {
    /// 調べた行列（合成では全部掛けた行列）
    pub matrix: Matrix,
    /// 行列式（正方のときだけ。成分が有限桁の小数なら正確な値）
    pub det: Option<f64>,
    /// 階数と、その決め方（`reduce_judged`。`@rank` の行と同じ）
    pub rank: usize,
    pub rank_how: RankHow,
    pub kind: Kind,
    /// 固有値（正方のときだけ。`Matrix::eigenvalues` の順）
    pub eigen: Vec<EigenDir>,
    pub svd: Svd,
    /// 核・像の正規直交基底（3 成分にそろえる）
    pub kernel: Vec<[f64; 3]>,
    pub image: Vec<[f64; 3]>,
    /// まっすぐの道で途中で潰れる $s$（小さい順。[`collapse_of`]）
    pub collapse: Vec<f64>,
}

/// 式の下に出す止まった文（2.4・D5）
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Texts {
    /// 種類の名前（名前が無ければ空）
    pub kind: String,
    /// 「det A = 3 · 階数 2（単射・全射）」
    pub det_rank: String,
    /// 「固有値 1, 3」
    pub eigen: String,
    /// 「特異値 3, 1」
    pub singular: String,
}

/// 行列 → 鍵
pub fn key_of(m: &Matrix) -> Key {
    let mut k = [0.0; 9];
    for i in 0..m.rows.min(3) {
        for j in 0..m.cols.min(3) {
            k[i * 3 + j] = m.at(i, j);
        }
    }
    if m.rows == 2 && m.cols == 2 {
        k[8] = 1.0;
    }
    k
}

/// 鍵の積 $AB$
pub fn mul_key(a: &Key, b: &Key) -> Key {
    let mut c = [0.0; 9];
    for i in 0..3 {
        for j in 0..3 {
            c[i * 3 + j] = (0..3).map(|l| a[i * 3 + l] * b[l * 3 + j]).sum();
        }
    }
    c
}

/// 鍵の行列式
pub fn det3(k: &Key) -> f64 {
    k[0] * (k[4] * k[8] - k[5] * k[7]) - k[1] * (k[3] * k[8] - k[5] * k[6]) + k[2] * (k[3] * k[7] - k[4] * k[6])
}

/// 因子（写す順）から鍵 $K_j = M_j \cdots M_1$
pub fn keys_of(factors: &[Matrix]) -> Vec<Key> {
    let mut acc = IDENTITY;
    factors
        .iter()
        .map(|m| {
            acc = mul_key(&key_of(m), &acc);
            acc
        })
        .collect()
}

/// まっすぐの道の $K(s)$。$s$ は $[0, k]$ に丸める。$j = \lfloor s\rfloor$、$\tau = s - j$ で $(1 - \tau)K_j + \tau K_{j+1}$（$K_0 = I$）
pub fn key_at(keys: &[Key], s: f64) -> Key {
    let k = keys.len();
    if k == 0 {
        return IDENTITY;
    }
    let s = if s.is_nan() { k as f64 } else { s.clamp(0.0, k as f64) };
    let j = (s.floor() as usize).min(k - 1);
    let tau = s - j as f64;
    let prev = if j == 0 { IDENTITY } else { keys[j - 1] };
    let next = keys[j];
    std::array::from_fn(|i| (1.0 - tau) * prev[i] + tau * next[i])
}

/// $\det K(s)$（まっすぐの道）
pub fn det_at(keys: &[Key], s: f64) -> f64 {
    det3(&key_at(keys, s))
}

// ---- 回転として動かす道（LX9。D2・2.2）----

/// 段の動かし方（画面の ⚙「動かし方」。2.2）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Path {
    /// 回転を含む（[`Turn::auto`]）なら回転として、ほかはまっすぐ（既定）
    Auto,
    /// まっすぐ $(1-\tau)I + \tau M$
    Straight,
    /// 回転として（`turns` が無い段はまっすぐ）
    Turn,
}

/// 段の極分解 $M = QS$（$\det M > 0$ の正方行列だけ。LX9）。$\det M \le 10^{-9}\max(1, \lVert M\rVert_{\max})^n$（潰れているか、潰れに近い）なら None。
/// 特異値分解 $M = U\Sigma V^\top$ から $Q = UV^\top$、$S = V\Sigma V^\top$。$\det Q$ が数値で $-1$ になったら（$\det M$ が 0 に近く符号が揺れるとき）None。
/// 角は 2D は $\operatorname{atan2}(q_{21}, q_{11})$ で、$\lvert\theta\rvert > \pi - 10^{-9}$ なら $\pi$（180° は左回りに決める）。
/// 3D は軸と角 $\theta \in [0, \pi]$（$\pi$ の近くは $Q + I$ のいちばん長い列を軸にする）。`a` は `m` の [`analyze`]（自動の判定に固有値を使う）
pub fn turn_of(m: &Matrix, a: &Analysis) -> Option<Turn> {
    let n = m.rows;
    if m.cols != n || !(2..=3).contains(&n) {
        return None;
    }
    let big = m.a.iter().fold(0.0f64, |s, v| s.max(v.abs()));
    let det = a.det?;
    if !(det > 1e-9 * big.max(1.0).powi(n as i32)) {
        return None;
    }
    let (u, sv, v) = (&a.svd.u, &a.svd.s, &a.svd.v);
    let q = Matrix::new(n, n, (0..n * n).map(|k| (0..n).map(|l| u.at(k / n, l) * v.at(k % n, l)).sum()).collect());
    let stretch = Matrix::new(n, n, (0..n * n).map(|k| (0..n).map(|l| v.at(k / n, l) * sv[l] * v.at(k % n, l)).sum()).collect());
    let qk = key_of(&q);
    if det3(&qk) <= 0.0 {
        return None;
    }
    let at = |i: usize, j: usize| qk[i * 3 + j];
    let (angle, axis) = if n == 2 {
        let t = at(1, 0).atan2(at(0, 0));
        (if t.abs() > std::f64::consts::PI - 1e-9 { std::f64::consts::PI } else { t }, [0.0, 0.0, 1.0])
    } else {
        // 反対称の部分は 2 sinθ × 軸、対角の和は 1 + 2 cosθ（atan2 で、0 と π の近くでも角の精度を保つ）
        let w = [at(2, 1) - at(1, 2), at(0, 2) - at(2, 0), at(1, 0) - at(0, 1)];
        let wl = w.iter().map(|x| x * x).sum::<f64>().sqrt();
        let c = ((at(0, 0) + at(1, 1) + at(2, 2) - 1.0) / 2.0).clamp(-1.0, 1.0);
        let t = (wl / 2.0).atan2(c);
        if t < 1e-9 {
            (0.0, [0.0, 0.0, 1.0])
        } else if std::f64::consts::PI - t < 1e-6 {
            // π の近く: (Q + I)/2 ≈ aaᵀ のいちばん長い列（sinθ で割らない）。向きは反対称の部分にそろえる
            let col = |j: usize| [at(0, j) + (j == 0) as u8 as f64, at(1, j) + (j == 1) as u8 as f64, at(2, j) + (j == 2) as u8 as f64];
            let len = |c: &[f64; 3]| c.iter().map(|x| x * x).sum::<f64>().sqrt();
            let best = (0..3).map(col).max_by(|x, y| len(x).total_cmp(&len(y))).unwrap_or([0.0, 0.0, 1.0]);
            let l = len(&best);
            let flip = if best.iter().zip(&w).map(|(x, y)| x * y).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
            (t, best.map(|x| flip * x / l))
        } else {
            (t, w.map(|x| x / wl))
        }
    };
    // 自動: 実数でない固有値か負の実数の固有値がある（回転を含む）なら回転として
    let tol = 1e-9 * big;
    let auto = a.eigen.iter().any(|e| e.im.abs() > tol || e.re < 0.0);
    Some(Turn { angle, axis, stretch: key_of(&stretch), auto })
}

/// 因子ごとの [`turn_of`]（正方でない因子は None）
pub fn turns_of(factors: &[Matrix]) -> Vec<Option<Turn>> {
    factors.iter().map(|m| if m.rows == m.cols { turn_of(m, &analyze(m)) } else { None }).collect()
}

/// 画面へ渡す回転として動かす道の数: 段ごとに 15 個 [有無, 自動, 角, 軸 3 個, S の 9 個]（無い段はすべて 0）
pub fn flat_turns(map: &LinearMap) -> Vec<f64> {
    let mut out = Vec::with_capacity(15 * map.turns.len());
    for t in &map.turns {
        match t {
            Some(t) => {
                out.extend([1.0, t.auto as u8 as f64, t.angle]);
                out.extend_from_slice(&t.axis);
                out.extend_from_slice(&t.stretch);
            }
            None => out.extend([0.0; 15]),
        }
    }
    out
}

/// 軸 `axis`（単位）まわりの角 `phi` の回転（ロドリゲスの式）
fn rotation_key(axis: &[f64; 3], phi: f64) -> Key {
    let (s, c) = phi.sin_cos();
    let [x, y, z] = *axis;
    let t = 1.0 - c;
    [t * x * x + c, t * x * y - s * z, t * x * z + s * y, t * x * y + s * z, t * y * y + c, t * y * z - s * x, t * x * z - s * y, t * y * z + s * x, t * z * z + c]
}

/// 回転として動かす段の $P(\tau) = R(\tau\theta)\bigl((1-\tau)I + \tau S\bigr)$
pub fn turn_key(t: &Turn, tau: f64) -> Key {
    let b: Key = std::array::from_fn(|i| (1.0 - tau) * IDENTITY[i] + tau * t.stretch[i]);
    mul_key(&rotation_key(&t.axis, tau * t.angle), &b)
}

/// 段 j（0 から）の道が回転としてか
pub fn stage_turns(turns: &[Option<Turn>], j: usize, path: Path) -> bool {
    match (turns.get(j).and_then(|t| t.as_ref()), path) {
        (Some(_), Path::Turn) => true,
        (Some(t), Path::Auto) => t.auto,
        _ => false,
    }
}

/// 動かし方つきの $K(s)$（画面の `keyAt` と同じ。まっすぐの段は [`key_at`] と同じ。段の終わりは鍵そのもの）
pub fn key_at_path(keys: &[Key], turns: &[Option<Turn>], s: f64, path: Path) -> Key {
    let k = keys.len();
    if k == 0 {
        return IDENTITY;
    }
    let v = if s.is_nan() { k as f64 } else { s.clamp(0.0, k as f64) };
    let j = (v.floor() as usize).min(k - 1);
    let tau = v - j as f64;
    if tau == 1.0 {
        return keys[j];
    }
    let prev = if j == 0 { IDENTITY } else { keys[j - 1] };
    match turns.get(j).and_then(|t| t.as_ref()) {
        Some(t) if tau > 0.0 && stage_turns(turns, j, path) => mul_key(&turn_key(t, tau), &prev),
        _ => key_at(keys, v),
    }
}

/// 行列の式（展開すると数の行列になるもの）から線形写像を作る。使った名前は報告されるので、成分のスライダーを動かすと行が描き直される。
/// `staged`（積・べきの因子ごとに段に分ける。LX7）なら、いちばん外の積・べきを因子に分け、右の因子から 1 段ずつ写す（[`stage_factors`]）
pub fn from_expr(e: &Expr, params: &Params, staged: bool) -> Result<LinearMap, String> {
    from_expr_grouped(e, params, staged, 0)
}

/// [`from_expr`] と同じ。`lead` は、式のいちばん左が括弧でくくった積 `(A B) C` のとき、その括弧の中の因子の数
/// （構文木では `(A B) C` と `A B C` が同じ形になるので、元の文字から数える。`equation.rs` の `linear_line`。0 なら無し）
pub fn from_expr_grouped(e: &Expr, params: &Params, staged: bool, lead: usize) -> Result<LinearMap, String> {
    let label = matrix_label(e);
    let whole = crate::expand::matrix_value(e, params).map_err(|err| if err.contains("逆行列はありません") { format!("{err}（核の向きの情報は復元できません）") } else { err })?;
    let Some((rows, cols, items)) = whole else {
        return Err(format!("線形写像の図には行列を書いてください（{label} は行列ではありません）"));
    };
    crate::expand::note_names(&items);
    // 正方でない 3×2（平面を空間の中へ）・2×3（空間を平面へ）も描く（LX6・D9）。ほかの大きさは 2.1 の文
    if !(2..=3).contains(&rows) || !(2..=3).contains(&cols) {
        return Err(format!("線形写像の図は 2×2・3×3 の行列で描けます（今は {rows}×{cols}）"));
    }
    let Some(m) = Matrix::from_items(rows, cols, &items, params) else {
        return Err(crate::eval::only_numbers(&items, params, || format!("線形写像 {label} の行列の成分は、数とパラメータだけで書いてください")));
    };
    let split = stage_factors(e, params, rows, lead).unwrap_or_default();
    // 段が多すぎてまとめるときは、「順に写す」がオンのときだけ名前を残す（説明の「まとめて写します」に使う）
    let stages: Vec<String> = if !staged && split.len() > MAX_STAGES { Vec::new() } else { split.iter().map(|f| f.0.clone()).collect() };
    let factors = if staged && (2..=MAX_STAGES).contains(&split.len()) { split.into_iter().map(|f| f.1).collect() } else { vec![m] };
    let keys = keys_of(&factors);
    Ok(LinearMap { rows, cols, turns: turns_of(&factors), factors, keys, label, stages })
}

/// 全部掛けた行列（段が 1 つなら因子そのもの。合成では最後の鍵 $K_k$ を元の大きさに切り出す）。
/// 因子の成分が全部有理数なら、積の有理数も持つ（階数・行列式を正確に決める。#350）
pub fn product(map: &LinearMap) -> Matrix {
    match (map.factors.as_slice(), map.keys.last()) {
        ([m], _) => m.clone(),
        (fs, Some(k)) => {
            let a: Vec<f64> = (0..map.rows).flat_map(|i| (0..map.cols).map(move |j| k[i * 3 + j])).collect();
            // 写す順（右の因子から）に掛ける: M_k ⋯ M_1
            let exact = fs.iter().skip(1).try_fold(fs[0].clone(), |acc, f| f.rational_product(&acc));
            match exact {
                // 値は今までどおり鍵から（有理数は階数・行列式の判定に使う）
                Some(mut e) if e.rows == map.rows && e.cols == map.cols => {
                    e.a = a;
                    e
                }
                _ => Matrix::new(map.rows, map.cols, a),
            }
        }
        _ => Matrix::new(map.rows, map.cols, vec![0.0; map.rows * map.cols]),
    }
}

// ---- 合成と逆行列（LX7）: 積・べきを因子に分け、右の因子から 1 段ずつ写す ----

/// 段の数の上限（超えたら 1 段にまとめ、説明に「段が多いので、まとめて写します」。LX7 の 2）
pub const MAX_STAGES: usize = 6;

/// いちばん外のべき $A^n$ を $n$ 段に分ける $n$ の範囲（D10）
const POWER_STAGES: std::ops::RangeInclusive<usize> = 2..=6;

/// 積の因子（書いた順）。構文木の積は左結合なので、右の子が積なら括弧でくくった積 `A (B C)`（分けない）
fn product_atoms(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Mul, l, r) => {
            product_atoms(l, out);
            out.push((**r).clone());
        }
        // 定義した名前の後の括弧 `A (B A)` は呼び出しの形に読まれる。行列なら積（行列でなければ因子の値が求まらず、分けない）
        Expr::Apply { name, primes: 0, args } if args.len() == 1 => {
            out.push(Expr::Var(name.clone()));
            out.push(args[0].clone());
        }
        _ => out.push(e.clone()),
    }
}

/// 積の因子の数（`linear_line` が、いちばん左の括弧の中を数えるのに使う）
pub fn product_len(e: &Expr) -> usize {
    let mut out = Vec::new();
    product_atoms(e, &mut out);
    out.len()
}

/// 因子の値: 大きさ n の正方行列か、数
enum Atom {
    Mat(Matrix),
    Num(f64),
}

fn atom_value(e: &Expr, params: &Params, n: usize) -> Option<Atom> {
    match crate::expand::matrix_value(e, params).ok()? {
        Some((r, c, items)) if r == n && c == n => Some(Atom::Mat(Matrix::from_items(n, n, &items, params)?)),
        Some((1, 1, items)) => Some(Atom::Num(crate::expand::numbers(&items, params)?[0])),
        Some(_) => None,
        None => Some(Atom::Num(crate::expand::numbers(std::slice::from_ref(e), params)?[0])),
    }
}

/// 上付きの文字（`A^-1` → `A⁻¹`、`A^T` → `Aᵀ`）。上付きにできない指数はそのまま
fn superscripted(label: &str) -> String {
    let sup = |c: char| match c {
        '−' | '-' => Some('⁻'),
        'T' => Some('ᵀ'),
        d => d.to_digit(10).map(|k| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(k as usize).unwrap()),
    };
    // `^` の後の上付きにできる文字の並びだけを上付きにする（`A^−1A` → `A⁻¹A`）
    let mut out = String::new();
    let mut chars = label.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '^' || chars.peek().and_then(|&n| sup(n)).is_none() {
            out.push(c);
            continue;
        }
        while let Some(s) = chars.peek().and_then(|&n| sup(n)) {
            out.push(s);
            chars.next();
        }
    }
    out
}

/// 止まった文の「det A」「det(AB)」「Im(A²)」: 1 つの名前は空白で、括弧でくくった名前（積・べきなど）は括弧に続けて書く（段に分けたときの
/// 「det(AB) = det A · det B」と同じ形）。名前は上付き（`(A^−1A)` → `det(A⁻¹A)`。2026-12-15 の区切りの直し）
pub(crate) fn op_name(op: &str, label: &str) -> String {
    match label.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        Some(inner) => format!("{op}({})", superscripted(inner)),
        None => format!("{op} {}", superscripted(label)),
    }
}

/// 行の種類の名前に出す行列の名前（外側の括弧を外し、上付きにする。`(A^−1A)` → `A⁻¹A`）
pub(crate) fn display_label(label: &str) -> String {
    let t = label.strip_prefix('(').and_then(|s| s.strip_suffix(')')).map_or(label.to_string(), str::to_string);
    superscripted(&t)
}

/// 因子の名前（「A」「A⁻¹」）。行列を直に書いた因子は、書いた順の番号で「M1」「M2」
fn factor_name(e: &Expr, nth: usize) -> String {
    if matches!(e, Expr::Matrix { .. }) {
        return format!("M{nth}");
    }
    let t = matrix_label(e);
    let t = t.strip_prefix('(').and_then(|s| s.strip_suffix(')')).map_or(t.clone(), str::to_string);
    superscripted(&t)
}

/// 行列の式のいちばん外の積・べきを因子に分ける（LX7 の 1）。返すのは写す順（右の因子から）の (名前, 行列)。
/// 行列の因子が 2 つ以上なら分ける。数の因子（$2A$ の 2）はすぐ右の行列に掛ける（右に無ければ左の行列に）。
/// いちばん外がべき $A^n$（$2 \le n \le 6$ の整数）なら $A$ を $n$ 段。括弧でくくった積・$n \ge 7$ のべき・和は分けない（None）。
/// 因子の中の `A^(-1)` は 1 つの因子。因子が大きさ n の正方行列でなければ分けない。`lead` は [`from_expr_grouped`]
pub fn stage_factors(e: &Expr, params: &Params, n: usize, lead: usize) -> Option<Vec<(String, Matrix)>> {
    if let Expr::Bin(BinOp::Pow, base, exp) = e {
        let k = crate::expand::numbers(std::slice::from_ref(&**exp), params)?[0];
        if k.fract() != 0.0 || !POWER_STAGES.contains(&(k as usize)) || k < 0.0 {
            return None;
        }
        let Atom::Mat(m) = atom_value(base, params, n)? else { return None };
        return Some(vec![(factor_name(base, 1), m); k as usize]);
    }
    let (sign, body) = match e {
        Expr::Neg(x) => (-1.0, &**x),
        _ => (1.0, e),
    };
    let mut atoms = Vec::new();
    product_atoms(body, &mut atoms);
    // いちばん左の括弧でくくった積 `(A B) C` は 1 つの因子
    if lead >= 2 && lead <= atoms.len() {
        let rest = atoms.split_off(lead);
        let group = atoms.into_iter().reduce(|a, b| Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b)))?;
        atoms = std::iter::once(group).chain(rest).collect();
    }
    if atoms.len() < 2 {
        return None;
    }
    let scaled = |m: Matrix, k: f64| if k == 1.0 { m } else { Matrix::new(m.rows, m.cols, m.a.iter().map(|v| v * k).collect()) };
    let scale_name = |k: f64, name: String| match k {
        1.0 => name,
        -1.0 => format!("−{name}"),
        _ => format!("{}{name}", format_number(k)),
    };
    // 書いた順
    let mut out: Vec<(String, Matrix)> = Vec::new();
    let mut k = sign;
    for a in &atoms {
        match atom_value(a, params, n)? {
            Atom::Num(v) => k *= v,
            Atom::Mat(m) => {
                out.push((scale_name(k, factor_name(a, out.len() + 1)), scaled(m, k)));
                k = 1.0;
            }
        }
    }
    if out.len() < 2 {
        return None;
    }
    if k != 1.0 {
        let (name, m) = out.pop()?;
        out.push((scale_name(k, name), scaled(m, k)));
    }
    out.reverse();
    Some(out)
}

/// 途中で潰れる $s$（まっすぐの道）。段が 2 つ以上なら因子ごと（[`collapse_of`]）、1 つなら解析の値
pub fn collapse_for(map: &LinearMap, a: &Analysis) -> Vec<f64> {
    if map.factors.len() > 1 { collapse_of(&map.factors) } else { a.collapse.clone() }
}

/// 段が 2 つ以上のときは、固有ベクトル・特異値の軸・核と像の部品を出さない（全部掛けた行列のもので、途中の段とは合わない。LX7 の 6）
pub fn staged_parts(map: &LinearMap, mut parts: Vec<Part>) -> Vec<Part> {
    if map.factors.len() > 1 {
        parts.retain(|p| !matches!(p.role, Role::Eigen | Role::Singular | Role::Kernel | Role::Image));
    }
    parts
}

/// 段のある線形写像の止まった文（LX7 の 4）: 行列式を「det(AB) = det A · det B = 2 × 3 = 6」に替え、「裏返す」と固有値・特異値の文は出さない。
/// 段が多くて 1 段にまとめたときは「段が多いので、まとめて写します」を足す
pub fn staged_texts(map: &LinearMap, a: &Analysis, t: &mut Texts) {
    if map.factors.len() > 1 {
        if let Some(d) = a.det {
            let (value, note) = det_text(&a.matrix, d);
            let note = note.trim_end_matches('。');
            let written: Vec<(&String, &Matrix)> = map.stages.iter().zip(&map.factors).rev().collect();
            let names: Vec<String> = written.iter().map(|(n, _)| format!("det {n}")).collect();
            let values: Vec<String> = written
                .iter()
                .map(|(_, m)| {
                    let v = det_float(m);
                    if v < 0.0 { format!("({})", sig6(v)) } else { sig6(v) }
                })
                .collect();
            let label = map.label.strip_prefix('(').and_then(|s| s.strip_suffix(')')).map_or(map.label.clone(), str::to_string);
            let label = if label == "A" && written.iter().any(|(n, _)| n.as_str() != "A") {
                written.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>().join(" ")
            } else {
                superscripted(&label)
            };
            let det = format!("det({label}) = {} = {} {value}", names.join(" · "), values.join(" × "));
            let det = if note.is_empty() { det } else { format!("{det}（{note}）") };
            // 1 つの行列の行列式の文（先頭。注にも「 · 」は無い）だけを差し替え、後ろ（体積・階数）はそのまま。
            // LX2 の「裏返す（裏返る前に 1 度潰れる）」は全部掛けた行列をまっすぐ写す道の話で、段ごとの潰れる所（因子ごと）と食い違うので出さない
            //（2026-12-15 の区切りの直し。A⁵ で「途中の s = 0.62, 1.62, … で潰れます」と並んで読めた）
            let rest: String = t.det_rank.split(" · ").skip(1).filter(|p| !p.starts_with("裏返す")).map(|p| format!(" · {p}")).collect();
            t.det_rank = format!("{det}{rest}");
        }
        t.eigen.clear();
        t.singular.clear();
    } else if map.stages.len() > MAX_STAGES {
        t.det_rank = format!("{} · 段が多いので、まとめて写します（{} 段）", t.det_rank, map.stages.len());
    }
}

/// 3 成分にそろえる
fn pad3(v: &[f64]) -> [f64; 3] {
    std::array::from_fn(|i| v.get(i).copied().unwrap_or(0.0))
}

/// 正方行列の行列式（浮動小数点）
fn det_float(m: &Matrix) -> f64 {
    match m.rows {
        1 => m.a[0],
        2 => m.a[0] * m.a[3] - m.a[1] * m.a[2],
        3 => det3(&key_of(m)),
        n => {
            let c = m.char_poly();
            if n % 2 == 0 { c[0] } else { -c[0] }
        }
    }
}

/// まっすぐの道で潰れる $s$（段をまたいで小さい順）。段 $j$（1 から）の因子 $M$ の実数の固有値 $\lambda \le 0$ ごとに
/// $s^\ast = j - 1 + 1/(1 - \lambda)$。$10^{-9}$ 以内の重なりは 1 つにまとめる。
/// 正方でない因子は、鍵（0 で埋めた $3 \times 3$）の固有値で決める
pub fn collapse_of(factors: &[Matrix]) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    for (j, m) in factors.iter().enumerate() {
        let ev = if m.rows == m.cols { m.eigenvalues() } else { Matrix::new(3, 3, key_of(m).to_vec()).eigenvalues() };
        out.extend(collapse_stage(j, ev.iter().map(|e| (e.re, e.im))));
    }
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| (*a - *b).abs() <= 1e-9);
    out
}

/// 段 j（0 から）の、潰れる s（固有値 (実部, 虚部) から）
fn collapse_stage(j: usize, ev: impl Iterator<Item = (f64, f64)>) -> Vec<f64> {
    let mut out: Vec<f64> = ev.filter(|&(re, im)| im == 0.0 && re <= 0.0).map(|(re, _)| j as f64 + 1.0 / (1.0 - re)).collect();
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| (*a - *b).abs() <= 1e-9);
    out
}

/// 行列から読める数を求める（合成では、全部掛けた行列を渡す。潰れる $s$ は、この行列 1 段として求める）
pub fn analyze(m: &Matrix) -> Analysis {
    let square = m.rows == m.cols;
    let det = square.then(|| m.exact_det().unwrap_or_else(|| det_float(m)));
    let (red, rank_how) = m.reduce_judged();
    let rank = red.pivots.len();
    let kernel = orthonormalize(m.null_basis_of(&red)).iter().map(|v| pad3(v)).collect();
    let image = orthonormalize(m.pivot_columns_of(&red)).iter().map(|v| pad3(v)).collect();
    let eigen: Vec<EigenDir> = if square {
        m.eigenvalues()
            .into_iter()
            .map(|e| {
                // 実数の固有値の固有空間（`@eig` の行と同じしきい値）
                let vectors = if e.im == 0.0 { orthonormalize(m.shifted(e.re).null_space_basis_tol(1e-7)).iter().map(|v| pad3(v)).collect() } else { Vec::new() };
                EigenDir { re: e.re, im: e.im, mult: e.mult, vectors }
            })
            .collect()
    } else {
        Vec::new()
    };
    let svd = m.svd();
    // 固有値をもう一度求めない（正方でなければ鍵の固有値。LX6）
    let collapse = if square { collapse_stage(0, eigen.iter().map(|e| (e.re, e.im))) } else { collapse_of(std::slice::from_ref(m)) };
    let mut a = Analysis { matrix: m.clone(), det, rank, rank_how, kind: Kind::General, eigen, svd, kernel, image, collapse };
    a.kind = kind_of(&a);
    a
}

/// 種類（2.4 の LX0 の表。上から順に当てはめる。許す誤差は成分の最大の絶対値 × 10⁻⁹）
fn kind_of(a: &Analysis) -> Kind {
    let m = &a.matrix;
    let n = m.rows;
    if m.cols != n || !(2..=3).contains(&n) {
        return Kind::General;
    }
    let s = m.a.iter().fold(0.0f64, |s, v| s.max(v.abs()));
    if s == 0.0 {
        return Kind::Zero;
    }
    let tol = 1e-9 * s;
    let at = |i: usize, j: usize| m.at(i, j);
    let near = |x: f64, y: f64, t: f64| (x - y).abs() <= t;
    let diag = (0..n).all(|i| (0..n).all(|j| i == j || near(at(i, j), 0.0, tol)));
    let symmetric = (0..n).all(|i| (0..n).all(|j| near(at(i, j), at(j, i), tol)));
    if diag && (1..n).all(|i| near(at(i, i), at(0, 0), tol)) {
        return if near(at(0, 0), 1.0, tol) { Kind::Identity } else { Kind::Scale(at(0, 0)) };
    }
    // 2 次の量（AᵀA・A²・(A − I)²）は、成分の大きさの 2 乗で測る
    let prod = |p: &dyn Fn(usize, usize) -> f64, q: &dyn Fn(usize, usize) -> f64, i: usize, j: usize| (0..n).map(|l| p(i, l) * q(l, j)).sum::<f64>();
    let all = |f: &dyn Fn(usize, usize) -> bool| (0..n).all(|i| (0..n).all(|j| f(i, j)));
    let id = |i: usize, j: usize| (i == j) as u8 as f64;
    let at_t = |i: usize, j: usize| m.at(j, i);
    let orthogonal = all(&|i, j| near(prod(&at_t, &at, i, j), id(i, j), 1e-9 * s.max(1.0).powi(2)));
    let det = a.det.unwrap_or(0.0);
    if orthogonal && det > 0.0 {
        return if n == 2 {
            Kind::Rotation { angle: at(1, 0).atan2(at(0, 0)).to_degrees(), axis: [0.0, 0.0, 1.0] }
        } else {
            rotation3(m)
        };
    }
    if orthogonal && det < 0.0 && (n == 2 || symmetric) {
        let normal = if n == 2 {
            let phi = at(1, 0).atan2(at(0, 0)) / 2.0;
            [-phi.sin(), phi.cos(), 0.0]
        } else {
            // A = I − 2nnᵀ なので nnᵀ = (I − A)/2 の対角が最大の列
            let c = (0..3).max_by(|&x, &y| (1.0 - at(x, x)).total_cmp(&(1.0 - at(y, y)))).unwrap_or(0);
            unit_up(&[id(0, c) - at(0, c), id(1, c) - at(1, c), id(2, c) - at(2, c)])
        };
        return Kind::Reflection { normal };
    }
    if n == 2 {
        if near(at(0, 0), at(1, 1), tol) && near(at(0, 1), -at(1, 0), tol) && !near(at(1, 0), 0.0, tol) {
            return Kind::RotationScale { angle: at(1, 0).atan2(at(0, 0)).to_degrees(), scale: at(1, 0).hypot(at(0, 0)) };
        }
        if a.rank == 1 {
            let idem = all(&|i, j| near(prod(&at, &at, i, j), at(i, j), 1e-9 * s.max(1.0).powi(2)));
            return if idem { Kind::Projection { orthogonal: symmetric } } else { Kind::LowRank(1) };
        }
    } else if a.rank < 3 {
        return Kind::LowRank(a.rank);
    }
    if diag {
        return Kind::Axes;
    }
    if n == 2 {
        let b = |i: usize, j: usize| at(i, j) - id(i, j);
        if all(&|i, j| near(prod(&b, &b, i, j), 0.0, 1e-9 * (s + 1.0).powi(2))) {
            return Kind::Shear;
        }
    }
    if symmetric {
        return Kind::Symmetric;
    }
    Kind::General
}

/// 単位ベクトルにし、絶対値の最大の成分を正にする
fn unit_up(v: &[f64; 3]) -> [f64; 3] {
    let len = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let big = v.iter().copied().fold(0.0f64, |b, x| if x.abs() > b.abs() { x } else { b });
    let k = if big < 0.0 { -1.0 / len } else { 1.0 / len };
    v.map(|x| x * k)
}

/// 3D の回転の軸と角（角は $[0, 180]$ 度。軸の向きは右ねじ）
fn rotation3(m: &Matrix) -> Kind {
    let at = |i: usize, j: usize| m.at(i, j);
    let w = [at(2, 1) - at(1, 2), at(0, 2) - at(2, 0), at(1, 0) - at(0, 1)];
    let wl = w.iter().map(|x| x * x).sum::<f64>().sqrt();
    let c = ((at(0, 0) + at(1, 1) + at(2, 2) - 1.0) / 2.0).clamp(-1.0, 1.0);
    // 角が 0 に近い（c > 0）なら、w がごく短くても（3×10⁻⁷ rad でも）w の向きが軸（#355。成分の丸めより十分大きい）。
    // 180° に近い（c ≤ 0）ときだけ、w が短いと向きが当てにならないので下の道
    if wl > 1e-6 || (c > 0.0 && wl > 0.0) {
        // 反対称の部分は 2 sinθ × 軸
        return Kind::Rotation { angle: (wl / 2.0).atan2(c).to_degrees(), axis: w.map(|x| x / wl) };
    }
    // 180° に近い: (A + I)/2 = aaᵀ の対角が最大の列
    let k = (0..3).max_by(|&x, &y| at(x, x).total_cmp(&at(y, y))).unwrap_or(0);
    let col = [at(0, k) + (k == 0) as u8 as f64, at(1, k) + (k == 1) as u8 as f64, at(2, k) + (k == 2) as u8 as f64];
    Kind::Rotation { angle: c.acos().to_degrees(), axis: unit_up(&col) }
}

/// 有効 6 桁（整数に近ければ整数）
fn sig6(v: f64) -> String {
    if !v.is_finite() || v == 0.0 || (v - v.round()).abs() < 1e-9 * v.abs().max(1.0) {
        return format_number(v);
    }
    let d = (5 - v.abs().log10().floor() as i32).clamp(0, 15) as usize;
    let s = format!("{v:.d$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    s.replace('-', "−")
}

/// 原点を通る平面の中の直線の名前（「x 軸」「y 軸」「直線 y = 2x」）
fn line_name(d: &[f64; 3]) -> String {
    let len = d[0].hypot(d[1]);
    if d[0].abs() <= 1e-9 * len {
        return "y 軸".into();
    }
    if d[1].abs() <= 1e-9 * len {
        return "x 軸".into();
    }
    let slope = sig6(d[1] / d[0]);
    let coef = match slope.as_str() {
        "1" => String::new(),
        "−1" => "−".into(),
        s => s.to_string(),
    };
    format!("直線 y = {coef}x")
}

/// 種類の名前（説明に出す文。名前が無ければ空）
pub fn kind_text(a: &Analysis) -> String {
    let n = a.matrix.rows;
    let m = &a.matrix;
    match &a.kind {
        Kind::Zero => "零写像（すべての点が原点に写る）".into(),
        Kind::Identity => "恒等写像（動かない）".into(),
        Kind::Scale(k) => {
            let times = if (k.abs() - 1.0).abs() <= 1e-9 { String::new() } else { format!("と {} 倍", sig6(k.abs())) };
            if *k < 0.0 {
                if n == 2 { format!("180° の回転{times}") } else { format!("原点についての点対称{times}") }
            } else if *k > 1.0 {
                format!("{} 倍の拡大", sig6(*k))
            } else {
                format!("{} 倍の縮小", sig6(*k))
            }
        }
        Kind::Rotation { angle, axis } => {
            if n == 2 {
                format!("回転 {}°", sig6(*angle))
            } else {
                format!("回転 {}°（軸 {} の周り）", sig6(*angle), vector_text(&nice_vector(axis)))
            }
        }
        Kind::Reflection { normal } => {
            if n == 2 {
                format!("鏡映（{}について）", spaced(&line_name(&[normal[1], -normal[0], 0.0])))
            } else {
                let names: Vec<String> = (0..3).map(coord_name).collect();
                format!("鏡映（平面 {} について）", equation_text(&nice_vector(normal), &names))
            }
        }
        Kind::RotationScale { angle, scale } => format!("回転 {}° と {} 倍", sig6(*angle), sig6(*scale)),
        Kind::Projection { orthogonal } => {
            let onto = a.image.first().map_or_else(String::new, line_name);
            if *orthogonal {
                format!("{}への直交射影", spaced(&onto))
            } else {
                let along = a.kernel.first().map_or_else(String::new, line_name);
                format!("{}への射影（{}に沿って）", spaced(&onto), spaced(&along))
            }
        }
        Kind::LowRank(r) => {
            let to = if *r == 1 { "直線" } else { "平面" };
            format!("階数 {r}（{}が{to}に潰れる）", if n == 2 { "平面" } else { "空間" })
        }
        Kind::Axes => (0..n).map(|i| format!("{} 軸の向きへ {} 倍", coord_name(i), sig6(m.at(i, i)))).collect::<Vec<_>>().join("、"),
        Kind::Shear => {
            // ずらす向きは A − I の像
            let c = (0..2).max_by(|&x, &y| (m.at(0, x) - (x == 0) as u8 as f64).hypot(m.at(1, x) - (x == 1) as u8 as f64).total_cmp(&(m.at(0, y) - (y == 0) as u8 as f64).hypot(m.at(1, y) - (y == 1) as u8 as f64))).unwrap_or(0);
            let d = [m.at(0, c) - (c == 0) as u8 as f64, m.at(1, c) - (c == 1) as u8 as f64, 0.0];
            format!("せん断（{}の向きにずらす）", spaced(&line_name(&d)))
        }
        Kind::Symmetric => {
            let mut dirs: Vec<&EigenDir> = a.eigen.iter().filter(|e| e.im == 0.0).collect();
            let full = dirs.iter().map(|e| e.vectors.len()).sum::<usize>() == n;
            dirs.sort_by(|x, y| x.vectors.len().cmp(&y.vectors.len()).then(y.re.total_cmp(&x.re)));
            if !full {
                let mut ls: Vec<f64> = dirs.iter().map(|e| e.re).collect();
                ls.sort_by(|x, y| y.total_cmp(x));
                return format!("対称（直交する向きへ {} 倍）", ls.iter().map(|&l| sig6(l)).collect::<Vec<_>>().join(" 倍と "));
            }
            let parts: Vec<String> = dirs
                .iter()
                .map(|e| match e.vectors.len() {
                    1 => format!("{} へ {} 倍", vector_text(&nice_vector(&e.vectors[0][..n])), sig6(e.re)),
                    _ => format!("それに直交する平面で {} 倍", sig6(e.re)),
                })
                .collect();
            format!("対称（直交する向き {}）", parts.join("、"))
        }
        // 正方でない行列（LX6・2.5）: 3×2 は平面を空間の中へ、2×3 は空間を平面へ
        Kind::General if m.rows == 3 && m.cols == 2 => "平面を空間の中へ写す（床の図が空間の中の平面へ動く）".into(),
        Kind::General if m.rows == 2 && m.cols == 3 => "空間を平面へ写す（床への射影のように）".into(),
        Kind::General => String::new(),
    }
}

/// 「x 軸」は助詞の前に空白を入れず、「直線 y = x」は入れる（「x 軸への」「直線 y = x への」）
fn spaced(name: &str) -> String {
    if name.starts_with("直線") { format!("{name} ") } else { name.to_string() }
}

/// 階数の文（LX4）。落ちていなければ「階数 2（単射・全射。逆行列がある）」。落ちていれば、潰れた先の像と、1 点に潰れる向きの核
/// 「階数 1: 平面が直線 Im A = span{(1, 2)} に潰れる。ker A = span{(2, −1)} の向きが 1 点に潰れる（単射でも全射でもない）」。
/// 張るベクトルは `@ker`・`Im` の行（`subspace_formula`）と同じもの。丸め誤差より大きい特異値を 0 とみなした階数（`RankHow::Approx`）は
/// 「階数 ≈ 1」「≈ span」と書き、`@rank` の行と同じ基準の文を括弧に足す
fn rank_text(label: &str, a: &Analysis) -> String {
    let m = &a.matrix;
    let (inj, surj) = (a.rank == m.cols, a.rank == m.rows);
    // 正方でない行列（LX6）だけが、片方だけになる（3×2 は単射で全射でない、2×3 は全射で単射でない）
    let what = match (inj, surj) {
        (true, true) => "単射・全射",
        (true, false) => "単射。全射でない",
        (false, true) => "全射。単射でない",
        (false, false) => "単射でも全射でもない",
    };
    let note = rank_note(m);
    let (eq, rank) = if note.is_empty() { ("=", format!("階数 {}", a.rank)) } else { ("≈", format!("階数 ≈ {}", a.rank)) };
    let tail = |extra: &str| if note.is_empty() { format!("（{what}{extra}）") } else { format!("（{what}{extra}。{note}）") };
    if inj {
        return format!("{rank}{}", tail(if surj { "。逆行列がある" } else { "" }));
    }
    let space = if m.cols == 2 { "平面" } else { "空間" };
    if a.rank == 0 {
        return format!("{rank}: すべての点が原点に写る{}", tail(""));
    }
    let red = m.reduce_judged().0;
    let span = |vs: Vec<Vec<f64>>| format!("span{{{}}}", vs.iter().map(|v| vector_text(&nice_vector(v))).collect::<Vec<_>>().join(", "));
    let to = if a.rank == 1 { "直線" } else { "平面" };
    // 3 次元の元の空間（LX6）では、核が直線か平面かを書く
    let ker = match (m.cols, m.cols - a.rank) {
        (3, 1) => "の向き（直線）",
        (3, _) => "の平面",
        _ => "の向き",
    };
    format!(
        "{rank}: {space}が{to} {} {eq} {} に潰れる。{} {eq} {} {ker}が 1 点に潰れる{}",
        op_name("Im", label),
        span(m.pivot_columns_of(&red)),
        op_name("ker", label),
        span(m.null_basis_of(&red)),
        tail("")
    )
}

/// 3 次元の倍率の文（LX6）: $3 \times 3$ は「体積 2 倍」（裏返りは LX2 の「裏返す（…）」の文。0 とみなせる行列式なら出さない）、
/// $3 \times 2$ は行列式が無いので「面積 $\sqrt{\det A^\top A} = \sigma_1\sigma_2$ 倍」。$2 \times 2$（面積は LX2 の動く行）と $2 \times 3$ は None
fn size_text(a: &Analysis) -> Option<String> {
    let m = &a.matrix;
    match (m.rows, m.cols) {
        (3, 3) => {
            let d = a.det?;
            let (value, _) = det_text(m, d);
            if d == 0.0 || value.starts_with('≈') {
                return None;
            }
            Some(format!("体積 {} 倍", sig6(d.abs())))
        }
        (3, 2) => {
            let area = if a.rank < 2 { 0.0 } else { a.svd.s.iter().take(2).product::<f64>() };
            Some(format!("面積 {} 倍（√det(AᵀA) = σ₁σ₂）", sig6(area)))
        }
        _ => None,
    }
}

/// 式の下の止まった文（種類・行列式と階数・固有値・特異値）。行列式は `det A` の行（`det_text`）、
/// 階数は `@rank` の行（`reduce_judged`・`rank_note`）と同じ言い切り方
pub fn texts(map: &LinearMap, a: &Analysis) -> Texts {
    let m = &a.matrix;
    let label = &map.label;
    let mut parts: Vec<String> = Vec::new();
    if let Some(d) = a.det {
        let (value, note) = det_text(m, d);
        let note = note.trim_end_matches('。');
        let det = op_name("det", label);
        parts.push(if note.is_empty() { format!("{det} {value}") } else { format!("{det} {value}（{note}）") });
        // 体積の倍率（3×3。LX6）は行列式のすぐ後ろ
        if let Some(v) = size_text(a) {
            parts.push(v);
        }
        // 負と言い切れる行列式（LX2 の 4）: 単位行列から連続に動かすと、det が正から負へ移る前に 0 を通る。3×3（LX6）は鏡に映した形になる
        if note.is_empty() && d < 0.0 {
            parts.push(if m.rows == 3 { "裏返す（鏡に映した形になる。裏返る前に 1 度潰れる）" } else { "裏返す（裏返る前に 1 度潰れる）" }.to_string());
        }
    } else if let Some(v) = size_text(a) {
        // 3×2 の面積の倍率（行列式は無い）
        parts.push(v);
    }
    parts.push(rank_text(label, a));
    // 固有値・特異値の文は LX3（[`eigen_text`]・[`singular_text`]）
    Texts { kind: kind_text(a), det_rank: parts.join(" · "), eigen: eigen_text(a), singular: singular_text(a) }
}

// ---- 図の部品（LX1。2.3） ----

/// 部品の役（画面が役ごとに色と太さを決める。2.3・D12）。番号は画面（`linearLayer.ts` の `ROLE`）と同じ
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// 格子の 1 つ目の族（x 一定の直線）
    GridU = 0,
    /// 格子の 2 つ目の族（y 一定の直線）
    GridV = 1,
    /// 単位正方形（塗りと縁）
    Square = 2,
    /// 単位円
    Circle = 3,
    /// 基底 e₁・e₂・e₃
    Basis1 = 4,
    Basis2 = 5,
    Basis3 = 6,
    /// 向きの分かる図形（F の字。LX2）
    Mark = 7,
    /// 固有ベクトル（LX3）
    Eigen = 8,
    /// 特異値の軸（LX3）
    Singular = 9,
    /// 核・像（LX4）
    Kernel = 10,
    Image = 11,
    /// 3D の部品（LX6）: 単位立方体の辺・単位球の円
    Cube = 12,
    Sphere = 13,
    /// 3D の $x = 0$・$y = 0$ の平面の格子（LX6・D8。既定では画面が出さない。⚙「3 つの座標平面の格子」）
    Planes = 14,
    /// 2 次形式の主軸（LX10。`quadratic_form.rs`）: 対称部分の固有ベクトルの直線と半軸の端の点。線形写像の行では使わない
    Axis = 15,
}

/// 部品の形。番号は画面（`linearLayer.ts` の `SHAPE`）と同じ
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// 線分（2 点ずつ）
    Lines = 0,
    /// 折れ線（NaN で切る）
    Strip = 1,
    /// 三角形（3 点ずつ）
    Fill = 2,
    /// 点
    Tips = 3,
}

/// 図の部品 1 つ。頂点は動かす前の位置（3 つずつ）。画面が $K(s)$ を掛けて動かす（`fixed` なら掛けない）
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub role: Role,
    pub shape: Shape,
    pub fixed: bool,
    pub points: Vec<f32>,
}

/// 族ごとの格子の線の本数の上限（D6。超える間は間隔を 2 倍にする）
pub const GRID_MAX_LINES: usize = 200;

/// 単位円の点の数（閉じるので 1 つ多く入れる）
pub const CIRCLE_POINTS: usize = 128;

/// 格子の範囲の倍率の上限（D6）。潰れる（$\sigma_{\min} = 0$）所を通るときはこの値。
/// $1/\sigma_{\min}$ は潰れる所で限りなく大きくなるので上限を置く。8 倍なら、ふつうの表示範囲（幅 20 ほど）と間隔 1 で族ごとに 161 本と
/// [`GRID_MAX_LINES`] に収まり、$s = 0$ の格子が背景の方眼と重なる（超えると間隔を 2 倍にして方眼とずれる）
pub const GRID_MAX_FACTOR: f64 = 8.0;

/// 1 段の道を調べる細かさ（等分の数。いちばん広げる所の近くは黄金分割で詰める）
const GRID_PATH_SAMPLES: usize = 64;

/// 格子の範囲の倍率 $f$（表示範囲の中心から $f$ 倍。D6）。**移行の道の全体で**、写した格子が画面（表示範囲）を埋めるように広げる
/// （2026-12-15 の区切りの直し。前は最後の $A$ の $\sigma_{\min}$ だけで決めていて、まっすぐの道で途中に縮む回転では途中の格子が画面の中ほどだけだった）。
/// - 道: 段ごとに、まっすぐ $(1-\tau)K_{j-1} + \tau K_j$ と、極分解があれば回転として $P(\tau)K_{j-1}$（LX9）の**両方**を調べ、大きいほう。
///   ⚙「動かし方」の切り替えは計算し直さない（画面が鍵に道を当てるだけ）ので、どの道を選んでも足りるようにする。
///   回転として動かす道では要る範囲より広くなるが、画面の外の線が増えるだけ（族ごとの本数は [`GRID_MAX_LINES`] まで）
/// - 正方の行列: 画面の角 $\mathbf q$ を $K(s)^{-1}$ で戻した点が格子の箱に入る最小の倍率（$K(s)$ の像が画面を覆う条件）。
///   $\sigma_{\min}$ の逆数だけでは、横長の画面を 90° 近く回すときや表示範囲の中心が原点でないときに足りない
/// - 正方でない行列（3×2・2×3）: 逆が無いので $1/\sigma_{\min}(K(s))$（行と列を元の大きさに切り出した $K(s)$ の特異値）
/// - 途中か最後で潰れる（まっすぐの道の潰れる $s$ がある・階数が落ちる）なら [`GRID_MAX_FACTOR`]。0 では割らない
/// 結果は $[1, 8]$ に丸める（$s = 0$ は $K = I$ で 1）
pub fn grid_factor(map: &LinearMap, dom: crate::mesh::Domain) -> f64 {
    let (rows, cols) = (map.rows, map.cols);
    let square = rows == cols;
    if square && !collapse_of(&map.factors).is_empty() {
        return GRID_MAX_FACTOR;
    }
    let need = |k: &Key| if square { cover_factor(k, rows, dom) } else { 1.0 / restricted_smin(k, rows, cols) };
    let mut worst = 1.0f64;
    for j in 0..map.keys.len() {
        let prev = if j == 0 { IDENTITY } else { map.keys[j - 1] };
        let next = map.keys[j];
        let straight = move |tau: f64| -> Key { std::array::from_fn(|i| (1.0 - tau) * prev[i] + tau * next[i]) };
        worst = worst.max(path_max(&|tau| need(&straight(tau))));
        if let Some(t) = map.turns.get(j).and_then(|t| t.as_ref()) {
            worst = worst.max(path_max(&|tau| need(&mul_key(&turn_key(t, tau), &prev))));
        }
        if !(worst < GRID_MAX_FACTOR) {
            return GRID_MAX_FACTOR;
        }
    }
    worst.clamp(1.0, GRID_MAX_FACTOR)
}

/// $g(\tau)$（$\tau \in [0, 1]$）の最大: 等分で探し、いちばん大きい点の両隣の間を黄金分割で詰める。NaN は無限大とみなす
fn path_max(g: &dyn Fn(f64) -> f64) -> f64 {
    let val = |tau: f64| {
        let v = g(tau);
        if v.is_nan() { f64::INFINITY } else { v }
    };
    let n = GRID_PATH_SAMPLES;
    let (mut best, mut at) = (f64::NEG_INFINITY, 0);
    for i in 0..=n {
        let v = val(i as f64 / n as f64);
        if v > best {
            (best, at) = (v, i);
        }
    }
    if !best.is_finite() {
        return best;
    }
    let (mut lo, mut hi) = (at.saturating_sub(1) as f64 / n as f64, (at + 1).min(n) as f64 / n as f64);
    let r = (5f64.sqrt() - 1.0) / 2.0;
    let (mut x1, mut x2) = (hi - r * (hi - lo), lo + r * (hi - lo));
    let (mut f1, mut f2) = (val(x1), val(x2));
    for _ in 0..40 {
        if f1 > f2 {
            (hi, x2, f2) = (x2, x1, f1);
            x1 = hi - r * (hi - lo);
            f1 = val(x1);
        } else {
            (lo, x1, f1) = (x1, x2, f2);
            x2 = lo + r * (hi - lo);
            f2 = val(x2);
        }
    }
    best.max(f1).max(f2)
}

/// 正方の $K$（鍵の左上 $n \times n$）の像が表示範囲を覆う最小の倍率: 表示範囲の角 $\mathbf q$ ごとに $\max_i \lvert(K^{-1}\mathbf q)_i - c_i\rvert / h_i$
/// （$c$ は中心、$h$ は半分の幅）。逆が無い（行列式が $10^{-12}\max(1, \lVert K\rVert_{\max})^n$ 以下）なら無限大。表示範囲が使えなければ $1/\sigma_{\min}$
fn cover_factor(k: &Key, n: usize, dom: crate::mesh::Domain) -> f64 {
    let c: Vec<f64> = (0..n).map(|i| (dom.lo[i] + dom.hi[i]) / 2.0).collect();
    let h: Vec<f64> = (0..n).map(|i| (dom.hi[i] - dom.lo[i]) / 2.0).collect();
    if !c.iter().chain(&h).all(|v| v.is_finite()) || h.iter().any(|&v| v <= 0.0) {
        return 1.0 / restricted_smin(k, n, n);
    }
    let at = |i: usize, j: usize| k[i * 3 + j];
    let big = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).fold(0.0f64, |m, (i, j)| m.max(at(i, j).abs()));
    // 逆行列（余因子 / 行列式）
    let (det, inv): (f64, Vec<f64>) = if n == 2 {
        let d = at(0, 0) * at(1, 1) - at(0, 1) * at(1, 0);
        (d, vec![at(1, 1), -at(0, 1), -at(1, 0), at(0, 0)])
    } else {
        let cof = |i: usize, j: usize| {
            let (r0, r1) = ((i + 1) % 3, (i + 2) % 3);
            let (c0, c1) = ((j + 1) % 3, (j + 2) % 3);
            at(r0, c0) * at(r1, c1) - at(r0, c1) * at(r1, c0)
        };
        // 逆行列の (i, j) は余因子の (j, i)
        (det3(k), (0..9).map(|idx| cof(idx % 3, idx / 3)).collect())
    };
    if !(det.abs() > 1e-12 * big.max(1.0).powi(n as i32)) {
        return f64::INFINITY;
    }
    let mut worst = 0.0f64;
    for corner in 0..1usize << n {
        let q: Vec<f64> = (0..n).map(|i| if corner >> i & 1 == 1 { c[i] + h[i] } else { c[i] - h[i] }).collect();
        for i in 0..n {
            let x = (0..n).map(|j| inv[i * n + j] * q[j]).sum::<f64>() / det;
            worst = worst.max((x - c[i]).abs() / h[i]);
        }
    }
    worst
}

/// 鍵の左上 rows × cols を切り出した行列の最小の特異値（$2 \times 2$・$3 \times 2$・$2 \times 3$ は小さい側の 2×2 のグラム行列、$3 \times 3$ は 3×3）
fn restricted_smin(k: &Key, rows: usize, cols: usize) -> f64 {
    let at = |i: usize, j: usize| k[i * 3 + j];
    if rows == 3 && cols == 3 {
        let s = Matrix::new(3, 3, k.to_vec()).svd().s;
        return s.iter().copied().fold(f64::INFINITY, f64::min);
    }
    // グラム行列（列が少なければ KᵀK、行が少なければ KKᵀ）。どちらも 2×2
    let g = |p: usize, q: usize| -> f64 {
        if cols <= rows { (0..rows).map(|i| at(i, p) * at(i, q)).sum() } else { (0..cols).map(|j| at(p, j) * at(q, j)).sum() }
    };
    let (a, b, d) = (g(0, 0), g(0, 1), g(1, 1));
    let lmin = (a + d) / 2.0 - (((a - d) / 2.0).powi(2) + b * b).sqrt();
    lmin.max(0.0).sqrt()
}

/// 間隔 `step` の整数倍で [lo, hi] に入るもの（0 は必ず入れる: 写した後の軸が見えるように）。本数が上限を超える間は間隔を 2 倍にする
fn grid_values(lo: f64, hi: f64, step: f64) -> Vec<f64> {
    let mut step = if step.is_finite() && step > 0.0 { step } else { 1.0 };
    let span = (hi - lo).max(0.0);
    while span / step + 1.0 > GRID_MAX_LINES as f64 {
        step *= 2.0;
    }
    let k0 = (lo / step - 1e-9).ceil() as i64;
    let k1 = (hi / step + 1e-9).floor() as i64;
    let mut out: Vec<f64> = (k0..=k1).map(|k| k as f64 * step).collect();
    if !out.iter().any(|&v| v == 0.0) {
        out.push(0.0);
    }
    out
}

// ---- 核と像（LX4）: 階数が落ちたときだけの部品 ----

/// 直線 `b + u d` を箱 `[x0, x1] × [y0, y1]` で切った u の区間（Liang–Barsky。交わらなければ None）
fn clip_line(b: [f64; 2], d: [f64; 2], bx: [f64; 4]) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
    for (p, q0, q1) in [(d[0], bx[0] - b[0], bx[1] - b[0]), (d[1], bx[2] - b[1], bx[3] - b[1])] {
        if p == 0.0 {
            if q0 > 0.0 || q1 < 0.0 {
                return None;
            }
            continue;
        }
        let (a, c) = (q0 / p, q1 / p);
        lo = lo.max(a.min(c));
        hi = hi.min(a.max(c));
    }
    (lo < hi).then_some((lo, hi))
}

/// 核の部品（役 `Kernel`。$2 \times 2$ で核が直線のとき）: 原点を通る核の直線（先）と、それに平行な直線の族（後。画面は先を太い破線、後を細い破線にする）。
/// 範囲は格子と同じ箱 `bx`。平行な線は、核の向きに交わる座標軸の上の、間隔 `step` の点を通す（移行 0 で方眼の交点を通る。
/// 族が [`GRID_MAX_LINES`] 本を超える間は間隔を 2 倍）。向きは見やすくした整数のベクトルにし、端の媒介変数を 2⁻¹⁰ の倍数に丸めるので、
/// 成分が整数の行列では端の点が f32 でちょうど表せ、写した線が 1 点にちょうど潰れる
fn kernel_parts(a: &Analysis, bx: [f64; 4], step: f64) -> Vec<Part> {
    let m = &a.matrix;
    // 元の空間が平面（2×2 と、LX6 の 3×2）で、核が直線のとき
    if m.cols != 2 || a.kernel.len() != 1 {
        return Vec::new();
    }
    let d = nice_vector(&a.kernel[0][..2]);
    let d = [d[0], d[1]];
    // 核の向きに交わる軸（y 成分が大きければ x 軸の上の点を通す）
    let axis = if d[1].abs() >= d[0].abs() { 0 } else { 1 };
    let base = |t: f64| if axis == 0 { [t, 0.0] } else { [0.0, t] };
    // 箱の角を通る線の、軸の上の位置の範囲
    let along = |p: [f64; 2]| if axis == 0 { p[0] - p[1] * d[0] / d[1] } else { p[1] - p[0] * d[1] / d[0] };
    let corners = [[bx[0], bx[2]], [bx[1], bx[2]], [bx[0], bx[3]], [bx[1], bx[3]]].map(along);
    let (t0, t1) = corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &t| (l.min(t), h.max(t)));
    let mut step = if step.is_finite() && step > 0.0 { step } else { 1.0 };
    while (t1 - t0) / step + 1.0 > GRID_MAX_LINES as f64 {
        step *= 2.0;
    }
    let snap = 1024.0;
    let segment = |b: [f64; 2]| -> Option<[f32; 6]> {
        let (lo, hi) = clip_line(b, d, bx)?;
        let (lo, hi) = ((lo * snap).ceil() / snap, (hi * snap).floor() / snap);
        (lo < hi).then(|| [(b[0] + lo * d[0]) as f32, (b[1] + lo * d[1]) as f32, 0.0, (b[0] + hi * d[0]) as f32, (b[1] + hi * d[1]) as f32, 0.0])
    };
    let mut out = Vec::new();
    if let Some(s) = segment([0.0, 0.0]) {
        out.push(Part { role: Role::Kernel, shape: Shape::Lines, fixed: false, points: s.to_vec() });
    }
    let family: Vec<f32> = ((t0 / step).ceil() as i64..=(t1 / step).floor() as i64).filter(|&j| j != 0).filter_map(|j| segment(base(j as f64 * step))).flatten().collect();
    if !family.is_empty() {
        out.push(Part { role: Role::Kernel, shape: Shape::Lines, fixed: false, points: family });
    }
    out
}

/// 像の部品（役 `Image`。動かさない = 行き先の側に置く。$2 \times 2$ で階数が落ちたとき）: 像の直線を、表示範囲の中心に近い所から
/// 表示範囲の対角線の長さだけ両側へ。階数 0 なら原点の点
fn image_parts(a: &Analysis, dom: crate::mesh::Domain) -> Vec<Part> {
    let m = &a.matrix;
    if m.rows != 2 || m.cols != 2 || a.rank >= 2 {
        return Vec::new();
    }
    if a.rank == 0 {
        return vec![Part { role: Role::Image, shape: Shape::Tips, fixed: true, points: vec![0.0, 0.0, 0.0] }];
    }
    let Some(u) = a.image.first() else { return Vec::new() };
    let c = [(dom.lo[0] + dom.hi[0]) / 2.0, (dom.lo[1] + dom.hi[1]) / 2.0];
    let r = (dom.hi[0] - dom.lo[0]).hypot(dom.hi[1] - dom.lo[1]);
    let mid = c[0] * u[0] + c[1] * u[1];
    let (lo, hi) = (mid - r, mid + r);
    let points = vec![(lo * u[0]) as f32, (lo * u[1]) as f32, 0.0, (hi * u[0]) as f32, (hi * u[1]) as f32, 0.0];
    vec![Part { role: Role::Image, shape: Shape::Lines, fixed: true, points }]
}

/// 図の部品（LX1: 格子・単位正方形・単位円・基底）。`dom` は表示範囲、`step` は格子の間隔（画面の 2D の方眼。0 以下なら 1）。
/// $2 \times 2$・$3 \times 2$ の部品は縦 0 の平面に置く（2D 表示でも 3D 表示でも同じ。2.5）。元の空間が 3 次元（$3 \times 3$・$2 \times 3$）なら
/// 空間の部品（[`parts3`]。LX6）。`flat`（2D 表示か）は今は使わない（3 次元の行列は 2D 表示では描かない。`lib.rs` の `linear_built`）
pub fn parts(map: &LinearMap, a: &Analysis, dom: crate::mesh::Domain, step: f64, flat: bool) -> Vec<Part> {
    let _ = flat;
    // 元の空間が 3 次元（3×3・2×3）なら空間の部品（LX6・D8）
    if map.cols == 3 {
        return parts3(map, a, dom, step);
    }
    let mut out = Vec::new();
    let f = grid_factor(map, dom);
    let range = |i: usize| {
        let c = (dom.lo[i] + dom.hi[i]) / 2.0;
        let h = (dom.hi[i] - dom.lo[i]) / 2.0 * f;
        (c - h, c + h)
    };
    let ((x0, x1), (y0, y1)) = (range(0), range(1));
    // 格子: x 一定の直線（族 0）と y 一定の直線（族 1）。1 本は端の 2 点（線形写像は直線を直線へ移す）
    let mut u = Vec::new();
    for x in grid_values(x0, x1, step) {
        u.extend([x as f32, y0 as f32, 0.0, x as f32, y1 as f32, 0.0]);
    }
    out.push(Part { role: Role::GridU, shape: Shape::Lines, fixed: false, points: u });
    let mut v = Vec::new();
    for y in grid_values(y0, y1, step) {
        v.extend([x0 as f32, y as f32, 0.0, x1 as f32, y as f32, 0.0]);
    }
    out.push(Part { role: Role::GridV, shape: Shape::Lines, fixed: false, points: v });
    // 核と像（LX4。階数が落ちたときだけ。範囲は格子と同じ）。3×2（LX6）の像は空間の中の直線か点
    out.extend(kernel_parts(a, [x0, x1, y0, y1], step));
    out.extend(if map.rows == 3 { image3_parts(a, dom) } else { image_parts(a, dom) });
    // 単位正方形: 塗り（三角形 2 枚）と縁（閉じた折れ線）
    let sq = [[0.0f32, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let fill: Vec<f32> = [0, 1, 2, 0, 2, 3].iter().flat_map(|&k| [sq[k][0], sq[k][1], 0.0]).collect();
    out.push(Part { role: Role::Square, shape: Shape::Fill, fixed: false, points: fill });
    let edge: Vec<f32> = [0, 1, 2, 3, 0].iter().flat_map(|&k| [sq[k][0], sq[k][1], 0.0]).collect();
    out.push(Part { role: Role::Square, shape: Shape::Strip, fixed: false, points: edge });
    // 向きの分かる図形（F の字。LX2。既定では画面が出さない。D3・D4）
    out.push(mark_part());
    // 単位円
    let circle: Vec<f32> = (0..=CIRCLE_POINTS)
        .flat_map(|k| {
            let t = std::f64::consts::TAU * (k % CIRCLE_POINTS) as f64 / CIRCLE_POINTS as f64;
            [t.cos() as f32, t.sin() as f32, 0.0]
        })
        .collect();
    out.push(Part { role: Role::Circle, shape: Shape::Strip, fixed: false, points: circle });
    // 基底: 原点からの線分と先の点（行き先は A の列ベクトル）
    for (role, e) in [(Role::Basis1, [1.0f32, 0.0, 0.0]), (Role::Basis2, [0.0, 1.0, 0.0])] {
        out.push(Part { role, shape: Shape::Lines, fixed: false, points: vec![0.0, 0.0, 0.0, e[0], e[1], e[2]] });
        out.push(Part { role, shape: Shape::Tips, fixed: false, points: e.to_vec() });
    }
    // 固有ベクトルと特異値の軸（LX3。既定では画面が出さない。D3）。固有の直線は格子の箱の角まで届く長さ
    out.extend(eigen_parts(a, (x0.abs().max(x1.abs())).hypot(y0.abs().max(y1.abs()))));
    out.extend(singular_parts(a));
    out
}

// ---- 3D の部品（LX6・D8）: 3×3・2×3（元の空間が 3 次元） ----

/// 3D の箱 `[lo, hi]³` の型（座標ごとに [下, 上]）
type Box3 = [[f64; 2]; 3];

/// 直線 `b + u d` を 3D の箱で切った u の区間（Liang–Barsky。交わらなければ None）
fn clip3(b: [f64; 3], d: [f64; 3], bx: Box3) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
    for i in 0..3 {
        let (q0, q1) = (bx[i][0] - b[i], bx[i][1] - b[i]);
        if d[i] == 0.0 {
            if q0 > 0.0 || q1 < 0.0 {
                return None;
            }
            continue;
        }
        let (u, v) = (q0 / d[i], q1 / d[i]);
        lo = lo.max(u.min(v));
        hi = hi.min(u.max(v));
    }
    (lo < hi).then_some((lo, hi))
}

fn dot3(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 箱の中の線分 `b + u d`（u の端を 2⁻¹⁰ の倍数に丸める。2D の核の線と同じく、成分が整数の行列で端の点が f32 でちょうど表せる）
fn segment3(b: [f64; 3], d: [f64; 3], bx: Box3, snap: bool) -> Option<[f32; 6]> {
    let (lo, hi) = clip3(b, d, bx)?;
    let (lo, hi) = if snap { ((lo * 1024.0).ceil() / 1024.0, (hi * 1024.0).floor() / 1024.0) } else { (lo, hi) };
    (lo < hi).then(|| {
        let p = |u: f64| [(b[0] + u * d[0]) as f32, (b[1] + u * d[1]) as f32, (b[2] + u * d[2]) as f32];
        let (s, e) = (p(lo), p(hi));
        [s[0], s[1], s[2], e[0], e[1], e[2]]
    })
}

/// 核の部品（役 `Kernel`。元の空間が 3 次元で階数が落ちたとき）。先の部品が原点を通る線（画面は太い破線）、後が平行な線（細い破線）。
/// - 核が直線: 原点を通る核の直線と、それに平行な直線。平行な線は、核の向きにいちばん交わる座標平面の 2 本の軸の上の、間隔 `step` の点を通す
///   （空間いっぱいに並べると線が多すぎて読めないので、2 本の軸の上だけ。どれも 1 点に潰れる）
/// - 核が平面: その平面の中の格子（間隔 `step`。平面全体が原点に潰れる）。原点を通る 2 本が先
fn kernel3_parts(a: &Analysis, bx: Box3, step: f64) -> Vec<Part> {
    if a.matrix.cols != 3 || a.rank == 0 {
        return Vec::new();
    }
    let part = |points: Vec<f32>| Part { role: Role::Kernel, shape: Shape::Lines, fixed: false, points };
    let mut out = Vec::new();
    match a.kernel.len() {
        1 => {
            let d = nice_vector(&a.kernel[0]);
            let d = [d[0], d[1], d[2]];
            if let Some(s) = segment3([0.0; 3], d, bx, true) {
                out.push(part(s.to_vec()));
            }
            let main = (0..3).max_by(|&i, &j| d[i].abs().total_cmp(&d[j].abs())).unwrap_or(2);
            let mut family = Vec::new();
            for ax in (0..3).filter(|&i| i != main) {
                for t in grid_values(bx[ax][0], bx[ax][1], step).into_iter().filter(|&t| t != 0.0) {
                    let mut b = [0.0; 3];
                    b[ax] = t;
                    family.extend(segment3(b, d, bx, true).into_iter().flatten());
                }
            }
            if !family.is_empty() {
                out.push(part(family));
            }
        }
        2 => {
            let (k1, k2) = (a.kernel[0], a.kernel[1]);
            let r = (0..3).map(|i| bx[i][0].abs().max(bx[i][1].abs()).powi(2)).sum::<f64>().sqrt();
            let along = |base: [f64; 3], dir: [f64; 3]| segment3(base, dir, bx, false);
            let main: Vec<f32> = [along([0.0; 3], k1), along([0.0; 3], k2)].into_iter().flatten().flatten().collect();
            if !main.is_empty() {
                out.push(part(main));
            }
            let mut family = Vec::new();
            for t in grid_values(-r, r, step).into_iter().filter(|&t| t != 0.0) {
                family.extend(along(k2.map(|x| x * t), k1).into_iter().flatten());
                family.extend(along(k1.map(|x| x * t), k2).into_iter().flatten());
            }
            if !family.is_empty() {
                out.push(part(family));
            }
        }
        _ => {}
    }
    out
}

/// 平面（原点を通り、正規直交の `u1`・`u2` が張る）を箱で切った凸多角形（平面の座標 (u1 の成分, u2 の成分) で、左回りに並べる）
fn plane_in_box(u1: &[f64; 3], u2: &[f64; 3], bx: Box3) -> Vec<[f64; 2]> {
    let n = [u1[1] * u2[2] - u1[2] * u2[1], u1[2] * u2[0] - u1[0] * u2[2], u1[0] * u2[1] - u1[1] * u2[0]];
    let corner = |k: usize| -> [f64; 3] { std::array::from_fn(|i| bx[i][(k >> i) & 1]) };
    let size = (0..3).map(|i| (bx[i][1] - bx[i][0]).powi(2)).sum::<f64>().sqrt();
    let mut pts: Vec<[f64; 2]> = Vec::new();
    let mut add = |p: [f64; 3]| {
        let q = [dot3(&p, u1), dot3(&p, u2)];
        if !pts.iter().any(|r| (r[0] - q[0]).hypot(r[1] - q[1]) <= 1e-9 * size) {
            pts.push(q);
        }
    };
    for k in 0..8 {
        for i in 0..3 {
            if (k >> i) & 1 == 1 {
                continue;
            }
            let (c0, c1) = (corner(k), corner(k | 1 << i));
            let (s0, s1) = (dot3(&n, &c0), dot3(&n, &c1));
            if s0 == 0.0 {
                add(c0);
            }
            if s1 == 0.0 {
                add(c1);
            }
            if (s0 < 0.0 && s1 > 0.0) || (s0 > 0.0 && s1 < 0.0) {
                let t = s0 / (s0 - s1);
                add(std::array::from_fn(|j| c0[j] + t * (c1[j] - c0[j])));
            }
        }
    }
    if pts.len() < 3 {
        return Vec::new();
    }
    let c = pts.iter().fold([0.0, 0.0], |s, p| [s[0] + p[0], s[1] + p[1]]).map(|v| v / pts.len() as f64);
    pts.sort_by(|p, q| (p[1] - c[1]).atan2(p[0] - c[0]).total_cmp(&(q[1] - c[1]).atan2(q[0] - c[0])));
    pts
}

/// 直線 `b + t d`（平面の座標）を、左回りの凸多角形で切った t の区間（Cyrus–Beck）
fn clip_polygon(b: [f64; 2], d: [f64; 2], poly: &[[f64; 2]]) -> Option<(f64, f64)> {
    let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
    for (k, p) in poly.iter().enumerate() {
        let q = poly[(k + 1) % poly.len()];
        // 内向きの法線（左回りなので辺の左）
        let nrm = [-(q[1] - p[1]), q[0] - p[0]];
        let num = nrm[0] * (b[0] - p[0]) + nrm[1] * (b[1] - p[1]);
        let den = nrm[0] * d[0] + nrm[1] * d[1];
        if den == 0.0 {
            if num < 0.0 {
                return None;
            }
            continue;
        }
        let t = -num / den;
        if den > 0.0 {
            lo = lo.max(t);
        } else {
            hi = hi.min(t);
        }
    }
    (lo < hi).then_some((lo, hi))
}

/// 像の部品（役 `Image`。動かさない）で、行き先が空間のとき（3×3・2×3・3×2。階数が列の数より小さいとき。LX6）:
/// 階数 0 は原点の点、像が直線なら表示範囲の中心に近い所から対角線の長さだけ両側へ、
/// 像が平面なら表示範囲（の箱）で切った多角形の縁（先の部品。画面は太線）と、中の線 5 本ずつ（後の部品。細線）
fn image3_parts(a: &Analysis, dom: crate::mesh::Domain) -> Vec<Part> {
    let m = &a.matrix;
    if a.rank >= m.cols {
        return Vec::new();
    }
    let fixed = |shape: Shape, points: Vec<f32>| Part { role: Role::Image, shape, fixed: true, points };
    if a.rank == 0 {
        return vec![fixed(Shape::Tips, vec![0.0, 0.0, 0.0])];
    }
    if a.image.len() == 1 {
        let u = a.image[0];
        let c: [f64; 3] = std::array::from_fn(|i| (dom.lo[i] + dom.hi[i]) / 2.0);
        let r = (0..3).map(|i| (dom.hi[i] - dom.lo[i]).powi(2)).sum::<f64>().sqrt();
        let mid = dot3(&c, &u);
        let points = [mid - r, mid + r].iter().flat_map(|&t| u.map(|x| (t * x) as f32)).collect();
        return vec![fixed(Shape::Lines, points)];
    }
    let (u1, u2) = (a.image[0], a.image[1]);
    let bx: Box3 = std::array::from_fn(|i| [dom.lo[i], dom.hi[i]]);
    let poly = plane_in_box(&u1, &u2, bx);
    if poly.is_empty() {
        return Vec::new();
    }
    let at = |p: [f64; 2]| -> [f32; 3] { std::array::from_fn(|i| (p[0] * u1[i] + p[1] * u2[i]) as f32) };
    let edge: Vec<f32> = poly.iter().chain(poly.first()).flat_map(|&p| at(p)).collect();
    let mut inner = Vec::new();
    for axis in 0..2 {
        // axis = 0: u1 の向きの線（u2 の成分が一定）、1: u2 の向きの線
        let other = 1 - axis;
        let (lo, hi) = poly.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| (l.min(p[other]), h.max(p[other])));
        for i in 1..=5 {
            let v = lo + (hi - lo) * i as f64 / 6.0;
            let mut b = [0.0; 2];
            b[other] = v;
            let mut d = [0.0; 2];
            d[axis] = 1.0;
            if let Some((t0, t1)) = clip_polygon(b, d, &poly) {
                let p = |t: f64| [b[0] + t * d[0], b[1] + t * d[1]];
                inner.extend(at(p(t0)));
                inner.extend(at(p(t1)));
            }
        }
    }
    let mut out = vec![fixed(Shape::Strip, edge)];
    if !inner.is_empty() {
        out.push(fixed(Shape::Lines, inner));
    }
    out
}

/// 単位球の円（3 つの大円と、緯線 z = ±0.5・±√3/2）。円ごとに NaN の点で切った折れ線
fn sphere_rings() -> Vec<f32> {
    let h = 3f64.sqrt() / 2.0;
    let rings: [(f64, f64, usize); 7] = [(1.0, 0.0, 0), (1.0, 0.0, 1), (1.0, 0.0, 2), (h, 0.5, 0), (h, -0.5, 0), (0.5, h, 0), (0.5, -h, 0)];
    let mut out = Vec::new();
    for (k, &(r, z, plane)) in rings.iter().enumerate() {
        if k > 0 {
            out.extend([f32::NAN; 3]);
        }
        for j in 0..=CIRCLE_POINTS {
            let t = std::f64::consts::TAU * (j % CIRCLE_POINTS) as f64 / CIRCLE_POINTS as f64;
            let (c, s) = (r * t.cos(), r * t.sin());
            // plane 0: z 一定の円（xy の大円と緯線）、1: x = 0 の大円（yz）、2: y = 0 の大円（zx）
            let p = match plane {
                0 => [c, s, z],
                1 => [0.0, c, s],
                _ => [s, 0.0, c],
            };
            out.extend(p.map(|v| v as f32));
        }
    }
    out
}

/// 3D の部品（LX6・D8）: 床（z = 0）の格子・x = 0 と y = 0 の平面の格子（役 `Planes`。既定では画面が出さない）・核と像・
/// 単位立方体の 12 本の辺・単位球の円・基底 3 本・固有ベクトルと特異値の軸。範囲は 2D と同じく表示範囲の f 倍（D6）
fn parts3(map: &LinearMap, a: &Analysis, dom: crate::mesh::Domain, step: f64) -> Vec<Part> {
    let f = grid_factor(map, dom);
    let bx: Box3 = std::array::from_fn(|i| {
        let c = (dom.lo[i] + dom.hi[i]) / 2.0;
        let h = (dom.hi[i] - dom.lo[i]) / 2.0 * f;
        [c - h, c + h]
    });
    let [[x0, x1], [y0, y1], [z0, z1]] = bx;
    let lines = |role: Role, points: Vec<f32>| Part { role, shape: Shape::Lines, fixed: false, points };
    let seg = |p: [f64; 3], q: [f64; 3]| [p[0] as f32, p[1] as f32, p[2] as f32, q[0] as f32, q[1] as f32, q[2] as f32];
    let mut out = Vec::new();
    // 床の格子（2D の格子と同じ 2 つの族）
    let u: Vec<f32> = grid_values(x0, x1, step).into_iter().flat_map(|x| seg([x, y0, 0.0], [x, y1, 0.0])).collect();
    let v: Vec<f32> = grid_values(y0, y1, step).into_iter().flat_map(|y| seg([x0, y, 0.0], [x1, y, 0.0])).collect();
    out.push(lines(Role::GridU, u));
    out.push(lines(Role::GridV, v));
    // x = 0 と y = 0 の平面の格子
    let mut planes = Vec::new();
    for y in grid_values(y0, y1, step) {
        planes.extend(seg([0.0, y, z0], [0.0, y, z1]));
    }
    for x in grid_values(x0, x1, step) {
        planes.extend(seg([x, 0.0, z0], [x, 0.0, z1]));
    }
    for z in grid_values(z0, z1, step) {
        planes.extend(seg([0.0, y0, z], [0.0, y1, z]));
        planes.extend(seg([x0, 0.0, z], [x1, 0.0, z]));
    }
    out.push(lines(Role::Planes, planes));
    // 核と像（LX4 を 3 次元に。階数が落ちたときだけ）
    out.extend(kernel3_parts(a, bx, step));
    out.extend(image3_parts(a, dom));
    // 単位立方体の 12 本の辺
    let corner = |k: usize| [(k & 1) as f64, ((k >> 1) & 1) as f64, ((k >> 2) & 1) as f64];
    let cube: Vec<f32> = (0..8).flat_map(|k| (0..3).filter(move |i| (k >> i) & 1 == 0).map(move |i| (k, k | 1 << i))).flat_map(|(p, q)| seg(corner(p), corner(q))).collect();
    out.push(lines(Role::Cube, cube));
    // 単位球の円
    out.push(Part { role: Role::Sphere, shape: Shape::Strip, fixed: false, points: sphere_rings() });
    // 基底 3 本
    for (role, e) in [(Role::Basis1, [1.0f32, 0.0, 0.0]), (Role::Basis2, [0.0, 1.0, 0.0]), (Role::Basis3, [0.0, 0.0, 1.0])] {
        out.push(Part { role, shape: Shape::Lines, fixed: false, points: vec![0.0, 0.0, 0.0, e[0], e[1], e[2]] });
        out.push(Part { role, shape: Shape::Tips, fixed: false, points: e.to_vec() });
    }
    // 固有ベクトルと特異値の軸（LX3。既定では画面が出さない）。固有の直線は箱の角まで届く長さ
    let reach = (0..3).map(|i| bx[i][0].abs().max(bx[i][1].abs()).powi(2)).sum::<f64>().sqrt();
    out.extend(eigen_parts(a, reach));
    out.extend(singular_parts(a));
    out
}

/// 向きの分かる図形（役 `Mark`。LX2・D4）: 単位正方形の中の「F」の字（縦の棒と横の棒 2 本の折れ線。NaN で切る）。
/// 左右対称でないので、$\det K(s) < 0$ の間は鏡文字になる（正方形と円は対称なので、形だけでは裏返りが見えない）
pub fn mark_part() -> Part {
    let n = f32::NAN;
    let points = vec![
        0.3, 0.15, 0.0, 0.3, 0.85, 0.0, 0.72, 0.85, 0.0, // 縦の棒と上の横の棒
        n, n, n, //
        0.3, 0.5, 0.0, 0.62, 0.5, 0.0, // 中の横の棒
    ];
    Part { role: Role::Mark, shape: Shape::Strip, fixed: false, points }
}

// ---- 固有ベクトルと特異値の軸（LX3） ----

/// 固有空間が全体か（$A = kI$。どの向きも固有ベクトル）
fn eigen_everywhere(a: &Analysis) -> Option<f64> {
    let n = a.matrix.rows;
    a.eigen.iter().find(|e| e.im == 0.0 && e.vectors.len() >= n).map(|e| e.re)
}

/// 固有ベクトルの部品（役 `Eigen`）: 実数の固有値の固有ベクトル $\mathbf v$（長さ 1）ごとに、$-\text{reach}\,\mathbf v$ 〜 $\text{reach}\,\mathbf v$ の直線と、
/// 点 $\mathbf v$（行き先は $\lambda\mathbf v$）。固有空間が全体（$A = kI$）なら空。実数でない固有値は線を出さない（D11）
pub fn eigen_parts(a: &Analysis, reach: f64) -> Vec<Part> {
    if a.matrix.rows != a.matrix.cols || eigen_everywhere(a).is_some() {
        return Vec::new();
    }
    let vs: Vec<[f64; 3]> = a.eigen.iter().filter(|e| e.im == 0.0).flat_map(|e| e.vectors.iter().copied()).collect();
    if vs.is_empty() {
        return Vec::new();
    }
    let lines: Vec<f32> = vs.iter().flat_map(|v| [-reach * v[0], -reach * v[1], -reach * v[2], reach * v[0], reach * v[1], reach * v[2]]).map(|x| x as f32).collect();
    let tips: Vec<f32> = vs.iter().flat_map(|v| v.map(|x| x as f32)).collect();
    vec![Part { role: Role::Eigen, shape: Shape::Lines, fixed: false, points: lines }, Part { role: Role::Eigen, shape: Shape::Tips, fixed: false, points: tips }]
}

/// 特異値が 1 つに決まる軸の番号（ほかの特異値と $10^{-9}\sigma_1$ 以内で重ならないもの。重なると軸が 1 つに決まらない）
fn distinct_singular(a: &Analysis) -> Vec<usize> {
    let s = &a.svd.s;
    let tol = 1e-9 * s.first().copied().unwrap_or(0.0);
    if s.first().is_none_or(|&v| v <= 0.0) {
        return Vec::new();
    }
    (0..s.len()).filter(|&i| (0..s.len()).all(|j| j == i || (s[i] - s[j]).abs() > tol)).collect()
}

/// 特異値の軸の部品（役 `Singular`）: $\mathbf v_i$（右特異ベクトル。単位円の上の直交する向き）を原点からの線分と点で。
/// 行き先 $A\mathbf v_i = \sigma_i\mathbf u_i$ が楕円の半軸になる（$s = 1$ のときだけ。6 章）。特異値が全部重なれば空
pub fn singular_parts(a: &Analysis) -> Vec<Part> {
    let v = &a.svd.v;
    let idx = distinct_singular(a);
    if idx.is_empty() || v.rows != a.matrix.cols {
        return Vec::new();
    }
    let col = |i: usize| -> [f32; 3] { std::array::from_fn(|r| if r < v.rows { v.at(r, i) as f32 } else { 0.0 }) };
    let lines: Vec<f32> = idx.iter().flat_map(|&i| {
        let c = col(i);
        [0.0, 0.0, 0.0, c[0], c[1], c[2]]
    }).collect();
    let tips: Vec<f32> = idx.iter().flat_map(|&i| col(i)).collect();
    vec![Part { role: Role::Singular, shape: Shape::Lines, fixed: false, points: lines }, Part { role: Role::Singular, shape: Shape::Tips, fixed: false, points: tips }]
}

/// 固有値の文（⚙「固有ベクトル」がオンのとき式の下に出す）:
/// 「固有値 1: (1, −1) の向き ／ 固有値 3: (1, 1) の向き」。$A = kI$ は「どの向きも固有ベクトル（k 倍）」、
/// 固有空間の次元が重複度より小さければ「固有ベクトルは 1 本だけ（対角化できない）」（`@eig` の行と同じ判定）、
/// 実数でない固有値 $re^{\pm i\theta}$ は「回転 θ と r 倍（実数の固有ベクトルは無い）」（D11）
pub fn eigen_text(a: &Analysis) -> String {
    let n = a.matrix.rows;
    if a.eigen.is_empty() {
        return String::new();
    }
    if let Some(k) = eigen_everywhere(a) {
        return format!("どの向きも固有ベクトル（{} 倍）", sig6(k));
    }
    let mut out: Vec<String> = Vec::new();
    // 3×3 で実数の固有値が 1 つ（固有ベクトル 1 本）と複素数の組なら、その直線は「回る軸」（D11・LX6）
    let axis = n == 3 && a.eigen.iter().any(|e| e.im != 0.0) && a.eigen.iter().filter(|e| e.im == 0.0).map(|e| e.vectors.len()).sum::<usize>() == 1;
    for e in &a.eigen {
        let mult = if e.mult > 1 { format!("（{} 重）", e.mult) } else { String::new() };
        if e.im == 0.0 {
            let dirs: Vec<String> = e.vectors.iter().map(|v| vector_text(&nice_vector(&v[..n]))).collect();
            let place = match dirs.len() {
                0 => String::new(),
                1 if axis => format!(": {} の向き（回る軸）", dirs[0]),
                1 => format!(": {} の向き", dirs[0]),
                _ => format!(": {} の張る平面（平面の中のどの向きも固有ベクトル）", dirs.join(", ")),
            };
            let short = if e.vectors.len() < e.mult {
                let ev = crate::linalg::Eigenvalue { re: e.re, im: e.im, mult: e.mult };
                if a.matrix.rows != a.matrix.cols || a.matrix.defect(&ev, e.vectors.len()) == crate::linalg::Defect::Unsure {
                    "（対角化できるかは、数値では決められません）".to_string()
                } else if e.vectors.len() == 1 { "（固有ベクトルは 1 本だけ。対角化できない）".to_string() } else { format!("（固有空間は {} 次元で、重複度より小さい。対角化できない）", e.vectors.len()) }
            } else {
                String::new()
            };
            out.push(format!("固有値 {}{mult}{place}{short}", sig6(e.re)));
        } else if e.im > 0.0 {
            // 共役の組は虚部が正のほうだけ
            let (r, th) = (e.re.hypot(e.im), e.im.atan2(e.re).to_degrees());
            let im = if (e.im - 1.0).abs() <= 1e-12 { "i".to_string() } else { format!("{}i", sig6(e.im)) };
            let value = if e.re.abs() <= 1e-12 * r { format!("±{im}") } else { format!("{} ± {im}", sig6(e.re)) };
            out.push(format!("固有値 {value}{mult}: 回転 {}° と {} 倍（実数の固有ベクトルは無い）", sig6(th), sig6(r)));
        }
    }
    out.join(" ／ ")
}

/// 特異値の文（⚙「特異値の軸」がオンのとき式の下に出す）: 「特異値 3, 1（単位円 → 半軸 3 と 1 の楕円）」。
/// 全部重なれば「単位円は半径 σ の円のまま」、階数が落ちれば潰れる先（線分・点）
pub fn singular_text(a: &Analysis) -> String {
    let s = &a.svd.s;
    let Some(&top) = s.first() else { return String::new() };
    // 丸め誤差の程度の特異値は 0 と書く
    let shown: Vec<f64> = s.iter().map(|&v| if v <= 1e-12 * top { 0.0 } else { v }).collect();
    let list = shown.iter().map(|&v| sig6(v)).collect::<Vec<_>>().join(", ");
    let three = a.matrix.cols == 3;
    let (unit, round) = if three { ("単位球", "球") } else { ("単位円", "円") };
    let positive: Vec<f64> = shown.iter().copied().filter(|&v| v > 0.0).collect();
    // 単位球が平面へ潰れる（2×3 と、3×3 の階数 2。LX6）: 楕円（円）の内側を埋める
    let flat = three && positive.len() == 2;
    let what = if positive.is_empty() {
        format!("{unit}が原点に潰れる")
    } else if flat {
        let axes: Vec<String> = positive.iter().map(|&v| sig6(v)).collect();
        if positive[0] - positive[1] <= 1e-9 * top { format!("{unit} → 半径 {} の円の内側", axes[0]) } else { format!("{unit} → 半軸 {} の楕円の内側", axes.join(" と ")) }
    } else if distinct_singular(a).is_empty() && positive.len() == shown.len() {
        format!("{unit}は半径 {} の{round}のまま", sig6(top))
    } else if positive.len() == 1 {
        format!("{unit} → 長さ {} の線分", sig6(2.0 * top))
    } else {
        let axes: Vec<String> = positive.iter().map(|&v| sig6(v)).collect();
        let shape = if positive.len() == 3 { "楕円体" } else { "楕円" };
        let axes = if axes.len() == 2 { axes.join(" と ") } else { axes.join(", ") };
        format!("{unit} → 半軸 {axes} の{shape}")
    };
    format!("特異値 {list}（{what}）")
}

/// 部品を画面へ渡す形にする: 部品ごとに [役, 形, 動かさないか, 始まり（点の番号）, 点の数] と、すべての点（3 つずつ）
pub fn pack_parts(parts: &[Part]) -> (Vec<u32>, Vec<f32>) {
    let mut index = Vec::with_capacity(parts.len() * 5);
    let mut points = Vec::new();
    for p in parts {
        index.extend([p.role as u32, p.shape as u32, p.fixed as u32, (points.len() / 3) as u32, (p.points.len() / 3) as u32]);
        points.extend_from_slice(&p.points);
    }
    (index, points)
}

/// 画面へ渡す鍵の並び: [n（2 か 3）, k, K₁ の 9 個, …, K_k の 9 個]
pub fn flat_keys(map: &LinearMap) -> Vec<f64> {
    let mut out = vec![map.rows.max(map.cols) as f64, map.keys.len() as f64];
    for k in &map.keys {
        out.extend_from_slice(k);
    }
    out
}
