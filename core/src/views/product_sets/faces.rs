//! 連続に動く成分が 2 つ以上ある直積 $\{(x,y,z)\in\{0,1\}^3\times[0,1]\times[0,2]\mid\sum_ix_i+y+z=2\}$。
//!
//! とびとびの成分を決めるごとに、残りの条件は連続の成分だけの条件になる。1 次の等式・不等式なら凸多面体なので、頂点を並べて
//! （[`crate::views::choice::linear::section`]。二重記述法）、空か・点か・線分か・何次元かをちょうど決める。同じ形はまとめて数える。
//! 1 次でない条件は、空かどうかだけを論理の道で決め、決まらなければ断る

use dashu::integer::UBig;

use super::super::choice::linear::{section, Face};
use super::super::point_letters;
use super::super::set_of_sets::{number_text, SHOWN};
use super::super::setmath::Num;
use super::{count_text, holds, put_sums, too_many, Axis, Counted, Space, LISTED, UNSURE};
use crate::parser::{Expr, Formula, SetE};
use crate::scene::{Layer, Role, Scene, BREAK, P3};

/// とびとびの成分を決めたときの、連続の成分の範囲（空でないもの）
#[derive(Debug, Clone)]
pub(super) enum Shape {
    /// 凸多面体の和
    Faces(Vec<Face>),
    /// 空でないことだけ分かる（1 次でない条件）
    Curved,
}

pub(super) struct Sections {
    pub pieces: Vec<(Shape, UBig)>,
    pub empty: UBig,
}

const CURVED: &str = "連続に動く成分が 2 つ以上ある、とびとびの成分との直積は、条件が連続の成分の 1 次の等式・不等式のときだけ、次元まで調べられます";

/// 連続の成分の仮の名前
fn letter(k: usize) -> String {
    format!("?line{k}")
}

/// 連続の成分の、見せる名前
pub(super) fn names(s: &Space) -> Vec<String> {
    s.lines()
        .into_iter()
        .map(|k| {
            let Some((n, at)) = s.letters.iter().find(|l| l.1.contains(&k)) else { return String::new() };
            let n = crate::expand::screen_name(n);
            if at.len() == 1 { n } else { format!("{n}_{}", at.iter().position(|a| *a == k).unwrap_or(0) + 1) }
        })
        .collect()
}

/// 条件の中の連続の成分を、仮の名前に
fn lined(s: &Space, f: &Formula, point: &[Option<Num>]) -> Formula {
    let lines = s.lines();
    let f = f.rewrite_exprs(&|e| s.component(e).filter(|k| lines.contains(k)).map(|k| Expr::Var(letter(k))));
    // ベクトルのままの y・動く番号の y_(i)
    s.letters.iter().filter(|l| l.1.len() > 1 && l.1.iter().any(|k| lines.contains(k))).fold(f, |f, (n, at)| {
        let v: Option<Vec<Expr>> = at.iter().map(|k| if lines.contains(k) { Some(Expr::Var(letter(*k))) } else { point.get(*k)?.as_ref().map(Num::expr) }).collect();
        v.map_or(f.clone(), |v| point_letters::put_formula(&f, n, v))
    })
}

/// 条件 `f` をみたす連続の成分の範囲（空なら None）
fn solved(s: &Space, f: Formula) -> Result<Option<Shape>, String> {
    let lines = s.lines();
    let vars: Vec<String> = lines.iter().map(|k| letter(*k)).collect();
    let mut all: Vec<Formula> = Vec::new();
    for (k, v) in lines.iter().zip(&vars) {
        let Axis::Line(range) = &s.axes[*k] else { return Err(UNSURE.into()) };
        all.push(Formula::In(Expr::Var(v.clone()), range.clone()));
    }
    all.push(f);
    let whole = Formula::And(all);
    if let Some(faces) = section(&whole, &vars) {
        return Ok((!faces.is_empty()).then_some(Shape::Faces(faces)));
    }
    // 1 次でない条件: ∃ の文が決まれば、空かどうか
    let Formula::And(mut all) = whole else { return Err(CURVED.into()) };
    let body = all.pop().unwrap_or(Formula::True);
    let asked = lines.iter().zip(&vars).rev().fold(body, |body, (k, v)| {
        let range = if let Axis::Line(r) = &s.axes[*k] { r.clone() } else { SetE::Numbers('ℝ') };
        Formula::Quant { exists: true, var: v.clone(), range: Some(Box::new(range)), body: Box::new(body) }
    });
    match holds(&asked) {
        Ok(true) => Ok(Some(Shape::Curved)),
        Ok(false) => Ok(None),
        Err(_) => Err(CURVED.into()),
    }
}

/// 全部の選び方を調べる
pub(super) fn answer(s: &Space) -> Result<Sections, String> {
    let mut out = Sections { pieces: Vec::new(), empty: UBig::ZERO };
    let mut seen: Vec<String> = Vec::new();
    let mut add = |shape: Option<Shape>, n: &UBig| {
        let Some(shape) = shape else {
            out.empty += n;
            return;
        };
        let key = match &shape {
            Shape::Faces(v) => v.iter().map(|f| format!("{:?}{}", f.vertices.iter().map(|v| point_text(v)).collect::<Vec<_>>(), f.text())).collect(),
            Shape::Curved => "?".to_string(),
        };
        match seen.iter().position(|k| *k == key) {
            Some(k) => out.pieces[k].1 += n,
            None => {
                seen.push(key);
                out.pieces.push((shape, n.clone()));
            }
        }
    };
    match s.table() {
        Counted::Table(sums, rows, conds) => {
            for r in &rows {
                add(solved(s, lined(s, &put_sums(&conds, &sums, r), &[]))?, &r.count);
            }
        }
        Counted::Other => {
            let total = s.total();
            let n = u64::try_from(&total).ok().filter(|n| *n <= LISTED).ok_or_else(|| too_many(&total))?;
            for r in 0..n {
                let p = s.point(r);
                let conds = Formula::And(s.conds.iter().map(|f| lined(s, f, &p)).collect());
                add(solved(s, conds.rewrite_exprs(&|e| s.component(e).and_then(|k| p[k].as_ref()).map(Num::expr)))?, &UBig::ONE);
            }
        }
    }
    Ok(out)
}

fn point_text(v: &[Num]) -> String {
    format!("({})", v.iter().map(number_text).collect::<Vec<_>>().join(", "))
}

impl Face {
    /// 形の文: 点・線分・多角形・多面体
    fn text(&self) -> String {
        let list = |n: usize| self.vertices.iter().take(n).map(|v| point_text(v)).collect::<Vec<_>>().join("・");
        let rim = if self.open { "（入らない縁がある）" } else { "" };
        if !self.bounded {
            return format!(" {} 次元の、限りなく伸びる範囲{rim}", self.dims);
        }
        match self.dims {
            0 => format!(" {} の 1 点", list(1)),
            1 => format!(" {} を結ぶ線分{rim}", list(2)),
            2 => format!(" {} を頂点とする {} 角形{rim}", if self.vertices.len() > SHOWN { "…".into() } else { list(SHOWN) }, self.vertices.len()),
            d => format!(" {d} 次元の多面体（頂点 {} 個）{rim}", self.vertices.len()),
        }
    }
}

impl Sections {
    /// 点だけなら、その個数
    pub(super) fn points(&self) -> Option<UBig> {
        self.pieces.iter().try_fold(UBig::ZERO, |n, (s, times)| match s {
            Shape::Faces(v) if v.iter().all(|f| f.dims == 0) => Some(n + times * UBig::from(v.len())),
            _ => None,
        })
    }

    /// 限り無く多くの点があると分かるか
    pub(super) fn endless(&self) -> bool {
        self.pieces.iter().any(|(s, _)| matches!(s, Shape::Faces(v) if v.iter().any(|f| f.dims > 0)))
    }

    /// 種類の文と、注
    pub(super) fn told(&self, s: &Space) -> (String, Vec<String>) {
        let mut notes = Vec::new();
        let label = format!("({})", names(s).join(", "));
        if self.pieces.is_empty() {
            notes.push("とびとびの成分のどの選び方でも、条件をみたす点がありません".into());
            return ("空集合".into(), notes);
        }
        if self.empty > UBig::ZERO {
            notes.push(format!("とびとびの成分の選び方のうち {} 通りでは、空です", count_text(&self.empty)));
        }
        let shape = |s: &Shape| match s {
            Shape::Faces(v) => v.iter().map(Face::text).collect::<Vec<_>>().join(" と "),
            Shape::Curved => "空でない範囲（1 次でない条件なので、次元は調べていません）".into(),
        };
        let list = self.pieces.iter().take(SHOWN).map(|(p, n)| format!("{label} が{}（{} 通り）", shape(p), count_text(n))).collect::<Vec<_>>().join("、");
        let list = format!("{list}{}", if self.pieces.len() > SHOWN { "、…" } else { "" });
        if let Some(n) = self.points() {
            return (format!("有限集合（{} 個: {list}）", count_text(&n)), notes);
        }
        let dims: Option<Vec<usize>> = self.pieces.iter().map(|(p, _)| if let Shape::Faces(v) = p { v.iter().map(|f| f.dims).max() } else { None }).collect();
        match dims.and_then(|d| d.into_iter().max()) {
            Some(d) => (format!("無限集合（次元 {d}。とびとびの成分の選び方ごとに、{list}）"), notes),
            None => (format!("空でない集合（とびとびの成分の選び方ごとに、{list}）"), notes),
        }
    }

    /// 連続の成分が 2 つ・3 つなら、その座標で、選び方の全部を重ねた図
    pub(super) fn draw(&self, s: &Space, place: impl Fn(&[f64]) -> P3, out: &mut Scene) {
        let n = s.lines().len();
        if !(2..=3).contains(&n) || self.pieces.is_empty() {
            return;
        }
        let (mut dots, mut lines, mut fills): (Vec<P3>, Vec<P3>, Vec<P3>) = (Vec::new(), Vec::new(), Vec::new());
        let mut skipped = false;
        for f in self.pieces.iter().flat_map(|(p, _)| if let Shape::Faces(v) = p { v.as_slice() } else { &[] }) {
            let at: Vec<Vec<f64>> = f.vertices.iter().map(|v| v.iter().map(|c| c.v).collect()).collect();
            match f.dims {
                _ if !f.bounded => skipped = true,
                0 => dots.push(place(&at[0])),
                1 => lines.extend([place(&at[0]), place(&at[1]), BREAK]),
                2 => {
                    let round = around(&at);
                    for w in 1..round.len() - 1 {
                        fills.extend([place(&round[0]), place(&round[w]), place(&round[w + 1])]);
                    }
                    lines.extend(round.iter().chain(round.first()).map(|p| place(p)));
                    lines.push(BREAK);
                }
                _ => skipped = true,
            }
        }
        if dots.is_empty() && lines.is_empty() && fills.is_empty() {
            return;
        }
        if !fills.is_empty() {
            out.fill(Layer::new(Role::Main, &fills));
        }
        if !lines.is_empty() {
            out.line(Layer::new(Role::Main, &lines));
        }
        if !dots.is_empty() {
            out.point(Layer::new(Role::Main, &dots));
        }
        out.note(format!("図は ({}) の座標で、とびとびの成分の選び方すべてを重ねたもの{}", names(s).join(", "), if skipped { "（限りなく伸びる部分と立体は描いていない）" } else { "" }));
    }
}

/// 平らな多角形の頂点を、まわりの順に
fn around(at: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = at[0].len();
    let middle: Vec<f64> = (0..n).map(|k| at.iter().map(|p| p[k]).sum::<f64>() / at.len() as f64).collect();
    let from = |p: &[f64]| p.iter().zip(&middle).map(|(a, b)| a - b).collect::<Vec<f64>>();
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
    let first = from(&at[0]);
    let size = dot(&first, &first);
    // 1 つ目の向きと、それに垂直な向き（いちばん長く残るもの）
    let second = at[1..]
        .iter()
        .map(|p| {
            let d = from(p);
            let along = dot(&d, &first) / size;
            d.iter().zip(&first).map(|(a, b)| a - along * b).collect::<Vec<f64>>()
        })
        .max_by(|a, b| dot(a, a).total_cmp(&dot(b, b)))
        .unwrap_or_default();
    let (a, b) = (size.sqrt(), dot(&second, &second).sqrt());
    let angle = |p: &Vec<f64>| {
        let d = from(p);
        (dot(&d, &second) / b).atan2(dot(&d, &first) / a)
    };
    let mut out = at.to_vec();
    out.sort_by(|p, q| angle(p).total_cmp(&angle(q)));
    out
}
