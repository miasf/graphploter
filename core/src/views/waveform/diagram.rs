//! 決定図 $\operatorname{bdd}(f;x,y,z)$（文書 32 の BA9）: 変数を上の段から順に 0・1 で分け、同じ関数になった所を 1 つの節にまとめる。
//!
//! - 上から下へ。丸が節、下の 2 つの四角が 0・1 の箱。実線が「その変数 = 1」、破線が「= 0」（色だけで分けない）。左の字が段の変数
//! - ▶ は段ごとに「分ける」→「同じ関数をまとめる」。$f=(\lnot x\land f|_{x=0})\lor(x\land f|_{x=1})$ を上から 1 段ずつ開いたもの
//! - 順は ⚙ かボタンで替えられる。節の数は、書いた順と今の順を並べて言う（文の行の数は、順によらず同じ。押してもほかの行が動かないように）

use fieldnum::bdd::{build, extremes, layout, Diagram, Layout, Ref};
use fieldnum::cube::bit;

use super::super::walsh::draw::mark;
use super::super::{split_args, split_outside, unwritten, Row, Shaped};
use crate::expand::{screen_name, Expander};
use crate::parser::Expr;
use crate::scene::{Act, Action, Arrow, Frames, Layer, Part, Role, Scene, SurfaceView, Target, Track, BREAK, P3};
use crate::value_logic::table::{self, Table};

/// 段の間隔・節の丸の半径・箱の半分の幅・破線の 1 つの長さ
const FLOOR: f64 = 1.2;
const RADIUS: f64 = 0.2;
const BOX: f64 = 0.2;
const DASH: f64 = 0.16;
/// 丸を描く角の数
const SIDES: usize = 20;
/// 全部の順を調べる変数の数（10 変数で 0.1 秒ほど）
const ORDERS: usize = 10;
/// ▶ のコマに入れる数の合計（これより多ければ、できあがりの図だけ）
const FRAME_NUMBERS: usize = 3_000_000;
/// 札に式を書く、残りの変数の数
const FORMULA: usize = 5;

const SHAPE: &str = "決定図は bdd(f; x, y, z) のように、0・1 の関数と、上の段から使う変数の順を書いてください";

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let Some(first) = args.first() else { return Err(SHAPE.into()) };
    // `f; x, y, z` と `f, x, y, z` のどちらでも。順は組 (x, y, z) でもよい
    let mut names: Vec<String> = Vec::new();
    let head = split_outside(&first.text, ';').ok_or(SHAPE)?;
    let rest = head.iter().skip(1).chain(&args[1..]).map(|a| a.text.as_str());
    for text in rest {
        let inner = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(text);
        names.extend(split_args(inner).ok_or(SHAPE)?.iter().map(|a| unwritten(a.text.trim())));
    }
    let f = crate::parser::parse_with(&head[0].text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let defs = crate::expand::current_defs();
    let mut t = table::of(&mut Expander::new(&defs, row.params), &f)?;
    let own = matches!(f, Expr::Var(_));
    let name = if let Expr::Var(n) = &f { screen_name(n) } else { "この式".into() };
    let list = |v: &[String]| v.iter().map(|v| screen_name(v)).collect::<Vec<_>>().join(", ");
    // 式に出てこない変数は、値の変わらない変数として足す
    for v in names.iter().filter(|v| !own && !t.vars.contains(v)).cloned().collect::<Vec<_>>() {
        if v.is_empty() || !v.chars().all(|c| c.is_alphanumeric() || c == '_') || row.params.contains_key(&v) {
            return Err(SHAPE.into());
        }
        t = Table { vars: t.vars.iter().cloned().chain([v]).collect(), values: t.values.iter().flat_map(|b| [*b; 2]).collect() };
    }
    let mut written = Vec::new();
    for v in &names {
        let Some(k) = t.vars.iter().position(|a| a == v) else {
            return Err(format!("{name} の変数は {} です（{} はありません）", list(&t.vars), screen_name(v)));
        };
        if written.contains(&k) {
            return Err(format!("変数の順に {} が 2 回あります", screen_name(v)));
        }
        written.push(k);
    }
    // 書いていない変数は、後ろに
    let left: Vec<usize> = (0..t.n()).filter(|k| !written.contains(k)).collect();
    written.extend(&left);
    let order = chosen(row, t.n()).unwrap_or_else(|| written.clone());
    let d = build(&t.values, &order);
    let names_of = |o: &[usize]| o.iter().map(|k| screen_name(&t.vars[*k])).collect::<Vec<_>>().join(", ");
    let before = build(&t.values, &written).nodes.len();
    let ends = (t.n() <= ORDERS).then(|| extremes(&t.values));
    // 数のけたをそろえる（順を替えて 14 個が 6 個になっても、文の折り返しが変わらず、下の行が動かないように）
    let digits = ends.as_ref().map_or(before.max(d.nodes.len()), |e| e[1].1).to_string().len();
    let count = |k: usize| padded(k, digits);
    let mut s = Scene::new(format!("{name} の決定図（{} 変数、節 {} 個。0・1 の箱は数えない）", t.n(), count(d.nodes.len())));
    s.note(format!("節の数: 書いた順 ({}) で {} 個 → 今の順 ({}) で {} 個", names_of(&written), count(before), names_of(&order), count(d.nodes.len())));
    if let Some([few, many]) = ends {
        s.note(if few.1 == many.1 {
            format!("変数をどの順にしても {} 個", few.1)
        } else {
            format!("全部の順の中で、いちばん少ないのは ({}) などの {} 個、多いのは ({}) などの {} 個", names_of(&few.0), few.1, names_of(&many.0), many.1)
        });
        if few.1 != many.1 {
            for (label, o) in [("いちばん少ない順にする", &few.0), ("いちばん多い順にする", &many.0)] {
                s.actions.push(Action { label: label.into(), what: Act::Set("bddorder".into(), o.iter().map(|k| k.to_string()).collect::<Vec<_>>().join(" ")) });
            }
        }
    }
    if !left.is_empty() && !names.is_empty() {
        s.note(format!("順に書いていない {} は、後ろに置きました", names_of(&left)));
    }
    // ⚙ に渡す、変数の名前と今の順（番号）・書いた順
    s.surface = Some(SurfaceView {
        names: t.vars.iter().map(|v| screen_name(v)).collect(),
        ranges: written.iter().map(|k| (*k as f64, 0.0)).collect(),
        at: order.iter().map(|k| *k as f64).collect(),
        ..Default::default()
    });
    if row.draw {
        let code = (row.settings.number("bddat", 0.0).max(0.0) as usize).min(t.values.len() - 1);
        Picture { row, t: &t, name, place: layout(&d), d: &d, code }.draw(&mut s);
    }
    Ok(Shaped::Scene(s))
}

/// 数字と同じ幅の空白で、けたをそろえた数
fn padded(k: usize, digits: usize) -> String {
    let text = k.to_string();
    format!("{}{text}", "\u{2007}".repeat(digits.saturating_sub(text.len())))
}

/// ⚙ の順（0〜n−1 の並べ替えでなければ None）
fn chosen(row: &Row, n: usize) -> Option<Vec<usize>> {
    let v: Vec<usize> = row.settings.text("bddorder")?.split_whitespace().map(|k| k.parse().ok()).collect::<Option<_>>()?;
    let mut sorted = v.clone();
    sorted.sort_unstable();
    sorted.iter().copied().eq(0..n).then_some(v)
}

struct Picture<'a> {
    row: &'a Row<'a>,
    t: &'a Table,
    name: String,
    d: &'a Diagram,
    place: Layout,
    code: usize,
}

/// 1 コマの中での、線・丸の置き場所
struct Stage {
    /// 枝の終わりの横の位置（None なら、まだ出していない）
    ends: Vec<[Option<f64>; 2]>,
    /// 出ている節
    nodes: Vec<bool>,
    /// まとめる前の写し（枝の終わりに丸や四角を描く）か
    copies: Vec<[bool; 2]>,
    /// 0・1 の箱が出ているか
    leaves: bool,
}

impl Picture<'_> {
    fn n(&self) -> usize {
        self.t.n()
    }

    fn var(&self, level: usize) -> String {
        screen_name(&self.t.vars[self.d.order[level]])
    }

    /// 段の高さ（真ん中の段が 0 の少し上。段の線が横の軸に重ならないように）
    fn height(&self, level: usize) -> f64 {
        FLOOR * (0.5 * self.n() as f64 - level as f64) + 0.3
    }

    fn at(&self, x: f64, h: f64) -> P3 {
        if self.row.flat { self.row.place(&[x, h, 0.0]) } else { self.row.place(&[x, 0.0, h]) }
    }

    /// 枝の折れ線（横, 高さ）。終わりの横の位置を `end` に替え、丸と箱の中には入らない
    fn route(&self, i: usize, side: usize, end: f64) -> Vec<(f64, f64)> {
        let mut p: Vec<(f64, f64)> = self.place.edges[i][side].iter().map(|(x, l)| (*x, self.height(*l))).collect();
        let last = p.len() - 1;
        p[last].0 = end;
        let cut = |a: (f64, f64), b: (f64, f64), r: f64| {
            let far = (b.0 - a.0).hypot(b.1 - a.1);
            (a.0 + (b.0 - a.0) * r / far, a.1 + (b.1 - a.1) * r / far)
        };
        let (start, stop) = (cut(p[0], p[1], RADIUS), cut(p[last], p[last - 1], RADIUS));
        p[0] = start;
        p[last] = stop;
        // 箱には、上の辺の真ん中から
        if matches!(self.d.nodes[i].to[side], Ref::Leaf(_)) {
            p[last] = (end, self.height(self.n()) + BOX);
        }
        p
    }

    /// 枝の線の点。1 の側は実線、0 の側は破線。点の数は、線の置き場所によらず同じ（▶ で動かすため）
    fn stroke(&self, i: usize, side: usize, route: Option<Vec<(f64, f64)>>, out: &mut Vec<P3>) {
        let hidden = self.at(self.place.nodes[i], self.height(self.d.nodes[i].level));
        for (k, w) in self.place.edges[i][side].windows(2).enumerate() {
            // 破線の数は、できあがりの長さから
            let rise = (w[1].1 - w[0].1) as f64 * FLOOR;
            let count = if side == 1 { 1 } else { (((w[1].0 - w[0].0).hypot(rise) / (2.0 * DASH)).round() as usize).max(2) };
            for j in 0..count {
                match &route {
                    None => out.extend([hidden, hidden, BREAK]),
                    Some(p) => {
                        let on = |s: f64| self.at(p[k].0 + (p[k + 1].0 - p[k].0) * s, p[k].1 + (p[k + 1].1 - p[k].1) * s);
                        // 破線は 線・すき間・線 …（終わりは線）
                        let whole = (2 * count - 1) as f64;
                        out.extend([on(2.0 * j as f64 / whole), on((2.0 * j as f64 + 1.0) / whole), BREAK]);
                    }
                }
            }
        }
    }

    /// 節の丸・箱の四角の周り
    fn ring(&self, x: f64, h: f64, leaf: bool) -> Vec<P3> {
        if leaf {
            return [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)].iter().map(|(a, b)| self.at(x + a * BOX, h + b * BOX)).collect();
        }
        (0..=SIDES)
            .map(|k| {
                let a = k as f64 * std::f64::consts::TAU / SIDES as f64;
                self.at(x + RADIUS * a.cos(), h + RADIUS * a.sin())
            })
            .collect()
    }

    fn center(&self, r: Ref) -> (f64, f64) {
        match r {
            Ref::Leaf(v) => (self.place.leaves[usize::from(v)], self.height(self.n())),
            Ref::Node(i) => (self.place.nodes[i], self.height(self.d.nodes[i].level)),
        }
    }

    fn finished(&self) -> Stage {
        Stage {
            ends: self.d.nodes.iter().map(|n| n.to.map(|r| Some(self.center(r).0))).collect(),
            nodes: vec![true; self.d.nodes.len()],
            copies: vec![[false; 2]; self.d.nodes.len()],
            leaves: true,
        }
    }

    /// 1 コマの点: [実線, 破線, 節の塗り, 節の周り, 写しの周り, 箱の周り]
    fn points(&self, stage: &Stage) -> [Vec<P3>; 6] {
        let mut out: [Vec<P3>; 6] = Default::default();
        for (i, node) in self.d.nodes.iter().enumerate() {
            for side in [0, 1] {
                let end = stage.ends[i][side];
                let layer = 1 - side;
                self.stroke(i, side, end.map(|x| self.route(i, side, x)), &mut out[layer]);
                // まとめる前の写し
                let (x, h) = self.center(node.to[side]);
                let leaf = matches!(node.to[side], Ref::Leaf(_));
                let ring = self.ring(end.unwrap_or(x), h, leaf);
                let shown = stage.copies[i][side];
                out[4].extend(ring.iter().map(|p| if shown { *p } else { ring[0] }));
                out[4].push(BREAK);
            }
            let (x, h) = self.center(Ref::Node(i));
            let ring = self.ring(x, h, false);
            let middle = self.at(x, h);
            let put = |p: P3| if stage.nodes[i] { p } else { middle };
            out[2].extend(ring.windows(2).flat_map(|w| [middle, put(w[0]), put(w[1])]));
            out[3].extend(ring.iter().map(|p| put(*p)));
            out[3].push(BREAK);
        }
        for v in [false, true] {
            let (x, h) = self.center(Ref::Leaf(v));
            let ring = self.ring(x, h, true);
            out[5].extend(ring.iter().map(|p| if stage.leaves { *p } else { ring[0] }));
            out[5].push(BREAK);
        }
        out
    }

    /// 節から下が表す関数の文
    fn formula(&self, i: usize) -> String {
        if self.n() - self.d.nodes[i].level > FORMULA {
            return String::new();
        }
        let (vars, values) = self.d.function(i);
        let t = Table { vars: vars.iter().map(|k| self.t.vars[*k].clone()).collect(), values };
        format!("。ここから下が表す関数は {}", super::super::cube::polynomial(&t))
    }

    fn draw(&self, s: &mut Scene) {
        let n = self.n();
        let done = self.points(&self.finished());
        let nodes = self.d.nodes.len();
        let half = |i: usize, side: usize| {
            let var = self.var(self.d.nodes[i].level);
            let to = match self.d.nodes[i].to[side] {
                Ref::Leaf(v) => format!("値は {}", u8::from(v)),
                Ref::Node(j) => format!("次は {} の段", self.var(self.d.nodes[j].level)),
            };
            format!("{var} = {side} のとき、{to}")
        };
        // 枝 1 本ごとの札
        let [solid, dashed, fill, ring, copy, boxes] = done;
        let mut strokes = [Layer::new(Role::Main, &solid).named("その段の変数 = 1（実線）"), Layer::new(Role::Main, &dashed).named("= 0（破線）")];
        for (layer, side) in [(0, 1), (1, 0)] {
            let mut from = 0;
            for i in 0..nodes {
                strokes[layer].pieces.push(from as u32);
                strokes[layer].tags.push(half(i, side));
                let mut one = Vec::new();
                self.stroke(i, side, None, &mut one);
                from += one.len();
            }
        }
        let mut targets = Vec::new();
        for l in strokes {
            targets.push(Target::Lines(s.line(l)));
        }
        let mut body = Layer::new(Role::Main, &fill);
        body.pieces = (0..nodes as u32).map(|k| k * 3 * SIDES as u32).collect();
        body.tags = (0..nodes).map(|i| format!("{} で分ける節{}", self.var(self.d.nodes[i].level), self.formula(i))).collect();
        targets.push(Target::Fills(s.fill(body)));
        targets.push(Target::Lines(s.line(Layer::new(Role::Main, &ring))));
        targets.push(Target::Lines(s.line(Layer::new(Role::Aux, &copy))));
        targets.push(Target::Lines(s.line(Layer::new(Role::Main, &boxes))));
        self.words(s);
        let path = self.path(s);
        self.play(s, &targets, path);
        let wide = self.place.edges.iter().flatten().flatten().map(|p| p.0.abs()).chain(self.place.leaves.map(f64::abs)).fold(0.0, f64::max);
        let half = 0.6 * (FLOOR * n as f64 + 1.0).max(2.0 * wide + 2.0);
        s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([-0.3, 0.0, 0.0, half]) });
    }

    /// 段の変数の名前（左）と、箱の 0・1
    fn words(&self, s: &mut Scene) {
        let left = self.place.edges.iter().flatten().flatten().map(|p| p.0).chain(self.place.leaves).fold(0.0, f64::min) - 0.75;
        let mut centered = |at: P3, text: String| {
            // 見えないほど短い矢印の先に付けると、字が真ん中でそろう
            let mut from = at;
            from[0] += 1e-4;
            s.arrows.push(Arrow { role: Role::Aux, tone: 0, from, to: at, tag: text });
        };
        for l in 0..self.n() {
            centered(self.at(left, self.height(l)), self.var(l));
        }
        let guides: Vec<P3> = (0..self.n()).flat_map(|l| [self.at(left + 0.15, self.height(l)), self.at(-left - 0.4, self.height(l)), BREAK]).collect();
        if !guides.is_empty() {
            s.line(Layer::new(Role::Faint, &guides));
        }
        for v in [false, true] {
            let (x, h) = self.center(Ref::Leaf(v));
            mark(self.row, s, self.at(x, h - BOX), false, u8::from(v).to_string());
        }
    }

    /// 選んだ割り当ての道（線の層の番号）
    fn path(&self, s: &mut Scene) -> usize {
        let (steps, value) = self.d.path(self.code);
        let mut line = Vec::new();
        for (i, one) in &steps {
            let side = usize::from(*one);
            self.stroke(*i, side, Some(self.route(*i, side, self.center(self.d.nodes[*i].to[side]).0)), &mut line);
        }
        let ring = self.ring(self.place.leaves[usize::from(value)], self.height(self.n()), true);
        line.extend(ring);
        let bits: Vec<&str> = (0..self.n()).map(|k| if self.code & bit(self.n(), k) != 0 { "1" } else { "0" }).collect();
        // 道の長さは順で変わるので、文には個数だけを書く（道の中身は、線の札）
        let way: Vec<String> = steps.iter().map(|(i, one)| format!("{} = {}", self.var(self.d.nodes[*i].level), u8::from(*one))).collect();
        let names = self.t.vars.iter().map(|v| screen_name(v)).collect::<Vec<_>>().join(", ");
        s.note(format!("光る道: ({names}) = ({}) のとき、見る変数は {} 個で、値は {}", bits.join(", "), padded(steps.len(), self.n().to_string().len()), u8::from(value)));
        let mut layer = Layer::new(Role::Result, &line).named("選んだ割り当ての道");
        layer.pieces = vec![0];
        layer.tags = vec![format!("{} → 値は {}", if way.is_empty() { "どの変数も見ない".into() } else { way.join(" → ") }, u8::from(value))];
        s.line(layer)
    }

    /// ▶: 段ごとに、分ける → まとめる
    fn play(&self, s: &mut Scene, targets: &[Target], path: usize) {
        let (n, nodes) = (self.n(), self.d.nodes.len());
        if nodes == 0 {
            return;
        }
        let level = |r: Ref| if let Ref::Node(i) = r { self.d.nodes[i].level } else { n };
        // 段ごとの、着く枝
        let mut coming: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n + 1];
        for (i, node) in self.d.nodes.iter().enumerate() {
            node.to.iter().enumerate().for_each(|(side, r)| coming[level(*r)].push((i, side)));
        }
        let mut stage = Stage { ends: vec![[None; 2]; nodes], nodes: vec![false; nodes], copies: vec![[false; 2]; nodes], leaves: false };
        let mut data: Vec<Vec<f64>> = vec![Vec::new(); 6];
        let mut texts = Vec::new();
        let mut put = |stage: &Stage, text: String| {
            self.points(stage).iter().zip(data.iter_mut()).for_each(|(p, d)| d.extend(p.iter().flatten()));
            texts.push(text);
        };
        let one: usize = self.points(&stage).iter().map(|p| 3 * p.len()).sum();
        if one * (2 * n + 2) > FRAME_NUMBERS {
            s.note("節が多いので、▶ は出さずに、できあがりの図だけを描いています");
            return;
        }
        let mut skipped: Vec<String> = Vec::new();
        for (l, coming) in coming.iter().enumerate() {
            let here: Vec<usize> = (0..nodes).filter(|i| self.d.nodes[*i].level == l).collect();
            if l < n && here.is_empty() {
                skipped.push(self.var(l));
                continue;
            }
            let before = if skipped.is_empty() { String::new() } else { format!("{} には、どの節もよらない。", skipped.join(", ")) };
            skipped.clear();
            if coming.is_empty() {
                // 始めの節
                here.iter().for_each(|i| stage.nodes[*i] = true);
                put(&stage, format!("{before}始めは {} の節 1 つ。ここから {1} = 0（破線）と {1} = 1（実線）に分ける", self.name, self.var(l)));
                continue;
            }
            // 同じ行き先に着く枝を、少しずつ横にずらした写し
            let mut to: Vec<Ref> = coming.iter().map(|(i, side)| self.d.nodes[*i].to[*side]).collect();
            to.sort_unstable();
            to.dedup();
            let (from, kinds) = (coming.len(), to.len());
            for r in to {
                let mut same: Vec<(usize, usize)> = coming.iter().filter(|(i, side)| self.d.nodes[*i].to[*side] == r).copied().collect();
                let start = |(i, side): (usize, usize)| {
                    let p = &self.place.edges[i][side];
                    p[p.len() - 2].0
                };
                same.sort_by(|a, b| start(*a).total_cmp(&start(*b)));
                let gap = (0.7 / same.len() as f64).min(0.3);
                for (k, e) in same.iter().enumerate() {
                    stage.ends[e.0][e.1] = Some(self.center(r).0 + gap * (k as f64 - 0.5 * (same.len() as f64 - 1.0)));
                    stage.copies[e.0][e.1] = true;
                }
            }
            let what = if l < n { format!("{} の段", self.var(l)) } else { "値の段".into() };
            if from > kinds {
                put(&stage, format!("{before}{what}: 分けた先が {from} 個"));
            }
            for (i, side) in coming {
                stage.ends[*i][*side] = Some(self.center(self.d.nodes[*i].to[*side]).0);
                stage.copies[*i][*side] = false;
            }
            here.iter().for_each(|i| stage.nodes[*i] = true);
            stage.leaves |= l == n;
            let text = if from > kinds { format!("{what}: 同じ関数をまとめて {from} 個 → {kinds} 個") } else { format!("{before}{what}: {kinds} 個（同じ関数は無い）") };
            put(&stage, if l == n { format!("{text}。節は全部で {nodes} 個") } else { text });
        }
        let count = texts.len();
        let mut tracks: Vec<Track> = targets.iter().zip(data).map(|(t, data)| Track { target: *t, part: Part::All, data }).collect();
        let all = s.lines[path].len() as f64;
        tracks.push(Track { target: Target::Lines(path), part: Part::Shown, data: (0..count).flat_map(|c| [0.0, if c + 1 == count { all } else { 0.0 }]).collect() });
        s.frames = Some(Frames { name: "段".into(), times: (0..count).map(|k| k as f64).collect(), at: count - 1, tracks, texts });
    }
}
