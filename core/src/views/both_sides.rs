//! 両辺を並べる: 縁の積分 $\oint_{\partial D}F\cdot dr$ と中の積分 $\iint_D(\partial_xQ-\partial_yP)\,dA$ を、縁の向きの矢印と塗りで同じ図に出す。
//! 平面の領域（グリーン）・空間の面と縁（ストークス）・立体と表面（ガウス）のどれも、同じ読み方。
//!
//! 自分の行は持たない。境界の上の積分のある行（値だけの行と、両辺を等号で書いた行）の、式の下のボタン「両辺を図で見る」（⚙ の `sides`）を
//! 入れると、`views/mod.rs` の `row` が [`attach`] を呼ぶ。
//!
//! - 片方だけを書いた行では、もう片方を作る: 縁の積分は、項ごとに（$P\,dx$・$Q\,dy$ も）回転・発散の積分に、
//!   $\nabla\times F$・$\nabla\cdot F$ の積分は、縁の積分に
//! - 値は両方とも別々に計算する（片方をもう片方に写さない）。式で書ける値が出ればそれを、無ければ ≈ を付けた数値を書く。
//!   等式の真偽は行の答えのまま。ここでは決めない
//! - 矢印は、値の計算が使う点と向き（[`crate::expand::Oriented`]）から作るので、値の符号と食い違わない
//! - 向きを裏返す（`sideflip`）と、行の積分の全部に向きの印を付けて計算し直す（図だけを裏返さない）
//!
//! テストは `core/tests/view_both_sides.rs`

use super::{matching, split_args, split_outside, Row, Shaped, DEPTH};
use crate::eval::Program;
use crate::expand::Oriented;
use crate::scene::{Arrow, Layer, Palette, Role, Scene, P3};

const HEAD: &str = "@intset(";

pub(super) fn wanted(row: &Row) -> bool {
    row.draw && DEPTH.with(|d| d.get()) == 0 && row.settings.on("sides", false)
}

pub(super) fn attach(row: &Row, shaped: Shaped) -> Shaped {
    let flip = row.settings.on("sideflip", false);
    // 等式の行の答え（微分形式の道が出した真偽）には重ね、ほかの機能の絵はそのまま
    let verdict = match shaped {
        Shaped::No => None,
        Shaped::Scene(s) if s.kind.contains("真") => Some(s),
        other => return other,
    };
    let text = if flip { flipped(row.source) } else { row.source.to_string() };
    let mut scene = crate::expand::isolated(|| picture(row, &text)).unwrap_or_else(|why| {
        let mut s = Scene::default();
        s.note(format!("両辺を並べる図を描けません: {why}"));
        s
    });
    match verdict {
        // 両辺を同時に裏返しても、等しいかどうかは変わらない
        Some(mut s) => {
            for n in std::mem::take(&mut scene.notes) {
                s.note(n);
            }
            s.fills = scene.fills;
            s.lines = scene.lines;
            s.arrows = scene.arrows;
            s.points = scene.points;
            Shaped::Scene(s)
        }
        None if flip => Shaped::Recast(text, scene),
        None => Shaped::Over(scene),
    }
}

/// 文の中の範囲の積分 1 つ
#[derive(Debug, Clone)]
struct Integral {
    /// 文の中の始まりと終わり（文字単位）
    from: usize,
    to: usize,
    /// 範囲の集合（`∂(D)`・`D`）と、点の文字の組
    set: String,
    marks: Vec<String>,
    body: String,
}

impl Integral {
    /// 境界なら、中の集合
    fn inner(&self) -> Option<&str> {
        self.set.strip_prefix('∂').map(bare)
    }

    fn has(&self, m: &str) -> bool {
        self.marks.iter().any(|x| x == m)
    }
}

/// 全体を囲む括弧を外す
fn bare(t: &str) -> &str {
    let t = t.trim();
    let chars: Vec<char> = t.chars().collect();
    if chars.first() == Some(&'(') && matching(&chars, 0) == Some(chars.len() - 1) {
        // 組 (a, b) は、囲みの括弧ではない
        let inner = &t[1..t.len() - 1];
        if split_args(inner).is_some_and(|v| v.len() == 1) {
            return bare(inner);
        }
    }
    t
}

fn slice(chars: &[char], a: usize, b: usize) -> String {
    chars[a..b].iter().collect()
}

/// 文の中の `@intset(点,点∈集合; 印)(中身)` の全部。集合の形に読めない積分があれば None
fn integrals(text: &str) -> Option<Vec<Integral>> {
    let chars: Vec<char> = text.chars().collect();
    let head: Vec<char> = HEAD.chars().collect();
    let mut out = Vec::new();
    let mut k = 0;
    while k + head.len() <= chars.len() {
        if chars[k..k + head.len()] != head[..] {
            k += 1;
            continue;
        }
        let open = k + head.len() - 1;
        let close = matching(&chars, open)?;
        let body = (close + 1..chars.len()).find(|i| chars[*i] != ' ').filter(|i| chars[*i] == '(')?;
        let end = matching(&chars, body)?;
        let inside = slice(&chars, open + 1, close);
        let (region, marks) = inside.rsplit_once(';')?;
        let parts = split_args(region)?;
        let [_, cond] = parts.as_slice() else { return None };
        let (_, set) = cond.text.split_once('∈')?;
        out.push(Integral {
            from: k,
            to: end + 1,
            set: set.trim().to_string(),
            marks: marks.split(',').map(|m| m.trim().to_string()).collect(),
            body: slice(&chars, body + 1, end),
        });
        k = end + 1;
    }
    Some(out)
}

/// 集合 `set`（点は `dims` 成分）の上の積分 1 つの文。`rev` は向きを裏返す
fn written(set: &str, dims: usize, marks: &[&str], body: &str, rev: bool) -> String {
    let p = if dims == 3 { "(x,y,z)" } else { "(x,y)" };
    // 面積・体積の要素には向きの印が無いので、符号で
    let signed = rev && !marks.contains(&"{vec}");
    let marks = marks.iter().copied().chain((rev && !signed).then_some("{rev}")).collect::<Vec<_>>().join(",");
    let one = format!("@intset({p},{p}∈{set}; {marks})({body})");
    if signed { format!("(-({one}))") } else { one }
}

/// 積分の全部を取り替えた文
fn replaced(text: &str, all: &[Integral], f: &dyn Fn(&Integral) -> Option<String>) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut from = 0;
    for i in all {
        out.push_str(&slice(&chars, from, i.from));
        out.push_str(&f(i)?);
        from = i.to;
    }
    out.push_str(&slice(&chars, from, chars.len()));
    Some(out)
}

/// 積分の向きを全部裏返した文
fn flipped(text: &str) -> String {
    let Some(all) = integrals(text) else { return text.to_string() };
    let chars: Vec<char> = text.chars().collect();
    replaced(text, &all, &|i| {
        let own = slice(&chars, i.from, i.to);
        Some(format!("(-({own}))"))
    })
    .unwrap_or_else(|| text.to_string())
}

/// 集合の点の成分の数。`D` のような名前は、その行の右辺から
fn dims_of(set: &str, lines: &[&str], depth: usize) -> Option<usize> {
    let set = bare(set);
    if depth == 0 {
        return None;
    }
    if let Some(inner) = set.strip_prefix('∂') {
        return dims_of(inner, lines, depth - 1);
    }
    // 和・共通部分・差は、初めの集合で
    for op in ['∪', '∩', '∖'] {
        let parts = split_outside(set, op)?;
        if parts.len() > 1 {
            return dims_of(&parts[0].text, lines, depth - 1);
        }
    }
    if let Some(rest) = set.strip_prefix('⦃') {
        let chars: Vec<char> = rest.trim_start().chars().collect();
        let end = (chars.first() == Some(&'(')).then(|| matching(&chars, 0)).flatten()?;
        return split_args(&slice(&chars, 1, end)).map(|v| v.len());
    }
    let sides = split_outside(set, '×')?;
    if sides.len() > 1 {
        return Some(sides.len());
    }
    let tight = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let name = tight(set);
    lines.iter().find_map(|l| l.split_once('=').filter(|(n, _)| tight(n) == name)).and_then(|(_, right)| dims_of(right, lines, depth - 1))
}

/// 縁の積分に合う中の積分・中の積分に合う縁の積分の文
fn partner(i: &Integral, dims: usize, rev: bool) -> Option<String> {
    let rev = rev != i.has("{rev}");
    if let Some(set) = i.inner() {
        let b = &i.body;
        let flux = ["{vec}", "{d_S}"];
        return match (dims, i.has("{vec}")) {
            (2, true) if i.has("{d_r}") => Some(written(set, 2, &["{d_A}"], &format!("@rot ({b})"), rev)),
            (3, true) if i.has("{d_r}") => Some(written(set, 3, &flux, &format!("(@rot ({b}))"), rev)),
            (3, true) if i.has("{d_S}") => Some(written(set, 3, &["{d_V}"], &format!("@div ({b})"), rev)),
            // P dx・Q dy を 1 項ずつ
            (2, false) if i.has("{d_x}") => Some(written(set, 2, &["{d_A}"], &format!("-(@diff(y)({b}))"), rev)),
            (2, false) if i.has("{d_y}") => Some(written(set, 2, &["{d_A}"], &format!("@diff(x)({b})"), rev)),
            (3, false) => {
                let k = ["{d_x}", "{d_y}", "{d_z}"].iter().position(|m| i.has(m))?;
                let field: Vec<&str> = (0..3).map(|c| if c == k { b.as_str() } else { "0" }).collect();
                Some(written(set, 3, &flux, &format!("(@rot (({})))", field.iter().map(|c| format!("({c})")).collect::<Vec<_>>().join(",")), rev))
            }
            _ => None,
        };
    }
    let body = bare(&i.body);
    let inside = |op: &str| body.strip_prefix(op).map(|f| f.trim().to_string()).filter(|f| simple(f));
    let edge = format!("∂({})", i.set);
    match dims {
        2 if i.has("{d_A}") => Some(written(&edge, 2, &["{vec}", "{d_r}"], &inside("@rot").or_else(|| spelled(body, 2))?, rev)),
        3 if i.has("{vec}") && i.has("{d_S}") => Some(written(&edge, 3, &["{vec}", "{d_r}"], &inside("@rot")?, rev)),
        3 if i.has("{d_V}") => Some(written(&edge, 3, &["{vec}", "{d_S}"], &inside("@div").or_else(|| spelled(body, 3))?, rev)),
        _ => None,
    }
}

/// 成分のまま書いた中身 $\partial_xQ-\partial_yP$（平面）・$\partial_xF_1+\partial_yF_2+\partial_zF_3$（空間）の場
fn spelled(body: &str, dims: usize) -> Option<String> {
    let chars: Vec<char> = body.chars().collect();
    let mut field = vec!["0".to_string(); dims];
    let (mut depth, mut from, mut minus) = (0i32, 0, false);
    let mut terms = Vec::new();
    for (k, c) in chars.iter().enumerate() {
        match c {
            '(' | '[' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '⟧' | '⦄' => depth -= 1,
            '+' | '-' if depth == 0 => {
                terms.push((minus, slice(&chars, from, k)));
                (from, minus) = (k + 1, *c == '-');
            }
            _ => {}
        }
    }
    terms.push((minus, slice(&chars, from, chars.len())));
    let mut seen = Vec::new();
    for (minus, t) in terms.iter().filter(|t| !t.1.trim().is_empty()) {
        let (letter, of) = bare(t).strip_prefix("@diff(")?.split_once(')')?;
        let k = ["x", "y", "z"][..dims].iter().position(|v| *v == letter.trim())?;
        if of.trim().is_empty() || seen.contains(&k) {
            return None;
        }
        seen.push(k);
        // 平面の回転では、x で微分するのが 2 つ目の成分、y で微分して引くのが 1 つ目の成分
        let (slot, turned) = if dims == 2 { (1 - k, k == 1) } else { (k, false) };
        field[slot] = format!("{}({})", if *minus != turned { "-" } else { "" }, of.trim());
    }
    (!seen.is_empty()).then(|| format!("({})", field.join(",")))
}

/// 名前 1 つか、点を書いた場 F(x,y) か、括弧で囲んだ組か（`@rot F+1` の残りの `F+1` は、場ではない）
fn simple(f: &str) -> bool {
    let chars: Vec<char> = f.chars().collect();
    let end = chars.iter().position(|c| *c == '(').unwrap_or(chars.len());
    let name = chars[..end].iter().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}'));
    !f.is_empty() && name && (end == chars.len() || matching(&chars, end) == Some(chars.len() - 1))
}

/// 値の文: 式で書ける値か、数値で求めた値（≈）
fn valued(text: &str, row: &Row) -> String {
    let r = crate::exact::evaluate(text, row.params);
    if let crate::exact::Outcome::Found(_) = &r.outcome {
        return format!("= ${}$", r.latex);
    }
    match crate::equation::eval_constant_with(text, row.params) {
        Ok((v, _)) if v.is_finite() => {
            let size = if v.abs() < 1e-9 { 0.0 } else { v };
            format!("≈ {}", crate::critical::num_text((size * 1e7).round() / 1e7))
        }
        Ok(_) => "は値なし".into(),
        Err(e) => format!("は値なし（{e}）"),
    }
}

/// 値の計算が使う、縁・表面の点と向き
fn oriented(text: &str, row: &Row) -> Result<Vec<Oriented>, String> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    crate::expand::begin_orientation();
    let done = crate::expand::expand(&e, row.params);
    let out = crate::expand::take_orientation();
    done?;
    Ok(out)
}

fn picture(row: &Row, text: &str) -> Result<Scene, String> {
    let usable = || "境界の上の積分の行（∮_{∂D} F · dr・∯_{∂V} F · dS・その中の積分と等号で結んだ行）で使えます".to_string();
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let halves: Vec<String> = split_outside(text, '=').ok_or_else(usable)?.into_iter().map(|a| a.text).filter(|t| t.contains(HEAD)).collect();
    let read = halves.iter().map(|t| integrals(t)).collect::<Option<Vec<_>>>().ok_or_else(usable)?;
    let edge = |v: &[Integral]| !v.is_empty() && v.iter().all(|i| i.inner().is_some());
    let flat = |v: &[Integral]| !v.is_empty() && v.iter().all(|i| i.inner().is_none());
    // 縁の側と、中の側
    let (rim, whole, all, dims) = match (halves.as_slice(), read.as_slice()) {
        ([a], [v]) => {
            let dims = dims_of(&v.first().ok_or_else(usable)?.set, &lines, 8).ok_or_else(usable)?;
            let other = replaced(a, v, &|i| partner(i, dims, false)).ok_or_else(|| {
                if flat(v) { "中の積分だけの行では、中身を ∇×F・∇·F か、偏微分の式 ∂Q/∂x − ∂P/∂y で書いてください（ほかの中身は、縁の積分も等号で書けば使えます）".to_string() } else { usable() }
            })?;
            if edge(v) {
                (a.clone(), other, v.clone(), dims)
            } else if flat(v) {
                let made = integrals(&other).ok_or_else(usable)?;
                (other, a.clone(), made, dims)
            } else {
                return Err(usable());
            }
        }
        ([a, b], [v, w]) => {
            let (rim, whole, v) = if edge(v) && flat(w) { (a, b, v) } else if flat(v) && edge(w) { (b, a, w) } else if flat(v) && flat(w) {
                // 縁の側が、発散定理で中の積分に直されて届いた行（core/src/derivatives/shape.rs）は、もとの縁に戻す
                let dims = dims_of(&v[0].set, &lines, 8).ok_or_else(usable)?;
                let back = |t: &str, v: &[Integral]| replaced(t, v, &|i| partner(i, dims, false));
                let (rim, whole) = back(a, v).map(|t| (t, b.clone())).or_else(|| back(b, w).map(|t| (t, a.clone()))).ok_or_else(usable)?;
                let made = integrals(&rim).ok_or_else(usable)?;
                return finished(row, rim, whole, made, dims);
            } else {
                return Err(usable());
            };
            (rim.clone(), whole.clone(), v.clone(), dims_of(&v[0].set, &lines, 8).ok_or_else(usable)?)
        }
        _ => return Err(usable()),
    };
    finished(row, rim, whole, all, dims)
}

/// 縁の積分 `rim`（その中の積分の全部が `all`）と、中の積分 `whole` の絵
fn finished(row: &Row, rim: String, whole: String, all: Vec<Integral>, dims: usize) -> Result<Scene, String> {
    let usable = || "縁の積分の範囲を読めません".to_string();
    let set = all[0].inner().ok_or_else(usable)?.to_string();
    if all.iter().any(|i| i.inner() != Some(&set)) {
        return Err("縁の積分の範囲が、項ごとに違います".into());
    }
    let mut samples = oriented(&rim, row)?;
    // 面の縁の積分では、縁の点と一緒に、面の法線も届く
    let solid = samples.iter().all(|a| a.surface);
    if row.settings.on("sideflip", false) {
        // 裏返しは積分の前の符号で書いてあるので、点の向きはここで。立体の表面では、中へ向く法線になる
        for a in &mut samples {
            a.d = a.d.map(|c| -c);
            a.into ^= solid;
        }
    }
    if samples.is_empty() {
        return Err("縁の点が見つかりません".into());
    }
    let mut s = Scene { value_only: true, ..Scene::default() };
    // 図の大きさ（縁・表面の点の広がり）
    let (lo, hi) = samples.iter().fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(l, h), p| (std::array::from_fn(|k| l[k].min(p.p[k])), std::array::from_fn(|k| h[k].max(p.p[k]))));
    let size = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
    let mut area = [0.0; 6];
    for k in 0..3 {
        let pad = 0.05 * size;
        (area[2 * k], area[2 * k + 1]) = (lo[k] - pad, hi[k] + pad);
    }
    if dims == 3 && !solid {
        // 面は、縁より広がっていることがある
        for k in 0..3 {
            area[2 * k] -= size;
            area[2 * k + 1] += size;
        }
    }
    let place = |v: &[f64]| -> Vec<P3> { v.chunks_exact(3).map(|p| if p.iter().all(|c| c.is_finite()) { row.place(p) } else { crate::scene::BREAK }).collect() };
    let body = super::figure_text(&set, row, &area)?;
    if !body.fills.is_empty() {
        let fill = Layer::new(Role::Main, &place(&body.fills));
        // 平面では、中の積分の中身の符号と大きさで塗る
        let density = if dims == 2 { density(&whole, row, &body.fills) } else { None };
        s.fill(match density {
            Some((v, top)) => Layer { range: Some((-top, top)), ..fill.colored(v, Palette::Diverging) }.named("中の積分の中身（正は赤・負は青）"),
            None => fill.named(if solid { "立体の表面" } else if dims == 3 { "面" } else { "中の範囲" }),
        });
    }
    if !solid {
        let mut line = super::figure_text(&format!("∂({set})"), row, &area).map(|f| f.lines).unwrap_or_default();
        if line.is_empty() {
            line = traced(&samples, size);
        }
        if !line.is_empty() {
            s.line(Layer::new(Role::Result, &place(&line)).named("縁"));
        }
    }
    let long = 0.16 * size;
    for a in crate::boundary::integral::pick_arrows(&samples, 2.0 * size) {
        let ends = |t: f64| -> [f64; 3] { std::array::from_fn(|k| a.p[k] + t * a.d[k]) };
        // 線の上の矢じりは、点を真ん中に。中へ向く法線は、外から面へ刺さる形に
        let (from, to) = if !a.surface { (-0.5 * long, 0.5 * long) } else if a.into { (-long, 0.0) } else { (0.0, long) };
        s.arrows.push(Arrow { role: Role::Result, tone: 0, from: row.place(&ends(from)), to: row.place(&ends(to)), tag: String::new() });
    }
    let (kind, inside) = if dims == 2 { ("縁", "中") } else if solid { ("表面", "立体の中") } else { ("縁", "面の上") };
    s.note(format!("{kind}の積分 {}（矢印の向きに）", valued(&rim, row)));
    s.note(format!("{inside}の積分 {}（{}）", valued(&whole, row), if dims == 2 { "塗りの色は、中身が正なら赤・負なら青" } else if solid { "中身は発散 ∇·F" } else { "法線の向きは、縁の矢印から右ねじ" }));
    Ok(s)
}

/// 縁の点を、向きに沿って近い順にたどった線（縁だけの図を作れない集合のとき）
fn traced(samples: &[Oriented], size: f64) -> Vec<f64> {
    let rim: Vec<&Oriented> = samples.iter().filter(|a| !a.surface).collect();
    let far = |a: [f64; 3], b: [f64; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt();
    let mut left: Vec<usize> = (0..rim.len()).collect();
    let mut out: Vec<f64> = Vec::new();
    while let Some(first) = left.pop() {
        let mut now = first;
        out.extend(rim[now].p);
        // 前のほう（向きの側）で、いちばん近い点へ
        while let Some((at, next)) = left
            .iter()
            .enumerate()
            .filter(|(_, j)| (0..3).map(|k| (rim[**j].p[k] - rim[now].p[k]) * rim[now].d[k]).sum::<f64>() > 0.0)
            .map(|(at, j)| (at, *j))
            .min_by(|a, b| far(rim[a.1].p, rim[now].p).total_cmp(&far(rim[b.1].p, rim[now].p)))
            .filter(|(_, j)| far(rim[*j].p, rim[now].p) < 0.1 * size)
        {
            left.swap_remove(at);
            now = next;
            out.extend(rim[now].p);
        }
        // 1 周したら閉じる
        if far(rim[now].p, rim[first].p) < 0.1 * size {
            out.extend(rim[first].p);
        }
        out.extend([f64::NAN; 3]);
    }
    out
}

/// 平面の塗りの頂点での、中の積分の中身の値と、色の範囲。積分が 1 つでなければ、その和
fn density(whole: &str, row: &Row, fills: &[f64]) -> Option<(Vec<f32>, f64)> {
    let text = replaced(whole, &integrals(whole)?, &|i| Some(format!("({})", i.body)))?;
    let e = crate::parser::parse_with(&text, &crate::expand::names()).ok()?;
    let defs = crate::expand::current_defs();
    let e = crate::expand::Expander::new(&defs, row.params).scalar(&e).ok()?;
    let p = Program::compile_with(&e, &["x", "y"], row.params).ok()?;
    let col = |k: usize| fills.chunks_exact(3).map(|p| p[k]).collect::<Vec<f64>>();
    let (x, y) = (col(0), col(1));
    let mut out = vec![0.0; x.len()];
    p.eval_batch_real(&[&x, &y], &mut out);
    let top = out.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    (top > 0.0).then(|| (out.iter().map(|v| *v as f32).collect(), top))
}
