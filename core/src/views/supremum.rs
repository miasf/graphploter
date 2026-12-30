//! 上限・下限の証拠の絵（文書 33 の TS1）。$\sup S$・$\inf S$・$\max S$・$\min S$ の行の ⚙「上限の証拠」で、数直線（横軸）の上に重ねる。
//!
//! - 集合 $S$、上界の側 $[b,\infty)$、幅 ε の帯 $(b-\varepsilon,b]$ と、その中の $S$ の要素・例 1 つ。端 $b$ は、$S$ に入れば ●、入らなければ ○
//! - 上に有界でなければ、試す数 $b$ とそれを超える要素（$b$ をどこに動かしても見つかる）
//! - 下の側（inf・min）は左右を入れ替えた同じ絵
//! - 相手の行の読み方は [`read`]（定義どおりに書いた行も同じ絵）、例の探し方と「どの要素も」の確かめは [`search`]
//! - 注は 3 つに分ける: 上界か（全部の要素について）・今の ε での例（見つかった 1 つ）・どの ε でも見つかるか。確かめられなければ、そう書く
//!
//! ⚙（画面は `SupremumSettings.svelte`）: `supev`（入り切り）・`supeps`（ε）・`supb`（上限が無いときに試す b）

pub(crate) mod ends;
mod read;
mod search;

use crate::relation::judge::Tri;
use crate::relation::order::{self, Extent, Order};
use crate::scene::{InputPoint, Label, Layer, Role, Scene, Write, BREAK, P3};
use crate::views::table::number_text;
use crate::views::{Row, Shaped};
pub(crate) use ends::{beaten, end};
use read::Ask;
use search::{number, Example, Reader};

/// ε の既定（画面の SupremumSettings.svelte と同じ数に）
const EPS: f64 = 0.5;
/// 色の番号: ε の帯・帯の中の要素・上界の側
const BAND: u8 = 1;
const INSIDE: u8 = 2;
const BOUNDS: u8 = 3;
/// 帯の高さの半分（表示範囲の高さに対する割合）
const TALL: f64 = 0.05;
/// 並んだ点の間を、この画素より詰めない（画面は 1000 個から小さい印で描くので、それより少なく）
const APART: f64 = 2.0;
/// 帯の中の点を、端 b からこの画素だけ離す（詰まった点が ○ を隠さないように）
const CLEAR: f64 = 9.0;

/// ⚙「上限の証拠」が入っている行の絵。ほかの行は今までどおり
pub fn row(row: &Row) -> Result<Shaped, String> {
    if !row.settings.on("supev", false) {
        return Ok(Shaped::No);
    }
    if !row.draw {
        return Ok(Shaped::Over(Scene::default()));
    }
    // 読めない集合の誤りは、⚙ を切ったときと同じ文で、今までの道に言わせる
    let Ok(Some(ask)) = read::read(row) else { return Ok(Shaped::No) };
    // いつも、もとの図に重ねる: この機能だけの絵に替えると、⚙ の「線の太さ」などの項目が増減して、押したスイッチが動く
    Ok(Shaped::Over(scene(row, &ask).unwrap_or_else(|why| {
        // 描けない理由は注に書いて、もとの図は残す
        let mut s = Scene::default();
        s.note(format!("上限の証拠: {why}"));
        s
    })))
}

/// 上の側か下の側かで替わる言葉
struct Words {
    /// 上界・下界
    bound: &'static str,
    /// 上限・下限
    least: &'static str,
    /// いちばん小さい・いちばん大きい
    best: &'static str,
    /// 超える・下回る
    past: &'static str,
    /// 最大・最小
    top: &'static str,
    /// b − ε・b + ε
    edge: &'static str,
    /// 上・下
    way: &'static str,
}

const UP: Words = Words { bound: "上界", least: "上限", best: "いちばん小さい", past: "超える", top: "最大", edge: "b − ε", way: "上" };
const DOWN: Words = Words { bound: "下界", least: "下限", best: "いちばん大きい", past: "下回る", top: "最小", edge: "b + ε", way: "下" };

/// 絵の部品（横軸の上の点と、横軸を挟む帯）
struct Board<'a> {
    row: &'a Row<'a>,
    lo: f64,
    hi: f64,
    /// 帯の高さの半分
    tall: f64,
    /// 1 画素の幅
    px: f64,
}

impl Board<'_> {
    fn at(&self, x: f64, y: f64) -> P3 {
        self.row.place(&[x, y, 0.0])
    }

    /// 横軸の [a, b] を挟む帯
    fn strip(&self, s: &mut Scene, a: f64, b: f64, tone: u8, name: &str) {
        let (a, b) = (a.min(b).max(self.lo), a.max(b).min(self.hi));
        if a < b {
            let p = |x, y| self.at(x, y * self.tall);
            let quad = [p(a, -1.0), p(b, -1.0), p(b, 1.0), p(a, -1.0), p(b, 1.0), p(a, 1.0)];
            s.fill(Layer::new(Role::Aux, &quad).tone(tone).named(name));
        }
    }

    /// 縦の目印と札。`up` なら札は帯の上
    fn tick(&self, s: &mut Scene, x: f64, up: bool, tone: u8, text: &str) {
        if !(self.lo..=self.hi).contains(&x) {
            return;
        }
        let y = if up { 1.8 } else { -1.8 } * self.tall;
        s.line(Layer::new(Role::Aux, &[self.at(x, -y.signum() * self.tall), self.at(x, y)]).tone(tone));
        s.labels.push(Label { at: self.at(x, 1.1 * y), text: text.into(), role: Role::Aux });
    }

    fn dots(&self, s: &mut Scene, role: Role, tone: u8, xs: &[f64], name: &str) {
        let mut points: Vec<P3> = Vec::new();
        let mut last = f64::NEG_INFINITY;
        for x in xs.iter().copied().filter(|x| (self.lo..=self.hi).contains(x)) {
            if (x - last).abs() >= APART * self.px {
                points.push(self.at(x, 0.0));
                last = x;
            }
        }
        if points.is_empty() {
            return;
        }
        s.point(Layer::new(role, &points).tone(tone).named(name));
    }

    /// 集合の形（`keep` の範囲だけ）
    fn set(&self, s: &mut Scene, shape: &super::lines::OnLine, keep: (f64, f64), role: Role, tone: u8, name: &str) {
        let (a, b) = (keep.0.max(self.lo), keep.1.min(self.hi));
        let lines: Vec<P3> = shape.spans.iter().map(|(p, q)| (p.max(a), q.min(b))).filter(|(p, q)| p < q).flat_map(|(p, q)| [self.at(p, 0.0), self.at(q, 0.0), BREAK]).collect();
        let named = !lines.is_empty();
        if named {
            s.line(Layer::new(role, &lines).tone(tone).named(name));
        }
        let points: Vec<f64> = shape.points.iter().copied().filter(|v| (a..=b).contains(v)).collect();
        self.dots(s, if role == Role::Aux { Role::Main } else { role }, tone, &points, if named { "" } else { name });
    }
}

fn scene(row: &Row, ask: &Ask) -> Result<Scene, String> {
    if ask.order != (Order::Natural { flip: false }) {
        return Err("実数の ≤ で比べる、数直線の集合で使えます".into());
    }
    let e = order::analyze(&ask.set, &ask.order, row.params, ask.up, None)?;
    if e.dim != 1 {
        return Err("数直線の集合で使えます（平面の集合には、まだ使えません）".into());
    }
    let w = if ask.up { &UP } else { &DOWN };
    let mut s = Scene::default();
    if e.bound.is_empty() {
        s.note(match &e.no_bound {
            Some(_) => format!("S は空集合。どの数も{}なので、{}{}は無い", w.bound, w.best, w.bound),
            None => "調べた範囲に、S の要素が見つかりません".into(),
        });
        return Ok(s);
    }
    let v = row.view;
    let board = Board { row, lo: v[0], hi: v[1], tall: TALL * (v[3] - v[2]), px: super::numbers::pixel(row) };
    let found = Reader::new(row, &ask.set, ask.up);
    let side = if ask.up { 1.0 } else { -1.0 };
    // 途中で止まった値は、上限として使わない
    let sup = limit_of(&e, side);
    let b = match &ask.claimed {
        Some(x) => Some(value(row, x)?),
        None => sup.is_finite().then_some(sup),
    };
    let shape = found.shape(v[0], v[1]);
    // 帯は、集合の線の下に
    let eps = Some(row.settings.number("supeps", EPS)).filter(|e| *e > 0.0).unwrap_or(EPS);
    match b {
        Some(b) => {
            let c = b - side * eps;
            let far = if ask.up { board.hi } else { board.lo };
            if known(&e) && side * (b - sup) >= -1e-12 * (1.0 + b.abs()) {
                board.strip(&mut s, b, far, BOUNDS, &format!("{}の側", w.bound));
            }
            board.strip(&mut s, c, b, BAND, &format!("{} から b まで", w.edge));
            draw_set(&board, &mut s, shape.as_ref());
            if let Some((shape, false)) = &shape {
                let keep = if ask.up { (c.next_up(), f64::INFINITY) } else { (f64::NEG_INFINITY, c.next_down()) };
                let gap = |v: &f64| (v - b).abs() >= CLEAR * board.px;
                let shape = &super::lines::OnLine { points: shape.points.iter().copied().filter(gap).collect(), ..shape.clone() };
                board.set(&mut s, shape, keep, Role::Result, INSIDE, &format!("{} を{} S の要素", w.edge, w.past));
            }
            bounded(&board, &mut s, &found, w, &e, (b, c, eps, side), ask.claimed.is_some());
        }
        None => {
            let usual = nice(v[0] + (v[1] - v[0]) * if ask.up { 0.6 } else { 0.4 });
            let b = row.settings.number("supb", usual);
            draw_set(&board, &mut s, shape.as_ref());
            if let Some((shape, false)) = &shape {
                let keep = if ask.up { (b.next_up(), f64::INFINITY) } else { (f64::NEG_INFINITY, b.next_down()) };
                board.set(&mut s, shape, keep, Role::Result, INSIDE, &format!("b を{} S の要素", w.past));
            }
            endless(&board, &mut s, &found, w, &e, b, side);
        }
    }
    match &shape {
        None => s.note("S の形は、線や点では描けません（要素の例だけを見せています）"),
        Some((_, true)) => s.note("薄い線は、S の要素が詰まっている所（線の上の数がすべて S に入るわけではない）"),
        _ => {}
    }
    Ok(s)
}

fn draw_set(board: &Board, s: &mut Scene, shape: Option<&(super::lines::OnLine, bool)>) {
    if let Some((shape, dense)) = shape {
        board.set(s, shape, (f64::NEG_INFINITY, f64::INFINITY), if *dense { Role::Faint } else { Role::Main }, 0, "S");
        for (role, open) in [(Role::Closed, false), (Role::Open, true)] {
            let ends: Vec<f64> = shape.ends.iter().filter(|e| e.1 == open && !*dense).map(|e| e.0).collect();
            board.dots(s, role, 0, &ends, "");
        }
    }
}

/// 上限が決まっているか
fn known(e: &Extent) -> bool {
    !e.unsure && !e.bound.is_empty()
}

/// 決まった上限（決められなければ、限りが無いのと同じに扱う。文では区別する）
fn limit_of(e: &Extent, side: f64) -> f64 {
    if known(e) { e.bound[0] } else { side * f64::INFINITY }
}

/// 丸めた数でも誤りにならないように、外側へ小数 6 桁に切り上げた数（短い小数・分数なら、そのまま）
fn outside(b: f64, side: f64) -> f64 {
    if format!("{}", b.abs()).len() <= 8 || !number(b).contains('.') { b } else { side * ((side * b * 1e6).ceil() + 1.0) / 1e6 }
}

/// 見つけた要素の印
fn mark(board: &Board, s: &mut Scene, found: &Example, role: Role) {
    board.dots(s, role, 0, &[found.v], &format!("例 {}", found.text));
    if (board.lo..=board.hi).contains(&found.v) {
        s.labels.push(Label { at: board.at(found.v, 0.75 * board.tall), text: "s".into(), role });
    }
}

/// 上限か、書いた b があるとき
fn bounded(board: &Board, s: &mut Scene, found: &Reader, w: &Words, e: &Extent, (b, c, eps, side): (f64, f64, f64, f64), claimed: bool) {
    let sup = limit_of(e, side);
    let near = |x: f64, y: f64| (x - y).abs() <= 1e-9 * (1.0 + x.abs().min(y.abs()));
    // 1. b は上界か（全部の要素について）
    let edge = outside(b, side);
    let over = if claimed && !near(b, sup) { found.example(b, sup, e.attained == Tri::In) } else { None };
    let all = if over.is_some() { Some(false) } else { found.none_beyond(edge) };
    let how = if found.finite() { "すべての要素を比べた" } else { "証明できた" };
    let limit = if side > 0.0 { "以下" } else { "以上" };
    match (&over, all) {
        (Some(x), _) => {
            mark(board, s, x, Role::Warn);
            s.note(format!("b = {} は{}ではない: b を{}要素がある。例: {}", number(b), w.bound, w.past, x.text));
        }
        (None, Some(true)) => s.note(format!("{}: S のどの要素も {} {limit}（{how}）", w.bound, number(edge))),
        _ => s.note(format!("b = {} を{} S の要素は、調べた範囲では見つからない（{}であることの証明ではない）", number(b), w.past, w.bound)),
    }
    // 2. 今の ε での例
    let example = found.example(c, sup, e.attained == Tri::In);
    let at = format!("ε = {} のとき、{} = {} を{}要素", number_text(eps), w.edge, number(c), w.past);
    match &example {
        Some(x) => {
            if over.is_none() {
                mark(board, s, x, Role::Result);
            }
            s.note(format!("{at}の例: {}", x.text));
        }
        None if found.none_beyond(c) == Some(true) => {
            s.note(format!("{at}は無い（{how}）。b より{}{}がある", if side > 0.0 { "小さい" } else { "大きい" }, w.bound));
        }
        None => s.note(format!("{at}は、見つけられませんでした")),
    }
    // 3. どの ε でも（b が、いちばん小さい上界か）
    if over.is_none() {
        let settled = known(e) && sup.is_finite();
        if claimed && settled && !near(b, sup) {
            s.note(format!("b は{}だが、{}ではない（{}は {}）。ε を {} より小さくすると、要素が見つからなくなる", w.bound, w.least, w.least, number(sup), number((b - sup).abs())));
        } else if e.attained == Tri::In && found.belongs(b) != Tri::In {
            s.note(format!("b は S の要素（●）と見ている（数値で調べた答えで、証明ではない）。そうなら、どの ε > 0 でも b 自身が {} を{}", w.edge, w.past));
        } else if e.attained == Tri::In {
            s.note(format!("b は S の要素（●）なので、どの ε > 0 でも b 自身が {} を{}。{}でもある", w.edge, w.past, w.top));
        } else if found.always(b) == Some(true) {
            s.note(format!("どの ε > 0 でも見つかる（証明できた）ので、b は{}{}", w.best, w.bound));
        } else {
            s.note("ほかの ε でも見つかるかは、ε を動かして試せます（例を見せているだけで、証明ではない）");
        }
    }
    // 端の丸と、つかめる点
    match if near(b, sup) { e.attained } else { found.belongs(b) } {
        Tri::In => board.dots(s, Role::Closed, 0, &[b], ""),
        Tri::Out => board.dots(s, Role::Open, 0, &[b], ""),
        Tri::Edge => s.note(format!("b = {} が S に入るかは、判定できません（丸を描いていません）", number(b))),
    }
    board.tick(s, b, true, BOUNDS, "b");
    board.tick(s, c, false, BAND, w.edge);
    // つまむと ε が変わる
    let turn = Write::Slide { key: "supeps".into(), value: eps, slope: [-side, 0.0, 0.0], range: (1e-3 * (board.hi - board.lo), board.hi - board.lo), around: false };
    s.handles.push(InputPoint { at: board.at(c, 0.0), write: [turn, Write::None, Write::None], within: None });
}

/// 上に有界でないか、決められないとき: 試す b と、それを超える要素
fn endless(board: &Board, s: &mut Scene, found: &Reader, w: &Words, e: &Extent, b: f64, side: f64) {
    let example = found.example(b, side * f64::INFINITY, false);
    let text = number(b);
    match &example {
        Some(x) => {
            mark(board, s, x, Role::Result);
            s.note(format!("b = {text} は{}ではない: b を{}要素の例 {}", w.bound, w.past, x.text));
        }
        None => s.note(format!("b = {text} を{}要素の例は、見つけられませんでした", w.past)),
    }
    s.note(if known(e) {
        format!("どの b にも、それを{}要素がある（証明できた）。{}が 1 つも無いので、{}も無い", w.past, w.bound, w.least)
    } else {
        format!("調べた範囲の端まで続くだけで、{}に有界でないとは言えない（見つかった例を見せている）", w.way)
    });
    board.tick(s, b, true, BAND, "b");
    s.handles.push(InputPoint { at: board.at(b, 0.0), write: [Write::Setting("supb".into()), Write::None, Write::None], within: None });
}

/// 書いた b の値
fn value(row: &Row, e: &crate::parser::Expr) -> Result<f64, String> {
    let e = row.expanded(e)?;
    let [e] = e.as_slice() else { return Err("b は、数 1 つにしてください".into()) };
    let p = row.compile(e, &[]).map_err(|_| "b は、数とスライダーだけの式にしてください".to_string())?;
    let mut out = [num_complex::Complex64::new(f64::NAN, 0.0)];
    p.eval_batch(&[], &mut out);
    let v = crate::eval::as_real(out[0]);
    if v.is_finite() { Ok(v) } else { Err("b が、有限の実数になりません".into()) }
}

/// 近い、きりのよい数（有効数字 1 桁）
fn nice(v: f64) -> f64 {
    let v = if v.abs() < 1e-9 { 1.0 } else { v };
    let unit = 10f64.powf(v.abs().log10().floor());
    let r = (v / unit).round();
    if unit >= 1.0 { r * unit } else { r / (1.0 / unit).round() }
}
