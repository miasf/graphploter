//! 集合の集合の図（⚙ で ∈ の図を選んだ行は `universe.rs`）: 要素を点に、包含を下から上への線にしたハッセ図（線は、間にほかの要素の無い組だけ）。
//!
//! - 並べ方は、関係のハッセ図（`diagram.rs`）と同じ枠と並べ替え。行を作ったときの表示範囲の中央に置き、拡大しても動かない（⚙ の値 `box`）
//! - 冪集合は、段（要素の個数）と段の中の番号から位置を直に決め、見えている点だけを描く（もとの集合が 100 個でも、開かずに描ける）。
//!   点が画素より詰まる段は、個数を書いた帯にする
//! - ほかの族は、要素の少ない順に 1 つずつ足して、下にある要素のうち極大のものへ線を引く（時間で区切って続きを足す）

use super::value::{power_text, Item, Set, SHOWN};
use super::{Row, PARTIAL};
use crate::scene::{Label, Layer, Role, Scene, BREAK, P3};

/// 札の 1 文字の幅 [画素]
const LETTER: f64 = 8.0;
/// 点を 1 つずつ描く、いちばん狭い間 [画素]
const NEAREST: f64 = 4.0;

/// 置く枠と、画面の 1 画素の幅
pub(crate) struct Place<'a> {
    pub row: &'a Row<'a>,
    /// [横の最小, 最大, 縦の最小, 最大]
    pub frame: [f64; 4],
    pub px: f64,
}

impl<'a> Place<'a> {
    pub fn new(row: &'a Row<'a>, s: &mut Scene) -> Place<'a> {
        let v = row.view;
        // 3D では、立てた平面（横と縦）に置く。2D の計算する範囲は、画面の 1.5 倍
        let (key, up, shrink) = if row.flat { ("box", 2, 1.5) } else { ("box3", 4, 1.0) };
        let kept: Option<Vec<f64>> = row.settings.text(key).and_then(|t| t.split(',').map(|x| x.trim().parse().ok()).collect());
        let frame = match kept.as_deref() {
            Some(&[a, b, c, d]) if a < b && c < d => [a, b, c, d],
            _ => {
                let around = |lo: f64, hi: f64| [(lo + hi) / 2.0 - (hi - lo) / 2.0 / shrink, (lo + hi) / 2.0 + (hi - lo) / 2.0 / shrink];
                let ([a, b], [c, d]) = (around(v[0], v[1]), around(v[up], v[up + 1]));
                s.keep.push((key.into(), format!("{a},{b},{c},{d}")));
                [a, b, c, d]
            }
        };
        Place { row, frame, px: super::super::numbers::pixel(row) }
    }

    pub fn at(&self, p: [f64; 2]) -> P3 {
        if self.row.flat {
            self.row.place(&[p[0], p[1], 0.0])
        } else {
            self.row.place(&[p[0], (self.row.view[2] + self.row.view[3]) / 2.0, p[1]])
        }
    }

    /// 見えている横の範囲
    fn across(&self) -> (f64, f64) {
        (self.row.view[0], self.row.view[1])
    }
}

/// 種類の文と図
pub(super) fn scene(row: &Row, set: &Set) -> Result<Scene, String> {
    let partial = PARTIAL.with(|p| p.get());
    let mut s = Scene::new(kind(set, partial));
    if !row.draw {
        return Ok(s);
    }
    if partial && set.items().is_some_and(|v| !v.is_empty()) {
        s.note("まだ調べている途中なので、見つかった分だけの図です");
    }
    // ∈ の図（文書 31 の LF7。⚙ で選んだ行だけ）
    if let Some(v) = super::universe::view(row.settings) {
        if super::universe::scene(row, &mut s, set, v)? {
            return Ok(s);
        }
    }
    if super::edges::scene(row, &mut s, set) {
        return Ok(s);
    }
    match set {
        Set::Power(base) if super::open_letters::of(base).is_some() => s.note("この文字の値の行を足すと、要素を並べて図にします"),
        Set::Power(base) if base.count().is_none() => {
            s.note(format!("もとの集合 {} は無限個の要素を持つので、点の図にできません（{{0}} ∈ 𝒫(…) や ⊆ の真偽は調べられます）", base.text()));
        }
        Set::Power(base) => {
            let place = Place::new(row, &mut s);
            let base = base.listed()?;
            if power(&place, &mut s, base.items().unwrap_or_default()) {
                explain(&mut s);
            }
        }
        Set::List(_) => {
            let items = set.items().unwrap_or_default();
            // 数だけの集合は、数直線の点
            let line: Option<Vec<P3>> = items.iter().map(|i| if let Item::Point(p) = i { (p.len() == 1).then(|| row.place(&[p[0].v, 0.0, 0.0])) } else { None }).collect();
            if let Some(v) = line.filter(|v| !v.is_empty()) {
                s.point(Layer::new(Role::Main, &v));
            } else if !items.is_empty() {
                let place = Place::new(row, &mut s);
                family(&place, &mut s, items);
                if items.iter().any(|i| matches!(i, Item::Set(_))) {
                    explain(&mut s);
                }
                if items.iter().any(|i| !matches!(i, Item::Set(_))) && items.iter().all(|i| !matches!(i, Item::Point(_) | Item::Tag(_))) {
                    s.note("組・置換には包含が無いので、並べただけの図です");
                }
                if items.iter().any(|i| matches!(i, Item::Point(_))) && items.iter().any(|i| !matches!(i, Item::Point(_))) {
                    s.note("○ は、集合でない要素（数・点）です");
                }
            }
        }
        Set::Chosen(c) => {
            s.note(format!("要素は、{} の部分集合 {} のうち、次の条件をすべてみたすもの: {}。無限個あるので図にはできません（L ∈ この集まり、の真偽は調べられます）", c.base.text(), c.var, c.conds.iter().map(|c| super::chosen::shown(&c.0)).collect::<Vec<_>>().join("、 ")));
        }
        // 演算の答えが、数の集合になった
        Set::Region(_) => {}
        Set::Numerals(without) => {
            let place = Place::new(row, &mut s);
            family(&place, &mut s, &super::numerals::first(6, without));
            s.note("描いたのは、はじめの 6 つまで。上の段ほど大きい数で、下の段をすべて要素に持ちます");
        }
    }
    Ok(s)
}

fn explain(s: &mut Scene) {
    if !s.lines.is_empty() {
        s.note("線は包含（下の集合が、上の集合に含まれる）。間に別の要素があるものは省いています");
    }
}

fn kind(set: &Set, partial: bool) -> String {
    match set {
        Set::Numerals(_) => format!("フォン・ノイマンの自然数の集合（{}）", set.text()),
        Set::Power(base) => match small(base).items() {
            Some(b) => {
                let n = b.len();
                let first: Vec<String> = first_subsets(b, SHOWN).iter().map(Set::text).collect();
                let more = if n > 3 { ", …" } else { "" };
                let count = if n <= 50 { format!("{} = {} 個", power_text(n), 1u64 << n) } else { format!("{} 個", power_text(n)) };
                format!("冪集合（{count}: {}{more}）", first.join(", "))
            }
            None => match base.base_len() {
                Some(n) => format!("冪集合の冪集合（もとの要素が {} 個）", power_text(n)),
                None => match super::open_letters::of(base) {
                    Some(n) => format!("冪集合 {}（{n} の値が決まっていないので、要素の個数は決められません）", set.text()),
                    None => format!("冪集合 {}（要素は無限個）", set.text()),
                },
            },
        },
        Set::List(_) => {
            let items = set.items().unwrap_or_default();
            if items.is_empty() {
                return if partial { "集合の集合（調べている途中）".into() } else { "空集合".into() };
            }
            if items.iter().all(|i| matches!(i, Item::Tag(_))) {
                return format!("集合 {}（元 {} 個）", set.text(), items.len());
            }
            let shown: Vec<String> = items.iter().take(SHOWN).map(Item::text).collect();
            let more = if items.len() > SHOWN { ", …" } else { "" };
            let far = if partial { "以上（調べている途中）" } else { "" };
            // ⋃𝒜 など、演算の答えが数・点だけの集合
            let what = if items.iter().all(|i| matches!(i, Item::Point(_))) { "有限集合" } else if items.iter().all(|i| matches!(i, Item::Tuple(_))) { "組の集合" } else { "集合の集合" };
            format!("{what}（{} 個{far}: {}{more}）", items.len(), shown.join(", "))
        }
        Set::Chosen(c) => format!("集合の集合（{} の部分集合を、条件で選んだもの）", c.base.text()),
        Set::Region(_) => format!("集合 {}", set.text()),
    }
}

/// 並べられる大きさの冪集合なら、並べたもの
fn small(base: &Set) -> Set {
    base.base_len().filter(|n| *n <= 6).and_then(|_| base.listed().ok()).unwrap_or_else(|| base.clone())
}

/// 部分集合を、要素の少ない順に `n` 個まで
fn first_subsets(b: &[Item], n: usize) -> Vec<Set> {
    let mut out = Vec::new();
    for k in 0..=b.len() {
        let Some(total) = choose(b.len(), k) else { break };
        for r in 0..total {
            if out.len() == n {
                return out;
            }
            out.push(Set::of(unrank(b.len(), k, r).into_iter().map(|i| b[i].clone()).collect()));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 冪集合
// ---------------------------------------------------------------------------

/// n 個から k 個を選ぶ組の数（u128 を超えれば None）
fn choose(n: usize, k: usize) -> Option<u128> {
    let k = k.min(n.checked_sub(k)?);
    (0..k).try_fold(1u128, |c, i| c.checked_mul((n - i) as u128).map(|c| c / (i as u128 + 1)))
}

/// 組の辞書式の順の `r` 番目（0 から）
fn unrank(n: usize, k: usize, mut r: u128) -> Vec<usize> {
    let mut out = Vec::with_capacity(k);
    let mut from = 0;
    for left in (1..=k).rev() {
        while let Some(c) = choose(n - from - 1, left - 1).filter(|c| r >= *c) {
            r -= c;
            from += 1;
        }
        out.push(from);
        from += 1;
    }
    out
}

/// 組（小さい順）の、辞書式の順の番号
fn rank(n: usize, set: &[usize]) -> u128 {
    let mut r = 0;
    let mut from = 0;
    for (i, &v) in set.iter().enumerate() {
        r += (from..v).filter_map(|x| choose(n - x - 1, set.len() - i - 1)).sum::<u128>();
        from = v + 1;
    }
    r
}

/// 冪集合の図。部分集合を 1 つずつ描けたか
fn power(place: &Place, s: &mut Scene, base: &[Item]) -> bool {
    let n = base.len();
    let (center, width, height) = crate::diagram::hasse_room(place.frame);
    let counts: Vec<Option<u128>> = (0..=n).map(|k| choose(n, k)).collect();
    let widest = counts.iter().map(|c| c.map_or(f64::INFINITY, |c| c as f64)).fold(1.0, f64::max);
    let step = if widest > 1.0 { width / (widest - 1.0) } else { 0.0 };
    let y = |k: usize| if n > 0 { center[1] - height / 2.0 + height * k as f64 / n as f64 } else { center[1] };
    let x = |k: usize, r: u128| center[0] + (r as f64 - (counts[k].unwrap_or(1) as f64 - 1.0) / 2.0) * step;
    // 点が詰まりすぎるなら、段ごとの帯
    if widest > 1.0 && step / place.px < NEAREST {
        let mut bars = Vec::new();
        for k in 0..=n {
            let c = counts[k].map_or(f64::INFINITY, |c| c as f64);
            let half = if c.is_finite() && widest.is_finite() { (c - 1.0) / 2.0 * step } else { width / 2.0 * level_share(n, k) };
            // 1 通りの段も、点くらいの長さで見せる
            let half = half.max(2.0 * place.px);
            bars.extend([place.at([center[0] - half, y(k)]), place.at([center[0] + half, y(k)]), BREAK]);
            let gap = if n > 0 { height / n as f64 / place.px } else { f64::INFINITY };
            // 段が詰まれば、札は間引く
            let every = (18.0 / gap).ceil().max(1.0) as usize;
            if k % every == 0 || k == n {
                let text = counts[k].map_or_else(|| format!("{k} 個の部分集合"), |c| format!("{k} 個の部分集合: {} 通り", crate::timing::count_text(c as f64)));
                s.labels.push(Label { at: place.at([center[0] + half, y(k)]), text, role: Role::Aux });
            }
        }
        s.line(Layer::new(Role::Main, &bars));
        s.note("部分集合が多いので、要素の個数ごとの帯で描いています（帯の長さが、その個数の部分集合の数。拡大すると 1 つずつ分かれます）");
        return false;
    }
    let (lo, hi) = place.across();
    let (mut at, mut tags, mut edges) = (Vec::new(), Vec::new(), Vec::new());
    let mut seen: Vec<(usize, u128)> = Vec::new();
    for k in 0..=n {
        let total = counts[k].unwrap_or(1);
        // 見えている番号
        let index = |v: f64| if step > 0.0 { (v - x(k, 0)) / step } else { 0.0 };
        let (from, to) = if step > 0.0 { (index(lo).ceil().max(0.0) as u128, index(hi).floor().max(-1.0)) } else { (0, 0.0) };
        if to < 0.0 {
            continue;
        }
        for r in from..=(to as u128).min(total - 1) {
            seen.push((k, r));
        }
    }
    for &(k, r) in &seen {
        let set = unrank(n, k, r);
        at.push(place.at([x(k, r), y(k)]));
        tags.push(Set::of(set.iter().map(|i| base[*i].clone()).collect()).text());
        // 上への線と、見えていない点からの下の線
        for e in 0..n {
            let mut other = set.clone();
            let next = match set.binary_search(&e) {
                Ok(i) => {
                    other.remove(i);
                    k - 1
                }
                Err(i) => {
                    other.insert(i, e);
                    k + 1
                }
            };
            let q = rank(n, &other);
            if next > k || !(lo..=hi).contains(&x(next, q)) {
                edges.extend([at[at.len() - 1], place.at([x(next, q), y(next)]), BREAK]);
            }
        }
    }
    // 段ごとに、札が隣に当たらなければ書く
    let mut hidden = false;
    for k in 0..=n {
        let of: Vec<usize> = (0..seen.len()).filter(|i| seen[*i].0 == k).collect();
        let longest = of.iter().map(|i| tags[*i].chars().count()).max().unwrap_or(0);
        let fits = of.len() <= 1 || longest as f64 * LETTER + 10.0 <= step / place.px;
        hidden |= !fits;
        for i in of.into_iter().filter(|_| fits) {
            s.labels.push(Label { at: at[i], text: tags[i].clone(), role: Role::Main });
        }
    }
    nodes(s, edges, at, tags, hidden);
    true
}

/// 個数が大きすぎて数えられないときの、段の帯の長さの割合
fn level_share(n: usize, k: usize) -> f64 {
    let d = (k as f64 - n as f64 / 2.0) / (n as f64 / 4.0).sqrt();
    (-d * d / 2.0).exp()
}

/// 線と点の層（点を押すと、要素の名前）
fn nodes(s: &mut Scene, edges: Vec<P3>, at: Vec<P3>, tags: Vec<String>, hidden: bool) {
    if !edges.is_empty() {
        s.line(Layer::new(Role::Aux, &edges));
    }
    if !at.is_empty() {
        s.point(Layer { pieces: (0..at.len() as u32).collect(), tags, ..Layer::new(Role::Main, &at) });
    }
    if hidden {
        s.note("ラベルが重なる所は、名前を省いています（点を押すか、拡大すると表示します）");
    }
}

// ---------------------------------------------------------------------------
// そのほかの族
// ---------------------------------------------------------------------------

/// 包含の線を足していく途中
#[derive(Debug, Clone, Default)]
struct Work {
    added: usize,
    covers: Vec<(usize, usize)>,
    levels: Vec<usize>,
    unsure: usize,
}

/// 要素の、番号の印（全部が並べた集合のとき。速い包含の判定）
fn masks(items: &[Item]) -> Option<Vec<Vec<u64>>> {
    let inner: Vec<Option<&[Item]>> = items.iter().map(|i| if let Item::Set(s) = i { s.items() } else { Some(&[][..]) }).collect();
    let inner: Vec<&[Item]> = inner.into_iter().collect::<Option<_>>()?;
    let Set::List(all) = Set::of(inner.iter().flat_map(|v| v.iter().cloned()).collect()) else { return None };
    let words = all.items.len().div_ceil(64).max(1);
    inner
        .iter()
        .map(|v| {
            let mut m = vec![0u64; words];
            for i in *v {
                let k = all.items.binary_search_by(|x| x.cmp(i)).ok()?;
                m[k / 64] |= 1 << (k % 64);
            }
            Some(m)
        })
        .collect()
}

fn family(place: &Place, s: &mut Scene, items: &[Item]) {
    let n = items.len();
    let masks = masks(items);
    // i ⊆ j か（集合でない要素は、どれとも比べない）
    let inside = |i: usize, j: usize| match (&items[i], &items[j]) {
        (Item::Set(a), Item::Set(b)) => match &masks {
            Some(m) => Some(m[i].iter().zip(&m[j]).all(|(x, y)| x & !y == 0)),
            None => a.within(b),
        },
        _ => Some(false),
    };
    // 並べられない集合（区間など）があれば、下にある要素の少ない順に並べ直す
    let mut order: Vec<usize> = (0..n).collect();
    if masks.is_none() {
        let below: Vec<usize> = (0..n).map(|j| (0..n).filter(|i| *i != j && inside(*i, j) == Some(true)).count()).collect();
        order.sort_by_key(|j| below[*j]);
    }
    let key = place.row.key("set_of_sets");
    let (mut work, paused) = match crate::timing::resume::<Work>(&key) {
        crate::timing::Resumed::Done(w) | crate::timing::Resumed::Paused(w) => (w, true),
        crate::timing::Resumed::Continue(w) => (w.unwrap_or_default(), false),
    };
    let job = crate::timing::job();
    while !paused && work.added < n {
        if work.added % 16 == 15 && job.out_of_time() {
            break;
        }
        let v = order[work.added];
        // 下にある要素のうち極大のもの（大きいほうから見て、もう取ったものに含まれなければ取る）
        let mut covers: Vec<usize> = Vec::new();
        let mut level = 0;
        for k in (0..work.added).rev() {
            let u = order[k];
            match inside(u, v) {
                None => work.unsure += 1,
                Some(true) if !covers.iter().any(|c| inside(u, *c) == Some(true)) => {
                    covers.push(u);
                    level = level.max(work.levels[k] + 1);
                }
                _ => {}
            }
        }
        work.covers.extend(covers.into_iter().map(|u| (u, v)));
        work.levels.push(level);
        work.added += 1;
    }
    let done = work.added == n;
    if !done {
        crate::timing::note_unfinished(&format!("要素 {n} 個のうち {} 個まで描きました", work.added));
    }
    // 足した要素だけを、番号を詰めて並べる
    let mut index = vec![usize::MAX; n];
    order[..work.added].iter().enumerate().for_each(|(k, v)| index[*v] = k);
    let covers: Vec<(usize, usize)> = work.covers.iter().map(|(a, b)| (index[*a], index[*b])).collect();
    let nodes_at = crate::diagram::hasse_places(work.added, &covers, &work.levels, place.frame);
    let at: Vec<P3> = nodes_at.iter().map(|p| place.at(*p)).collect();
    let mut edges = Vec::new();
    for (a, b) in &covers {
        edges.extend([at[*a], at[*b], BREAK]);
    }
    let texts: Vec<String> = order[..work.added].iter().map(|v| items[*v].text()).collect();
    // 段ごとに、隣との間に札が入れば書く
    let mut hidden = false;
    for l in 0..=work.levels.iter().copied().max().unwrap_or(0) {
        let mut of: Vec<usize> = (0..work.added).filter(|k| work.levels[*k] == l).collect();
        of.sort_by(|a, b| nodes_at[*a][0].total_cmp(&nodes_at[*b][0]));
        let gap = of.windows(2).map(|w| nodes_at[w[1]][0] - nodes_at[w[0]][0]).fold(f64::INFINITY, f64::min);
        let longest = of.iter().map(|k| texts[*k].chars().count()).max().unwrap_or(0);
        let fits = longest as f64 * LETTER + 10.0 <= gap / place.px;
        hidden |= !fits;
        for k in of.into_iter().filter(|_| fits) {
            s.labels.push(Label { at: at[k], text: texts[k].clone(), role: Role::Main });
        }
    }
    let set = |k: usize| matches!(items[order[k]], Item::Set(_));
    let pick = |want: bool| -> (Vec<P3>, Vec<String>) { (0..work.added).filter(|k| set(*k) == want).map(|k| (at[k], texts[k].clone())).unzip() };
    let (sets, points) = (pick(true), pick(false));
    nodes(s, edges, sets.0, sets.1, hidden);
    if !points.0.is_empty() {
        s.point(Layer { pieces: (0..points.0.len() as u32).collect(), tags: points.1, ..Layer::new(Role::Open, &points.0) });
    }
    if work.unsure > 0 {
        s.note(format!("包含を数値では決められない組が {} 組あり、線を引いていません", work.unsure));
    }
    crate::timing::save(&key, work, done);
}
