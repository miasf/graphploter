//! 空間の行の答えと図: 最小の開近傍の段の図・写像の矢印・位相の一覧。
//!
//! 段の図は、点 $x$ の最小の開近傍 $U_x$ が点 $y$ の最小の開近傍に入るとき、$x$ を $y$ の下に置いて線で結ぶ。点を押すと集合 $A$ に出し入れし
//! （設定 `topflip`: 行 `A=…` から変えた点の番号）、閉包・内部・境界の印がその場で変わる。
//! 印は色だけに頼らない: ● は $A$ の点、○ は $A$ でない点、実線の輪は内部、破線の輪は境界。
//!
//! | 設定 | 中身 |
//! |---|---|
//! | `draw` | `steps` 段の図・`sets` 囲みの図・`none` 描かない |
//! | `topflip` | $A$ から出し入れした点の番号（空白区切り） |

use super::super::set_of_sets::{braced, name_of, value_of};
use super::super::Row;
use super::{Op, Pair, Space};
use crate::scene::{Act, Action, Arrow, Label, Layer, Role, Scene, P3};
use crate::structure::draw::{dashed, family, outline, Graph};
use crate::structure::laws::{Found, Outcome};
use crate::structure::spaces::open_sets;
use crate::structure::tell;

type P = [f64; 2];

/// 図に描く点の数
pub(super) const MOST: usize = 24;
/// 注に並べる組の数
const LISTED: usize = 8;

fn p3(p: P) -> P3 {
    [p[0], p[1], 0.0]
}

fn action(label: impl Into<String>, what: Act) -> Action {
    Action { label: label.into(), what }
}

/// 先頭の [`LISTED`] 個を並べた文
fn some(v: &[String]) -> String {
    let more = if v.len() > LISTED { format!(" ほか {} 個", v.len() - LISTED) } else { String::new() };
    format!("{}{more}", v[..v.len().min(LISTED)].join("、"))
}

/// 空間の行 `(X,T)`
pub(crate) fn spaces(row: &Row, shown: &str, pair: Option<&Pair>, space: &Space) -> Scene {
    let show = |c: u64| space.tell(c);
    let (found, missing) = open_sets(&space.sets, space.whole(), &show);
    let (points, sets) = (space.names.len(), space.sets.len());
    let mut s = Scene::new(match missing {
        None => format!("位相空間 {shown}（点 {points} 個・開集合 {sets} 個）"),
        Some(_) => format!("位相になっていない組 {shown}（点 {points} 個・集合 {sets} 個）"),
    });
    tell(&mut s, &found);
    let name = pair.and_then(|p| name_of(&p.second)).or_else(|| pair.filter(|p| braced(&p.second).is_some()).map(|_| String::new()));
    let row = &Row { draw: row.draw && row.settings.text("draw") != Some("none"), ..*row };
    if !attach(row, &mut s, space, name.as_deref(), missing.as_ref().map(|m| m.0)) && row.draw && points <= MOST {
        family(&mut s, Graph::circle(&(0..points).collect::<Vec<_>>(), &space.names), &space.sets, missing, &show);
    }
    s
}

/// 位相なら、性質と操作を足す。位相でなければ、足りない集合を足すボタンを足す。`name`: 族の行の名前（空文字は、この行に直に書いた族）。
/// 段の図を描いたら真（描いていなければ、呼び手が囲みの図を描く）
pub(crate) fn attach(row: &Row, s: &mut Scene, space: &Space, name: Option<&str>, missing: Option<u64>) -> bool {
    if missing.is_some() {
        let Some(all) = space.missing() else { return false };
        let texts: Vec<String> = all.iter().map(|c| space.tell(*c)).collect();
        s.note(format!("位相にするのに足りない集合: {}", some(&texts)));
        // 並べて書いた族にだけ、足せる
        let listed = name.is_some_and(|n| n.is_empty() || crate::expand::current_defs().views.get(n).and_then(|c| c.line.split_once('=')).is_some_and(|(_, r)| braced(super::super::set_of_sets::bare(r)).is_some_and(|i| !i.contains('∣'))));
        if let (true, Some(n)) = (listed, name) {
            let place = if n.is_empty() { "この行の族".to_string() } else { format!("{} の行", crate::expand::screen_name(n)) };
            let put = |c: &[u64]| Act::PutMember(n.into(), c.iter().map(|c| space.latex(*c)).collect::<Vec<_>>().join(","));
            if let Some(first) = missing {
                s.actions.push(action(format!("{} を {place}に足す", space.tell(first)), put(&[first])));
            }
            if (2..=64).contains(&all.len()) {
                s.actions.push(action(format!("足りない {} 個をすべて足す", all.len()), put(&all)));
            }
        }
        return false;
    }
    let steps = row.settings.text("draw").map_or(!space.points.is_empty(), |d| d == "steps");
    if space.names.len() > MOST {
        properties(s, space);
        return false;
    }
    s.actions.push(if steps { action("囲みの図にする", Act::Set("draw".into(), "sets".into())) } else { action("最小の開近傍の段の図にする", Act::Set("draw".into(), "steps".into())) });
    if !steps {
        properties(s, space);
        return false;
    }
    let base = value_of("A").ok().and_then(|a| space.code(&a).ok());
    if base.is_some() {
        crate::expand::note_used("A");
    }
    let flips = row.settings.text("topflip").unwrap_or("").split_whitespace().filter_map(|t| t.parse::<usize>().ok()).filter(|k| *k < space.names.len()).fold(0u64, |c, k| c ^ 1 << k);
    let a = base.unwrap_or(0) ^ flips;
    let of = |op: Op| space.tell(space.apply(op, a));
    s.note(format!("A = {}（図の点を押すと、出し入れ）", space.tell(a)));
    s.note(format!("閉包 {}・内部 {}・境界 {}・外部 {}・導集合 {}", of(Op::Closure), of(Op::Interior), of(Op::Boundary), of(Op::Exterior), of(Op::Derived)));
    if row.draw {
        steps_figure(s, space, a);
    }
    properties(s, space);
    if let Some(t) = name.filter(|n| !n.is_empty()) {
        s.actions.push(action("この A の閉包の行を足す", Act::AddRows(vec![format!(r"\operatorname{{cl}}_{{{}}}\left({}\right)", super::latex_of(t), space.latex(a))])));
    }
    true
}

/// 位相の性質（どれも、成り立たなければ例を言う）
fn properties(s: &mut Scene, space: &Space) {
    let near = space.near();
    let n = near.len();
    let name = |k: usize| &space.names[k];
    let list: Vec<String> = (0..n).map(|k| format!("{} の {}", name(k), space.tell(near[k]))).collect();
    s.note(format!("最小の開近傍: {}", some(&list)));
    // x ≤ y ⇔ x ∈ cl{y} ⇔ y が、x の開近傍の全部に入る
    let order: Vec<String> = (0..n).flat_map(|x| space.members(near[x] & !(1 << x)).map(move |y| (x, y))).map(|(x, y)| format!("{} ≤ {}", name(x), name(y))).collect();
    s.note(format!("特殊化順序（x ≤ y は、x が {{y}} の閉包に入ること）: {}", if order.is_empty() { "違う点の間には無い".into() } else { some(&order) }));
    let pairs = (n * n.saturating_sub(1) / 2) as u64;
    let parts = space.parts();
    let mut found = vec![Found::new(
        "連結",
        match parts[..] {
            [_] | [] => Outcome::Holds(space.sets.len() as u64),
            [first, ..] => Outcome::Fails(format!("開集合 {} と {} に分かれる", space.tell(first), space.tell(space.whole() & !first))),
        },
    )];
    let pair = |bad: &dyn Fn(usize, usize) -> bool| (0..n).flat_map(|x| (0..n).map(move |y| (x, y))).find(|&(x, y)| x != y && bad(x, y));
    let law = |bad: Option<(usize, usize)>, why: &dyn Fn(usize, usize) -> String| bad.map_or(Outcome::Holds(pairs), |(x, y)| Outcome::Fails(why(x, y)));
    found.push(Found::new("T₀（違う 2 点を、開集合で見分けられる）", law(pair(&|x, y| near[x] == near[y]), &|x, y| format!("{} と {} は、同じ開集合にしか入らない", name(x), name(y)))));
    found.push(Found::new("T₁（1 点の集合が、すべて閉集合）", law(pair(&|x, y| near[x] >> y & 1 == 1), &|x, y| format!("{} を含む開集合は、どれも {} を含む", name(x), name(y)))));
    found.push(Found::new("ハウスドルフ（違う 2 点を、交わらない開集合で分けられる）", law(pair(&|x, y| near[x] & near[y] != 0), &|x, y| format!("{} と {} の最小の開近傍 {} と {} が交わる", name(x), name(y), space.tell(near[x]), space.tell(near[y])))));
    for f in &found {
        s.note(match &f.out {
            Outcome::Holds(k) if f.name == "連結" => format!("○ 連結（開集合 {k} 個のうち、補集合も開なのは ∅ と全体だけ）"),
            _ => f.text(),
        });
    }
    if parts.len() > 1 {
        s.note(format!("連結成分: {}", some(&parts.iter().map(|c| space.tell(*c)).collect::<Vec<_>>())));
    }
    s.note(format!("○ コンパクト（開集合が {} 個しか無いので、どの開被覆も有限個）", space.sets.len()));
}

/// 段の図の点の場所と、同じ最小の開近傍を持つ点の組と、名前を点からずらす向き
fn levels(space: &Space) -> (Vec<P>, Vec<Vec<usize>>, Vec<P>) {
    let near = space.near();
    let n = near.len();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for k in 0..n {
        match groups.iter_mut().find(|g| near[g[0]] == near[k]) {
            Some(g) => g.push(k),
            None => groups.push(vec![k]),
        }
    }
    let below = |a: usize, b: usize| a != b && near[groups[a][0]] & !near[groups[b][0]] == 0;
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by_key(|g| (near[groups[*g][0]].count_ones(), *g));
    let mut level = vec![0usize; groups.len()];
    for (i, &b) in order.iter().enumerate() {
        level[b] = order[..i].iter().filter(|a| below(**a, b)).map(|a| level[*a] + 1).max().unwrap_or(0);
    }
    let top = level.iter().max().copied().unwrap_or(0);
    // 名前は、線の来ない側に: いちばん下の段は下、いちばん上の段は上、間の段は右
    let mut names = vec![[0.0; 2]; n];
    let mut at = vec![[0.0; 2]; n];
    for l in 0..=top {
        let line: Vec<usize> = (0..groups.len()).filter(|g| level[*g] == l).collect();
        let width: f64 = line.iter().map(|g| groups[*g].len() as f64).sum::<f64>() * 1.4 + (line.len() as f64 - 1.0) * 0.3;
        let mut x = -width / 2.0;
        for g in line {
            for k in &groups[g] {
                at[*k] = [x + 0.7, (l as f64 - top as f64 / 2.0) * 1.5];
                names[*k] = if l == 0 { [0.0, -0.36] } else if l == top { [0.0, 0.36] } else { [0.56, 0.0] };
                x += 1.4;
            }
            x += 0.3;
        }
    }
    (at, groups, names)
}

/// 線の両端を、点から少し離す
fn between(p: P, q: P, cut: f64) -> [P; 2] {
    let l = (q[0] - p[0]).hypot(q[1] - p[1]).max(1e-9);
    let u = [(q[0] - p[0]) / l, (q[1] - p[1]) / l];
    [[p[0] + u[0] * cut, p[1] + u[1] * cut], [q[0] - u[0] * cut, q[1] - u[1] * cut]]
}

fn ring(p: P, r: f64) -> Vec<P> {
    (0..=32).map(|k| std::f64::consts::TAU * f64::from(k) / 32.0).map(|t| [p[0] + r * t.cos(), p[1] + r * t.sin()]).collect()
}

fn steps_figure(s: &mut Scene, space: &Space, a: u64) {
    let near = space.near();
    let (at, groups, names) = levels(space);
    let less = |i: usize, j: usize| i != j && near[groups[i][0]] & !near[groups[j][0]] == 0;
    let middle = |g: &[usize]| -> P { [g.iter().map(|k| at[*k][0]).sum::<f64>() / g.len() as f64, at[g[0]][1]] };
    // 間に別の組の無い上下だけを結ぶ
    for i in 0..groups.len() {
        for j in 0..groups.len() {
            if less(i, j) && !(0..groups.len()).any(|k| less(i, k) && less(k, j)) {
                let [p, q] = between(middle(&groups[i]), middle(&groups[j]), 0.3);
                s.line(Layer::new(Role::Main, &[p3(p), p3(q)]));
            }
        }
    }
    // 開集合では見分けられない点の組
    let mut same = false;
    for g in groups.iter().filter(|g| g.len() > 1) {
        let ends = [at[g[0]], at[g[g.len() - 1]]];
        s.line(Layer::new(Role::Aux, &outline(&ends, 0.42).into_iter().map(p3).collect::<Vec<_>>()));
        same = true;
    }
    let (inside, edge) = (space.apply(Op::Interior, a), space.apply(Op::Boundary, a));
    for k in 0..at.len() {
        if inside >> k & 1 == 1 {
            s.line(Layer::new(Role::Result, &ring(at[k], 0.2).into_iter().map(p3).collect::<Vec<_>>()).named("内部"));
        } else if edge >> k & 1 == 1 {
            s.line(Layer::new(Role::Warn, &dashed(&ring(at[k], 0.2), 0.1)).named("境界"));
        }
    }
    let spots: Vec<P3> = at.iter().map(|p| p3(*p)).collect();
    let mut open = Layer::new(Role::Open, &spots);
    open.pieces = (0..at.len() as u32).collect();
    // 札は付けない（押した印の ● が、A から外した点に重なるので）
    open.pick = "topflip~".into();
    s.point(open);
    let members: Vec<P3> = space.members(a).map(|k| p3(at[k])).collect();
    if !members.is_empty() {
        s.point(Layer::new(Role::Closed, &members));
    }
    s.labels.extend((0..at.len()).map(|k| {
        let word = if inside >> k & 1 == 1 { "内部" } else if edge >> k & 1 == 1 { "境界" } else { "外部" };
        Label { at: p3([at[k][0] + names[k][0], at[k][1] + names[k][1]]), text: format!("{}（{word}）", space.names[k]), role: Role::Main }
    }));
    s.note("図: 下の点ほど、最小の開近傍が小さい（線をたどって下にある点をすべて集めると、その点の最小の開近傍）。● は A の点、○ は A でない点、実線の輪は内部、破線の輪は境界");
    if same {
        s.note("細い囲みの中の点は、開集合では見分けられない");
    }
}

/// 写像の図: 左に元の空間、右に行き先。`lit`: 連続を破る開集合の、逆像と、その開集合
pub(super) fn map(s: &mut Scene, spaces: [&Space; 2], at: &[usize], lit: Option<(u64, u64)>, names: [&str; 2]) {
    let place = |n: usize, k: usize| (n as f64 - 1.0) / 2.0 - k as f64;
    let tall = 0.9;
    let spot = |side: usize, k: usize| -> P { [if side == 0 { -1.6 } else { 1.6 }, place(spaces[side].names.len(), k) * tall] };
    for (k, to) in at.iter().enumerate() {
        let [p, q] = between(spot(0, k), spot(1, *to), 0.16);
        let role = if lit.is_some_and(|l| l.0 >> k & 1 == 1) { Role::Result } else { Role::Main };
        s.arrows.push(Arrow { role, tone: 0, from: p3(p), to: p3(q), tag: String::new() });
    }
    for side in 0..2 {
        let n = spaces[side].names.len();
        let spots: Vec<P3> = (0..n).map(|k| p3(spot(side, k))).collect();
        s.point(Layer::new(Role::Main, &spots));
        let out = if side == 0 { -0.36 } else { 0.36 };
        s.labels.extend((0..n).map(|k| Label { at: p3([spot(side, k)[0] + out, spot(side, k)[1]]), text: spaces[side].names[k].clone(), role: Role::Main }));
        s.labels.push(Label { at: p3([spot(side, 0)[0], spot(side, 0)[1] + 0.8]), text: names[side].into(), role: Role::Aux });
    }
    let Some((back, v)) = lit else { return };
    for (side, c, role) in [(0, back, Role::Warn), (1, v, Role::Result)] {
        for k in spaces[side].members(c) {
            let r = ring(spot(side, k), 0.2);
            let line: Vec<P3> = if side == 0 { dashed(&r, 0.1) } else { r.into_iter().map(p3).collect() };
            s.line(Layer::new(role, &line));
        }
    }
    s.note(format!("図の実線の輪は {}、破線の輪は、その逆像 {}", spaces[1].tell(v), spaces[0].tell(back)));
}

/// 位相の一覧: 横の 1 行が、点の付け替えで重なる組
pub(super) fn gallery(s: &mut Scene, kinds: &[Vec<Space>]) {
    let wide = kinds.iter().map(Vec::len).max().unwrap_or(1) as f64;
    let tall = kinds.len() as f64;
    let n = kinds[0][0].names.len();
    let corner = |k: usize| -> P {
        match n {
            1 => [0.0, 0.0],
            2 => [if k == 0 { -0.35 } else { 0.35 }, 0.0],
            _ => {
                let t = std::f64::consts::FRAC_PI_2 - std::f64::consts::TAU * k as f64 / n as f64;
                [0.4 * t.cos(), 0.4 * t.sin()]
            }
        }
    };
    let step = 2.0;
    let (mut spots, mut pieces, mut tags) = (Vec::new(), Vec::new(), Vec::new());
    for (i, kind) in kinds.iter().enumerate() {
        let y = ((tall - 1.0) / 2.0 - i as f64) * step;
        for (j, t) in kind.iter().enumerate() {
            let x = (j as f64 - (wide - 1.0) / 2.0) * step;
            pieces.push(spots.len() as u32);
            spots.extend((0..n).map(|k| p3([x + corner(k)[0], y + corner(k)[1]])));
            tags.push(t.sets.iter().map(|c| t.tell(*c)).collect::<Vec<_>>().join("、"));
            // ∅ と全体は、どの位相にもあるので描かない
            let inner: Vec<u64> = t.sets.iter().copied().filter(|c| *c != 0 && *c != t.whole()).collect();
            for (rank, c) in inner.iter().enumerate() {
                let r = 0.12 + 0.04 * rank as f64;
                let members: Vec<P> = t.members(*c).map(|k| [x + corner(k)[0], y + corner(k)[1]]).collect();
                s.line(Layer::new(Role::Main, &outline(&members, r).into_iter().map(p3).collect::<Vec<_>>()).tone((c.count_ones() % 8) as u8));
            }
        }
        s.labels.push(Label { at: p3([-(wide / 2.0) * step - 0.7, y]), text: format!("{} 個", kind.len()), role: Role::Aux });
    }
    let mut dots = Layer::new(Role::Main, &spots);
    dots.pieces = pieces;
    dots.tags = tags;
    s.point(dots);
    // 点の名前は、いちばん上の行の右に 1 つだけ
    s.labels.extend((0..n).filter(|_| wide > 1.0 || n == 1).map(|k| {
        let c = corner(k);
        let l = c[0].hypot(c[1]).max(0.4);
        let far = if n == 1 { [0.0, 0.4] } else { [c[0] * (l + 0.42) / l, c[1] * (l + 0.42) / l - 0.12] };
        Label { at: p3([-(wide - 1.0) / 2.0 * step + far[0], (tall - 1.0) / 2.0 * step + far[1]]), text: kinds[0][0].names[k].clone(), role: Role::Main }
    }));
    s.note("図: 囲みの 1 つが開集合 1 つ（∅ と全体は、どれにも入るので省略）。横に並んだものどうしは、点を付け替えると重なる（左の数は、その個数）。点を押すと、開集合をすべて並べます");
}
