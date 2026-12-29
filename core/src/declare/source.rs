//! 宣言した複素数を媒介変数にした図形 $\sigma\in\mathbb C$ ; $Q(\sigma)=(\sigma,\sigma^2)$。
//!
//! - 引数（組だけの行なら使う文字）に、宣言した複素数がある組の行を、実の媒介変数の組 $(\operatorname{Re}\sigma,\operatorname{Im}\sigma,\dots)$ の文に書き直す。
//!   後は、今までの媒介変数の曲線・曲面・立体の道がそのまま描く（回転・影・断面・細かくする所も）
//! - 成分は、値がいつも実数なら 1 本の軸、そうでなければ実部・虚部の 2 本の軸。$\operatorname{Re}(e^{ia}F(\sigma))$ のような組の全体への演算は成分ごとに
//! - σ の範囲（円板・環・帯・円周…）は、範囲の行（画面が `@within(σ)…` で渡す）と、行の後ろの条件から（[`super::domain`]）
//! - 値が無限大になる点（[`poles`]）のまわりは、穴を残す
//! - 行を変えずに読めない組は、理由を書いて断る

use super::domain::{self, Chart, Cut};
use super::parts::{Pair, Poly, Splitter};
use super::{clash, face, letter, listed, shape, split_at, squeezed, unwrapped, Declaration, Field, What};
use crate::equation::{coord_index, coord_name, is_param_var};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::generic::body::{written, Scan};
use crate::numbered::{shown, MAX_DIMS};
use crate::parser::{BinOp, Constant, Expr, Rel, Tok};
use crate::views::complex_row::roots::{self, Answer, Z};
use num_complex::Complex64 as C;
use std::cell::RefCell;

/// 書き直した図形の、元の媒介変数との対応
#[derive(Debug, Clone)]
pub(crate) struct Source {
    /// 要る座標の数と、足りないときの文（ほかの行が使う定義の行なら、誤りでなく説明）
    dims: usize,
    small: String,
    called: bool,
    notes: Vec<String>,
    letters: Vec<Letter>,
    /// 穴を残す所（2 つの媒介変数の値）
    holes: Vec<[f64; 2]>,
}

/// 媒介変数の文字 1 つ
#[derive(Debug, Clone)]
struct Letter {
    name: String,
    /// 複素数の動き方（実数なら None）
    chart: Option<Chart>,
    /// 実の媒介変数の名前（動かない向きは空）と範囲
    slots: Vec<(String, [f64; 2])>,
}

thread_local! {
    /// 今描いている行の対応
    static CURRENT: RefCell<Option<Source>> = const { RefCell::new(None) };
}

pub(super) fn clear() {
    CURRENT.with(|c| *c.borrow_mut() = None);
}

impl Source {
    /// 描く前に: 媒介変数の範囲を決め、説明を足す。次元が足りなければ、その答え
    pub fn start(self, space: &crate::equation::Space) -> Option<Result<crate::equation::Plot, String>> {
        if self.dims > space.dims {
            if self.called {
                crate::expand::set_kind(format!("定義。{}", self.small));
                return Some(Ok(crate::equation::Plot::Multi(Vec::new())));
            }
            return Some(Err(self.small));
        }
        for (n, [a, b]) in self.letters.iter().flat_map(|l| &l.slots).filter(|s| !s.0.is_empty()) {
            crate::expand::set_param_range(n, *a, *b);
        }
        self.notes.iter().for_each(|n| crate::expand::add_note(n));
        CURRENT.with(|c| *c.borrow_mut() = Some(self));
        None
    }

    /// 曲面の頂点の (媒介変数 − 範囲の始め) の並び（頂点ごとに `step` 個。初めの 2 つを使う）を、元の複素数の値 (Re σ, Im σ) に。
    /// 複素数の媒介変数 1 つの曲面でなければ空
    pub fn vertices(&self, grid: &[f32], step: usize) -> Vec<f32> {
        let [Letter { chart: Some(chart), slots, .. }] = self.letters.as_slice() else { return Vec::new() };
        if slots.iter().any(|s| s.0.is_empty()) {
            return Vec::new();
        }
        let from = [slots[0].1[0], slots[1].1[0]];
        grid.chunks_exact(step)
            .flat_map(|g| {
                let z = chart.at(from[0] + f64::from(g[0]), from[1] + f64::from(g[1]));
                [z.re as f32, z.im as f32]
            })
            .collect()
    }
}

/// 曲面の、穴を残す所（2 つの媒介変数の値）
pub(crate) fn holes() -> Vec<[f64; 2]> {
    CURRENT.with(|c| c.borrow().as_ref().map(|s| s.holes.clone()).unwrap_or_default())
}

/// 実の媒介変数 `vars` の値を、宣言した文字の値に（複素数は Re σ, Im σ の 2 つ）。書き直した行でなければ None
pub(crate) fn original(vars: &[String], values: &[f64]) -> Option<(Vec<String>, Vec<f64>)> {
    CURRENT.with(|c| {
        let c = c.borrow();
        let s = c.as_ref()?;
        let of = |(n, r): &(String, [f64; 2])| if n.is_empty() { Some(r[0]) } else { vars.iter().position(|v| v == n).and_then(|k| values.get(k)).copied() };
        let (mut names, mut out) = (Vec::new(), Vec::new());
        for l in &s.letters {
            // 図に出てこない媒介変数の値は決まらない
            let Some(v) = l.slots.iter().map(of).collect::<Option<Vec<f64>>>() else { continue };
            match &l.chart {
                Some(chart) => {
                    let z = chart.at(v[0], v[1]);
                    names.extend([format!("Re {}", face(&l.name)), format!("Im {}", face(&l.name))]);
                    out.extend([z.re, z.im]);
                }
                None => {
                    names.push(face(&l.name));
                    out.push(v[0]);
                }
            }
        }
        (!names.is_empty()).then_some((names, out))
    })
}

/// 今描いている行の対応（図に覚えさせる）
pub(crate) fn current() -> Option<Box<Source>> {
    CURRENT.with(|c| c.borrow().clone().map(Box::new))
}

/// 行の形: 名前と引数（組だけの行は引数なし）・右辺・後ろの条件
struct Row {
    head: Option<(String, Vec<String>)>,
    body: String,
    conditions: Vec<String>,
    /// 行の中の宣言
    own: Vec<Declaration>,
}

fn read(row: &str, params: &Params) -> Option<Row> {
    let row = row.trim();
    // 集合 {(σ, σ²) | σ ∈ ℂ, |σ| ≤ 2} は、組と条件
    let set = row.strip_prefix('⦃').and_then(|r| r.strip_suffix('⦄')).and_then(|r| r.split_once('∣'));
    let (head, body, rest) = match set {
        Some((items, conditions)) => (None, items.to_string(), conditions.to_string()),
        None => {
            let s = Scan::new(row)?;
            let head = match s.tok(0)? {
                Tok::Var(name) if s.tok(1) == Some(&Tok::LParen) => {
                    let end = s.close(1)?;
                    if s.tok(end + 1) != Some(&Tok::Rel(Rel::Eq)) {
                        return None;
                    }
                    let args = (2..end).step_by(2).map(|k| match (s.tok(k), s.tok(k + 1)) {
                        (Some(Tok::Var(v)), Some(Tok::Comma | Tok::RParen)) => Some(v.clone()),
                        _ => None,
                    });
                    Some((name.clone(), args.collect::<Option<Vec<_>>>()?, end + 2))
                }
                Tok::LParen => None,
                _ => return None,
            };
            let text = head.as_ref().map_or_else(|| row.to_string(), |h| s.from(h.2).to_string());
            let parts = split_at(&text, ',');
            let rest = parts[1..].join("∧");
            (head.map(|h| (h.0, h.1)), parts[0].to_string(), rest)
        }
    };
    let (body, rest) = match in_cases(&body) {
        Some((b, c)) => (b, if rest.is_empty() { c } else { format!("{c}∧{rest}") }),
        None => (body, rest),
    };
    let (mut conditions, mut own) = (Vec::new(), Vec::new());
    for part in split_at(&rest, '∧').into_iter().flat_map(|p| split_at(p, ',')) {
        let p = part.trim();
        let p = unwrapped(p).unwrap_or(p).trim();
        if p.contains('∈') {
            let found = shape(p, None, params);
            if found.is_empty() {
                return None;
            }
            own.extend(found);
        } else if !p.is_empty() {
            conditions.push(p.to_string());
        }
    }
    if set.is_some() && own.is_empty() {
        return None;
    }
    Some(Row { head, body, conditions, own })
}

/// 行 `σ∈ℂ∖⦃0,1⦄` の、文字と除く点
fn punctured(line: &str) -> Option<(&str, Vec<&str>)> {
    let (name, set) = super::unmarked(line).1.split_once('∈')?;
    let points = set.trim().strip_prefix('ℂ')?.trim_start().strip_prefix('∖')?.trim().strip_prefix('⦃')?.strip_suffix('⦄')?;
    letter(name.trim())?;
    (!points.contains(['∣', '⦃'])).then(|| (name.trim(), split_at(points, ',')))
}

/// 行の後ろに書いた条件 $Q(\sigma)=(\sigma,\sigma^2),\ |\sigma|\le2$ は、画面から `(@cases(σ,c),@cases(σ²,c))` で届く。同じ条件なら、組と条件に戻す
fn in_cases(body: &str) -> Option<(String, String)> {
    let mut found: Option<String> = None;
    let mut items = Vec::new();
    for part in split_at(unwrapped(body.trim())?, ',') {
        let inner = part.trim().strip_prefix("@cases")?.trim().strip_prefix('(')?.strip_suffix(')')?;
        if split_at(inner, ';').len() != 1 {
            return None;
        }
        let parts = split_at(inner, ',');
        let condition = parts.get(1..).filter(|p| !p.is_empty())?.join("∧");
        if found.get_or_insert_with(|| condition.clone()) != &condition {
            return None;
        }
        items.push(parts[0].to_string());
    }
    Some((format!("({})", items.join(",")), found?))
}

/// 組の値の成分。組でなければ 1 つ
enum Value {
    One(Expr),
    Many(Vec<Expr>),
}

/// 式の値の成分。Re・Im・共役・数の倍・和は、組なら成分ごとに
fn value(e: &Expr, params: &Params) -> Result<Value, String> {
    use Value::{Many, One};
    let each = |v: Value, f: &dyn Fn(Expr) -> Expr| match v {
        One(a) => One(f(a)),
        Many(v) => Many(v.into_iter().map(f).collect()),
    };
    let bin = |op: BinOp, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let open = |e: &Expr| -> Result<Value, String> {
        Ok(match crate::expand::expand(e, params)? {
            Expr::Tuple(v) => Many(v),
            Expr::Matrix { cols: 1, items, .. } => Many(items),
            e => One(e),
        })
    };
    Ok(match e {
        Expr::Tuple(v) => {
            let mut out = Vec::new();
            for a in v {
                match value(a, params)? {
                    One(a) => out.push(a),
                    Many(_) => return Err("組の中に組は書けません".into()),
                }
            }
            Many(out)
        }
        Expr::Call(f @ (Func::Re | Func::Im | Func::Conj), a) if a.len() == 1 => each(value(&a[0], params)?, &|x| Expr::Call(*f, vec![x])),
        Expr::Neg(a) => each(value(a, params)?, &|x| Expr::Neg(Box::new(x))),
        Expr::Bin(op, a, b) => match (op, value(a, params)?, value(b, params)?) {
            (_, One(_), One(_)) => return open(e),
            (BinOp::Mul, One(k), Many(v)) => Many(v.into_iter().map(|x| bin(BinOp::Mul, k.clone(), x)).collect()),
            (BinOp::Mul | BinOp::Div, Many(v), One(k)) => Many(v.into_iter().map(|x| bin(*op, x, k.clone())).collect()),
            (BinOp::Add | BinOp::Sub, Many(v), Many(w)) if v.len() == w.len() => Many(v.into_iter().zip(w).map(|(x, y)| bin(*op, x, y)).collect()),
            _ => return open(e),
        },
        _ => return open(e),
    })
}

/// 複素数の媒介変数の行を、実の媒介変数の組の文に。関わらない行は None。`lines` は一覧の行（宣言と定義）
pub(super) fn drawn(row: &str, given: &str, lines: &[&str], known: &[Declaration], spans: &[(&str, &str)], params: &Params) -> Option<Result<(String, What), String>> {
    // 早い帰り道
    // 実数だけの宣言 (a,b) ∈ ℝ² でも、名前の無い組 (a, b, ab) は a, b の動く図（文字のままの行は、今までは「a が決まっていません」だった）
    let free = |n: &str| coord_index(n).is_none() && !is_param_var(n) && !params.contains_key(n);
    let real = row.trim_start().starts_with('(') && known.iter().any(|d| d.tuple && d.all_real() && d.items.iter().any(|i| free(&i.0)));
    if !row.contains('(') || row.contains('↦') || !known.iter().any(|d| !d.all_real()) && !row.contains('ℂ') && !real && !lines.iter().any(|l| punctured(l).is_some()) {
        return None;
    }
    let r = read(row, params)?;
    let mut known: Vec<Declaration> = known.to_vec();
    // σ ∈ ℂ∖{0} は、宣言 σ ∈ ℂ と条件 σ ≠ 0
    let mut spans: Vec<(&str, String)> = spans.iter().map(|s| (s.0, s.1.to_string())).collect();
    for l in lines {
        let Some((n, points)) = punctured(l) else { continue };
        if let (Some(name), false) = (letter(n), known.iter().any(|d| letter(n).is_some_and(|n| d.has(&n)))) {
            known.extend(shape(&format!("{n}∈ℂ"), None, params).into_iter().filter(|d| !super::settled(&name, d, lines, params)));
            spans.extend(points.into_iter().map(|p| (n, format!("{n}≠{p}"))));
        }
    }
    known.extend(r.own.iter().filter(|d| d.items.iter().all(|(n, _)| !super::settled(n, d, lines, params))).cloned());
    let e = crate::parser::parse_with(&r.body, &crate::expand::names()).ok()?;
    let field = |n: &str| known.iter().find_map(|d| d.items.iter().find(|i| i.0 == n).map(|i| i.1));
    let values = match value(&e, params) {
        Ok(Value::Many(v)) => v,
        Ok(Value::One(_)) => return None,
        // 複素数の引数の無い行・組と分からない行の誤りは、今までの道が言う
        Err(e) => return (matches!(&r.head, Some((_, a)) if a.iter().any(|n| field(n) == Some(Field::Complex))) && r.body.trim_start().starts_with('(')).then_some(Err(e)),
    };
    let mut used = Vec::new();
    values.iter().for_each(|v| v.collect_vars(&mut used));
    let args: Vec<String> = match &r.head {
        Some((_, args)) => args.clone(),
        None => {
            // 宣言の順
            let mut out: Vec<String> = Vec::new();
            for (n, _) in known.iter().flat_map(|d| &d.items) {
                if used.contains(n) && !out.contains(n) {
                    out.push(n.clone());
                }
            }
            out
        }
    };
    let plane = |a: &String| known.iter().any(|d| d.tuple && d.has(a));
    let real = real && r.head.is_none() && !args.is_empty() && args.iter().any(|a| free(a)) && args.iter().all(|a| field(a) == Some(Field::Real) && plane(a));
    if !real && !args.iter().any(|a| field(a) == Some(Field::Complex)) {
        return None;
    }
    let set = row.trim_start().starts_with('⦃');
    let made = Maker { row: &r, given, lines, known: &known, spans: &spans, params }.make(&args, &values, &used);
    // 実数の成分だけの集合は、今までの集合の道
    match made {
        Ok((_, _, real)) if set && real => None,
        Err(_) if set => None,
        Ok((text, source, _)) => Some(Ok((text, What::Image(Box::new(source))))),
        Err(e) => Some(Err(e)),
    }
}

struct Maker<'a> {
    row: &'a Row,
    given: &'a str,
    lines: &'a [&'a str],
    known: &'a [Declaration],
    spans: &'a [(&'a str, String)],
    params: &'a Params,
}

/// 条件の、文字ごとの読み
struct Limits {
    text: String,
    letters: Vec<String>,
    cuts: Vec<Cut>,
    strict: bool,
}

impl Maker<'_> {
    /// 書き直した文・対応・成分が全部実数か
    fn make(&self, args: &[String], values: &[Expr], used: &[String]) -> Result<(String, Source, bool), String> {
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        clash(&refs, self.known)?;
        let mut notes = Vec::new();
        let mut fields = Vec::new();
        for a in args {
            let found = self.known.iter().find_map(|d| d.items.iter().find(|i| &i.0 == a).map(|i| (i.1, d)));
            if let Some(e) = found.and_then(|f| f.1.wrong.clone()) {
                return Err(e);
            }
            let f = found.map_or(Field::Real, |f| f.0);
            if f.sparse() {
                return Err(format!("{0} は{1}の文字です。複素数と一緒に{1}を媒介変数にした図は、とびとびの面の集まりになり、まだ描けません。{0} をスライダーにするか、ℝ と宣言してください", face(a), if f == Field::Rational { "有理数" } else { "整数" }));
            }
            if found.is_none() {
                notes.push(format!("{0} は宣言が無いので、実数と読みました（複素数なら {0} ∈ ℂ の行を足してください）", face(a)));
            }
            fields.push((a.clone(), f));
        }
        // 媒介変数の名前と同じ名前のスライダーは、値を入れる
        let own = |n: &String| args.contains(n);
        if let Some(v) = used.iter().find(|v| !own(v) && !self.params.contains_key(*v) && (coord_index(v).is_some() || is_param_var(v))) {
            return Err(format!("{0} の属する所が決まっていません。{0} も媒介変数なら、引数に足して {0} ∈ ℝ か {0} ∈ ℂ の行で宣言してください", face(v)));
        }
        let sliders: Vec<String> = used.iter().filter(|v| !own(v) && is_param_var(v)).cloned().collect();
        crate::expand::note_params(&sliders);
        let fixed = |n: &str| sliders.iter().any(|s| s == n).then(|| self.params.get(n).map(|v| number(*v))).flatten();
        let values: Vec<Expr> = values.iter().map(|v| v.substitute(&fixed)).collect();

        let conditions = self.conditions(args)?;
        let mut names = (1..).map(|k| format!("t{k}")).filter(|n| !self.params.contains_key(n));
        let mut fresh = || names.next().unwrap_or_default();
        let (mut letters, mut chosen, mut near) = (Vec::new(), Vec::new(), false);
        for (n, f) in &fields {
            let own: Vec<Cut> = conditions.iter().filter(|c| c.letters == [n.clone()]).flat_map(|c| c.cuts.clone()).collect();
            let empty = || format!("{} の範囲 {} に当てはまる点がありません", face(n), conditions.iter().filter(|c| c.letters.contains(n)).map(|c| c.text.as_str()).collect::<Vec<_>>().join(", "));
            if *f == Field::Complex {
                let chart = Chart::new(&own, &face(n))?.ok_or_else(empty)?;
                chosen.extend(chart.chosen.clone());
                near |= !chart.guard.is_empty();
                let moving = chart.moving();
                let slots = (0..2).map(|k| (if moving.contains(&k) { fresh() } else { String::new() }, chart.range[k])).collect();
                letters.push(Letter { name: n.clone(), chart: Some(chart), slots });
            } else {
                let range = self.interval(n, &own, &mut chosen)?.ok_or_else(empty)?;
                letters.push(Letter { name: n.clone(), chart: None, slots: vec![(if range[0] < range[1] { fresh() } else { String::new() }, range)] });
            }
        }
        let count = letters.iter().flat_map(|l| &l.slots).filter(|s| !s.0.is_empty()).count();
        if count > crate::equation::MAX_PARAM_VARS {
            return Err(format!("実の媒介変数が {count} 個になります。合わせて {} 個までにしてください", crate::equation::MAX_PARAM_VARS));
        }

        // 実部と虚部に分ける
        let mut split = Splitter::default();
        split.complex = self.params.iter().filter(|(n, c)| c.im != 0.0 || crate::eval::is_complex_param(n)).map(|(n, _)| n.clone()).collect();
        let mut places = Vec::new();
        for l in &letters {
            let at: Vec<String> = l.slots.iter().map(|(n, r)| if n.is_empty() { domain::num(r[0]) } else { written(n) }).collect();
            let pair = match &l.chart {
                Some(chart) => {
                    let [re, im] = chart.text([&at[0], &at[1]]);
                    places.push((l.name.clone(), format!("({re}+i*{im})")));
                    (split.atom(re), split.atom(im))
                }
                None => {
                    places.push((l.name.clone(), at[0].clone()));
                    (split.atom(at[0].clone()), Poly::default())
                }
            };
            split.letters.insert(l.name.clone(), pair);
        }
        let slices = self.slices(values.len());
        let guard = self.guard(&letters, &conditions, &mut split)?;
        near |= !guard.is_empty();
        let sample = Sample::new(&letters);
        let (mut items, mut axes, mut real, mut guessed) = (Vec::new(), Vec::new(), true, false);
        for (k, v) in values.iter().enumerate() {
            let pair: Pair = match split.split(v) {
                Ok(p) => p,
                // Σ・場合分けなどは、式の全体に入れる
                Err(why) => match slices.get(k) {
                    Some(text) => {
                        let whole = places.iter().fold(text.clone(), |t, (n, z)| format!("@at({t},{},{z})", written(n)));
                        split.opaque(&whole, &[])
                    }
                    None => return Err(why),
                },
            };
            let told = slices.get(k).map(|t| pretty(t)).filter(|t| t.chars().count() <= 28 && !t.contains('@')).unwrap_or_else(|| format!("成分 {}", k + 1));
            let flat = pair.1.is_zero() || {
                let zero = sample.vanishes(&split.text(&pair.1), self.params);
                guessed |= zero;
                zero
            };
            let mut put = |text: String, name: String| {
                axes.push(format!("{} = {name}", shown(items.len())));
                items.push(if guard.is_empty() { text } else { format!("@cases({text},{guard}<=0)") });
            };
            let part = |f: &str| if told.chars().count() == 1 || told.starts_with("成分") { format!("{f} {told}") } else { format!("{f}({told})") };
            put(split.text(&pair.0), if flat { told.clone() } else { part("Re") });
            if !flat {
                real = false;
                put(split.text(&pair.1), part("Im"));
            }
        }
        let dims = items.len();
        if dims > MAX_DIMS {
            return Err(format!("この図は実の座標が {dims} 個要るので描けません（次元は {MAX_DIMS} まで）"));
        }

        let moving: Vec<String> = letters.iter().flat_map(|l| match &l.chart {
            Some(c) if c.moving().len() == 2 => vec![format!("Re {}", face(&l.name)), format!("Im {}", face(&l.name))],
            Some(c) if c.moving().is_empty() => Vec::new(),
            Some(_) => vec![format!("{} の動く曲線", face(&l.name))],
            None if l.slots[0].0.is_empty() => Vec::new(),
            None => vec![face(&l.name)],
        }).collect();
        let shape = match count {
            0 => "点",
            1 => "曲線",
            2 => "曲面",
            _ => "立体",
        };
        let cited: Vec<String> = fields.iter().filter_map(|(n, _)| self.known.iter().find(|d| d.has(n)).map(Declaration::cited)).fold(Vec::new(), |mut v, c| {
            if !v.contains(&c) {
                v.push(c);
            }
            v
        });
        let (cited, axes) = (cited.join("、"), axes.join(", "));
        notes.insert(0, format!("宣言 {cited}: {axes}。実 {count} つの媒介変数（{}）の{shape}で、実 {dims} 次元の中にあります", moving.join(", ")));
        if !conditions.is_empty() {
            notes.push(format!("範囲 {} の中だけ", conditions.iter().map(|c| c.text.as_str()).collect::<Vec<_>>().join(", ")));
        }
        if !chosen.is_empty() {
            notes.push(format!("範囲の行に無い向きは {} だけを描いています（図形はその先へ続きます。|{}| ≤ 3 のような行で変えられます）", chosen.join(", "), listed(&refs[..1])));
        }
        if near {
            notes.push("範囲の縁は、およその折れ線です".into());
        }
        if guessed {
            notes.push("虚部がいつも 0 のことは、いくつかの点の値で確かめました".into());
        }
        let mut holes = Vec::new();
        self.singular(&letters, &values, count, &mut holes, &mut notes)?;
        self.missing(&letters, &conditions, args, count, &mut holes, &mut notes)?;
        if let ([Letter { name, chart: Some(chart), .. }], 2) = (letters.as_slice(), count) {
            notes.extend(folded(&values.iter().map(|v| in_z(v, name)).collect::<Vec<_>>(), chart, &face(name), self.params));
        }
        let small = format!("宣言 {cited} の図は、{dims} つの実の座標（{axes}）の中にあります。次元を {dims} 以上にしてください");
        let head = self.row.head.as_ref().map(|h| h.0.as_str());
        let own = squeezed(self.given);
        let called = head.is_some_and(|h| self.lines.iter().any(|l| squeezed(super::unmarked(l).1) != own && Scan::new(l).is_some_and(|s| s.names().iter().any(|n| n == h))));
        Ok((format!("({})", items.join(",")), Source { dims, small, called, notes, letters, holes }, real))
    }

    /// 組の成分の文（右辺が組の形のとき）
    fn slices(&self, n: usize) -> Vec<String> {
        let body = self.row.body.trim();
        let parts: Vec<String> = unwrapped(body).map(|b| split_at(b, ',').into_iter().map(|p| p.trim().to_string()).collect()).unwrap_or_default();
        if parts.len() == n && n > 1 { parts } else { Vec::new() }
    }

    /// 引数のどれかを使う条件
    fn conditions(&self, args: &[String]) -> Result<Vec<Limits>, String> {
        let mut texts: Vec<String> = Vec::new();
        let spans = self.spans.iter().filter(|(n, _)| letter(n.trim()).is_some_and(|n| args.contains(&n))).map(|s| s.1.as_str());
        for t in spans.chain(self.row.conditions.iter().map(String::as_str)) {
            for part in split_at(t, '∧').into_iter().flat_map(|p| split_at(p, ',')) {
                let p = part.trim();
                let p = unwrapped(p).unwrap_or(p).trim().to_string();
                if !p.is_empty() && !texts.contains(&p) {
                    texts.push(p);
                }
            }
        }
        texts.iter().map(|t| self.limits(t, args)).collect()
    }

    fn limits(&self, text: &str, args: &[String]) -> Result<Limits, String> {
        let names = crate::expand::names();
        let shown = pretty(text);
        let cannot = |why: &str| format!("範囲の条件 {shown} は、まだ使えません: {why}");
        let of = |vars: &[String]| args.iter().filter(|a| vars.contains(a)).cloned().collect::<Vec<_>>();
        if let Some((l, r)) = text.split_once('≠') {
            let e = |t: &str| crate::parser::parse_with(t, &names).map_err(|e| e.to_string()).and_then(|e| crate::expand::expand(&e, self.params));
            let (l, r) = (e(l)?, e(r)?);
            let mut vars = Vec::new();
            [&l, &r].iter().for_each(|e| e.collect_vars(&mut vars));
            return Ok(Limits { text: shown, letters: of(&vars), cuts: Vec::new(), strict: false });
        }
        let chains = crate::parser::parse_system_with(text, &names).map_err(|e| e.to_string())?;
        let mut out = Limits { text: shown.clone(), letters: Vec::new(), cuts: Vec::new(), strict: false };
        let mut vars = Vec::new();
        for chain in &chains {
            if chain.rels.is_empty() {
                return Err(cannot("= か不等号がありません"));
            }
            let sides: Vec<Expr> = chain.exprs.iter().map(|e| crate::expand::expand(e, self.params)).collect::<Result<_, _>>()?;
            sides.iter().for_each(|e| e.collect_vars(&mut vars));
            let letters = of(&vars);
            if let Some(v) = vars.iter().find(|v| !args.contains(v) && !self.params.contains_key(*v)) {
                return Err(cannot(&format!("{} の値が決まっていません", face(v))));
            }
            for (k, rel) in chain.rels.iter().enumerate() {
                out.strict |= matches!(rel, Rel::Lt | Rel::Gt);
                // 文字が 2 つ以上の条件は、値を付けるかどうかで見る（[`Maker::guard`]）
                if let [one] = letters.as_slice() {
                    out.cuts.push(self.cut(one, &sides[k], *rel, &sides[k + 1]).map_err(|e| cannot(&e))?);
                }
            }
        }
        out.letters = of(&vars);
        let sliders: Vec<String> = vars.into_iter().filter(|v| !args.contains(v)).collect();
        crate::expand::note_params(&sliders);
        Ok(out)
    }

    /// 文字 `name` だけの条件 l `rel` r
    fn cut(&self, name: &str, l: &Expr, rel: Rel, r: &Expr) -> Result<Cut, String> {
        // 小さいほう ≤ 大きいほう
        let (a, b) = if matches!(rel, Rel::Gt | Rel::Ge) { (r, l) } else { (l, r) };
        let is_angle = |e: &Expr| matches!(e, Expr::Call(Func::Arg, v) if matches!(v.as_slice(), [Expr::Var(n)] if n == name));
        for (e, other, rel) in [(a, b, if rel == Rel::Eq { Rel::Eq } else { Rel::Le }), (b, a, if rel == Rel::Eq { Rel::Eq } else { Rel::Ge })] {
            if is_angle(e) && !other.uses_var(name) {
                return Ok(domain::angle(rel, constant(other, self.params).ok_or("偏角の端が実数になりません")?));
            }
        }
        let mut split = Splitter::default();
        split.complex = self.params.iter().filter(|(n, c)| c.im != 0.0 || crate::eval::is_complex_param(n)).map(|(n, _)| n.clone()).collect();
        let complex = self.known.iter().any(|d| d.items.iter().any(|i| i.0 == name && i.1 == Field::Complex));
        let (x, y) = (split.atom("x".into()), if complex { split.atom("y".into()) } else { Poly::default() });
        split.letters.insert(name.into(), (x, y));
        // 等式は、複素数の値どうしでなければ 1 本
        let size = |e: &Expr| matches!(e, Expr::Call(Func::Abs, _));
        let square = |e: &Expr| -> Option<Expr> {
            match e {
                Expr::Call(Func::Abs, _) => Some(Expr::Bin(BinOp::Pow, Box::new(e.clone()), Box::new(Expr::Num(2.0)))),
                _ if !e.uses_var(name) => constant(e, self.params).filter(|v| *v >= 0.0).map(|v| Expr::Num(v * v)),
                _ => None,
            }
        };
        let gap = match (size(a) || size(b)).then(|| Some((square(a)?, square(b)?))).flatten() {
            Some((a, b)) => split.split(&a)?.0.sub(&split.split(&b)?.0),
            None => {
                // |σ| と負の数の比べ
                if let (true, Some(v)) = (size(a), constant(b, self.params)) {
                    return Ok(if v < 0.0 { Cut::Never } else { Cut::Always });
                }
                if let (true, Some(v), false) = (size(b), constant(a, self.params), rel == Rel::Eq) {
                    if v < 0.0 {
                        return Ok(Cut::Always);
                    }
                }
                let (p, q) = (split.split(a)?, split.split(b)?);
                let zero = |p: &Poly| p.is_zero() || Sample::plane().vanishes(&split.text(p), self.params);
                if !(zero(&p.1) && zero(&q.1)) {
                    return Err(if rel == Rel::Eq { "複素数の等式です。媒介変数の動く曲線は |σ| = 1 や Im σ = 0 の形で書いてください".into() } else { "複素数には大小がありません。|σ| や Re σ で書いてください".into() });
                }
                p.0.sub(&q.0)
            }
        };
        Ok(domain::cut(&split.text(&gap), rel == Rel::Eq, self.params))
    }

    /// 実数の文字の区間
    fn interval(&self, name: &str, cuts: &[Cut], chosen: &mut Vec<String>) -> Result<Option<[f64; 2]>, String> {
        let mut b = [f64::NEG_INFINITY, f64::INFINITY];
        for c in cuts {
            let [lo, hi] = match c {
                Cut::Left(a) => [*a, f64::INFINITY],
                Cut::Right(a) => [f64::NEG_INFINITY, *a],
                Cut::Column(a) => [*a, *a],
                Cut::Always => continue,
                Cut::Never => return Ok(None),
                _ => return Err(format!("{0} の範囲は、0 ≤ {0} ≤ 1 のように端を数で書いてください", face(name))),
            };
            b = [b[0].max(lo), b[1].min(hi)];
        }
        let n = face(name);
        let out = match b.map(f64::is_finite) {
            [true, true] => b,
            [true, false] => {
                let top = domain::REACH.max(b[0] + domain::REACH);
                chosen.push(format!("{n} ≤ {}", domain::told(top)));
                [b[0], top]
            }
            [false, true] => {
                let low = (-domain::REACH).min(b[1] - domain::REACH);
                chosen.push(format!("{n} ≥ {}", domain::told(low)));
                [low, b[1]]
            }
            _ => {
                chosen.push(format!("|{n}| ≤ {}", domain::told(domain::REACH)));
                [-domain::REACH, domain::REACH]
            }
        };
        Ok((out[0] <= out[1]).then_some(out))
    }

    /// 長方形の中の一部だけに値を付ける条件の式（≤ 0 の所）。要らなければ空
    fn guard(&self, letters: &[Letter], conditions: &[Limits], split: &mut Splitter) -> Result<String, String> {
        let mut out: Vec<String> = Vec::new();
        for l in letters {
            let Some(chart) = &l.chart else { continue };
            let (re, im) = split.letters[&l.name].clone();
            let (re, im) = (split.text(&re), split.text(&im));
            out.extend(chart.guard.iter().map(|g| format!("@at(@at({g},x,{re}),y,{im})")));
        }
        for c in conditions.iter().filter(|c| c.letters.len() > 1) {
            let names = crate::expand::names();
            for chain in crate::parser::parse_system_with(&c.source(self, letters), &names).map_err(|e| e.to_string())? {
                for (k, rel) in chain.rels.iter().enumerate() {
                    let mut side = |e: &Expr| -> Result<Poly, String> {
                        let p = split.split(&crate::expand::expand(e, self.params)?)?;
                        if p.1.is_zero() { Ok(p.0) } else { Err(format!("範囲の条件 {} は、まだ使えません: 複素数には大小がありません", c.text)) }
                    };
                    let (a, b) = (side(&chain.exprs[k])?, side(&chain.exprs[k + 1])?);
                    match rel {
                        Rel::Eq => return Err(format!("範囲の条件 {} は、まだ使えません: 2 つの文字を結ぶ等式では、媒介変数の範囲を決められません", c.text)),
                        Rel::Lt | Rel::Le => out.push(split.text(&a.sub(&b))),
                        _ => out.push(split.text(&b.sub(&a))),
                    }
                }
            }
        }
        Ok(match out.as_slice() {
            [] => String::new(),
            [one] => format!("({one})"),
            _ => format!("max({})", out.join(",")),
        })
    }

    /// 値が無限大になる点
    fn singular(&self, letters: &[Letter], values: &[Expr], count: usize, holes: &mut Vec<[f64; 2]>, notes: &mut Vec<String>) -> Result<(), String> {
        for l in letters {
            let Some(chart) = l.chart.as_ref().filter(|c| c.moving().len() == 2) else { continue };
            // ほかの文字は、範囲の中の 1 つの値で
            let inside = |n: &str| letters.iter().find(|m| m.name == n && m.name != l.name).map(|m| match &m.chart {
                Some(c) => number(c.at(between(c.range[0]), between(c.range[1]))),
                None => number(C::new(between(m.slots[0].1), 0.0)),
            });
            let of: Vec<Expr> = values.iter().map(|v| in_z(&v.substitute(&inside), &l.name)).collect();
            let (found, full) = poles(&of, chart, self.params);
            let name = face(&l.name);
            if !full {
                notes.push(format!("値が無限大になる {name} をすべては確かめられていません。まだほかにもあるかもしれません"));
            }
            if found.is_empty() {
                continue;
            }
            let list = found.iter().take(6).map(|s| domain::point(*s)).collect::<Vec<_>>().join(", ") + if found.len() > 6 { " …" } else { "" };
            if count > 2 {
                return Err(format!("{name} = {list} で値が無限大になるので、媒介変数が実 {count} つの図はまだ描けません。範囲の行で、その点を外してください"));
            }
            notes.push(format!("{name} = {list} では値が無限大なので、そのまわりは描かずに穴を残しています"));
            holes.extend(found.iter().flat_map(|s| chart.back(*s)));
        }
        Ok(())
    }

    /// 条件で除いた点 σ ≠ 0・0 < |σ|
    fn missing(&self, letters: &[Letter], conditions: &[Limits], args: &[String], count: usize, holes: &mut Vec<[f64; 2]>, notes: &mut Vec<String>) -> Result<(), String> {
        let texts = self.spans.iter().map(|s| s.1.as_str()).chain(self.row.conditions.iter().map(String::as_str));
        for t in texts.flat_map(|t| split_at(t, '∧')).flat_map(|t| split_at(t, ',')) {
            let Some((a, b)) = t.split_once('≠') else { continue };
            let names = crate::expand::names();
            let e = crate::parser::parse_with(&format!("({a})-({b})"), &names).map_err(|e| e.to_string())?;
            let e = crate::expand::expand(&e, self.params)?;
            let Some(l) = letters.iter().find(|l| e.uses_var(&l.name)) else { continue };
            let refuse = Err(format!("範囲の条件 {} は、まだ使えません: 除く点を求められませんでした", pretty(t)));
            let (Some(chart), 1) = (&l.chart, args.iter().filter(|a| e.uses_var(a)).count()) else { return refuse };
            let e = in_z(&e, &l.name);
            let Some(Answer::All(found)) = solve(&e, chart, self.params) else { return refuse };
            let found: Vec<C> = found.into_iter().map(|r| r.at).filter(|s| chart.has(*s, self.params)).collect();
            if count == 2 {
                holes.extend(found.iter().flat_map(|s| chart.back(*s)));
            }
            if !found.is_empty() {
                notes.push(format!("{} = {} は除いた点です", face(&l.name), found.iter().map(|s| domain::point(*s)).collect::<Vec<_>>().join(", ")));
            }
        }
        for c in conditions.iter().filter(|c| c.strict) {
            for cut in &c.cuts {
                if let (Cut::Outside(o, r), [n]) = (cut, c.letters.as_slice()) {
                    if *r == 0.0 {
                        notes.push(format!("{} = {} は除いた点です", face(n), domain::point(*o)));
                    }
                }
            }
        }
        Ok(())
    }
}

impl Limits {
    /// 条件の元の文（文字が 2 つ以上のとき、もう一度読むため）
    fn source(&self, m: &Maker, letters: &[Letter]) -> String {
        let all = m.spans.iter().filter(|s| letter(s.0.trim()).is_some_and(|n| letters.iter().any(|l| l.name == n))).map(|s| s.1.as_str()).chain(m.row.conditions.iter().map(String::as_str));
        let part = |t: &str| {
            let t = t.trim();
            unwrapped(t).unwrap_or(t).trim().to_string()
        };
        all.flat_map(|t| split_at(t, '∧')).flat_map(|t| split_at(t, ',')).map(part).find(|t| pretty(t) == self.text).unwrap_or_default()
    }
}

fn between(r: [f64; 2]) -> f64 {
    r[0] + (r[1] - r[0]) * 0.618_034
}

fn number(v: C) -> Expr {
    let real = |v: f64| if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) };
    if v.im == 0.0 {
        return real(v.re);
    }
    let i = Expr::Bin(BinOp::Mul, Box::new(real(v.im)), Box::new(Expr::Const(Constant::I)));
    Expr::Bin(BinOp::Add, Box::new(real(v.re)), Box::new(i))
}

/// 文字を使わない式の、実数の値
fn constant(e: &Expr, params: &Params) -> Option<f64> {
    let mut out = [C::new(0.0, 0.0)];
    Program::compile_with(e, &[], params).ok()?.eval_batch(&[], &mut out);
    (out[0].re.is_finite() && out[0].im.abs() <= 1e-12 * (1.0 + out[0].re.abs())).then_some(out[0].re)
}

fn in_z(e: &Expr, name: &str) -> Expr {
    e.substitute(&|n| (n == name).then(|| Expr::Var(Z.into())))
}

fn at(e: &Expr, points: &[C], params: &Params) -> Vec<C> {
    let mut out = vec![C::new(f64::NAN, 0.0); points.len()];
    let i = Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(Expr::Var("@y".into())));
    let put = e.substitute(&|v| (v == Z).then(|| Expr::Bin(BinOp::Add, Box::new(Expr::Var("@x".into())), Box::new(i.clone()))));
    if let Ok(p) = Program::compile_with(&put, &["@x", "@y"], params) {
        let (xs, ys): (Vec<f64>, Vec<f64>) = points.iter().map(|z| (z.re, z.im)).unzip();
        p.eval_batch(&[&xs, &ys], &mut out);
    }
    out
}

/// 範囲を囲む長方形の中の、e = 0 の解
fn solve(e: &Expr, chart: &Chart, params: &Params) -> Option<Answer> {
    // 縁の上に解が来ないように、少し広げる
    let [a, b, c, d] = chart.bounds();
    let size = (b - a).max(d - c).max(1e-6);
    let rect = [a - 0.013_7 * size, b + 0.011_3 * size, c - 0.012_9 * size, d + 0.014_1 * size];
    Some(roots::solve(Some(e), C::new(0.0, 0.0), rect, params, &|z| at(e, z, params)))
}

/// 値が無限大になる σ（範囲の中）と、全部を確かめたか
fn poles(values: &[Expr], chart: &Chart, params: &Params) -> (Vec<C>, bool) {
    let list: RefCell<Vec<Expr>> = RefCell::new(Vec::new());
    let push = |e: &Expr| {
        let mut l = list.borrow_mut();
        if e.uses_var(Z) && l.iter().all(|x| format!("{x:?}") != format!("{e:?}")) {
            l.push(e.clone());
        }
    };
    let call = |f: Func, a: &Expr| Expr::Call(f, vec![a.clone()]);
    for v in values {
        v.rewrite(&|e| {
            match e {
                Expr::Bin(BinOp::Div, _, b) => push(b),
                Expr::Bin(BinOp::Pow, a, k) if !k.uses_var(Z) && constant(k, params).is_some_and(|k| k < 0.0) => push(a),
                Expr::Call(f, args) if args.iter().any(|a| a.uses_var(Z)) => match (f, args.as_slice()) {
                    (Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Exp | Func::Abs | Func::Re | Func::Im | Func::Conj | Func::Arg | Func::Sqrt | Func::Erf | Func::Sinc, _) => {}
                    (Func::Tan | Func::Sec, [a]) => push(&call(Func::Cos, a)),
                    (Func::Cot | Func::Csc, [a]) => push(&call(Func::Sin, a)),
                    (Func::Tanh, [a]) => push(&call(Func::Cosh, a)),
                    (Func::Ln | Func::Log10, [a]) => push(a),
                    _ => push(&Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(e.clone()))),
                },
                _ => {}
            }
            None
        });
    }
    let (mut out, mut full): (Vec<C>, bool) = (Vec::new(), true);
    for d in list.into_inner() {
        let found = match solve(&d, chart, params) {
            Some(Answer::All(v)) => v,
            Some(Answer::Some(v, _)) => {
                full = false;
                v
            }
            // 曲線の上で 0 になる分母（1/Re σ）は、値の飛ぶ所として面を切る道がある
            Some(Answer::Curve | Answer::Everywhere) => continue,
            _ => {
                full = false;
                continue;
            }
        };
        for r in found {
            if chart.has(r.at, params) && out.iter().all(|s| (s - r.at).norm() > 1e-7) {
                out.push(r.at);
            }
        }
    }
    // 近づくと大きくなり続けるものだけ（sin σ/σ の 0 は除く）
    let size = |s: C, e: f64| -> f64 {
        let ring: Vec<C> = (0..8).map(|k| s + C::from_polar(e, 0.4 + k as f64 * std::f64::consts::FRAC_PI_4)).collect();
        values.iter().flat_map(|v| at(v, &ring, params)).map(|v| v.norm()).filter(|v| !v.is_nan()).fold(0.0, f64::max)
    };
    out.retain(|s| size(*s, 1e-6) > size(*s, 1e-3) + 1.0);
    out.sort_by(|a, b| a.re.total_cmp(&b.re).then(a.im.total_cmp(&b.im)));
    (out, full)
}

/// 像の点 1 つに、元の σ がいくつあるか（範囲の中の 3 点の像で、方程式の解を全部数える）。1 つか、数えられなければ None
fn folded(values: &[Expr], chart: &Chart, face: &str, params: &Params) -> Option<String> {
    // σ そのものが成分なら、いつも 1 つ
    let plain = |e: &Expr| matches!(e, Expr::Var(_));
    if values.iter().any(plain) {
        return None;
    }
    let k = values.iter().position(|v| v.uses_var(Z))?;
    let mut counts = Vec::new();
    let mut opposite = chart.even();
    for (a, b) in [(0.371, 0.273), (0.613, 0.587), (0.829, 0.141)] {
        let from = |r: [f64; 2], t: f64| r[0] + (r[1] - r[0]) * t;
        let s = chart.at(from(chart.range[0], a), from(chart.range[1], b));
        if !chart.has(s, params) {
            return None;
        }
        let targets: Vec<C> = values.iter().map(|v| at(v, &[s], params)[0]).collect();
        if targets.iter().any(|w| !w.re.is_finite() || !w.im.is_finite()) {
            return None;
        }
        let gap = Expr::Bin(BinOp::Sub, Box::new(values[k].clone()), Box::new(number(targets[k])));
        let Some(Answer::All(found)) = solve(&gap, chart, params) else { return None };
        let same: Vec<C> = found
            .into_iter()
            .map(|r| r.at)
            .filter(|z| chart.has(*z, params) && values.iter().zip(&targets).all(|(v, w)| (at(v, &[*z], params)[0] - w).norm() <= 1e-6 * (1.0 + w.norm())))
            .collect();
        opposite &= same.len() == 2 && same.iter().any(|z| (z + s).norm() < 1e-6);
        counts.push(same.len());
    }
    let (lo, hi) = (*counts.iter().min()?, *counts.iter().max()?);
    if hi < 2 || lo == 0 {
        return None;
    }
    Some(if lo < hi {
        format!("像の点によって、元の {face} が {lo}〜{hi} 個あります（範囲の中の 3 点の像で数えました）")
    } else if opposite {
        format!("像の点ごとに、元の {face} がふつう 2 つ（{face} と −{face}）あります（範囲の中の 3 点の像で数えました）")
    } else {
        format!("像の点ごとに、元の {face} がふつう {lo} 個あります（範囲の中の 3 点の像で数えました）")
    })
}

/// 媒介変数の散らした値
struct Sample {
    names: Vec<String>,
    columns: Vec<Vec<f64>>,
}

impl Sample {
    const POINTS: usize = 48;

    fn of(slots: Vec<(String, [f64; 2])>) -> Sample {
        let at = |k: usize, j: usize| ((j + 1) as f64 * ((k + 2) as f64 * 1.618_033_988_749_895).sqrt()).fract();
        let columns = slots.iter().enumerate().map(|(k, (_, r))| (0..Self::POINTS).map(|j| r[0] + (r[1] - r[0]) * at(k, j)).collect()).collect();
        Sample { names: slots.into_iter().map(|s| s.0).collect(), columns }
    }

    fn new(letters: &[Letter]) -> Sample {
        Self::of(letters.iter().flat_map(|l| l.slots.clone()).filter(|s| !s.0.is_empty()).collect())
    }

    /// 条件の式（変数 x, y）のための平面の点
    fn plane() -> Sample {
        Self::of((0..2).map(|k| (coord_name(k), [-2.0, 2.0])).collect())
    }

    /// 式の値が、決まる所のどれでも（丸めの中で）0 か
    fn vanishes(&self, text: &str, params: &Params) -> bool {
        let vars: Vec<&str> = self.names.iter().map(String::as_str).collect();
        let Some(f) = crate::parser::parse(text).ok().and_then(|e| Program::compile_with(&crate::expand::expand(&e, params).ok()?, &vars, params).ok()) else { return false };
        let inputs: Vec<&[f64]> = self.columns.iter().map(Vec::as_slice).collect();
        let mut out = vec![C::new(0.0, 0.0); Self::POINTS];
        f.eval_batch(&inputs, &mut out);
        let known: Vec<_> = out.iter().filter(|v| v.re.is_finite() && v.im.is_finite()).collect();
        known.len() >= Self::POINTS / 4 && known.iter().all(|v| v.norm() < 1e-9)
    }
}

/// 計算エンジンの文を、説明に書く形に（`sigma ^(2)` → σ²、`((1)/(sigma))` → 1/σ）
fn pretty(text: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if !word.is_empty() {
            let (name, rest) = word.split_at(word.find('_').unwrap_or(word.len()));
            let known = crate::expand::screen_name(name);
            // 1 文字でない関数の名前の後は空ける（Re σ）
            out.push_str(&known);
            out.push_str(&rest.replace('_', "").chars().map(|c| c.to_digit(10).map_or(c, |d| ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'][d as usize])).collect::<String>());
            word.clear();
        }
    };
    let chars: Vec<char> = text.chars().collect();
    for (k, &c) in chars.iter().enumerate() {
        if c.is_alphabetic() || c == '_' || c.is_ascii_digit() && word.contains('_') {
            word.push(c);
            continue;
        }
        let named = matches!(word.as_str(), "Re" | "Im" | "Arg" | "arg" | "sin" | "cos" | "tan" | "sinh" | "cosh" | "tanh" | "ln" | "log");
        if word == "gamma" && chars[k..].iter().find(|c| **c != ' ') == Some(&'(') {
            word = "Γ".into();
        }
        flush(&mut word, &mut out);
        match c {
            '{' | '}' => {}
            ' ' if named && chars.get(k + 1).is_some_and(|c| *c != '(') => out.push(' '),
            // 文字のすぐ後の、名前が 2 文字以上の関数の前は空ける（i sinh t）
            ' ' if out.ends_with(char::is_alphanumeric) && chars[k + 1..].iter().take_while(|c| c.is_alphabetic()).count() > 1 => out.push(' '),
            ' ' => {}
            '*' => out.push('·'),
            '-' => out.push('−'),
            _ => out.push(c),
        }
    }
    flush(&mut word, &mut out);
    let mut out = out.replace("<=", " ≤ ").replace(">=", " ≥ ").replace('<', " < ").replace('>', " > ").replace('=', " = ").replace('≠', " ≠ ");
    for (from, to) in [("^(2)", "²"), ("^(3)", "³"), ("^(4)", "⁴"), ("^(5)", "⁵"), ("^(6)", "⁶")] {
        out = out.replace(from, to);
    }
    // 1 つの文字・数だけの括弧を外す。abs(…) は |…|
    loop {
        let cs: Vec<char> = out.chars().collect();
        let mut next = None;
        for (k, c) in cs.iter().enumerate().filter(|(_, c)| **c == '(') {
            let _ = c;
            let mut depth = 0;
            let Some(end) = (k..cs.len()).find(|&j| {
                depth += i32::from(cs[j] == '(') - i32::from(cs[j] == ')');
                depth == 0
            }) else { break };
            let inner: String = cs[k + 1..end].iter().collect();
            let before: String = cs[..k].iter().collect();
            let after: String = cs[end + 1..].iter().collect();
            if let (Some(b), 1) = (before.strip_suffix("conj"), inner.chars().count()) {
                next = Some(format!("{b}{inner}\u{304}{after}"));
            } else if let Some(b) = before.strip_suffix("abs") {
                next = Some(format!("{b}|{inner}|{after}"));
            } else if !before.ends_with(|c: char| c.is_alphabetic() || "^'".contains(c)) && (inner.chars().all(|c| c.is_alphanumeric()) || inner.starts_with('(') && unwrapped(&inner).is_some() || before.is_empty() && after.is_empty() || !inner.contains(['+', '−', ',', ' ']) && !after.starts_with(['²', '³', '⁴', '^', '/'])) {
                next = Some(format!("{before}{inner}{after}"));
            }
            if next.is_some() {
                break;
            }
        }
        match next {
            Some(n) => out = n,
            None => return out.trim().to_string(),
        }
    }
}
