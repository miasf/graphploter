//! 係数を道に沿って動かしたときの、方程式の根の動きと入れ替わり（根の組みひも・モノドロミー）。
//!
//! - 行: $P(z,t)=0$（$z$ の多項式。係数は $t$ の式）。$t$ の範囲は、同じ行の後ろ $(0\le t\le1)$ か、別の行 $0\le t\le1$・$t\in[0,1]$。
//!   どちらも無ければ、係数が元に戻る長さ（1・2π・2・4π の小さい順）。文字は何でもよい（$w^3=e^{i\theta}$）。宣言 $z\in\mathbb C$ はあってもなくてもよい
//! - 係数を別の行（同じ行の後ろでも）で決める: $c=3e^{it}$・$c(t)=3e^{it}$。2 つの道 $\gamma_1(t)=\dots$・$\gamma_2(t)=\dots$ を順に回るのは
//!   $c=\gamma_1*\gamma_2$（左を先に。$\gamma_1\gamma_2$・$\gamma_1^{-1}$・$(\gamma_1\gamma_2)^2$ も）
//! - 図: 横 2 つが $z$ の平面、縦が $t$。根 1 本ずつ別の色。2D では $z$ の平面の上の軌跡。▶ で根が動く
//! - 係数が別の行の文字 $c$ なら、$c$ の道が、重根をもつ値・根が無限遠へ行く値のまわりを何周したか（[`enclosed`]）。$c$ の行の図には、その値の点
//! - 文: 一周の置換・何周で元に戻るか・いちばん近づいた 2 本の距離・続けた値の式。根が重なる $t$・根が無限遠へ行く $t$ があれば、置換は言わずにその $t$ を言う
//!
//! 根の番号は [`track`] が、刻みごとに確かめて続ける。行は、宣言の書き直し（`declare.rs`）より先に [`find`] が見つけ、`@braids(0)` に替える
//! （[`crate::generic::install`]）。描くのは [`row`]。画面は、使う行（係数・道・範囲の行）を一緒に渡す（web/src/lib/views/braidRows.ts）

pub(crate) mod circuits;
mod enclosed;
pub(crate) mod lifts;
mod track;

use std::cell::RefCell;
use std::f64::consts::{PI, TAU};

use super::{note_sliders, split_outside, Row, Shaped};
use crate::equation::coord_index;
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Tok};
use crate::scene::{Act, Action, Frames, Label, Layer, Part as Of, Role, Scene, Target, Track, BREAK};
use crate::timing::{self, Resumed};
use enclosed::Around;
use num_complex::Complex64 as C;
use track::{closest, same_roots, Kind, Part, Walk};

/// 書き直した行の文
const MARK: &str = "@braids(0)";
/// 描く点の、区切りの数の目安・▶ のコマの数
const FINE: f64 = 480.0;
const FRAMES: usize = 120;

/// 道 1 つ（係数を決める $t$ の式）
#[derive(Debug, Clone)]
struct Loop {
    /// 画面に出す名前（γ₁）
    label: String,
    forward: Part,
}

/// 読んだ行
#[derive(Debug, Clone)]
struct Reading {
    /// 根の文字・動かす文字（画面に出す形）
    unknown: String,
    name: String,
    loops: Vec<Loop>,
    /// 回る順: 道の番号と、逆向きか
    order: Vec<(usize, bool)>,
    /// $c=\gamma_1*\gamma_2$ と書いた道の並びか
    word: bool,
    /// 係数の文字のままの方程式と、その文字の道
    around: Option<Around>,
    notes: Vec<String>,
    /// 使った名前・行（変わったら計算し直す）
    names: Vec<String>,
    lines: Vec<String>,
}

#[derive(Debug, Clone)]
enum Own {
    Braid(Box<Reading>),
    /// 係数の行 $c=3e^{it}$（使う行の読みと、係数の値の道）
    Path { name: String, parts: Vec<Part>, used: Box<Reading> },
    /// 範囲の行 $0\le t\le1$
    Span { name: String, unknown: String },
}

thread_local! {
    static FOUND: RefCell<Option<Own>> = const { RefCell::new(None) };
}

// ---------------------------------------------------------------------------
// 行を読む
// ---------------------------------------------------------------------------

/// 等式の行を左右に（関係が = 1 つだけのとき）
fn equation(text: &str) -> Option<(&str, &str)> {
    let (l, r) = text.split_once('=')?;
    (!l.ends_with(['<', '>', ':']) && !text.contains(['<', '>', '≠', '≤', '≥', '∈', '∉', '⇒', '⇔', '∣', '⦃', '∧', '∨', '¬', '\'', '…', '⟦', '×', ';', '"']) && !r.contains('=')).then_some((l, r))
}

fn parts_of(line: &str) -> Vec<String> {
    split_outside(line, ',').unwrap_or_default().into_iter().map(|a| a.text).collect()
}

/// 名前 1 つの文
fn single(text: &str) -> Option<String> {
    let s = Scan::new(text)?;
    match (s.len_tokens(), s.tok(0)?) {
        (1, Tok::Var(v)) => Some(v.clone()),
        _ => None,
    }
}

/// 範囲の文 `0<=t<=1`・`1>=t>=0`・`t∈[0,1]` の、文字と両端
fn range(text: &str, params: &Params) -> Option<(String, f64, f64)> {
    let value = |t: &str| crate::equation::eval_constant_complex(t, params).ok().filter(|v| v.im == 0.0 && v.re.is_finite()).map(|v| v.re);
    let (name, a, b) = if let Some((n, set)) = text.split_once('∈') {
        let inner = set.trim().strip_prefix('[').and_then(|s| s.strip_suffix(']'))?;
        let ends = parts_of(inner);
        let [a, b] = ends.as_slice() else { return None };
        (single(n)?, value(a)?, value(b)?)
    } else {
        let less = text.contains('<');
        if less == text.contains('>') {
            return None;
        }
        let t: Vec<String> = text.split(if less { '<' } else { '>' }).map(|p| p.trim_start_matches('=').to_string()).collect();
        let [a, n, b] = t.as_slice() else { return None };
        let (a, b) = if less { (a, b) } else { (b, a) };
        (single(n)?, value(a)?, value(b)?)
    };
    (a < b && !params.contains_key(&name)).then_some((name, a, b))
}

/// 名前を決める行 `c=…`・`c(t)=…`（後ろに範囲が付いてもよい）
struct Given {
    name: String,
    arg: Option<String>,
    body: String,
    span: Option<(String, f64, f64)>,
    line: String,
}

/// 右辺が、道の名前 γ₁, γ₂, … だけの積か（$z=\gamma_1*\gamma_2$。ほかの $z=\dots$ は面・値の行）
fn looped(body: &str) -> bool {
    Scan::new(body).is_some_and(|s| {
        let n = s.names();
        !n.is_empty() && n.iter().all(|n| n.trim_end_matches(|c: char| c.is_ascii_digit()) == "gamma") && !(0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Rel(_) | Tok::Comma)))
    })
}

fn given(line: &str, params: &Params) -> Option<Given> {
    let parts = parts_of(line);
    let (first, rest) = parts.split_first()?;
    // 範囲つきの道 γ(t)=e^{it}, 0≤t≤2π は、範囲の入った場合分けの文で届く
    let (left, body) = equation(first).or_else(|| first.split_once('=').filter(|(_, b)| b.trim().starts_with("@cases(")))?;
    let s = Scan::new(left)?;
    let Tok::Var(name) = s.tok(0)? else { return None };
    let arg = match s.len_tokens() {
        1 => None,
        4 if s.tok(1) == Some(&Tok::LParen) && s.tok(3) == Some(&Tok::RParen) => match s.tok(2)? {
            Tok::Var(a) => Some(a.clone()),
            _ => return None,
        },
        _ => return None,
    };
    if params.contains_key(name) || coord_index(name).is_some() && !looped(body) {
        return None;
    }
    let cased = body.trim().strip_prefix("@cases(").and_then(|b| b.strip_suffix(')')).map(parts_of).filter(|v| v.len() == 2 && arg.is_some());
    let cased = cased.and_then(|v| Some((v[0].clone(), range(&v[1], params).filter(|r| Some(&r.0) == arg.as_ref())?)));
    if let Some((own, span)) = cased.filter(|_| rest.is_empty()) {
        return Some(Given { name: name.clone(), arg, body: own, span: Some(span), line: line.into() });
    }
    let spans: Vec<_> = rest.iter().map(|r| range(r, params)).collect::<Option<_>>()?;
    (spans.len() < 2).then(|| Given { name: name.clone(), arg, body: body.trim().into(), span: spans.into_iter().next(), line: line.into() })
}

/// 数・文字・四則・累乗・関数だけの式（番号つきの名前 $X_t$・Σ・∫・行列などのある行は、ほかの機能の行。展開すると、乱数などの状態に触る）
fn parse(text: &str) -> Option<Expr> {
    crate::parser::parse_with(text, &crate::expand::names()).ok().filter(simple)
}

fn simple(e: &Expr) -> bool {
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => simple(a),
        Expr::Bin(_, a, b) => simple(a) && simple(b),
        Expr::Call(_, args) => args.iter().all(simple),
        Expr::Apply { primes, args, .. } => *primes == 0 && args.iter().all(simple),
        _ => false,
    }
}

/// 複素数・実数と宣言した文字
pub(super) fn declared(lines: &[&str]) -> (Vec<String>, Vec<String>) {
    let (mut complex, mut real) = (Vec::new(), Vec::new());
    for line in lines.iter().filter(|l| l.contains('∈') && !l.contains(['=', '<', '>', '∣', '⦃'])) {
        let line = line.trim_start();
        let line = if line.starts_with("@declared(") { line.split_once(')').map_or("", |x| x.1) } else { line };
        let mut waiting: Vec<String> = Vec::new();
        for part in parts_of(line) {
            let Some((names, base)) = part.split_once('∈') else {
                waiting.push(part);
                continue;
            };
            let names = names.trim();
            let bare = |t: &str| t.trim().trim_start_matches('(').trim_end_matches(')').to_string();
            let mut own: Vec<String> = std::mem::take(&mut waiting);
            let tuple = names.starts_with('(');
            own.extend(if tuple { parts_of(&bare(names)) } else { vec![names.to_string()] });
            let base = base.trim();
            // ℂ^(2)×ℝ は ℂ, ℂ, ℝ
            let opened = |b: &'_ str| match b.trim().split_once('^') {
                Some((s, n)) => vec![s.trim().to_string(); n.trim_matches(['(', ')', ' ']).parse::<usize>().map_or(0, |n| n.min(own.len()))],
                None => vec![b.trim().to_string()],
            };
            let kinds: Vec<String> = if tuple { base.split('×').flat_map(opened).collect() } else { vec![base.to_string(); own.len()] };
            for (n, k) in own.iter().filter_map(|n| single(n)).zip(kinds) {
                match k.as_str() {
                    "ℂ" => complex.push(n),
                    "ℝ" | "[-∞,∞]" => real.push(n),
                    _ => {}
                }
            }
        }
    }
    (complex, real)
}

/// 道の並び `γ₁*γ₂`・`(γ₁γ₂)^2`・`γ₁^{-1}`（名前は、引数 1 つの関数の行）。左から先に回る
fn word(body: &str, known: &dyn Fn(&str) -> bool) -> Option<Vec<(String, bool)>> {
    let s = Scan::new(body)?;
    let mut k = 0;
    let out = product(&s, &mut k, known)?;
    (k == s.len_tokens()).then_some(out)
}

fn product(s: &Scan, k: &mut usize, known: &dyn Fn(&str) -> bool) -> Option<Vec<(String, bool)>> {
    let mut out: Vec<(String, bool)> = Vec::new();
    loop {
        let mut one = match s.tok(*k)? {
            // γ₁(t) は、道でなく値
            Tok::Var(v) if known(v) && s.tok(*k + 1) != Some(&Tok::LParen) => {
                *k += 1;
                vec![(v.clone(), false)]
            }
            Tok::LParen => {
                *k += 1;
                let inner = product(s, k, known)?;
                if s.tok(*k) != Some(&Tok::RParen) {
                    return None;
                }
                *k += 1;
                inner
            }
            _ => return None,
        };
        if s.tok(*k) == Some(&Tok::Caret) {
            *k += 1;
            let open = s.tok(*k) == Some(&Tok::LParen);
            *k += usize::from(open);
            let back = s.tok(*k) == Some(&Tok::Minus);
            *k += usize::from(back);
            let Some(Tok::Num(n)) = s.tok(*k) else { return None };
            *k += 1;
            if open {
                if s.tok(*k) != Some(&Tok::RParen) {
                    return None;
                }
                *k += 1;
            }
            if n.fract() != 0.0 || !(1.0..1e4).contains(n) {
                return None;
            }
            if back {
                one.reverse();
                one.iter_mut().for_each(|x| x.1 = !x.1);
            }
            one = std::iter::repeat_n(one, *n as usize).flatten().collect();
        }
        out.extend(one);
        match s.tok(*k) {
            Some(Tok::Star | Tok::Ast) => *k += 1,
            Some(Tok::Var(_) | Tok::LParen) => {}
            _ => return Some(out),
        }
    }
}

/// 一覧の行と、スライダーの値
struct World<'a> {
    lines: Vec<&'a str>,
    params: &'a Params,
}

/// 係数を式に入れていく途中
#[derive(Default)]
struct Filled {
    names: Vec<String>,
    lines: Vec<String>,
    spans: Vec<(String, f64, f64)>,
}

impl World<'_> {
    /// 名前 `n` を決める行（行の中の条件 `extra` が先）
    fn given(&self, n: &str, extra: &[String]) -> Option<Given> {
        // 左辺に名前の頭の字の無い行は、読まずに飛ばす
        let head = n.chars().next()?;
        let may = |l: &&str| l.split_once('=').is_some_and(|(h, _)| h.len() < 40 && h.contains(head));
        extra.iter().map(String::as_str).chain(self.lines.iter().copied()).filter(may).find_map(|l| given(l, self.params).filter(|g| g.name == n))
    }

    /// 式の中の、ほかの行の決めた文字（$c=3e^{it}$・$c(t)=3e^{it}$）を、その式に替える。`keep` は替えない
    fn fill(&self, e: &Expr, extra: &[String], keep: &str, trail: &mut Vec<String>, out: &mut Filled) -> Option<Expr> {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        let mut put: Vec<(String, Expr)> = Vec::new();
        for n in names.iter().filter(|n| *n != keep && !self.params.contains_key(*n)) {
            let Some(g) = self.given(n, extra) else { continue };
            // 自分自身を使う決め方
            if trail.contains(n) {
                return None;
            }
            trail.push(n.clone());
            let body = self.fill(&parse(&g.body)?, extra, keep, trail, out)?;
            trail.pop();
            out.names.push(n.clone());
            out.lines.push(g.line.clone());
            out.spans.extend(g.span);
            put.push((n.clone(), body));
        }
        Some(if put.is_empty() { e.clone() } else { e.substitute(&|v| put.iter().find(|p| p.0 == v).map(|p| p.1.clone())) })
    }

    /// 展開した式と、決まっていない文字
    fn open(&self, e: &Expr) -> Option<(Expr, Vec<String>)> {
        let e = crate::expand::expand(e, self.params).ok()?;
        if matches!(e, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
            return None;
        }
        let mut free = Vec::new();
        e.collect_vars(&mut free);
        free.retain(|v| !self.params.contains_key(v));
        Some((e, free))
    }

    /// 文字 `t` の範囲（その場に書いたもの、無ければ範囲だけの行。行の文も）
    fn span(&self, t: &str, near: &[(String, f64, f64)]) -> Option<(f64, f64, Option<String>)> {
        near.iter().find(|s| s.0 == t).map(|s| (s.1, s.2, None)).or_else(|| {
            self.lines.iter().find_map(|l| {
                let l = l.trim_start();
                let l = if l.starts_with("@within(") { l.split_once(')')?.1 } else { l };
                if !l.contains(['<', '>', '∈']) {
                    return None;
                }
                parts_of(l).iter().find_map(|p| range(p, self.params).filter(|r| r.0 == t)).map(|r| (r.1, r.2, Some(l.to_string())))
            })
        })
    }

    /// 式 `p`（文字は `z` と `t`）の道。範囲が無ければ、係数が元に戻る長さ
    fn part(&self, p: &Expr, z: &str, t: &str, span: Option<(f64, f64)>, notes: &mut Vec<String>) -> Option<Part> {
        if let Some((a, b)) = span {
            return Part::new(p, z, t, self.params, a, b);
        }
        let one = Part::new(p, z, t, self.params, 0.0, 1.0)?;
        let back = [1.0, TAU, 2.0, 2.0 * TAU].into_iter().find(|w| [0.0, 0.137, 0.618, 1.9, 4.3].iter().all(|x| same_roots(&one.at_time(*x), &one.at_time(x + w))))?;
        notes.push(format!("{} の範囲の行が無いので、係数が元に戻る 0 ≤ {0} ≤ {} にしました", shown(t), number(back)));
        Some(one.over(0.0, back))
    }

    /// 根を追う行 $P(z,t)=0$ なら、その読み
    fn read(&self, line: &str) -> Option<Reading> {
        // 早い帰り道: 等式の無い行・ほかの機能の印の行・微分方程式
        if !line.contains('=') || line.trim_start().starts_with(['@', '⦃', '[']) || line.contains(['\n', '⦃', '⟦', '\'', '∀', '∃', '⇒', '⇔', '∧', '∨']) {
            return None;
        }
        let parts = parts_of(line);
        let (first, rest) = parts.split_first()?;
        let (l, r) = equation(first)?;
        let mut near: Vec<(String, f64, f64)> = Vec::new();
        let mut extra: Vec<String> = Vec::new();
        for p in rest {
            if let Some(s) = range(p, self.params) {
                near.push(s);
            } else if given(p, self.params).is_some() {
                extra.push(p.clone());
            } else if !(p.contains('∈') && declared(&[p]).0.len() == 1) {
                return None;
            }
        }
        // 名前を決める行 c = 3e^{it}・f(z) = z² + 1 は、方程式ではない（値を別の行が決めている P(z,t) = 0 は方程式）
        if given(first, self.params).is_some() || self.defines(l, r) {
            return None;
        }
        let (mut complex, mut real) = declared(&self.lines);
        let (c, d) = declared(rest.iter().map(String::as_str).collect::<Vec<_>>().as_slice());
        complex.extend(c);
        real.extend(d);
        let whole = Expr::Bin(BinOp::Sub, Box::new(parse(l)?), Box::new(parse(r)?));
        let mut raw = Vec::new();
        whole.collect_vars(&mut raw);
        // 早い帰り道: 動く文字も、ほかの行が決めた文字も無い式
        let usual = |v: &str| matches!(v, "t" | "theta" | "s" | "phi" | "tau" | "u");
        let loose: Vec<&String> = raw.iter().filter(|v| !self.params.contains_key(*v)).collect();
        if loose.is_empty() || !loose.iter().any(|v| usual(v) || near.iter().any(|s| s.0 == **v) || self.given(v, &extra).is_some() || self.span(v, &[]).is_some()) {
            return None;
        }
        // 道の並び c = γ₁*γ₂ の文字
        let known = |n: &str| self.given(n, &extra).is_some_and(|g| g.arg.is_some());
        let words: Vec<(String, Vec<(String, bool)>, String)> = raw
            .iter()
            .filter(|n| !self.params.contains_key(*n))
            .filter_map(|n| {
                let g = self.given(n, &extra).filter(|g| g.arg.is_none() && g.span.is_none())?;
                word(&g.body, &known).map(|w| (n.clone(), w, g.line))
            })
            .collect();
        let mut filled = Filled::default();
        filled.lines.push(line.into());
        let mut notes = Vec::new();
        // 根の文字と動かす文字を、使う文字から決める
        let choose = |free: &[String], near: &[(String, f64, f64)]| -> Option<(String, String)> {
            let [a, b] = free else { return None };
            let moving = |v: &String| !complex.contains(v) && (near.iter().any(|s| s.0 == *v) || self.span(v, &[]).is_some());
            let usual = |v: &String| !complex.contains(v) && usual(v);
            let pick = |f: &dyn Fn(&String) -> bool| match (f(a), f(b)) {
                (true, false) => Some((b.clone(), a.clone())),
                (false, true) => Some((a.clone(), b.clone())),
                _ => None,
            };
            pick(&moving).or_else(|| pick(&usual)).or_else(|| pick(&|v| !complex.contains(v)))
        };
        let (unknown, name, loops, order, around);
        match words.as_slice() {
            [] => {
                let e = self.fill(&whole, &extra, "", &mut Vec::new(), &mut filled)?;
                let (e, free) = self.open(&e)?;
                near.append(&mut filled.spans);
                let (z, t) = choose(&free, &near)?;
                let span = self.span(&t, &near);
                // 実数の座標 t の宣言 (z,t) ∈ ℂ×ℝ があって範囲の無い行は、今までどおり、見えている所の全部の曲線
                if span.is_none() && real.contains(&t) || real.contains(&z) {
                    return None;
                }
                filled.lines.extend(span.iter().filter_map(|s| s.2.clone()));
                let part = self.part(&e, &z, &t, span.map(|s| (s.0, s.1)), &mut notes)?;
                around = raw.iter().filter(|n| !self.params.contains_key(*n) && self.given(n, &extra).is_some()).find_map(|c| self.around(&whole, &extra, c, &z, &[(Expr::Var(c.clone()), &t, &part)]));
                (unknown, name) = (z, t);
                loops = vec![Loop { label: String::new(), forward: part }];
                order = vec![(0, false)];
            }
            [(c, steps, from)] => {
                filled.lines.push(from.clone());
                filled.names.push(c.clone());
                let mut found: Vec<(String, String, Loop)> = Vec::new();
                let mut letter = None;
                let mut bodies: Vec<Expr> = Vec::new();
                for (n, _) in steps {
                    if found.iter().any(|f| f.0 == *n) {
                        continue;
                    }
                    let g = self.given(n, &extra)?;
                    let body = parse(&g.body)?;
                    let e = whole.substitute(&|v| (v == c).then(|| body.clone()));
                    let mut own = Filled::default();
                    let (e, free) = self.open(&self.fill(&e, &extra, "", &mut Vec::new(), &mut own)?)?;
                    let t = g.arg.clone()?;
                    let z = match free.as_slice() {
                        [a, b] if *a == t => b.clone(),
                        [a, b] if *b == t => a.clone(),
                        // 動かない道 γ(t) = 1
                        [a] if *a != t => a.clone(),
                        _ => return None,
                    };
                    if letter.get_or_insert(z.clone()) != &z {
                        return None;
                    }
                    let near: Vec<_> = g.span.iter().cloned().chain(own.spans).chain(near.iter().cloned()).collect();
                    let span = self.span(&t, &near);
                    filled.lines.extend(span.iter().filter_map(|s| s.2.clone()));
                    filled.lines.push(g.line.clone());
                    filled.lines.extend(own.lines);
                    filled.names.extend(own.names);
                    filled.names.push(n.clone());
                    let part = self.part(&e, &z, &t, span.map(|s| (s.0, s.1)), &mut notes)?;
                    found.push((n.clone(), t, Loop { label: shown(n), forward: part }));
                    bodies.push(body);
                }
                unknown = letter?;
                let paths: Vec<_> = bodies.into_iter().zip(&found).map(|(b, (_, t, l))| (b, t.as_str(), &l.forward)).collect();
                around = self.around(&whole, &extra, c, &unknown, &paths);
                name = found.first()?.1.clone();
                order = steps.iter().map(|(n, back)| (found.iter().position(|f| f.0 == *n).unwrap_or(0), *back)).collect();
                loops = found.into_iter().map(|f| f.2).collect();
            }
            _ => return None,
        }
        let all: Vec<Part> = loops.iter().map(|l| l.forward.clone()).collect();
        let (d, form) = (track::degree(&all), track::written_degree(&all[0]));
        if d < 2 {
            return None;
        }
        // 複素数と書いていない文字は、係数に実数でない値があるか、z・w のときだけ
        if !complex.contains(&unknown) {
            let real = all.iter().all(|p| [0.137, 0.618, 0.853].iter().all(|u| p.at_time(p.from + u * (p.to - p.from)).iter().all(|c| c.im == 0.0)));
            if real && !matches!(unknown.as_str(), "z" | "w") {
                return None;
            }
            notes.push(format!("{} は複素数と読みました", shown(&unknown)));
        }
        let loops = loops.into_iter().map(|l| Loop { forward: l.forward.up_to(d), ..l }).collect();
        if d < form {
            notes.push(format!("{form} 次の係数はいつも 0 なので、{d} 次方程式です"));
        }
        Some(Reading { unknown: shown(&unknown), name: shown(&name), loops, order, word: !words.is_empty(), around, notes, names: filled.names, lines: filled.lines })
    }

    /// 係数の文字 `c` のままの方程式と、道ごとの `c` の値（式・動く文字・範囲の元の道）
    fn around(&self, whole: &Expr, extra: &[String], c: &str, z: &str, paths: &[(Expr, &str, &Part)]) -> Option<Around> {
        // c を決める行があるので、展開で開かれない名前に替えておく
        let held = "#c";
        let e = self.fill(whole, extra, c, &mut Vec::new(), &mut Filled::default())?;
        let (equation, free) = self.open(&e.substitute(&|v| (v == c).then(|| Expr::Var(held.into()))))?;
        if free.len() != 2 || !free.iter().any(|v| v == held) || !free.iter().any(|v| v == z) {
            return None;
        }
        let one = |(body, t, part): &(Expr, &str, &Part)| -> Option<Part> {
            let e = Expr::Bin(BinOp::Sub, Box::new(Expr::Var("#p".into())), Box::new(body.clone()));
            let (e, _) = self.open(&self.fill(&e, extra, "", &mut Vec::new(), &mut Filled::default())?)?;
            Part::new(&e, "#p", t, self.params, part.from, part.to)
        };
        Some(Around { name: shown(c), equation, unknown: z.into(), letter: held.into(), paths: paths.iter().map(one).collect::<Option<_>>()? })
    }

    /// 関数の定義 `P(z,t)=…` か（右辺が引数の文字を使う）
    fn defines(&self, l: &str, r: &str) -> bool {
        let Some(s) = Scan::new(l) else { return false };
        let (Some(Tok::Var(head)), Some(Tok::LParen)) = (s.tok(0), s.tok(1)) else { return false };
        if s.close(1).is_none_or(|c| c + 1 != s.len_tokens()) || self.params.contains_key(head) || coord_index(head).is_some() {
            return false;
        }
        let args = s.names();
        Scan::new(r).is_some_and(|b| b.names().iter().any(|n| args[1..].contains(n)))
    }
}

/// 行の文 `given`（書き直す前）が、根を追う行・その係数の行・範囲の行なら、書き直した文。定義の表を入れた後に呼ぶ
pub(crate) fn find(src: &str, given: &str, params: &Params) -> Option<String> {
    FOUND.with(|f| *f.borrow_mut() = None);
    let own = given.trim();
    if own.is_empty() || !own.contains(['=', '<', '>', '∈']) || own.starts_with(['@', '⦃']) || own.contains('\n') {
        return None;
    }
    let lines: Vec<&str> = src.lines().filter(|l| !l.trim().is_empty()).collect();
    // 自分の行でなかったときに、試し読みの注を残さない
    let found = crate::expand::isolated(|| {
        let world = World { lines: lines.iter().copied().filter(|l| l.trim() != own).collect(), params };
        world.read(own).map(|r| Own::Braid(Box::new(r))).or_else(|| {
            let all = World { lines: lines.iter().copied().chain(std::iter::once(own)).collect(), params };
            all.companion(own)
        })
    })?;
    FOUND.with(|f| *f.borrow_mut() = Some(found));
    Some(MARK.into())
}

impl World<'_> {
    /// 根を追う行が使う、係数の行・範囲の行
    fn companion(&self, own: &str) -> Option<Own> {
        let span = parts_of(own).iter().map(|p| range(p, self.params)).collect::<Option<Vec<_>>>().and_then(|v| v.into_iter().next());
        let path = given(own, self.params).filter(|g| g.arg.is_none());
        if span.is_none() && path.is_none() {
            return None;
        }
        let used = self.lines.iter().filter(|l| l.trim() != own).filter_map(|l| self.read(l)).find(|r| r.lines.iter().any(|l| l.trim() == own))?;
        if let Some((name, ..)) = span {
            return Some(Own::Span { name: shown(&name), unknown: used.unknown });
        }
        let g = path?;
        // 係数の値の道: 1 次式 #p − c の根
        let whole = Expr::Bin(BinOp::Sub, Box::new(Expr::Var("#p".into())), Box::new(Expr::Var(g.name.clone())));
        let mut parts = Vec::new();
        if used.word {
            for (k, back) in &used.order {
                let l = &used.loops[*k];
                let from = self.lines.iter().filter_map(|l| given(l, self.params)).find(|x| x.arg.is_some() && shown(&x.name) == l.label)?;
                let e = whole.substitute(&|v| (v == g.name).then(|| parse(&from.body)).flatten());
                let (e, _) = self.open(&self.fill(&e, &[], "", &mut Vec::new(), &mut Filled::default())?)?;
                let p = Part::new(&e, "#p", &from.arg?, self.params, l.forward.from, l.forward.to)?;
                parts.push(if *back { p.over(p.to, p.from) } else { p });
            }
        } else {
            let (e, free) = self.open(&self.fill(&whole, &[], "", &mut Vec::new(), &mut Filled::default())?)?;
            let t = free.iter().find(|v| *v != "#p")?;
            let f = &used.loops[0].forward;
            parts.push(Part::new(&e, "#p", t, self.params, f.from, f.to)?);
        }
        Some(Own::Path { name: shown(&g.name), parts, used: Box::new(used) })
    }
}

// ---------------------------------------------------------------------------
// 文
// ---------------------------------------------------------------------------

fn shown(name: &str) -> String {
    let digits = name.len() - name.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let (head, n) = name.split_at(name.len() - digits);
    let head = crate::expand::screen_name(head.trim_end_matches('_'));
    format!("{head}{}", n.chars().map(|c| char::from_u32('₀' as u32 + c as u32 - '0' as u32).unwrap_or(c)).collect::<String>())
}

/// 分数・π の分数倍で書ける数（書けなければ None）
fn plain(v: f64) -> Option<String> {
    let fraction = |x: f64| (1..=60).map(|q| ((x * q as f64).round(), q)).find(|(p, q)| (x - p / *q as f64).abs() <= 4e-14 * x.abs().max(1.0));
    let sign = if v < 0.0 { "−" } else { "" };
    let over = |p: String, q: i32| if q == 1 { format!("{sign}{p}") } else { format!("{sign}{p}/{q}") };
    if let Some((p, q)) = fraction(v.abs()) {
        return Some(if p == 0.0 { "0".into() } else { over(format!("{p}"), q) });
    }
    let (p, q) = fraction(v.abs() / PI)?;
    Some(over(if p == 1.0 { "π".into() } else { format!("{p}π") }, q))
}

/// 小数点以下 9 桁に丸めた数が、分母の小さい分数なら、その文
fn near_plain(v: f64) -> Option<String> {
    let (p, q) = (1..=60).map(|q| ((v * q as f64).round(), q)).find(|(p, q)| (v - p / *q as f64).abs() <= 2e-9)?;
    plain(p / q as f64)
}

fn number(v: f64) -> String {
    plain(v).unwrap_or_else(|| crate::limit::number_text(v))
}

/// 「= 1/2」か「≈ 0.34657」
fn told(v: f64) -> String {
    plain(v).map_or_else(|| format!("≈ {}", crate::limit::number_text(v)), |t| format!("= {t}"))
}

fn complex(z: C, scale: f64) -> String {
    let clean = |x: f64| if x.abs() < 1e-9 * scale { 0.0 } else { (x * 1e9).round() / 1e9 };
    let (a, b) = (clean(z.re), clean(z.im));
    let number = |v: f64| near_plain(v).unwrap_or_else(|| number(v));
    let imaginary = |b: f64| match number(b) {
        t if t == "1" => "i".to_string(),
        t if t.contains('/') => format!("({t})i"),
        t => format!("{t}i"),
    };
    match (a == 0.0, b == 0.0) {
        (_, true) => number(a),
        (true, _) if b < 0.0 => format!("−{}", imaginary(-b)),
        (true, _) => imaginary(b),
        _ if b < 0.0 => format!("{} − {}", number(a), imaginary(-b)),
        _ => format!("{} + {}", number(a), imaginary(b)),
    }
}

/// 巡回の並び（小さい番号から。動かない番号は書かない）
fn cycles(p: &[usize]) -> Vec<Vec<usize>> {
    let mut seen = vec![false; p.len()];
    let mut out = Vec::new();
    for k in 0..p.len() {
        let mut one = Vec::new();
        let mut j = k;
        while !seen[j] {
            seen[j] = true;
            one.push(j);
            j = p[j];
        }
        if one.len() > 1 {
            out.push(one);
        }
    }
    out
}

fn cycle_text(p: &[usize]) -> String {
    let c = cycles(p);
    if c.is_empty() {
        return "恒等置換".into();
    }
    c.iter().map(|c| format!("({})", c.iter().map(|k| (k + 1).to_string()).collect::<Vec<_>>().join(" "))).collect()
}

/// 「(1 3 2)、3 周で元に戻る」
fn told_cycles(p: &[usize], unit: &str) -> String {
    match turns(p) {
        1 => "は恒等置換（入れ替わらない）".into(),
        n => format!(" {}、{n} {unit}元に戻る", cycle_text(p)),
    }
}

/// 何回くり返すと元に戻るか（巡回の長さの最小公倍数）
fn turns(p: &[usize]) -> u128 {
    let gcd = |mut a: u128, mut b: u128| {
        while b > 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    cycles(p).iter().fold(1, |m, c| m / gcd(m, c.len() as u128) * c.len() as u128)
}

fn inverse(p: &[usize]) -> Vec<usize> {
    let mut out = vec![0; p.len()];
    p.iter().enumerate().for_each(|(i, j)| out[*j] = i);
    out
}

/// 先に `p`、後で `q`
fn then(p: &[usize], q: &[usize]) -> Vec<usize> {
    p.iter().map(|j| q[*j]).collect()
}

/// 終わりの根が、始めの何番の位置に来たか
fn permutation(start: &[C], end: &[C]) -> Option<Vec<usize>> {
    let gap = closest(start).0;
    let p: Vec<usize> = end.iter().map(|z| (0..start.len()).min_by(|a, b| (start[*a] - z).norm().total_cmp(&(start[*b] - z).norm())).unwrap_or(0)).collect();
    let near = end.iter().zip(&p).all(|(z, j)| (start[*j] - z).norm() <= 0.25 * gap);
    let mut seen = p.clone();
    seen.sort_unstable();
    (near && seen.iter().enumerate().all(|(k, j)| k == *j)).then_some(p)
}

/// 始めの根の並べ方: 根の平均から見た向きの順（同じ向きなら近い順）
fn ordered(z: &[C]) -> Vec<usize> {
    let middle = z.iter().sum::<C>() / z.len() as f64;
    let scale = z.iter().map(|v| (v - middle).norm()).fold(0.0, f64::max);
    let angle = |k: usize| {
        let v = z[k] - middle;
        if v.norm() <= 1e-9 * scale {
            return 0.0;
        }
        let a = v.im.atan2(v.re).rem_euclid(TAU);
        // 丸めで 0 の少し下になった向きは 0
        if a > TAU - 1e-7 { 0.0 } else { (a * 1e7).round() / 1e7 }
    };
    let mut out: Vec<usize> = (0..z.len()).collect();
    out.sort_by(|a, b| angle(*a).total_cmp(&angle(*b)).then((z[*a] - middle).norm().total_cmp(&(z[*b] - middle).norm())));
    out
}

/// 範囲の中の、くり返しの数（係数が 1/m の長さで元に戻る、いちばん大きい m。動かない係数は 1）
fn rounds(part: &Part, steps: usize) -> usize {
    let length = part.to - part.from;
    let probe: Vec<f64> = (1..=7).map(|k| (k as f64 * 0.618_033_988_749_894_8).fract()).collect();
    let at = |u: f64| part.at_time(part.from + u * length);
    if probe.iter().all(|u| same_roots(&at(*u), &at(0.0))) {
        return 1;
    }
    (2..=(steps / 4).max(1)).rev().find(|m| probe.iter().all(|u| same_roots(&at(u * (1.0 - 1.0 / *m as f64)), &at(u * (1.0 - 1.0 / *m as f64) + 1.0 / *m as f64)))).unwrap_or(1)
}

/// 続けた値の式。$\alpha(z-c)^d=\beta(t)$ で、$\beta/\alpha$ が $Ae^{i\omega t}$ の形のとき
fn formula(r: &Reading, w: &Walk, d: usize) -> Option<String> {
    let part = &r.loops[0].forward;
    let middle = |z: &[C]| z.iter().sum::<C>() / d as f64;
    let start = &w.samples.first()?.z;
    let (c, size) = (middle(start), (start[0] - middle(start)).norm());
    // どの点でも、中心が同じで、正 d 角形に並び、大きさが同じ
    let regular = |z: &[C]| {
        let v = (z[0] - c).powu(d as u32);
        (middle(z) - c).norm() <= 1e-9 * size && ((z[0] - c).norm() - size).abs() <= 1e-9 * size && z.iter().all(|w| ((w - c).powu(d as u32) - v).norm() <= 1e-8 * v.norm())
    };
    if size == 0.0 || !w.samples.iter().all(|s| regular(&s.z)) {
        return None;
    }
    // 根 1 本の向きは、刻みごとに半周より小さく動く
    let mut angle = vec![0.0];
    for s in w.samples.windows(2) {
        angle.push(angle[angle.len() - 1] + ((s[1].z[0] - c) / (s[0].z[0] - c)).arg());
    }
    let speed = angle[angle.len() - 1] / (part.to - part.from);
    if speed == 0.0 || !w.samples.iter().zip(&angle).all(|(s, a)| (a - speed * (s.t - part.from)).abs() <= 1e-8) {
        return None;
    }
    let whole = speed * d as f64;
    let omega = plain((whole * 1e11).round() / 1e11).or_else(|| plain((whole / PI * 1e11).round() / 1e11 * PI))?;
    // k = 1 の始めの向き（d 倍したもの）
    let first = ((start[0] - c).arg() - speed * part.from) * d as f64;
    let first = first - TAU * (first / TAU).round();
    let snapped = |x: f64| [0.0, x].into_iter().chain((1..=24).map(|q| (x / PI * q as f64).round() * PI / q as f64)).find(|y| (x - y).abs() < 1e-9 && plain(*y).is_some());
    let first = match snapped(first) {
        Some(0.0) => String::new(),
        Some(x) if x < 0.0 => format!(" − {}", number(-x)),
        Some(x) => format!(" + {}", number(x)),
        None if first < 0.0 => format!(" − {}", number(-first)),
        None => format!(" + {}", number(first)),
    };
    let term = match omega.as_str() {
        "1" => r.name.clone(),
        "−1" => format!("−{}", r.name),
        o => format!("{o}·{}", r.name),
    };
    let radius = plain((size * 1e11).round() / 1e11).or_else(|| {
        // 大きさの d 乗がきれいな数
        let p = plain((size.powi(d as i32) * 1e10).round() / 1e10)?;
        let close = (p.parse::<f64>().ok()?.powf(1.0 / d as f64) - size).abs() < 1e-11 * size;
        close.then(|| if d == 2 { format!("√{p}") } else { format!("{p}^(1/{d})") })
    });
    let radius = match radius {
        Some(t) if t == "1" => String::new(),
        Some(t) => t,
        None => crate::limit::number_text(size),
    };
    let scale = size.max(c.norm());
    let c = if c.norm() <= 1e-9 * scale { String::new() } else { format!("{} + ", complex(c, scale)) };
    Some(format!("k 番の根は {}ₖ({}) = {c}{radius}exp(i({term}{first} + 2π(k−1))/{d})", r.unknown, r.name))
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// `@braids(0)` の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    if row.source != MARK {
        return Ok(Shaped::No);
    }
    let Some(own) = FOUND.with(|f| f.borrow().clone()) else { return Ok(Shaped::No) };
    let using = |r: &Reading| {
        r.names.iter().for_each(|n| crate::expand::note_used(n));
        r.lines.iter().for_each(|l| note_sliders(l, row.params));
    };
    match own {
        Own::Braid(r) => {
            using(&r);
            braid(row, &r).map(Shaped::Scene)
        }
        Own::Span { name, unknown } => Ok(Shaped::Scene(Scene::new(format!("{name} の範囲（{unknown} の方程式の根を追う道で使います）")))),
        Own::Path { name, parts, used } => {
            using(&used);
            Ok(Shaped::Scene(path(row, &name, &parts, &used)))
        }
    }
}

/// 係数の動く道
fn path(row: &Row, name: &str, parts: &[Part], used: &Reading) -> Scene {
    let ends = |p: &Part, t: f64| {
        let a = p.at_time(t);
        -a[0] / a[1]
    };
    let (start, end) = (ends(&parts[0], parts[0].from), parts.last().map_or(C::new(0.0, 0.0), |p| ends(p, p.to)));
    let mut points = Vec::new();
    let mut size = start.norm();
    for p in parts {
        for k in 0..=FINE as usize {
            let z = ends(p, p.from + (p.to - p.from) * k as f64 / FINE);
            size = size.max(z.norm());
            points.push(if z.re.is_finite() && z.im.is_finite() { row.place(&[z.re, z.im, 0.0]) } else { BREAK });
        }
    }
    let closed = (start - end).norm() <= 1e-9 * size.max(1.0);
    let order = if used.word { format!("、{} の順", order_text(used, &used.order)) } else { String::new() };
    let mut s = Scene::new(format!("係数 {name} の動く道（{name} の平面{order}。{}。{} の方程式の根を追う行で使います）", if closed { "閉じた道" } else { "閉じていない道" }, used.unknown));
    s.line(Layer::new(Role::Main, &points));
    s.point(Layer::new(Role::Result, &[row.place(&[start.re, start.im, 0.0])]));
    // 重根をもつ値・根が無限遠へ行く値（この文字の方程式のときだけ）
    if let Some(list) = used.around.as_ref().filter(|a| a.name == name).and_then(|a| enclosed::specials(a, row.params)) {
        for far in [false, true] {
            let own: Vec<_> = list.iter().filter(|x| x.far == far).map(|x| row.place(&[x.at.re, x.at.im, 0.0])).collect();
            if !own.is_empty() {
                s.point(Layer::new(if far { Role::Aux } else { Role::Warn }, &own).named(if far { "根が無限遠へ行く値" } else { "重根をもつ値" }));
            }
        }
    }
    s
}

fn order_text(r: &Reading, order: &[(usize, bool)]) -> String {
    // 同じ道の続きはまとめる
    let mut runs: Vec<(usize, bool, usize)> = Vec::new();
    for (k, back) in order {
        match runs.last_mut() {
            Some(l) if (l.0, l.1) == (*k, *back) => l.2 += 1,
            _ => runs.push((*k, *back, 1)),
        }
    }
    let one = |(k, back, n): &(usize, bool, usize)| format!("{}{}{}", r.loops[*k].label, if *back { " の逆" } else { "" }, if *n > 1 { format!(" を {n} 回") } else { String::new() });
    runs.iter().map(one).collect::<Vec<_>>().join(" → ")
}

/// 道を最後まで追う（途中で区切られたら、`done` が偽のまま）
fn walked(row: &Row, what: &str, parts: &[Part]) -> Walk {
    let key = row.key(&format!("braids:{what}:{parts:?}"));
    let mut w = match timing::resume::<Walk>(&key) {
        Resumed::Done(w) | Resumed::Paused(w) => {
            timing::save(&key, w.clone(), w.done);
            return w;
        }
        Resumed::Continue(w) => w.unwrap_or_default(),
    };
    let job = timing::job();
    w.run(parts, || job.out_of_time());
    timing::save(&key, w.clone(), w.done);
    w
}

/// 道 1 つを一周した置換（閉じていて、特別な所が無いとき）
fn around(row: &Row, part: &Part, start: &[C]) -> Option<Vec<usize>> {
    if !same_roots(&part.at_time(part.from), &part.at_time(part.to)) {
        return None;
    }
    let w = walked(row, "one", std::slice::from_ref(part));
    if !w.done || !w.stops.is_empty() {
        return None;
    }
    // 番号は、始めの根 `start` の番号
    let own = permutation(start, &w.samples.first()?.z)?;
    let end = permutation(start, &w.samples.last()?.z)?;
    let mut out = vec![0; own.len()];
    own.iter().zip(end).for_each(|(i, j)| out[*i] = j);
    Some(out)
}

fn stop_text(r: &Reading, s: &track::Stop) -> String {
    let place = if r.word { format!("{} の ", r.loops[r.order[s.part].0].label) } else { String::new() };
    let t = format!("{place}{} {}", r.name, told(s.t));
    match s.kind {
        Kind::Merge(z) => format!("{t} で根が重なる（{} {}）", r.unknown, {
            let text = complex(z, z.norm().max(1.0));
            if text.contains('.') { format!("≈ {text}") } else { format!("= {text}") }
        }),
        Kind::Lead => format!("{t} で先頭の係数が 0 になり、根が無限遠へ行く"),
        Kind::Pole => format!("{t} で係数が無限大になる"),
        Kind::Jump => format!("{t} で係数が飛ぶ"),
        Kind::Unsure => format!("{t} の近くで根が近づきすぎて、どちらがどちらかを数値では確かめられない"),
    }
}

fn braid(row: &Row, r: &Reading) -> Result<Scene, String> {
    let parts: Vec<Part> = r.order.iter().map(|(k, back)| (&r.loops[*k].forward, back)).map(|(p, back)| if *back { p.over(p.to, p.from) } else { p.clone() }).collect();
    let d = parts[0].at_time(parts[0].from).len() - 1;
    let range = if r.word {
        format!("道 {} の順", order_text(r, &r.order))
    } else {
        format!("{} ≤ {} ≤ {}", number(parts[0].from), r.name, number(parts[0].to))
    };
    let title = format!("{} の {d} 次方程式の根 {d} 本の動き（組みひも。{range}）", r.unknown);
    if !row.draw {
        return Ok(Scene::new(title));
    }
    for (k, p) in parts.windows(2).enumerate() {
        if !same_roots(&p[0].at_time(p[0].to), &p[1].at_time(p[1].from)) {
            let name = |k: usize| format!("{}{}", r.loops[r.order[k].0].label, if r.order[k].1 { " の逆" } else { "" });
            return Err(format!("{} の終わりの点と {} の始めの点が違うので、続けて回れません（道の端をそろえてください）", name(k), name(k + 1)));
        }
    }
    if track::repeated(&parts) {
        return Err(format!("どの {} でも重なっている根があるので、1 本ずつ追えません（重なった因子を 1 つにした式にしてください）", r.name));
    }
    let mut w = walked(row, "all", &parts);
    let Some(first) = w.samples.first() else { return Err(format!("どの {} でも根が決まりません", r.name)) };
    let by = ordered(&first.z);
    w.samples.iter_mut().for_each(|s| s.z = by.iter().map(|k| s.z[*k]).collect());
    let mut s = Scene::new(title.clone());
    let closed = same_roots(&parts[0].at_time(parts[0].from), &parts[parts.len() - 1].at_time(parts[parts.len() - 1].to));
    let clean = w.stops.is_empty();
    let start = w.samples[0].z.clone();
    let end = w.samples[w.samples.len() - 1].z.clone();
    if !w.done {
        let t = w.samples[w.samples.len() - 1].t;
        timing::note_unfinished(&format!("{} {} まで", r.name, told(t)));
        s.kind = format!("{title}: 途中まで（置換は、最後まで追ってから）");
    }
    // 1 行目: 置換
    let whole = if w.done && clean && closed { permutation(&start, &end) } else { None };
    if w.done {
        let mut said: Vec<String> = Vec::new();
        for t in w.stops.iter().map(|x| stop_text(r, x)) {
            if !said.contains(&t) {
                said.push(t);
            }
        }
        let list = |v: &[String]| if v.len() > 6 { format!("{}、… 全部で {} か所", v[..6].join("、"), v.len()) } else { v.join("、") };
        match &whole {
            _ if !clean => {
                s.kind = format!("{title}: {}。番号が決まらないので、置換は言えません", list(&said));
                s.note(format!("{}そこより先の色は、近い根どうしをつないだだけのもの", if closed { "道は閉じているが、途中で根を見分けられない。" } else { "" }));
            }
            _ if !closed => {
                s.kind = format!("{title}: 係数が元に戻らない道なので、置換はありません");
                s.note(numbering(r, &w));
            }
            None => {
                s.kind = format!("{title}: 終わりの根を始めの根と対応させられませんでした");
                s.note(numbering(r, &w));
            }
            Some(p) if r.word => {
                s.kind = format!("{title}: 置換{}", told_cycles(p, "回くり返すと"));
                s.note(numbering(r, &w));
            }
            Some(p) => {
                let m = rounds(&parts[0], w.samples.len());
                let one = if m == 1 { Some(p.clone()) } else { single_turn(&parts[0], &w, &start, m) };
                match one {
                    Some(q) => {
                        let more = if m > 1 { format!("。この範囲は {m} 周で、合わせて {}", cycle_text(p)) } else { String::new() };
                        s.kind = format!("{title}: 一周の置換{}{more}", told_cycles(&q, "周で"));
                        s.note(numbering(r, &w));
                    }
                    None => {
                        s.kind = format!("{title}: 置換{}", told_cycles(p, "周で"));
                        s.note(numbering(r, &w));
                    }
                }
            }
        }
        // 2 行目: いちばん近づいた 2 本
        match track::nearest_approach(&parts, &w) {
            Some((dist, k, t, i, j)) if clean => {
                let place = if r.word { format!("{} の ", r.loops[r.order[k].0].label) } else { String::new() };
                let steady = w.samples.iter().all(|x| (closest(&x.z).0 - dist).abs() <= 1e-9 * dist);
                let at = if steady { "いつも同じ".to_string() } else { format!("{place}{} {} の {} 番と {} 番", r.name, told(t), i + 1, j + 1) };
                s.note(format!("2 本の間の最小の距離は {}（{at}）", told((dist * 1e12).round() / 1e12)));
            }
            _ if w.stops.iter().any(|x| matches!(x.kind, Kind::Merge(_))) => s.note("2 本の間の最小の距離は 0（重なる）"),
            _ => s.note("2 本の間の最小の距離は、この道では決まりません"),
        }
        // 3 行目: 続けた値の式・逆向き・道ごとの置換
        if r.word {
            s.note(orders(row, r, &start, whole.as_deref()));
        } else {
            s.note(match (formula(r, &w, d).filter(|_| clean), &whole) {
                (Some(f), _) => f,
                (None, Some(p)) => format!("逆向きに回ると {}", cycle_text(&inverse(p))),
                _ => "置換を言うには、途中で根が重ならず、係数が元に戻る道にしてください".into(),
            });
        }
    }
    if let Some(a) = r.around.as_ref().filter(|_| w.done) {
        s.note(if clean && closed { circled(row, r, a, &w) } else { format!("{} の道が閉じていないか、途中で根を見分けられないので、何のまわりを何周したかは決まりません", a.name) });
    }
    r.notes.iter().for_each(|n| s.note(n));
    if w.sampled {
        s.note("係数の動く幅を式から押さえられない関数があるので、番号は細かい刻みの標本で確かめた（近似）");
    }
    draw(row, r, &parts, &w, &mut s);
    Ok(s)
}

/// 係数の文字 c が、何のまわりを何周したかの文（いつも 1 行）。特別な値を求められなければ、根の差の積の 0 のまわりを数える
fn circled(row: &Row, r: &Reading, a: &Around, w: &Walk) -> String {
    // 判別式 a^{2n−2}Π(z_i−z_j)² のうち、根の差の積が 0 のまわりを回る数。どの刻みでも、差の向きは 1/4 周より小さく動く
    let d = w.samples[0].z.len();
    let mut angle = 0.0;
    for s in w.samples.windows(2).filter(|s| s[1].joined) {
        for i in 0..d {
            (0..i).for_each(|j| angle += 2.0 * ((s[1].z[i] - s[1].z[j]) / (s[0].z[i] - s[0].z[j])).arg());
        }
    }
    let total = (angle / TAU).round() as i64;
    let parity = if total % 2 == 0 { "偶数なので、置換は 2 つの入れ替えの偶数個の積" } else { "奇数なので、置換は 2 つの入れ替えの奇数個の積" };
    let plain = format!("根の差の 2 乗の積 Π({0}ᵢ − {0}ⱼ)² は、0 のまわりを {total} 周（{parity}）", r.unknown).replace('-', "−");
    let Some(list) = enclosed::specials(a, row.params) else { return plain };
    let all: Option<Vec<(i64, &enclosed::Special)>> = list.iter().map(|s| enclosed::turns(&a.paths, &r.order, s.at).map(|n| (n, s))).collect();
    let Some(all) = all else { return plain };
    let one = |s: &enclosed::Special| {
        let t = complex(s.at, s.at.norm().max(1.0));
        format!("{}{}", if t.contains('.') { "≈" } else { "" }, t)
    };
    let kind = |far: bool| if far { "根が無限遠へ行く値" } else { "重根をもつ値" };
    let part = |far: bool, inside: bool| -> Option<String> {
        let v: Vec<&(i64, &enclosed::Special)> = all.iter().filter(|x| x.1.far == far && (x.0 != 0) == inside).collect();
        if v.is_empty() {
            return None;
        }
        let list: Vec<String> = v.iter().map(|(n, s)| if inside { format!("{}（{n} 周）", one(s)).replace('-', "−") } else { one(s) }).collect();
        Some(format!("{} {}", kind(far), list.join("、")))
    };
    let join = |inside: bool| [part(false, inside), part(true, inside)].into_iter().flatten().collect::<Vec<_>>().join("、");
    let (inner, outer) = (join(true), join(false));
    let count = all.iter().filter(|x| x.0 != 0).count();
    let name = &a.name;
    match (list.is_empty(), inner.is_empty(), outer.is_empty()) {
        (true, ..) => format!("重根をもつ {name}・根が無限遠へ行く {name} は無いので、どう回っても入れ替わりません"),
        // 回った数が 0 でも、行って戻る順によっては入れ替わる（2 つの道の交換子）ので、置換のことは言わない
        (_, true, _) => format!("{name} が回った数は、{outer} のどのまわりも、合わせて 0 周"),
        (_, _, true) => format!("{name} がまとめて回ったのは {count} つ: {inner}。ほかに特別な {name} はありません"),
        _ => format!("{name} がまとめて回ったのは {count} つ: {inner}。回っていないのは、{outer}"),
    }
}

/// 番号の付け方の文
fn numbering(r: &Reading, w: &Walk) -> String {
    let t = if r.word { "道の始めの点".to_string() } else { format!("{} = {} ", r.name, number(w.samples[0].t)) };
    format!("番号は、{t}の根を、根の平均から見た向きの順に 1 から付けた。(1 2) は、1 番が 2 番の始めの位置へ行くこと。どの刻みでも、根の動きは次の根までの距離の 1/4 より小さい")
}

/// 範囲が m 周のときの、1 周の置換
fn single_turn(part: &Part, w: &Walk, start: &[C], m: usize) -> Option<Vec<usize>> {
    let to = part.from + (part.to - part.from) / m as f64;
    let near = w.samples.iter().take_while(|s| (s.t - part.from).abs() <= (to - part.from).abs()).last()?;
    permutation(start, &track::carry(part, near.t, to, &near.z)?)
}

/// 道ごとの置換と、逆の順に回ったときの置換
fn orders(row: &Row, r: &Reading, start: &[C], whole: Option<&[usize]>) -> String {
    let each: Vec<Option<Vec<usize>>> = r.loops.iter().map(|l| around(row, &l.forward, start)).collect();
    let alone = |l: &Loop, p: &Option<Vec<usize>>| match p {
        Some(p) => format!("{} だけなら {}", l.label, cycle_text(p)),
        None if !same_roots(&l.forward.at_time(l.forward.from), &l.forward.at_time(l.forward.to)) => format!("{} だけでは閉じた道でない", l.label),
        None => format!("{} だけの置換は決まらない", l.label),
    };
    let told: Vec<String> = r.loops.iter().zip(&each).map(|(l, p)| alone(l, p)).collect();
    let compose = |order: &[(usize, bool)]| -> Option<Vec<usize>> {
        order.iter().try_fold((0..start.len()).collect::<Vec<_>>(), |p, (k, back)| {
            let q = each[*k].as_ref()?;
            Some(if *back { then(&p, &inverse(q)) } else { then(&p, q) })
        })
    };
    let reversed: Vec<(usize, bool)> = r.order.iter().rev().copied().collect();
    let other = compose(&reversed);
    // 1 つずつの置換をつないだものが、続けて追ったものと同じか
    let agrees = compose(&r.order).as_deref() == whole;
    let last = match (whole, other) {
        (Some(p), Some(q)) if agrees && reversed != r.order => {
            let same = if p == q.as_slice() { "同じ" } else { "順番で違う" };
            format!("。逆の順 {} だと {}（{same}）", order_text(r, &reversed), cycle_text(&q))
        }
        _ => String::new(),
    };
    format!("{}{last}", told.join("、"))
}

fn draw(row: &Row, r: &Reading, parts: &[Part], w: &Walk, s: &mut Scene) {
    let d = w.samples[0].z.len();
    let total: f64 = parts.iter().map(Part::length).sum();
    // 縦: 道 1 つなら t。道の並びなら、道 1 つごとに 1（t の長さが違う道もあるので）
    let height = |part: usize, t: f64| if r.word { part as f64 + (t - parts[part].from).abs() / parts[part].length() } else { t };
    let tall = height(parts.len() - 1, parts[parts.len() - 1].to) - height(0, parts[0].from);
    // 間を細かくした点（高さ・根・前とつながるか）
    let mut fine: Vec<(f64, Vec<C>, bool)> = Vec::new();
    for (k, here) in w.samples.iter().enumerate() {
        if let Some(back) = k.checked_sub(1).map(|j| &w.samples[j]).filter(|b| here.joined && b.part == here.part) {
            let n = ((here.s - back.s) / (total / FINE)).ceil() as usize;
            for j in 1..n {
                let u = j as f64 / n as f64;
                let guess: Vec<C> = back.z.iter().zip(&here.z).map(|(a, b)| a + (b - a) * u).collect();
                if let Some(z) = track::roots(&parts[here.part].at_time(back.t + (here.t - back.t) * u), Some(&guess)).filter(|z| z.iter().zip(&guess).all(|(a, b)| (a - b).norm() <= closest(&guess).0)) {
                    fine.push((height(here.part, back.t + (here.t - back.t) * u), z, true));
                }
            }
        }
        // 特別な所の近くの、とても細かい刻みは間引く
        let h = height(here.part, here.t);
        let skip = here.joined && k + 1 < w.samples.len() && fine.last().is_some_and(|f| h - f.0 < tall / (8.0 * FINE) && f.1.iter().zip(&here.z).all(|(a, b)| (a - b).norm() < 2e-3 * (1.0 + b.norm())));
        if !skip {
            fine.push((h, here.z.clone(), here.joined));
        }
    }
    let place = |z: C, h: f64| if z.norm() < 1e6 { row.place(&[z.re, z.im, h]) } else { BREAK };
    let mut size: f64 = 1e-3;
    let (mut lo, mut hi) = (C::new(f64::INFINITY, f64::INFINITY), C::new(f64::NEG_INFINITY, f64::NEG_INFINITY));
    for k in 0..d {
        let mut points = Vec::new();
        for (h, z, joined) in &fine {
            if !joined && !points.is_empty() {
                points.push(BREAK);
            }
            points.push(place(z[k], *h));
        }
        let layer = Layer::new(Role::Main, &points).tone((k % 240) as u8);
        s.line(if d <= 12 { layer.named(&format!("{} 番", k + 1)) } else { layer });
    }
    // 図の広さは、無限遠へ行く根に引きずられないように、始めと終わりと真ん中あたりの根で
    let mut sizes: Vec<f64> = fine.iter().map(|f| f.1.iter().map(|z| z.norm()).fold(0.0, f64::max)).collect();
    sizes.sort_by(f64::total_cmp);
    let usual = 1.5 * sizes[sizes.len() * 9 / 10].max(1e-6);
    for z in fine.iter().flat_map(|f| &f.1).filter(|z| z.norm() <= usual) {
        lo = C::new(lo.re.min(z.re), lo.im.min(z.im));
        hi = C::new(hi.re.max(z.re), hi.im.max(z.im));
    }
    if !lo.re.is_finite() {
        (lo, hi) = (C::new(-1.0, -1.0), C::new(1.0, 1.0));
    }
    size = size.max(0.5 * (hi.re - lo.re)).max(0.5 * (hi.im - lo.im));
    let (first, last) = (&fine[0], &fine[fine.len() - 1]);
    s.point(Layer::new(Role::Aux, &first.1.iter().map(|z| place(*z, first.0)).collect::<Vec<_>>()));
    if d <= 60 {
        for (k, z) in first.1.iter().enumerate() {
            s.labels.push(Label { at: place(*z, first.0), text: (k + 1).to_string(), role: Role::Main });
        }
        if !row.flat {
            for (k, z) in last.1.iter().enumerate() {
                s.labels.push(Label { at: place(*z, last.0), text: (k + 1).to_string(), role: Role::Main });
            }
        }
    }
    let merged: Vec<_> = w
        .stops
        .iter()
        .filter_map(|x| {
            let Kind::Merge(z) = x.kind else { return None };
            Some(place(z, height(x.part, x.t)))
        })
        .collect();
    if !merged.is_empty() {
        s.point(Layer::new(Role::Warn, &merged).named("重なる所"));
    }
    // ▶: 根が動く（道の並びでは、1.5 が 2 つ目の道の真ん中）
    let frames = if row.coarse { FRAMES / 4 } else { FRAMES };
    let mut data = Vec::new();
    let mut times = Vec::new();
    let mut j = 0;
    for k in 0..=frames {
        let h = first.0 + (last.0 - first.0) * k as f64 / frames as f64;
        while j + 1 < fine.len() && fine[j + 1].0 <= h {
            j += 1;
        }
        let z: Vec<C> = match fine.get(j + 1).filter(|n| n.2 && n.0 > fine[j].0) {
            Some(n) => fine[j].1.iter().zip(&n.1).map(|(a, b)| a + (b - a) * ((h - fine[j].0) / (n.0 - fine[j].0))).collect(),
            None => fine[j].1.clone(),
        };
        times.push(h);
        // 遠くへ行った根は、縁の外の点に
        data.extend(z.iter().flat_map(|z| {
            let z = if z.norm() < 1e6 { *z } else { z / z.norm() * 1e6 };
            row.place(&[z.re, z.im, h])
        }));
    }
    let start: Vec<[f64; 3]> = data[..3 * d].chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let dots = s.point(Layer::new(Role::Result, &start));
    if last.0 > first.0 {
        s.frames = Some(Frames { name: if r.word { "道".into() } else { r.name.clone() }, times, at: 0, tracks: vec![Track { target: Target::Points(dots), part: Of::All, data }], ..Default::default() });
    }
    let middle = 0.5 * (lo + hi);
    let tall = 0.5 * (last.0 - first.0);
    let at = row.place(&[middle.re, middle.im, first.0 + tall]);
    let half = 1.25 * if row.flat { size } else { size.max(tall) };
    s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([at[0], at[1], at[2], half]) });
}

/// 多項式（係数は低い次数から）の根の全部。重なった根は √ε ほど離れて求まる
pub(super) fn roots_of(a: &[C]) -> Option<Vec<C>> {
    track::roots(a, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_are_written_from_the_smallest() {
        assert_eq!(cycle_text(&[2, 0, 1]), "(1 3 2)");
        assert_eq!(cycle_text(&[1, 0, 3, 2]), "(1 2)(3 4)");
        assert_eq!(cycle_text(&[0, 1]), "恒等置換");
        assert_eq!(turns(&[1, 0, 3, 4, 2]), 6);
        assert_eq!(then(&[1, 0, 2], &[0, 2, 1]), vec![2, 0, 1]);
        assert_eq!(inverse(&[2, 0, 1]), vec![1, 2, 0]);
    }

    /// 確率過程・Σ・微分の行は、展開もしない（展開すると、乱数の状態が進んで、その行の図が変わった）
    #[test]
    fn rows_of_other_features_are_not_expanded() {
        for t in ["dX_(t)", "(-((X_(t))/(5))-2Y_(t))dt+b dW_(t)", "@sum(n,1,3) z^(n)", "z'", "(z,t)"] {
            assert!(parse(t).is_none(), "{t}");
        }
        assert!(parse("z^(3)-3z+2e^(2 pi it)").is_some());
    }

    #[test]
    fn numbers_are_written_plainly() {
        assert_eq!(number(0.5), "1/2");
        assert_eq!(number(4.0 * PI), "4π");
        assert_eq!(number(-PI / 3.0), "−π/3");
        assert_eq!(told(0.123456789), "≈ 0.12346");
    }
}
