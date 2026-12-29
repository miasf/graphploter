//! 条件で決めた写像の答えを、文・定義の行・ボタンにする（文書 36 の RG5）。答え方は 4 通り:
//! 1 つに決まる・2 つ以上ある・無い x がある（ある所も書く）・決められない

use super::given::Kind;
use super::real::{self, Branch, Found};
use super::text::{self, var};
use super::{Answer, Map, Picture, Shown};
use crate::eval::Params;
use crate::expand::{pretty_name, screen_name};
use crate::judge::Given;
use crate::limit::number_text;
use crate::parser::{Expr, Formula, SetE};

/// 1 つに決めるために足してみる条件（値の下端・上端。文は値の文字を付けて作る）
const EXTRA: [(Option<&str>, Option<&str>); 4] = [(Some("0"), None), (None, Some("0")), (Some("0"), Some("π")), (Some("-π/2"), Some("π/2"))];

pub(super) fn number(v: f64) -> String {
    number_text(if v == 0.0 { 0.0 } else { v })
}

/// 引数の並び `x`・`(a, b)`
fn letters(map: &Map) -> String {
    let v: Vec<String> = map.args.iter().map(|a| screen_name(a)).collect();
    if v.len() == 1 { v[0].clone() } else { format!("({})", v.join(", ")) }
}

fn name(map: &Map) -> String {
    pretty_name(&map.name)
}

fn value(map: &Map) -> String {
    screen_name(&map.value)
}

/// 値の並び（小さい順）
pub(super) fn values(v: &[Given]) -> String {
    let one = |g: &Given| match g {
        Given::Exact(e) => text::shown(e, &Params::new()),
        Given::Near(v) => format!("約 {}", number((v * 1e6).round() / 1e6)),
        Given::Set(_) => "（集合）".into(),
    };
    let more = if v.len() > 6 { " など" } else { "" };
    format!("{}{more}", v.iter().take(6).map(one).collect::<Vec<_>>().join("、"))
}

/// 候補の集合の LaTeX `$\\{-2,\\ 2\\}$`
pub(super) fn set(v: &[Given], params: &Params) -> Option<String> {
    let one = |g: &Given| match g {
        Given::Exact(e) => text::tex(e, &[], params),
        Given::Near(v) => Some(number((v * 1e6).round() / 1e6).replace('−', "-")),
        Given::Set(_) => None,
    };
    let list: Vec<String> = v.iter().take(6).map(one).collect::<Option<_>>()?;
    let more = if v.len() > 6 { ",\\ \\dots" } else { "" };
    Some(format!("$\\{{{}{more}\\}}$", list.join(",\\ ")))
}

/// 引数の値 `x = 4`
fn at(map: &Map, x: &[String]) -> String {
    map.args.iter().zip(x).map(|(a, v)| format!("{} = {v}", screen_name(a))).collect::<Vec<_>>().join("、")
}

/// 値のある所の文 `x ≥ 0`（引数が 1 つのとき）
pub(super) fn place(map: &Map, d: &Formula, params: &Params) -> Option<String> {
    let [a] = map.args.as_slice() else { return written(map, d, params) };
    let ends = crate::views::line_ends(&SetE::Builder { point: var(a), cond: Box::new(d.clone()) }, params)?;
    if ends.is_empty() || ends.len() > 4 {
        return None;
    }
    let letter = screen_name(a);
    let show = |e: &Expr| text::shown(e, params);
    let one = |(lo, hi): &((f64, Expr, bool), (f64, Expr, bool))| {
        let sign = |open: bool| if open { "<" } else { "≤" };
        match (lo.0.is_finite(), hi.0.is_finite()) {
            _ if lo.0 == hi.0 => format!("{letter} = {}", show(&lo.1)),
            (true, true) => format!("{} {} {letter} {} {}", show(&lo.1), sign(lo.2), sign(hi.2), show(&hi.1)),
            (true, false) => format!("{letter} {} {}", if lo.2 { ">" } else { "≥" }, show(&lo.1)),
            (false, true) => format!("{letter} {} {}", sign(hi.2), show(&hi.1)),
            _ => format!("全部の {letter}"),
        }
    };
    Some(ends.iter().map(one).collect::<Vec<_>>().join(" か "))
}

/// 引数が 2 つ以上の条件の文（大小だけの「かつ」「または」）
fn written(map: &Map, d: &Formula, params: &Params) -> Option<String> {
    let tex = |e: &Expr| text::tex(e, &map.args, params);
    let list = |v: &[Formula], by: &str| -> Option<String> { (v.len() <= 4).then(|| v.iter().map(|g| written(map, g, params)).collect::<Option<Vec<_>>>().map(|v| v.join(by)))? };
    match d {
        Formula::And(v) => list(v, " かつ "),
        Formula::Or(v) => list(v, " か "),
        Formula::Chain(c) => {
            let sign = |r: &crate::parser::Rel| match r {
                crate::parser::Rel::Eq => "=",
                crate::parser::Rel::Lt => "<",
                crate::parser::Rel::Le => "\\le ",
                crate::parser::Rel::Gt => ">",
                crate::parser::Rel::Ge => "\\ge ",
            };
            let mut out = tex(&c.exprs[0])?;
            for (r, e) in c.rels.iter().zip(&c.exprs[1..]) {
                out.push_str(sign(r));
                out.push_str(&tex(e)?);
            }
            Some(format!("${out}$"))
        }
        Formula::Ne(a, b) => Some(format!("${}\\ne {}$", tex(a)?, tex(b)?)),
        _ => None,
    }
}

/// 数から数への写像の答え
pub(super) fn real(map: &Map, body: &str, found: Found, params: &Params) -> Answer {
    let (n, y, xs) = (name(map), value(map), letters(map));
    let place = found.domain.as_ref().and_then(|d| place(map, d, params));
    let mut notes = Vec::new();
    let definition = if found.single == Some(false) { None } else { definition(map, &found, params) };
    let nowhere = found.branches.as_ref().is_some_and(|b| b.is_empty());
    let (kind, why) = match (found.single, found.everywhere) {
        _ if nowhere => (format!("{n} の条件を満たす {y} は、どの {xs} にもありません"), format!("{n} の条件を満たす {y} はありません")),
        (Some(false), _) => {
            let example = found.many.as_ref().map(|(x, v)| format!("。{} のとき {y} は {}", at(map, &x.iter().map(|e| text::shown(e, params)).collect::<Vec<_>>()), values(v))).unwrap_or_default();
            (format!("{n} は 1 つに決まりません（{y} が 2 つ以上ある {xs} がある{example}）"), format!("{n} は 1 つに決まりません（値が 2 つ以上ある {xs} がある）"))
        }
        (Some(true), Some(true)) => (format!("{n} の定義: どの {xs} にも、{y} がちょうど 1 つに決まる"), String::new()),
        (Some(true), Some(false)) | (Some(true), None) if place.is_some() || found.everywhere == Some(false) || found.domain.is_some() => {
            let only = place.as_ref().map_or_else(|| "ある所では".to_string(), |p| format!("{p} で"));
            (format!("{n} の定義: {only}、{y} がちょうど 1 つに決まる（ほかの {xs} には無い）"), String::new())
        }
        (Some(true), _) => (format!("{n} の定義: {y} は多くても 1 つ（どの {xs} にもあるかは決められません）"), String::new()),
        (None, _) => (format!("{n} の定義: {y} が 1 つに決まるかは決められません"), String::new()),
    };
    if let (Some(x), true) = (&found.none, found.single != Some(false)) {
        notes.push(format!("{} では、条件を満たす {y} がありません", at(map, &x.iter().map(|e| text::shown(e, params)).collect::<Vec<_>>())));
    }
    if let (Some(b), true) = (found.branches.as_deref(), definition.is_some()) {
        notes.push(match b {
            [b] if !b.numeric => {
                let mut names = map.args.clone();
                names.extend(params.keys().cloned());
                let head = format!("{}\\left({}\\right)", latex(&map.name), map.args.iter().map(|a| latex(a)).collect::<Vec<_>>().join(","));
                text::tex(&b.value, &names, params).map_or_else(|| "式で解けました".into(), |t| format!("式で解くと ${head}={t}$"))
            }
            v if v.iter().any(|b| b.numeric) => "式では解けないので、値は数値で求めます（微分は陰関数の微分で）".into(),
            _ => "所ごとに、式で解けました".into(),
        });
    }
    if nowhere {
        notes.clear();
    } else if definition.is_none() && found.single == Some(true) {
        notes.push("値の式は作れないので、決まった数だけを渡せます".into());
    } else if definition.is_none() && found.single.is_none() {
        notes.push("値を求める式を作れないので、ほかの行では使えません".into());
    } else if found.single.is_none() {
        notes.push(format!("{y} が見つかった範囲でちょうど 1 つの所だけ、値を出します"));
    }
    let extra = if found.single == Some(false) { extras(map, body, &found, params) } else { Vec::new() };
    let picture = (map.args.len() == 1).then(|| picture(map, body, found.single == Some(false))).flatten();
    let why = if definition.is_none() && why.is_empty() { format!("{n} の値を求める式を作れません") } else { why };
    let total = found.everywhere == Some(true);
    Answer {
        definition,
        why,
        by_value: None,
        sure: found.single == Some(true) && !nowhere,
        total,
        domain: if total { None } else { found.domain },
        shown: Shown { name: map.name.clone(), kind, notes, defines: true, uses: Vec::new(), extra, picture },
        map: map.clone(),
        sliders: Vec::new(),
    }
}

/// 名前の LaTeX
fn latex(n: &str) -> String {
    crate::exact::latex::to_latex(&crate::exact::term::Term::Sym(n.into()), &crate::exact::latex::Style::default())
}

/// 導いた定義の行 `g(x)=…`
fn definition(map: &Map, found: &Found, params: &Params) -> Option<String> {
    let branches = found.branches.as_deref().filter(|b| !b.is_empty())?;
    if found.single.is_none() && branches.len() > 1 {
        return None;
    }
    let names: Vec<String> = map.args.clone();
    let of = |b: &Branch| -> Option<String> {
        if !b.numeric {
            return text::engine(&b.value, &names, params);
        }
        let Expr::Binder { var, args, body, .. } = &b.value else { return None };
        // 値の文字は、引数に渡した式の文字とぶつからない名前に
        let own = format!("{}{}", map.value, crate::generic::MARK);
        let body = body.substitute(&|n| (n == var).then(|| text::var(&own)));
        // 値がいつもあって 1 つと分かっていれば、その印を付ける
        let sure = if found.single == Some(true) && found.everywhere == Some(true) { ",1" } else { "" };
        Some(format!("(@{}({},{},{}{sure}) ({}))", crate::relation::implicit::TEXT, crate::views::written(&own), text::plain(&args[0])?, text::plain(&args[1])?, text::plain(&body)?))
    };
    let left = format!("{}({})", crate::views::written(&map.name), map.args.iter().map(|a| crate::views::written(a)).collect::<Vec<_>>().join(","));
    // 条件が、値の式そのものに値のある所だけなら、書かない
    let free = |b: &Branch| {
        let mut natural = Vec::new();
        b.guards.is_empty() || !b.numeric && real::domain(&b.value, params, &mut natural).is_some() && b.guards.iter().all(|g| natural.contains(g))
    };
    if let [b] = branches {
        if free(b) {
            return Some(format!("{left}={}", of(b)?));
        }
    }
    let cases: Vec<String> = branches
        .iter()
        .map(|b| {
            let cond = if b.guards.is_empty() { "0=0".into() } else { b.guards.iter().map(|g| Some(format!("({})", text::formula(g)?))).collect::<Option<Vec<_>>>()?.join("∧") };
            Some(format!("{},{cond}", of(b)?))
        })
        .collect::<Option<_>>()?;
    Some(format!("{left}=@cases({})", cases.join(";")))
}

/// 足すと 1 つに決まる条件
fn extras(map: &Map, body: &str, found: &Found, params: &Params) -> Vec<(String, String)> {
    let y = crate::views::written(&map.value);
    let mut out: Vec<(String, String)> = Vec::new();
    for (lo, hi) in EXTRA {
        // π の範囲は、0 で分ける条件が 2 つともだめなときだけ
        if out.len() >= 2 || !out.is_empty() && lo.is_some() && hi.is_some() {
            break;
        }
        let part = |s: &str| if s.starts_with('-') { format!("({s})") } else { s.to_string() };
        let more: Vec<String> = [lo.map(|a| format!("{y}≥{}", part(a))), hi.map(|b| format!("{y}≤{}", part(b)))].into_iter().flatten().collect();
        let Ok(f) = crate::parser::parse_formula(&format!("({body})∧{}", more.join("∧")), &crate::expand::names()) else { continue };
        let new = real::decide(map, &f, params, true);
        if new.single != Some(true) {
            continue;
        }
        // 値のある所がせまくならないもの
        let same = new.everywhere == Some(true)
            || match (&found.domain, &new.domain) {
                (Some(old), Some(new)) => real::follows(map, old, new, params),
                _ => false,
            };
        // 端の数が値の範囲いっぱいでない・どこにも値が無いものは除く
        if !same && !(found.domain.is_none() && new.domain.is_some()) {
            continue;
        }
        let tex = |s: &str| s.replace("-π/2", "-\\frac{\\pi}{2}").replace("π/2", "\\frac{\\pi}{2}").replace('π', "\\pi");
        let plain = |s: &str| s.replace('-', "−");
        let (v, w) = (value(map), latex(&map.value));
        out.push(match (lo, hi) {
            (Some(a), Some(b)) => (format!("{} ≤ {v} ≤ {}", plain(a), plain(b)), format!("{}\\le {w}\\le {}", tex(a), tex(b))),
            (Some(a), None) => (format!("{v} ≥ {}", plain(a)), format!("{w}\\ge {}", tex(a))),
            (_, b) => (format!("{v} ≤ {}", plain(b.unwrap_or("0"))), format!("{w}\\le {}", tex(b.unwrap_or("0")))),
        });
    }
    out
}

/// 条件の曲線の文: 引数を x、値を y に
fn picture(map: &Map, body: &str, many: bool) -> Option<Picture> {
    let s = crate::generic::Scan::new(body)?;
    let (mut out, mut from) = (String::new(), 0);
    let swap = |n: &str| if n == map.args[0] { Some("x") } else if n == map.value { Some("y") } else { None };
    // もとから x・y を別の意味で使っていれば（スライダーなど）、絵にしない
    if s.names().iter().any(|n| ["x", "y", "z"].contains(&n.as_str()) && swap(n).is_none()) {
        return None;
    }
    for k in 0..s.len_tokens() {
        let Some(crate::parser::Tok::Var(n)) = s.tok(k) else { continue };
        let Some(new) = swap(n) else { continue };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!(" {new} "));
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    Some(Picture { text: out, names: (screen_name(&map.args[0]), value(map)), many, faint: false })
}

/// 1 つに決まらない写像のグラフの行: 候補の枝を全部、薄く
pub(super) fn branches(a: &Answer) -> Shown {
    Shown {
        name: a.map.name.clone(),
        // 1 行に（グラフの行と替わっても、高さが変わらないように）
        kind: "1 つに決まりません（候補の枝をすべて表示）".into(),
        notes: Vec::new(),
        uses: a.shown.uses.clone(),
        extra: Vec::new(),
        picture: a.shown.picture.clone().map(|p| Picture { faint: true, ..p }),
        defines: false,
    }
}

/// 点・行列・集合を渡す写像の行
pub(super) fn by_value(map: &Map, kind: Kind) -> Answer {
    let what = match kind {
        Kind::Set => "集合",
        Kind::Space => "点・行列",
    };
    let (n, y) = (name(map), value(map));
    let shown = Shown {
        name: map.name.clone(),
        kind: format!("{n} の定義（{what}を渡す写像）"),
        notes: vec![format!("渡した{what}ごとに条件を解いて、{y} がちょうど 1 つのときだけ値にします（どの{what}でも 1 つかは、ここでは決めていません）")],
        defines: true,
        ..Default::default()
    };
    Answer { map: map.clone(), definition: None, shown, why: String::new(), by_value: Some(kind), domain: None, sure: false, total: false, sliders: Vec::new() }
}

/// 整数の値の写像で、見本を調べた結果
pub(super) struct Checked {
    pub count: usize,
    /// 調べた範囲の文
    pub span: String,
    /// 引数が全部整数か
    pub ints: bool,
    /// 全部の引数で 1 つと、文の判定で決まったか
    pub sure: bool,
    pub many: Option<(Vec<f64>, Vec<f64>)>,
    pub none: Option<Vec<f64>>,
    pub unknown: bool,
}

/// 整数の値の写像の答え
pub(super) fn whole(map: &Map, definition: String, c: Checked) -> Answer {
    let (n, y, xs) = (name(map), value(map), letters(map));
    let list = |v: &[f64]| v.iter().map(|v| number(*v)).collect::<Vec<_>>();
    let mut notes = Vec::new();
    let looked = format!("{} の{} {} 個", c.span, if c.ints { "整数" } else { "" }, c.count).replace("の ", "の");
    let (kind, why) = if let Some((x, v)) = &c.many {
        let kind = format!("{n} は 1 つに決まりません（{} のとき {y} は {}{}）", at(map, &list(x)), list(v).join("、"), if v.len() > 5 { " など" } else { "" });
        (kind, format!("{n} は 1 つに決まりません（値が 2 つ以上ある {xs} がある）"))
    } else if let Some(x) = &c.none {
        notes.push(format!("{} では、条件を満たす {y} がありません", at(map, &list(x))));
        (format!("{n} の定義（整数の値）: {y} が無い {xs} がある"), String::new())
    } else if c.sure {
        (format!("{n} の定義（整数の値）: どの {xs} にも、{y} がちょうど 1 つに決まる"), String::new())
    } else if c.unknown {
        notes.push(format!("{looked}の中に、調べ切れないものがあります"));
        (format!("{n} の定義（整数の値）: {y} が 1 つに決まるかは決められません"), String::new())
    } else {
        notes.push("全部で 1 つに決まるかは決められません。使うときに、渡した値ごとに確かめます".into());
        (format!("{n} の定義（整数の値）: 調べた {looked}では、{y} がちょうど 1 つ"), String::new())
    };
    let definition = c.many.is_none().then_some(definition);
    let shown = Shown { name: map.name.clone(), kind, notes, defines: true, ..Default::default() };
    Answer { map: map.clone(), definition, shown, why, by_value: None, domain: None, sure: c.sure, total: c.sure, sliders: Vec::new() }
}
