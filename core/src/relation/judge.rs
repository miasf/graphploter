//! 関係の判定の核（`docs/plan-relations.md` の RL5。文書 13）: 3 値の所属・ファイバー・反例の探し方。
//!
//! 実数の上ではすべての点は調べられないので、標本の点で反例を探す。守る決まり（指示書の 2.3・2.4・6 章）:
//! - **反例は点を示せるので確か**。前提が確かに入り、結論が確かに入らない（性質によっては確かに入る）点の組だけを反例にする。
//!   見つけた反例は、余白を 10 倍にした所属でもう一度確かめ、合わなければ捨てて探し続ける
//! - **境目の点（[`Tri::Edge`]）は、前提にも結論にも使わない**
//! - **前提に使う点は 2 種類だけ**: 標本の点そのもの（座標は f64 の値そのもの）で「入る」と決まった点と、
//!   等式の符号の変化を挟んで詰めた根（中間値の定理で、本物の点が幅 ρ の中にある）。符号を変えずに触れる根（|g| の極小）は
//!   証拠に使わない。根を前提にした結論は、ρ の箱の全体で同じ向きに決まるときだけ使う
//! - 近似を使った原子（max・min の等分点・数値の積分など。展開で注記か近似・数値の印が付いたもの）は、どちらの向きにも決めない。
//!   RL3 の等分点の ∃ は「入る」だけ、∀ は「入らない」だけを確かにする（[`Sure`]。否定の下では向きが入れ替わる）
//!
//! 反例が見つからなければ「反例なし」（[`Grade::NoCounterexample`]）とだけ言い、成り立つとは言わない。
//! 調べた例が 1 つも決まらなければ（全部が境目・前提の点が 1 つも無い）、「判定できない」（[`Grade::Unknown`]）にする

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::eval::{Params, Program, ProgramSet};
use crate::logic::{Lit, Op};
use crate::parser::{Expr, Formula, SetE};

use super::{Relation, Side};

/// 式の形で確かめる（RL6）
pub mod prove;
/// 判定を画面に渡す形（RL7）
pub mod screen;
/// 「写像か」の色分け（RL8）
pub mod fibres;

/// 判定全体の時間の上限 [ms]（超えたら、そこまでの結果にする）
pub const BUDGET_MS: f64 = 50.0;
/// 画面からの判定（[`screen::show_on`]）の時間の上限 [ms]（決めたこと 6。止まったときに 1 回だけ計算して結果を覚えるので、[`BUDGET_MS`] より長く使う。
/// x − y ∈ ℤ は WASM で 50 ms では 123 点のうち 110 点で途中までだった）
pub const SCREEN_BUDGET_MS: f64 = 200.0;
/// 時間の上限のうち、式の形の確かめ（[`prove::prove`]）に使ってよい割合（[`judge_with_proofs`]。ふつうの関係では 1 ms もかからない）
const PROOF_SHARE: f64 = 0.5;
/// 標本の点: 範囲の等間隔の点の数
const EVEN_SAMPLES: usize = 97;
/// 標本の点・ファイバーの走査に足す整数の数の上限
const MAX_INTEGERS: usize = 64;
/// ファイバーの走査の等間隔の点の数
const FIBRE_POINTS: usize = 257;
/// 平面の標本の格子（1 辺の点の数）
const PLANE_GRID: usize = 17;
/// 前提に使う代表の点の数の上限（ファイバー 1 本あたり）
const REPS: usize = 16;
/// 時間が足りないときの、推移律の中間の点の数（それでも足りなければ半分ずつ 2 まで減らす）
const REPS_SHORT: usize = 8;
/// 代表に足す、区間の中の整数の数の上限（区間 1 つあたり）
const REP_INTEGERS: usize = 8;
/// 範囲の外を探すとき: 端のすぐ外から範囲の長さ 1 つ分までは範囲の長さの 1/64 の等間隔（#288。x ≤ y ≤ x + 1 の端の近くの帯を飛ばさない）、
/// その先は等比の間隔で探すときの比と、届く所（範囲の長さの倍数）
const WIDE_NEAR: usize = 64;
const WIDE_RATIO: f64 = 1.5;
const WIDE_REACH: f64 = 1e6;
/// 不等式の余白 ε = 10⁻⁹ (1 + |左| + |右|)
const EPS_REL: f64 = 1e-9;
/// 等式の値を 0 とみなす丸めの幅 10⁻¹² (1 + |左| + |右|)（と、座標の丸めの分 ‖∇g‖·10⁻¹⁵ (1 + |座標|)）
const NOISE_REL: f64 = 1e-12;
const QUANT_REL: f64 = 1e-15;
/// 等式に「入る」: 値が丸めの幅の中で、曲線までの距離の見積もり |g| / ‖∇g‖ が 10⁻⁹ L 以下（L は範囲の長さ）
const TAU_IN: f64 = 1e-9;
/// 等式に「入らない」: 距離の見積もりが 10⁻³ L 以上
const TAU_OUT: f64 = 1e-3;
/// 「離れた 2 点」: 距離が 10⁻⁶ L より大きい
const SEPARATE: f64 = 1e-6;
/// 根の不確かさの上限（10⁻¹⁰ L。これより広く挟まないと符号が確かでなければ、その根は使わない）
const ROOT_RADIUS: f64 = 1e-10;
/// 勾配の差分の刻み 10⁻⁶ (L + |座標|)
const STEP_REL: f64 = 1e-6;
/// 反例をもう一度確かめるときの余白の倍率
const RECHECK: f64 = 10.0;
/// ∃・∀ を等分点で消すときの等分の数（RL3 の既定と同じ）と、範囲の無い ∃・∀ を探す既定の範囲（[`Indicator::of`]。判定は判定の範囲）
const QUANT_SAMPLES: usize = 24;
const QUANT_VIEW: (f64, f64) = (-5.0, 5.0);

/// 性質の番号（[`Report::verdicts`] の添字。2.7）
pub const EACH_HAS: usize = 0;
/// y は 1 つまで
pub const AT_MOST_ONE: usize = 1;
pub const INJECTIVE: usize = 2;
pub const SURJECTIVE: usize = 3;
pub const REFLEXIVE: usize = 4;
pub const IRREFLEXIVE: usize = 5;
pub const SYMMETRIC: usize = 6;
pub const ANTISYMMETRIC: usize = 7;
pub const TRANSITIVE: usize = 8;
/// 完全（どの 2 点も比べられる。a = b も含む）
pub const COMPLETE: usize = 9;

/// 3 値の所属
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tri {
    /// 確かに入る
    In,
    /// 確かに入らない
    Out,
    /// 境目（決められない）
    Edge,
}

impl Tri {
    fn flip(self) -> Tri {
        match self {
            Tri::In => Tri::Out,
            Tri::Out => Tri::In,
            Tri::Edge => Tri::Edge,
        }
    }
}

/// 原子のどちらの向きが確かか。近似した原子は片方だけか、どちらも確かでない
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sure {
    Both,
    /// 「入る」だけ確か（等分点で近似した ∃: 見つけた点が証拠）
    InOnly,
    /// 「入らない」だけ確か（等分点で近似した ∀）
    OutOnly,
    /// どちらも確かでない（展開で近似・数値の手続きを使った原子）
    Neither,
}

impl Sure {
    fn gate(self, t: Tri) -> Tri {
        match (self, t) {
            (Sure::Both, t) | (Sure::InOnly, t @ Tri::In) | (Sure::OutOnly, t @ Tri::Out) => t,
            _ => Tri::Edge,
        }
    }

    fn may_be_in(self) -> bool {
        matches!(self, Sure::Both | Sure::InOnly)
    }
}

/// 判定の格（2.3。数は画面に渡す値）
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grade {
    /// 判定できない
    Unknown = 0,
    /// 証明つき（RL6・FN0）
    Proved = 1,
    /// 反例あり（証拠の点）
    Refuted = 2,
    /// 反例なし（標本で調べた。証明ではない）
    NoCounterexample = 3,
    /// 見つからない（存在の主張で、相手が見つからなかった。無いことの証明ではない）
    NotFound = 4,
}

/// 性質 1 つの判定
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Verdict {
    pub grade: Grade,
    /// 証明の理由（1 全数・2 代入・3 核の形・4 引き戻した順序・5 値 = 式・6 階数。標本だけの判定はいつも 0。階数で示した ✗ は 6（[`prove`]））
    pub reason: u8,
    /// 証拠の点（性質ごとの並び。[`judge`] の説明）。使わない所は 0
    pub witness: [f64; 6],
}

impl Verdict {
    const UNKNOWN: Verdict = Verdict { grade: Grade::Unknown, reason: 0, witness: [0.0; 6] };
}

/// 判定の結果
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// 台の種類: 0 実数・1 平面・2 有限（FN0。全部の組を調べた）・3 有限の標本（要素が 128 個を超える。#287）
    pub carrier: u8,
    /// 左（定義域）の標本の範囲（平面は 1 つ目の座標）
    pub range: (f64, f64),
    /// 右（終域）の標本の範囲
    pub right_range: (f64, f64),
    /// 調べ終えた左の標本の点の数（時間の上限で止めたら `planned` より少ない。文に「途中まで」）
    pub samples: usize,
    /// 予定の左の標本の点の数
    pub planned: usize,
    /// 前提に使った点の組の数
    pub pairs: usize,
    /// 性質ごとの判定（番号は [`EACH_HAS`] など）
    pub verdicts: [Verdict; 10],
    /// 要素の次元（左, 右）: 実数の台は 1、平面の点は 2。証拠の並びをこの次元ごとに区切って読む（文書 13 の FN1。平面の点の有限集合）
    pub dims: (usize, usize),
    /// 照らし合わせ（2.3）で取り消した式の形の ✓ の記録（開発者向け。厳密値の道の「照らし合わせで捨てた」と同じ扱いで、画面には出さず console へ）
    pub rejected: Vec<String>,
}

impl Report {
    /// 画面に渡す数の並び: [台, lo, hi, 点の数, 組の数, (格, 理由, 証拠 6 個) × 10, 右の lo, 右の hi, 予定の点の数, 左の次元, 右の次元]（90 個）
    pub fn flatten(&self) -> Vec<f64> {
        let mut out = vec![self.carrier as f64, self.range.0, self.range.1, self.samples as f64, self.pairs as f64];
        for v in &self.verdicts {
            out.push(v.grade as u8 as f64);
            out.push(v.reason as f64);
            out.extend(v.witness);
        }
        out.extend([self.right_range.0, self.right_range.1, self.planned as f64, self.dims.0 as f64, self.dims.1 as f64]);
        out
    }

    /// 時間の上限で途中までになったか
    pub fn partial(&self) -> bool {
        self.samples < self.planned
    }
}

// ---------------------------------------------------------------------------
// 3 値の所属
// ---------------------------------------------------------------------------

/// 原子 1 つ（`左 関係 右`。g = 左 − 右）
#[derive(Debug, Clone)]
struct Atom {
    op: Op,
    sure: Sure,
    /// 変数ごとに、この原子が使うか
    uses: Vec<bool>,
}

/// 関係の 3 値の所属 χ(p, q)（2.4）。条件（台の所属を含む）を選言標準形にし、原子ごとに g = 左 − 右 を f64 で求める。
///
/// - 不等式: g < −ε なら入る、g > ε なら入らない、その間は境目（ε = 10⁻⁹ (1 + |左| + |右|)）。
///   座標が全部「特別な点」（整数・台の端）で g がちょうど 0.0 なら、書かれた不等号どおり
/// - 等式: 値が丸めの幅の中で、曲線までの距離の見積もり d = |g| / ‖∇g‖（勾配は片側の差分）が 10⁻⁹ L 以下なら入る、
///   d が 10⁻³ L 以上なら入らない。g がちょうど 0 なら入る、周りで値が変わらず g ≠ 0 なら入らない（⌊x⌋ = ⌊y⌋）
/// - ≠ は等式の逆。値が定義されない（NaN・無限大）原子は、周りの点でも全部定義されなければ入らない、そうでなければ境目
/// - かたまりは全部入れば入る・1 つでも入らなければ入らない。全体は 1 つでも入れば入る・全部入らなければ入らない。ほかは境目
///
/// 点に不確かさ ρ（根の幅）があるときは、不等式は ρ の箱の角でも同じ向きのときだけ、等式は d ± |ρ| で決める
pub struct Indicator {
    nv: usize,
    /// 原子ごとの左辺・右辺（2 m 個の式。原子が無ければ None）
    set: Option<ProgramSet>,
    atoms: Vec<Atom>,
    /// かたまり（原子の番号。不等式を先に並べる）
    clauses: Vec<Vec<usize>>,
    /// 範囲の長さ L（距離のしきい値に使う）
    scale: f64,
    /// 台の端（特別な点）
    ends: Vec<f64>,
    regs: RefCell<Vec<f64>>,
}

impl Indicator {
    /// 関係の所属（台 `(x, y) ∈ A × B` の所属を含む）。変数は左右の変数（2 つか 4 つ）
    pub fn of(r: &Relation, params: &Params) -> Result<Indicator, String> {
        let mut ends = Vec::new();
        for side in [&r.left, &r.right] {
            if let Some(s) = &side.set {
                hull(s, params, 0, &mut ends);
            }
        }
        Self::build(r, params, ends, QUANT_VIEW)
    }

    /// `view` は、範囲の無い ∃・∀ を等分点で探す範囲（判定の範囲。[`crate::logic::QuantOptions::view`]）
    fn build(r: &Relation, params: &Params, ends: Vec<f64>, view: (f64, f64)) -> Result<Indicator, String> {
        let vars: Vec<String> = r.left.vars.iter().chain(&r.right.vars).cloned().collect();
        let mut parts = Vec::new();
        for side in [&r.left, &r.right] {
            if let Some(s) = &side.set {
                parts.push(Formula::In(point_of(&side.vars), s.clone()));
            }
        }
        parts.push(r.cond.clone());
        let f = if parts.len() == 1 { parts.remove(0) } else { Formula::And(parts) };
        Self::from_formula(&f, &vars, params, ends, view)
    }

    /// 論理式の所属（変数は `vars`）。∃・∀（合成 S ∘ R・像の中間の点など。RL3・RL4）は、選言標準形にする前に消す（2.4・RL5 の (1)）。
    /// 消せなければ誤り（判定は全部「判定できない」になる）。等分点の近似で消したとき（注記が付いたとき）は、
    /// 近似の節を含む原子をどちらの向きにも決めない（[`Sure::Neither`]。放物線の補間の最小は、標本の点の値より下がりうる）
    fn from_formula(f: &Formula, vars: &[String], params: &Params, ends: Vec<f64>, view: (f64, f64)) -> Result<Indicator, String> {
        let f = crate::expand::expand_big(f, params)?;
        let lookup = crate::expand::set_def;
        let (f, swept) = if crate::logic::has_quantifier(&f, &lookup) {
            let opts = crate::logic::QuantOptions { samples: QUANT_SAMPLES, view, coords: Vec::new(), ranges: Vec::new() };
            let (g, notes) = crate::logic::eliminate(&f, params, &opts, &lookup)?;
            (g, !notes.is_empty())
        } else {
            (f, false)
        };
        let normal = crate::logic::clauses(&f, vars, &lookup)?;
        let names: Vec<&str> = vars.iter().map(String::as_str).collect();
        let mut lits: Vec<Lit> = Vec::new();
        let mut atoms: Vec<Atom> = Vec::new();
        let mut progs = Vec::new();
        let mut clauses = Vec::new();
        for clause in normal {
            let mut idx: Vec<usize> = Vec::new();
            for lit in clause {
                let k = match lits.iter().position(|l| *l == lit) {
                    Some(k) => k,
                    None => {
                        // 展開で近似（max・min の等分点・数値の積分など）を使ったら、その原子はどちらの向きにも決めない
                        let saved = crate::expand::begin_watch();
                        let sides = crate::expand::expand(&lit.l, params).and_then(|l| Ok((l, crate::expand::expand(&lit.r, params)?)));
                        let approx = crate::expand::end_watch(saved) || (swept && (has_sweep(&lit.l) || has_sweep(&lit.r)));
                        let (l, r) = sides?;
                        let pl = Program::compile_with(&l, &names, params)?;
                        let pr = Program::compile_with(&r, &names, params)?;
                        // 点の所属は数にしてしまい、描く式に残らない。ここで数えないと、スライダーを動かしても行が計算し直されない
                        crate::expand::note_params(pl.used_params());
                        crate::expand::note_params(pr.used_params());
                        let uses = (0..vars.len()).map(|v| pl.uses_var_index(v) || pr.uses_var_index(v)).collect();
                        atoms.push(Atom { op: lit.op, sure: if approx { Sure::Neither } else { Sure::Both }, uses });
                        progs.push(pl);
                        progs.push(pr);
                        lits.push(lit);
                        lits.len() - 1
                    }
                };
                if !idx.contains(&k) {
                    idx.push(k);
                }
            }
            // 不等式を先に（等式は勾配の計算が要るので、ほかの原子で「入らない」と決まれば計算しない）
            idx.sort_by_key(|&k| matches!(atoms[k].op, Op::Eq | Op::Ne));
            clauses.push(idx);
        }
        let set = (!progs.is_empty()).then(|| ProgramSet::new(&progs));
        Ok(Indicator { nv: vars.len(), set, atoms, clauses, scale: 10.0, ends, regs: RefCell::new(Vec::new()) })
    }

    /// 範囲の長さ L（等式の距離のしきい値・離れた 2 点の決まりに使う。既定は 10）
    pub fn with_scale(mut self, l: f64) -> Indicator {
        if l.is_finite() && l > 0.0 {
            self.scale = l;
        }
        self
    }

    /// 範囲の長さ L
    pub fn scale(&self) -> f64 {
        self.scale
    }

    /// χ(p, q)。p・q は左右の点（1 成分か 2 成分）。座標は f64 の値そのもの（不確かさ 0）
    pub fn test(&self, p: &[f64], q: &[f64]) -> Tri {
        self.test_with_margin(p, q, 1.0)
    }

    /// 余白を `margin` 倍にした χ(p, q)（反例をもう一度確かめる。境目の幅が広がる）
    pub fn test_with_margin(&self, p: &[f64], q: &[f64], margin: f64) -> Tri {
        let v: Vec<f64> = p.iter().chain(q).copied().collect();
        if v.len() != self.nv {
            return Tri::Edge;
        }
        self.test_at(&v, &vec![0.0; self.nv], margin, None)
    }

    /// 点 v（不確かさ ρ。座標ごと）の所属。`forced` は、符号の変化で詰めた根の原子（本物の点で成り立つので、入るとみなす）
    fn test_at(&self, v: &[f64], rho: &[f64], m: f64, forced: Option<usize>) -> Tri {
        let center = self.values(v);
        Probe::new(self, v, rho, m, center, true).relation(forced)
    }

    /// 標本の点の並び（点ごとに nv 個。不確かさ 0・余白 1）の所属を、まとめて計算する
    fn classify_many(&self, pts: &[f64]) -> Vec<Tri> {
        let nv = self.nv;
        let n = pts.len() / nv;
        let m2 = 2 * self.atoms.len();
        let vals = self.values_many(pts);
        let at = |i: usize| if m2 == 0 { &vals[0..0] } else { &vals[i * m2..(i + 1) * m2] };
        let mut out = vec![Tri::Edge; n];
        let mut later = Vec::new();
        for (i, o) in out.iter_mut().enumerate() {
            match self.quick(at(i), &pts[i * nv..(i + 1) * nv]) {
                Some(t) => *o = t,
                None => later.push(i),
            }
        }
        if later.is_empty() {
            return out;
        }
        // 等式・定義域の端で周りの値（勾配）が要る点だけ、まとめて計算する
        let mut around_pts = Vec::with_capacity(later.len() * 2 * nv * nv);
        for &i in &later {
            around_pts.extend(self.around_points(&pts[i * nv..(i + 1) * nv]));
        }
        let around = self.values_many(&around_pts);
        let per = 2 * nv * m2;
        let zero = vec![0.0; nv];
        for (j, &i) in later.iter().enumerate() {
            let mut p = Probe::new(self, &pts[i * nv..(i + 1) * nv], &zero, 1.0, at(i).to_vec(), false);
            p.around = Some(around[j * per..(j + 1) * per].to_vec());
            out[i] = p.relation(None);
        }
        out
    }

    /// 標本の点（不確かさ 0・余白 1）の所属を、周りの値を使わずに決める。等式・定義域の端で周りの値が要れば None
    fn quick(&self, c: &[f64], v: &[f64]) -> Option<Tri> {
        let mut edge = false;
        let mut need = false;
        for clause in &self.clauses {
            let mut t = Tri::In;
            for &k in clause {
                let a = &self.atoms[k];
                let (l, r) = (c[2 * k], c[2 * k + 1]);
                let g = l - r;
                let raw = if a.sure == Sure::Neither {
                    Some(Tri::Edge)
                } else if !g.is_finite() {
                    None
                } else {
                    match a.op {
                        Op::Lt | Op::Le => Some(self.inequality_exact(l, r, a.op == Op::Lt, v, 1.0)),
                        Op::Eq if g == 0.0 => Some(Tri::In),
                        Op::Ne if g == 0.0 => Some(Tri::Out),
                        _ => None,
                    }
                };
                match raw.map(|t| a.sure.gate(t)) {
                    Some(Tri::Out) => {
                        t = Tri::Out;
                        break;
                    }
                    Some(Tri::Edge) => t = Tri::Edge,
                    None => {
                        need = true;
                        t = Tri::Edge;
                    }
                    Some(Tri::In) => {}
                }
            }
            match t {
                Tri::In => return Some(Tri::In),
                Tri::Edge => edge = true,
                Tri::Out => {}
            }
        }
        match (edge, need) {
            (false, _) => Some(Tri::Out),
            (true, false) => Some(Tri::Edge),
            (true, true) => None,
        }
    }

    /// 走査の点が「入る」かもしれないか（代表の候補。確かめは [`Indicator::test_at`]）
    fn maybe_in(&self, c: &[f64], v: &[f64]) -> bool {
        self.clauses.iter().any(|clause| {
            clause.iter().all(|&k| {
                let a = &self.atoms[k];
                let (l, r) = (c[2 * k], c[2 * k + 1]);
                let g = l - r;
                if !a.sure.may_be_in() || !g.is_finite() {
                    return false;
                }
                match a.op {
                    Op::Lt | Op::Le => self.inequality_exact(l, r, a.op == Op::Lt, v, 1.0) == Tri::In,
                    Op::Eq => g.abs() <= EPS_REL * (1.0 + l.abs() + r.abs()),
                    Op::Ne => g != 0.0,
                }
            })
        })
    }

    /// 不等式の原子の 3 値（不確かさ 0 の点）
    fn inequality_exact(&self, l: f64, r: f64, strict: bool, v: &[f64], m: f64) -> Tri {
        let g = l - r;
        let eps = EPS_REL * m * (1.0 + l.abs() + r.abs());
        if g < -eps {
            Tri::In
        } else if g > eps {
            Tri::Out
        } else if g == 0.0 && self.special(v) {
            // 座標が全部特別な点（整数・台の端）で g がちょうど 0: 書かれた不等号どおり（xy ≥ 0 の (1, 0)。2.4）
            if strict { Tri::Out } else { Tri::In }
        } else {
            Tri::Edge
        }
    }

    /// 座標が全部「特別な点」（整数か台の端）か
    fn special(&self, v: &[f64]) -> bool {
        v.iter().all(|x| is_integer(*x) || self.ends.contains(x))
    }

    /// 勾配の差分の刻み
    fn step(&self, x: f64) -> f64 {
        STEP_REL * (self.scale + x.abs())
    }

    /// 周りの 2 nv 点（座標ごとに +h・−h）
    fn around_points(&self, v: &[f64]) -> Vec<f64> {
        let mut pts = Vec::with_capacity(2 * self.nv * self.nv);
        for k in 0..self.nv {
            for s in [1.0, -1.0] {
                pts.extend(v.iter().enumerate().map(|(j, x)| if j == k { x + s * self.step(*x) } else { *x }));
            }
        }
        pts
    }

    /// 点 1 つの、原子ごとの左辺・右辺（2 m 個）
    fn values(&self, v: &[f64]) -> Vec<f64> {
        let Some(set) = &self.set else { return Vec::new() };
        let mut out = vec![0.0; set.len()];
        set.eval_point(v, &mut self.regs.borrow_mut(), &mut out);
        out
    }

    /// 点の並び（点ごとに nv 個）の、原子ごとの左辺・右辺（点ごとに 2 m 個）
    fn values_many(&self, pts: &[f64]) -> Vec<f64> {
        let Some(set) = &self.set else { return Vec::new() };
        let n = pts.len() / self.nv;
        if n == 0 {
            return Vec::new();
        }
        let cols: Vec<Vec<f64>> = (0..self.nv).map(|k| pts.iter().skip(k).step_by(self.nv).copied().collect()).collect();
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = Vec::with_capacity(n * set.len());
        set.eval_points(&refs, n, &mut out);
        out
    }

    /// 原子 k の g = 左 − 右 と左辺・右辺（1 次元の関係で、`axis` の座標が x、ほかが base）
    fn g_at(&self, axis: usize, base: f64, k: usize, x: f64) -> (f64, f64, f64) {
        let c = self.values(&place(axis, base, x));
        (c[2 * k] - c[2 * k + 1], c[2 * k], c[2 * k + 1])
    }

    /// 符号の変わる [lo, hi] の根を詰める（挟み撃ち法の Illinois 版。3 回に 1 回は二分法で幅を必ず半分にする）。
    /// 挟んだ両端の |g| が小さくならなければ（極・段差で符号が変わった）None
    fn refine(&self, axis: usize, base: f64, k: usize, (mut lo, mut hi): (f64, f64), (glo, ghi): (f64, f64)) -> Option<f64> {
        let g0 = glo.abs().max(ghi.abs());
        let (mut flo, mut fhi) = (glo, ghi);
        let (mut wlo, mut whi) = (glo, ghi);
        let mut side = 0i8;
        let floor = 1e-16 * self.scale;
        for it in 0..240 {
            let mid = 0.5 * (lo + hi);
            if hi - lo <= (2.0 * f64::EPSILON * lo.abs().max(hi.abs())).max(floor) || mid <= lo || mid >= hi {
                break;
            }
            let mut x = if it % 3 == 2 { mid } else { (lo * whi - hi * wlo) / (whi - wlo) };
            if !(x > lo && x < hi) {
                x = mid;
            }
            let (gx, _, _) = self.g_at(axis, base, k, x);
            if !gx.is_finite() {
                return None;
            }
            if gx == 0.0 {
                return Some(x);
            }
            if (gx > 0.0) == (flo > 0.0) {
                (lo, flo, wlo) = (x, gx, gx);
                if side == -1 {
                    whi *= 0.5;
                }
                side = -1;
            } else {
                (hi, fhi, whi) = (x, gx, gx);
                if side == 1 {
                    wlo *= 0.5;
                }
                side = 1;
            }
        }
        if flo.abs().max(fhi.abs()) > 1e-6 * g0 {
            return None;
        }
        Some(if flo.abs() <= fhi.abs() { lo } else { hi })
    }

    /// 根 x のまわりの幅 ρ: x ± ρ で g の符号が逆で、どちらの |g| も丸めの幅と、土台の点の不確かさ `base_r` の影響より大きい
    /// （中間値の定理で、土台が base ± base_r のどこでも、本物の根が x ± ρ の中にある）。10⁻¹⁰ L まで広げても決まらなければ None。
    /// `slope` は走査の隣り合う 2 点の割線の傾き（ρ の探し始めの目安。外れても 4 倍ずつ広げるので結果は正しい）
    fn certify(&self, axis: usize, base: f64, base_r: f64, k: usize, x: f64, slope: f64) -> Option<f64> {
        let (g, l, r) = self.g_at(axis, base, k, x);
        let mut need = NOISE_REL * (1.0 + l.abs() + r.abs());
        if base_r > 0.0 {
            let h = self.step(base);
            let (gp, gm) = (self.g_at(axis, base + h, k, x).0, self.g_at(axis, base - h, k, x).0);
            let slope = ((gp - g) / h).abs().max(((g - gm) / h).abs());
            if !slope.is_finite() {
                return None;
            }
            need += slope * base_r;
        }
        let mut d = (4.0 * f64::EPSILON * x.abs()).max(1e-16 * self.scale);
        if slope.is_finite() && slope > 0.0 {
            // |g| が need を超えるのは、傾きどおりなら need / slope の辺り。その 1/8 から（上限の 1/64 まで）
            d = d.max((need / slope / 8.0).min(ROOT_RADIUS * self.scale / 64.0));
        }
        while d <= ROOT_RADIUS * self.scale {
            let (a, la, ra) = self.g_at(axis, base, k, x - d);
            let (b, lb, rb) = self.g_at(axis, base, k, x + d);
            let need = need.max(NOISE_REL * (1.0 + la.abs() + ra.abs())).max(NOISE_REL * (1.0 + lb.abs() + rb.abs()));
            if a.is_finite() && b.is_finite() && (a > 0.0) != (b > 0.0) && a.abs() > need && b.abs() > need {
                return Some(d);
            }
            d *= 4.0;
        }
        None
    }
}

/// 点 1 つの所属を決める途中の状態（周りの値・不確かさの箱の角の値は、要るときに計算する）
struct Probe<'a> {
    ind: &'a Indicator,
    v: &'a [f64],
    rho: &'a [f64],
    m: f64,
    center: Vec<f64>,
    around: Option<Vec<f64>>,
    corners: Option<Vec<f64>>,
    /// 周りの値を計算してよいか
    may_eval: bool,
    memo: Vec<Option<Tri>>,
}

impl<'a> Probe<'a> {
    fn new(ind: &'a Indicator, v: &'a [f64], rho: &'a [f64], m: f64, center: Vec<f64>, may_eval: bool) -> Probe<'a> {
        Probe { ind, v, rho, m, center, around: None, corners: None, may_eval, memo: vec![None; ind.atoms.len()] }
    }

    fn exact(&self) -> bool {
        self.rho.iter().all(|&r| r == 0.0)
    }

    fn around(&mut self) -> Option<&[f64]> {
        if self.around.is_none() {
            if !self.may_eval {
                return None;
            }
            self.around = Some(self.ind.values_many(&self.ind.around_points(self.v)));
        }
        self.around.as_deref()
    }

    /// 不確かさの箱の角（ρ > 0 の座標ごとに ±mρ）の値
    fn corners(&mut self) -> Option<&[f64]> {
        if self.corners.is_none() {
            if !self.may_eval {
                return None;
            }
            let axes: Vec<usize> = (0..self.ind.nv).filter(|&k| self.rho[k] > 0.0).collect();
            let mut pts = Vec::new();
            for mask in 0..(1usize << axes.len()) {
                for (j, x) in self.v.iter().enumerate() {
                    let d = match axes.iter().position(|&a| a == j) {
                        Some(b) if mask >> b & 1 == 1 => self.m * self.rho[j],
                        Some(_) => -self.m * self.rho[j],
                        None => 0.0,
                    };
                    pts.push(x + d);
                }
            }
            self.corners = Some(self.ind.values_many(&pts));
        }
        self.corners.as_deref()
    }

    fn relation(&mut self, forced: Option<usize>) -> Tri {
        let ind = self.ind;
        let mut edge = false;
        for clause in &ind.clauses {
            let mut t = Tri::In;
            for &k in clause {
                let a = if forced == Some(k) { Tri::In } else { self.atom(k) };
                match a {
                    Tri::Out => {
                        t = Tri::Out;
                        break;
                    }
                    Tri::Edge => t = Tri::Edge,
                    Tri::In => {}
                }
            }
            match t {
                Tri::In => return Tri::In,
                Tri::Edge => edge = true,
                Tri::Out => {}
            }
        }
        if edge { Tri::Edge } else { Tri::Out }
    }

    fn atom(&mut self, k: usize) -> Tri {
        if let Some(t) = self.memo[k] {
            return t;
        }
        let ind = self.ind;
        let a = &ind.atoms[k];
        let (l, r) = (self.center[2 * k], self.center[2 * k + 1]);
        let t = if a.sure == Sure::Neither {
            Tri::Edge
        } else if !(l - r).is_finite() {
            self.undefined(k)
        } else {
            match a.op {
                Op::Lt | Op::Le => self.inequality(k, l, r, a.op == Op::Lt),
                Op::Eq => self.equation(k, l, r),
                Op::Ne => self.equation(k, l, r).flip(),
            }
        };
        let t = a.sure.gate(t);
        self.memo[k] = Some(t);
        t
    }

    /// 値が定義されない原子: 周りの点でも全部定義されなければ入らない、そうでなければ境目（定義域の端の丸めで NaN になった点）
    fn undefined(&mut self, k: usize) -> Tri {
        let m2 = 2 * self.ind.atoms.len();
        let Some(around) = self.around() else { return Tri::Edge };
        if around.chunks(m2).all(|c| !(c[2 * k] - c[2 * k + 1]).is_finite()) { Tri::Out } else { Tri::Edge }
    }

    fn inequality(&mut self, k: usize, l: f64, r: f64, strict: bool) -> Tri {
        let ind = self.ind;
        let m = self.m;
        if self.exact() {
            return ind.inequality_exact(l, r, strict, self.v, m);
        }
        let g = l - r;
        let eps = EPS_REL * m * (1.0 + l.abs() + r.abs());
        let t = if g < -eps {
            Tri::In
        } else if g > eps {
            Tri::Out
        } else {
            return Tri::Edge;
        };
        // 不確かさの箱の角でも同じ向き（箱の中の本物の点でも同じ）
        let m2 = 2 * ind.atoms.len();
        let Some(corners) = self.corners() else { return Tri::Edge };
        for c in corners.chunks(m2) {
            let (lc, rc) = (c[2 * k], c[2 * k + 1]);
            let gc = lc - rc;
            let e = EPS_REL * m * (1.0 + lc.abs() + rc.abs());
            let tc = if gc < -e { Tri::In } else if gc > e { Tri::Out } else { Tri::Edge };
            if tc != t {
                return Tri::Edge;
            }
        }
        t
    }

    fn equation(&mut self, k: usize, l: f64, r: f64) -> Tri {
        let g = l - r;
        if g == 0.0 && self.exact() {
            return Tri::In;
        }
        let ind = self.ind;
        let (nv, m2, m) = (ind.nv, 2 * ind.atoms.len(), self.m);
        let v = self.v;
        let rho_n = m * self.rho.iter().map(|x| x * x).sum::<f64>().sqrt();
        let Some(around) = self.around() else { return Tri::Edge };
        // 片側の差分の小さいほう・大きいほう（段差のすぐ近くでは大きく食い違う）
        let (mut lo2, mut hi2, mut hi_finite) = (0.0, 0.0, true);
        for j in 0..nv {
            let h = ind.step(v[j]);
            let gp = around[2 * j * m2 + 2 * k] - around[2 * j * m2 + 2 * k + 1];
            let gm = around[(2 * j + 1) * m2 + 2 * k] - around[(2 * j + 1) * m2 + 2 * k + 1];
            let (f, b) = ((gp - g) / h, (g - gm) / h);
            match (f.is_finite(), b.is_finite()) {
                (true, true) => {
                    lo2 += f.abs().min(b.abs()).powi(2);
                    hi2 += f.abs().max(b.abs()).powi(2);
                }
                (true, false) | (false, true) => {
                    let d = if f.is_finite() { f } else { b };
                    lo2 += d * d;
                    hi_finite = false;
                }
                (false, false) => hi_finite = false,
            }
        }
        let gmin = lo2.sqrt();
        let gmax = if hi_finite { hi2.sqrt() } else { f64::INFINITY };
        let vmax = v.iter().fold(0.0f64, |a, x| a.max(x.abs()));
        let slope = if gmax.is_finite() { gmax } else { gmin };
        let noise = NOISE_REL * (1.0 + l.abs() + r.abs()) + slope * QUANT_REL * (1.0 + vmax);
        if gmax == 0.0 {
            // 周りで値が変わらない（段の関数の平らな所。⌊x⌋ = ⌊y⌋ の太い関係。刻み h は ρ よりずっと広い）
            return if g == 0.0 {
                Tri::In
            } else if g.abs() > noise * m {
                Tri::Out
            } else {
                Tri::Edge
            };
        }
        let len = ind.scale;
        let d_in = if gmin > 0.0 { g.abs() / gmin } else { f64::INFINITY };
        let d_out = if gmax.is_finite() { g.abs() / gmax } else { 0.0 };
        if g.abs() <= noise && d_in + rho_n <= TAU_IN * len / m {
            return Tri::In;
        }
        if g.abs() > noise * m && d_out - rho_n >= TAU_OUT * len * m {
            return Tri::Out;
        }
        Tri::Edge
    }
}

// ---------------------------------------------------------------------------
// ファイバー
// ---------------------------------------------------------------------------

/// 前提に使える点（確かめた代表）
#[derive(Debug, Clone, Copy, PartialEq)]
struct Member {
    v: f64,
    /// 不確かさ（本物の点は v ± r の中）。標本の点そのものなら 0
    r: f64,
    /// 符号の変化で詰めた根なら、その等式の原子
    atom: Option<usize>,
}

/// ファイバー F(a) = {b | a R b}（2.4。逆向きの G(b) = {a | a R b} も同じ形）
#[derive(Debug, Clone, Default)]
pub struct Fibre {
    /// 符号の変化を挟んで詰めた根（確かめたもの）
    pub points: Vec<f64>,
    /// 根の不確かさ（本物の点は `points[k] ± radii[k]` の中）
    pub radii: Vec<f64>,
    /// 標本の点が続けて入る所（端は二分法で詰めた目安。中の点は代表として確かめたものだけを前提に使う）
    pub intervals: Vec<(f64, f64)>,
    /// 標本の点でだけ確かに入る、孤立した点（xy ≥ 0 の x = 0 で、整数の y だけ入るなど）
    pub isolated: Vec<f64>,
    /// 符号を変えずに触れる根（|g| の極小。証拠には使わない）
    pub touching: Vec<f64>,
    /// 前提に使う代表（確かめた点。16 個まで）
    reps: Vec<Member>,
    /// 走査した点の所属が全部境目だった（近似した原子だけの条件など）。相手が無いとも言えない
    blind: bool,
}

impl Fibre {
    /// 前提に使う代表の点（符号の変化で詰めた根 ＋ 区間の代表・孤立した点。どれも所属を確かめたもの。16 個まで）
    pub fn representatives(&self) -> Vec<f64> {
        self.reps.iter().map(|m| m.v).collect()
    }

    /// 確かに入る点が 1 つでもあるか
    pub fn is_empty(&self) -> bool {
        self.reps.is_empty()
    }
}

/// ファイバー F(a) = {b | a R b}（2 つ組の関係）。`range` は b を探す範囲、`wide` なら範囲の外も等比の間隔で ±10⁶ L まで探す
/// （終域が全体のとき。y = 10x の x = 3 で y = 30 を見落とさない）
pub fn fibre(ind: &Indicator, a: f64, range: (f64, f64), wide: bool) -> Fibre {
    fibre_at(ind, 1, a, 0.0, range, wide, true)
}

/// 逆向きのファイバー G(b) = {a | a R b}
pub fn fibre_back(ind: &Indicator, b: f64, range: (f64, f64), wide: bool) -> Fibre {
    fibre_at(ind, 0, b, 0.0, range, wide, true)
}

/// 1 次元の関係の点（`axis` の座標が x、ほかが base）
fn place(axis: usize, base: f64, x: f64) -> [f64; 2] {
    if axis == 1 { [base, x] } else { [x, base] }
}

/// ファイバーの本体。`axis` は走査する座標（1: F(a)、0: G(b)）、`base_r` は土台の点の不確かさ（根から次のファイバーへ進むとき）。
/// `full` なら、根・孤立した点を全部確かめ、区間の端を詰め、触れる根も探す（判定の中では代表だけ）
fn fibre_at(ind: &Indicator, axis: usize, base: f64, base_r: f64, range: (f64, f64), wide: bool, full: bool) -> Fibre {
    let mut s = grid_values(range, &ind.ends, FIBRE_POINTS);
    if wide {
        let len = range.1 - range.0;
        for j in 1..WIDE_NEAR {
            let off = len * j as f64 / WIDE_NEAR as f64;
            s.push(range.1 + off);
            s.push(range.0 - off);
        }
        let mut off = len;
        while off <= WIDE_REACH * len {
            s.push(range.1 + off);
            s.push(range.0 - off);
            off *= WIDE_RATIO;
        }
        s.sort_by(f64::total_cmp);
        s.dedup();
    }
    let n = s.len();
    let pts: Vec<f64> = s.iter().flat_map(|&x| place(axis, base, x)).collect();
    let vals = ind.values_many(&pts);
    let m2 = 2 * ind.atoms.len();
    let at = |i: usize| if m2 == 0 { &vals[0..0] } else { &vals[i * m2..(i + 1) * m2] };
    let cand: Vec<bool> = (0..n).map(|i| ind.maybe_in(at(i), &pts[2 * i..2 * i + 2])).collect();
    let blind = (0..n).all(|i| ind.quick(at(i), &pts[2 * i..2 * i + 2]) == Some(Tri::Edge));
    // 入るかもしれない標本の点が続く所 [i0, i1]
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < n {
        if cand[i] {
            let j0 = i;
            while i + 1 < n && cand[i + 1] {
                i += 1;
            }
            runs.push((j0, i));
        }
        i += 1;
    }
    // 等式の符号の変化を挟んで、根を詰める
    let mut roots: Vec<Member> = Vec::new();
    for (k, atom) in ind.atoms.iter().enumerate() {
        if atom.op != Op::Eq || !atom.uses[axis] || !atom.sure.may_be_in() {
            continue;
        }
        let g = |i: usize| vals[i * m2 + 2 * k] - vals[i * m2 + 2 * k + 1];
        for i in 0..n.saturating_sub(1) {
            let (g0, g1) = (g(i), g(i + 1));
            if !(g0.is_finite() && g1.is_finite()) || g0 == 0.0 || g1 == 0.0 || (g0 > 0.0) == (g1 > 0.0) {
                continue;
            }
            let Some(x) = ind.refine(axis, base, k, (s[i], s[i + 1]), (g0, g1)) else { continue };
            if let Some(r) = ind.certify(axis, base, base_r, k, x, (g1 - g0).abs() / (s[i + 1] - s[i])) {
                roots.push(Member { v: x, r, atom: Some(k) });
            }
        }
    }
    // 代表の候補（孤立した点・区間の端・根・区間の中ほど・区間の中の整数の順）
    let mut tries: Vec<(Member, u8)> = Vec::new();
    let exact = |x: f64| Member { v: x, r: 0.0, atom: None };
    for &(i0, i1) in &runs {
        if i0 == i1 {
            tries.push((exact(s[i0]), 0));
        }
    }
    for &(i0, i1) in &runs {
        if i0 != i1 {
            tries.push((exact(s[i0]), 1));
            tries.push((exact(s[i1]), 1));
        }
    }
    let roots_tried = if full { roots.clone() } else { spread(&roots, REPS) };
    tries.extend(roots_tried.into_iter().map(|m| (m, 2)));
    for &(i0, i1) in &runs {
        if i1 > i0 + 1 {
            tries.push((exact(s[(i0 + i1) / 2]), 1));
        }
    }
    for &(i0, i1) in &runs {
        let ints: Vec<f64> = (i0..=i1).map(|i| s[i]).filter(|x| is_integer(*x)).collect();
        tries.extend(ints.iter().take(REP_INTEGERS).map(|&x| (exact(x), 1)));
    }
    // 確かめる（土台の不確かさも入れて）
    let len = ind.scale;
    let mut f = Fibre { blind, ..Fibre::default() };
    for (mem, kind) in tries {
        if !full && f.reps.len() >= REPS {
            break;
        }
        let near = f.reps.iter().any(|q| (q.v - mem.v).abs() <= 0.5 * SEPARATE * len + q.r + mem.r);
        if near && !full {
            continue;
        }
        let rho = place(axis, base_r, mem.r);
        if ind.test_at(&place(axis, base, mem.v), &rho, 1.0, mem.atom) != Tri::In {
            continue;
        }
        match kind {
            0 => f.isolated.push(mem.v),
            2 => {
                f.points.push(mem.v);
                f.radii.push(mem.r);
            }
            _ => {}
        }
        if !near && f.reps.len() < REPS {
            f.reps.push(mem);
        }
    }
    if full {
        // 区間の端を二分法で詰める（目安）
        let inside = |x: f64| {
            let p = place(axis, base, x);
            let c = ind.values(&p);
            ind.maybe_in(&c, &p)
        };
        let edge = |mut a: f64, mut b: f64| {
            for _ in 0..48 {
                let mid = 0.5 * (a + b);
                if inside(mid) {
                    a = mid;
                } else {
                    b = mid;
                }
            }
            a
        };
        for &(i0, i1) in &runs {
            if i0 == i1 {
                continue;
            }
            let lo = if i0 > 0 { edge(s[i0], s[i0 - 1]) } else { s[i0] };
            let hi = if i1 + 1 < n { edge(s[i1], s[i1 + 1]) } else { s[i1] };
            f.intervals.push((lo, hi));
        }
        f.touching = touching(ind, axis, base, &s, &vals, &f);
    } else {
        f.intervals = runs.iter().filter(|(i0, i1)| i0 != i1).map(|&(i0, i1)| (s[i0], s[i1])).collect();
    }
    f
}

/// 並びから等間隔に cap 個まで（両端を含む）
fn spread(list: &[Member], cap: usize) -> Vec<Member> {
    if list.len() <= cap {
        return list.to_vec();
    }
    (0..cap).map(|j| list[j * (list.len() - 1) / (cap - 1).max(1)]).collect()
}

/// 符号を変えずに触れる根（|g| の極小が丸めの幅ほどに小さい所。証拠には使わない）
fn touching(ind: &Indicator, axis: usize, base: f64, s: &[f64], vals: &[f64], f: &Fibre) -> Vec<f64> {
    let m2 = 2 * ind.atoms.len();
    let mut out = Vec::new();
    for (k, atom) in ind.atoms.iter().enumerate() {
        if atom.op != Op::Eq || !atom.uses[axis] {
            continue;
        }
        let g = |i: usize| vals[i * m2 + 2 * k] - vals[i * m2 + 2 * k + 1];
        for i in 1..s.len().saturating_sub(1) {
            let (a, b, c) = (g(i - 1), g(i), g(i + 1));
            if !(a.is_finite() && b.is_finite() && c.is_finite()) || b == 0.0 {
                continue;
            }
            let same = (a > 0.0) == (b > 0.0) && (b > 0.0) == (c > 0.0) && a != 0.0 && c != 0.0;
            if !same || !(b.abs() < a.abs() && b.abs() <= c.abs()) {
                continue;
            }
            // 黄金分割で |g| の極小を詰める
            let (mut lo, mut hi) = (s[i - 1], s[i + 1]);
            let phi = 0.5 * (5f64.sqrt() - 1.0);
            for _ in 0..60 {
                let (x1, x2) = (hi - phi * (hi - lo), lo + phi * (hi - lo));
                if ind.g_at(axis, base, k, x1).0.abs() <= ind.g_at(axis, base, k, x2).0.abs() {
                    hi = x2;
                } else {
                    lo = x1;
                }
            }
            let x = 0.5 * (lo + hi);
            let (gx, l, r) = ind.g_at(axis, base, k, x);
            if gx.abs() <= EPS_REL * (1.0 + l.abs() + r.abs()) && !f.points.iter().any(|p| (p - x).abs() <= SEPARATE * ind.scale) {
                out.push(x);
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 標本の点・台
// ---------------------------------------------------------------------------

fn is_integer(x: f64) -> bool {
    x.fract() == 0.0 && x.abs() < 9.0e15
}

/// 範囲の標本の点: 等間隔 n 点 ∪ 範囲の中の整数（64 個まで。多ければ 0 を含む刻みで間引く）∪ {0} ∪ 台の端（範囲の中）。小さい順・重なりなし
fn grid_values(range: (f64, f64), ends: &[f64], n: usize) -> Vec<f64> {
    let (lo, hi) = range;
    let mut out: Vec<f64> = (0..n).map(|k| if k + 1 == n { hi } else { lo + (hi - lo) * k as f64 / (n - 1) as f64 }).collect();
    let (a, b) = (lo.ceil(), hi.floor());
    if a <= b && (b - a) < 1e15 {
        let step = ((b - a + 1.0) / MAX_INTEGERS as f64).ceil().max(1.0);
        let start = if a <= 0.0 && 0.0 <= b { -((-a) / step).floor() * step } else { (a / step).ceil() * step };
        let mut x = start;
        while x <= b {
            if x >= a {
                out.push(x);
            }
            x += step;
        }
    }
    if lo <= 0.0 && 0.0 <= hi {
        out.push(0.0);
    }
    out.extend(ends.iter().copied().filter(|e| lo <= *e && *e <= hi));
    // −0 を 0 にそろえる
    let mut out: Vec<f64> = out.into_iter().map(|x| x + 0.0).collect();
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}

/// 見やすい順: 整数（0, 1, −1, 2, −2, …）を先に、ほかは粗い所から細かい所へ（添字の 2 進の逆順）。
/// 証拠の点が読みやすい数になり、時間の上限で止めても範囲の全体を粗く調べてある
fn nice_order(xs: Vec<f64>) -> Vec<f64> {
    let (mut ints, rest): (Vec<f64>, Vec<f64>) = xs.into_iter().partition(|x| is_integer(*x));
    ints.sort_by(|a, b| a.abs().total_cmp(&b.abs()).then((*a < 0.0).cmp(&(*b < 0.0))));
    ints.extend(coarse_first(rest));
    ints
}

/// 並びを粗い所から細かい所への順にする（添字の 2 進の逆順）
fn coarse_first<T>(list: Vec<T>) -> Vec<T> {
    let n = list.len();
    if n == 0 {
        return list;
    }
    let bits = usize::BITS - n.leading_zeros();
    let mut keyed: Vec<(usize, T)> = list.into_iter().enumerate().map(|(i, x)| (i.reverse_bits() >> (usize::BITS - bits), x)).collect();
    keyed.sort_by_key(|p| p.0);
    keyed.into_iter().map(|p| p.1).collect()
}

/// 変数の並びの点（1 つなら変数そのもの、2 つ以上なら組）
fn point_of(vars: &[String]) -> Expr {
    let items: Vec<Expr> = vars.iter().map(|v| Expr::Var(v.clone())).collect();
    if items.len() == 1 { items.into_iter().next().unwrap_or(Expr::Num(0.0)) } else { Expr::Tuple(items) }
}

/// 数とパラメータだけの式の値（無限・座標を含むなら None）。展開の注記は行の説明に残さない
fn number(e: &Expr, params: &Params) -> Option<f64> {
    let saved = crate::expand::begin_watch();
    let v = crate::expand::expand(e, params).ok().and_then(|x| crate::expand::numbers(&[x], params)).and_then(|v| v.first().copied());
    crate::expand::end_watch(saved);
    v.filter(|x| x.is_finite())
}

type Bound = (Option<f64>, Option<f64>);

/// 集合の座標ごとの範囲（下端・上端。無限・分からなければ None）。台の端の数を `ends` に足す
fn hull(set: &SetE, params: &Params, depth: usize, ends: &mut Vec<f64>) -> Vec<Bound> {
    let lookup = crate::expand::set_def;
    let open = |s: &SetE| vec![(None, None); crate::logic::arity(s, &lookup).unwrap_or(1).max(1)];
    if depth > 8 {
        return open(set);
    }
    let pair = |a: Vec<Bound>, b: Vec<Bound>, f: &dyn Fn(Bound, Bound) -> Bound| -> Vec<Bound> {
        if a.len() == b.len() { a.into_iter().zip(b).map(|(x, y)| f(x, y)).collect() } else { vec![(None, None); a.len().max(1)] }
    };
    match set {
        SetE::Interval { lo, hi, .. } => {
            let (a, b) = (number(lo, params), number(hi, params));
            ends.extend(a.iter().chain(b.iter()));
            vec![(a, b)]
        }
        SetE::Numbers('ℕ') => {
            ends.push(1.0);
            vec![(Some(1.0), None)]
        }
        SetE::Finite(items) => {
            let rows: Option<Vec<Vec<f64>>> = items
                .iter()
                .map(|it| match it {
                    Expr::Tuple(c) => c.iter().map(|e| number(e, params)).collect(),
                    e => number(e, params).map(|v| vec![v]),
                })
                .collect();
            match rows {
                Some(rows) if !rows.is_empty() && rows.iter().all(|r| r.len() == rows[0].len()) => {
                    ends.extend(rows.iter().flatten().take(MAX_INTEGERS));
                    (0..rows[0].len())
                        .map(|k| {
                            let col = rows.iter().map(|r| r[k]);
                            (col.clone().reduce(f64::min), col.reduce(f64::max))
                        })
                        .collect()
                }
                _ => open(set),
            }
        }
        SetE::Product(parts) => parts.iter().flat_map(|p| hull(p, params, depth + 1, ends)).collect(),
        SetE::Named(n) => match crate::expand::set_def(n) {
            Some(s) => hull(&s, params, depth + 1, ends),
            None => open(set),
        },
        SetE::Union(a, b) | SetE::SymDiff(a, b) => {
            let (x, y) = (hull(a, params, depth + 1, ends), hull(b, params, depth + 1, ends));
            pair(x, y, &|p, q| (p.0.zip(q.0).map(|(u, v)| u.min(v)), p.1.zip(q.1).map(|(u, v)| u.max(v))))
        }
        SetE::Inter(a, b) => {
            let (x, y) = (hull(a, params, depth + 1, ends), hull(b, params, depth + 1, ends));
            let tighter = |u: Option<f64>, v: Option<f64>, max: bool| match (u, v) {
                (Some(u), Some(v)) => Some(if max { u.max(v) } else { u.min(v) }),
                (u, v) => u.or(v),
            };
            pair(x, y, &|p, q| (tighter(p.0, q.0, true), tighter(p.1, q.1, false)))
        }
        SetE::Diff(a, _) => hull(a, params, depth + 1, ends),
        _ => open(set),
    }
}

/// 片側の座標ごとの、標本の範囲と「範囲の外にも台が続くか」（D5: 台が有界ならその区間、全体なら表示範囲）
fn side_ranges(side: &Side, params: &Params, view: (f64, f64), ends: &mut Vec<f64>) -> Vec<((f64, f64), bool)> {
    let n = side.vars.len();
    let h = match &side.set {
        Some(s) => hull(s, params, 0, ends),
        None => vec![(None, None); n],
    };
    let h = if h.len() == n { h } else { vec![(None, None); n] };
    let lv = view.1 - view.0;
    h.into_iter()
        .map(|(a, b)| {
            let r = match (a, b) {
                (Some(a), Some(b)) if a < b => (a, b),
                (Some(a), Some(b)) if a == b => (a - 1.0, a + 1.0),
                (Some(a), None) => {
                    if view.1 > a {
                        (a.max(view.0), view.1)
                    } else {
                        (a, a + lv)
                    }
                }
                (None, Some(b)) => {
                    if view.0 < b {
                        (view.0, b.min(view.1))
                    } else {
                        (b - lv, b)
                    }
                }
                _ => view,
            };
            (r, a.is_none() || b.is_none())
        })
        .collect()
}

/// 式が、∃・∀ を等分点で消した範囲の最小の節（[`crate::sweep::OP`]）を含むか
fn has_sweep(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if matches!(x, Expr::Binder { op, .. } if op == crate::sweep::OP) {
            found.set(true);
            return Some(x.clone());
        }
        None
    });
    found.get()
}

/// 片側の台の所属（台が書かれていなければ None = いつも入る）
fn carrier(side: &Side, params: &Params, ends: &[f64], scale: f64) -> Option<Indicator> {
    let s = side.set.as_ref()?;
    let f = Formula::In(point_of(&side.vars), s.clone());
    Indicator::from_formula(&f, &side.vars, params, ends.to_vec(), QUANT_VIEW).ok().map(|i| i.with_scale(scale))
}

/// 台に確かに入る点だけを残す（点ごとに nv 個）
fn keep_in(c: Option<&Indicator>, pts: Vec<f64>, nv: usize) -> Vec<f64> {
    let Some(c) = c else { return pts };
    let t = c.classify_many(&pts);
    pts.chunks(nv).zip(t).filter(|(_, t)| *t == Tri::In).flat_map(|(p, _)| p.to_vec()).collect()
}

// ---------------------------------------------------------------------------
// 判定
// ---------------------------------------------------------------------------

/// 時間の上限
struct Budget {
    start: f64,
    limit: f64,
}

impl Budget {
    fn elapsed(&self) -> f64 {
        crate::timing::now_ms() - self.start
    }
    fn over(&self) -> bool {
        self.elapsed() > self.limit
    }
}

/// 性質 1 つの集計
#[derive(Debug, Clone, Copy, Default)]
struct Tally {
    /// 決まった例の数（前提が確かで、結論が入るか入らないかに決まった）
    checked: usize,
    /// 確かめた反例
    refuted: Option<[f64; 6]>,
    /// 存在の主張で、相手が見つからなかった点
    missing: Option<[f64; 6]>,
}

impl Tally {
    fn verdict(&self) -> Verdict {
        let (grade, witness) = if let Some(w) = self.refuted {
            (Grade::Refuted, w)
        } else if let Some(w) = self.missing {
            (Grade::NotFound, w)
        } else if self.checked > 0 {
            (Grade::NoCounterexample, [0.0; 6])
        } else {
            (Grade::Unknown, [0.0; 6])
        };
        Verdict { grade, reason: 0, witness }
    }

    fn done(&self) -> bool {
        self.refuted.is_some()
    }
}

fn w(xs: &[f64]) -> [f64; 6] {
    let mut out = [0.0; 6];
    out[..xs.len()].copy_from_slice(xs);
    out
}

/// 関係を判定する（`view` は表示範囲 [x の下端, 上端, y の下端, 上端]。時間の上限は 50 ms）。
///
/// 証拠の並び（2 つ組の関係）: 0 [a]・1 [a, b₁, b₂]・2 [b, a₁, a₂]・3 [b]・4・5 [a]・6・7・9 [a, b]・8 [a, b, c]。
/// 平面の点どうしの関係（4 つ組）は点を 2 成分ずつ: 0・3・4・5 [a]・1 [a, b₁, b₂]（a は 2 成分、b は 2 成分ずつで 6 個）・
/// 2 [b, a₁, a₂]・6・7・9 [a, b]・8 [a, b, c]
///
/// 標本の判定（[`judge_within`]）に、式の形で確かめた ✓（[`prove::prove`]。RL6）を重ねる
pub fn judge(r: &Relation, params: &Params, view: [f64; 4]) -> Report {
    judge_proved_within(r, params, view, BUDGET_MS)
}

/// [`judge`] の時間の上限を決めて呼ぶ
pub fn judge_proved_within(r: &Relation, params: &Params, view: [f64; 4], budget_ms: f64) -> Report {
    judge_with_proofs(r, params, view, budget_ms, &prove::prove)
}

/// 式の形の確かめ方を渡して判定する（試験用の入口: わざと間違った ✓ を渡して、照らし合わせが取り消すことを確かめる）
pub fn judge_with_proofs(r: &Relation, params: &Params, view: [f64; 4], budget_ms: f64, prover: &dyn Fn(&Relation, &Params) -> prove::Proofs) -> Report {
    // 式の形の確かめを先に、時間の上限の半分まで（BF20。前は標本の判定の後に時間を区切らずに動かし、項 2000 の Σ の関係で
    // 400 ms かかって、画面の判定が 200 ms のつもりで 610 ms だった）。標本の判定は残りの時間（半分より多く）
    let t0 = crate::timing::now_ms();
    let proofs = crate::exact::with_deadline(t0 + PROOF_SHARE * budget_ms, || prover(r, params));
    let left = budget_ms - (crate::timing::now_ms() - t0);
    let mut report = judge_within(r, params, view, left.max((1.0 - PROOF_SHARE) * budget_ms).min(budget_ms));
    merge_proofs(&mut report, &proofs);
    // 平面の写像の単射の反例（RL8 の (5)。写した三角形の重なりから）
    fibres::merge_plane_injective(r, params, view, &mut report);
    report
}

/// 性質の名前（照らし合わせの記録に使う）
const PROPERTY_NAMES: [&str; 10] = ["各 x に y がある", "y は 1 つまで", "単射", "全射", "反射律", "非反射律", "対称律", "反対称律", "推移律", "完全"];

/// 式の形の結果を標本の判定に重ねる（2.3 の照らし合わせ）: ✓ を出した性質で標本が ✗（確かな反例）を出していたら、
/// その性質は「判定できない」（格 0）にして記録する。階数で示した ✗ は、標本が ✗ を出していなければ使う（標本の反例を優先）
pub fn merge_proofs(report: &mut Report, proofs: &prove::Proofs) {
    for (k, p) in proofs.verdicts.iter().enumerate() {
        let Some(p) = p else { continue };
        let old = report.verdicts[k];
        match p.grade {
            Grade::Proved if old.grade == Grade::Refuted => {
                report.rejected.push(format!(
                    "{}: 式の形の ✓（理由 {}）が標本の反例 {:?} と食い違ったので、判定できないにしました",
                    PROPERTY_NAMES[k], p.reason, old.witness
                ));
                report.verdicts[k] = Verdict::UNKNOWN;
            }
            Grade::Proved => report.verdicts[k] = *p,
            Grade::Refuted if old.grade != Grade::Refuted => report.verdicts[k] = *p,
            _ => {}
        }
    }
}

/// 標本だけの判定（RL5。式の形の ✓ は入れない）。時間の上限を決めて呼ぶ（テストは大きな上限で、結果を時間に左右させない）
pub fn judge_within(r: &Relation, params: &Params, view: [f64; 4], budget_ms: f64) -> Report {
    // 台が有限集合（要素 128 個まで）なら、全部の組を調べる（文書 13 の FN0）。129 個以上は要素の標本（#287）
    if let Some(report) = super::finite::judge(r, params, budget_ms) {
        return report;
    }
    let clock = Budget { start: crate::timing::now_ms(), limit: budget_ms };
    let wider = {
        let (x, y) = ((view[0], view[1]), (view[2], view[3]));
        let ok = |p: (f64, f64)| p.0.is_finite() && p.1.is_finite() && p.1 > p.0;
        match (ok(x), ok(y)) {
            (true, true) => if y.1 - y.0 > x.1 - x.0 { y } else { x },
            (true, false) => x,
            (false, true) => y,
            _ => (-5.0, 5.0),
        }
    };
    let mut ends = Vec::new();
    let left = side_ranges(&r.left, params, wider, &mut ends);
    let right = side_ranges(&r.right, params, wider, &mut ends);
    let scale = left.iter().chain(&right).map(|(r, _)| r.1 - r.0).fold(0.0f64, f64::max);
    let nv = r.left.vars.len();
    let plane = nv == 2;
    let mut report = Report {
        carrier: u8::from(plane),
        range: left.first().map_or(wider, |p| p.0),
        right_range: right.first().map_or(wider, |p| p.0),
        samples: 0,
        planned: 0,
        pairs: 0,
        verdicts: [Verdict::UNKNOWN; 10],
        dims: (nv, r.right.vars.len()),
        rejected: Vec::new(),
    };
    if !(1..=2).contains(&nv) || r.right.vars.len() != nv {
        return report;
    }
    let Ok(ind) = Indicator::build(r, params, ends.clone(), wider) else { return report };
    let ind = ind.with_scale(scale);
    let same = r.left.set == r.right.set;
    let (cl, cr) = (carrier(&r.left, params, &ends, scale), carrier(&r.right, params, &ends, scale));
    if plane {
        let ps = keep_in(cl.as_ref(), plane_samples([left[0].0, left[1].0]), 2);
        let qs = if same { ps.clone() } else { keep_in(cr.as_ref(), plane_samples([right[0].0, right[1].0]), 2) };
        judge_plane(&ind, (&ps, &qs), [[left[0], left[1]], [right[0], right[1]]], same, &clock, &mut report);
    } else {
        let xs = nice_order(keep_in(cl.as_ref(), grid_values(left[0].0, &ends, EVEN_SAMPLES), 1));
        let ys = if same { xs.clone() } else { nice_order(keep_in(cr.as_ref(), grid_values(right[0].0, &ends, EVEN_SAMPLES), 1)) };
        judge_line(&ind, &xs, &ys, (left[0], right[0]), same, &clock, &mut report);
    }
    report
}

/// 2 点が離れているか（不確かさを引いて、10⁻⁶ L より遠い）
fn apart(ind: &Indicator, a: Member, b: Member, m: f64) -> bool {
    (a.v - b.v).abs() - m * (a.r + b.r) > SEPARATE * ind.scale * m
}

/// 前提 a R b（b は F(a) の代表）を、余白 m で確かめる
fn premise(ind: &Indicator, a: Member, b: Member, m: f64) -> bool {
    ind.test_at(&[a.v, b.v], &[a.r, b.r], m, b.atom) == Tri::In
}

/// 前提 a R b（a は G(b) の代表）を、余白 m で確かめる
fn premise_back(ind: &Indicator, a: Member, b: Member, m: f64) -> bool {
    ind.test_at(&[a.v, b.v], &[a.r, b.r], m, a.atom) == Tri::In
}

/// 結論 χ(p, q)（どちらも代表の点。根の原子は結論には使わない）
fn conclude(ind: &Indicator, p: Member, q: Member, m: f64) -> Tri {
    ind.test_at(&[p.v, q.v], &[p.r, q.r], m, None)
}

/// 存在の主張（各 x に y がある・全射）: 範囲のファイバーか範囲の外まで広げたファイバーに確かな点があれば Some(true)、
/// どちらにも無ければ Some(false)（見つからない）。走査が全部境目なら None（見つからないとも言えない）
fn exists(f: &Fibre, wide: Option<Fibre>) -> Option<bool> {
    if !f.reps.is_empty() || wide.as_ref().is_some_and(|g| !g.reps.is_empty()) {
        return Some(true);
    }
    if f.blind && wide.as_ref().map_or(true, |g| g.blind) {
        return None;
    }
    Some(false)
}

/// 2 つ組の関係（実数の台）の判定（2.4・RL5 の表）
fn judge_line(
    ind: &Indicator,
    xs: &[f64],
    ys: &[f64],
    (rx, ry): (((f64, f64), bool), ((f64, f64), bool)),
    same: bool,
    clock: &Budget,
    report: &mut Report,
) {
    let mut t = [Tally::default(); 10];
    let exact = |x: f64| Member { v: x, r: 0.0, atom: None };
    report.planned = xs.len();
    let mut done_rows = xs.len();
    // 1. 標本どうしの表 χ(a, b)（反射・非反射・完全）
    if same {
        let mut rows: Vec<Vec<Tri>> = Vec::new();
        for &a in xs {
            if clock.over() {
                break;
            }
            let pts: Vec<f64> = xs.iter().flat_map(|&b| [a, b]).collect();
            rows.push(ind.classify_many(&pts));
        }
        done_rows = rows.len();
        for (i, row) in rows.iter().enumerate() {
            let a = exact(xs[i]);
            match row[i] {
                Tri::Out => {
                    t[IRREFLEXIVE].checked += 1;
                    if conclude(ind, a, a, RECHECK) == Tri::Out {
                        t[REFLEXIVE].checked += 1;
                        if !t[REFLEXIVE].done() {
                            t[REFLEXIVE].refuted = Some(w(&[a.v]));
                        }
                    }
                }
                Tri::In => {
                    t[REFLEXIVE].checked += 1;
                    if conclude(ind, a, a, RECHECK) == Tri::In {
                        t[IRREFLEXIVE].checked += 1;
                        if !t[IRREFLEXIVE].done() {
                            t[IRREFLEXIVE].refuted = Some(w(&[a.v]));
                        }
                    }
                }
                Tri::Edge => {}
            }
        }
        // 完全: 違う 2 点を先に（a = b は反射律と同じ）
        for diagonal in [false, true] {
            for i in 0..done_rows {
                for j in 0..done_rows {
                    if (i == j) != diagonal || t[COMPLETE].done() {
                        continue;
                    }
                    let (p, q) = (rows[i][j], rows[j][i]);
                    if p == Tri::In || q == Tri::In {
                        t[COMPLETE].checked += 1;
                    } else if p == Tri::Out && q == Tri::Out {
                        let (a, b) = (exact(xs[i]), exact(xs[j]));
                        if conclude(ind, a, b, RECHECK) == Tri::Out && conclude(ind, b, a, RECHECK) == Tri::Out {
                            t[COMPLETE].checked += 1;
                            t[COMPLETE].refuted = Some(w(&[a.v, b.v]));
                        }
                    }
                }
            }
        }
    }
    // 2. ファイバーをたどる（x ごとに F(a)、y ごとに G(b)。時間で止めても両方が粗く調べてあるように交互に）
    let mut cache: HashMap<(u64, u64), Rc<Fibre>> = HashMap::new();
    let mut forward = |base: Member| -> Rc<Fibre> {
        cache
            .entry((base.v.to_bits(), base.r.to_bits()))
            .or_insert_with(|| Rc::new(fibre_at(ind, 1, base.v, base.r, ry.0, false, false)))
            .clone()
    };
    let start = clock.elapsed();
    let mut b_cap = REPS;
    let mut done_x = 0;
    'walk: for k in 0..xs.len().max(ys.len()) {
        if clock.over() {
            break;
        }
        if let Some(&x) = xs.get(k) {
            let a = exact(x);
            let f = forward(a);
            report.pairs += f.reps.len();
            // 0: 各 x に y がある（範囲に無ければ、終域が全体なら範囲の外も探す。走査が全部境目なら何も言わない）
            // （範囲の走査が全部境目のとき・「見つからない」がもう決まっているときは、範囲の外は探さない）
            let wide = (ry.1 && f.reps.is_empty() && !f.blind && t[EACH_HAS].missing.is_none()).then(|| fibre_at(ind, 1, x, 0.0, ry.0, true, false));
            match exists(&f, wide) {
                Some(true) => t[EACH_HAS].checked += 1,
                Some(false) if t[EACH_HAS].missing.is_none() => t[EACH_HAS].missing = Some(w(&[x])),
                _ => {}
            }
            // 1: y は 1 つまで（離れた 2 点）
            if !f.reps.is_empty() {
                t[AT_MOST_ONE].checked += 1;
            }
            if !t[AT_MOST_ONE].done() {
                'pair: for (i, &b1) in f.reps.iter().enumerate() {
                    for &b2 in &f.reps[i + 1..] {
                        if apart(ind, b1, b2, 1.0)
                            && apart(ind, b1, b2, RECHECK)
                            && premise(ind, a, b1, RECHECK)
                            && premise(ind, a, b2, RECHECK)
                        {
                            t[AT_MOST_ONE].refuted = Some(w(&[x, b1.v, b2.v]));
                            break 'pair;
                        }
                    }
                }
            }
            if same {
                for &b in &f.reps {
                    let back = conclude(ind, b, a, 1.0);
                    // 6: 対称律（b R a が確かに入らない）
                    if !t[SYMMETRIC].done() {
                        match back {
                            Tri::In => t[SYMMETRIC].checked += 1,
                            Tri::Out => {
                                if premise(ind, a, b, RECHECK) && conclude(ind, b, a, RECHECK) == Tri::Out {
                                    t[SYMMETRIC].checked += 1;
                                    t[SYMMETRIC].refuted = Some(w(&[x, b.v]));
                                }
                            }
                            Tri::Edge => {}
                        }
                    }
                    // 7: 反対称律（離れた b で b R a が確かに入る）
                    if !t[ANTISYMMETRIC].done() && apart(ind, a, b, 1.0) {
                        match back {
                            Tri::Out => t[ANTISYMMETRIC].checked += 1,
                            Tri::In => {
                                if apart(ind, a, b, RECHECK) && premise(ind, a, b, RECHECK) && conclude(ind, b, a, RECHECK) == Tri::In {
                                    t[ANTISYMMETRIC].checked += 1;
                                    t[ANTISYMMETRIC].refuted = Some(w(&[x, b.v]));
                                }
                            }
                            Tri::Edge => {}
                        }
                    }
                }
                // 8: 推移律（a → b ∈ F(a) → c ∈ F(b) で a R c が確かに入らない）
                if !t[TRANSITIVE].done() {
                    'chain: for b in spread(&f.reps, b_cap) {
                        // 中間の点ごとに時間を見る（ファイバー 1 本が重い関係では、x 1 つの推移律だけで上限を越えた。BF20）。
                        // 途中で止めた x は数えない
                        if clock.over() {
                            break 'walk;
                        }
                        let g = forward(b);
                        for &c in &g.reps {
                            match conclude(ind, a, c, 1.0) {
                                Tri::In => t[TRANSITIVE].checked += 1,
                                Tri::Out => {
                                    if premise(ind, a, b, RECHECK) && premise(ind, b, c, RECHECK) && conclude(ind, a, c, RECHECK) == Tri::Out {
                                        t[TRANSITIVE].checked += 1;
                                        t[TRANSITIVE].refuted = Some(w(&[x, b.v, c.v]));
                                        break 'chain;
                                    }
                                }
                                Tri::Edge => {}
                            }
                        }
                    }
                }
            }
            done_x = k + 1;
            // 時間が足りなそうなら、推移律の中間の点を減らす（16 → 8。それでも足りなければ半分ずつ 2 まで）
            let now = clock.elapsed();
            if (now - start) / done_x as f64 * (xs.len() - done_x) as f64 > clock.limit - now {
                b_cap = if b_cap > REPS_SHORT { REPS_SHORT } else { (b_cap / 2).max(2) };
            }
        }
        if let Some(&y) = ys.get(k) {
            let b = exact(y);
            let g = fibre_at(ind, 0, y, 0.0, rx.0, false, false);
            // 3: 全射（範囲に無ければ、定義域が全体なら範囲の外も探す）
            let wide = (rx.1 && g.reps.is_empty() && !g.blind && t[SURJECTIVE].missing.is_none()).then(|| fibre_at(ind, 0, y, 0.0, rx.0, true, false));
            match exists(&g, wide) {
                Some(true) => t[SURJECTIVE].checked += 1,
                Some(false) if t[SURJECTIVE].missing.is_none() => t[SURJECTIVE].missing = Some(w(&[y])),
                _ => {}
            }
            // 2: 単射（G(b) に離れた 2 点）
            if !g.reps.is_empty() {
                t[INJECTIVE].checked += 1;
            }
            if !t[INJECTIVE].done() {
                'pair: for (i, &a1) in g.reps.iter().enumerate() {
                    for &a2 in &g.reps[i + 1..] {
                        if apart(ind, a1, a2, 1.0)
                            && apart(ind, a1, a2, RECHECK)
                            && premise_back(ind, a1, b, RECHECK)
                            && premise_back(ind, a2, b, RECHECK)
                        {
                            t[INJECTIVE].refuted = Some(w(&[y, a1.v, a2.v]));
                            break 'pair;
                        }
                    }
                }
            }
        }
    }
    report.samples = done_x.min(done_rows);
    for (k, tally) in t.iter().enumerate() {
        if same || k < REFLEXIVE {
            report.verdicts[k] = tally.verdict();
        }
    }
}

/// 平面の標本の点: 範囲の 17 × 17 の格子 ∪ 整数の点（原点に近い順に 64 個まで）。整数の点を先に、格子は粗い所から
fn plane_samples(ranges: [(f64, f64); 2]) -> Vec<f64> {
    let even = |(lo, hi): (f64, f64)| -> Vec<f64> {
        (0..PLANE_GRID).map(|k| if k + 1 == PLANE_GRID { hi } else { lo + (hi - lo) * k as f64 / (PLANE_GRID - 1) as f64 } + 0.0).collect()
    };
    let ints = |(lo, hi): (f64, f64)| -> Vec<f64> {
        let (a, b) = (lo.ceil(), hi.floor());
        if a > b || b - a > 1e4 {
            return Vec::new();
        }
        (0..=(b - a) as usize).map(|k| a + k as f64).collect()
    };
    let mut lattice: Vec<[f64; 2]> = Vec::new();
    for x in ints(ranges[0]) {
        for y in ints(ranges[1]) {
            lattice.push([x, y]);
        }
    }
    lattice.sort_by(|p, q| {
        let key = |p: &[f64; 2]| (p[0].abs() + p[1].abs(), p[0].abs(), p[0] < 0.0, p[1] < 0.0);
        let (a, b) = (key(p), key(q));
        a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)).then(a.3.cmp(&b.3))
    });
    lattice.truncate(MAX_INTEGERS);
    let mut grid: Vec<[f64; 2]> = Vec::new();
    for x in even(ranges[0]) {
        for y in even(ranges[1]) {
            if !lattice.contains(&[x, y]) {
                grid.push([x, y]);
            }
        }
    }
    lattice.into_iter().chain(coarse_first(grid)).flatten().collect()
}

/// 平面の存在の主張（各 p に q がある・全射）: 範囲の標本の行（列）`line` に確かに入る点があれば Some(true)。
/// 無ければ、相手の側が範囲の外へ続くとき（`look_out`）外も探し、見つからなければ Some(false)。
/// 標本が全部境目なら None（近似の関係など。範囲の外も探さず、「見つからない」とも言わない）
fn plane_exists(ind: &Indicator, a: [f64; 2], line: &[Tri], other: [((f64, f64), bool); 2], forward: bool, look_out: bool) -> Option<bool> {
    if line.contains(&Tri::In) {
        return Some(true);
    }
    if line.iter().all(|t| *t == Tri::Edge) || !look_out {
        return None;
    }
    Some(plane_wide(ind, a, other, forward))
}

/// 平面の存在の主張を範囲の外まで探す: 固定した点 `a` の相手を、範囲の 9 × 9 の格子を 2 倍ずつ 10⁶ L まで広げて調べる
/// （範囲の外へ続く座標だけを広げる。確かに入る点が見つかった段で止める）。`forward` なら a が左（a R q を探す）、
/// でなければ a が右（p R a を探す）
fn plane_wide(ind: &Indicator, a: [f64; 2], other: [((f64, f64), bool); 2], forward: bool) -> bool {
    if !other[0].1 && !other[1].1 {
        return false;
    }
    const N: usize = 9;
    let reach = WIDE_REACH * ind.scale.max(1.0);
    let mut half = other.iter().map(|((lo, hi), _)| (hi - lo) / 2.0).fold(0.0f64, f64::max).max(0.5);
    while half <= reach {
        half *= 2.0;
        let axis = |k: usize| -> Vec<f64> {
            let ((lo, hi), wide) = other[k];
            let h = if wide { half } else { (hi - lo) / 2.0 };
            (0..N).map(|i| (lo + hi) / 2.0 + h * (2.0 * i as f64 / (N - 1) as f64 - 1.0)).collect()
        };
        let (us, vs) = (axis(0), axis(1));
        let mut pts = Vec::with_capacity(4 * N * N);
        for &u in &us {
            for &v in &vs {
                if forward {
                    pts.extend([a[0], a[1], u, v]);
                } else {
                    pts.extend([u, v, a[0], a[1]]);
                }
            }
        }
        if ind.classify_many(&pts).contains(&Tri::In) {
            return true;
        }
    }
    false
}

/// 平面の点どうしの関係（4 つ組）の判定: 標本の点どうしの表 χ(p, q) を引く（2.2・RL5 の 4）。
/// 等式のある関係は、写像の性質（0〜3）を判定しない（格 0）
fn judge_plane(
    ind: &Indicator,
    (ps, qs): (&[f64], &[f64]),
    sides: [[((f64, f64), bool); 2]; 2],
    same: bool,
    clock: &Budget,
    report: &mut Report,
) {
    let (np, nq) = (ps.len() / 2, qs.len() / 2);
    let p = |i: usize| [ps[2 * i], ps[2 * i + 1]];
    let q = |j: usize| [qs[2 * j], qs[2 * j + 1]];
    report.planned = np;
    let equations = ind.atoms.iter().any(|a| a.op == Op::Eq);
    let mut rows: Vec<Vec<Tri>> = Vec::new();
    // 行ごとの「各 p に q がある」（範囲の外を探すのも行の中で。「見つからない」が 1 つ決まれば、後の行は外を探さない）
    let mut has: Vec<Option<bool>> = Vec::new();
    for i in 0..np {
        if clock.over() {
            break;
        }
        let pts: Vec<f64> = (0..nq).flat_map(|j| [ps[2 * i], ps[2 * i + 1], qs[2 * j], qs[2 * j + 1]]).collect();
        let row = ind.classify_many(&pts);
        let look_out = !has.contains(&Some(false));
        has.push(if equations { None } else { plane_exists(ind, p(i), &row, sides[1], true, look_out) });
        rows.push(row);
    }
    let done = rows.len();
    report.samples = done;
    report.pairs = rows.iter().flatten().filter(|t| **t == Tri::In).count();
    let recheck = |a: [f64; 2], b: [f64; 2], want: Tri| ind.test_with_margin(&a, &b, RECHECK) == want;
    let far = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt() > SEPARATE * ind.scale * RECHECK;
    let mut t = [Tally::default(); 10];
    if !equations {
        for (i, row) in rows.iter().enumerate() {
            let ins: Vec<usize> = (0..nq).filter(|&j| row[j] == Tri::In).collect();
            // 0: 各 x に y がある（範囲に無ければ、終域が範囲の外へ続くなら外も探した。全部境目なら何も言わない）
            match has[i] {
                Some(true) => t[EACH_HAS].checked += 1,
                Some(false) if t[EACH_HAS].missing.is_none() => t[EACH_HAS].missing = Some(w(&p(i))),
                _ => {}
            }
            // 1: y は 1 つまで
            if !ins.is_empty() {
                t[AT_MOST_ONE].checked += 1;
            }
            if !t[AT_MOST_ONE].done() {
                if let Some(&j2) = ins.iter().find(|&&j2| far(q(ins[0]), q(j2))) {
                    let j1 = ins[0];
                    if recheck(p(i), q(j1), Tri::In) && recheck(p(i), q(j2), Tri::In) {
                        t[AT_MOST_ONE].refuted = Some(w(&[p(i)[0], p(i)[1], q(j1)[0], q(j1)[1], q(j2)[0], q(j2)[1]]));
                    }
                }
            }
        }
        // 3: 全射の範囲の外の探しが時間で途中になったら、全射は「判定できない」
        let mut cut = false;
        for j in 0..nq {
            let col: Vec<Tri> = (0..done).map(|i| rows[i][j]).collect();
            let ins: Vec<usize> = (0..done).filter(|&i| col[i] == Tri::In).collect();
            // 3: 全射（全部の行を調べ終えたときだけ「見つからない」。定義域が範囲の外へ続くなら外も探す）
            if !ins.is_empty() {
                t[SURJECTIVE].checked += 1;
            } else if done == np && t[SURJECTIVE].missing.is_none() {
                if clock.over() && !col.iter().all(|t| *t == Tri::Edge) {
                    cut = true;
                } else {
                    match plane_exists(ind, q(j), &col, sides[0], false, true) {
                        Some(true) => t[SURJECTIVE].checked += 1,
                        Some(false) => t[SURJECTIVE].missing = Some(w(&q(j))),
                        None => {}
                    }
                }
            }
            // 2: 単射
            if !ins.is_empty() {
                t[INJECTIVE].checked += 1;
            }
            if !t[INJECTIVE].done() {
                if let Some(&i2) = ins.iter().find(|&&i2| far(p(ins[0]), p(i2))) {
                    let i1 = ins[0];
                    if recheck(p(i1), q(j), Tri::In) && recheck(p(i2), q(j), Tri::In) {
                        t[INJECTIVE].refuted = Some(w(&[q(j)[0], q(j)[1], p(i1)[0], p(i1)[1], p(i2)[0], p(i2)[1]]));
                    }
                }
            }
        }
        if cut && t[SURJECTIVE].missing.is_none() {
            t[SURJECTIVE] = Tally::default();
        }
    }
    if same {
        let both = |i: usize, j: usize| [p(i)[0], p(i)[1], p(j)[0], p(j)[1]];
        for i in 0..done {
            // 4・5: 反射律・非反射律
            match rows[i][i] {
                Tri::Out => {
                    t[IRREFLEXIVE].checked += 1;
                    if recheck(p(i), p(i), Tri::Out) {
                        t[REFLEXIVE].checked += 1;
                        if !t[REFLEXIVE].done() {
                            t[REFLEXIVE].refuted = Some(w(&p(i)));
                        }
                    }
                }
                Tri::In => {
                    t[REFLEXIVE].checked += 1;
                    if recheck(p(i), p(i), Tri::In) {
                        t[IRREFLEXIVE].checked += 1;
                        if !t[IRREFLEXIVE].done() {
                            t[IRREFLEXIVE].refuted = Some(w(&p(i)));
                        }
                    }
                }
                Tri::Edge => {}
            }
            for j in 0..done {
                let (pq, qp) = (rows[i][j], rows[j][i]);
                // 6・7: 対称律・反対称律
                if pq == Tri::In {
                    match qp {
                        Tri::Out => {
                            if !t[SYMMETRIC].done() && recheck(p(i), p(j), Tri::In) && recheck(p(j), p(i), Tri::Out) {
                                t[SYMMETRIC].refuted = Some(w(&both(i, j)));
                            }
                            t[SYMMETRIC].checked += 1;
                            if i != j {
                                t[ANTISYMMETRIC].checked += 1;
                            }
                        }
                        Tri::In => {
                            t[SYMMETRIC].checked += 1;
                            if i != j && far(p(i), p(j)) && !t[ANTISYMMETRIC].done() && recheck(p(i), p(j), Tri::In) && recheck(p(j), p(i), Tri::In) {
                                t[ANTISYMMETRIC].checked += 1;
                                t[ANTISYMMETRIC].refuted = Some(w(&both(i, j)));
                            }
                        }
                        Tri::Edge => {}
                    }
                }
            }
        }
        // 9: 完全（違う 2 点を先に）
        for diagonal in [false, true] {
            for i in 0..done {
                for j in 0..done {
                    if (i == j) != diagonal || t[COMPLETE].done() {
                        continue;
                    }
                    let (pq, qp) = (rows[i][j], rows[j][i]);
                    if pq == Tri::In || qp == Tri::In {
                        t[COMPLETE].checked += 1;
                    } else if pq == Tri::Out && qp == Tri::Out && recheck(p(i), p(j), Tri::Out) && recheck(p(j), p(i), Tri::Out) {
                        t[COMPLETE].checked += 1;
                        t[COMPLETE].refuted = Some(w(&both(i, j)));
                    }
                }
            }
        }
        // 8: 推移律（b・c は、入る点の中から等間隔に 16 個ずつ）
        let pick = |row: &[Tri]| -> Vec<usize> {
            let ins: Vec<usize> = (0..done).filter(|&j| row[j] == Tri::In).collect();
            if ins.len() <= REPS {
                return ins;
            }
            (0..REPS).map(|k| ins[k * (ins.len() - 1) / (REPS - 1)]).collect()
        };
        'chain: for i in 0..done {
            for j in pick(&rows[i]) {
                for k in pick(&rows[j]) {
                    match rows[i][k] {
                        Tri::In => t[TRANSITIVE].checked += 1,
                        Tri::Out => {
                            if recheck(p(i), p(j), Tri::In) && recheck(p(j), p(k), Tri::In) && recheck(p(i), p(k), Tri::Out) {
                                t[TRANSITIVE].checked += 1;
                                t[TRANSITIVE].refuted = Some(w(&[p(i)[0], p(i)[1], p(j)[0], p(j)[1], p(k)[0], p(k)[1]]));
                                break 'chain;
                            }
                        }
                        Tri::Edge => {}
                    }
                }
            }
        }
    }
    for (k, tally) in t.iter().enumerate() {
        let shown = if k < REFLEXIVE { !equations } else { same };
        if shown {
            report.verdicts[k] = tally.verdict();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_formula;

    fn indicator(src: &str, vars: &[&str]) -> Indicator {
        let f = parse_formula(src, &[]).unwrap_or_else(|e| panic!("{src}: {e}"));
        let vars: Vec<String> = vars.iter().map(|v| v.to_string()).collect();
        Indicator::from_formula(&f, &vars, &Params::new(), Vec::new(), QUANT_VIEW).unwrap_or_else(|e| panic!("{src}: {e}")).with_scale(10.0)
    }

    #[test]
    fn sample_values() {
        let v = grid_values((-5.0, 5.0), &[0.25], 97);
        assert!(v.windows(2).all(|p| p[0] < p[1]));
        for x in [-5.0, -4.0, 0.0, 0.25, 3.0, 5.0] {
            assert!(v.contains(&x), "{x}");
        }
        // 0 は −0 でなく 0、整数が先
        let o = nice_order(v);
        assert_eq!(o[..3], [0.0, 1.0, -1.0]);
        assert!(o[0].is_sign_positive());
        // 整数が多い範囲は 64 個までに間引き、0 を含む
        let big = grid_values((-1000.0, 1000.0), &[], 3);
        let ints = big.iter().filter(|x| is_integer(**x)).count();
        assert!(ints <= MAX_INTEGERS + 3 && big.contains(&0.0), "{ints}");
    }

    #[test]
    fn three_valued_membership() {
        // 不等式の特別な点の規則: 整数の点で g がちょうど 0 なら不等号どおり（xy ≥ 0 の (1, 0) は入る。(0.5, 0) は境目）
        let ind = indicator("x*y >= 0", &["x", "y"]);
        assert_eq!(ind.test(&[1.0], &[0.0]), Tri::In);
        assert_eq!(ind.test(&[0.5], &[0.0]), Tri::Edge);
        assert_eq!(ind.test(&[1.0], &[-1.0]), Tri::Out);
        let strict = indicator("x < y", &["x", "y"]);
        assert_eq!(strict.test(&[2.0], &[2.0]), Tri::Out);
        assert_eq!(strict.test(&[2.5], &[2.5]), Tri::Edge);
        // 等式: ちょうど 0・距離が遠い・近いけれど 0 でない（境目）
        let eq = indicator("y = x + 0.000001", &["x", "y"]);
        assert_eq!(eq.test(&[1.0], &[1.0]), Tri::Edge);
        assert_eq!(eq.test(&[1.0], &[2.0]), Tri::Out);
        let id = indicator("y = x", &["x", "y"]);
        assert_eq!(id.test(&[0.3], &[0.3]), Tri::In);
        // 太い関係 ⌊x⌋ = ⌊y⌋（勾配が 0）
        let fl = indicator("floor(x) = floor(y)", &["x", "y"]);
        assert_eq!(fl.test(&[0.5], &[0.7]), Tri::In);
        assert_eq!(fl.test(&[0.5], &[1.5]), Tri::Out);
        // 段差のすぐ近く（片側の差分が跳ぶ）は「入らない」と言わない
        assert_eq!(fl.test(&[0.999_999_9], &[1.5]), Tri::Edge);
        // 定義域の外は入らない。定義域の端の丸めは境目
        let sq = indicator("y <= sqrt(x)", &["x", "y"]);
        assert_eq!(sq.test(&[-1.0], &[0.0]), Tri::Out);
        assert_eq!(sq.test(&[4.0], &[1.0]), Tri::In);
        // 余白 10 倍では境目が広がる
        let near = indicator("y < x + 0.00000001", &["x", "y"]);
        assert_eq!(near.test(&[1.0], &[1.0]), Tri::In);
        assert_eq!(near.test_with_margin(&[1.0], &[1.0], RECHECK), Tri::Edge);
    }

    #[test]
    fn fibres_of_curves_and_regions() {
        // y² = x の F(4) は ±2（符号の変化で詰めた根）
        let ind = indicator("y^2 = x", &["x", "y"]);
        let f = fibre(&ind, 4.0, (-5.0, 5.0), false);
        let mut pts = f.representatives();
        pts.sort_by(f64::total_cmp);
        assert_eq!(pts.len(), 2, "{pts:?}");
        assert!((pts[0] + 2.0).abs() < 1e-12 && (pts[1] - 2.0).abs() < 1e-12, "{pts:?}");
        // y = 10x の F(3) は範囲の外の 30（wide のときだけ）
        let ten = indicator("y = 10*x", &["x", "y"]);
        assert!(fibre(&ten, 3.0, (-5.0, 5.0), false).is_empty());
        let wide = fibre(&ten, 3.0, (-5.0, 5.0), true);
        assert!(wide.points.iter().any(|p| (p - 30.0).abs() < 1e-9), "{:?}", wide.points);
        // |x − y| ≤ 1 の F(0) は区間 [−1, 1]（端は二分法で詰めた目安）
        let band = indicator("abs(x - y) <= 1", &["x", "y"]);
        let f = fibre(&band, 0.0, (-5.0, 5.0), false);
        assert_eq!(f.intervals.len(), 1);
        let (lo, hi) = f.intervals[0];
        assert!((lo + 1.0).abs() < 1e-9 && (hi - 1.0).abs() < 1e-9, "{lo} {hi}");
        // y² = x の F(0) は触れる根 0 だけ（標本の点 0 でちょうど 0 なので、確かな点）。y² = x − 10⁻⁴ の F(0) は空
        assert_eq!(fibre(&ind, 0.0, (-5.0, 5.0), false).representatives(), vec![0.0]);
        let off = indicator("y^2 = x - 0.0001", &["x", "y"]);
        let f = fibre(&off, 0.0, (-5.0, 5.0), true);
        assert!(f.is_empty() && f.points.is_empty() && f.touching.is_empty(), "{f:?}");
        // 極（tan の跳び）で符号が変わる所は根にしない
        let tan = indicator("tan(y) = 0.5", &["x", "y"]);
        let f = fibre(&tan, 0.0, (-5.0, 5.0), false);
        assert!(f.points.iter().all(|p| (p.tan() - 0.5).abs() < 1e-9), "{:?}", f.points);
        assert_eq!(f.points.len(), 3, "{:?}", f.points);
    }
}
