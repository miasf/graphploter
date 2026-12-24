//! 集合だけで作る世界（文書 31 の LF7）: 階数・短い名前と、$\in$ の図。
//!
//! - 点 = 集合、矢印 = $x\in y$（下から上へ）。段 = 階数。同じ集合は 1 つの点。⚙ `draw` で見せ方を選ぶ（無ければ今までの包含の図）:
//!   - `in`: 小さい世界 $(M,\in)$。点は $M$ の元だけで、元の元なのに $M$ に無いものは ○
//!   - `nest`: 集合 1 つの中身。いちばん上がその集合、下がその元、元の元、…
//!   - `tree`: 括弧の入れ子のままの木（同じ集合も、書いた所ごとに 1 つの点）
//! - 札は、フォン・ノイマンの自然数に見えるものを数で、ほかは短い括弧の形で書く（⚙ `names=braces` なら $\varnothing$ と括弧だけ）
//! - 点を押すと番号が ⚙ `pick` に入り、その元（下）と、それを元に持つもの（上）だけが色つきになる
//! - 点の位置は、下の段だけから決める。$V_0\to V_1\to\dots$ と段が増えても、前からある点は動かない
//! - 点が画素より詰まる段（$V_5$ の階数 4 は 65520 個）は、並べずに個数を数えて帯にする。$\mathcal P(\dots)$ は開かない
//! - テストは `core/tests/set_universe.rs`

use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;

use super::draw::Place;
use super::value::{power_text, Item, List, Set};
use super::Row;
use crate::scene::{Arrow, Label, Layer, Role, Scene, BREAK, P3};

/// 冪集合を開いて点にする、もとの集合の要素の数
const OPENED: usize = 12;
/// 点を 1 つずつ描く、いちばん狭い間 [画素]
const NEAREST: f64 = 5.0;
/// 札の 1 文字の幅 [画素]
const LETTER: f64 = 7.5;
/// 矢印の端と点の間 [画素]
const APART: f64 = 9.0;
/// 木に描く点の数の目安（これより多い木は、画面の画素より細かい）
const TREE: f64 = 4000.0;

// ---------------------------------------------------------------------------
// 階数
// ---------------------------------------------------------------------------

/// 段で作った集合は同じものを分け合うので、1 度調べたものを覚える
type Memo<T> = HashMap<*const List, T>;

/// 階数: 元の階数 + 1 の、いちばん大きいもの（$\varnothing$ は 0）。数・点や、階数が有限でないものが混じれば None
pub(super) fn rank(s: &Set) -> Option<usize> {
    rank_in(s, &mut Memo::new())
}

fn rank_in(s: &Set, memo: &mut Memo<Option<usize>>) -> Option<usize> {
    match s {
        Set::List(l) => {
            if let Some(r) = memo.get(&Rc::as_ptr(l)) {
                return *r;
            }
            let r = l.items.iter().try_fold(0, |m, i| match i {
                Item::Set(s) => rank_in(s, memo).map(|r| m.max(r + 1)),
                Item::Point(_) => None,
            });
            memo.insert(Rc::as_ptr(l), r);
            r
        }
        Set::Power(b) => rank_in(b, memo).map(|r| r + 1),
        _ => None,
    }
}

/// 図の段。数・点や区間は、集合でない元として 0 段目に置く
fn height(i: &Item, memo: &mut Memo<usize>) -> usize {
    match i {
        Item::Set(Set::List(l)) => {
            if let Some(h) = memo.get(&Rc::as_ptr(l)) {
                return *h;
            }
            let h = l.items.iter().map(|i| height(i, memo) + 1).max().unwrap_or(0);
            memo.insert(Rc::as_ptr(l), h);
            h
        }
        Item::Set(Set::Power(b)) => height(&Item::Set((**b).clone()), memo) + 1,
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 札
// ---------------------------------------------------------------------------

/// 短い名前。`digits` なら、フォン・ノイマンの自然数に見えるものは数で書く。数や点を元に持つ集合（`plain`）の中では、
/// 数と紛れるので括弧のまま
pub(super) fn name(i: &Item, digits: bool) -> String {
    let mut out = String::new();
    write(i, digits && pure(i, &mut Memo::new()), &mut out);
    out
}

/// 中に数・点が 1 つも無いか
fn pure(i: &Item, memo: &mut Memo<bool>) -> bool {
    match i {
        Item::Point(_) => false,
        Item::Set(Set::List(l)) => {
            if let Some(p) = memo.get(&Rc::as_ptr(l)) {
                return *p;
            }
            let p = l.items.iter().all(|i| pure(i, memo));
            memo.insert(Rc::as_ptr(l), p);
            p
        }
        Item::Set(Set::Power(b)) => pure(&Item::Set((**b).clone()), memo),
        Item::Set(Set::Numerals(_)) => true,
        Item::Set(_) => false,
    }
}

/// 札の長さの目安（超えたら、残りの元は … にする）
const LONG: usize = 60;

fn write(i: &Item, digits: bool, out: &mut String) {
    let Item::Set(s) = i else {
        out.push_str(&i.text().replace(", ", ","));
        return;
    };
    if let Some(n) = s.numeral().filter(|_| digits) {
        out.push_str(&n.to_string());
        return;
    }
    match s {
        Set::List(l) if l.items.is_empty() => out.push('∅'),
        Set::List(l) => {
            out.push('{');
            for (k, i) in l.items.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                if k > 0 && out.len() > LONG {
                    out.push('…');
                    break;
                }
                write(i, digits, out);
            }
            out.push('}');
        }
        s => out.push_str(&s.text()),
    }
}

// ---------------------------------------------------------------------------
// 階数ごとの個数
// ---------------------------------------------------------------------------

/// 個数。大きすぎて数にできないものは、$2^{(\dots)}$ の形で
#[derive(Debug, Clone)]
pub(super) struct Many {
    value: f64,
    text: String,
}

impl Many {
    fn of(n: usize) -> Many {
        Many { value: n as f64, text: n.to_string() }
    }

    fn two_to(self) -> Many {
        if self.value <= 50.0 {
            return Many::of(1usize << self.value as usize);
        }
        let text = if self.value < 1e15 { power_text(self.value as usize) } else { format!("2^({})", self.text) };
        Many { value: self.value.exp2(), text }
    }

    fn less(self, o: &Many) -> Many {
        if self.value < 1e15 {
            return Many::of((self.value - o.value) as usize);
        }
        Many { value: self.value, text: if o.value > 0.0 { format!("{} − {}", self.text, o.text) } else { self.text } }
    }
}

/// `s` の元のうち、段が `k` より小さいものの個数（冪集合は開かずに数える）
fn below(s: &Set, k: usize, memo: &mut Memo<usize>) -> Many {
    match s {
        Set::Power(_) if k == 0 => Many::of(0),
        Set::Power(b) => below(b, k - 1, memo).two_to(),
        s => Many::of(s.items().unwrap_or_default().iter().filter(|i| height(i, memo) < k).count()),
    }
}

/// `s` の元のうち、段が `k` より小さいものの全部。冪集合で多すぎれば None
fn low(s: &Set, k: usize, memo: &mut Memo<usize>) -> Option<Vec<Item>> {
    match s {
        Set::Power(_) if k == 0 => Some(Vec::new()),
        Set::Power(b) => {
            let base = Set::of(low(b, k - 1, memo).filter(|v| v.len() <= OPENED)?);
            Set::Power(Rc::new(base)).listed().ok()?.items().map(<[Item]>::to_vec)
        }
        s => Some(s.items()?.iter().filter(|i| height(i, memo) < k).cloned().collect()),
    }
}

/// 元の段の数（いちばん大きい段 + 1）
fn tiers(s: &Set, memo: &mut Memo<usize>) -> usize {
    height(&Item::Set(s.clone()), memo)
}

/// 元の個数
fn size(s: &Set) -> Many {
    match s {
        Set::Power(b) => size(b).two_to(),
        s => Many::of(s.items().map_or(0, <[Item]>::len)),
    }
}

/// 段ごとの元の個数（0 段目から）
pub(super) fn counts(s: &Set) -> Vec<Many> {
    let memo = &mut Memo::new();
    let mut before = Many::of(0);
    (1..=tiers(s, memo))
        .map(|k| {
            let now = below(s, k, memo);
            let own = now.clone().less(&before);
            before = now;
            own
        })
        .collect()
}

// ---------------------------------------------------------------------------
// 点と矢印
// ---------------------------------------------------------------------------

/// 図の点
#[derive(Debug, Clone)]
struct Node {
    item: Item,
    tier: usize,
    /// 世界 $M$ の元か（違えば、元の元として出てくるだけ）
    inside: bool,
}

/// 点と、矢印（元, 集合）
#[derive(Debug, Default)]
pub(super) struct Graph {
    nodes: Vec<Node>,
    edges: Vec<(usize, usize)>,
}

/// 並べる順: 段 → 要素の順（書いた順によらない）
fn order(a: &(usize, Item), b: &(usize, Item)) -> Ordering {
    a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1))
}

impl Graph {
    /// `items` と、その元、元の元、… を 1 つずつの点に。`inside` は世界の元か
    fn of(items: Vec<Item>) -> Graph {
        let memo = &mut Memo::new();
        let mut all: Vec<(usize, Item)> = Vec::new();
        let mut seen: Vec<(usize, Item)> = items.into_iter().map(|i| (height(&i, memo), i)).collect();
        seen.sort_by(order);
        seen.dedup_by(|a, b| order(a, b).is_eq());
        let world = seen.clone();
        // 上の段から順に、中の元を足す（元は必ず下の段にある）
        let mut left = seen;
        while let Some(next) = left.pop() {
            if let Item::Set(s) = &next.1 {
                for i in s.items().unwrap_or_default() {
                    let e = (height(i, memo), i.clone());
                    if let Err(k) = left.binary_search_by(|x| order(x, &e)) {
                        left.insert(k, e);
                    }
                }
            }
            all.push(next);
        }
        all.reverse();
        let mut edges = Vec::new();
        for (j, (_, y)) in all.iter().enumerate() {
            let Item::Set(s) = y else { continue };
            for i in s.items().unwrap_or_default() {
                if let Ok(k) = all.binary_search_by(|x| order(x, &(height(i, memo), i.clone()))) {
                    edges.push((k, j));
                }
            }
        }
        let nodes = all.into_iter().map(|e| Node { inside: world.binary_search_by(|x| order(x, &e)).is_ok(), tier: e.0, item: e.1 }).collect();
        Graph { nodes, edges }
    }
}

/// 段の中で、点を何段にずらして置くか（札と矢印が重ならないように）
fn staggered(n: usize) -> usize {
    match n {
        0..=4 => 1,
        5..=8 => 2,
        _ => 3,
    }
}

/// 段 `k`（全部で `tiers` 段。`steady` なら、段が増えても前の段が動かないように、少なくとも 5 段と数える）の、横の真ん中と高さ
fn tier_places(tiers: usize, frame: [f64; 4], steady: bool) -> (Vec<[f64; 2]>, f64, f64) {
    let (center, width, tall) = crate::diagram::hasse_room(frame);
    let top = tiers.saturating_sub(1).max(if steady { 4 } else { 1 }) as f64;
    let step = tall / top;
    // 段の真ん中は弓なりに置く。段を飛ばす矢印（0 → 2）が、間の点（1）の上を通らない
    let bow = |t: f64| width * (0.15 - 0.4 * t * t);
    let at = (0..tiers).map(|k| [center[0] + bow(2.0 * k as f64 / top - 1.0), center[1] - tall / 2.0 + step * k as f64]).collect();
    (at, width, step)
}

/// 全部で `tiers` 段の図の、点の場所。段の中の順は、下の段の元の場所の平均から決める（上の段を足しても変わらない）
fn layout(g: &Graph, tiers: usize, frame: [f64; 4], steady: bool) -> Vec<[f64; 2]> {
    let (tier, width, step) = tier_places(tiers, frame, steady);
    let mut at = vec![[0.0; 2]; g.nodes.len()];
    let mut below: Vec<Vec<usize>> = vec![Vec::new(); g.nodes.len()];
    g.edges.iter().for_each(|(a, b)| below[*b].push(*a));
    for (k, mid) in tier.iter().enumerate() {
        let mut own: Vec<(f64, usize)> = (0..g.nodes.len())
            .filter(|i| g.nodes[*i].tier == k)
            .map(|i| (below[i].iter().map(|b| at[*b][0]).sum::<f64>() / below[i].len().max(1) as f64, i))
            .collect();
        own.sort_by(|a, b| if (a.0 - b.0).abs() > 1e-9 * width { a.0.total_cmp(&b.0) } else { a.1.cmp(&b.1) });
        let n = own.len();
        let gap = if n > 1 { (width / (n - 1) as f64).min(width / 3.0) } else { 0.0 };
        // 広い段は、弓なりの真ん中からでは枠を出るので、枠の真ん中へ寄せる
        let room = ((width - gap * n.saturating_sub(1) as f64) / width).clamp(0.0, 1.0);
        let center = (frame[0] + frame[1]) / 2.0;
        let mid_x = center + (mid[0] - center) * room;
        let rows = staggered(n);
        for (j, (_, i)) in own.into_iter().enumerate() {
            let down = (j % rows) as f64 - (rows as f64 - 1.0) / 2.0;
            at[i] = [mid_x + (j as f64 - (n as f64 - 1.0) / 2.0) * gap, mid[1] - down * 0.2 * step];
        }
    }
    at
}

/// 矢印の道: ふつうはまっすぐ。ほかの点の上を通るなら、通らなくなるまで少しずつ曲げる
fn path(at: &[[f64; 2]], a: usize, b: usize, clear: f64) -> Vec<[f64; 2]> {
    let (p, q) = (at[a], at[b]);
    let d = [q[0] - p[0], q[1] - p[1]];
    let bent = |bow: f64| -> Vec<[f64; 2]> {
        let n = if bow == 0.0 { 1 } else { 16 };
        (0..=n)
            .map(|k| {
                let t = k as f64 / n as f64;
                let w = 4.0 * bow * t * (1.0 - t);
                [p[0] + d[0] * t - d[1] * w, p[1] + d[1] * t + d[0] * w]
            })
            .collect()
    };
    let hits = |way: &[[f64; 2]]| (0..at.len()).any(|i| i != a && i != b && way.windows(2).any(|w| near(at[i], w[0], w[1]) < clear));
    [0.0, 0.08, -0.08, 0.14, -0.14, 0.2, -0.2].into_iter().map(bent).find(|w| !hits(w)).unwrap_or_else(|| bent(0.0))
}

/// 点と線分の距離
fn near(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0] * d[0] + d[1] * d[1];
    let t = if l > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l).clamp(0.0, 1.0) } else { 0.0 };
    (p[0] - a[0] - d[0] * t).hypot(p[1] - a[1] - d[1] * t)
}

/// 点の見た目
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Look {
    /// 世界の外の元 ○
    Out,
    Plain,
    /// 押した点と関係の無い点
    Quiet,
    /// 押した集合の元（下）
    Member,
    /// 押した集合を元に持つもの（上）
    Holder,
    Chosen,
}

impl Look {
    fn style(self) -> (Role, u8) {
        match self {
            Look::Out => (Role::Open, 0),
            Look::Plain => (Role::Main, 0),
            Look::Quiet => (Role::Aux, 0),
            Look::Member => (Role::Closed, 1),
            Look::Holder => (Role::Closed, 2),
            Look::Chosen => (Role::Result, 0),
        }
    }
}

/// 点・矢印・札を絵に入れる
fn put(place: &Place, s: &mut Scene, g: &Graph, at: &[[f64; 2]], pick: Option<usize>, digits: bool) {
    let px = place.px;
    let look = |i: usize| -> Look {
        let Some(p) = pick else { return if g.nodes[i].inside { Look::Plain } else { Look::Out } };
        if i == p {
            Look::Chosen
        } else if g.edges.contains(&(i, p)) {
            Look::Member
        } else if g.edges.contains(&(p, i)) {
            Look::Holder
        } else {
            Look::Quiet
        }
    };
    let looks: Vec<Look> = (0..at.len()).map(look).collect();
    let mut lines: Vec<(Role, u8, Vec<P3>)> = Vec::new();
    for &(a, b) in &g.edges {
        let way = path(at, a, b, 7.0 * px);
        let (role, tone) = match pick {
            Some(p) if b == p => (Role::Main, 1),
            Some(p) if a == p => (Role::Main, 2),
            Some(_) => (Role::Faint, 0),
            None if g.nodes[a].inside && g.nodes[b].inside => (Role::Aux, 0),
            None => (Role::Faint, 0),
        };
        // 端を点から離す
        let (first, last) = (way[0], way[way.len() - 1]);
        let far = |p: &[f64; 2]| (p[0] - first[0]).hypot(p[1] - first[1]).min((p[0] - last[0]).hypot(p[1] - last[1])) >= APART * px;
        let cut = |p: [f64; 2], q: [f64; 2]| {
            let l = (q[0] - p[0]).hypot(q[1] - p[1]);
            let t = (APART * px / l.max(1e-300)).min(0.4);
            [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]
        };
        let mut kept: Vec<[f64; 2]> = if way.len() == 2 { vec![cut(first, last), cut(last, first)] } else { way.iter().copied().filter(|p| far(p)).collect() };
        if kept.len() < 2 {
            kept = vec![cut(first, last), cut(last, first)];
        }
        let n = kept.len();
        let head = n.saturating_sub(3).min(n - 2);
        s.arrows.push(Arrow { role, tone, from: place.at(kept[head]), to: place.at(kept[n - 1]), tag: String::new() });
        if head > 0 {
            let line: Vec<P3> = kept[..=head].iter().map(|p| place.at(*p)).chain([BREAK]).collect();
            match lines.iter_mut().find(|l| (l.0, l.1) == (role, tone)) {
                Some(l) => l.2.extend(line),
                None => lines.push((role, tone, line)),
            }
        }
    }
    for (role, tone, line) in lines {
        s.line(Layer::new(role, &line).tone(tone));
    }
    // どの層も全部の点を持つ（ほかの層の点は値なし）ので、押した点の番号が集合の番号になる
    let tags: Vec<String> = g.nodes.iter().map(|n| name(&n.item, digits)).collect();
    let mut kinds = looks.clone();
    kinds.sort_unstable();
    kinds.dedup();
    for kind in kinds {
        let (role, tone) = kind.style();
        let points: Vec<P3> = (0..at.len()).map(|i| if looks[i] == kind { place.at(at[i]) } else { BREAK }).collect();
        s.point(Layer { pieces: (0..at.len() as u32).collect(), tags: tags.clone(), pick: "pick".into(), ..Layer::new(role, &points).tone(tone) });
    }
    label(place, s, at, &tags, &looks);
}

/// 札。字が隣の点か札に当たるものは書かない（点を押すと出る）。押した点と、その元・それを元に持つものを先に置く
fn label(place: &Place, s: &mut Scene, at: &[[f64; 2]], tags: &[String], looks: &[Look]) {
    let px = place.px;
    let mut turn: Vec<usize> = (0..at.len()).collect();
    turn.sort_by_key(|i| std::cmp::Reverse(looks[*i].max(Look::Plain)));
    let mut taken: Vec<[f64; 4]> = at.iter().map(|p| [p[0] - 5.0 * px, p[0] + 5.0 * px, p[1] - 5.0 * px, p[1] + 5.0 * px]).collect();
    for i in turn {
        let wide = tags[i].chars().count() as f64 * LETTER + 2.0;
        // 札は点の右上（画面の `sceneLayer.ts` の、札の置き方）
        let own = [at[i][0] + 6.0 * px, at[i][0] + (8.0 + wide) * px, at[i][1] + 5.5 * px, at[i][1] + 18.0 * px];
        if taken.iter().any(|t| own[0] < t[1] && t[0] < own[1] && own[2] < t[3] && t[2] < own[3]) {
            continue;
        }
        taken.push(own);
        let role = if looks[i] == Look::Quiet || looks[i] == Look::Out { Role::Aux } else { Role::Main };
        s.labels.push(Label { at: place.at(at[i]), text: tags[i].clone(), role });
    }
}

/// 押した点の説明
fn told(s: &mut Scene, g: &Graph, p: usize, digits: bool) {
    let list = |v: Vec<usize>| match v.len() {
        0 => "無し".to_string(),
        n => {
            let first: Vec<String> = v.iter().take(8).map(|i| name(&g.nodes[*i].item, digits)).collect();
            format!("{}{}（{n} 個）", first.join("、"), if n > 8 { "、…" } else { "" })
        }
    };
    let down = g.edges.iter().filter(|e| e.1 == p).map(|e| e.0).collect();
    let up = g.edges.iter().filter(|e| e.0 == p).map(|e| e.1).collect();
    s.note(format!("押した集合 {}: 元（下）は {}、これを元に持つもの（上）は {}", name(&g.nodes[p].item, digits), list(down), list(up)));
}

// ---------------------------------------------------------------------------
// 見せ方
// ---------------------------------------------------------------------------

/// ⚙ で選んだ見せ方
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum View {
    World,
    Nest,
    Tree,
}

pub(super) fn view(settings: &super::super::Settings) -> Option<View> {
    match settings.text("draw")?.trim() {
        "in" => Some(View::World),
        "nest" => Some(View::Nest),
        "tree" => Some(View::Tree),
        _ => None,
    }
}

/// 札を数で書くか
pub(super) fn digits(settings: &super::super::Settings) -> bool {
    settings.text("names").is_none_or(|t| t.trim() != "braces")
}

/// 段の番号がスライダーで変わる行 $V_n$ か（段が増えても、前の段の高さを変えない）
fn steady(text: &str) -> bool {
    text.match_indices("_(").any(|(k, _)| super::matching(&text[k + 1..]).is_some_and(|e| text[k + 2..k + 1 + e].contains(char::is_alphabetic)))
}

/// ∈ の図。描けたか（無限個の元を持つものは、今までの説明に任せる）
pub(super) fn scene(row: &Row, s: &mut Scene, set: &Set, view: View) -> Result<bool, String> {
    if !matches!(set, Set::List(_) | Set::Power(_)) || matches!(set, Set::Power(b) if b.count().is_none()) {
        return Ok(false);
    }
    // 数・点が 1 つでも混じれば、数 0 と ∅ が紛れるので括弧のまま
    let digits = digits(row.settings) && pure(&Item::Set(set.clone()), &mut Memo::new());
    let steady = steady(row.source);
    let place = Place::new(row, s);
    // 元の名前は図にあるので、種類の文は個数だけ（▶ で長さが大きく変わらないように）
    s.kind = format!("集合の集合（{} 個）", size(set).text);
    match view {
        View::World => world(&place, s, set, steady, digits),
        View::Nest => nest(&place, s, set, digits),
        View::Tree => tree(&place, s, set, digits),
    }
    Ok(true)
}

/// 押した点の番号
fn picked(row: &Row, n: usize) -> Option<usize> {
    Some(row.settings.number("pick", -1.0)).filter(|p| *p >= 0.0 && p.fract() == 0.0 && *p < n as f64).map(|p| p as usize)
}

/// 段 `k` の元を 1 つずつ描けるか（個数と、枠の幅から）
fn fits(n: f64, width: f64, px: f64) -> bool {
    n <= 1.0 || width / (n - 1.0) * staggered(n.min(1e6) as usize) as f64 >= NEAREST * px
}

/// 小さい世界の図の、点と場所
struct Plan {
    counts: Vec<Many>,
    /// 点を 1 つずつ描く段の数（上は個数だけ）
    shown: usize,
    /// 段の横の真ん中と高さ
    tier: Vec<[f64; 2]>,
    width: f64,
    graph: Graph,
    at: Vec<[f64; 2]>,
}

fn plan(place: &Place, set: &Set, steady: bool) -> Plan {
    let memo = &mut Memo::new();
    let counts = counts(set);
    let (tier, width, _) = tier_places(counts.len(), place.frame, steady);
    // 下の段から、描ける所まで（詰まる段より上は、個数だけ）
    let shown = counts.iter().take_while(|c| fits(c.value, width, place.px)).count();
    let (shown, items) = (0..=shown).rev().find_map(|k| low(set, k, memo).map(|v| (k, v))).unwrap_or_default();
    let graph = Graph::of(items);
    let at = layout(&graph, counts.len(), place.frame, steady);
    Plan { counts, shown, tier, width, graph, at }
}

/// 世界の行 `row` の図での、集合 `items` の点の場所と、その下の札の場所（図に無ければ None）
pub(super) fn places(row: &Row, set: &Set, items: &[Item]) -> Vec<Option<(P3, P3)>> {
    let place = Place::new(row, &mut Scene::default());
    let plan = plan(&place, set, steady(row.source));
    let memo = &mut Memo::new();
    let find = |i: &Item, h: usize| plan.graph.nodes.binary_search_by(|n| n.tier.cmp(&h).then_with(|| n.item.cmp(i))).ok();
    items
        .iter()
        .map(|i| {
            let p = plan.at[find(i, height(i, memo))?];
            Some((place.at(p), place.at([p[0], p[1] - 24.0 * place.px])))
        })
        .collect()
}

/// 小さい世界の図
fn world(place: &Place, s: &mut Scene, set: &Set, steady: bool, digits: bool) {
    let Plan { counts, shown, tier, width, graph: g, at } = plan(place, set, steady);
    let pick = picked(place.row, at.len());
    put(place, s, &g, &at, pick, digits);
    let mut bars = Vec::new();
    for k in shown..counts.len() {
        if counts[k].value == 0.0 {
            continue;
        }
        let middle = (place.frame[0] + place.frame[1]) / 2.0;
        let (a, b) = ([middle - width / 2.0, tier[k][1]], [middle + width / 2.0, tier[k][1]]);
        bars.extend([place.at(a), place.at(b), BREAK]);
        s.labels.push(Label { at: place.at([middle - width / 2.0, tier[k][1]]), text: format!("階数 {k}: {} 個", counts[k].text), role: Role::Main });
    }
    if !bars.is_empty() {
        s.line(Layer::new(Role::Main, &bars));
    }
    // ▶ で段が変わっても、注の行の数は同じ（下の行が動かないように）
    let each = if counts.is_empty() { "無し".into() } else { format!("{} 個", counts.iter().map(|c| c.text.as_str()).collect::<Vec<_>>().join(", ")) };
    if rank(set).is_some() {
        s.note(format!("階数 0 から順に {each}"));
    } else {
        s.note(format!("下の段から順に {each}（数・点は、いちばん下の段）"));
    }
    s.note("矢印は ∈（下の集合が、上の集合の元）。点を押すと、名前と、その元・それを元に持つ集合が光ります");
    if g.nodes.iter().any(|n| !n.inside) {
        s.note("○ は、この集まりの元ではない（元の元として出てくるだけ）");
    }
    if let Some(p) = pick {
        told(s, &g, p, digits);
    }
}

/// 集合 1 つの中身の図
fn nest(place: &Place, s: &mut Scene, set: &Set, digits: bool) {
    let Some(set) = opened(set) else {
        s.note("元が多すぎるので、中身を 1 つずつは描いていません（⚙ の「小さい世界」なら、階数ごとの個数を描きます）");
        return;
    };
    let g = Graph::of(vec![Item::Set(set.clone())]);
    let width = crate::diagram::hasse_room(place.frame).1;
    let widest = (0..=g.nodes.last().map_or(0, |n| n.tier)).map(|k| g.nodes.iter().filter(|n| n.tier == k).count()).max().unwrap_or(0);
    if !fits(widest as f64, width, place.px) {
        s.note("元が多すぎるので、中身を 1 つずつは描いていません（⚙ の「小さい世界」なら、階数ごとの個数を描きます）");
        return;
    }
    let g = Graph { nodes: g.nodes.into_iter().map(|n| Node { inside: true, ..n }).collect(), edges: g.edges };
    let at = layout(&g, g.nodes.last().map_or(1, |n| n.tier + 1), place.frame, false);
    let pick = picked(place.row, at.len());
    put(place, s, &g, &at, pick, digits);
    match rank(&set) {
        Some(r) => s.note(format!("いちばん上がこの集合（階数 {r}）。矢印は ∈（下の集合が、上の集合の元）で、同じ集合は 1 つの点にまとめています")),
        None => s.note("いちばん上がこの集合。矢印は ∈（下のものが、上の集合の元）で、同じものは 1 つの点にまとめています"),
    }
    if let Some(p) = pick {
        told(s, &g, p, digits);
    }
}

/// 冪集合は、開ける大きさなら並べる
fn opened(set: &Set) -> Option<Set> {
    match set {
        Set::Power(b) => b.count().filter(|n| *n <= OPENED as f64).and_then(|_| set.listed().ok()),
        s => Some(s.clone()),
    }
}

/// 括弧の入れ子のままの木の、点の数
fn tree_size(i: &Item, memo: &mut Memo<f64>) -> f64 {
    let Item::Set(Set::List(l)) = i else { return 1.0 };
    if let Some(n) = memo.get(&Rc::as_ptr(l)) {
        return *n;
    }
    let n = 1.0 + l.items.iter().map(|i| tree_size(i, memo)).sum::<f64>();
    memo.insert(Rc::as_ptr(l), n);
    n
}

/// 括弧の入れ子のままの木
fn tree(place: &Place, s: &mut Scene, set: &Set, digits: bool) {
    let big = |s: &mut Scene, n: String| s.note(format!("括弧の入れ子をそのまま木にすると点が {n} 個になるので、描いていません（⚙ の「中身」なら、同じ集合を 1 つの点にまとめます）"));
    let Some(set) = opened(set) else {
        big(s, "多すぎる".into());
        return;
    };
    let root = Item::Set(set);
    let size = tree_size(&root, &mut Memo::new());
    if size > TREE {
        big(s, crate::timing::count_text(size));
        return;
    }
    let mut g = Graph::default();
    let mut across: Vec<f64> = Vec::new();
    let mut leaves = 0.0;
    grow(&root, 0, &mut g, &mut across, &mut leaves);
    let deep = g.nodes.iter().map(|n| n.tier).max().unwrap_or(0);
    let (center, width, tall) = crate::diagram::hasse_room(place.frame);
    let gap = if leaves > 1.0 { (width / (leaves - 1.0)).min(width / 3.0) } else { 0.0 };
    let at: Vec<[f64; 2]> = g
        .nodes
        .iter()
        .zip(&across)
        .map(|(n, x)| [center[0] + (x - (leaves - 1.0) / 2.0) * gap, center[1] + tall / 2.0 - tall * n.tier as f64 / deep.max(1) as f64])
        .collect();
    let pick = picked(place.row, at.len());
    put(place, s, &g, &at, pick, digits);
    s.note(format!("いちばん上がこの集合。括弧の入れ子をそのまま木にしています（点は {} 個。同じ集合も、出てくる所ごとに 1 つ）", crate::timing::count_text(size)));
    if let Some(p) = pick {
        told(s, &g, p, digits);
    }
}

/// 木に `i` を足して、その番号を返す（段は根からの深さ）
fn grow(i: &Item, depth: usize, g: &mut Graph, across: &mut Vec<f64>, leaves: &mut f64) -> usize {
    let own = g.nodes.len();
    g.nodes.push(Node { item: i.clone(), tier: depth, inside: true });
    across.push(0.0);
    let inner: Vec<Item> = if let Item::Set(s) = i { s.items().unwrap_or_default().to_vec() } else { Vec::new() };
    if inner.is_empty() {
        across[own] = *leaves;
        *leaves += 1.0;
        return own;
    }
    let below: Vec<usize> = inner.iter().map(|c| grow(c, depth + 1, g, across, leaves)).collect();
    g.edges.extend(below.iter().map(|c| (*c, own)));
    across[own] = (across[below[0]] + across[below[below.len() - 1]]) / 2.0;
    own
}
