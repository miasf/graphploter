//! ベクトルの極限（文書 2 `docs/plan-analysis.md` の X6。D13）: 中身が組（ベクトル）なら、成分ごとに 1 変数の極限（[`crate::limit`]）か
//! 多変数の極限（[`crate::multilimit`]）を求める。全部の成分が有限の値に近づけば、その組が結果。
//! 1 つでも発散・振動・違う値・判定できない成分があれば、その成分を名指しする（「2 つ目の成分が発散するので、極限はありません」）

use crate::eval::Program;
use crate::limit::{Behavior, Report};
use crate::multilimit::{MultiReport, PathState, Verdict};
use crate::value::{Approx, Shape, Shown, Values};
use num_complex::Complex64 as C;

/// 1 つの成分の極限
#[derive(Clone)]
pub enum Part {
    /// 1 変数の極限
    One(Report),
    /// 多変数の極限
    Multi(MultiReport),
}

/// 成分の極限の分類
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// 判定できない
    Unknown,
    /// 有限の値に近づく（多変数は「どの経路でも近づいて見える」）
    Finite(f64),
    /// 発散する（±∞。左右・経路で符号が違えば NaN）
    Diverges(f64),
    /// 振動する
    Oscillates,
    /// 左右・経路で違う有限の値に近づく
    Differ,
}

impl State {
    pub(crate) fn code(self) -> f64 {
        match self {
            State::Unknown => 0.0,
            State::Finite(_) => 1.0,
            State::Diverges(_) => 2.0,
            State::Oscillates => 3.0,
            State::Differ => 4.0,
        }
    }

    pub(crate) fn value(self) -> f64 {
        match self {
            State::Finite(v) | State::Diverges(v) => v,
            _ => f64::NAN,
        }
    }

    /// 極限が無いと言える（判定できないのとは別）
    fn fails(self) -> bool {
        matches!(self, State::Diverges(_) | State::Oscillates | State::Differ)
    }
}

impl Part {
    /// 成分の極限の分類（[`Report::value`]・[`MultiReport::value`] と同じ判定に、無い理由の種類を添える）
    pub fn state(&self) -> State {
        match self {
            Part::One(r) => {
                if let Ok(v) = r.value() {
                    return if v.is_finite() { State::Finite(v) } else { State::Diverges(v) };
                }
                // 使う側（片側・±∞ の極限は 1 つ、両側は 2 つ）
                let sides: Vec<Behavior> = match r.side {
                    -1 => vec![r.left],
                    1 => vec![r.right],
                    _ if r.target.is_infinite() => vec![if r.target < 0.0 { r.left } else { r.right }],
                    _ => vec![r.left, r.right],
                };
                let values: Vec<f64> = sides.iter().filter_map(|b| b.value()).collect();
                if values.iter().any(|v| v.is_infinite()) {
                    // 片側でも ±∞ なら有限の極限は無い（1/t の t → 0 は左 −∞・右 +∞）
                    let same = values.len() == sides.len() && values.iter().all(|v| *v == values[0]);
                    State::Diverges(if same { values[0] } else { f64::NAN })
                } else if values.len() == 2 {
                    State::Differ
                } else if sides.iter().any(|b| matches!(b, Behavior::Oscillates)) {
                    State::Oscillates
                } else {
                    State::Unknown
                }
            }
            Part::Multi(m) => match m.verdict {
                Verdict::LooksLike(v) => State::Finite(v),
                Verdict::Infinite(v) => State::Diverges(v),
                Verdict::Oscillates { .. } => State::Oscillates,
                Verdict::Differ { a, b } => {
                    let infinite = [a, b].iter().any(|&i| matches!(m.paths[i].state, PathState::Value(v) if v.is_infinite()));
                    if infinite { State::Diverges(f64::NAN) } else { State::Differ }
                }
                Verdict::Unknown => State::Unknown,
            },
        }
    }

    /// 有限の値に近づかない成分の、理由の文（多変数は根拠の経路と値。1 変数は空: 画面が左右の値を出す）
    pub(crate) fn detail(&self) -> String {
        match self {
            Part::Multi(m) => m.value().err().unwrap_or_default(),
            Part::One(_) => String::new(),
        }
    }

    /// [左の状態, 左の値, 右の状態, 右の値]（[`Behavior::pair`]。多変数は NaN）
    pub(crate) fn sides(&self) -> [f64; 4] {
        match self {
            Part::One(r) => {
                let [ls, lv] = r.left.pair();
                let [rs, rv] = r.right.pair();
                [ls, lv, rs, rv]
            }
            Part::Multi(_) => [f64::NAN; 4],
        }
    }
}

/// ベクトルの極限の結果（極限だけの行の図とパネル、式の中の値）
#[derive(Clone)]
pub struct VectorLimit {
    /// 極限の変数の名前（1 変数なら 1 つ）
    pub vars: Vec<String>,
    /// 近づく先（1 変数は ±∞ も）
    pub point: Vec<f64>,
    /// 向き（1 変数の片側極限。多変数は 0）
    pub side: i8,
    /// 数列の極限（n → ∞）
    pub sequence: bool,
    pub parts: Vec<Part>,
    /// 1 変数のとき、成分ごとの中身の命令列（変数は極限の変数 1 つ。図の曲線 $t \mapsto \mathbf F(t)$）。作れなければ None
    pub curve: Option<Vec<Program>>,
}

impl VectorLimit {
    /// 全部の成分が有限の値に近づくならその組。そうでなければ、最初に極限が無いと言える成分（無ければ最初の判定できない成分）を名指しした文
    pub fn value(&self) -> Result<Vec<f64>, String> {
        let states: Vec<State> = self.parts.iter().map(Part::state).collect();
        if let Some(k) = self.failed(&states) {
            return Err(self.reason(k, states[k]));
        }
        Ok(states.iter().map(|s| s.value()).collect())
    }

    /// 最初に極限が無いと言える成分。無ければ最初の判定できない成分。全部有限なら None
    fn failed(&self, states: &[State]) -> Option<usize> {
        states.iter().position(|s| s.fails()).or_else(|| states.iter().position(|s| !matches!(s, State::Finite(_))))
    }

    fn reason(&self, k: usize, state: State) -> String {
        let nth = format!("{} つ目の成分", k + 1);
        let multi = matches!(self.parts[k], Part::Multi(_));
        match state {
            State::Diverges(_) => format!("{nth}が発散するので、極限はありません"),
            State::Oscillates => format!("{nth}が振動するので、極限はありません"),
            State::Differ if multi => format!("{nth}が経路によって違う値に近づくので、極限はありません"),
            State::Differ => format!("{nth}の左極限と右極限が違うので、極限はありません"),
            State::Unknown | State::Finite(_) => format!("{nth}の極限を数値計算で判定できません"),
        }
    }

    /// 値の欄（V0）: 全部の成分が有限の値に近づくときだけ、その組（≈）
    pub fn values(&self) -> Option<Values> {
        let vs = self.value().ok()?;
        let items = vec![vs.into_iter().map(|v| Shown { approx: Approx::Real(v), exact: None }).collect()];
        Some(Values { shape: Shape::Tuple, items, total: 1, numeric: true })
    }

    /// 画面に渡す並び: `[変数の数 n, 近づく先 × n, 向き, 数列 (0/1), 成分の数 m, 名指しする成分（無ければ −1）,
    /// (状態, 値, 左の状態, 左の値, 右の状態, 右の値) × m]`。状態は 0 判定できない, 1 有限, 2 発散, 3 振動, 4 違う値。
    /// 左右は 1 変数だけ（[`Behavior::pair`] の 0 判定できない, 1 有限, 2 ±∞, 3 振動）。多変数は NaN
    pub fn flatten(&self) -> Vec<f64> {
        let states: Vec<State> = self.parts.iter().map(Part::state).collect();
        let mut out = vec![self.vars.len() as f64];
        out.extend(&self.point);
        out.extend([f64::from(self.side), f64::from(u8::from(self.sequence)), self.parts.len() as f64]);
        out.push(self.failed(&states).map_or(-1.0, |k| k as f64));
        for (p, s) in self.parts.iter().zip(&states) {
            out.extend([s.code(), s.value()]);
            out.extend(p.sides());
        }
        out
    }

    /// 結論の文（全部有限なら空）と、成分ごとの理由の文（改行区切り。1 + m 行）
    pub fn texts(&self) -> String {
        let mut lines = vec![self.value().err().unwrap_or_default()];
        lines.extend(self.parts.iter().map(|p| p.detail().replace('\n', " ")));
        lines.join("\n")
    }

    /// 図の曲線 $t \mapsto \mathbf F(t)$（1 変数で 2〜3 成分のとき）: 近づく先の前後の点（点ごとに 3 つ。途切れる所は NaN）。
    /// 2 成分と 2D 表示は高さ 0。数列は点ごとに NaN で区切る（画面が点で描く）。`size` は表示範囲の大きさ（遠すぎる点は描かない）
    pub fn curve_points(&self, flat: bool, size: f64) -> Vec<f32> {
        let Some(progs) = &self.curve else { return Vec::new() };
        if !(2..=3).contains(&progs.len()) || self.vars.len() != 1 {
            return Vec::new();
        }
        let a = self.point[0];
        let mut runs: Vec<Vec<f64>> = Vec::new();
        if self.sequence {
            runs.push((1..=256).map(f64::from).collect());
        } else if a.is_infinite() {
            // t = ±2^{k/16}（1/8 から 2^20 まで）。近づく先の側を後ろに
            runs.push((-48..=320).map(|k| a.signum() * 2f64.powf(f64::from(k) / 16.0)).collect());
        } else {
            // 前後 R = 4 max(1, |a|)（1 では短すぎて、近づく先の周りの小さな弧にしか見えなかった）
            let r = 4.0 * a.abs().max(1.0);
            for side in [-1.0, 1.0] {
                if self.side == 0 || f64::from(self.side) == side {
                    // 近づく先の近くを細かく（t = a ± R (k/256)²）
                    runs.push((0..256).map(|k| a + side * r * (f64::from(256 - k) / 256.0).powi(2)).collect());
                }
            }
        }
        let limit = 1e4 * size.max(1e-300);
        let mut out = Vec::new();
        for ts in &runs {
            let cols: Vec<Vec<C>> = progs
                .iter()
                .map(|p| {
                    let mut v = vec![C::default(); ts.len()];
                    p.eval_batch(&[ts], &mut v);
                    v
                })
                .collect();
            for i in 0..ts.len() {
                let mut p = [0f32; 3];
                let mut ok = true;
                for (k, col) in cols.iter().enumerate() {
                    let z = col[i];
                    ok &= z.im == 0.0 && z.re.is_finite() && z.re.abs() <= limit;
                    p[k] = crate::origin::pos32(z.re, k);
                }
                if flat {
                    p[2] = 0.0;
                }
                out.extend(if ok { p } else { [f32::NAN; 3] });
                if self.sequence {
                    out.extend([f32::NAN; 3]);
                }
            }
            out.extend([f32::NAN; 3]);
        }
        out
    }

    /// 極限の点（白丸）。全部の成分が有限の値に近づくときだけ
    pub fn mark(&self, flat: bool) -> Vec<f32> {
        match self.value() {
            Ok(vs) if (2..=3).contains(&vs.len()) && self.vars.len() == 1 && vs.iter().all(|v| (*v as f32).is_finite()) => {
                let z = if flat || vs.len() == 2 { 0.0 } else { crate::origin::pos32(vs[2], 2) };
                vec![crate::origin::pos32(vs[0], 0), crate::origin::pos32(vs[1], 1), z]
            }
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(left: Behavior, right: Behavior, target: f64, side: i8) -> Part {
        Part::One(Report {
            variable: "t".into(),
            target,
            side,
            left,
            right,
            defined: None,
            sequence: false,
            lesson: Vec::new(),
            convergence: None,
            cycle: Vec::new(),
            errors: [f64::NAN; 2],
            decay: None,
        })
    }

    #[test]
    fn states() {
        let v = Behavior::Value;
        assert_eq!(one(v(1.0), v(1.0), 0.0, 0).state(), State::Finite(1.0));
        assert!(matches!(one(v(f64::NEG_INFINITY), v(f64::INFINITY), 0.0, 0).state(), State::Diverges(x) if x.is_nan()));
        assert!(matches!(one(v(f64::INFINITY), Behavior::Unknown, 0.0, 0).state(), State::Diverges(x) if x.is_nan()));
        assert_eq!(one(v(0.0), v(1.0), 0.0, 0).state(), State::Differ);
        assert_eq!(one(Behavior::Oscillates, v(1.0), 0.0, 0).state(), State::Oscillates);
        assert_eq!(one(Behavior::Unknown, v(1.0), 0.0, 0).state(), State::Unknown);
        // 右極限だけ（t → 0⁺）
        assert_eq!(one(v(f64::INFINITY), v(2.0), 0.0, 1).state(), State::Finite(2.0));
    }

    #[test]
    fn naming_the_component() {
        let v = Behavior::Value;
        let make = |parts: Vec<Part>| VectorLimit { vars: vec!["t".into()], point: vec![0.0], side: 0, sequence: false, parts, curve: None };
        let ok = make(vec![one(v(1.0), v(1.0), 0.0, 0), one(v(0.0), v(0.0), 0.0, 0)]);
        assert_eq!(ok.value(), Ok(vec![1.0, 0.0]));
        assert_eq!(ok.flatten()[5], -1.0);
        let bad = make(vec![one(v(0.0), v(0.0), 0.0, 0), one(v(f64::NEG_INFINITY), v(f64::INFINITY), 0.0, 0)]);
        assert_eq!(bad.value(), Err("2 つ目の成分が発散するので、極限はありません".into()));
        // 判定できない成分より、極限が無いと言える成分を先に名指しする
        let mixed = make(vec![one(Behavior::Unknown, Behavior::Unknown, 0.0, 0), one(Behavior::Oscillates, Behavior::Oscillates, 0.0, 0)]);
        assert_eq!(mixed.value(), Err("2 つ目の成分が振動するので、極限はありません".into()));
        assert!(mixed.values().is_none());
    }
}
