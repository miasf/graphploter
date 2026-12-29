//! 平面の 2 本の外積の図と、近づく 2 点の差から作った外積を間隔で割る図

use super::board::{add, by, mix, norm, number, role_of, round_up, value_of, Board, V, ZERO};
use super::{grab, name_of, Look};
use crate::exact::term::Term;
use crate::exact::vanish::{self, Zero};
use crate::exterior::picture::Block;
use crate::scene::{Follow, MiniSeries, Role, Scene, Series};
use crate::views::unfold;

/// 向きつきの平行四辺形（▶ で 4 枚に分けて、つぶして、まとめる。`views/unfold.rs`）
pub(super) fn area(board: &Board, b: &Block, look: &Look, out: &mut Scene) {
    let v = |k: usize| [b.arms[k].parts[0].value, b.arms[k].parts[1].value];
    let handles = (0..2).filter_map(|k| grab(board, b, k)).collect();
    let words = super::words(v(0), v(1), b.coefs[0].1.value);
    unfold::area(board.row, v(0), v(1), unfold::Look { words, names: [b.arms[0].name.clone(), b.arms[1].name.clone()], value: look.value.clone(), handles, merge: true }, out);
}

/// 間隔のスライダーで 0 へ近づく差 $(\gamma(t+h)-\gamma(t))\wedge v$ の、割った値と近づく先
pub(super) struct Ratio {
    /// 差で書いた因子の番号
    arm: usize,
    /// 間隔のスライダーと、今の値
    pub slider: String,
    gap: f64,
    /// 差を間隔で割ったものの近づく先（$\gamma'(t)$ の成分）
    along: Option<V>,
    /// 係数ごとの、割った値の近づく先
    limits: Vec<Option<(String, f64)>>,
}

/// 差の因子が、あるスライダーを 0 にすると（ほかのスライダーは文字のまま）すべて 0 になるか。なるものがあれば、割った値を出す
pub(super) fn ratio(board: &Board, b: &Block) -> Option<Ratio> {
    let row = board.row;
    if b.k != 2 || b.n > 3 {
        return None;
    }
    let read = |text: &str| vanish::term(text, row.params).ok();
    b.arms.iter().enumerate().filter(|a| a.1.difference).find_map(|(arm, a)| {
        let parts: Vec<_> = a.parts.iter().map(|p| read(&p.engine)).collect::<Option<_>>()?;
        let mut names = Vec::new();
        parts.iter().for_each(|(t, _)| crate::exact::solve::collect_syms(t, &mut names));
        names.sort();
        names.dedup();
        let slider = names.into_iter().filter(|n| row.params.contains_key(n)).find(|n| {
            parts.iter().all(|(t, x)| crate::exact::diff::subst_checked(t, n, &Term::zero()).is_ok_and(|z| matches!(vanish::decide(&z, x, &[], row.params), Zero::Always(false))))
        })?;
        // ξ(0) = 0 なので、ξ/h の近づく先は h = 0 での微分係数
        let at_zero = |t: &Term| -> Option<Term> { crate::exact::diff::subst_checked(&crate::exact::diff::diff(t, &slider).ok()?, &slider, &Term::zero()).ok().filter(|t| !t.has_division_by_zero()) };
        let mut along = ZERO;
        let mut known = true;
        for (k, (t, _)) in parts.iter().enumerate() {
            match at_zero(t).and_then(|t| value_of(&t, row)) {
                Some(v) => along[k] = v,
                None => known = false,
            }
        }
        let limits = b.coefs.iter().map(|(_, c)| {
            let (t, x) = read(&c.engine)?;
            let now = vanish::at_sliders(&at_zero(&t)?, row.params)?;
            let value = value_of(&now, row)?;
            let shown = crate::exact::plain::text(&vanish::simple(&now, &x)).filter(|t| t.chars().count() <= 16);
            Some((shown.unwrap_or_else(|| format!("約 {}", number(value))), value))
        }).collect();
        Some(Ratio { arm, gap: row.params[&slider].re, slider, along: known.then_some(along), limits })
    })
}

/// 小さい平行四辺形と、間隔で割って戻したものと、近づく先
pub(super) fn quotient(board: &Board, b: &Block, x: &Ratio, out: &mut Scene) {
    let v = |k: usize| super::vector(&b.arms[k]);
    let (small, other) = (v(x.arm), v(1 - x.arm));
    let h = crate::expand::screen_name(&x.slider);
    let still = x.gap.abs() < 1e-12;
    let scaled = if still { ZERO } else { by(small, 1.0 / x.gap) };
    let order = |d: V| if x.arm == 0 { (d, other) } else { (other, d) };
    let corners = |d: V| { let (p, q) = order(d); [ZERO, p, add(p, q), q] };
    let outline = |d: V| { let c = corners(d); vec![c[0], c[1], c[2], c[3], c[0]] };
    // 平面では、係数の符号で向きを分ける
    let sign = if b.n == 2 && b.coefs[0].1.value < 0.0 { -1.0 } else { 1.0 };
    board.sided(out, &[(corners(small), sign)], ["2 点の差で作った平行四辺形（正の向き）", "2 点の差で作った平行四辺形（負の向き）"], None);
    out.fill(board.quads(Role::Faint, &[corners(scaled)]).named(&format!("{h} で割った平行四辺形")));
    out.line(board.line(role_of(sign), &[outline(small)]));
    out.line(board.line(Role::Result, &[outline(scaled)]));
    out.line(board.line(Role::Aux, &[outline(x.along.unwrap_or(ZERO))]).named(&format!("{h} → 0 で近づく先")));
    let name = &b.arms[x.arm].name;
    let tip = |d: V, tag: String, role| board.arrow(role, ZERO, d, if norm(d) > 0.0 { &tag } else { "" });
    let arrows = [tip(small, String::new(), Role::Main), tip(scaled, format!("差/{h}"), Role::Result), tip(other, b.arms[1 - x.arm].name.clone(), Role::Main)];
    out.arrows.extend(arrows);
    // 割った矢印の先の字と重ならないように、もとの差の字は矢印の真ん中に
    out.labels.push(board.label(Role::Aux, by(small, 0.5), "差"));
    let (p, q) = order(if still { x.along.unwrap_or(ZERO) } else { scaled });
    board.turn(out, role_of(sign * if x.gap < 0.0 { -1.0 } else { 1.0 }), ZERO, p, q);
    out.handles.extend(grab(board, b, 1 - x.arm));
    // 値: 係数ごとに、もとの値・割った値・近づく先
    for ((key, c), limit) in b.coefs.iter().zip(&x.limits) {
        let base = name_of(key);
        let share = if still { format!("{h} = 0 では割れない") } else { format!("{h} で割ると {}", number(c.value / x.gap)) };
        let to = limit.as_ref().map_or("近づく先は、式のまま求められません".into(), |l| format!("{h} → 0 で {} へ", l.0));
        out.note(format!("{base} の係数 {}。{share}。{to}", c.text));
    }
    let shown = if still { "0/0".to_string() } else { b.coefs.iter().map(|(k, c)| format!("{} {}", number(c.value / x.gap), name_of(k))).collect::<Vec<_>>().join("、") };
    // 矢印の先の字と重ならないように、右の外の、下のほうへ
    let all = [corners(small), corners(scaled), corners(x.along.unwrap_or(ZERO))].concat();
    let (right, low) = all.iter().fold((0.0, 0.0), |(r, l): (f64, f64), p| (r.max(p[0]), l.min(p[1])));
    let place = if b.n == 2 { [right + 0.02 * board.size()[0], low - 0.06 * board.size()[1], 0.0] } else { mix(ZERO, add(scaled, other), 0.55) };
    out.labels.push(board.label(Role::Result, place, format!("{h} で割ると {shown}")));
    out.note(format!("細い平行四辺形は {name} をそのまま使ったもの。{h} を 0 へ近づけると面積は 0 になるが、{h} で割った平行四辺形は、面積が 0 にならずに薄い線の形へ近づく"));
    graph(board, b, x, &h, out);
}

/// 間隔を横にした小さなグラフ: 係数と、割った値
fn graph(board: &Board, b: &Block, x: &Ratio, h: &str, out: &mut Scene) {
    let row = board.row;
    // 係数が 1 つでない（空間の中の）ときは、近づく先の絶対値がいちばん大きいもの
    let size = |k: usize| x.limits[k].as_ref().map_or(0.0, |l| l.1.abs());
    let Some(k) = (0..b.coefs.len()).max_by(|i, j| size(*i).total_cmp(&size(*j)).then(j.cmp(i))) else { return };
    let Some(p) = row.program(&b.coefs[k].1.engine, &[&x.slider]).ok().and_then(|p| p.into_iter().next()) else { return };
    let wide = round_up(x.gap.abs().max(1.0));
    const N: i32 = 40;
    let xs: Vec<f64> = (-N..=N).map(|k| k as f64 / N as f64 * wide).collect();
    let mut ys = vec![0.0; xs.len()];
    p.eval_batch_real(&[&xs], &mut ys);
    let share = xs.iter().zip(&ys).map(|(x, y)| if *x == 0.0 { f64::NAN } else { y / x }).collect();
    let base = name_of(&b.coefs[k].0);
    out.graphs.push(MiniSeries {
        title: format!("{base} の係数（横は {h}）"),
        xs,
        series: vec![Series { name: "そのまま".into(), ys }, Series { name: format!("{h} で割った値"), ys: share }],
        log: [false; 2],
        follow: Follow::At(x.gap),
    });
}
