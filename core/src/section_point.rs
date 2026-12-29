//! 座標の関係の図・4 次元以上の図形の断面に何も描けなかったとき、**空**なのか、**1 点に縮んだ**のか、**見つからなかった**だけなのかを分ける。
//!
//! 格子で作るメッシュは、球 $x^2+y^2+z^2+w^2\le1$ の $w=1$ の断面（原点 1 点）を落とす。前は、何も言わずに何も描かなかった。
//!
//! 表示範囲の箱を 2 つずつに分けながら、区間の計算で「ここには無い」と分かった箱を捨てる（分枝限定）。
//! - 全部の箱を捨てられたら、空（表示範囲の中では、証明になっている）
//! - 残った箱がどこまでも小さい 1 か所に集まり、その点で式が成り立てば、点
//! - ほかは「見つかりません」。空とは言わない

use crate::equation::{Plot, Space};
use crate::eval::Program;
use crate::interval::{Interval, Range};
use crate::mesh::Domain;

/// 見る箱の数の上限（1 回の頼みで数ミリ秒に収まる数）
const BOXES: usize = 20_000;
/// 同じ大きさに分ける段の数の上限
const ROUNDS: usize = 32;

type Cell = [Interval; 3];

/// 断面の様子
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Found {
    /// 表示範囲の中に無い（区間の計算で確かめた）
    Empty,
    /// 1 点だけ
    Point([f64; 3]),
    /// 決められない
    Unknown,
}

/// 等式 F = 0 と不等式 G ≤ 0（真偽の組の 2 つ目が真なら G < 0）を全部満たす所を、箱 `cell` の中で探す
pub(crate) fn search(eqs: &[&Program], cuts: &[(&Program, bool)], cell: Cell) -> Found {
    let out = |c: &Cell| {
        eqs.iter().any(|p| !p.eval_interval(c).may_contain_zero())
            || cuts.iter().any(|(p, strict)| match p.eval_interval(c) {
                Range::Known(i) => i.lo > 0.0 || *strict && i.lo >= 0.0,
                Range::Unknown => false,
            })
    };
    let size: [f64; 3] = std::array::from_fn(|a| cell[a].hi - cell[a].lo);
    let (mut lo, mut hi) = (cell.map(|i| i.lo), cell.map(|i| i.hi));
    let mut live = vec![cell];
    let mut seen = 0;
    for _ in 0..ROUNDS {
        // 上限を超える段は、始める前にやめる
        seen += 8 * live.len();
        if seen > BOXES {
            return Found::Unknown;
        }
        let mut next = Vec::new();
        for c in &live {
            let mid = c.map(|i| 0.5 * (i.lo + i.hi));
            for k in 0..8usize {
                let part: Cell = std::array::from_fn(|a| if k >> a & 1 == 0 { Interval::new(c[a].lo, mid[a]) } else { Interval::new(mid[a], c[a].hi) });
                if !out(&part) {
                    next.push(part);
                }
            }
        }
        if next.is_empty() {
            return Found::Empty;
        }
        live = next;
        // 1 か所に集まったら、そこで止める（それより小さい箱では、区間の丸めの幅が値より大きくなる）
        lo = std::array::from_fn(|a| live.iter().map(|c| c[a].lo).fold(f64::INFINITY, f64::min));
        hi = std::array::from_fn(|a| live.iter().map(|c| c[a].hi).fold(f64::NEG_INFINITY, f64::max));
        if (0..3).all(|a| hi[a] - lo[a] <= 3e-6 * size[a]) {
            break;
        }
    }
    if (0..3).any(|a| hi[a] - lo[a] > 3e-6 * size[a]) {
        return Found::Unknown;
    }
    // 表示範囲に比べて 0 と見分けられない座標は 0 に
    let at: [f64; 3] = std::array::from_fn(|a| Some(0.5 * (lo[a] + hi[a])).filter(|m| m.abs() > 3e-6 * size[a]).unwrap_or(0.0));
    let value = |p: &Program| {
        let mut v = [num_complex::Complex64::new(0.0, 0.0)];
        let at = at.map(|c| [c]);
        p.eval_batch(&[&at[0], &at[1], &at[2]], &mut v);
        crate::eval::as_real(v[0])
    };
    let holds = eqs.iter().all(|p| value(p).abs() <= 1e-8) && cuts.iter().all(|(p, strict)| if *strict { value(p) < -1e-9 } else { value(p) <= 1e-8 });
    if holds { Found::Point(at) } else { Found::Unknown }
}

/// 集合が空と言うために調べる箱の半幅（表示範囲によらない、ほとんどすべての点）
const FAR: f64 = 1e30;

/// 表示範囲の外にある、式の成り立つ点のうち、調べた中で一番近いもの（向きを散らして、範囲の 100 倍まで）。見つからなければ None（無いとは言えない）
fn outside(eqs: &[&Program], cuts: &[(&Program, bool)], cell: &Cell) -> Option<[f64; 3]> {
    const TURNS: usize = 400;
    const STEPS: usize = 60;
    let center = cell.map(|i| 0.5 * (i.lo + i.hi));
    let half = cell.iter().map(|i| 0.5 * (i.hi - i.lo)).fold(0.0, f64::max);
    let value = |p: &Program, at: [f64; 3]| {
        let mut v = [num_complex::Complex64::new(0.0, 0.0)];
        let at = at.map(|c| [c]);
        p.eval_batch(&[&at[0], &at[1], &at[2]], &mut v);
        crate::eval::as_real(v[0])
    };
    let inside = |at: [f64; 3]| cuts.iter().all(|(p, strict)| if *strict { value(p, at) < 0.0 } else { value(p, at) <= 0.0 });
    let mut best: Option<(f64, [f64; 3])> = None;
    for k in 0..TURNS {
        // 球面の上に等しく散らした向き（黄金角のらせん）
        let z = 1.0 - (2.0 * k as f64 + 1.0) / TURNS as f64;
        let (r, a) = ((1.0 - z * z).sqrt(), 2.399_963_229_728_653 * k as f64);
        let way = [r * a.cos(), r * a.sin(), z];
        let at = |t: f64| -> [f64; 3] { std::array::from_fn(|i| center[i] + half * t * way[i]) };
        let mut last: Option<(f64, f64)> = None;
        for j in 0..=STEPS {
            let t = 100f64.powf(j as f64 / STEPS as f64);
            if best.is_some_and(|b| b.0 <= t) {
                break;
            }
            match eqs {
                [] if inside(at(t)) => {
                    best = Some((t, at(t)));
                    break;
                }
                [f] => {
                    let v = value(f, at(t));
                    if let Some((s, u)) = last.filter(|(_, u)| u * v < 0.0) {
                        // 符号の変わる所を詰めて、値が 0 に近づくことを確かめる（極では、大きくなる）
                        let (mut a, mut b, neg) = (s, t, u < 0.0);
                        for _ in 0..60 {
                            let m = 0.5 * (a + b);
                            if (value(f, at(m)) < 0.0) == neg { a = m } else { b = m }
                        }
                        if value(f, at(a)).abs() <= 1e-6 * u.abs().max(v.abs()) && inside(at(a)) {
                            best = Some((a, at(a)));
                            break;
                        }
                    }
                    last = v.is_finite().then_some((t, v));
                }
                _ => {}
            }
        }
    }
    best.map(|b| b.1)
}

/// 4 次元以上の断面か。範囲で重ねた影と 3 次元は、図形そのもの
pub(crate) fn cuts(space: &Space) -> bool {
    space.dims >= 4 && space.param_ranges.is_empty() && space.ranges.iter().all(Option::is_none)
}

/// 境の面が無く、断面の全部が入るとき
pub(crate) const WHOLE: &str = "この断面は、すべての点が入ります。塗っていません";

/// 不等式だけの行が、箱の全部で成り立つか: 区間の計算で示せれば Some(true)、散らした点の全部で成り立てば Some(false)（$x^2+y^2+z^2>0$ は原点だけ外）
fn filled(eqs: &[&Program], cuts: &[(&Program, bool)], cell: &Cell) -> Option<bool> {
    if !eqs.is_empty() || cuts.is_empty() {
        return None;
    }
    let inside = |c: &Cell| cuts.iter().all(|(p, strict)| matches!(p.eval_interval(c), Range::Known(i) if i.hi < 0.0 || !*strict && i.hi <= 0.0));
    if inside(cell) {
        return Some(true);
    }
    const N: usize = 9;
    let at = |a: usize, k: usize| cell[a].lo + (cell[a].hi - cell[a].lo) * (k as f64 + [0.37, 0.61, 0.29][a]) / N as f64;
    let all = (0..N * N * N).all(|k| {
        let p = [at(0, k % N), at(1, k / N % N), at(2, k / (N * N))];
        inside(&p.map(|v| Interval::new(v, v)))
    });
    all.then_some(false)
}

/// 表示中の 3 つの座標の、等式 F = 0 と不等式 G ≤ 0（真偽の組の 2 つ目が真なら G < 0）。ほかの行は None
fn conditions(plot: &Plot) -> Option<(Vec<&Program>, Vec<(&Program, bool)>)> {
    let (eqs, cuts): (Vec<&Program>, Vec<(&Program, bool)>) = match plot {
        Plot::Implicit { prog, .. } => (vec![prog], Vec::new()),
        Plot::System { eqs, cuts, strict, .. } => (eqs.iter().collect(), cuts.iter().zip(strict.iter().copied().chain(std::iter::repeat(false))).collect()),
        _ => return None,
    };
    let all = eqs.iter().chain(cuts.iter().map(|c| &c.0)).all(|p| p.vars().len() == 3);
    all.then_some((eqs, cuts))
}

/// 図が空・点につぶれた面・見えない大きさのときに、空・全部・1 点のどれかを丸めなしで確かめる（[`crate::section_exact`]）。
///
/// - None: 確かめられない。描いたものはそのまま
/// - Some: 描いたものは丸めでできたもの（か、何も無い）なので、描かない。中身は、説明に足す文と描く点（無ければ [`settle`] に任せる）
///
/// $x^2+y^2+z^2+w^2\ge1$ の $w=1$ は、原点に大きさ $10^{-17}$ の面ができる。回した球の 1 点の断面は、$\cos^2+\sin^2$ の丸めで半径 $10^{-8}$ の球になる
pub(crate) fn prove(
    plot: &Plot, space: &Space, dom: Domain, drawn: impl Iterator<Item = [f64; 3]>, near: Option<&crate::near::Near>, written: Option<&crate::section_exact::Written>, text: &str,
) -> Option<Option<(String, Option<[f64; 3]>)>> {
    use crate::section_exact::Proof;
    /// 描いたものの全体がこの割合（表示範囲の 1 辺との比）より小さければ、点につぶれている
    const POINT: f64 = 1e-5;
    let (eqs, cut) = conditions(plot)?;
    if near.is_some_and(|n| n.far) {
        return None;
    }
    let side = (0..3).map(|a| dom.hi[a] - dom.lo[a]).fold(0.0, f64::max);
    let size = crate::near::ball_of(drawn);
    if near.is_none() && size.is_some_and(|s| 2.0 * s.1 > POINT * side) {
        return None;
    }
    let section = cuts(space);
    let empty = || Some(Some((if section { "この断面は空です" } else { "集合が空です。どの点でも成り立ちません" }.to_string(), None)));
    // 波の式は、代数で調べる前に 1 周期の値だけで
    if near.is_none() && size.is_none() && written.is_some_and(|w| w.nowhere()) {
        return empty();
    }
    let cell: Cell = std::array::from_fn(|a| Interval::new(dom.lo[a], dom.hi[a]));
    let place = near.map(|n| n.center).or(size.map(|s| s.0));
    let guess = match place {
        Some(p) => Some(p),
        // 区間の計算だけで決まるものは、そちらで
        None if filled(&eqs, &cut, &cell) == Some(true) => return None,
        None => match search(&eqs, &cut, cell) {
            Found::Empty => return None,
            Found::Point(p) => Some(p),
            Found::Unknown => None,
        },
    };
    // 値の丸めで、1 点も残らなかったとき
    let still = if guess.is_none() && size.is_none() { crate::near::still(&eqs, &cut.iter().map(|c| c.0).collect::<Vec<_>>(), dom) } else { None };
    let written = written?;
    let inside = |p: [f64; 3]| (0..3).all(|a| dom.lo[a] <= p[a] && p[a] <= dom.hi[a]);
    let say = |text: &str| if section { format!("この断面は{text}") } else { text.to_string() };
    match written.exact(text).map_or(Proof::Unknown, |s| s.prove(guess.or(still))) {
        Proof::Empty => empty(),
        Proof::Whole => Some(Some((if section { WHOLE } else { "表示範囲のすべての点が入ります。塗っていません" }.into(), None))),
        Proof::Point(p) if inside(p) => Some(Some((say(&format!(" 1 点 ({}) だけ", shown(p, 1e4))).trim_start().into(), Some(p)))),
        // 点が 2 つ以上ある、見えない大きさの図形
        Proof::Many => guess.filter(|_| near.is_none() && size.is_none()).map(|p| Some((format!("とても小さい図形です（({}) の近く）", shown(p, 1e4)), Some(p)))),
        _ => {
            let at = place.or(still).filter(|p| written.within_rounding(*p))?;
            Some(match near.map(|_| ()).or(still.map(|_| ())) {
                Some(_) if written.strict() => Some((if section { UNSEEN } else { "描ける所が見つかりません。空とは言い切れません" }.into(), None)),
                Some(_) => Some((say(&format!("、計算の丸めの範囲で 1 点 ({}) だけ", shown(at, 1e4))).trim_start_matches('、').into(), Some(at))),
                None => None,
            })
        }
    }
}

const UNSEEN: &str = "この断面の点は見つかりません。空とは言い切れません";

/// 点の座標を、1/`unit` まで
fn shown(p: [f64; 3], unit: f64) -> String {
    p.map(|v| crate::equation::format_number((v * unit).round() / unit)).join(", ")
}

/// 等式が、表示範囲の外も含めてどの点でも成り立たないか（区間の計算で示せるときだけ真）
pub(crate) fn nowhere(prog: &Program) -> bool {
    !prog.eval_interval(&[Interval::new(-FAR, FAR); 3][..prog.vars().len().min(3)]).may_contain_zero()
}

/// 図が空だったときの、説明に足す文と、描く点。3D 表示の、座標の関係の行だけ
pub(crate) fn settle(plot: &Plot, space: &Space, dom: Domain, flat: bool) -> Option<(String, Option<[f64; 3]>)> {
    if flat {
        return None;
    }
    let cut = cuts(space);
    let (eqs, cuts) = conditions(plot)?;
    let cell: Cell = std::array::from_fn(|a| Interval::new(dom.lo[a], dom.hi[a]));
    match filled(&eqs, &cuts, &cell) {
        Some(true) => return Some((if cut { WHOLE } else { "表示範囲のすべての点が入ります。塗っていません" }.into(), None)),
        Some(false) => return Some((format!("{}、調べた点はすべて入ります。境界の面が見つからないので、塗っていません", if cut { "この断面は" } else { "表示範囲では" }), None)),
        None => {}
    }
    if !cut {
        let whole: Cell = [Interval::new(-FAR, FAR); 3];
        let holds_nowhere = eqs.iter().any(|p| !p.eval_interval(&whole).may_contain_zero())
            || cuts.iter().any(|(p, strict)| matches!(p.eval_interval(&whole), Range::Known(i) if i.lo > 0.0 || *strict && i.lo >= 0.0));
        return Some(match search(&eqs, &cuts, cell) {
            _ if holds_nowhere => ("集合が空です。どの点でも成り立ちません".into(), None),
            Found::Empty => match outside(&eqs, &cuts, &cell) {
                Some(p) => (format!("表示範囲の外にあります。({}) の近く", shown(p, 1e2)), None),
                None => ("表示範囲の中にはありません".into(), None),
            },
            Found::Point(p) => (format!("1 点 ({}) だけ", shown(p, 1e4)), Some(p)),
            Found::Unknown => ("描ける所が見つかりません。空とは言い切れません".into(), None),
        });
    }
    Some(match search(&eqs, &cuts, cell) {
        Found::Empty => match outside(&eqs, &cuts, &cell) {
            Some(p) => (format!("この断面は、表示範囲の外にあります。({}) の近く", shown(p, 1e2)), None),
            None => ("この断面は、表示範囲の中では空です".into(), None),
        },
        Found::Point(p) => (format!("この断面は 1 点 ({}) だけ", shown(p, 1e4)), Some(p)),
        Found::Unknown => (UNSEEN.into(), None),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::Params;

    fn at(text: &str, strict: bool, equal: bool) -> Found {
        let p = crate::equation::compile_vars(text, &["x", "y", "z"], &Params::new()).unwrap();
        let cell = [Interval::new(-3.0, 3.0), Interval::new(-2.5, 3.5), Interval::new(-3.0, 3.0)];
        if equal { search(&[&p], &[], cell) } else { search(&[], &[(&p, strict)], cell) }
    }

    /// 3 次元の図が空のわけ: 集合が空・表示範囲の外・決められない
    #[test]
    fn why_nothing_is_drawn() {
        let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
        let why = |src: &str| {
            let plot = crate::equation::compile(src).unwrap();
            settle(&plot, &Space::standard(), dom, false).map(|f| f.0).unwrap_or_default()
        };
        for src in ["x^2+y^2+z^2=-1", "x^2+y^2+z^2<=-1", "abs(x)+y^2+z^2<-0.5"] {
            assert!(why(src).starts_with("集合が空です"), "{src}: {}", why(src));
        }
        for src in ["(x-10)^2+y^2+z^2=1", "(x-10)^2+y^2+z^2<=1", "x+y+z>=20"] {
            assert!(why(src).starts_with("表示範囲の外にあります"), "{src}: {}", why(src));
        }
        // 1/(x+y+z−20) は符号が変わるだけで 0 にならない
        assert!(!why("1/(x+y+z-20)+x^2-x^2=0").contains("外にあります"));
        assert!(why("x^2+y^2+z^2<=0").starts_with("1 点 (0, 0, 0)"));
        // 範囲の中にあるものを、空と言わない
        for src in ["x^2+y^2+z^2=1", "x^2+y^2=1", "x+y+z<=0"] {
            assert!(!why(src).contains("空です") && !why(src).contains("ありません") || why(src).contains("言い切れません"), "{src}: {}", why(src));
        }
    }

    #[test]
    fn empty_point_and_unknown_are_told_apart() {
        assert_eq!(at("x^2+y^2+z^2+1.25", false, true), Found::Empty);
        assert_eq!(at("x^2+y^2+z^2+0.0001", false, false), Found::Empty);
        assert_eq!(at("x^2+y^2+z^2", false, false), Found::Point([0.0; 3]));
        assert_eq!(at("x^2+y^2+z^2", false, true), Found::Point([0.0; 3]));
        let Found::Point(p) = at("(x-1)^2+(y+0.5)^2+4(z-0.3)^2", false, false) else { panic!("点が見つからない") };
        assert!((p[0] - 1.0).abs() < 1e-5 && (p[1] + 0.5).abs() < 1e-5 && (p[2] - 0.3).abs() < 1e-5, "{p:?}");
        // 開いた球の端の断面に、点は無い
        assert!(!matches!(at("x^2+y^2+z^2", true, false), Found::Point(_)));
        // 球面・点 2 つは、1 点と言わない
        assert_eq!(at("x^2+y^2+z^2-1", false, true), Found::Unknown);
        assert_eq!(at("((x-1)^2+y^2+z^2)((x+1)^2+y^2+z^2)", false, true), Found::Unknown);
    }
}
