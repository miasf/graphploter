//! 座標の関係の図が、空・1 点・全部に見えるとき、それが本当かを、数の丸めなしで確かめる。
//!
//! 球 $x^2+y^2+z^2+w^2<1$ の $w=1$ の断面は空、$\ge1$ の断面は全部、$\le1$ の断面は 1 点。どれも $1-1$ がちょうど 0 になることで決まり、
//! 外側へ広げる区間の計算（[`crate::section_point`]）では決まらない。ここでは、書いた式に断面の値を入れた文
//! $\exists x\,\exists y\,\exists z\,(\dots)$・$\forall x\,\forall y\,\forall z\,(\dots)$ を [`crate::judge`] で調べる。示せなければ何も言わない。
//!
//! 回転の行列は $\cos$・$\sin$ の近い値なので、そのままでは正確な文にならない。次の 2 つだけを受ける:
//! - どの回転でも式が変わらない（$(P_i-c_i)\partial_jG-(P_j-c_j)\partial_iG$ がどこでも 0）。回す前の式で調べる
//! - どの回転も 90° の倍数。座標の入れ替えと符号で書く
//!
//! 関数は、計算エンジンと文の読みで値が違わないものだけを受ける（負の数の根号は、計算エンジンでは複素数、文では値なし）。

use crate::equation::{coord_name, rot_dims, Space};
use crate::eval::Params;
use crate::functions::Func;
use crate::judge;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel};
use std::cell::RefCell;

type Relation = (Expr, Rel, Expr);

/// 最後に図形にした関係（回す前・断面の値を入れる前の式）
#[derive(Clone)]
pub(crate) struct Written {
    rels: Vec<Relation>,
    params: Params,
    space: Space,
}

thread_local! {
    static LAST: RefCell<Option<Written>> = const { RefCell::new(None) };
}

/// 図形にした関係を覚える（[`crate::equation`] の陰関数と連立）
pub(crate) fn record(rels: Vec<Relation>, params: &Params, space: &Space) {
    LAST.with(|l| *l.borrow_mut() = (!space.flat_slice && !space.complex_coords).then(|| Written { rels, params: params.clone(), space: space.clone() }));
}

/// 覚えた関係を取り出す（計算の前に空にしてから使う）
pub(crate) fn take() -> Option<Written> {
    LAST.with(|l| l.borrow_mut().take())
}

/// 正確に分かったこと
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Proof {
    /// どの点でも成り立たない
    Empty,
    /// どの点でも成り立つ
    Whole,
    /// この 1 点だけ
    Point([f64; 3]),
    /// 渡した点の近くに、点が 2 つ以上ある
    Many,
    Unknown,
}

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn chain(l: Expr, rel: Rel, r: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![l, r], rels: vec![rel], pos: vec![0; 2] })
}

fn quantified(exists: bool, vars: &[String], body: Formula) -> Formula {
    vars.iter().rev().fold(body, |f, v| Formula::Quant { exists, var: v.clone(), range: None, body: Box::new(f) })
}

/// 計算エンジンと文の読みで、値が同じ関数だけか。根号の中身は `roots` へ
fn plain(e: &Expr, known: &dyn Fn(&str) -> bool, roots: &mut Vec<Expr>) -> bool {
    match e {
        Expr::Num(v) => v.is_finite(),
        Expr::Const(c) => matches!(c, Constant::Pi | Constant::E),
        Expr::Var(v) => known(v),
        Expr::Neg(a) => plain(a, known, roots),
        Expr::Bin(BinOp::Pow, a, b) => matches!(**b, Expr::Num(k) if k.fract() == 0.0 && k.abs() <= 64.0) && plain(a, known, roots),
        Expr::Bin(_, a, b) => plain(a, known, roots) && plain(b, known, roots),
        Expr::Call(f, args) => {
            if *f == Func::Sqrt {
                roots.extend(args.first().cloned());
            }
            matches!(f, Func::Abs | Func::Min | Func::Max | Func::Sqrt | Func::Exp | Func::Sin | Func::Cos) && args.iter().all(|a| plain(a, known, roots))
        }
        _ => false,
    }
}

impl Written {
    /// 0 でない回転の、座標の組と角
    fn turns(&self) -> Vec<(usize, usize, f64)> {
        let n = rot_dims(self.space.dims);
        (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).zip(&self.space.rotation).filter(|(_, a)| **a != 0.0).map(|((i, j), a)| (i, j, *a)).collect()
    }

    fn center(&self, k: usize) -> f64 {
        self.space.center.get(k).copied().unwrap_or(0.0)
    }

    /// 周期のある関係で、全部の座標をどう動かしても成り立たないと示せたか（[`crate::periods`]）。回しても、どこで切っても空
    pub(crate) fn nowhere(&self) -> bool {
        if !self.space.ranged().is_empty() || self.space.surface.is_some() || !self.space.complex_params.is_empty() {
            return false;
        }
        let coords: Vec<String> = (0..self.space.dims).map(coord_name).collect();
        let mut params = self.space.with_hidden(&self.params);
        coords.iter().for_each(|c| {
            params.remove(c);
        });
        self.rels.iter().any(|(l, rel, r)| crate::periods::nowhere(l, *rel, r, &coords, &params))
    }

    /// 断面の点についての文。`text` は、行と定義の文字（f64 に収まらない桁を戻す）。正確に書けなければ None
    pub(crate) fn exact(&self, text: &str) -> Option<Section> {
        if !self.space.ranged().is_empty() || self.space.surface.is_some() {
            return None;
        }
        let params = self.space.with_hidden(&self.params);
        let n = self.space.dims;
        let real = |v: &str| params.get(v).is_none_or(|c| c.im == 0.0) && !self.space.complex_params.iter().any(|p| p == v);
        let known = |v: &str| real(v) && (params.contains_key(v) || (0..n).any(|k| coord_name(k) == v));
        let mut rels = Vec::with_capacity(self.rels.len());
        let mut roots = Vec::new();
        for (l, rel, r) in &self.rels {
            if !plain(l, &known, &mut roots) || !plain(r, &known, &mut roots) {
                return None;
            }
            rels.push((judge::with_digits(text, l)?, *rel, judge::with_digits(text, r)?));
        }
        let coords: Vec<String> = (0..n).map(coord_name).collect();
        // 全部の座標を動かす文では、断面の値は使わない
        let mut free = params.clone();
        coords.iter().for_each(|c| {
            free.remove(c);
        });
        let everywhere = |f: Formula| judge::holds(&quantified(false, &coords, f), &free) == Some(true);
        if !roots.into_iter().all(|a| everywhere(chain(a, Rel::Ge, num(0.0)))) {
            return None;
        }
        let turns = self.turns();
        if !turns.is_empty() {
            let quarter = |a: f64| (a / std::f64::consts::FRAC_PI_2 - (a / std::f64::consts::FRAC_PI_2).round()).abs() < 1e-12;
            // 式の変わらない回転は、しなくても同じ
            let kept = |i: usize, j: usize| {
                i < n && j < n && rels.iter().all(|(l, _, r)| {
                    let g = bin(BinOp::Sub, l.clone(), r.clone());
                    let (Ok(di), Ok(dj)) = (crate::diff::diff(&g, &coords[i]), crate::diff::diff(&g, &coords[j])) else { return false };
                    let arm = |k: usize| bin(BinOp::Sub, Expr::Var(coords[k].clone()), num(self.center(k)));
                    everywhere(chain(bin(BinOp::Mul, arm(i), dj), Rel::Eq, bin(BinOp::Mul, arm(j), di)))
                })
            };
            if !turns.iter().all(|&(i, j, _)| kept(i, j)) {
                if !turns.iter().all(|t| quarter(t.2)) {
                    return None;
                }
                let m = self.quarters(&turns);
                let turned = |e: &Expr| e.substitute(&|v: &str| coords.iter().position(|c| c == v).map(|k| self.turned_coord(&m, k)));
                rels = rels.into_iter().map(|(l, rel, r)| (turned(&l), rel, turned(&r))).collect();
            }
        }
        let shown = self.space.shown().to_vec();
        let body = Formula::And(rels.into_iter().map(|(l, rel, r)| chain(l, rel, r)).collect());
        Some(Section { body, shown, params })
    }

    /// 90° の倍数の回転の行列（0・±1 だけ。[`Space::rotation_matrix`] と同じ順）
    fn quarters(&self, turns: &[(usize, usize, f64)]) -> Vec<Vec<f64>> {
        let n = rot_dims(self.space.dims);
        let mut m: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| (i == j) as u8 as f64).collect()).collect();
        for &(i, j, a) in turns {
            let (c, s) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][(a / std::f64::consts::FRAC_PI_2).round().rem_euclid(4.0) as usize];
            let (ri, rj) = (m[i].clone(), m[j].clone());
            for (col, (pi, pj)) in ri.iter().zip(&rj).enumerate() {
                m[i][col] = c * pi - s * pj;
                m[j][col] = s * pi + c * pj;
            }
        }
        m
    }

    /// 回した後の座標 $q$ で書いた、元の座標 $p_k=c_k+\sum_jR_{jk}(q_j-c_j)$。次元より先の座標は 0
    fn turned_coord(&self, m: &[Vec<f64>], k: usize) -> Expr {
        (0..m.len()).filter(|&j| m[j][k] != 0.0).fold(num(self.center(k)), |acc, j| {
            let q = if j < self.space.dims { Expr::Var(coord_name(j)) } else { num(0.0) };
            bin(if m[j][k] > 0.0 { BinOp::Add } else { BinOp::Sub }, acc, bin(BinOp::Sub, q, num(self.center(j))))
        })
    }

    /// 点 `at` の左辺 − 右辺の大きさが、どの関係でも計算の丸めと見分けられないか
    pub(crate) fn within_rounding(&self, at: [f64; 3]) -> bool {
        let shown = self.space.shown();
        let consts = self.space.with_hidden(&self.params);
        let rot = self.space.rotation_matrix();
        let value = |v: &str| shown.iter().position(|s| s == v).map(|k| at[k]).or_else(|| consts.get(v).map(|c| c.re));
        !self.rels.is_empty()
            && self.rels.iter().all(|(l, _, r)| {
                let g = bin(BinOp::Sub, l.clone(), r.clone());
                let g = rot.as_ref().map_or_else(|| g.clone(), |m| crate::equation::rotate_coords(&g, m, &self.space));
                rounded(&g, &value).is_some_and(|(v, err)| v.abs() <= 4.0 * err)
            })
    }

    /// 端を含まない不等式があるか
    pub(crate) fn strict(&self) -> bool {
        self.rels.iter().any(|r| matches!(r.1, Rel::Lt | Rel::Gt))
    }
}

/// 式の値と、そこまでの計算の丸めの大きさの見積もり。見積もれない関数があれば None
fn rounded(e: &Expr, value: &dyn Fn(&str) -> Option<f64>) -> Option<(f64, f64)> {
    let ulp = |v: f64| f64::EPSILON * v.abs();
    Some(match e {
        // 短い小数でない数（回転の cos・sin）は、近い値
        Expr::Num(v) => (*v, if judge::plain_number(*v).is_some() { 0.0 } else { ulp(*v) }),
        Expr::Const(Constant::Pi) => (std::f64::consts::PI, f64::EPSILON),
        Expr::Const(Constant::E) => (std::f64::consts::E, f64::EPSILON),
        Expr::Var(v) => (value(v)?, 0.0),
        Expr::Neg(a) => {
            let (v, d) = rounded(a, value)?;
            (-v, d)
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            let Expr::Num(k) = **b else { return None };
            if k.fract() != 0.0 || !(1.0..=64.0).contains(&k) {
                return None;
            }
            let (v, d) = rounded(a, value)?;
            let p = v.powi(k as i32);
            (p, k * v.abs().powi(k as i32 - 1) * d + k * ulp(p))
        }
        Expr::Bin(op, a, b) => {
            let ((x, dx), (y, dy)) = (rounded(a, value)?, rounded(b, value)?);
            let (v, d) = match op {
                BinOp::Add => (x + y, dx + dy),
                BinOp::Sub => (x - y, dx + dy),
                BinOp::Mul => (x * y, x.abs() * dy + y.abs() * dx),
                BinOp::Div if y != 0.0 => (x / y, (dx + (x / y).abs() * dy) / y.abs()),
                _ => return None,
            };
            (v, d + ulp(v))
        }
        Expr::Call(Func::Abs, args) => {
            let (v, d) = rounded(args.first()?, value)?;
            (v.abs(), d)
        }
        _ => return None,
    })
}

/// 断面の点 (x, y, z) についての、量化の前の文
pub(crate) struct Section {
    body: Formula,
    shown: Vec<String>,
    params: Params,
}

impl Section {
    fn holds(&self, f: &Formula) -> Option<bool> {
        crate::expand::isolated(|| judge::holds(f, &self.params))
    }

    /// 空・全部・`near` の近くの 1 点だけ、のどれかを示す
    pub(crate) fn prove(&self, near: Option<[f64; 3]>) -> Proof {
        if self.holds(&quantified(true, &self.shown, self.body.clone())) == Some(false) {
            return Proof::Empty;
        }
        if self.holds(&quantified(false, &self.shown, self.body.clone())) == Some(true) {
            return Proof::Whole;
        }
        let Some(near) = near else { return Proof::Unknown };
        // 数で求めた場所の近くの、短い小数の点で成り立つもの
        for digits in 0..=12 {
            let p = near.map(|v| format!("{v:.digits$}").parse::<f64>().unwrap_or(v) + 0.0);
            let at = |v: &str| self.shown.iter().position(|s| s == v).map(|k| num(p[k]));
            if self.holds(&crate::logic::substitute(&self.body, &at)) != Some(true) {
                continue;
            }
            let same = Formula::And(self.shown.iter().zip(p).map(|(s, v)| chain(Expr::Var(s.clone()), Rel::Eq, num(v))).collect());
            let only = Formula::Implies(Box::new(self.body.clone()), Box::new(same));
            return match self.holds(&quantified(false, &self.shown, only)) {
                Some(true) => Proof::Point(p),
                Some(false) => Proof::Many,
                None => Proof::Unknown,
            };
        }
        Proof::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equation::compile_with;

    const X_W: usize = 2;

    /// 4 次元の行 `src` の、w = `w` の断面について示せたこと。`turn` は x–w の回転と、その中心の x
    fn proof(src: &str, w: f64, near: [f64; 3], turn: (f64, f64)) -> Proof {
        let mut space = Space::basic(4, [0, 1, 2], vec![0.0, 0.0, 0.0, w]);
        space.rotation = vec![0.0; 10];
        space.rotation[X_W] = turn.0;
        space.center = vec![turn.1, 0.0, 0.0, 0.0, 0.0];
        take();
        compile_with(src, &Params::new(), &space).unwrap();
        take().unwrap().exact(src).map_or(Proof::Unknown, |s| s.prove(Some(near)))
    }

    const O: [f64; 3] = [1e-10, 0.0, -2e-11];

    #[test]
    fn closed_and_open_ends_are_told_apart() {
        for (src, w, want) in [
            ("x^2+y^2+z^2+w^2<1", 1.0, Proof::Empty),
            ("x^2+y^2+z^2+w^2<=1", 1.0, Proof::Point([0.0; 3])),
            ("x^2+y^2+z^2+w^2=1", 1.0, Proof::Point([0.0; 3])),
            ("x^2+y^2+z^2+w^2>=1", 1.0, Proof::Whole),
            // 原点だけが外
            ("x^2+y^2+z^2+w^2>1", 1.0, Proof::Many),
            ("x^2+y^2+z^2+w^2<0.36", 0.6, Proof::Empty),
            ("x^2+y^2+z^2+w^2<=0.36", 0.6, Proof::Point([0.0; 3])),
            ("x^2+y^2+z^2+w^2<0.8", 0.89, Proof::Many),
            ("abs(x)+abs(y)+abs(z)+abs(w)<1", 1.0, Proof::Empty),
            ("abs(x)+abs(y)+abs(z)+abs(w)<=1", 1.0, Proof::Point([0.0; 3])),
            ("sqrt(x^2+y^2+z^2+w^2)<1", 1.0, Proof::Empty),
            ("sqrt(x^2+y^2+z^2+w^2)>=1", 1.0, Proof::Whole),
            ("x^2+y^2+z^2<0.1+0.7-w", 0.8, Proof::Empty),
            ("x^2+y^2+z^2<=0.1+0.7-w", 0.8, Proof::Point([0.0; 3])),
        ] {
            assert_eq!(proof(src, w, O, (0.0, 0.0)), want, "{src}, w = {w}");
        }
        // 半径 10⁻⁵・10⁻⁷ の球は、空でも 1 点でもない
        for src in ["x^2+y^2+z^2+w^2<=1+10^(-14)", "x^2+y^2+z^2+w^2<1+10^(-14)", "x^2+y^2+z^2+w^2=1+10^(-10)"] {
            let p = proof(src, 1.0, O, (0.0, 0.0));
            assert!(matches!(p, Proof::Many | Proof::Unknown), "{src}: {p:?}");
        }
    }

    /// f64 に収まらない桁・複素数になる根号では、空・全部と言わない
    #[test]
    fn nothing_is_claimed_from_rounded_numbers() {
        for (src, w) in [("x^2+y^2+z^2+w^2<1.00000000000000000001", 1.0), ("x^2+y^2+z^2+w^2>=1.00000000000000000001", 1.0), ("sqrt(x)^2+w<0", 1.0)] {
            let p = proof(src, w, O, (0.0, 0.0));
            assert!(!matches!(p, Proof::Empty | Proof::Whole | Proof::Point(_)), "{src}: {p:?}");
        }
    }

    #[test]
    fn turned_figures() {
        // 回転の中心がまん中の球は、どの角でも同じ
        assert_eq!(proof("x^2+y^2+z^2+w^2<1", 1.0, O, (0.7, 0.0)), Proof::Empty);
        assert_eq!(proof("x^2+y^2+z^2+w^2>=1", 1.0, O, (0.7, 0.0)), Proof::Whole);
        assert_eq!(proof("x^2+y^2+z^2+w^2<=1", 1.0, O, (0.7, 0.0)), Proof::Point([0.0; 3]));
        // まん中がずれていれば、同じではない
        let p = proof("x^2+y^2+z^2+w^2<1", 1.0, O, (0.7, 0.5));
        assert!(!matches!(p, Proof::Empty | Proof::Whole), "{p:?}");
        // 90°: 楕円体の x の半径 2 が、w の向きになる
        let q = std::f64::consts::FRAC_PI_2;
        assert_eq!(proof("x^2/4+y^2+z^2+w^2<1", 2.0, O, (q, 0.0)), Proof::Empty);
        assert_eq!(proof("x^2/4+y^2+z^2+w^2<=1", 2.0, O, (-q, 0.0)), Proof::Point([0.0; 3]));
        assert_eq!(proof("x^2/4+y^2+z^2+w^2<1", 1.5, O, (q, 0.0)), Proof::Many);
        // 中心 (1/2, 0) のまわりの 90° で、x = 5/2 は w = ±2 か、反対の側 x = −3/2 へ。(x−1/2)² が w² になる
        assert_eq!(proof("(x-0.5)^2+y^2+z^2+(w/2)^2<4", 2.0, [0.5, 0.0, 0.0], (q, 0.5)), Proof::Empty);
        assert_eq!(proof("(x-0.5)^2+y^2+z^2+(w/2)^2<=4", 2.0, [0.5, 0.0, 0.0], (q, 0.5)), Proof::Point([0.5, 0.0, 0.0]));
    }

    #[test]
    fn rounding_is_estimated() {
        let at = |src: &str, w: f64, turn: f64, p: [f64; 3]| {
            let mut space = Space::basic(4, [0, 1, 2], vec![0.0, 0.0, 0.0, w]);
            space.rotation = vec![0.0; 10];
            space.rotation[X_W] = turn;
            space.center = vec![0.0; 5];
            take();
            compile_with(src, &Params::new(), &space).unwrap();
            take().unwrap().within_rounding(p)
        };
        assert!(at("x^2+2y^2+z^2+w^2<=1", 1.0, 0.7, [0.0; 3]));
        // 回した、まん中の遠い小さい球（半径 10⁻⁷）は、丸めより大きい
        let (s, c) = 0.7f64.sin_cos();
        assert!(!at("(x-1)^2+(y-1)^2+z^2+w^2<=10^(-14)", s, 0.7, [c, 1.0, 0.0]));
        assert!(!at("x^2+y^2+z^2+w^2<=1", 0.9, 0.7, [0.0; 3]));
    }
}
