//! 構造の図: 演算の表（色のマス目）・ケイリーの図・関係の矢印と段・集合の族の囲み。
//!
//! - 壊れた法則は、最初の 1 つの反例の升・矢印を光らせる（どの法則かは注に書く）
//! - 表は左上の角が原点、矢印の図は原点が中心（元の数のスライダーを動かしても、中心が動かない）
//! - ▶ は、単位元から生成元を順に掛けて、もとに戻るまでの道

use super::laws::{unit, Found};
use super::short::order;
use super::text;
use crate::algebra::eval::{Opened, NO_VALUE};
use crate::exact::num::Rat;
use crate::scene::{Arrow, Frames, Label, Layer, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::views::table::{board, Color, Paint, Place};
use crate::views::Row;

type P = [f64; 2];

fn p3(p: P) -> P3 {
    [p[0], p[1], 0.0]
}

/// 名前の付いた点と矢印の図
pub(crate) struct Graph {
    pub at: Vec<P>,
    names: Vec<String>,
    /// 点の色の番号
    pub tones: Vec<u8>,
    /// 名前を出す向き
    out: Vec<P>,
    /// 隣の点との間の長さ
    gap: f64,
}

impl Graph {
    /// 円の上に、`order` の順で上から時計回り
    pub fn circle(order: &[usize], names: &[String]) -> Graph {
        let n = names.len();
        let r = (n as f64 * 0.24).max(1.8);
        let mut g = Graph { at: vec![[0.0; 2]; n], names: names.to_vec(), tones: vec![0; n], out: vec![[0.0, 1.0]; n], gap: 1.0 };
        for (k, a) in order.iter().enumerate() {
            let t = std::f64::consts::FRAC_PI_2 - std::f64::consts::TAU * k as f64 / n as f64;
            g.out[*a] = [t.cos(), t.sin()];
            g.at[*a] = [r * t.cos(), r * t.sin()];
        }
        g.gap = if n < 2 { 1.5 } else { (2.0 * r * (std::f64::consts::PI / n as f64).sin()).min(1.6) };
        g
    }

    /// 段に並べる（下から上へ。段は、下にある元の最も長い列の長さ）
    pub fn levels(names: &[String], le: &dyn Fn(usize, usize) -> bool) -> Graph {
        let n = names.len();
        let mut g = Graph::circle(&(0..n).collect::<Vec<_>>(), names);
        let mut level = vec![0usize; n];
        // 下にある元の数の順に見れば、下の元の段は決まっている
        let mut by: Vec<usize> = (0..n).collect();
        let below = |a: usize| (0..n).filter(|&b| b != a && le(b, a)).count();
        by.sort_by_key(|&a| below(a));
        for (k, &a) in by.iter().enumerate() {
            level[a] = by[..k].iter().filter(|&&b| le(b, a)).map(|&b| level[b] + 1).max().unwrap_or(0);
        }
        let top = level.iter().max().copied().unwrap_or(0);
        g.gap = 1.2;
        for l in 0..=top {
            let row: Vec<usize> = (0..n).filter(|&a| level[a] == l).collect();
            for (k, &a) in row.iter().enumerate() {
                g.at[a] = [(k as f64 - (row.len() as f64 - 1.0) / 2.0) * 1.5, (l as f64 - top as f64 / 2.0) * 1.3];
                g.out[a] = [0.8, -0.6];
            }
        }
        g
    }

    /// 矢印 a → b（自分へは小さな輪）。`lit`: 光らせる、`both`: 逆向きもある（少し右へずらす）
    pub fn arrow(&self, s: &mut Scene, a: usize, b: usize, tone: u8, lit: bool, both: bool) {
        let role = if lit { Role::Warn } else { Role::Main };
        if a == b {
            let r = 0.1 * self.gap;
            let c = [self.at[a][0] + self.out[a][0] * r * 1.9, self.at[a][1] + self.out[a][1] * r * 1.9];
            let ring: Vec<P3> = (0..=24).map(|k| std::f64::consts::TAU * f64::from(k) / 24.0).map(|t| [c[0] + r * t.cos(), c[1] + r * t.sin(), 0.0]).collect();
            s.line(Layer::new(role, &ring).tone(tone));
            return;
        }
        let Some((p, q)) = self.between(a, b, if both { 0.06 * self.gap } else { 0.0 }) else { return };
        s.arrows.push(Arrow { role, tone, from: p3(p), to: p3(q), tag: String::new() });
    }

    /// 両向きの組の線（矢じりなし）
    pub fn link(&self, s: &mut Scene, a: usize, b: usize) {
        if let Some((p, q)) = self.between(a, b, 0.0) {
            s.line(Layer::new(Role::Main, &[p3(p), p3(q)]));
        }
    }

    /// 2 点の間の線の両端（点から少し離す。右へ `side` だけずらす）
    fn between(&self, a: usize, b: usize, side: f64) -> Option<(P, P)> {
        let (p, q) = (self.at[a], self.at[b]);
        let v = [q[0] - p[0], q[1] - p[1]];
        let l = v[0].hypot(v[1]);
        if l < 1e-9 {
            return None;
        }
        let u = [v[0] / l, v[1] / l];
        let cut = (0.14 * self.gap).min(0.2 * l);
        let at = |o: P, s: f64| [o[0] + u[0] * s + u[1] * side, o[1] + u[1] * s - u[0] * side];
        Some((at(p, cut), at(q, -cut)))
    }

    /// 足りない矢印（破線）
    pub fn missing(&self, s: &mut Scene, a: usize, b: usize) {
        if a == b {
            let r = 0.1 * self.gap;
            let c = [self.at[a][0] + self.out[a][0] * r * 1.9, self.at[a][1] + self.out[a][1] * r * 1.9];
            let ring: Vec<P> = (0..=24).map(|k| std::f64::consts::TAU * f64::from(k) / 24.0).map(|t| [c[0] + r * t.cos(), c[1] + r * t.sin()]).collect();
            s.line(Layer::new(Role::Warn, &dashed(&ring, 0.05 * self.gap)));
        } else if let Some((p, q)) = self.between(a, b, 0.0) {
            s.line(Layer::new(Role::Warn, &dashed(&[p, q], 0.1 * self.gap)));
        }
    }

    /// 段の図の線（間に別の元があるものは省く）
    pub fn covers(&self, s: &mut Scene, le: &dyn Fn(usize, usize) -> bool) {
        let n = self.at.len();
        let mut line: Vec<P3> = Vec::new();
        for a in 0..n {
            for b in 0..n {
                if a != b && le(a, b) && !(0..n).any(|c| c != a && c != b && le(a, c) && le(c, b)) {
                    line.extend([p3(self.at[a]), p3(self.at[b]), BREAK]);
                }
            }
        }
        if !line.is_empty() {
            s.line(Layer::new(Role::Main, &line));
        }
    }

    /// 点と名前
    pub fn nodes(&self, s: &mut Scene) {
        let mut tones: Vec<u8> = self.tones.clone();
        tones.sort_unstable();
        tones.dedup();
        for t in tones {
            let v: Vec<P3> = (0..self.at.len()).filter(|a| self.tones[*a] == t).map(|a| p3(self.at[a])).collect();
            s.point(Layer::new(Role::Main, &v).tone(t));
        }
        for (a, name) in self.names.iter().enumerate() {
            let far = 0.42 * self.gap.max(0.75);
            s.labels.push(Label { at: p3([self.at[a][0] + self.out[a][0] * far, self.at[a][1] + self.out[a][1] * far]), text: name.clone(), role: Role::Main });
        }
    }
}

/// 折れ線を破線に
pub(crate) fn dashed(points: &[P], step: f64) -> Vec<P3> {
    let mut out = Vec::new();
    let mut walked = 0.0;
    for w in points.windows(2) {
        let l = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        let k = (l / (step / 4.0)).ceil().max(1.0) as usize;
        for j in 0..k {
            let at = |t: f64| p3([w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t]);
            if ((walked / step) as i64) % 2 == 0 {
                out.extend([at(j as f64 / k as f64), at((j + 1) as f64 / k as f64), BREAK]);
            }
            walked += l / k as f64;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// マス目
// ---------------------------------------------------------------------------

/// 名前の見出しつきの表。`cells`: 升の色の番号と字（上の行から）
fn grid(s: &mut Scene, names: &[String], corner: &str, values: &[f64], texts: &[String], paint: &Paint, legend: Vec<String>) {
    let n = names.len();
    let place = Place { corner: [0.5, 0.5 - n as f64], ..Place::matrix([0, 0], n, n) };
    let order: Vec<usize> = (0..n).rev().flat_map(|i| (0..n).map(move |j| i * n + j)).collect();
    let v: Vec<f64> = order.iter().map(|k| values[*k]).collect();
    let t: Vec<String> = order.iter().map(|k| texts[*k].clone()).collect();
    let mut b = board(&v, &place, paint, t, true);
    if !legend.is_empty() {
        b.raster.labels = legend;
    }
    b.index = None;
    s.cells = Some(b);
    let head = |at, text: &String| Label { at, text: text.clone(), role: Role::Aux };
    let step = n.div_ceil(40);
    s.labels.extend(names.iter().enumerate().step_by(step).map(|(k, t)| head([-0.5, -0.5 - k as f64, 0.0], t)));
    s.labels.extend(names.iter().enumerate().step_by(step).map(|(k, t)| head([k as f64 + 0.5, 0.5, 0.0], t)));
    s.labels.push(Label { at: [-0.5, 0.5, 0.0], text: corner.into(), role: Role::Main });
}

/// 反例の升を囲む
fn marked(s: &mut Scene, marks: &[[u32; 2]]) {
    if marks.is_empty() {
        return;
    }
    let mut line: Vec<P3> = Vec::new();
    for [i, j] in marks {
        let (x, y) = (f64::from(*j), -f64::from(*i));
        let e = 0.06;
        line.extend([[x + e, y - e], [x + 1.0 - e, y - e], [x + 1.0 - e, y - 1.0 + e], [x + e, y - 1.0 + e], [x + e, y - e]].map(p3));
        line.push(BREAK);
    }
    s.line(Layer::new(Role::Warn, &line));
}

/// 元の番号だけの小さい表（公理の反例。`structure::theory`）
pub(crate) fn small_table(s: &mut Scene, names: &[String], sign: &str, cells: &[u8], marks: &[[u32; 2]]) {
    let values: Vec<f64> = cells.iter().map(|v| f64::from(*v)).collect();
    let texts: Vec<String> = cells.iter().map(|v| names[*v as usize].clone()).collect();
    let paint = Paint::new(values.iter().copied(), Color::Class);
    let legend = if let Paint::Class(seen) = &paint { seen.iter().map(|v| names[*v as usize].clone()).collect() } else { Vec::new() };
    grid(s, names, sign, &values, &texts, &paint, legend);
    marked(s, marks);
}

/// 升の字を並べた表（同じ字は同じ色。積の値が元 1 つとは限らない表。`crate::products`）
pub(crate) fn worded_table(s: &mut Scene, names: &[String], texts: &[String], marks: &[[u32; 2]]) {
    let mut seen: Vec<&String> = Vec::new();
    let values: Vec<f64> = texts
        .iter()
        .map(|t| {
            let k = seen.iter().position(|x| *x == t).unwrap_or_else(|| {
                seen.push(t);
                seen.len() - 1
            });
            k as f64
        })
        .collect();
    let paint = Paint::new(values.iter().copied(), Color::Class);
    let legend = seen.into_iter().cloned().collect();
    grid(s, names, "×", &values, texts, &paint, legend);
    marked(s, marks);
}

/// 演算の表か、ケイリーの図
pub(crate) fn operations(row: &Row, s: &mut Scene, o: &Opened, signs: &[char], found: &[Found]) {
    let broken = found.iter().find(|f| f.out.fails() && !f.name.ends_with("交換")).or_else(|| found.iter().find(|f| f.out.fails()));
    let broken = broken.filter(|f| !f.marks.is_empty());
    let t = match row.settings.text("draw") {
        Some("times" | "or") if o.tables.len() > 1 => 1,
        Some("plus") => 0,
        // 何も選んでいなければ、壊れた法則の演算の表
        Some("graph") => 0,
        _ => broken.map_or(0, |f| f.table),
    };
    if row.settings.text("draw") == Some("graph") {
        match cayley(row, s, o, signs[0]) {
            Ok(()) => return,
            Err(why) => s.note(format!("矢印の図は描けません: {why}")),
        }
    }
    let n = o.n;
    let names: Vec<String> = (0..n).map(|a| o.a.text(a as u32)).collect();
    // 台の外の値は、どれも 1 つの色
    let values: Vec<f64> = o.tables[t].iter().map(|v| if *v == NO_VALUE { f64::NAN } else { f64::from((*v).min(n as u32)) }).collect();
    let texts: Vec<String> = o.tables[t].iter().map(|v| text(o, *v)).collect();
    let paint = Paint::new(values.iter().copied(), Color::Class);
    let legend = if let Paint::Class(seen) = &paint { seen.iter().map(|v| names.get(*v as usize).cloned().unwrap_or_else(|| "台の外".into())).collect() } else { Vec::new() };
    grid(s, &names, &signs[t].to_string(), &values, &texts, &paint, legend);
    s.note(format!("図は a {} b の表（a は左の見出し、b は上の見出し）。同じ色は同じ元", signs[t]));
    if let Some(f) = broken.filter(|f| f.table == t) {
        marked(s, &f.marks);
        s.note(format!("囲んだ升は「{}」の反例", f.name));
    }
    moved(row, s, o, t, signs[t], &names);
}

/// 押した升の書き込み先（⚙ の鍵。升の座標）
const TAPPED: [&str; 2] = ["opx", "opy"];

/// 表の押した行の元 a を左から掛けたときの、元の動き b → a ⋆ b（表の右に。押す前は、押せることだけを書く）
fn moved(row: &Row, s: &mut Scene, o: &Opened, t: usize, sign: char, names: &[String]) {
    let n = o.n;
    if n > 40 {
        return;
    }
    s.cell_style.pick = Some(TAPPED.map(String::from));
    let y = row.settings.text(TAPPED[1]).and_then(|t| t.trim().parse::<f64>().ok());
    let Some(a) = y.map(|y| (-y).floor()).filter(|a| *a >= 0.0 && *a < n as f64).map(|a| a as usize) else {
        s.note(format!("表の升を押すと、その行の元 a の動き b → a {sign} b を、表の右に矢印で出します"));
        return;
    };
    let mut g = Graph::circle(&(0..n).collect::<Vec<_>>(), names);
    let r = g.at.iter().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max);
    let far = 0.42 * g.gap.max(0.75);
    let center = [n as f64 + r + far + 0.35, -(n as f64) / 2.0];
    g.at.iter_mut().for_each(|p| *p = [p[0] + center[0], p[1] + center[1]]);
    let to = |b: usize| o.tables[t][a * n + b] as usize;
    for b in 0..n {
        if to(b) < n {
            g.arrow(s, b, to(b), 1, false, to(b) != b && to(to(b)) == b);
        }
    }
    g.nodes(s);
    let (top, wide) = (-(a as f64), n as f64);
    s.line(Layer::new(Role::Result, &[[0.0, top, 0.0], [wide, top, 0.0], [wide, top - 1.0, 0.0], [0.0, top - 1.0, 0.0], [0.0, top, 0.0]]));
    let once = (0..n).all(|c| (0..n).filter(|b| to(*b) == c).count() == 1);
    // 押す前の注と同じくらいの長さに（押したときに、下の行が動かないように）
    let how = if once { "どの元にも 1 本ずつ入る（並べ替え）" } else { "入らない元がある（並べ替えではない）" };
    s.note(format!("右は a = {} の動き b → {} {sign} b。矢印は{how}", names[a], names[a]));
}

/// 距離の表
pub(crate) fn distance_table(s: &mut Scene, names: &[String], values: &[f64], texts: &[String], broken: Option<&Found>) {
    let paint = Paint::new(values.iter().copied(), Color::Value);
    grid(s, names, "d", values, texts, &paint, Vec::new());
    s.note("図は d(p, q) の表（p は左の見出し、q は上の見出し）");
    if let Some(f) = broken.filter(|f| !f.marks.is_empty()) {
        marked(s, &f.marks);
        s.note(format!("囲んだ升は「{}」の反例", f.name));
    }
}

/// 関係の表
pub(crate) fn truth_table(s: &mut Scene, names: &[String], cells: &[Option<bool>], sign: &str, broken: Option<&Found>) {
    let values: Vec<f64> = cells.iter().map(|c| c.map_or(f64::NAN, |b| f64::from(u8::from(b)))).collect();
    let texts: Vec<String> = cells.iter().map(|c| if *c == Some(true) { "○".into() } else { "·".into() }).collect();
    let paint = Paint::Class(vec![0.0, 1.0]);
    grid(s, names, sign, &values, &texts, &paint, vec!["でない".into(), "成り立つ".into()]);
    s.note(format!("図は a {sign} b の表（a は左の見出し、b は上の見出し）。○ が成り立つ組"));
    if let Some(f) = broken.filter(|f| !f.marks.is_empty()) {
        marked(s, &f.marks);
        s.note(format!("囲んだ升は「{}」の反例", f.name));
    }
}

// ---------------------------------------------------------------------------
// ケイリーの図
// ---------------------------------------------------------------------------

/// ⚙ の生成元「1, 3」（空なら、少ない数で全部の元を作るもの）
fn generators(row: &Row, o: &Opened, e: u32) -> Result<Vec<u32>, String> {
    let written = row.settings.text("gens").map(str::trim).filter(|t| !t.is_empty());
    if let Some(t) = written {
        let items = crate::views::split_args(t).ok_or("生成元の書き方を読めません")?;
        let mut out = Vec::new();
        for i in items {
            let t = i.text.replace('{', "⦃").replace('}', "⦄");
            let a = o.a.element(&t, row.params).filter(|a| (*a as usize) < o.n).ok_or_else(|| format!("生成元 {} は、台の元ではありません", i.text))?;
            if !out.contains(&a) {
                out.push(a);
            }
        }
        return Ok(out);
    }
    let n = o.n as u32;
    // 位数の大きい元から、まだ作れない元を足していく
    let mut by: Vec<u32> = (0..n).filter(|a| *a != e).collect();
    by.sort_by_key(|&a| std::cmp::Reverse(order(o, 0, e, a).unwrap_or(0)));
    let mut out: Vec<u32> = Vec::new();
    let mut made = reached(o, e, &out);
    for a in by {
        if made.len() == o.n || out.len() == 4 {
            break;
        }
        if !made.contains(&a) {
            out.push(a);
            made = reached(o, e, &out);
        }
    }
    Ok(out)
}

/// 単位元から、生成元を右から掛けて行ける元
fn reached(o: &Opened, e: u32, gens: &[u32]) -> Vec<u32> {
    let mut out = vec![e];
    let mut k = 0;
    while k < out.len() {
        for g in gens {
            let v = o.tables[0][out[k] as usize * o.n + *g as usize];
            if (v as usize) < o.n && !out.contains(&v) {
                out.push(v);
            }
        }
        k += 1;
    }
    out
}

/// 1 つ目の生成元の輪を、大きさの違う円に重ねて並べる（輪の長さがそろうときだけ。ほかは 1 つの円）
fn rings(o: &Opened, e: u32, gens: &[u32], names: &[String]) -> Graph {
    let n = o.n;
    let step = |a: u32, g: u32| Some(o.tables[0][a as usize * n + g as usize]).filter(|v| (*v as usize) < n);
    // 数の元は台の順（時計の文字盤。生成元を変えても点が動かない）、組や札は単位元から行ける順
    let numbers = o.a.elems[..n].iter().all(|x| matches!(x, crate::algebra::Elem::Num(_)));
    let one = || Graph::circle(&(if numbers { Vec::new() } else { reached(o, e, gens) }).into_iter().map(|a| a as usize).chain(0..n).fold(Vec::new(), |mut v, a| {
        if !v.contains(&a) {
            v.push(a);
        }
        v
    }), names);
    if numbers {
        return one();
    }
    let Some((&g, more)) = gens.split_first() else { return one() };
    let cycle = |from: u32| {
        let mut v = vec![from];
        while let Some(x) = step(v[v.len() - 1], g).filter(|x| !v.contains(x)) {
            v.push(x);
        }
        (step(v[v.len() - 1], g) == Some(from)).then_some(v)
    };
    let Some(first) = cycle(e) else { return one() };
    let size = first.len();
    if more.is_empty() || size < 3 || n % size != 0 || n / size > 4 {
        return one();
    }
    // 前の輪の元に、ほかの生成元を 1 つ掛けた元を、同じ向きに置く
    let mut all: Vec<Vec<u32>> = vec![first];
    while all.len() < n / size {
        let next = all.iter().rev().find_map(|ring| more.iter().find_map(|h| {
            let v: Vec<u32> = ring.iter().map(|a| step(*a, *h)).collect::<Option<_>>()?;
            let fresh = v.iter().enumerate().all(|(k, a)| !v[..k].contains(a) && !all.iter().any(|r| r.contains(a)));
            fresh.then_some(v)
        }));
        let Some(v) = next else { return one() };
        all.push(v);
    }
    let mut out = Graph::circle(&(0..n).collect::<Vec<_>>(), names);
    let inner = (size as f64 * 0.3).max(1.5);
    for (k, ring) in all.iter().rev().enumerate() {
        let r = inner + 1.1 * k as f64;
        for (j, a) in ring.iter().enumerate() {
            let t = std::f64::consts::FRAC_PI_2 - std::f64::consts::TAU * j as f64 / size as f64;
            out.at[*a as usize] = [r * t.cos(), r * t.sin()];
            // 名前は、いちばん内側の輪なら中へ、いちばん外なら外へ、間の輪は輪をつなぐ線に重ならない斜めに
            let (t, far) = if k == 0 { (t, -1.1) } else if k + 1 == all.len() { (t, 1.0) } else { (t + 0.9, 1.1) };
            out.out[*a as usize] = [far * t.cos(), far * t.sin()];
        }
    }
    out.gap = 1.0;
    out
}

fn cayley(row: &Row, s: &mut Scene, o: &Opened, sign: char) -> Result<(), String> {
    let e = unit(o, 0).ok_or("単位元がありません")?;
    if o.n > 200 {
        return Err(format!("元が {} 個あって、矢印が見分けられません", o.n));
    }
    let gens = generators(row, o, e)?;
    let names: Vec<String> = (0..o.n).map(|a| o.a.text(a as u32)).collect();
    let g = rings(o, e, &gens, &names);
    for (tone, h) in gens.iter().enumerate() {
        let tone = tone as u8 + 1;
        let to = |a: u32| o.tables[0][a as usize * o.n + *h as usize];
        let twice = (0..o.n as u32).all(|a| (to(a) as usize) < o.n && to(to(a)) == a);
        let mut line: Vec<P3> = Vec::new();
        for a in 0..o.n as u32 {
            let b = to(a);
            if b as usize >= o.n {
                continue;
            }
            // 2 回で戻る生成元は、矢じりの無い 1 本の線
            if twice && a != b {
                if a < b {
                    line.extend(g.between(a as usize, b as usize, 0.0).map(|(p, q)| [p3(p), p3(q), BREAK]).into_iter().flatten());
                }
            } else {
                g.arrow(s, a as usize, b as usize, tone, false, a != b && to(b) == a);
            }
        }
        if !line.is_empty() {
            s.line(Layer::new(Role::Main, &line).tone(tone));
        }
    }
    g.nodes(s);
    let list: Vec<String> = gens.iter().map(|h| names[*h as usize].clone()).collect();
    s.note(if gens.is_empty() { "生成元が無いので、点だけの図".into() } else { format!("矢印 a → a {sign} g（生成元 g = {}。生成元ごとに色を変えています。2 回で戻るものは線）", list.join("、")) });
    let made = reached(o, e, &gens).len();
    if made < o.n {
        s.note(format!("この生成元で単位元から行けるのは {made} 個（全体は {} 個）", o.n));
    }
    walk(s, o, e, &gens, &g, sign);
    Ok(())
}

/// ▶: 単位元から生成元を順に掛けて、もとに戻るまで
fn walk(s: &mut Scene, o: &Opened, e: u32, gens: &[u32], g: &Graph, sign: char) {
    if gens.is_empty() {
        return;
    }
    let mut path = vec![e];
    let mut said = vec![format!("{} から", o.a.text(e))];
    loop {
        let k = path.len() - 1;
        let h = gens[k % gens.len()];
        let a = path[k];
        let b = o.tables[0][a as usize * o.n + h as usize];
        if b as usize >= o.n {
            break;
        }
        path.push(b);
        said.push(format!("{} {sign} {} = {}", o.a.text(a), o.a.text(h), o.a.text(b)));
        if b == e && path.len() % gens.len() == 1 % gens.len() || path.len() > 2 * o.n + 1 {
            break;
        }
    }
    if path.len() < 2 {
        return;
    }
    let at: Vec<P3> = path.iter().map(|a| p3(g.at[*a as usize])).collect();
    let trail = s.line(Layer::new(Role::Result, &at));
    let dot = s.point(Layer::new(Role::Result, &at[..1]));
    let count = path.len();
    s.frames = Some(Frames {
        name: "歩".into(),
        times: (0..count).map(|k| k as f64).collect(),
        at: 0,
        tracks: vec![
            Track { target: Target::Lines(trail), part: Part::Shown, data: (0..count).flat_map(|k| [0.0, k as f64 + 1.0]).collect() },
            Track { target: Target::Points(dot), part: Part::All, data: at.iter().flatten().copied().collect() },
        ],
        texts: said,
    });
}

// ---------------------------------------------------------------------------
// 点と囲み
// ---------------------------------------------------------------------------

/// 平面の点と、反例の 3 点の間の距離
pub(crate) fn points_with_distances(row: &Row, s: &mut Scene, points: &[Vec<Rat>], names: &[String], d: &dyn Fn(usize, usize) -> Option<String>, broken: Option<&Found>) {
    let at: Vec<P3> = points.iter().map(|p| row.place(&p.iter().map(|v| v.to_f64().value()).collect::<Vec<_>>())).collect();
    let mut pairs: Vec<(usize, usize, bool)> = Vec::new();
    match broken.filter(|f| !f.marks.is_empty()) {
        Some(f) => {
            for (k, m) in f.marks.iter().enumerate() {
                pairs.push((m[0] as usize, m[1] as usize, k == 0));
            }
            s.note(format!("線の数は 2 点の距離。光る線は「{}」の反例", f.name));
        }
        // 点が少なければ、全部の組の距離
        None if points.len() <= 6 => {
            for a in 0..points.len() {
                pairs.extend((0..a).map(|b| (b, a, false)));
            }
            s.note("線の数は 2 点の距離");
        }
        None => {}
    }
    for (a, b, lit) in pairs {
        if a == b {
            continue;
        }
        let role = if lit { Role::Warn } else { Role::Aux };
        s.line(Layer::new(role, &[at[a], at[b]]));
        if let Some(t) = d(a, b) {
            // 線の真ん中から少し横へ（線と字が重ならないように）
            let v = [at[b][0] - at[a][0], at[b][1] - at[a][1]];
            let l = v[0].hypot(v[1]).max(1e-9);
            let side = if v[0] < 0.0 || v[0] == 0.0 && v[1] > 0.0 { -1.0 } else { 1.0 };
            let t0 = 0.5;
            let mid = [at[a][0] + t0 * v[0] - side * 0.18 * v[1] / l, at[a][1] + t0 * v[1] + side * 0.18 * v[0] / l, 0.0];
            s.labels.push(Label { at: mid, text: t, role });
        }
    }
    s.point(Layer::new(Role::Main, &at));
    if points.len() <= 40 {
        s.labels.extend(at.iter().zip(names).map(|(p, n)| Label { at: [p[0], p[1] - 0.22, p[2]], text: n.clone(), role: Role::Main }));
    }
}

/// 点の集まりを囲む、角の丸い線（点は凸の位置にある）
pub(crate) fn outline(points: &[P], r: f64) -> Vec<P> {
    let n = points.len();
    let arc = |c: P, from: f64, to: f64| -> Vec<P> { (0..=16).map(|k| from + (to - from) * f64::from(k) / 16.0).map(|t| [c[0] + r * t.cos(), c[1] + r * t.sin()]).collect() };
    if n == 1 {
        return arc(points[0], 0.0, std::f64::consts::PI).into_iter().chain(arc(points[0], std::f64::consts::PI, std::f64::consts::TAU)).collect();
    }
    // 反時計回りにする
    let area: f64 = (0..n).map(|k| points[k][0] * points[(k + 1) % n][1] - points[(k + 1) % n][0] * points[k][1]).sum();
    let v: Vec<P> = if area < 0.0 { points.iter().rev().copied().collect() } else { points.to_vec() };
    let normal = |k: usize| {
        let (a, b) = (v[k % n], v[(k + 1) % n]);
        (-(b[0] - a[0])).atan2(b[1] - a[1])
    };
    let mut out = Vec::new();
    for k in 0..n {
        let from = normal(k + n - 1);
        let mut to = normal(k);
        while to < from - 1e-12 {
            to += std::f64::consts::TAU;
        }
        out.extend(arc(v[k], from, to));
    }
    out.push(out[0]);
    out
}

/// 集合の族: 点と囲み。`missing`: 足りない集合と、その元になった 2 つ
pub(crate) fn family(s: &mut Scene, g: Graph, codes: &[u64], missing: Option<(u64, Vec<u64>)>, tell: &dyn Fn(u64) -> String) {
    let members = |c: u64| -> Vec<P> { (0..g.at.len()).filter(|a| c >> a & 1 == 1).map(|a| g.at[a]).collect() };
    // 大きい集合ほど外側に（線が重ならないように、1 つずつ離す）
    let mut by: Vec<u64> = codes.to_vec();
    by.extend(missing.as_ref().map(|m| m.0));
    by.sort_by_key(|c| (c.count_ones(), *c));
    let total = by.len().max(1) as f64;
    // 隣の点の囲みに触らない広さ
    let radius = |rank: usize| (0.14 + 0.3 * (rank as f64 + 1.0) / total) * g.gap;
    let far = g.at.iter().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max) + 0.8 * g.gap;
    // 空集合は、点の無い小さな輪（右下）
    let hollow = [far + 0.3 * g.gap, -far * 0.8];
    let shape = |c: u64, r: f64| if c == 0 { outline(&[hollow], 0.2 * g.gap) } else { outline(&members(c), r) };
    for (rank, c) in by.iter().enumerate() {
        if missing.as_ref().is_some_and(|m| m.0 == *c) {
            s.line(Layer::new(Role::Warn, &dashed(&shape(*c, radius(rank)), 0.09 * g.gap)).named(&format!("{} が足りない", tell(*c))));
            s.note(format!("破線は、足りない集合 {}", tell(*c)));
            continue;
        }
        let lit = missing.as_ref().is_some_and(|m| m.1.contains(c));
        let line: Vec<P3> = shape(*c, radius(rank)).into_iter().map(p3).collect();
        s.line(Layer::new(if lit { Role::Result } else { Role::Main }, &line).tone(if lit { 0 } else { (rank % 8) as u8 + 1 }).named(&tell(*c)));
    }
    if codes.contains(&0) || missing.as_ref().is_some_and(|m| m.0 == 0) {
        s.labels.push(Label { at: p3([hollow[0], hollow[1] - 0.45 * g.gap]), text: "∅".into(), role: Role::Aux });
    }
    s.note("囲みの 1 つが、族の集合 1 つ（点の無い小さな輪は ∅）");
    s.point(Layer::new(Role::Main, &g.at.iter().map(|p| p3(*p)).collect::<Vec<_>>()));
    // 名前は、いちばん外の囲みの外
    let far = radius(by.len().saturating_sub(1)) + 0.25 * g.gap;
    s.labels.extend(g.names.iter().enumerate().map(|(a, name)| Label { at: p3([g.at[a][0] + g.out[a][0] * far, g.at[a][1] + g.out[a][1] * far]), text: name.clone(), role: Role::Main }));
}

/// 剰余類ごとに並べ直した演算の表（色は、値の入る剰余類）
pub(crate) fn coset_table(s: &mut Scene, o: &Opened, classes: &[Vec<u32>], sign: char) {
    let order: Vec<u32> = classes.concat();
    let of = |a: u32| classes.iter().position(|c| c.contains(&a)).unwrap_or(0);
    let names: Vec<String> = order.iter().map(|a| o.a.text(*a)).collect();
    let cells: Vec<u32> = order.iter().flat_map(|a| order.iter().map(move |b| o.tables[0][*a as usize * o.n + *b as usize])).collect();
    let values: Vec<f64> = cells.iter().map(|v| of(*v) as f64).collect();
    let texts: Vec<String> = cells.iter().map(|v| text(o, *v)).collect();
    let legend = classes.iter().map(|c| format!("{{{}}}", c.iter().map(|a| o.a.text(*a)).collect::<Vec<_>>().join(", "))).collect();
    grid(s, &names, &sign.to_string(), &values, &texts, &Paint::Class((0..classes.len()).map(|k| k as f64).collect()), legend);
    // かたまりの境目
    let (n, size) = (order.len() as f64, classes.first().map_or(1, |c| c.len()) as f64);
    let line: Vec<P3> = (0..=classes.len()).map(|k| k as f64 * size).flat_map(|x| [[x, 0.0, 0.0], [x, -n, 0.0], BREAK, [0.0, -x, 0.0], [n, -x, 0.0], BREAK]).collect();
    s.line(Layer::new(Role::Result, &line));
}
