//! 方向で開く（ブローアップ）: 平面の曲線 $f(z,w)=0$ の原点を、向き $u=w/z$（または $v=z/w$）ごとに分けて見る。
//!
//! - $w=uz$ を入れると $f(z,uz)=z^mf_1(z,u)$（$m$ は原点での重なり）。例外因子 $z=0$（例外の線。原点が広がったもの）と、固有変換 $f_1=0$ に分かれる。
//!   $z=vw$ なら $f(vw,w)=w^mf_2(v,w)$。向き $z=0$ は、こちらにだけ写る
//! - 固有変換が例外の線と交わる所は、いちばん低い次数の部分の根。重なりの無い根の所では、すでに非特異。重なった根の所だけ、もう一度開く
//! - 出てくる重なり $m$ の全部から、$\delta=\sum m(m-1)/2$、枝の数 $r$ はなめらかになった所の数、$\mu=2\delta-r+1$
//!
//! 数は全部厳密（[`Cx`]）。開く所の座標が平方根で書けなければ、分からないと答える

use fieldnum::trees::CollectTree as _;
use super::germ::{Cx, Local};
use super::zeros;
use crate::exact::mpoly::MPoly;
use crate::exact::num::Rat;

/// 開く向き: `w = uz`（座標は z, u）か、`z = vw`（座標は v, w）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Chart {
    Along,
    Across,
}

/// 開いた後の図 1 枚
#[derive(Debug, Clone)]
pub(super) struct Sheet {
    /// 固有変換（例外の線の累乗を割った後。座標は、この図のもの）
    pub strict: Local,
    /// 例外の線と固有変換の交わりの、線の上の座標（書けなければ None）
    pub meets: Option<Vec<Cx>>,
}

/// 続けて開く 1 回分（いちばん多く開く所をたどる）
#[derive(Debug, Clone)]
pub(super) struct Step {
    /// 開く前の点での重なり
    pub order: u32,
    pub along: Sheet,
    pub across: Sheet,
    /// 次に開く所（どちらの図の、例外の線の上のどこか）
    pub next: Option<(Chart, Cx)>,
}

/// 全部開いた結果
#[derive(Debug, Clone)]
pub(super) struct Opened {
    pub steps: Vec<Step>,
    /// 出てきた重なりの全部（2 以上。開いた順）
    pub orders: Vec<u32>,
    pub branches: usize,
}

impl Opened {
    pub fn delta(&self) -> u64 {
        self.orders.iter().map(|m| u64::from(*m) * u64::from(*m - 1) / 2).sum()
    }

    /// $\mu=2\delta-r+1$
    pub fn milnor(&self) -> u64 {
        2 * self.delta() + 1 - self.branches as u64
    }
}

pub(super) fn local(p: &MPoly) -> Local {
    p.t.iter().map(|(e, c)| (e.to_vec(), Cx::rational(c.clone()))).collect_tree()
}

/// 係数が全部有理数なら、その多項式
pub(super) fn rational(p: &Local) -> Option<MPoly> {
    Some(MPoly { n: 2, t: p.iter().map(|(e, c)| Some((e.clone(), c.as_rational()?))).collect::<Option<_>>()? })
}

fn order(p: &Local) -> u32 {
    p.keys().map(|e| e[0] + e[1]).min().unwrap_or(0)
}

/// 開いて、例外の線の累乗を割った式
fn strict(p: &Local, m: u32, chart: Chart) -> Local {
    p.iter()
        .map(|(e, c)| {
            let k = e[0] + e[1] - m;
            (match chart {
                Chart::Along => vec![k, e[1]],
                Chart::Across => vec![e[0], k],
            }, c.clone())
        })
        .collect_tree()
}

/// 例外の線の上に制限した 1 変数の式（低い次数から）
fn cone(p: &Local, m: u32, chart: Chart) -> Vec<Cx> {
    let mut out = vec![Cx::zero(); m as usize + 1];
    for (e, c) in p.iter().filter(|(e, _)| e[0] + e[1] == m) {
        out[match chart {
            Chart::Along => e[1],
            Chart::Across => e[0],
        } as usize] = c.clone();
    }
    while out.last().is_some_and(Cx::is_zero) {
        out.pop();
    }
    out
}

/// 例外の線の上の点 `a` を原点に移す
fn centered(p: &Local, chart: Chart, a: &Cx) -> Local {
    if a.is_zero() {
        return p.clone();
    }
    let k = if chart == Chart::Along { 1 } else { 0 };
    let mut out = Local::new();
    for (e, c) in p {
        let m = e[k];
        let mut now = c.clone();
        for j in (0..=m).rev() {
            let mut key = e.clone();
            key[k] = j;
            let v = out.get(&key).map_or(now.clone(), |o: &Cx| o.add(&now));
            if v.is_zero() {
                out.remove(&key);
            } else {
                out.insert(key, v);
            }
            now = now.mul(a).scale(&(Rat::from(j) / Rat::from(m - j + 1)));
        }
    }
    out
}

fn sheet(p: &Local, m: u32, chart: Chart) -> Sheet {
    let mut meets = zeros::all_roots(&cone(p, m, chart));
    if let Some(v) = &mut meets {
        v.sort_by(|a, b| { let (a, b) = (a.approx(), b.approx()); a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)) });
    }
    Sheet { strict: strict(p, m, chart), meets }
}

/// 点（原点）で、なめらかになるまで開く。`left` は残りの回数。孤立していない・座標が平方根で書けないときは None
pub(super) fn opened(p: &Local, left: u32) -> Option<Opened> {
    let m = order(p);
    if m < 2 {
        return Some(Opened { steps: Vec::new(), orders: Vec::new(), branches: m as usize });
    }
    if left == 0 {
        return None;
    }
    crate::exact::spend(p.len() as u64 * 50);
    let (along, across) = (sheet(p, m, Chart::Along), sheet(p, m, Chart::Across));
    let q = cone(p, m, Chart::Along);
    let (distinct, many) = zeros::repeated(&q)?;
    // 向き z = 0（w = uz の図に写らない）の重なり
    let upright = m as usize + 1 - q.len();
    let mut branches = distinct - many.len() + usize::from(upright == 1);
    let mut next: Vec<(Chart, Cx)> = many.into_iter().map(|a| (Chart::Along, a)).collect();
    if upright >= 2 {
        next.push((Chart::Across, Cx::zero()));
    }
    let mut orders = vec![m];
    let mut deepest: Option<(Opened, (Chart, Cx))> = None;
    for (chart, a) in next {
        let from = if chart == Chart::Along { &along } else { &across };
        let o = opened(&centered(&from.strict, chart, &a), left - 1)?;
        branches += o.branches;
        orders.extend(&o.orders);
        if !o.steps.is_empty() && deepest.as_ref().is_none_or(|d| o.steps.len() > d.0.steps.len()) {
            deepest = Some((o, (chart, a)));
        }
    }
    let mut steps = vec![Step { order: m, along, across, next: deepest.as_ref().map(|d| d.1.clone()) }];
    steps.extend(deepest.map_or(Vec::new(), |d| d.0.steps));
    Some(Opened { steps, orders, branches })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poly(t: &[(u32, u32, i64)]) -> Local {
        t.iter().map(|(i, j, c)| (vec![*i, *j], Cx::rational(Rat::from(*c)))).collect()
    }

    /// 手計算: 回数・重なりの並び・枝の数・μ
    #[test]
    fn openings_by_hand() {
        for (f, times, orders, r, mu) in [
            // z² = w² + w³
            (vec![(2, 0, 1), (0, 2, -1), (0, 3, -1)], 1, vec![2], 2, 1),
            (vec![(2, 0, 1), (0, 3, -1)], 1, vec![2], 1, 2),
            // w² = z⁴
            (vec![(0, 2, 1), (4, 0, -1)], 2, vec![2, 2], 2, 3),
            (vec![(2, 0, 1), (0, 5, -1)], 2, vec![2, 2], 1, 4),
            (vec![(3, 0, 1), (0, 4, -1)], 1, vec![3], 1, 6),
            (vec![(3, 0, 1), (0, 5, -1)], 2, vec![3, 2], 1, 8),
            (vec![(1, 1, 1)], 1, vec![2], 2, 1),
            (vec![(3, 0, 1), (0, 3, 1)], 1, vec![3], 3, 4),
            (vec![(2, 1, 1), (0, 4, 1)], 1, vec![3], 2, 5),
            (vec![(3, 0, 1), (1, 3, 1)], 2, vec![3, 2], 2, 7),
            // (w² − 2z²)² + z⁵: 接線が w = ±√2 z で、それぞれ重なり 2 の向き
            (vec![(0, 4, 1), (2, 2, -4), (4, 0, 4), (5, 0, 1)], 1, vec![4], 2, 11),
            // なめらかな点
            (vec![(1, 0, 1), (0, 2, 1)], 0, vec![], 1, 0),
        ] {
            let o = opened(&poly(&f), 50).unwrap_or_else(|| panic!("{f:?}"));
            assert_eq!((o.steps.len(), &o.orders, o.branches, o.milnor()), (times, &orders, r, mu), "{f:?}");
        }
        // 重なった成分 z² = 0 は、いつまでもなめらかにならない
        assert!(opened(&poly(&[(2, 0, 1)]), 30).is_none());
    }

    #[test]
    fn the_two_sheets() {
        // z² − w² − w³ に w = uz: 1 − u² − u³z。z = vw: v² − 1 − w
        let o = opened(&poly(&[(2, 0, 1), (0, 2, -1), (0, 3, -1)]), 9).unwrap();
        assert_eq!(o.steps[0].along.strict, poly(&[(0, 0, 1), (0, 2, -1), (1, 3, -1)]));
        assert_eq!(o.steps[0].across.strict, poly(&[(2, 0, 1), (0, 0, -1), (0, 1, -1)]));
        let at: Vec<f64> = o.steps[0].across.meets.as_ref().unwrap().iter().map(|c| c.approx().0).collect();
        assert!(at.len() == 2 && at.contains(&1.0) && at.contains(&-1.0));
        // w² = z⁴ の 1 回目は u² = z²（まだ交わる）、2 回目で u² = 1
        let o = opened(&poly(&[(0, 2, 1), (4, 0, -1)]), 9).unwrap();
        assert_eq!(o.steps[0].along.strict, poly(&[(0, 2, 1), (2, 0, -1)]));
        assert_eq!(o.steps[1].along.strict, poly(&[(0, 2, 1), (0, 0, -1)]));
    }
}
