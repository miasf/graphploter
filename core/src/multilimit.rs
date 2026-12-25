//! 多変数の極限（文書 2 `docs/plan-analysis.md` の X0。D8・D9・2.3）。
//!
//! 1 変数では左右の 2 方向から近づくだけだが、平面では近づき方が無数にある（直線・放物線・らせん…）。
//! 2 つの近づき方で違う値になれば、極限は存在しない。全部の近づき方を数値で試すことはできないので、「存在する」とは言わない
//! （言葉は 2.3 の表だけを使う: 「存在しません」「どの経路でも L に近づいて見えます」「判定できません」）。
//!
//! 点 $\mathbf a$ からのずれを $s \to 0^+$ で動かす経路（直線・べき）ごとに、1 変数の極限の判定（[`limit::behavior_of`]）をする。
//! 標本の位置は、ずれが浮動小数点で丸めなしに表せるように選ぶ（直線の向きの成分・べきの係数は 2 のべきの分数、
//! $s$ は 2 のべきと、その 3/2 倍）。点が原点でないと、近い所のずれ（$y = 2 + \frac12 (x - 1)^3$ の $\frac12 s^3$）は丸められて
//! 経路から外れる。丸めた点は別の経路（$y = 2$）の上にあり、違う値を拾って「存在しない」と言い間違えるので、そういう標本は使わない。
//!
//! 極限が 0 に近い所では、中身の桁落ちの雑音（$\frac{\sin(x+h)\cos(y+k) - \cdots}{\sqrt{h^2+k^2}}$ の分子）で、1 変数の判定が
//! 「振動」と出ることがある（点ごとの極限 X7 と同じ）。振動は「存在しない」の根拠にするので、なめらかな式の外挿
//! （[`limit::smooth_estimate`]）で値が出る経路は、その値にする。違う有限の値の経路があるときも、外挿の値で判定し直す（[`judge`]）。

use crate::eval::Program;
use crate::limit::{self, Behavior, STEPS};
use num_complex::Complex64 as C;

/// 経路の上の標本の 2 つの列の間隔: 2 のべきと、その 3/2 倍（`limit.rs` の `side_inputs` は 181/128 倍）。
/// 仮数の短い 3/2 にするのは、原点でない点でべきの経路のずれ $c\,s^3$ を丸めなしで表せる深さを保つため
/// （181/128 の 3 乗は仮数が 23 ビットになり、点 (1.5, 0) の $x - 1.5 = 2y^3$ では 9 個ほどしか標本が残らず「判定できない」になった）
const SCALES: [f64; 2] = [1.0, 1.5];
/// 多変数の極限の変数の数の上限（D8）
pub const MAX_VARS: usize = 3;

/// 2 つの値が、数値の誤差を見込んで同じか（方向微分 W1 と同じ幅: 相対 10⁻⁶、0 の近くは絶対 10⁻⁶。±∞ は同じ符号どうしだけ）
pub fn same(a: f64, b: f64) -> bool {
    crate::directional::same(a, b)
}

/// 経路の形。点 $\mathbf a$ からのずれを、$s \to 0^+$ の式で書く
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathKind {
    /// 半直線 $\mathbf a + s\,\mathbf d$。`dir` は向き（長さ 1 にしない。成分は 2 のべきの分数で、ずれを丸めなしに表せる）:
    /// 2 変数は傾き $0, \pm\frac14, \pm\frac12, \pm1, \pm2, \pm4$ と縦の向き（(1, ¼)・(½, 1) など）、3 変数は成分が −1, 0, 1 の整数の向き
    Line { dir: [f64; 3] },
    /// べき: 変数 `dep` のずれ $= c \times$（変数 `drv` のずれ）$^m$、変数 `drv` のずれ $= \pm s$（`sign`）。ほかの変数は点のまま
    Power { drv: usize, dep: usize, c: f64, m: i32, sign: f64 },
    /// 円の上の最大の山の頂上を追った経路（2 変数。文書 2 の X1。[`crate::multiradial`]）: 軸 `axis`（θ = axis·π/2）の向きのずれ $u = s$ と、
    /// 直交する向きのずれ $\sigma c\, u^m$（`sign` が σ）。形に合わなければ c, m は NaN
    Traced { axis: u8, sign: f64, c: f64, m: f64 },
}

impl PathKind {
    /// 経路の上の点のずれ（変数ごと。使わない成分は 0）
    pub fn offsets(&self, s: f64) -> [f64; 3] {
        match *self {
            PathKind::Line { dir, .. } => dir.map(|d| d * s),
            PathKind::Power { drv, dep, c, m, sign } => {
                let t = sign * s;
                let mut o = [0.0; 3];
                o[drv] = t;
                o[dep] = c * t.powi(m);
                o
            }
            PathKind::Traced { axis, sign, c, m } => crate::multiradial::traced_offsets(axis, sign, c, m, s),
        }
    }

    /// 少ない組（点ごとの極限で使う。図にも描く）に入るか: 2 変数は 45° ごとの半直線 8 本と、べき $m = 2$・$c = \pm1$ の 8 本、
    /// 3 変数は面・頂点の向きの半直線 14 本と、べき $c = 1$ の 12 本
    pub fn light(&self, n: usize) -> bool {
        match *self {
            PathKind::Line { dir } if n == 2 => dir[0] == 0.0 || dir[1] == 0.0 || dir[0].abs() == dir[1].abs(),
            PathKind::Line { dir } => dir.iter().filter(|v| **v != 0.0).count() != 2,
            PathKind::Power { c, m, .. } if n == 2 => m == 2 && c.abs() == 1.0,
            PathKind::Power { c, .. } => c == 1.0,
            PathKind::Traced { .. } => true,
        }
    }

    /// 画面に渡す 6 つの数: 直線 [1, 向き…, 0, 0]、べき [2, drv, dep, c, m, sign]、追った経路 [3, axis, sign, c, m, 0]
    pub fn flatten(&self) -> [f64; 6] {
        match *self {
            PathKind::Line { dir } => [1.0, dir[0], dir[1], dir[2], 0.0, 0.0],
            PathKind::Power { drv, dep, c, m, sign } => [2.0, drv as f64, dep as f64, c, f64::from(m), sign],
            PathKind::Traced { axis, sign, c, m } => [3.0, f64::from(axis), sign, c, m, 0.0],
        }
    }

    /// 経路の式（「y = x（x > 0）」「y − 2 = ½(x − 1)³（x < 1）」）
    pub fn describe(&self, vars: &[String], point: &[f64]) -> String {
        let n = vars.len();
        // 変数のずれ（点が 0 なら名前だけ）と、掛けるときの括弧つきの形
        let shift = |i: usize| -> String {
            match point[i] {
                a if a == 0.0 => vars[i].clone(),
                a if a < 0.0 => format!("{} + {}", vars[i], num(-a)),
                a => format!("{} − {}", vars[i], num(a)),
            }
        };
        let factor = |i: usize| if point[i] == 0.0 { vars[i].clone() } else { format!("({})", shift(i)) };
        let side = |i: usize, sign: f64| format!("（{} {} {}）", vars[i], if sign > 0.0 { ">" } else { "<" }, num(point[i]));
        let fixed = |i: usize| format!("{} = {}", vars[i], num(point[i]));
        match *self {
            PathKind::Line { dir } if n == 2 => {
                if dir[1] == 0.0 {
                    format!("{}{}", fixed(1), side(0, dir[0]))
                } else if dir[0] == 0.0 {
                    format!("{}{}", fixed(0), side(1, dir[1]))
                } else {
                    // 傾き m: 「y − 2 = x − 1」「y = ¼x」「y + 2 = −(x − 1)」
                    let m = dir[1] / dir[0];
                    let right = if m == 1.0 { shift(0) } else { format!("{}{}", coefficient(m), factor(0)) };
                    format!("{} = {right}{}", shift(1), side(0, dir[0]))
                }
            }
            PathKind::Line { dir: label } => {
                // 3 変数: 最初の 0 でない成分の変数で、ほかを表す（「y = x, z = 0（x > 0）」）
                let Some(d) = (0..n).find(|&i| label[i] != 0.0) else { return String::new() };
                let parts: Vec<String> = (0..n)
                    .filter(|&i| i != d)
                    .map(|i| match label[i] / label[d] {
                        r if r == 0.0 => fixed(i),
                        r if r > 0.0 => format!("{} = {}", shift(i), shift(d)),
                        _ => format!("{} = −{}", shift(i), factor(d)),
                    })
                    .collect();
                format!("{}{}", parts.join(", "), side(d, label[d]))
            }
            PathKind::Power { drv, dep, c, m, sign } => {
                let coef = coefficient(c);
                let power = match m {
                    2 => "²".to_string(),
                    3 => "³".to_string(),
                    m => format!("^{m}"),
                };
                let mut parts = vec![format!("{} = {coef}{}{power}", shift(dep), factor(drv))];
                parts.extend((0..n).filter(|&i| i != drv && i != dep).map(fixed));
                format!("{}{}", parts.join(", "), side(drv, sign))
            }
            PathKind::Traced { axis, sign, c, m } => crate::multiradial::describe_traced(axis, sign, c, m, vars, point),
        }
    }
}

/// 係数の書き方（1 は書かない、−1 は「−」、½・¼ は分数の文字）
fn coefficient(c: f64) -> String {
    match c {
        v if v == 1.0 => String::new(),
        v if v == -1.0 => "−".into(),
        v if v == 0.5 => "½".into(),
        v if v == -0.5 => "−½".into(),
        v if v == 0.25 => "¼".into(),
        v if v == -0.25 => "−¼".into(),
        v => num(v),
    }
}

/// 経路を調べた結果
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathState {
    /// 値（有限か ±∞）に近づく
    Value(f64),
    /// 振動する（その経路の極限が無い）
    Oscillates,
    /// 判定できない
    Unknown,
    /// 標本が取れない（経路の上で中身が定義されない・点の近くを丸めなしに表せない）。判定に数えない
    Undefined,
}

impl PathState {
    /// [状態 (0 判定できない, 1 有限, 2 ±∞, 3 振動, 5 標本が取れない), 値]
    fn pair(self) -> [f64; 2] {
        match self {
            PathState::Value(v) => [if v.is_finite() { 1.0 } else { 2.0 }, v],
            PathState::Oscillates => [3.0, f64::NAN],
            PathState::Unknown => [0.0, f64::NAN],
            PathState::Undefined => [5.0, f64::NAN],
        }
    }
}

/// 1 本の経路
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathResult {
    pub kind: PathKind,
    pub state: PathState,
}

/// 判定（2.3 の表）
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// 2 本の経路で違う値（有限の値どうし・有限と ±∞・+∞ と −∞）: 極限は存在しない。`a` は最初に値が出た経路、`b` はそれからいちばん離れた経路
    Differ { a: usize, b: usize },
    /// ある経路で振動する: 極限は存在しない
    Oscillates { path: usize },
    /// 数えた経路が全部同じ有限の値（中央値。経路の値の散らばりより小さければ 0）: どの経路でもこの値に近づいて見える
    LooksLike(f64),
    /// 数えた経路が全部同じ符号の ∞: どの経路でも発散して見える
    Infinite(f64),
    /// 判定できない（判定できない経路がある・経路が 1 本も数えられない）
    Unknown,
}

/// 多変数の極限の結果
#[derive(Clone, Debug, PartialEq)]
pub struct MultiReport {
    /// 極限の変数の名前（書いた名前）
    pub vars: Vec<String>,
    /// 近づく先
    pub point: Vec<f64>,
    pub paths: Vec<PathResult>,
    pub verdict: Verdict,
    /// 極座標の円の上の差の最大（2 変数で、比べる有限の値があるときだけ。文書 2 の X1）
    pub radial: Option<Box<crate::multiradial::Radial>>,
    /// 中身の標本の求め方（文書 2 の X4）
    pub sampling: Sampling,
}

/// 中身の標本の求め方（文書 2 の X4）
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Sampling {
    /// 中身を命令列にして、全部の経路を 1 回で計算した
    #[default]
    Program,
    /// 中身を命令列にできない（極限の変数を使う積分・Σ）ので、標本ごとに計算した（経路を減らし、円の上は間引いて調べる。[`analyze_sampled`]）
    Sampled,
    /// 標本ごとに計算して、計算量・時間の上限で打ち切った（調べた経路だけの結果）
    Cut,
}

impl MultiReport {
    /// 結果の値（V0）: 近づいて見えるときだけ、その値。そうでなければ理由の文
    pub fn value(&self) -> Result<f64, String> {
        match self.verdict {
            Verdict::LooksLike(v) => Ok(v),
            Verdict::Differ { a, b } => Err(format!(
                "極限は存在しません（{} に沿うと {}、{} に沿うと {}）",
                self.describe(a),
                state_text(self.paths[a].state),
                self.describe(b),
                state_text(self.paths[b].state)
            )),
            Verdict::Oscillates { path } => Err(format!("極限は存在しません（{} に沿うと振動します）", self.describe(path))),
            Verdict::Infinite(v) => Err(format!("極限は有限の値になりません（どの経路でも {} に発散して見えます）", infinity(v))),
            Verdict::Unknown if self.sampling == Sampling::Cut => {
                Err("多変数の極限を数値計算で判定できません（中身の計算が重く、計算量の上限で経路を調べるのを打ち切りました）".into())
            }
            Verdict::Unknown => Err("多変数の極限を数値計算で判定できません".into()),
        }
    }

    /// 経路 `i` の式
    pub fn describe(&self, i: usize) -> String {
        self.paths[i].kind.describe(&self.vars, &self.point)
    }

    /// 判定できない経路があるとき、判定できた経路が全部同じ有限の値ならその値（「判定できた経路はどれも 0」と添える）
    pub fn common(&self) -> Option<f64> {
        let mut values = self.paths.iter().filter_map(|p| match p.state {
            PathState::Value(v) => Some(v),
            _ => None,
        });
        let first = values.next()?;
        (first.is_finite() && values.all(|v| same(first, v))).then_some(first)
    }

    /// 画面に渡す並び: `[変数の数 n, 点 × n, 判定 (0 判定できない, 1 近づいて見える, 2 違う値, 3 振動, 4 発散), 値, 経路 a, 経路 b, 経路の数 P,
    /// (経路の形 6 個, 状態, 値) × P, 標本の求め方 (0 命令列, 1 標本ごと, 2 標本ごとで打ち切った)]`。
    /// 値は、近づいて見えるならその値、発散なら ±∞、判定できないなら判定できた経路の共通の値（無ければ NaN）。
    /// 経路 a・b は根拠の経路の番号（無ければ −1）
    pub fn flatten(&self) -> Vec<f64> {
        let mut out = vec![self.vars.len() as f64];
        out.extend(&self.point);
        let (code, value, a, b) = match self.verdict {
            Verdict::Unknown => (0.0, self.common().unwrap_or(f64::NAN), -1.0, -1.0),
            Verdict::LooksLike(v) => (1.0, v, -1.0, -1.0),
            Verdict::Differ { a, b } => (2.0, f64::NAN, a as f64, b as f64),
            Verdict::Oscillates { path } => (3.0, f64::NAN, path as f64, -1.0),
            Verdict::Infinite(v) => (4.0, v, -1.0, -1.0),
        };
        out.extend([code, value, a, b, self.paths.len() as f64]);
        for p in &self.paths {
            out.extend(p.kind.flatten());
            out.extend(p.state.pair());
        }
        out.push(match self.sampling {
            Sampling::Program => 0.0,
            Sampling::Sampled => 1.0,
            Sampling::Cut => 2.0,
        });
        out
    }

    /// 経路の式を改行で区切ったもの（画面の経路の一覧）
    pub fn texts(&self) -> String {
        (0..self.paths.len()).map(|i| self.describe(i)).collect::<Vec<_>>().join("\n")
    }
}

/// 経路の値の文（理由の文に使う）
fn state_text(s: PathState) -> String {
    match s {
        PathState::Value(v) if v.is_finite() => num(v),
        PathState::Value(v) => format!("{} に発散", infinity(v)),
        PathState::Oscillates => "振動".into(),
        PathState::Unknown | PathState::Undefined => "判定できません".into(),
    }
}

fn infinity(v: f64) -> &'static str {
    if v > 0.0 { "+∞" } else { "−∞" }
}

/// 数の文（有効 10 桁。負の数は −）
pub(crate) fn num(v: f64) -> String {
    let short = format!("{}", v.abs());
    let text = if short.len() <= 12 {
        short
    } else {
        let rounded: f64 = format!("{:.9e}", v.abs()).parse().unwrap_or(v.abs());
        format!("{rounded}")
    };
    if v < 0.0 { format!("−{text}") } else { text }
}

/// 調べる経路（`light` は点ごとの極限で使う少ない組 [`PathKind::light`]。文書 2 の X7 の 5）。
/// - 2 変数: 半直線 24 本（傾き $0, \pm\frac14, \pm\frac12, \pm1, \pm2, \pm4$ と縦の向き。角度の順）と、べき $y - b = c (x - a)^m$・
///   $x - a = c (y - b)^m$（$m = 2, 3$、$c = \pm1, \pm2, \pm\frac12$、ずらす変数の両側）48 本
/// - 3 変数: 半直線 26 本（立方体の面・辺・頂点の向き）と、座標の組ごとのべき $z - c_0 = \pm(x - a)^2$ など 24 本（両側）
pub fn paths(n: usize, light: bool) -> Vec<PathKind> {
    let mut out = Vec::new();
    if n == 2 {
        // 第 1 象限の 6 本（0°・14°・27°・45°・63°・76°）を 90° ずつ回す
        let quarter = [[1.0, 0.0], [1.0, 0.25], [1.0, 0.5], [1.0, 1.0], [0.5, 1.0], [0.25, 1.0]];
        for turn in 0..4 {
            for [x, y] in quarter {
                let [x, y] = (0..turn).fold([x, y], |[x, y]: [f64; 2], _| [-y, x]);
                out.push(PathKind::Line { dir: [x, y, 0.0] });
            }
        }
        for (drv, dep) in [(0, 1), (1, 0)] {
            for m in [2, 3] {
                for c in [1.0, -1.0, 2.0, -2.0, 0.5, -0.5] {
                    for sign in [1.0, -1.0] {
                        out.push(PathKind::Power { drv, dep, c, m, sign });
                    }
                }
            }
        }
    } else {
        // 向きの成分の 0 でない数ごとに: 面（1）・辺（2）・頂点（3）。同じ数の中は、負の成分の少ない順、
        // 次に前の座標を使う順（x 軸の正の向き・y 軸・z 軸・…。根拠の経路が「y = 0, z = 0（x > 0）」のような読みやすい経路になるように）
        for nonzero in 1..=3 {
            let mut dirs: Vec<[f64; 3]> = (0..27)
                .map(|code: i32| [code % 3, code / 3 % 3, code / 9].map(|k| f64::from(k) - 1.0))
                .filter(|d| d.iter().filter(|v| **v != 0.0).count() == nonzero)
                .collect();
            let key = |d: &[f64; 3]| (d.iter().filter(|v| **v < 0.0).count(), d.map(|v| v == 0.0), d.map(|v| v < 0.0));
            dirs.sort_by_key(key);
            out.extend(dirs.into_iter().map(|dir| PathKind::Line { dir }));
        }
        for (drv, dep) in [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)] {
            for c in [1.0, -1.0] {
                for sign in [1.0, -1.0] {
                    out.push(PathKind::Power { drv, dep, c, m: 2, sign });
                }
            }
        }
    }
    if light {
        out.retain(|k| k.light(n));
    }
    out
}

/// 中身を命令列にできないとき（標本ごとに積分・Σ を計算する。文書 2 の X4）に調べる、少ない経路:
/// - 2 変数: 45° ごとの半直線 8 本と、べき $y - b = (x - a)^2$・$x - a = (y - b)^2$ の両側 4 本
/// - 3 変数: 座標軸の正の向き 3 本・面の対角線 3 本・$(1, 1, 1)$ と $(-1, -1, -1)$ の半直線 8 本と、べき $y - b = (x - a)^2$ など 4 本
pub fn sampled_paths(n: usize) -> Vec<PathKind> {
    let mut out: Vec<PathKind> = if n == 2 {
        paths(2, false).into_iter().filter(|k| matches!(k, PathKind::Line { dir } if dir[0] == 0.0 || dir[1] == 0.0 || dir[0].abs() == dir[1].abs())).collect()
    } else {
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 1.0, 0.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, -1.0, -1.0]]
            .map(|dir| PathKind::Line { dir })
            .to_vec()
    };
    let powers: &[(usize, usize, f64)] =
        if n == 2 { &[(0, 1, 1.0), (0, 1, -1.0), (1, 0, 1.0), (1, 0, -1.0)] } else { &[(0, 1, 1.0), (1, 2, 1.0), (2, 0, 1.0), (0, 2, -1.0)] };
    out.extend(powers.iter().map(|&(drv, dep, sign)| PathKind::Power { drv, dep, c: 1.0, m: 2, sign }));
    out
}

/// 経路の上の標本の距離 $s$ の初め（`limit.rs` の `side_inputs` と同じ: 点の成分の大きさで決まる 2 のべき）
pub fn radius(point: &[f64]) -> f64 {
    let m = point.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
    2.0_f64.powi((0.25 * m).log2().floor() as i32)
}

/// 1 本の経路の標本の数（2 つの列 × [`STEPS`]）
pub const SAMPLES: usize = 2 * STEPS;

/// 経路の標本の点を、変数ごとの列にして `cols` に足す（経路ごとに 2 つの列 × [`STEPS`] 点）。`valid` には、ずれが丸めなしに
/// （か、相対 10⁻¹² 以内で）表せて、点そのものでない標本か を足す
pub(crate) fn push_samples(kinds: &[PathKind], point: &[f64], cols: &mut [Vec<f64>], valid: &mut Vec<bool>) {
    for kind in kinds {
        for scale in SCALES {
            for k in 0..STEPS {
                valid.push(path_point(kind, point, scale, k, cols));
            }
        }
    }
}

/// 経路 `kind` の、列 `scale` の深さ `k` の点を `cols` に足す。ずれが丸めなしに（か、相対 10⁻¹² 以内で）表せて、点そのものでないか
fn path_point(kind: &PathKind, point: &[f64], scale: f64, k: usize, cols: &mut [Vec<f64>]) -> bool {
    let s = radius(point) * scale * 0.5_f64.powi(k as i32);
    let o = kind.offsets(s);
    let mut ok = true;
    let mut moved = false;
    for i in 0..point.len() {
        let x = point[i] + o[i];
        let d = x - point[i];
        if !x.is_finite() || (d != o[i] && (d - o[i]).abs() > 1e-12 * o[i].abs()) {
            ok = false;
        }
        moved |= d != 0.0;
        cols[i].push(x);
    }
    ok && moved
}

/// 1 本の経路の判定（[`judge_path`]）
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Judged {
    pub state: PathState,
    /// 有限の値の誤差の見積もり（[`limit::error_of`]。値が有限でなければ NaN）
    pub error: f64,
    /// 浅い窓のなめらかな式の外挿の値と、その誤差の見積もり（出なければ None）
    pub shallow: Option<(f64, f64)>,
}

impl Judged {
    /// 標本を調べなかった経路（判定できない）
    pub(crate) const UNKNOWN: Judged = Judged { state: PathState::Unknown, error: f64::NAN, shallow: None };
}

/// 1 本の経路の判定と、浅い窓のなめらかな式の外挿（[`limit::smooth_estimate_within`]。出なければ None）。
/// `a`・`b` は 2 つの列の標本（使えない標本は NaN）
pub(crate) fn judge_path(a: &[f64], b: &[f64]) -> Judged {
    if a.iter().chain(b).all(|v| !v.is_finite()) {
        return Judged { state: PathState::Undefined, error: f64::NAN, shallow: None };
    }
    // 標本の大きさの 10⁻⁹ 倍より小さい値は、外挿の許す幅の中なので 0 にする（x²y/(x⁴ + y²) の 15° ほどの直線の外挿が 10⁻¹¹ になり、
    // 経路の一覧に「≈ −1.2 × 10⁻¹¹」と出ていた）
    let largest = a.iter().chain(b).filter(|v| v.is_finite()).fold(0.0_f64, |m, v| m.max(v.abs()));
    let tidy = |v: f64| if v.is_finite() && v.abs() <= 1e-9 * largest { 0.0 } else { v };
    let shallow = limit::smooth_estimate_within(a, b, 1e-9, true).or_else(|| limit::smooth_estimate_within(a, b, 1e-7, true)).map(tidy);
    let state = match limit::behavior_of(a, b) {
        Behavior::Value(v) if !v.is_finite() => PathState::Value(v),
        // 値がそろった所の標本には、s の項が 10⁻⁹ ほど残る。外挿の値と一致すれば、そちらにする（点ごとの極限 X7 と同じ）
        Behavior::Value(v) => PathState::Value(tidy(limit::smooth_estimate(a, b).filter(|&e| limit::same_value(v, e)).unwrap_or(v))),
        // 判定できない・振動と出た経路（桁落ちの雑音）は、外挿の値が出ればそれにする
        other => match shallow {
            Some(e) => PathState::Value(e),
            None if matches!(other, Behavior::Oscillates) => PathState::Oscillates,
            None => PathState::Unknown,
        },
    };
    let error = |v: f64| if v.is_finite() { limit::error_of(a, b, v) } else { f64::NAN };
    let error_of_state = match state {
        PathState::Value(v) => error(v),
        _ => f64::NAN,
    };
    Judged { state, error: error_of_state, shallow: shallow.map(|e| (e, error(e))) }
}

/// 3 変数（円の上の確かめ X1 が無い）で、同じとみなした経路の値どうしの差が、誤差の見積もりの和のこの倍を超えれば
/// 「近づいて見えます」と言わない（[`verdict_with`]）
const CLOSE_CALL: f64 = 4.0;

/// 経路ごとの結果から判定する（2.3）。値の誤差の見積もりは使わない（[`directional::same`](crate::directional::same) の幅で比べる）
pub fn verdict(states: &[PathState]) -> Verdict {
    verdict_with(states, &vec![f64::NAN; states.len()], false)
}

/// 経路ごとの結果と、有限の値の誤差の見積もり（`errors`。無ければ NaN）から判定する（2.3）。
/// 値どうしは [`crate::directional::agree`] で比べる: [`same`] の幅の中でも、差が誤差の見積もりより十分大きければ違う値（#317）。
/// `strict`（3 変数。2 変数は円の上の差の最大 X1 が後で確かめる）なら、同じとみなした値どうしでも、差が誤差の見積もりの和の
/// [`CLOSE_CALL`] 倍と丸めの程度（相対 10⁻¹²）を超える組があれば、近づいて見えるとは言わない（判定できない）。
/// 見積もりは標本の離れ方なので、同じ値に近づく経路どうしの差はその和の 1 倍ほどに収まる
pub(crate) fn verdict_with(states: &[PathState], errors: &[f64], strict: bool) -> Verdict {
    let counted: Vec<(usize, PathState)> =
        states.iter().copied().enumerate().filter(|(_, s)| *s != PathState::Undefined).collect();
    if counted.is_empty() {
        return Verdict::Unknown;
    }
    // ある経路で振動すれば、その経路の極限が無いので、極限は存在しない
    if let Some(&(path, _)) = counted.iter().find(|(_, s)| *s == PathState::Oscillates) {
        return Verdict::Oscillates { path };
    }
    let values: Vec<(usize, f64)> = counted
        .iter()
        .filter_map(|&(i, s)| match s {
            PathState::Value(v) => Some((i, v)),
            _ => None,
        })
        .collect();
    let Some(&(a, va)) = values.first() else { return Verdict::Unknown };
    // 最初に値が出た経路から、いちばん離れた値の経路（±∞ との違いは ∞ とみなす。同じ離れ方なら先の経路。
    // 離れ方の違いが数値の誤差（[`same`]）の中なら同じ離れ方とみなす: 標本ごとに積分する X4 では、y = x の 0.5 と y = −x の −0.5 が
    // 10⁻¹⁰ ほど違い、先の y = x でなく後の経路を根拠にしていた）
    let ea = errors.get(a).copied().unwrap_or(f64::NAN);
    let gap = |i: usize, v: f64| {
        if crate::directional::agree(va, ea, v, errors.get(i).copied().unwrap_or(f64::NAN)) {
            0.0
        } else if va.is_finite() && v.is_finite() {
            (v - va).abs()
        } else {
            f64::INFINITY
        }
    };
    let mut far: Option<(usize, f64)> = None;
    for &(i, v) in &values[1..] {
        let g = gap(i, v);
        if g > 0.0 && far.is_none_or(|(_, best)| g > best && !same(g, best)) {
            far = Some((i, g));
        }
    }
    if let Some((b, _)) = far {
        return Verdict::Differ { a, b };
    }
    if values.len() < counted.len() {
        return Verdict::Unknown;
    }
    if !va.is_finite() {
        return Verdict::Infinite(va);
    }
    if strict {
        let error = |i: usize| errors.get(i).copied().unwrap_or(f64::NAN);
        let close_call = values.iter().enumerate().any(|(k, &(i, v))| {
            values[k + 1..].iter().any(|&(j, w)| {
                let bound = CLOSE_CALL * (error(i) + error(j)) + 1e-12 * v.abs().max(w.abs());
                (v - w).abs() > bound
            })
        });
        if close_call {
            return Verdict::Unknown;
        }
    }
    let mut sorted: Vec<f64> = values.iter().map(|(_, v)| *v).collect();
    sorted.sort_by(f64::total_cmp);
    let (lo, hi) = (sorted[0], sorted[sorted.len() - 1]);
    let middle = sorted[sorted.len() / 2];
    // 経路の値の散らばりが値そのものより大きい（0 をはさむ・0 の経路がある）なら、0 と区別できない。
    // x²y²/(x² + y²) の経路の外挿は 0 と 10⁻⁴⁵ ほどの値に散らばり、真ん中の値をそのまま出すと「≈ 2.8 × 10⁻⁴⁵」になる
    Verdict::LooksLike(if (lo <= 0.0 && hi >= 0.0) || hi - lo >= middle.abs() { 0.0 } else { middle })
}

/// 中身の標本（実数にならない所・使えない標本は NaN）。`body` の変数は極限の変数の順
pub(crate) fn evaluate(body: &Program, cols: &[Vec<f64>], valid: &[bool]) -> Vec<f64> {
    let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
    let mut out = vec![C::default(); valid.len()];
    body.eval_batch(&refs, &mut out);
    out.into_iter().zip(valid).map(|(y, &ok)| if ok { limit::real_sample(y) } else { f64::NAN }).collect()
}

/// 標本（経路ごとに [`SAMPLES`] 個）から、経路ごとの結果と判定。有限の値の経路を全部、浅い窓の外挿の値（出たものだけ）に
/// した判定とくらべる（点ごとの極限 X7 の、左右が一致しない点を外挿で調べ直すのと同じ考え）:
/// - 違う有限の値の経路がある → 外挿の値の判定にする。極限が 0 の式でも、中身の桁落ちで、値がそろった所の標本
///   （`limit.rs` の `finite_estimate`）が 10⁻⁶ ほどずれたり、近づく先のすぐそばの偽の値にそろったりして、経路ごとに違う値に見えることがある
///   （全微分の定義の式 $\frac{f(x+h, y+k) - f - f_x h - f_y k}{\sqrt{h^2+k^2}}$ の点ごと）。経路の上で一定の値（$y = x$ の上の
///   $\frac{xy}{x^2+y^2}$）は外挿の値が出ない（同じ値が並ぶ）ので、そのまま違う値として残る
/// - どの経路でも同じ値 → 外挿の値の判定も同じ値のときだけ、そのまま。食い違えば（偽の値にそろった疑い）判定できない
pub(crate) fn judge(values: &[f64]) -> (Vec<PathState>, Verdict) {
    judge_paths(values, false)
}

/// [`judge`] の、`strict`（[`verdict_with`]。3 変数）を選べる形
fn judge_paths(values: &[f64], strict: bool) -> (Vec<PathState>, Verdict) {
    settle(values.chunks_exact(SAMPLES).map(|v| judge_path(&v[..STEPS], &v[STEPS..])).collect(), strict)
}

/// 経路ごとの判定と浅い窓の外挿の値（[`judge_path`]）から、経路ごとの結果と判定（[`judge`] の後半）
fn settle(judged: Vec<Judged>, strict: bool) -> (Vec<PathState>, Verdict) {
    let states: Vec<PathState> = judged.iter().map(|j| j.state).collect();
    let errors: Vec<f64> = judged.iter().map(|j| j.error).collect();
    let first = verdict_with(&states, &errors, strict);
    let finite = |s: PathState| matches!(s, PathState::Value(v) if v.is_finite());
    let smoothed = || -> (Vec<PathState>, Vec<f64>) {
        judged
            .iter()
            .map(|j| match (finite(j.state), j.shallow) {
                (true, Some((e, err))) => (PathState::Value(e), err),
                _ => (j.state, j.error),
            })
            .unzip()
    };
    match first {
        Verdict::Differ { a, b } if finite(states[a]) && finite(states[b]) => {
            let (smoothed, errors) = smoothed();
            let second = verdict_with(&smoothed, &errors, strict);
            (smoothed, second)
        }
        Verdict::LooksLike(v) => {
            let (smoothed, errors) = smoothed();
            match verdict_with(&smoothed, &errors, strict) {
                Verdict::LooksLike(w) if same(v, w) => (states, first),
                _ => (states, Verdict::Unknown),
            }
        }
        _ => (states, first),
    }
}

/// 多変数の極限 $\lim_{\mathbf x \to \mathbf a} f(\mathbf x)$。`body` の変数は極限の変数の順（`vars` は書いた名前）
pub fn analyze(body: &Program, vars: &[String], point: &[f64]) -> MultiReport {
    let kinds = paths(point.len(), false);
    let mut cols = vec![Vec::new(); point.len()];
    let mut valid = Vec::new();
    push_samples(&kinds, point, &mut cols, &mut valid);
    let (states, verdict) = judge_paths(&evaluate(body, &cols, &valid), point.len() == 3);
    let paths = kinds.into_iter().zip(states).map(|(kind, state)| PathResult { kind, state }).collect();
    let mut report = MultiReport { vars: vars.to_vec(), point: point.to_vec(), paths, verdict, radial: None, sampling: Sampling::Program };
    if point.len() == 2 {
        crate::multiradial::add_radial(&mut report, body);
    }
    report
}

/// 中身を命令列にできない（極限の変数を使う積分・Σ。標本ごとに計算する）多変数の極限（文書 2 の X4）。
/// 標本 1 つが重いので、[`analyze`] から次を変える:
/// - 経路は少ない組（[`sampled_paths`]。2 変数 12 本）。円の上の差の最大（X1。1 段 720 点 × 48 段）の代わりに、2 変数で経路が
///   「近づいて見える」ときだけ、間引いた確かめ（1 段 48 点 × 48 段まで。[`crate::multiradial::add_coarse_radial`]）をする
/// - 経路ごとに、浅い所から標本を求め、値が決まったら深い所を計算しない（[`crate::sampled::deepen`]）
/// - 計算量（`sampler` の残り）を、まだ調べていない経路に等分して配る。経路の途中で分け前を使い切ったら、その経路は判定できない。
///   時刻 `deadline`（[`crate::timing::now_ms`]）を過ぎたら、残りの経路は調べない
/// - 打ち切ったら（[`Sampling::Cut`]）、どの経路でも同じ値・同じ ∞ と出ても「判定できません」（違う値・振動の経路は、見つけた分で「存在しない」）
pub(crate) fn analyze_sampled(
    sampler: &mut impl crate::sampled::Sampler,
    vars: &[String],
    point: &[f64],
    deadline: f64,
) -> Result<MultiReport, String> {
    let kinds = sampled_paths(point.len());
    let mut judged = Vec::with_capacity(kinds.len());
    let mut cut = false;
    for (j, kind) in kinds.iter().enumerate() {
        if crate::timing::now_ms() > deadline {
            cut = true;
            break;
        }
        let total = sampler.left();
        let share = total / (kinds.len() - j);
        sampler.set_left(share);
        let mut eval = |from: usize, to: usize| -> Result<Option<Vec<f64>>, String> {
            if crate::timing::now_ms() > deadline {
                return Ok(None);
            }
            let mut cols = vec![Vec::with_capacity(2 * (to - from)); point.len()];
            let mut valid = Vec::with_capacity(2 * (to - from));
            for scale in SCALES {
                for k in from..to {
                    valid.push(path_point(kind, point, scale, k, &mut cols));
                }
            }
            // 使えない標本（丸められる点・点そのもの）は計算しない
            let keep: Vec<Vec<f64>> = cols.iter().map(|c| c.iter().zip(&valid).filter(|p| *p.1).map(|p| *p.0).collect()).collect();
            let Some(mut ys) = sampler.sample(&keep)?.map(Vec::into_iter) else { return Ok(None) };
            Ok(Some(valid.iter().map(|&ok| if ok { ys.next().unwrap_or(f64::NAN) } else { f64::NAN }).collect()))
        };
        let result = crate::sampled::deepen(&mut eval);
        let used = share.saturating_sub(sampler.left());
        sampler.set_left(total.saturating_sub(used));
        let ([a, b], stopped) = result?;
        cut |= stopped;
        judged.push(if stopped { Judged::UNKNOWN } else { judge_path(&a, &b) });
    }
    let examined = judged.len();
    let (states, mut verdict) = settle(judged, point.len() == 3);
    if cut && matches!(verdict, Verdict::LooksLike(_) | Verdict::Infinite(_)) {
        verdict = Verdict::Unknown;
    }
    let paths = kinds.into_iter().take(examined).zip(states).map(|(kind, state)| PathResult { kind, state }).collect();
    let sampling = if cut { Sampling::Cut } else { Sampling::Sampled };
    let mut report = MultiReport { vars: vars.to_vec(), point: point.to_vec(), paths, verdict, radial: None, sampling };
    crate::multiradial::add_coarse_radial(&mut report, sampler, deadline);
    Ok(report)
}

/// 多変数の極限だけの行（D9）: 結果と、図に描く中身
pub struct MultiLimit {
    pub report: MultiReport,
    /// 中身（変数は極限の変数の順）
    pub body: Program,
    /// 3D 表示の 2 変数の極限で、元の関数の曲面（極限の変数を横・奥の座標にした陽関数）。それ以外は None
    pub surface: Option<Box<crate::equation::Plot>>,
    /// 自分の経路を重ねて描くか（`views/approach.rs`。決まった経路の線・丸は描かない）
    pub own_paths: bool,
}

impl MultiLimit {
    /// 図に描く経路（全部の 72 本を描くと点の周りが線で埋まるので、少ない組 [`PathKind::light`] と、根拠の経路（違う値の 2 本・振動する 1 本））
    pub fn drawn(&self) -> Vec<usize> {
        let n = self.report.point.len();
        let reason: Vec<usize> = match self.report.verdict {
            Verdict::Differ { a, b } => vec![a, b],
            Verdict::Oscillates { path } => vec![path],
            _ => Vec::new(),
        };
        (0..self.report.paths.len()).filter(|&j| self.report.paths[j].kind.light(n) || reason.contains(&j)).collect()
    }

    /// 図に描く経路の線（点の列。経路の間は NaN）と、点ごとの値（その経路の極限の値。有限でなければ NaN）。
    /// 経路の上の点は、極限の変数を表示中の座標の順に置く（2 変数の 3D は 3 つ目を中身の値、2D は 0）。
    /// `radius` は経路の長さ（直線は向きの長さで割って、どの向きも同じ長さにする）、`lo`・`hi` は表示範囲（外の点は描かない）
    pub fn path_lines(&self, radius: f64, lo: [f64; 3], hi: [f64; 3], flat: bool) -> (Vec<f32>, Vec<f32>) {
        let n = self.report.point.len();
        let lift = n == 2 && !flat;
        let drawn = self.drawn();
        // s = R (j/64)² と、点の近くの 6 点
        let mut ss: Vec<f64> = (1..=64).rev().map(|j| radius * (f64::from(j) / 64.0).powi(2)).collect();
        let last = *ss.last().unwrap_or(&radius);
        ss.extend((1..=6).map(|i| last * 0.5_f64.powi(i)));
        let mut cols = vec![Vec::new(); n];
        for &j in &drawn {
            let p = &self.report.paths[j];
            let length = match p.kind {
                PathKind::Line { dir } => dir.iter().map(|v| v * v).sum::<f64>().sqrt(),
                PathKind::Power { .. } | PathKind::Traced { .. } => 1.0,
            };
            for &s in &ss {
                let o = p.kind.offsets(s / length);
                for i in 0..n {
                    cols[i].push(self.report.point[i] + o[i]);
                }
            }
        }
        let heights = if lift {
            let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
            let mut out = vec![C::default(); cols[0].len()];
            self.body.eval_batch(&refs, &mut out);
            out.into_iter().map(limit::real_sample).collect()
        } else {
            Vec::new()
        };
        let mut points = Vec::new();
        let mut values = Vec::new();
        for (row, &j) in drawn.iter().enumerate() {
            let p = &self.report.paths[j];
            if p.state == PathState::Undefined {
                continue;
            }
            let value = match p.state {
                PathState::Value(v) if v.is_finite() => v as f32,
                _ => f32::NAN,
            };
            for k in 0..ss.len() {
                let at = row * ss.len() + k;
                let mut q = [0.0; 3];
                for (i, slot) in q.iter_mut().enumerate().take(n) {
                    *slot = cols[i][at];
                }
                if lift {
                    q[2] = heights[at];
                } else if flat {
                    q[2] = 0.0;
                }
                let axes = if flat { 2 } else { 3 };
                let shown = (0..axes).all(|i| q[i].is_finite() && (lo[i]..=hi[i]).contains(&q[i]));
                points.extend(if shown { crate::origin::p32(q) } else { [f32::NAN; 3] });
                values.push(value);
            }
            points.extend([f32::NAN; 3]);
            values.push(f32::NAN);
        }
        (points, values)
    }

    /// 白丸の位置: 2 変数の 3D は経路の行き先 (a, b, 値)（同じ値は 1 つ）、そのほかは点 (a, b, c)（2D は (a, b, 0)）
    pub fn marks(&self, flat: bool) -> Vec<f32> {
        let p = &self.report.point;
        let base = [p[0], p[1], if p.len() == 3 && !flat { p[2] } else { 0.0 }];
        if p.len() != 2 || flat {
            return crate::origin::p32(base).to_vec();
        }
        let mut seen: Vec<f64> = Vec::new();
        for r in &self.report.paths {
            if let PathState::Value(v) = r.state {
                if v.is_finite() && !seen.iter().any(|w| same(*w, v)) && seen.len() < 24 {
                    seen.push(v);
                }
            }
        }
        seen.iter().flat_map(|v| crate::origin::p32([p[0], p[1], *v])).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_counts() {
        assert_eq!(paths(2, false).len(), 72);
        assert_eq!(paths(3, false).len(), 50);
        assert_eq!(paths(2, true).len(), 16);
        assert_eq!(paths(3, true).len(), 26);
    }

    #[test]
    fn descriptions() {
        let v = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let ps = paths(2, false);
        assert_eq!(ps[0].describe(&v(&["x", "y"]), &[0.0, 0.0]), "y = 0（x > 0）");
        assert_eq!(ps[3].describe(&v(&["x", "y"]), &[0.0, 0.0]), "y = x（x > 0）");
        assert_eq!(ps[3].describe(&v(&["x", "y"]), &[1.0, 2.0]), "y − 2 = x − 1（x > 1）");
        assert_eq!(ps[9].describe(&v(&["x", "y"]), &[1.0, -2.0]), "y + 2 = −(x − 1)（x < 1）");
        assert_eq!(ps[24].describe(&v(&["x", "y"]), &[0.0, 0.0]), "y = x²（x > 0）");
        let p = PathKind::Power { drv: 1, dep: 0, c: -0.5, m: 3, sign: -1.0 };
        assert_eq!(p.describe(&v(&["h", "k"]), &[0.0, 1.0]), "h = −½(k − 1)³（k < 1）");
        let q = paths(3, false);
        let diag = q.iter().find(|k| matches!(k, PathKind::Line { dir } if *dir == [1.0, 1.0, 1.0])).unwrap();
        assert_eq!(diag.describe(&v(&["x", "y", "z"]), &[0.0; 3]), "y = x, z = x（x > 0）");
        // 3 変数の直線は、x 軸の正の向きから
        assert_eq!(q[0].describe(&v(&["x", "y", "z"]), &[0.0; 3]), "y = 0, z = 0（x > 0）");
        assert_eq!(q[3].describe(&v(&["x", "y", "z"]), &[0.0; 3]), "y = 0, z = 0（x < 0）");
    }

    #[test]
    fn verdicts() {
        use PathState::*;
        // 0 と、0 と区別できない外挿の値（10⁻⁴⁵）は 0
        assert_eq!(verdict(&[Value(0.0), Value(2.8e-45), Value(1.1e-44)]), Verdict::LooksLike(0.0));
        assert_eq!(verdict(&[Value(1.0), Value(1.0), Value(1.0 + 1e-12), Undefined]), Verdict::LooksLike(1.0));
        assert_eq!(verdict(&[Value(1e-20), Value(1e-20)]), Verdict::LooksLike(1e-20));
        assert_eq!(verdict(&[Value(0.0), Value(0.5), Value(0.25)]), Verdict::Differ { a: 0, b: 1 });
        assert_eq!(verdict(&[Value(0.0), Oscillates]), Verdict::Oscillates { path: 1 });
        assert_eq!(verdict(&[Value(0.0), Unknown]), Verdict::Unknown);
        assert_eq!(verdict(&[Undefined, Undefined]), Verdict::Unknown);
        assert_eq!(verdict(&[Value(f64::INFINITY), Value(f64::INFINITY)]), Verdict::Infinite(f64::INFINITY));
        assert_eq!(verdict(&[Value(f64::INFINITY), Value(f64::NEG_INFINITY)]), Verdict::Differ { a: 0, b: 1 });
        // 誤差の見積もりと比べる（#317）: 10⁶ と 10⁶ + ½ は same の幅の中でも、見積もりより十分大きく違えば違う値
        let two = [Value(1e6), Value(1e6 + 0.5)];
        assert!(matches!(verdict(&two), Verdict::LooksLike(_)));
        assert_eq!(verdict_with(&two, &[0.0, 1e-4], false), Verdict::Differ { a: 0, b: 1 });
        assert!(matches!(verdict_with(&two, &[0.1, 0.1], false), Verdict::LooksLike(_)));
        // 3 変数（strict）: 同じとみなした値どうしでも、差が見積もりの和の 4 倍を超えれば判定できない
        let near = [Value(1.0), Value(1.0 + 1e-9)];
        assert!(matches!(verdict_with(&near, &[1e-11, 1e-11], false), Verdict::LooksLike(_)));
        assert_eq!(verdict_with(&near, &[1e-11, 1e-11], true), Verdict::Unknown);
        assert!(matches!(verdict_with(&near, &[1e-9, 1e-9], true), Verdict::LooksLike(_)));
    }

    #[test]
    fn numbers() {
        assert_eq!(num(0.5), "0.5");
        assert_eq!(num(-2.0), "−2");
        assert_eq!(num(1.0 / 3.0), "0.3333333333");
    }
}
