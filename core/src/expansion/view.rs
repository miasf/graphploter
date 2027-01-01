//! テイラー展開の行の、見せ方（⚙ で選んだときだけ。選ばなければ、今までの道のまま）。
//!
//! | ⚙ の鍵 | 値 |
//! |---|---|
//! | `tyshow` | `whole` 元の式・`term` 選んだ 1 項・`sum` 足した所まで（行に書いたまま）・`gap` 元の式 − 足した所まで |
//! | `tyk` | 選んだ項の次数（無ければ、足した中でいちばん高い次数） |
//! | `tymono` | その次数の混合項 `2,1`（無ければ、その次数の全部） |
//! | `tyrange` | 無限に足したときに収束する範囲を重ねる |
//! | `tycenter` | 中心をつまみにする（数・スライダーに書き戻す） |
//! | `tyaxis` | `u`: 横の軸を $u=\varphi(x)-\varphi(a)$ にする（別の関数の冪での展開だけ） |
//!
//! 読む行は `z=Taylor(f,(x,y),(a,b),n)` と、定義の式のまま書いた $\sum_{k=0}^N\frac1{k!}D^kf(a)[h,\dots,h]$・$\sum_{\lvert\alpha\rvert\le N}$・
//! $\sum_{k=0}^N\frac{f^{(k)}(a)}{k!}(x-a)^k$（どれも同じ [`Row`] にする）。4 つの見せ方は、同じ左辺の式を書き直して今までの道で描くので、
//! 図の位置・目盛り・色の帯は変わらない

use fieldnum::trees::CollectTree as _;
use super::reach::{neat, radius_in, Reach};
use crate::critical::num_text;
use crate::exact::term::Term;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::scene::{Layer, Role, Scene, BREAK};
use crate::views::{Arg, Row, Shaped};

/// 展開の行 1 つ
struct Expansion {
    /// 左辺（`z=`。無ければ空）
    head: String,
    /// 展開する関数の文と、書いた所
    f: String,
    /// 変数。別の関数の冪なら空
    vars: Vec<String>,
    /// 別の関数 $\varphi(x)$ の文
    phi: Option<String>,
    /// 中心の文（組なら組のまま）と、行の中の場所
    center: Arg,
    order: String,
    /// 変数に入れる点（$a+h$ の形で書いた行。無ければ変数のまま）
    at: String,
}

fn squeezed(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// `(…)` の全体を囲む括弧を外す
fn bare(t: &str) -> &str {
    let t = t.trim();
    let whole = |s: &Scan| s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) && s.arguments(0, s.len_tokens() - 1).len() == 1;
    if Scan::new(t).is_some_and(|s| whole(&s)) { bare(&t[1..t.len() - 1]) } else { t }
}

fn single(t: &str) -> Option<String> {
    let s = Scan::new(t.trim())?;
    match (s.len_tokens(), s.tok(0)) {
        (1, Some(Tok::Var(v))) => Some(v.clone()),
        _ => None,
    }
}

/// `@taylor(…)` の引数
fn call(text: &str, offset: usize) -> Option<(Vec<Arg>, usize)> {
    let s = Scan::new(text)?;
    matches!(s.tok(0), Some(Tok::Op(o)) if o == "taylor").then_some(())?;
    let end = s.close(1)?;
    let inside = s.chars(s.end(1), s.start(end));
    let from = offset + s.end(1);
    Some((crate::views::split_args(&inside)?.into_iter().map(|a| Arg { at: a.at + from, ..a }).collect(), end + 1))
}

impl Expansion {
    fn new(head: String, args: &[Arg], at: String) -> Option<Expansion> {
        let [f, vars, center, order, rest @ ..] = args else { return None };
        // いちばん低い次数を書いた行・混合項だけの行は、もう選んである
        if order.text.trim().starts_with('(') && Scan::new(order.text.trim()).is_some_and(|s| s.arguments(0, s.len_tokens() - 1).len() > 1) || rest.iter().any(|a| a.text.trim() != "0") {
            return None;
        }
        let names: Vec<String> = match single(&vars.text) {
            Some(v) => vec![v],
            None => {
                let s = Scan::new(vars.text.trim())?;
                let group = s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1);
                let parts = if group { s.arguments(0, s.len_tokens() - 1) } else { Vec::new() };
                if parts.len() > 1 { parts.iter().map(|p| single(p)).collect::<Option<_>>()? } else { Vec::new() }
            }
        };
        let named = names.len() == 1 && crate::expand::function_arity(&names[0]) == Some(1);
        let phi = (names.is_empty() || named).then(|| if named { format!("{}(x)", vars.text.trim()) } else { vars.text.clone() });
        Some(Expansion { head, f: f.text.clone(), vars: if phi.is_some() { Vec::new() } else { names }, phi, center: center.clone(), order: order.text.trim().into(), at })
    }

    /// 元の式
    fn whole(&self) -> String {
        let vars = if self.vars.is_empty() { "x".to_string() } else { self.vars.iter().map(|v| crate::views::written(v)).collect::<Vec<_>>().join(",") };
        let f = match single(&self.f) {
            Some(n) if crate::expand::function_arity(&n).is_some() => format!("{}({vars})", self.f.trim()),
            _ => format!("({})", self.f),
        };
        self.placed(f)
    }

    fn placed(&self, t: String) -> String {
        if self.at.is_empty() { t } else { format!("@at({t}{})", self.at) }
    }

    /// `lo` 次から `hi` 次まで
    fn part(&self, order: &str) -> String {
        let vars = match &self.phi {
            Some(p) => p.clone(),
            None if self.vars.len() == 1 => crate::views::written(&self.vars[0]),
            None => format!("({})", self.vars.iter().map(|v| crate::views::written(v)).collect::<Vec<_>>().join(",")),
        };
        self.placed(format!("@taylor({},{vars},{},{order})", self.f, self.center.text))
    }

    fn sum(&self) -> String {
        self.part(&self.order)
    }
}

/// 行の文を読む
fn read(source: &str) -> Option<Expansion> {
    if !source.contains("@taylor") && !source.contains("@sum(") {
        return None;
    }
    let s = Scan::new(source)?;
    let equals: Vec<usize> = (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Rel(crate::parser::Rel::Eq))).collect();
    let (head, from) = match equals.as_slice() {
        [] => (String::new(), 0),
        // 縦 = 展開（座標だけ。名前を付けた定義の行は、見せ方を変えると値が変わるので読まない）
        [1] if matches!(s.tok(0), Some(Tok::Var(v)) if crate::equation::coord_index(v).is_some()) => (s.until(2), 2),
        _ => return None,
    };
    let start = s.start(from);
    let body = s.from(from);
    if let Some((args, next)) = call(&body, start) {
        return (next == Scan::new(&body)?.len_tokens()).then(|| Expansion::new(head, &args, String::new()))?;
    }
    // (@at(@taylor(f,(hx,hy),(a,b),N,0),hx,…)): 多重指数の和
    let plain = bare(&body);
    if let Some(e) = placed(plain, &head) {
        return Some(e);
    }
    // @sum(k,0,N) ((1)/(k!))((k)!*@at(@taylor(…,k,k),…))
    let t = Scan::new(plain)?;
    matches!(t.tok(0), Some(Tok::Op(o)) if o == "sum").then_some(())?;
    let end = t.close(1)?;
    let range = t.arguments(1, end);
    let [k, lo, hi] = range.as_slice() else { return None };
    (lo.trim() == "0").then_some(())?;
    let k = k.trim();
    let term = squeezed(&t.from(end + 1));
    for front in [format!("((1)/({k}!))"), format!("(1/{k}!)"), format!("((1)/(({k})!))")] {
        if let Some(rest) = term.strip_prefix(&front) {
            let inner = bare(rest).strip_prefix(&format!("({k})!*"))?;
            let mut e = placed(&inner.replace(&format!(",{k},{k})"), ",0)"), &head)?;
            e.order = hi.trim().into();
            return Some(e);
        }
    }
    // ((f^((k))(a))/(k!))(x-a)^(k)
    let rest = term.strip_prefix("((")?;
    let (f, rest) = rest.split_once(&format!("^(({k}))("))?;
    let (a, rest) = rest.split_once(&format!("))/({k}!))"))?;
    let base = rest.strip_suffix(&format!("^({k})"))?;
    let (x, b) = match bare(base).split_once('-') {
        Some((x, b)) => (x.to_string(), b.to_string()),
        None => (bare(base).to_string(), "0".into()),
    };
    (single(f).is_some() && single(&x).is_some() && bare(&b) == bare(a)).then_some(())?;
    Some(Expansion { head, f: f.into(), vars: vec![crate::views::unwritten(&x)], phi: None, center: Arg { text: a.into(), at: usize::MAX }, order: hi.trim().into(), at: String::new() })
}

/// `@at(@taylor(f,(hx,hy),(a,b),N),hx,…,hy,…)`
fn placed(text: &str, head: &str) -> Option<Expansion> {
    let s = Scan::new(text)?;
    matches!(s.tok(0), Some(Tok::Op(o)) if o == "at").then_some(())?;
    (s.close(1)? + 1 == s.len_tokens()).then_some(())?;
    let args = s.arguments(1, s.len_tokens() - 1);
    let (inner, _) = call(args.first()?, 0)?;
    let at: String = args[1..].iter().map(|a| format!(",{a}")).collect();
    let mut e = Expansion::new(head.into(), &inner, at)?;
    // 書き直した文の中の場所は、行の文の場所ではない
    e.center.at = usize::MAX;
    Some(e)
}

/// 見せ方を選んだ展開の行（[`crate::views::SHAPES`]）
pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let s = row.settings;
    let show = s.text("tyshow").unwrap_or("sum");
    let (range, handle) = (s.on("tyrange", false), s.on("tycenter", false));
    let by_u = s.text("tyaxis") == Some("u");
    if !matches!(show, "whole" | "term" | "gap") && !range && !handle && !by_u {
        return Ok(Shaped::No);
    }
    let Some(e) = read(row.source) else { return Ok(Shaped::No) };
    let order = row.number(&e.order, "展開の次数")?;
    let k = s.number("tyk", order).round().clamp(0.0, 20.0);
    let what = if e.phi.is_some() { "乗" } else { "次" };
    let mono = s.text("tymono").filter(|_| e.vars.len() > 1).and_then(|t| t.split(',').map(|v| v.trim().parse::<u32>().ok()).collect::<Option<Vec<_>>>()).filter(|v| v.len() == e.vars.len() && f64::from(v.iter().sum::<u32>()) == k);
    let text = match show {
        "whole" => e.whole(),
        "term" => e.part(&match &mono {
            Some(v) => format!("({})", v.iter().map(u32::to_string).collect::<Vec<_>>().join(",")),
            None => format!("{k},{k}"),
        }),
        "gap" => format!("({})-({})", e.whole(), e.sum()),
        _ => e.sum(),
    };
    let mut out = Scene::default();
    crate::views::note_sliders(row.source, row.params);
    if row.draw {
        out.note(match show {
            "whole" => "元の式".to_string(),
            "term" => match &mono {
                Some(v) => weight_note(v),
                None if e.vars.len() > 1 => format!("{k} {what}の項 (1/{k}!)·D^{k}f(a)[h, …, h] だけ（h は中心からの差）"),
                None => format!("{k} {what}の項だけ"),
            },
            "gap" => gap_note(row, &e, &text),
            _ => format!("{} {what}までの項の和（項が有限個の多項式なので、どこでも値がある。元の式に近いかどうか・無限に足して収束するかは別のこと）", num_text(order)),
        });
        if range {
            reach_notes(row, &e, &mut out);
        }
        if handle {
            hold(row, &e, &mut out);
        }
        if by_u {
            match along_u(row, &e, show, &text) {
                Ok(mut scene) => {
                    scene.notes.extend(out.notes);
                    return Ok(Shaped::Scene(scene));
                }
                Err(why) => out.note(format!("横の軸を u にできません: {why}")),
            }
        }
    }
    Ok(Shaped::Recast(format!("{}{text}", e.head), out))
}

fn weight_note(v: &[u32]) -> String {
    let k: u32 = v.iter().sum();
    let fact = |n: u32| (1..=u64::from(n)).product::<u64>();
    let below: u64 = v.iter().map(|a| fact(*a)).product();
    let count = fact(k) / below;
    let a = v.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
    format!("({a}) 次の混合項だけ。係数は ∂^α f(a)/α!（α! = {below}）。D^{k}f(a)[h, …, h] の中に同じ項が {k}!/α! = {count} 個あり、{k}! で割るので、ちょうどこの係数になる（個数を重ねて掛けない）")
}

fn grid(row: &Row, vars: &[String]) -> Option<Vec<Vec<f64>>> {
    let side = |v: &String| {
        let c = crate::equation::coord_index(v)?;
        let a = row.space.axes.iter().position(|x| *x == c)?;
        Some((row.view[2 * a].min(row.view[2 * a + 1]), row.view[2 * a].max(row.view[2 * a + 1])))
    };
    let sides: Vec<(f64, f64)> = vars.iter().map(side).collect::<Option<_>>()?;
    let n = match sides.len() {
        1 => 401usize,
        2 => 61,
        _ => 21,
    };
    let total = n.pow(sides.len() as u32);
    Some(sides.iter().enumerate().map(|(i, (lo, hi))| (0..total).map(|k| lo + (hi - lo) * ((k / n.pow(i as u32) % n) as f64) / (n - 1) as f64).collect()).collect())
}

/// 式に出る座標（別の関数の冪・点に入れた式では、変数の名前でなく）
fn letters(row: &Row, e: &Expansion) -> Result<Vec<String>, String> {
    if e.at.is_empty() && !e.vars.is_empty() {
        return Ok(e.vars.clone());
    }
    let mut v = Vec::new();
    for x in row.exprs(&e.whole())?.iter().chain(&row.exprs(&e.sum())?) {
        x.collect_vars(&mut v);
    }
    v.retain(|n| crate::equation::coord_index(n).is_some() && !row.params.contains_key(n));
    v.sort();
    v.dedup();
    Ok(v)
}

fn values(row: &Row, text: &str, vars: &[String], at: &[Vec<f64>]) -> Result<Vec<f64>, String> {
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let progs = row.program(text, &names)?;
    let [p] = progs.as_slice() else { return Err("値が数 1 つの式にしてください".into()) };
    let mut out = vec![f64::NAN; at.first().map_or(1, Vec::len)];
    p.eval_batch_real(&at.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
    Ok(out)
}

fn gap_note(row: &Row, e: &Expansion, text: &str) -> String {
    let head = "元の式 − 足した所まで";
    let Ok(vars) = letters(row, e) else { return head.into() };
    let Some(at) = grid(row, &vars) else { return head.into() };
    let Ok(v) = values(row, text, &vars, &at) else { return head.into() };
    let most = v.iter().filter(|v| v.is_finite()).fold(f64::NAN, |a, b| a.max(b.abs()));
    if most.is_nan() {
        return head.into();
    }
    if most > 1e9 {
        return format!("{head}。表示範囲の中に、差がいくらでも大きくなる所がある");
    }
    let missing = if v.iter().any(|v| !v.is_finite()) { "。値の無い点は除く" } else { "" };
    format!("{head}。表示範囲の格子の {} 点で見た、差の最大値は {}（格子の点だけの値で、範囲全体での上限ではない{missing}）", v.len(), short(most))
}

/// 3 桁ほどの数
fn short(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let e = v.abs().log10().floor() as i32;
    if (-4..=5).contains(&e) {
        let d = (2 - e).max(0) as usize;
        let t = format!("{v:.d$}");
        let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.') } else { &t };
        return t.replace('-', "−");
    }
    let sup: String = e.to_string().chars().map(|c| if c == '-' { '⁻' } else { "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10).unwrap_or(0) as usize).unwrap_or('?') }).collect();
    format!("{:.2} × 10{sup}", v / 10f64.powi(e))
}

/// 元の式の項（変数は文字のまま）
fn term(row: &Row, text: &str, vars: &[String]) -> Option<Term> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    let params = row.params.iter().filter(|(n, _)| !vars.contains(n)).map(|(n, v)| (n.clone(), *v)).collect_tree();
    crate::exact::term_in(&e, &params, vars)
}

const ENDLESS: &str = "無限に足したとき";

fn reach_notes(row: &Row, e: &Expansion, out: &mut Scene) {
    let r = match &e.phi {
        Some(phi) => power_reach(row, e, phi, out),
        None => taylor_reach(row, e, out),
    };
    if let Err(why) = r {
        out.note(format!("{ENDLESS}に収束する範囲は決められません（{why}）"));
    }
}

fn taylor_reach(row: &Row, e: &Expansion, out: &mut Scene) -> Result<(), String> {
    let whole = Expansion { at: String::new(), head: String::new(), f: e.f.clone(), vars: e.vars.clone(), phi: None, center: e.center.clone(), order: e.order.clone() }.whole();
    let at = row.numbers(&e.center.text, "展開の中心")?;
    let n = e.vars.len();
    let r = term(row, &whole, &e.vars).ok_or("場合分け・絶対値など、解析的な式で書けない所がある".to_string()).and_then(|t| Reach::new(&t, &e.vars, &at));
    let r = match r {
        Ok(r) => r,
        // 係数がすべて 0 なのに、f は 0 でない（e^{−1/x²}）
        Err(why) => match (n == 1).then(|| flat(row, e, &whole, at[0])).flatten() {
            Some(note) => {
                out.note(note);
                return Ok(());
            }
            None => return Err(why),
        },
    };
    if r.everywhere() {
        out.note(format!("{ENDLESS}は、どこでも元の式に収束する"));
        return Ok(());
    }
    let coordinates = e.at.is_empty() || e.vars.iter().all(|v| v.starts_with('h'));
    if n == 1 {
        let size = r.grouped(&[1.0]);
        let x = if e.at.is_empty() { crate::expand::screen_name(&e.vars[0]) } else { "x".into() };
        let center = match at[0] {
            0.0 => x.clone(),
            a if a > 0.0 => format!("{x} − {}", neat(a)),
            a => format!("{x} + {}", neat(-a)),
        };
        out.note(format!("{ENDLESS}は |{center}| < {} で収束（中心から、複素数の範囲で最も近い特異点まで。端の点と、範囲の外では、足す項を増やしても近づくとは言えない）", neat(size)));
        span(row, out, at[0] - size, at[0] + size, "収束する範囲");
        return Ok(());
    }
    match r.words() {
        Some((one, all)) if one == all => out.note(format!("{ENDLESS}は {one} で収束")),
        Some((one, all)) => out.note(format!("{ENDLESS}: 次数ごとにまとめて足すなら {one}、混合項を 1 つずつどの順で足してもよいのは {all}")),
        None => out.note(format!("{ENDLESS}に収束する範囲は、中心から各向きに、複素数の範囲で最も近い特異点まで（線は数で計算した近似）")),
    }
    if n == 2 && coordinates {
        // 点に入れた式の行でも、図の座標は x, y
        let names: Vec<String> = if e.at.is_empty() { e.vars.clone() } else { letters(row, e)? };
        if names.len() != 2 || !e.at.is_empty() && !same_place(row, e, &names)? {
            return Ok(());
        }
        let axes: Vec<usize> = names.iter().map(|v| crate::equation::coord_index(v)).collect::<Option<_>>().ok_or("座標でない変数")?;
        let far = 4.0 * row.view.chunks(2).map(|s| (s[1] - s[0]).abs()).fold(0.0, f64::max) + at.iter().map(|a| a.abs()).fold(0.0, f64::max);
        let mut ring = |tone: u8, name: &str, size: &dyn Fn([f64; 2]) -> f64, count: usize| {
            let mut pts = Vec::with_capacity(count + 1);
            for k in 0..=count {
                let a = std::f64::consts::TAU * (k % count) as f64 / count as f64;
                let v = [a.cos(), a.sin()];
                let t = size(v);
                if t > far {
                    pts.push(BREAK);
                    continue;
                }
                let mut p = vec![0.0; 1 + axes.iter().copied().max().unwrap_or(1).max(2)];
                p[axes[0]] = at[0] + t * v[0];
                p[axes[1]] = at[1] + t * v[1];
                pts.push(row.place(&p));
            }
            out.line(Layer::new(Role::Main, &pts).tone(tone).named(name));
        };
        ring(1, "次数ごとに足して収束する範囲の端", &|v| r.grouped(&v), 720);
        ring(2, "どの順で足しても収束する範囲の端", &|v| r.absolute(v), 240);
    }
    Ok(())
}

/// 点に入れた式が、図の座標そのもの（$a+(x-a)$）か
fn same_place(row: &Row, e: &Expansion, names: &[String]) -> Result<bool, String> {
    let s = Scan::new(&e.at[1..]).ok_or("点の式を読めません")?;
    let parts = crate::views::split_args(&s.chars(0, s.len())).ok_or("点の式を読めません")?;
    let probe = [0.7312, -1.2843];
    for (i, pair) in parts.chunks(2).enumerate() {
        let v = values(row, &pair[1].text, names, &[vec![probe[0]], vec![probe[1]]])?;
        if i >= 2 || (v[0] - probe[i]).abs() > 1e-9 {
            return Ok(false);
        }
    }
    Ok(true)
}

/// 係数がすべて 0 なのに 0 でない関数
fn flat(row: &Row, e: &Expansion, whole: &str, a: f64) -> Option<String> {
    let x = &e.vars;
    let near: Vec<f64> = [0.5, 0.25, -0.25, -0.5].iter().map(|d| a + d).collect();
    let v = values(row, whole, x, &[near]).ok()?;
    if v.iter().all(|v| v.abs() < 1e-300 || !v.is_finite()) {
        return None;
    }
    // 高い次数ほど、点のまわりの値から極限を決めにくいので、決まる次数まで
    let zero = |k: u32| {
        let first = Expansion { order: k.to_string(), at: String::new(), head: String::new(), f: e.f.clone(), vars: e.vars.clone(), phi: None, center: e.center.clone() };
        row.exprs(&first.sum()).ok().map(|t| matches!(t.as_slice(), [crate::parser::Expr::Num(z)] if *z == 0.0))
    };
    let k = [8, 6, 5, 4, 3].into_iter().find(|k| zero(*k).is_some())?;
    (zero(k) == Some(true)).then(|| format!("{k} 次までの係数はすべて 0 なのに、元の式は 0 ではない。係数がすべて 0 なら、無限に足しても 0 のままで、元の式とは x = {} でしか合わない（何回でも微分できても、冪級数で書けるとは限らない）", num_text(a)))
}

/// 横の軸の上の区間（端は ○）
fn span(row: &Row, out: &mut Scene, lo: f64, hi: f64, name: &str) {
    if !lo.is_finite() && !hi.is_finite() {
        return;
    }
    let (a, b) = (row.view[0].min(row.view[1]), row.view[0].max(row.view[1]));
    let reach = b - a;
    out.line(Layer::new(Role::Result, &[row.place(&[lo.max(a - reach), 0.0]), row.place(&[hi.min(b + reach), 0.0])]).named(name));
    let ends: Vec<_> = [lo, hi].into_iter().filter(|v| v.is_finite()).map(|v| row.place(&[v, 0.0])).collect();
    out.point(Layer::new(Role::Open, &ends));
}

/// 別の関数の冪: $u$ の収束半径と、$x$ の範囲
struct Powers {
    /// $\varphi(a)$・$a$・半径・$x$ の範囲
    start: f64,
    a: f64,
    radius: f64,
    x: (f64, f64),
    /// 式から決めた半径か（係数の大きさからの見積もりでなく）
    sure: bool,
}

fn powers(row: &Row, e: &Expansion, phi: &str) -> Result<Powers, String> {
    let x = vec!["x".to_string()];
    let a = row.number(&e.center.text, "展開の中心")?;
    let at = |v: f64| values(row, phi, &x, &[vec![v]]).map(|v| v[0]);
    let start = at(a)?;
    let exact = (|| {
        let (f, p) = (term(row, &e.whole(), &x)?, term(row, phi, &x)?);
        let c = crate::parser::parse_with(&e.center.text, &crate::expand::names()).ok()?;
        radius_in(&f, &p, "x", &crate::exact::term_of(&c, row.params)?)
    })();
    let (radius, sure) = match exact {
        Some(r) => (r, true),
        None => (guessed(row, e)?, false),
    };
    // |φ(x) − φ(a)| < R の、a を含む区間
    let inside = |v: f64| at(v).is_ok_and(|y| (y - start).abs() < radius * (1.0 + 1e-12)); // e^x − 1 は x → −∞ で −1 に丸まる（端に届いたのではない）
    let step = 0.002 * (row.view[1] - row.view[0]).abs();
    let edge = |s: f64| {
        let far = (1..=20_000).map(|k| a + s * step * k as f64).find(|v| !inside(*v));
        far.map_or(s * f64::INFINITY, |out| {
            let (mut p, mut q) = (out - s * step, out);
            for _ in 0..60 {
                let m = 0.5 * (p + q);
                if inside(m) { p = m } else { q = m }
            }
            0.5 * (p + q)
        })
    };
    let x = if radius.is_finite() { (edge(-1.0), edge(1.0)) } else { (f64::NEG_INFINITY, f64::INFINITY) };
    Ok(Powers { start, a, radius, x, sure })
}

/// 係数の大きさから見た半径の目安
fn guessed(row: &Row, e: &Expansion) -> Result<f64, String> {
    // 1 つずつの冪を、u の値で割って係数に
    let phi = e.phi.as_deref().unwrap_or("x");
    let x = vec!["x".to_string()];
    let a = row.number(&e.center.text, "展開の中心")?;
    let u = values(row, &format!("({phi})-(@at({phi},x,{}))", e.center.text), &x, &[vec![a + 0.37]])?[0];
    let mut most = 0.0f64;
    for k in 10..=16 {
        let v = crate::expand::isolated(|| values(row, &e.part(&format!("{k},{k}")), &x, &[vec![a + 0.37]]))?[0];
        most = most.max((v / u.powi(k)).abs().powf(1.0 / f64::from(k)));
    }
    if most > 0.0 && most.is_finite() { Ok(1.0 / most) } else { Err("係数の大きさから見積もれません".into()) }
}

fn bounds((lo, hi): (f64, f64), name: &str) -> String {
    match (lo.is_finite(), hi.is_finite()) {
        (true, true) => format!("{} < {name} < {}", num_text(lo), num_text(hi)),
        (true, false) => format!("{name} > {}", num_text(lo)),
        (false, true) => format!("{name} < {}", num_text(hi)),
        _ => format!("{name} の全部"),
    }
}

fn power_reach(row: &Row, e: &Expansion, phi: &str, out: &mut Scene) -> Result<(), String> {
    let p = powers(row, e, phi)?;
    if p.radius.is_infinite() {
        out.note(format!("{ENDLESS}は、どの u でも収束する"));
        return Ok(());
    }
    let about = if p.sure { "" } else { "目安で " };
    let size = if p.sure { neat(p.radius) } else { num_text((p.radius * 100.0).round() / 100.0) };
    out.note(format!("{ENDLESS}は {about}|u| < {size} で収束。x では {}（u = φ(x) − φ({}) の軸と x の軸で、同じ範囲。端の点は別に調べる）", bounds(p.x, "x"), num_text(p.a)));
    span(row, out, p.x.0, p.x.1, "収束する範囲（x）");
    Ok(())
}

/// 表示範囲 `view` に入る所で、隣との u の開きが `step` より大きい間を、x の中点で割っていく
/// （φ が速く増える所は、x を等間隔に取ると線が粗い折れ線になる。φ が跳ぶ点では終わらないので、回数を決める）
fn finer(mut ts: Vec<f64>, mut us: Vec<f64>, view: (f64, f64), step: f64, along: impl Fn(&Vec<f64>) -> Result<Vec<f64>, String>) -> Result<(Vec<f64>, Vec<f64>), String> {
    for _ in 0..12 {
        let wide = |k: usize| {
            let (a, b) = (us[k].min(us[k + 1]), us[k].max(us[k + 1]));
            a.is_finite() && b.is_finite() && b - a > step && b >= view.0 && a <= view.1
        };
        let split: Vec<usize> = (0..ts.len() - 1).filter(|k| wide(*k)).collect();
        if split.is_empty() {
            break;
        }
        let mid: Vec<f64> = split.iter().map(|&k| 0.5 * (ts[k] + ts[k + 1])).collect();
        let at = along(&mid)?;
        let mut all: Vec<(f64, f64)> = ts.into_iter().zip(us).chain(mid.into_iter().zip(at)).collect();
        all.sort_by(fieldnum::sorts::by_first);
        (ts, us) = all.into_iter().unzip();
    }
    Ok((ts, us))
}

/// 横の軸を u にした図
fn along_u(row: &Row, e: &Expansion, show: &str, text: &str) -> Result<Scene, String> {
    let phi = e.phi.as_deref().ok_or("別の関数の冪での展開の行だけで選べます")?;
    if !row.flat {
        return Err("2D 表示で選べます".into());
    }
    let p = powers(row, e, phi)?;
    let x = vec!["x".to_string()];
    let (lo, hi) = (row.view[0].min(row.view[1]), row.view[0].max(row.view[1]));
    // u が表示範囲に入る x を、広めに動かす
    let n = if row.coarse { 1500 } else { 6000 };
    let ts: Vec<f64> = (0..=n).map(|k| p.a + (hi - lo) * 4.0 * (2.0 * k as f64 / n as f64 - 1.0)).collect();
    let along = |ts: &Vec<f64>| -> Result<Vec<f64>, String> { Ok(values(row, phi, &x, std::slice::from_ref(ts))?.into_iter().map(|v| v - p.start).collect()) };
    let us = along(&ts)?;
    let (ts, us) = finer(ts, us, (lo - 0.05 * (hi - lo), hi + 0.05 * (hi - lo)), (hi - lo) / if row.coarse { 200.0 } else { 800.0 }, along)?;
    let mut scene = Scene::new(format!("横の軸は u = φ(x) − φ({})、縦は{}", num_text(p.a), match show {
        "whole" => "元の式の値",
        "term" => "選んだ 1 項",
        "gap" => "元の式 − 足した所まで",
        _ => "足した所まで",
    }));
    let mut draw = |text: &str, role: Role, name: &str| -> Result<(), String> {
        let ys = values(row, text, &x, std::slice::from_ref(&ts))?;
        let shown = |k: usize| us[k].is_finite() && ys[k].is_finite() && us[k] >= lo - 0.05 * (hi - lo) && us[k] <= hi + 0.05 * (hi - lo) && ys[k].abs() < 50.0 * (row.view[3] - row.view[2]).abs() + 1.0;
        let pts: Vec<_> = (0..ts.len()).map(|k| if shown(k) { row.place(&[us[k], ys[k]]) } else { BREAK }).collect();
        scene.line(Layer::new(role, &pts).named(name));
        Ok(())
    };
    if show == "sum" {
        draw(&e.whole(), Role::Aux, "元の式")?;
    }
    draw(text, Role::Main, "")?;
    if p.radius.is_finite() {
        span(row, &mut scene, -p.radius, p.radius, "収束する範囲（u）");
    }
    let (from, to) = us.iter().filter(|u| u.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |a, u| (a.0.min(*u), a.1.max(*u)));
    if from > lo || to < hi {
        scene.note("線の無い u には、対応する x が（調べた範囲に）無い");
    }
    Ok(scene)
}

/// 中心のつまみ
fn hold(row: &Row, e: &Expansion, out: &mut Scene) {
    if e.center.at == usize::MAX {
        out.note("中心をつかめるのは、Taylor(f, (x, y), (a, b), n) と書いた行です");
        return;
    }
    let Ok(at) = row.numbers(&e.center.text, "展開の中心") else { return };
    let vars = if e.vars.is_empty() { vec!["x".to_string()] } else { e.vars.clone() };
    let Some(axes) = vars.iter().map(|v| crate::equation::coord_index(v)).collect::<Option<Vec<_>>>() else { return };
    // つまみの座標の並びは x, y, z なので、変数が x・(x, y)・(x, y, z) のときだけ
    if axes.iter().enumerate().any(|(i, a)| i != *a) || at.len() != axes.len() {
        out.note("中心をつかめるのは、変数が x か (x, y) の順のときです");
        return;
    }
    let mut p = at.clone();
    if vars.len() < 3 {
        let height = values(row, &e.whole(), &vars, &at.iter().map(|a| vec![*a]).collect::<Vec<_>>()).ok().map(|v| v[0]).filter(|v| v.is_finite()).unwrap_or(0.0);
        p.push(height);
    }
    p.resize(3, 0.0);
    match row.handle(&e.center, row.place(&p)) {
        Some(h) => out.handles.push(h),
        None => out.note("中心が式なので、つかめません（数か、スライダー 1 つの成分にしてください）"),
    }
}
