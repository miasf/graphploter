//! 動く上端: 端に文字のある積分 $F(x)=\int_{a(x)}^{b(x)}f(t)\,dt$ の行で、中身 $f$ の下の符号つきの面積と、$F$ のグラフの点・接線を一緒に動かす。
//!
//! 自分の行は持たない。式の下のボタン「上端を動かす」（⚙ の `upto`）を入れると、`views/mod.rs` の `row` が [`attach`] を呼ぶ。
//!
//! - 動かす文字: $F(x)=\dots$ の引数・$y=\dots$ の端にある座標の文字・$\int_0^b$ だけの行なら端のスライダー $b$。
//!   ほかの行の関数で書いた $y=F(x)$ は、中の積分まで開く
//! - 色は、軸の上か下かでなく**値に足すか引くか**で分ける。$b<a$ なら右から左へ進むので、軸の上の面積を引く
//! - 値と傾きは、行の式そのものを計算する（面積の絵の目からは求めない）。途中に値の決まらない点があって積分が発散すれば、値なしと書いて、点も接線も出さない
//! - 傾きは $f(b)b'-f(a)a'$（中身にも $x$ があれば $\int_a^b\partial_xf\,dt$ も）。中身が端の所で跳ぶなら、傾きは無い
//!
//! ⚙ の鍵: `upto`（入り切り）・`upx`（動かす文字の値。スライダーの行では使わない）。テストは `core/tests/view_upper_end.rs`

use super::{Row, Shaped, DEPTH};
use crate::eval::Program;
use crate::expand::{Def, Expander};
use crate::parser::{Expr, Rel};
use crate::scene::{Arrow, InputPoint, Label, Layer, Palette, Role, Scene, Write, BREAK, P3};

/// 動かす文字・積分する文字の、計算の中の名前
const MOVING: &str = "#u";
const ALONG: &str = "#t";
/// 曲線・面積の点の数
const POINTS: usize = 800;
/// 足す面積と引く面積を別々に求める、区間の数
const CELLS: usize = 2000;

pub(super) fn wanted(row: &Row) -> bool {
    row.draw && DEPTH.with(|d| d.get()) == 0 && row.settings.on("upto", false)
}

pub(super) fn attach(row: &Row, shaped: Shaped) -> Shaped {
    if !matches!(shaped, Shaped::No) {
        return shaped;
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    Shaped::Over(crate::expand::isolated(|| read(row, &mut x)).and_then(|r| picture(row, &mut x, &r)).unwrap_or_else(|why| {
        let mut s = Scene::default();
        s.note(format!("上端を動かす図を描けません: {why}"));
        s
    }))
}

/// 読んだ行
struct Reading {
    /// 動かす文字と、スライダーか
    letter: String,
    slider: bool,
    /// 値の名前（`F(x)`・`y`・積分だけの行は「積分」）
    name: String,
    lower: Expr,
    upper: Expr,
    /// 積分する文字と中身
    dummy: String,
    body: Expr,
    /// 行の右辺の全部（積分の外の式も）
    whole: Expr,
}

/// 端のある積分の全部
fn integrals(e: &Expr) -> Vec<Expr> {
    let out = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|e| match e {
        Expr::Binder { op, args, .. } if op == "int" && args.len() == 2 => {
            out.borrow_mut().push(e.clone());
            Some(e.clone())
        }
        _ => None,
    });
    out.into_inner()
}

/// 積分の出てくる関数の呼び出しを開いた式
fn opened(x: &Expander, e: &Expr, depth: usize) -> Expr {
    if depth == 0 || !integrals(e).is_empty() {
        return e.clone();
    }
    e.rewrite(&|e| {
        let Expr::Apply { name, primes: 0, args } = e else { return None };
        let Some(Def::Function { args: letters, body }) = x.defs.get(name).filter(|_| !x.defs.returns(name)) else { return None };
        if letters.len() != args.len() {
            return None;
        }
        let body = opened(x, &body.substitute(&|v| letters.iter().position(|l| l == v).map(|k| args[k].clone())), depth - 1);
        if integrals(&body).is_empty() {
            return None;
        }
        crate::expand::note_used(name);
        Some(body)
    })
}

fn put(e: &Expr, v: &str, to: &Expr) -> Expr {
    e.substitute(&|n| (n == v).then(|| to.clone()))
}

fn read(row: &Row, x: &mut Expander) -> Result<Reading, String> {
    let usable = || "端に文字のある積分の行（F(x) = ∫₀ˣ f(t) dt・y = ∫₀ˣ f(t) dt・スライダー b の ∫₀ᵇ f(t) dt）で使えます".to_string();
    let chains = crate::parser::parse_system_with(row.source, &crate::expand::names()).map_err(|_| usable())?;
    let [chain] = chains.as_slice() else { return Err(usable()) };
    let (left, right) = match (chain.exprs.as_slice(), chain.rels.as_slice()) {
        ([e], []) => (None, e),
        ([l, r], [Rel::Eq]) => (Some(l), r),
        _ => return Err(usable()),
    };
    let whole = opened(x, right, 8);
    let head = crate::parser::definition_head(row.source).filter(|h| h.1.len() == 1);
    let mut found = None;
    for one in integrals(&whole) {
        let Expr::Binder { var, args, body, .. } = &one else { continue };
        let mut names = Vec::new();
        // 上の端の文字を先に
        args[1].collect_vars(&mut names);
        args[0].collect_vars(&mut names);
        let letter = match &head {
            Some((_, v)) => names.iter().find(|n| **n == v[0]).cloned().map(|n| (n, false)),
            None => names
                .iter()
                .find(|n| left.is_some() && !row.params.contains_key(*n) && x.defs.get(n).is_none())
                .map(|n| (n.clone(), false))
                .or_else(|| names.iter().find(|n| row.params.contains_key(*n)).map(|n| (n.clone(), true))),
        };
        if let Some(l) = letter {
            if found.is_some() {
                return Err("端に文字のある積分が 2 つ以上あります。1 つずつ別の行に書いてください".into());
            }
            found = Some((l, var.clone(), args.clone(), (**body).clone()));
        }
    }
    let ((letter, slider), dummy, ends, body) = found.ok_or_else(usable)?;
    if ends.iter().any(|e| e.infinity_sign().is_some()) {
        return Err("もう一方の端が ∞ の積分は、面積の端まで描けません。値は行の説明を見てください".into());
    }
    let name = match (&head, left) {
        (Some((f, v)), _) => format!("{}({})", crate::expand::screen_name(f), crate::expand::screen_name(&v[0])),
        (None, Some(Expr::Var(v))) => crate::expand::screen_name(v),
        (None, None) => "積分".into(),
        _ => return Err(usable()),
    };
    if slider {
        crate::expand::note_params(std::slice::from_ref(&letter));
    }
    let moving = Expr::Var(MOVING.into());
    // 中身の文字は、動かす文字と同じ名前でも別のもの（∫₀ˣ f(x) dx の内側）
    let inner = if dummy == letter { put(&body, &dummy, &Expr::Var(ALONG.into())) } else { put(&put(&body, &dummy, &Expr::Var(ALONG.into())), &letter, &moving) };
    Ok(Reading { lower: put(&ends[0], &letter, &moving), upper: put(&ends[1], &letter, &moving), whole: put(&whole, &letter, &moving), body: inner, letter, slider, name, dummy })
}

/// 1 文字の関数の値（値の無い所は NaN）
struct Curve(Program, usize);

impl Curve {
    fn of(row: &Row, x: &mut Expander, e: &Expr, vars: &[&str]) -> Result<Curve, String> {
        let e = x.scalar(e)?;
        Ok(Curve(Program::compile_with(&e, vars, row.params).map_err(|e| e.to_string())?, vars.len()))
    }

    fn many(&self, cols: &[&[f64]]) -> Vec<f64> {
        let mut out = vec![0.0; cols[0].len()];
        self.0.eval_batch_real(&cols[..self.1], &mut out);
        out
    }

    fn at(&self, p: &[f64]) -> f64 {
        let cols: Vec<[f64; 1]> = p.iter().map(|v| [*v]).collect();
        self.many(&cols.iter().map(|c| c.as_slice()).collect::<Vec<_>>())[0]
    }
}

fn constant(p: &Program) -> f64 {
    let mut out = [f64::NAN];
    p.eval_batch_real(&[], &mut out);
    out[0]
}

fn diff(e: &Expr) -> Expr {
    Expr::Binder { op: "diff".into(), var: MOVING.into(), args: Vec::new(), body: Box::new(e.clone()) }
}

fn number(v: f64) -> String {
    crate::critical::num_text(if v.abs() < 1e-12 { 0.0 } else { v })
}

/// 近似の値の文（きっちりの数でも、数値で求めたものなので ≈）
fn about(v: f64) -> String {
    let t = if v != 0.0 && v.abs() < 1e-4 || v.abs() >= 1e6 { format!("{v:.3e}").replace('-', "−") } else { number((v * 1e5).round() / 1e5) };
    format!("≈ {t}")
}

/// 点 `c` のすぐ左右での、中身の値のようす
enum Beside {
    /// つながっている（その値）
    Level(f64),
    /// 跳ぶか、値が決まらない
    Broken,
}

fn beside(f: &dyn Fn(f64) -> f64, c: f64) -> Beside {
    let mid = f(c);
    if !mid.is_finite() {
        return Beside::Broken;
    }
    // 近づけても縮まない差は跳び。急なだけの曲線なら、近づけた分だけ縮む
    let off = |h: f64| (f(c + h) - mid).abs().max((f(c - h) - mid).abs());
    let size = 1.0 + c.abs();
    let (far, near) = (off(1e-5 * size), off(1e-8 * size));
    if !near.is_finite() || near > 1e-6 * (1.0 + mid.abs()) && near > 0.3 * far { Beside::Broken } else { Beside::Level(mid) }
}

/// 軸と曲線の間の三角形を、足す所と引く所に分けたもの。`sense` は進む向き（右へ 1・左へ −1）
struct Tiles {
    plus: Vec<P3>,
    minus: Vec<P3>,
}

fn tiles(at: &dyn Fn(f64, f64) -> P3, xs: &[f64], ys: &[f64], sense: f64, tall: f64) -> Tiles {
    let mut out = Tiles { plus: Vec::new(), minus: Vec::new() };
    let mut quad = |(p, hp): (f64, f64), (q, hq): (f64, f64)| {
        let side = if (hp + hq) * sense < 0.0 { &mut out.minus } else { &mut out.plus };
        side.extend([at(p, 0.0), at(q, 0.0), at(q, hq), at(p, 0.0), at(q, hq), at(p, hp)]);
    };
    for k in 0..xs.len().saturating_sub(1) {
        let ((p, hp), (q, hq)) = ((xs[k], ys[k]), (xs[k + 1], ys[k + 1]));
        if !hp.is_finite() || !hq.is_finite() {
            continue;
        }
        if hp * hq < 0.0 {
            // 極をまたいだ所は、曲線がつながっていない
            if hp.abs().min(hq.abs()) > tall {
                continue;
            }
            let m = p + (q - p) * hp / (hp - hq);
            quad((p, hp), (m, 0.0));
            quad((m, 0.0), (q, hq));
        } else {
            quad((p, hp), (q, hq));
        }
    }
    out
}

/// 足す面積と引く面積（どちらも 0 以上）。合計が積分の値と合わなければ None（中身が大きくなる所・細かい振動）
fn split(f: &Curve, u: f64, a: f64, b: f64, value: f64) -> Option<[f64; 2]> {
    if a == b {
        return Some([0.0, 0.0]);
    }
    let h = (b - a) / CELLS as f64;
    let ts: Vec<f64> = (0..=2 * CELLS).map(|k| a + 0.5 * h * k as f64).collect();
    let v = f.many(&[&ts, &vec![u; ts.len()]]);
    let (mut plus, mut minus) = (0.0, 0.0);
    for c in 0..CELLS {
        let s = h / 6.0 * (v[2 * c] + 4.0 * v[2 * c + 1] + v[2 * c + 2]);
        if s >= 0.0 { plus += s } else { minus -= s }
    }
    ((plus - minus - value).abs() < 1e-4 * (1.0 + plus + minus)).then_some([plus, minus])
}

/// 動かす文字の初めの値: 表示範囲の右寄りの、切りのよい数
fn first(row: &Row) -> f64 {
    let (lo, hi) = (row.view[0], row.view[1]);
    let step = 10f64.powf((hi - lo).log10().floor()) / 4.0;
    ((lo + 0.65 * (hi - lo)) / step).round() * step
}

fn picture(row: &Row, x: &mut Expander, r: &Reading) -> Result<Scene, String> {
    let mut s = Scene::default();
    let shown = crate::expand::screen_name(&r.letter);
    let dummy = crate::expand::screen_name(&r.dummy);
    let kept = row.settings.text("upx").is_some();
    let u = if r.slider { row.params.get(&r.letter).map_or(0.0, |v| v.re) } else { row.settings.number("upx", first(row)) };
    if !r.slider && !kept {
        // 表示範囲を動かしても、見ている値が変わらないように
        s.keep.push(("upx".into(), format!("{u}")));
    }
    let f = Curve::of(row, x, &r.body, &[ALONG, MOVING])?;
    let (lower, upper) = (Curve::of(row, x, &r.lower, &[MOVING])?, Curve::of(row, x, &r.upper, &[MOVING])?);
    let (a, b) = (lower.at(&[u]), upper.at(&[u]));
    let at = |t: f64, y: f64| row.place(&[t, y, 0.0]);
    let v = row.view;
    let (wide, tall) = (v[1] - v[0], v[3] - v[2]);
    let cut = |y: f64| if y.is_finite() { y.clamp(v[2] - 2.0 * tall, v[3] + 2.0 * tall) } else { f64::NAN };
    let grid = |lo: f64, hi: f64| -> Vec<f64> { (0..=POINTS).map(|k| lo + (hi - lo) * k as f64 / POINTS as f64).collect() };
    let curve = |xs: &[f64], ys: &[f64]| -> Vec<P3> {
        let mut out: Vec<P3> = Vec::new();
        for (k, (t, y)) in xs.iter().zip(ys).enumerate() {
            // 極をまたぐ所はつながない
            if k > 0 && ys[k - 1] * y < 0.0 && ys[k - 1].abs().min(y.abs()) > tall {
                out.push(BREAK);
            }
            out.push(if y.is_finite() { at(*t, cut(*y)) } else { BREAK });
        }
        out
    };
    // 値: 動かす文字に数を入れた式で（発散・値なしのわけも、ここの誤りの文から）
    let fixed = put(&r.whole, MOVING, &Expr::Num(u));
    let (value, why) = match x.scalar(&fixed).and_then(|e| Program::compile_with(&e, &[], row.params).map_err(|e| e.to_string())) {
        Ok(p) => (constant(&p), None),
        Err(e) => (f64::NAN, Some(e)),
    };
    let there = value.is_finite() && a.is_finite() && b.is_finite();
    // 中身の曲線
    let xs = grid(v[0], v[1]);
    let ys = f.many(&[&xs, &vec![u; xs.len()]]);
    s.line(Layer::new(Role::Aux, &curve(&xs, &ys)).tone(1).named(&format!("中身 f({dummy})")));
    // 面積
    let sense = if b < a { -1.0 } else { 1.0 };
    if there && a != b {
        let (lo, hi) = (a.min(b).max(v[0] - wide), a.max(b).min(v[1] + wide));
        if lo < hi {
            let ts = grid(lo, hi);
            let hs: Vec<f64> = f.many(&[&ts, &vec![u; ts.len()]]).into_iter().map(cut).collect();
            let t = tiles(&at, &ts, &hs, sense, tall);
            for (part, sign, name) in [(t.plus, 1.0f32, "足す面積（赤）"), (t.minus, -1.0, "引く面積（青）")] {
                if !part.is_empty() {
                    let colors = vec![sign; part.len()];
                    s.fill(Layer { range: Some((-1.0, 1.0)), ..Layer::new(Role::Main, &part).colored(colors, Palette::Diverging) }.named(name));
                }
            }
        }
        s.arrows.push(Arrow { role: Role::Aux, tone: 0, from: at(a, 0.0), to: at(b, 0.0), tag: String::new() });
    }
    // 端の線
    for (c, name) in [(a, "下端"), (b, "上端")] {
        if c.is_finite() {
            let h = f.at(&[c, u]);
            s.line(Layer::new(Role::Aux, &[at(c, 0.0), at(c, if h.is_finite() { cut(h) } else { 0.0 })]).named(name));
        }
    }
    // F のグラフ（行の図に無いとき）
    if r.slider {
        if let Ok(whole) = Curve::of(row, x, &r.whole, &[MOVING]) {
            s.line(Layer::new(Role::Main, &curve(&xs, &whole.many(&[&xs]))).named(&format!("{shown} を動かしたときの値")));
        }
        s.value_only = true;
    }
    let name = if r.slider { "値".to_string() } else { r.name.clone() };
    let here = if there { about(value) } else { "値なし".into() };
    s.labels.push(Label { at: at(u, if there { cut(value) } else { 0.0 }), text: if there { format!("{name} {here}") } else { format!("{shown} = {}: {here}", number(u)) }, role: Role::Aux });
    if there {
        s.point(Layer::new(Role::Result, &[at(u, value)]).named(&format!("{name} の点")));
    }
    s.point(Layer::new(Role::Aux, &[at(u, 0.0)]).named(&format!("{shown}（動かせます）")));
    s.handles.push(InputPoint { at: at(u, 0.0), write: [if r.slider { Write::Param(r.letter.clone()) } else { Write::Setting("upx".into()) }, Write::None, Write::None], within: None });
    // 文の数は、動かしても変えない（値・向き・傾きの 3 つ）
    let areas = if there { split(&f, u, a, b, inner_value(row, x, r, u)) } else { None };
    s.note(match (there, areas) {
        (true, Some([p, m])) => format!("{shown} = {}: {name} {here}（足す面積 {}、引く面積 {}）", number(u), about(p), about(m)),
        (true, None) => format!("{shown} = {}: {name} {here}", number(u)),
        _ => format!("{shown} = {}: 値なし（{}）", number(u), why.unwrap_or_else(|| "積分が収束しないか、途中の値が決まりません".into())),
    });
    s.note(if !(a.is_finite() && b.is_finite()) {
        "端の値が決まりません".to_string()
    } else if b < a {
        format!("上端 {} が下端 {} より左なので、右から左へ進みます。軸の上の面積を引き、下の面積を足します", number(b), number(a))
    } else if a == b {
        format!("上端と下端が同じ {} なので、積分は 0 です", number(a))
    } else {
        format!("下端 {} から上端 {} へ、左から右へ進みます。軸の上の面積を足し、下の面積を引きます", number(a), number(b))
    });
    let slope = if there { slope(row, x, r, &f, u, a, b) } else { Err("値が無いので、接線もありません".into()) };
    let said = match slope {
        Ok((k, text)) => {
            // 接線: 点の左右に、見えている幅の 1/6 ずつ
            let half = wide / 6.0 / (1.0 + (k * wide / tall).powi(2)).sqrt();
            s.line(Layer::new(Role::Result, &[at(u - half, value - k * half), at(u + half, value + k * half)]).tone(2).named("接線"));
            format!("接線の傾き {}: {text}", about(k))
        }
        Err(why) => format!("接線の傾き: {why}"),
    };
    s.note(said);
    Ok(s)
}

/// 積分 1 つだけの値（行に積分の外の式があるときも、面積はこれと比べる）
fn inner_value(row: &Row, x: &mut Expander, r: &Reading, u: f64) -> f64 {
    let whole = Expr::Binder { op: "int".into(), var: ALONG.into(), args: vec![r.lower.clone(), r.upper.clone()], body: Box::new(r.body.clone()) };
    let fixed = put(&whole, MOVING, &Expr::Num(u));
    x.scalar(&fixed).ok().and_then(|e| Program::compile_with(&e, &[], row.params).ok()).map_or(f64::NAN, |p| constant(&p))
}

/// 行の値の、動かす文字での傾きと、そのわけ
fn slope(row: &Row, x: &mut Expander, r: &Reading, f: &Curve, u: f64, a: f64, b: f64) -> Result<(f64, String), String> {
    let unknown = || "数値では決められません".to_string();
    let speed = |x: &mut Expander, e: &Expr| -> Result<f64, String> {
        if !e.uses_var(MOVING) {
            return Ok(0.0);
        }
        Ok(Curve::of(row, x, &diff(e), &[MOVING]).map_err(|_| unknown())?.at(&[u]))
    };
    let (da, db) = (speed(x, &r.lower)?, speed(x, &r.upper)?);
    let mut parts = Vec::new();
    let dummy = crate::expand::screen_name(&r.dummy);
    for (c, d, what, sign) in [(b, db, "上端", ""), (a, da, "下端", "− ")] {
        if d == 0.0 {
            continue;
        }
        let Beside::Level(h) = beside(&|t| f.at(&[t, u]), c) else {
            return Err(format!("中身が{what} {dummy} = {} の所で跳ぶか、値が決まらないので、ここの傾きはありません", number(c)));
        };
        parts.push((format!("{sign}中身の{what}での高さ {}{}", number(h), if d == 1.0 { String::new() } else { format!(" × {what}の動く速さ {}", number(d)) }), if sign.is_empty() { h * d } else { -h * d }));
    }
    let simple = !r.body.uses_var(MOVING);
    let only = matches!(&r.whole, Expr::Binder { op, .. } if op == "int");
    if simple && only {
        let text = if parts.is_empty() { "端が動いていません".to_string() } else { parts.iter().map(|p| p.0.clone()).collect::<Vec<_>>().join(" ") };
        return Ok((parts.iter().map(|p| p.1).sum(), text));
    }
    // 積分の外の式・中身にも動かす文字があるときは、右辺の全部を微分する
    let k = Curve::of(row, x, &diff(&r.whole), &[MOVING]).map_err(|_| unknown())?.at(&[u]);
    if !k.is_finite() {
        return Err(unknown());
    }
    Ok((k, if simple { "端の動きの分に、積分の外の式の分を合わせた、右辺全体の微分".into() } else { format!("中身にも {} があるので、端の動きの分と、中身の変わる分の和", crate::expand::screen_name(&r.letter)) }))
}
