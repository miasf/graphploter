//! 媒介変数の面の面積を、座標面ごとの寄与に分ける（曲面の行の ⚙）。
//!
//! 面の小さな四角の面積は $\lvert\sigma_s\wedge\sigma_t\rvert\,ds\,dt=\sqrt{\sum_Ip_I^2}\,ds\,dt$（$p_I$ は座標面 $I$ への影の、向きつきの大きさ）。
//! これを $\lvert p\rvert=\sum_I\dfrac{p_I^2}{\lvert p\rvert}$ と分ければ、座標面ごとの寄与 $\iint\dfrac{p_I^2}{\lvert p\rvert}$ の和が、ちょうど面積になる
//! （影の面積 $\iint\lvert p_I\rvert$ の和は、面積より大きい）。
//!
//! - 色は、選んだ座標面の寄与の割合 $p_I^2/\lvert p\rvert^2$ に、影の向き（$p_I$ の符号）を付けたもの。いつも −1〜1 なので、色の範囲は動かない。
//!   媒介変数の順を入れ替えると、符号だけが変わる
//! - 積分は、式のまま計算できればその値。できなければ数値（「約」を付ける）。式の値は、数値と合うものだけを使う
//! - どちらも、世界を回しても変わらない（元の座標で計算する）

use std::cell::RefCell;

use super::blade::{chosen, NAME};
use super::chart::{self, Chart, Column, WRITTEN};
use crate::eval::{Params, ProgramSet};
use crate::exact::Outcome;
use crate::generic::Scan;
use crate::limit::number_text;
use crate::parser::Tok;
use crate::scene::{Knob, Scene};
use crate::views::{Row, Settings};

/// ⚙ の鍵: 寄与に分けて塗るか・選んだ座標面の番号・棒の縦の目盛り
const PAINT: &str = "areapaint";
const PICK: &str = "areapick";
const KEEP: &str = "areab";

pub(crate) fn wanted(s: &Settings) -> bool {
    s.on(PAINT, false)
}

/// 面積と、座標面ごとの寄与（数値と、式のまま計算できたときの字）
#[derive(Clone, Default)]
struct Sums {
    total: f64,
    parts: Vec<f64>,
    total_text: String,
    part_texts: Vec<String>,
}

thread_local! {
    /// 前に計算した面積（面の式・範囲・スライダーの値ごと。世界を回す間、積分し直さない）
    static KNOWN: RefCell<Vec<(String, Sums)>> = const { RefCell::new(Vec::new()) };
}

/// 面: 成分のプログラム・媒介変数の範囲
pub(crate) struct Sheet<'a> {
    pub set: &'a ProgramSet,
    pub range: [(f64, f64); 2],
    /// 媒介変数の名前
    pub vars: [String; 2],
}

impl Sheet<'_> {
    /// 点ごとの影の成分 $p_I$（組の並びは辞書の順）。微分は 4 次の中心差分
    fn components(&self, uv: &[[f64; 2]]) -> Vec<Vec<f64>> {
        let n = self.set.len();
        let step = self.range.map(|(a, b)| 1e-3 * (b - a).abs().max(1e-12));
        let shifts = [-2.0, -1.0, 1.0, 2.0];
        let mut columns = [Vec::with_capacity(8 * uv.len()), Vec::with_capacity(8 * uv.len())];
        for p in uv {
            for (axis, k) in [(0, 0), (0, 1), (0, 2), (0, 3), (1, 0), (1, 1), (1, 2), (1, 3)] {
                for a in 0..2 {
                    columns[a].push(p[a] + if a == axis { shifts[k] * step[a] } else { 0.0 });
                }
            }
        }
        let mut out = Vec::new();
        self.set.eval_points(&[&columns[0], &columns[1]], 8 * uv.len(), &mut out);
        let keys = chosen(n, 2);
        out.chunks_exact(8 * n)
            .map(|c| {
                let slope = |axis: usize, k: usize| {
                    let f = |j: usize| c[(4 * axis + j) * n + k];
                    (f(0) - 8.0 * f(1) + 8.0 * f(2) - f(3)) / (12.0 * step[axis])
                };
                let (s, t): (Vec<f64>, Vec<f64>) = (0..n).map(|k| (slope(0, k), slope(1, k))).unzip();
                keys.iter().map(|i| s[i[0]] * t[i[1]] - s[i[1]] * t[i[0]]).collect()
            })
            .collect()
    }

    /// 頂点ごとの色の値: 選んだ座標面の寄与の割合に、影の向きの符号
    fn shares(&self, uv: &[[f64; 2]], picked: usize) -> Vec<f64> {
        self.components(uv)
            .iter()
            .map(|p| {
                let whole: f64 = p.iter().map(|x| x * x).sum();
                if whole > 0.0 { p[picked].signum() * p[picked] * p[picked] / whole } else { f64::NAN }
            })
            .collect()
    }

    /// 数値の積分（ガウス・ルジャンドルの 5 点を、縦横 12 区間ずつ）: 面積と、座標面ごとの寄与
    fn integrals(&self) -> (f64, Vec<f64>) {
        const NODES: [(f64, f64); 5] = [
            (0.0, 0.568_888_888_888_888_9),
            (0.538_469_310_105_683_1, 0.478_628_670_499_366_47),
            (-0.538_469_310_105_683_1, 0.478_628_670_499_366_47),
            (0.906_179_845_938_664, 0.236_926_885_056_189_08),
            (-0.906_179_845_938_664, 0.236_926_885_056_189_08),
        ];
        const CUTS: usize = 12;
        let one = |(a, b): (f64, f64)| -> Vec<(f64, f64)> {
            let half = 0.5 * (b - a) / CUTS as f64;
            (0..CUTS).flat_map(|k| NODES.map(|(x, w)| (a + half * (2.0 * k as f64 + 1.0 + x), w * half.abs()))).collect()
        };
        let (us, vs) = (one(self.range[0]), one(self.range[1]));
        let at: Vec<([f64; 2], f64)> = us.iter().flat_map(|u| vs.iter().map(move |v| ([u.0, v.0], u.1 * v.1))).collect();
        let p = self.components(&at.iter().map(|x| x.0).collect::<Vec<_>>());
        let mut parts = vec![0.0; chosen(self.set.len(), 2).len()];
        let mut total = 0.0;
        for (p, (_, w)) in p.iter().zip(&at) {
            let size = p.iter().map(|x| x * x).sum::<f64>().sqrt();
            if size > 0.0 {
                total += w * size;
                parts.iter_mut().zip(p).for_each(|(s, x)| *s += w * x * x / size);
            }
        }
        (total, parts)
    }
}

/// 行の文から、成分の式と、媒介変数の名前（`σ(s,t)=(…)`・`(cos u,…)`。後ろの範囲は見ない）
fn written(source: &str, n: usize, vars: &[String; 2]) -> Option<(Vec<String>, [String; 2])> {
    let s = Scan::new(source)?;
    let (mut from, mut names) = (0, vars.clone());
    if matches!(s.tok(0), Some(Tok::Var(_))) && s.tok(1) == Some(&Tok::LParen) {
        let end = s.close(1)?;
        let own = s.arguments(1, end);
        if own.len() == 2 && matches!(s.tok(end + 1), Some(Tok::Rel(crate::parser::Rel::Eq))) {
            names = [own[0].clone(), own[1].clone()];
            from = end + 2;
        }
    }
    if s.tok(from) != Some(&Tok::LParen) {
        return None;
    }
    let parts = s.arguments(from, s.close(from)?);
    (parts.len() == n).then_some((parts, names))
}

/// 範囲の端の、式の文（π の簡単な分数倍なら π で）
fn end(v: f64) -> String {
    for d in 1..=12u32 {
        let k = v / std::f64::consts::PI * f64::from(d);
        if k != 0.0 && k.abs() < 1e6 && (k - k.round()).abs() < 1e-13 * k.abs().max(1.0) {
            return format!("(({})pi/({d}))", k.round());
        }
    }
    format!("({v})")
}

/// 式のまま計算した積分の字（数値 `near` と合うものだけ）
fn exact(text: &str, near: f64, params: &Params) -> Option<String> {
    let rep = crate::exact::evaluate(text, params);
    let Outcome::Found(t) = &rep.outcome else { return None };
    let v = crate::exact::ball::value(t, 64).ok()?.to_f64().0;
    if (v - near).abs() > 1e-6 * near.abs().max(1.0) {
        return None;
    }
    crate::exact::plain::text(t).filter(|t| t.chars().count() <= 24)
}

fn sums(sheet: &Sheet, row: &Row) -> Sums {
    let n = sheet.set.len();
    let used: Vec<_> = row.params.iter().map(|(n, v)| format!("{n}={v}")).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    let key = format!("{}␞{:?}␞{used:?}", row.source, sheet.range);
    if let Some(s) = KNOWN.with(|k| k.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return s;
    }
    let (total, parts) = sheet.integrals();
    let about = |v: f64| if v.abs() < 1e-9 * total.max(1e-300) { "0".to_string() } else { format!("約 {}", number_text((v * 1e4).round() / 1e4)) };
    let mut out = Sums { total, total_text: about(total), part_texts: parts.iter().map(|v| about(*v)).collect(), parts };
    if let Some((c, [s, t])) = written(row.source, n, &sheet.vars) {
        let slope = |v: &str| format!("({})", c.iter().map(|c| format!("(@diff({v}) ({c}))")).collect::<Vec<_>>().join(","));
        let (a, b) = (slope(&s), slope(&t));
        let whole = format!("sqrt(@{NAME}({a},{b},{a},{b}))");
        let over = |body: &str| format!("@int({t},{},{})(@int({s},{},{})({body}))", end(sheet.range[1].0), end(sheet.range[1].1), end(sheet.range[0].0), end(sheet.range[0].1));
        if let Some(text) = exact(&over(&whole), total, row.params) {
            out.total_text = text;
            for (k, i) in chosen(n, 2).iter().enumerate().filter(|_| out.parts.len() <= WRITTEN) {
                if out.part_texts[k] == "0" {
                    continue;
                }
                let one = format!("((@diff({s}) ({0}))(@diff({t}) ({1}))-(@diff({s}) ({1}))(@diff({t}) ({0})))", c[i[0]], c[i[1]]);
                if let Some(text) = exact(&over(&format!("({one})^(2)/{whole}")), out.parts[k], row.params) {
                    out.part_texts[k] = text;
                }
            }
        }
    }
    KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() >= 16 {
            k.remove(0);
        }
        k.push((key, out.clone()));
    });
    out
}

/// 頂点（媒介変数の値 `uv`）の色の値と、棒の表・説明。成分が 3 つより少なければ None
pub(crate) fn paint(sheet: &Sheet, uv: &[[f64; 2]], row: &Row) -> Option<(Vec<f64>, Scene)> {
    let n = sheet.set.len();
    if n < 3 {
        return None;
    }
    let keys = chosen(n, 2);
    let picked = (row.settings.number(PICK, 0.0).max(0.0) as usize).min(keys.len() - 1);
    let sums = sums(sheet, row);
    let name = |i: &[usize]| i.iter().map(|k| crate::numbered::shown(*k)).collect::<String>();
    let mut out = Scene { feature: "surface_area", ..Scene::default() };
    out.knobs.push(Knob { key: "areakeys", name: keys.iter().map(|i| name(i)).collect::<Vec<_>>().join(","), value: picked as f64, slider: None });
    let columns: Vec<Column> = keys.iter().zip(sums.parts.iter().zip(&sums.part_texts)).map(|(i, (v, t))| Column { name: name(i), text: t.clone(), value: *v, outline: None }).collect();
    let chart = Chart { columns: &columns, total: ("面積", &sums.total_text, sums.total), picked, pick: PICK, keep: KEEP, signed: false, names: ["座標面ごとの寄与", "", ""] };
    chart::draw(row, &chart, &mut out);
    let list = if keys.len() <= WRITTEN { keys.iter().zip(&sums.part_texts).map(|(i, t)| format!("{} {t}", name(i))).collect::<Vec<_>>().join("・") } else { format!("{} {}", name(&keys[picked]), sums.part_texts[picked]) };
    out.note(format!("面積 ∬√(EG − F²) = {}。座標面ごとの寄与 ∬ p²/√(EG − F²)（p は射影の符号付き面積の倍率）は {list} で、足すと面積", sums.total_text));
    out.note(format!("色は {} の寄与の割合（紫 −1 〜 黄 1）。符号は射影の向きで、{} と {} の順を入れ替えると符号だけ変わる。棒を押すと選べる", name(&keys[picked]), sheet.vars[0], sheet.vars[1]));
    Some((sheet.shares(uv, picked), out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ends_with_pi() {
        assert_eq!(end(std::f64::consts::TAU), "((2)pi/(1))");
        assert_eq!(end(-std::f64::consts::PI / 3.0), "((-1)pi/(3))");
        assert_eq!((end(0.0), end(1.5)), ("(0)".into(), "(1.5)".into()));
    }

    #[test]
    fn components_of_rows() {
        let vars = ["u".to_string(), "v".to_string()];
        let (c, names) = written("{sigma}(s,t)=(cos(s),sin(s),cos(t),sin(t))", 4, &vars).unwrap();
        assert_eq!((c[2].as_str(), names), ("cos(t)", ["s".to_string(), "t".to_string()]));
        assert!(written("(u,v,uv)", 3, &vars).is_some() && written("P", 3, &vars).is_none());
    }
}
