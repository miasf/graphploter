//! 0・1 の波形（文書 32 の BA9）: 1 つの文字 t の関数 $h(t)=(x(t)\land y(t))\lor\lnot x(t-2)$ を、段の線で上下に並べる。
//!
//! - いちばん下（高さ 0 と 1）が式の値で、縦の目盛りどおり。入力はその上に 1 本ずつ（高さは並びだけ）
//! - 変わる時刻は、展開した式の場合分けの条件・⌊ ⌋・mod などの境目から求める（1 次式なら正確に）。そこでの値と、間の値を別々に
//!   計算するので、端の開閉（●・○）も、1 点だけ違う所も出る
//! - 「一瞬だけ変わる所」は、遅れを 0 にした式と比べて決める（`fieldnum::waveform::glitches`）

use fieldnum::waveform::{glitches, Run, Wave};

use super::super::walsh::draw::mark;
use super::super::{Row, Shaped};
use crate::breakpoints::Kind;
use crate::equation::format_number;
use crate::eval::{Params, Program};
use crate::expand::{screen_name, Def, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Rel};
use crate::scene::{Act, Action, Frames, Layer, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::value_logic::is_boolean;

/// 上下の波形の間隔（1 本の高さは 1）
const STEP: f64 = 1.7;
/// 見えている範囲の、変わる所の数の上限（これより細かいと、線がつながって読めない）
const MOST: usize = 4000;
/// 端の ●・○ を描く数の上限
const DOTS: usize = 40;
/// ▶ で時刻を進めるコマの数
const FRAMES: usize = 80;
/// 2D で計算する範囲は、見えている範囲のこの倍（画面が、少し動かしても描き直さないように広げて頼む）
const MARGIN: f64 = 1.5;
/// 1 次式でない境目を探す、範囲の分け方の数
const SAMPLES: usize = 4096;

pub(super) fn shape(row: &Row) -> Result<Shaped, String> {
    let Ok(chains) = crate::parser::parse_system_with(row.source, &crate::expand::names()) else { return Ok(Shaped::No) };
    let [chain] = chains.as_slice() else { return Ok(Shaped::No) };
    let (name, var, right) = match (chain.rels.as_slice(), chain.exprs.as_slice()) {
        ([Rel::Eq], [Expr::Apply { name, primes: 0, args }, r]) => match args.as_slice() {
            [Expr::Var(v)] => (Some(name.as_str()), v.clone(), r),
            _ => return Ok(Shaped::No),
        },
        ([Rel::Eq], [Expr::Var(y), r]) if y == "y" => (None, "x".to_string(), r),
        ([], [e]) => (None, String::new(), e),
        _ => return Ok(Shaped::No),
    };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    if let Some(n) = name {
        // この行が定義そのものか（h(t) = … が方程式なら、今までの道）
        if !matches!(defs.get(n), Some(Def::Function { args, .. }) if args.len() == 1 && args[0] == var) {
            return Ok(Shaped::No);
        }
    }
    let Ok(Val::S(body)) = x.val(right) else { return Ok(Shaped::No) };
    if !is_boolean(&body) {
        return Ok(Shaped::No);
    }
    let mut vars = Vec::new();
    body.collect_vars(&mut vars);
    vars.retain(|v| !row.params.contains_key(v));
    let var = match vars.as_slice() {
        [v] if var.is_empty() || *v == var => v.clone(),
        _ => return Ok(Shaped::No),
    };
    let mut shifts = [0.0; 2];
    let ideal = settle(right, &var, &mut x, &mut shifts, 0);
    let [late, early] = shifts;
    let Ok(ideal) = x.scalar(&ideal) else { return Ok(Shaped::No) };
    // 遅れの分だけ外まで見ておく（見えている範囲の端の近くの変わり目も、正しく数えるため）
    let (lo, hi) = (row.view[0], row.view[1]);
    let sheet = Sheet { row, var: &var, lo, hi, from: lo - late, to: hi + early };
    let times = match sheet.cuts(&[&body, &ideal])? {
        Cuts::Found(times, exact) => (times, exact),
        // 0・1 の点にしか値の無い式（¬t）は、変わり目があっても無くても、間の値で分かる
        Cuts::TooMany => {
            if sheet.value(&body, 0.5 * (lo + hi) + 1e-3 * (hi - lo)).is_none() {
                return Ok(Shaped::No);
            }
            let mut s = Scene::new("0・1 の波形");
            s.note(format!("変わる所が {MOST} より多くて描けません。横に拡大すると出ます"));
            return Ok(Shaped::Scene(finish(name, s)));
        }
    };
    let Some(out) = sheet.wave(&body, &times.0) else { return Ok(Shaped::No) };
    let Some(ideal) = sheet.wave(&ideal, &times.0) else { return Ok(Shaped::No) };
    let title = name.map_or_else(|| words(right), |n| format!("{}({})", screen_name(n), screen_name(&var)));
    let title = if title.chars().count() > 24 { "この式".to_string() } else { title };
    // 並べる波形: 入力（と途中の式）
    let mode = row.settings.text("wavelanes").unwrap_or("");
    let mut parts: Vec<(String, Expr)> = Vec::new();
    if mode != "out" {
        collect(right, mode == "all", true, &mut parts);
        parts.retain(|p| p.1.uses_var(&var));
    }
    let mut lanes: Vec<(String, Wave<f64>)> = Vec::new();
    for (text, e) in parts {
        let Ok(e) = x.scalar(&e) else { continue };
        // 入力だけの境目（打ち消し合って式に残らないもの）も足す
        let Cuts::Found(mut own, _) = sheet.cuts(&[&e])? else { continue };
        own.extend(&times.0);
        tidy(&mut own);
        if let Some(w) = sheet.wave(&e, &own) {
            lanes.push((text, w));
        }
    }
    if row.settings.on("waveideal", false) {
        lanes.push(("遅れが 0 なら".into(), ideal.clone()));
    }
    let brief: Vec<Run> = glitches(&out, &ideal, late, early).into_iter().filter(|r| r.to.is_some_and(|e| e.0 >= lo) && r.from.is_some_and(|e| e.0 <= hi)).collect();
    let mut s = Scene::new(if lanes.is_empty() { "0・1 の波形".to_string() } else { format!("0・1 の波形（上に入力など {} 本、最も下が {title}）", lanes.len()) });
    s.note(sheet.changes(&title, &out));
    s.note(sheet.brief(&brief));
    if !times.1 {
        s.note("変わる時刻の一部は、式で解けないので数値で探しました（細かい変わり目は落ちることがあります）");
    }
    if row.draw {
        sheet.draw(&mut s, &title, &lanes, &out, &brief);
    }
    Ok(Shaped::Scene(finish(name, s)))
}

/// 定義の行なら、その名前を覚える
fn finish(name: Option<&str>, s: Scene) -> Scene {
    if let Some(n) = name {
        crate::expand::mark_def_line(n, Some(s.kind.clone()));
        crate::expand::note_used(n);
    }
    s
}

// ---------------------------------------------------------------------------
// 式
// ---------------------------------------------------------------------------

/// 遅れを 0 にした式: 関数の引数 $t-d$ を $t$ に。0・1 の演算で書いた関数は、その中の遅れも（$n(t)=\lnot x(t-2)$ の $n(t)$）。
/// `shifts` は、いちばん大きい遅れと進み（0 以上）
fn settle(e: &Expr, var: &str, x: &mut Expander, shifts: &mut [f64; 2], depth: usize) -> Expr {
    match e {
        Expr::Call(f, args) if crate::value_logic::is_op(*f) => Expr::Call(*f, args.iter().map(|a| settle(a, var, x, shifts, depth)).collect()),
        Expr::Apply { name, primes: 0, args } if args.len() == 1 => {
            let Some((slope, shift)) = x.scalar(&args[0]).ok().and_then(|a| line(&a, var, x.params)).filter(|l| l.0 != 0.0) else { return e.clone() };
            let at = if slope == 1.0 { Expr::Var(var.into()) } else { crate::diff::mul(Expr::Num(slope), Expr::Var(var.into())) };
            let inner = match x.defs.get(name) {
                Some(Def::Function { args, body }) if args.len() == 1 && is_boolean(body) && depth < 16 && !x.defs.returns(name) => Some((args[0].clone(), body.clone())),
                _ => None,
            };
            let mut deeper = [0.0; 2];
            let out = match inner {
                Some((own, body)) => settle(&body, &own, x, &mut deeper, depth + 1).substitute(&|v| (v == own).then(|| at.clone())),
                None => Expr::Apply { name: name.clone(), primes: 0, args: vec![at] },
            };
            // 中の時刻 s = slope·t + shift での遅れ・進みを、t での量に（向きが逆なら入れ替わる）
            let inner = if slope > 0.0 { deeper } else { [deeper[1], deeper[0]] };
            let own = shift / slope;
            shifts[0] = shifts[0].max(inner[0] / slope.abs() - own);
            shifts[1] = shifts[1].max(inner[1] / slope.abs() + own);
            out
        }
        _ => e.clone(),
    }
}

/// 展開した式が `var` の 1 次式なら（傾き, 0 での値）
fn line(e: &Expr, var: &str, params: &Params) -> Option<(f64, f64)> {
    let d = crate::diff::diff(e, var).ok()?;
    if d.uses_var(var) {
        return None;
    }
    let value = |e: &Expr| constant(&e.substitute(&|v| (v == var).then_some(Expr::Num(0.0))), params);
    let (a, b) = (value(&d)?, value(e)?);
    (a.is_finite() && b.is_finite()).then_some((a, b))
}

fn constant(e: &Expr, params: &Params) -> Option<f64> {
    let p = Program::compile_with(e, &[], params).ok()?;
    crate::expand::note_params(p.used_params());
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    Some(crate::eval::as_real(out[0]))
}

/// 入力（0・1 の演算のいちばん外側の引数）と、`all` なら途中の式も。同じ文は 1 回だけ
fn collect(e: &Expr, all: bool, top: bool, out: &mut Vec<(String, Expr)>) {
    let op = match e {
        Expr::Call(f, args) if crate::value_logic::is_op(*f) => Some(args),
        _ => None,
    };
    if let Some(args) = op {
        args.iter().for_each(|a| collect(a, all, false, out));
    }
    if op.is_none() || all && !top {
        let text = words(e);
        let text = if text.chars().count() > 24 { format!("{} 本目", out.len() + 1) } else { text };
        if !out.iter().any(|p| p.0 == text || p.1 == *e) {
            out.push((text, e.clone()));
        }
    }
}

/// 札の文にした式
fn words(e: &Expr) -> String {
    // 積と商の中の和は括弧で包む
    let factor = |e: &Expr| if matches!(e, Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_)) { format!("({})", words(e)) } else { words(e) };
    // 演算の引数の演算は括弧で包む（¬ は包まない）
    let operand = |e: &Expr| if matches!(e, Expr::Call(f, _) if crate::value_logic::is_op(*f) && *f != Func::BNot) { format!("({})", words(e)) } else { words(e) };
    match e {
        Expr::Num(v) => format_number(*v),
        Expr::Var(v) => screen_name(v),
        Expr::Neg(a) => format!("−{}", factor(a)),
        Expr::Bin(BinOp::Add, a, b) => format!("{} + {}", words(a), words(b)),
        Expr::Bin(BinOp::Sub, a, b) => format!("{} − {}", words(a), factor(b)),
        Expr::Bin(BinOp::Mul, a, b) => format!("{}{}", factor(a), factor(b)),
        Expr::Bin(BinOp::Div, a, b) => format!("{}/{}", factor(a), factor(b)),
        Expr::Apply { name, args, .. } => format!("{}({})", screen_name(name), args.iter().map(words).collect::<Vec<_>>().join(", ")),
        Expr::Call(Func::BNot, a) => a.iter().map(|a| format!("¬{}", operand(a))).collect(),
        Expr::Call(f, args) if crate::value_logic::is_op(*f) => {
            let sign = match f {
                Func::BAnd => " ∧ ",
                Func::BOr => " ∨ ",
                Func::BXor => " ⊕ ",
                _ => " ⇒ ",
            };
            args.iter().map(operand).collect::<Vec<_>>().join(sign)
        }
        Expr::Call(Func::Floor, a) if a.len() == 1 => format!("⌊{}⌋", words(&a[0])),
        Expr::Call(f, args) if !f.names().is_empty() => format!("{}({})", f.names()[0], args.iter().map(words).collect::<Vec<_>>().join(", ")),
        _ => "入力の式の札には長すぎる式".into(),
    }
}

// ---------------------------------------------------------------------------
// 変わる時刻と値
// ---------------------------------------------------------------------------

enum Cuts {
    /// 時刻（小さい順）と、全部を式で解けたか
    Found(Vec<f64>, bool),
    TooMany,
}

fn tidy(v: &mut Vec<f64>) {
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() <= 1e-11 * (1.0 + b.abs()));
}

struct Sheet<'a> {
    row: &'a Row<'a>,
    var: &'a str,
    /// 見えている範囲
    lo: f64,
    hi: f64,
    /// 調べる範囲
    from: f64,
    to: f64,
}

impl Sheet<'_> {
    /// 式の値が変わりうる時刻
    fn cuts(&self, list: &[&Expr]) -> Result<Cuts, String> {
        let mut parts = Vec::new();
        list.iter().for_each(|e| crate::breakpoints::collect(e, self.var, &mut parts));
        // 境目のもとになる式は、集める側が 64 個で切る
        let mut exact = parts.len() <= crate::breakpoints::MAX_PARTS;
        let mut out = Vec::new();
        for (g, kind) in &parts {
            match line(g, self.var, self.row.params) {
                Some((a, _)) if a == 0.0 => {}
                Some((a, b)) if *kind == Kind::Integer => {
                    let ends = [a * self.from + b, a * self.to + b];
                    let (first, last) = (ends[0].min(ends[1]).ceil(), ends[0].max(ends[1]).floor());
                    if last - first > MOST as f64 {
                        return Ok(Cuts::TooMany);
                    }
                    let mut k = first;
                    while k <= last {
                        out.push((k - b) / a);
                        k += 1.0;
                    }
                }
                Some((a, b)) => out.push(-b / a),
                None => {
                    exact = false;
                    self.search(g, *kind, &mut out)?;
                }
            }
            if out.len() > 4 * MOST {
                return Ok(Cuts::TooMany);
            }
        }
        out.iter_mut().for_each(|t| *t = crate::relation::order::snap(*t));
        out.retain(|t| *t >= self.from && *t <= self.to);
        tidy(&mut out);
        Ok(if out.len() > MOST { Cuts::TooMany } else { Cuts::Found(out, exact) })
    }

    /// 1 次式でない境目 g = 0（整数をまたぐ所）を、細かく分けて探す
    fn search(&self, g: &Expr, kind: Kind, out: &mut Vec<f64>) -> Result<(), String> {
        let p = self.row.compile(g, &[self.var])?;
        let at = |t: f64| {
            let mut v = [0.0];
            p.eval_batch_real(&[&[t]], &mut v);
            v[0]
        };
        let class = |v: f64| if kind == Kind::Integer { v.floor() } else { v.signum() * f64::from(u8::from(v != 0.0)) };
        let ts: Vec<f64> = (0..=SAMPLES).map(|k| self.from + (self.to - self.from) * k as f64 / SAMPLES as f64).collect();
        let mut vs = vec![0.0; ts.len()];
        p.eval_batch_real(&[&ts], &mut vs);
        for (t, v) in ts.windows(2).zip(vs.windows(2)) {
            if v[1] == 0.0 {
                out.push(t[1]);
            }
            if class(v[0]) == class(v[1]) || !v[0].is_finite() || !v[1].is_finite() {
                continue;
            }
            let (mut a, mut b, start) = (t[0], t[1], class(v[0]));
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                if class(at(m)) == start { a = m } else { b = m }
            }
            out.push(b);
        }
        Ok(())
    }

    /// 時刻 t での値。境目の丸めの誤差を消してから計算する（$t-0.1-0.2$ の 0 を、正や負と見ない）
    fn value(&self, e: &Expr, t: f64) -> Option<bool> {
        let e = settled(&e.substitute(&|v| (v == self.var).then_some(Expr::Num(t))), 1e-11 * (1.0 + t.abs()), self.row.params);
        bit(constant(&e, self.row.params)?)
    }

    /// 波形。0・1 でない値があれば None
    fn wave(&self, e: &Expr, cuts: &[f64]) -> Option<Wave<f64>> {
        let p = self.row.compile(e, &[self.var]).ok()?;
        let mut ends = vec![self.from];
        ends.extend(cuts);
        ends.push(self.to);
        let mut middle: Vec<f64> = ends.windows(2).map(|w| 0.5 * (w[0] + w[1])).collect();
        // 両端の外は範囲の外なので、端のすぐ内側と同じ
        if cuts.first() == Some(&self.from) {
            middle[0] = self.from - 1e-3;
        }
        if cuts.last() == Some(&self.to) {
            *middle.last_mut()? = self.to + 1e-3;
        }
        let read = |ts: &[f64]| {
            let mut v = vec![0.0; ts.len()];
            p.eval_batch_real(&[ts], &mut v);
            v.iter().map(|v| bit(*v)).collect::<Option<Vec<_>>>()
        };
        let between = read(&middle)?;
        // 真ん中がちょうど 0・1 の点でも、ほかの所に値が無ければ波形でない（¬t）
        read(&ends.windows(2).map(|w| w[0] + 0.381966 * (w[1] - w[0])).collect::<Vec<_>>())?;
        let at = cuts.iter().map(|t| self.value(e, *t)).collect::<Option<Vec<_>>>()?;
        Some(Wave { cuts: cuts.to_vec(), at, between })
    }

    // -----------------------------------------------------------------------
    // 文
    // -----------------------------------------------------------------------

    fn t(&self) -> String {
        screen_name(self.var)
    }

    /// 描いた範囲の文
    fn drawn(&self) -> String {
        format!("{} ≤ {} ≤ {}", number(self.lo), self.t(), number(self.hi))
    }

    /// 画面に見えている範囲（だいたい）。名前と ▶ は、この中に置く
    fn window(&self) -> (f64, f64) {
        let (c, half) = (0.5 * (self.lo + self.hi), 0.5 * (self.hi - self.lo) / if self.row.flat { MARGIN } else { 1.0 });
        (c - half, c + half)
    }

    /// 範囲の文「0 ≤ t < 2」「t = 0」
    fn span(&self, r: &Run) -> String {
        let t = self.t();
        let sign = |closed: bool| if closed { "≤" } else { "<" };
        match (r.from, r.to) {
            (Some((a, _)), Some((b, _))) if a == b => format!("{t} = {}", number(a)),
            (Some((a, p)), Some((b, q))) => format!("{} {} {t} {} {}", number(a), sign(p), sign(q), number(b)),
            (Some((a, p)), None) => format!("{} {} {t}", number(a), sign(p)),
            (None, Some((b, q))) => format!("{t} {} {}", sign(q), number(b)),
            (None, None) => format!("描いた {t} の全部"),
        }
    }

    fn changes(&self, title: &str, out: &Wave<f64>) -> String {
        let runs = out.runs();
        let n = out.changes().iter().filter(|t| **t >= self.lo && **t <= self.hi).count();
        if n == 0 {
            let now = runs.iter().find(|r| r.has(0.5 * (self.lo + self.hi))).map_or(0, |r| u8::from(r.value));
            return format!("{title} は {} でいつも {now}", self.drawn());
        }
        format!("{title} は {} で {n} 回変わる", self.drawn())
    }

    /// 1 行に収まる文（遅れのスライダーで有無が変わっても、下の行が動かないように。わけは帯の札に書く）
    fn brief(&self, list: &[Run]) -> String {
        let Some(first) = list.first() else { return "一瞬だけの変化: 無し".into() };
        let more = if list.len() > 1 { format!(" など {} か所", list.len()) } else { String::new() };
        format!("一瞬だけの変化: {} で {}{more}", self.span(first), u8::from(first.value))
    }

    // -----------------------------------------------------------------------
    // 絵
    // -----------------------------------------------------------------------

    /// (横, 高さ) の画面の点
    fn at(&self, t: f64, h: f64) -> P3 {
        if self.row.flat { self.row.place(&[t, h, 0.0]) } else { self.row.place(&[t, 0.0, h]) }
    }

    fn draw(&self, s: &mut Scene, title: &str, lanes: &[(String, Wave<f64>)], out: &Wave<f64>, brief: &[Run]) {
        let count = lanes.len();
        let base = |k: usize| STEP * (count - k) as f64;
        // 一瞬だけ変わる所の帯（いちばん上から下まで）
        let top = STEP * count as f64 + 1.0;
        let mut band = Layer::new(Role::Warn, &[]);
        let mut dots = Vec::new();
        for r in brief {
            let (Some((a, _)), Some((b, _))) = (r.from, r.to) else { continue };
            let (a, b) = (a.max(self.lo), b.min(self.hi));
            if a == b {
                dots.push(self.at(a, f64::from(u8::from(r.value))));
                continue;
            }
            band.pieces.push(band.len() as u32);
            band.tags.push(format!("{} の間だけ {}（遅れが無ければ起きない）", self.span(r), u8::from(r.value)));
            let c = [self.at(a, 0.0), self.at(b, 0.0), self.at(b, top), self.at(a, top)];
            band.points.extend([c[0], c[1], c[2], c[0], c[2], c[3]].iter().flatten());
        }
        if !band.is_empty() {
            s.fill(band);
        }
        for (k, (text, w)) in lanes.iter().enumerate() {
            self.lane(s, text, w, base(k), 1 + (k % 6) as u8);
        }
        self.lane(s, title, out, 0.0, 0);
        self.ends(s, out);
        if !dots.is_empty() {
            s.point(Layer::new(Role::Warn, &dots));
        }
        self.play(s, title, lanes, out, top);
        // 幅が広すぎる・図が画面からはみ出すとき
        let v = &self.row.view;
        let up = if self.row.flat { 2 } else { 4 };
        if v[up] > -0.3 || v[up + 1] < top + 0.6 {
            let half = 0.6 * top.max(3.0);
            let (t, h) = (0.5 * (self.lo + self.hi), 0.5 * top);
            s.actions.push(Action { label: "図が全部入るように動かす".into(), what: Act::Zoom(if self.row.flat { [t, h, 0.0, half] } else { [t, 0.0, h, half] }) });
        }
    }

    /// 波形 1 本: 0 の高さのうすい線・横の線・縦の線・左の名前
    fn lane(&self, s: &mut Scene, text: &str, w: &Wave<f64>, base: f64, tone: u8) {
        let mut l = Layer::new(Role::Main, &[]).tone(tone);
        let mut rise = Vec::new();
        for r in w.runs() {
            let (a, b) = (r.from.map_or(self.lo, |e| e.0).max(self.lo), r.to.map_or(self.hi, |e| e.0).min(self.hi));
            if let Some((t, _)) = r.from.filter(|e| e.0 >= self.lo && e.0 <= self.hi) {
                rise.extend([self.at(t, base), self.at(t, base + 1.0), BREAK]);
            }
            if a >= b {
                continue;
            }
            let h = base + f64::from(u8::from(r.value));
            l.pieces.push(l.len() as u32);
            l.tags.push(format!("{text} = {}（{}）", u8::from(r.value), self.span(&r)));
            l.points.extend([self.at(a, h), self.at(b, h), BREAK].iter().flatten());
        }
        s.line(Layer::new(Role::Faint, &[self.at(self.lo, base), self.at(self.hi, base)]).tone(tone));
        if !rise.is_empty() {
            s.line(Layer::new(Role::Aux, &rise).tone(tone));
        }
        s.line(l);
        // 名前は線の上のすき間に、見えている範囲の左の端から少し入った所へ
        let (a, b) = self.window();
        mark(self.row, s, self.at(a + 0.14 * (b - a), base + 1.02), true, text.into());
        s.arrows.last_mut().expect("今足した").tone = tone;
    }

    /// 式の波形の、変わる所の ●・○
    fn ends(&self, s: &mut Scene, w: &Wave<f64>) {
        let inside: Vec<usize> = (0..w.cuts.len()).filter(|k| w.cuts[*k] >= self.lo && w.cuts[*k] <= self.hi && !(w.at[*k] == w.between[*k] && w.at[*k] == w.between[k + 1])).collect();
        if inside.len() > DOTS {
            return;
        }
        let (mut closed, mut open) = (Vec::new(), Vec::new());
        for k in inside {
            closed.push(self.at(w.cuts[k], f64::from(u8::from(w.at[k]))));
            open.push(self.at(w.cuts[k], f64::from(u8::from(!w.at[k]))));
        }
        for (role, points) in [(Role::Open, open), (Role::Closed, closed)] {
            if !points.is_empty() {
                s.point(Layer::new(role, &points));
            }
        }
    }

    /// ▶: 時刻の縦の線を左から右へ
    fn play(&self, s: &mut Scene, title: &str, lanes: &[(String, Wave<f64>)], out: &Wave<f64>, top: f64) {
        let runs: Vec<(&str, f64, Vec<Run>)> = lanes.iter().enumerate().map(|(k, (n, w))| (n.as_str(), STEP * (lanes.len() - k) as f64, w.runs())).chain([(title, 0.0, out.runs())]).collect();
        let (lo, hi) = self.window();
        let mut times: Vec<f64> = (0..=FRAMES).map(|k| crate::relation::order::snap(lo + (hi - lo) * k as f64 / FRAMES as f64)).collect();
        // 変わる時刻でちょうど止まる
        times.extend(out.cuts.iter().filter(|t| **t > lo && **t < hi).take(2 * FRAMES));
        tidy(&mut times);
        let (mut line, mut dots, mut texts) = (Vec::new(), Vec::new(), Vec::new());
        for t in &times {
            line.extend([self.at(*t, -0.25), self.at(*t, top + 0.1)].iter().flatten().copied());
            let mut words = Vec::new();
            for (name, base, runs) in &runs {
                let v = runs.iter().find(|r| r.has(*t)).map_or(0.0, |r| f64::from(u8::from(r.value)));
                dots.extend(self.at(*t, base + v));
                words.push(format!("{name} = {v}"));
            }
            texts.push(format!("{} = {}: {}", self.t(), number(*t), words.join("、")));
        }
        let l = s.line(Layer::new(Role::Aux, &[self.at(times[0], -0.25), self.at(times[0], top + 0.1)]));
        let first: Vec<P3> = dots[..3 * runs.len()].chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
        let p = s.point(Layer::new(Role::Result, &first));
        s.frames = Some(Frames {
            name: self.t(),
            times,
            at: 0,
            tracks: vec![Track { target: Target::Lines(l), part: Part::All, data: line }, Track { target: Target::Points(p), part: Part::All, data: dots }],
            texts,
        });
    }
}

fn number(v: f64) -> String {
    super::super::signal::num_short(v)
}

fn bit(v: f64) -> Option<bool> {
    if v == 0.0 { Some(false) } else { (v == 1.0).then_some(true) }
}

/// 境目の丸めの誤差を消した式: 場合分けの条件の余裕・sign と ⌊ ⌋ の引数・mod の割り算が、0 や整数から `slack` の中にあれば、ちょうどにする
fn settled(e: &Expr, slack: f64, params: &Params) -> Expr {
    e.rewrite(&|e| {
        let Expr::Call(f, args) = e else { return None };
        let near = |a: &Expr| {
            let a = settled(a, slack, params);
            match constant(&a, params) {
                Some(v) if (v - v.round()).abs() <= slack => Expr::Num(v.round()),
                Some(v) => Expr::Num(v),
                None => a,
            }
        };
        match f {
            Func::Floor | Func::Ceil | Func::Sign | Func::Heaviside | Func::Abs if args.len() == 1 => Some(Expr::Call(*f, vec![near(&args[0])])),
            // 半整数で飛ぶ
            Func::Round if args.len() == 1 => Some(Expr::Call(*f, vec![match near(&crate::diff::mul(Expr::Num(2.0), args[0].clone())) {
                Expr::Num(v) => Expr::Num(0.5 * v),
                _ => args[0].clone(),
            }])),
            Func::Mod if args.len() == 2 => {
                let b = settled(&args[1], slack, params);
                let ratio = near(&Expr::Bin(BinOp::Div, Box::new(args[0].clone()), Box::new(b.clone())));
                match ratio {
                    Expr::Num(v) if v == v.round() => Some(Expr::Call(*f, vec![Expr::Num(v * constant(&b, params)?), b])),
                    _ => Some(Expr::Call(*f, vec![settled(&args[0], slack, params), b])),
                }
            }
            Func::Piece => {
                // [条件の数 k, 厳密の印, 余裕 m₁, …, m_k, 値] の並び
                let mut out: Vec<Expr> = Vec::with_capacity(args.len());
                while out.len() + 2 < args.len() {
                    let pos = out.len();
                    let Expr::Num(k) = args[pos] else { break };
                    out.extend([args[pos].clone(), args[pos + 1].clone()]);
                    out.extend(args.iter().skip(pos + 2).take(k as usize).map(near));
                    out.extend(args.get(pos + 2 + k as usize).map(|v| settled(v, slack, params)));
                }
                out.extend(args.iter().skip(out.len()).map(|v| settled(v, slack, params)));
                Some(Expr::Call(*f, out))
            }
            _ => None,
        }
    })
}
