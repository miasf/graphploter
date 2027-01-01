//! グラフの頂点・辺・面の数と、次数の公式。
//!
//! | 書き方 | 決め方 |
//! |---|---|
//! | $\sum_{v\in V}\deg(v)=2\lvert E\rvert$（$V$・$E$ を決めていない） | 握手の補題: 次数の和は辺の数の 2 倍 |
//! | $V=\{1,2,3\},\ E=\{\{1,2\},\{2,3\}\}$ の下の $\deg(2)=2$・$\lvert\{e\in E\mid v\in e\}\rvert$・$\sum_{v\in V}\deg(v)$ | 書いた辺から数える |
//! | 同じ $V$・$E$ の下の $\forall v\in V\ \deg(v)=2$・$\max_{v\in V}\deg(v)$・$\{v\in V\mid\deg(v)=1\}$ | 頂点を 1 つずつ入れる |
//! | $V-E+F=2,\ 3F\le2E$ の下の $E\le3V-6$ | 正の整数の 1 次式の文に |
//!
//! $V-E+F=2$ だけの行は、どのグラフでも成り立つ式ではない（連結で平面に描けるグラフの式）ので、条件と読む

use super::{depends, Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::generic::Scan;
use crate::parser::{Expr, Formula, Rel, Tok};
use crate::textbook::chance::poly::{self, Frac, Poly};
use crate::views::set_of_sets::{bare, braced, matching, outside, split};

/// 書いたグラフ: 頂点と、辺の両端
struct Graph {
    vertices: Vec<String>,
    edges: Vec<(String, String)>,
}

fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

impl Graph {
    /// 行 $V=\{1,2,3\}$ と $E=\{\{1,2\},\dots\}$（$E=\{(1,2),\dots\}$ は有向の辺）
    fn read(sheet: &Sheet) -> Option<Graph> {
        let row = |n: &str| sheet.others.iter().find_map(|l| l.trim().strip_prefix(n).map(str::trim_start).and_then(|r| r.strip_prefix('=')).map(tight));
        let (v, e) = (row("V")?, row("E")?);
        let vertices: Vec<String> = split(braced(bare(&v))?, |c| c == ',').into_iter().map(String::from).collect();
        let edges = split(braced(bare(&e))?, |c| c == ',')
            .into_iter()
            .map(|p| {
                let inner = braced(p)?;
                let ends = split(inner, |c| c == ',');
                let [a, b] = ends.as_slice() else { return None };
                (a != b && [a, b].iter().all(|x| vertices.iter().any(|v| v == *x))).then(|| (a.to_string(), b.to_string()))
            })
            .collect::<Option<Vec<_>>>()?;
        // 同じ辺を 2 回書いても 1 本
        let mut once: Vec<(String, String)> = Vec::new();
        for (a, b) in edges {
            if !once.iter().any(|(p, q)| *p == a && *q == b || *p == b && *q == a) {
                once.push((a, b));
            }
        }
        Some(Graph { vertices, edges: once })
    }

    fn degree(&self, v: &str) -> Option<usize> {
        self.vertices.iter().any(|x| x == v).then(|| self.edges.iter().filter(|(a, b)| a == v || b == v).count())
    }
}

/// `⦃e∣(e∈E)∧(v∈e)⦄`・`⦃e∈E∣v∈e⦄` の v
fn touching(inner: &str) -> Option<String> {
    let t = tight(inner);
    let (head, cond) = t.split_once('∣')?;
    let (e, cond) = match head.split_once('∈') {
        Some((e, "E")) => (e.to_string(), cond.to_string()),
        Some(_) => return None,
        None => {
            let parts = split(cond, |c| c == '∧');
            let [a, b] = parts.as_slice() else { return None };
            (bare(a) == format!("{head}∈E")).then_some(())?;
            (head.to_string(), bare(b).to_string())
        }
    };
    let (v, of) = cond.split_once('∈')?;
    (of == e && e.len() == 1 && !v.is_empty() && v.chars().all(char::is_alphanumeric)).then(|| v.to_string())
}

/// 次数の書き方 `@deg (v)`・`@deg v`・`abs(⦃e∣…⦄)`・`{count} (⦃…⦄)` を、`by(v)` の文に
fn degrees(t: &str, by: &dyn Fn(&str) -> Option<String>) -> Option<(String, bool)> {
    let (mut out, mut rest, mut hit) = (String::new(), t, false);
    while let Some((at, head)) = ["@deg", "abs(", "{count}"].iter().filter_map(|h| rest.find(h).map(|k| (k, *h))).min() {
        out += &rest[..at];
        let after = rest[at + head.trim_end_matches('(').len()..].trim_start();
        let (inner, next) = if after.starts_with('(') {
            let end = matching(after)?;
            (after[1..end].trim(), &after[end + 1..])
        } else {
            let end = after.find(|c: char| !c.is_alphanumeric()).unwrap_or(after.len());
            (&after[..end], &after[end..])
        };
        let of = if head == "@deg" {
            let v = tight(inner);
            (!v.is_empty() && v.chars().all(char::is_alphanumeric)).then_some(v)
        } else {
            braced(inner).and_then(touching)
        };
        match of {
            Some(v) => {
                out += &by(&v)?;
                hit = true;
            }
            None => out += &rest[at..rest.len() - next.len()],
        }
        rest = next;
    }
    Some((out + rest, hit))
}

/// ほかの行か、スライダーが決めた名前か
fn settled(sheet: &Sheet, t: &str, n: &str) -> bool {
    sheet.params.contains_key(n) || sheet.others.iter().any(|l| l.trim() != t && crate::derivatives::decides(l, n))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if t.contains('⟦') {
        return Ok(None);
    }
    if t.starts_with("@forall") || t.starts_with("@exists") {
        return Ok(everywhere(t, sheet, notes));
    }
    Ok(drawn(t, sheet, notes).or_else(|| any(t, sheet, notes)).or_else(|| simple(t, sheet, notes)).or_else(|| plane(t, sheet, notes)))
}

/// 条件の外の値の無い所は None
fn truth(f: &Formula) -> Option<bool> {
    let value = |e: &Expr| crate::discrete::complex_letters::value(e, &crate::eval::Params::new()).map(|v| v.0).filter(|v| v.im == 0.0).map(|v| v.re);
    Some(match f {
        Formula::Chain(c) => {
            let v: Vec<f64> = c.exprs.iter().map(value).collect::<Option<_>>()?;
            c.rels.iter().enumerate().all(|(k, r)| {
                let d = v[k] - v[k + 1];
                match r {
                    Rel::Eq => d.abs() < 1e-9,
                    Rel::Lt => d < -1e-9,
                    Rel::Le => d < 1e-9,
                    Rel::Gt => d > 1e-9,
                    Rel::Ge => d > -1e-9,
                }
            })
        }
        Formula::Ne(a, b) => (value(a)? - value(b)?).abs() > 1e-9,
        Formula::And(v) => v.iter().map(truth).collect::<Option<Vec<_>>>()?.into_iter().all(|t| t),
        Formula::Or(v) => v.iter().map(truth).collect::<Option<Vec<_>>>()?.into_iter().any(|t| t),
        Formula::Not(a) => !truth(a)?,
        Formula::Implies(a, b) => !truth(a)? || truth(b)?,
        Formula::Iff(a, b) => truth(a)? == truth(b)?,
        _ => return None,
    })
}

/// 文字に頂点を入れる
fn at_vertex(t: &str, v: &str, x: &str) -> Option<String> {
    let s = Scan::new(t)?;
    let (mut out, mut last) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if matches!(s.tok(k), Some(Tok::Var(w)) if w == v) {
            out += &s.chars(last, s.start(k));
            out += x;
            last = s.end(k);
        }
    }
    Some(out + &s.chars(last, s.len()))
}

/// 頂点を全部入れた文 $\deg(1)\ge1$・$\{1,2\}\in E\Rightarrow\dots$ の真偽
fn instance(graph: &Graph, t: &str) -> Option<bool> {
    let (now, _) = degrees(t, &|v| graph.degree(v).map(|d| format!("({d})")))?;
    // 辺か・頂点が等しいか
    let mut now = tight(&now);
    for (sign, yes) in [("∈E", "1=1"), ("∉E", "1=0")] {
        while let Some(at) = now.find(sign).filter(|k| !now[k + sign.len()..].starts_with(char::is_alphanumeric)) {
            let from = now[..at].rfind('⦃')?;
            let ends = split(braced(&now[from..at])?, |c| c == ',');
            let [a, b] = ends.as_slice() else { return None };
            [a, b].iter().all(|x| graph.vertices.iter().any(|v| v == *x)).then_some(())?;
            let edge = graph.edges.iter().any(|(p, q)| p == a && q == b || p == b && q == a);
            now = format!("{}{}{}", &now[..from], if edge { yes } else if yes == "1=1" { "1=0" } else { "1=1" }, &now[at + sign.len()..]);
        }
    }
    for (name, k) in [("abs(V)", graph.vertices.len()), ("abs(E)", graph.edges.len())] {
        now = now.replace(name, &format!("({k})"));
    }
    // 文字の名前の頂点どうしは、違う数に
    for (k, v) in graph.vertices.iter().enumerate().filter(|x| x.1.parse::<f64>().is_err()) {
        now = at_vertex(&now, v, &format!("({})", 1000 + k))?;
    }
    truth(&crate::parser::parse_formula(&now, &[]).ok()?)
}

/// 書いたグラフの頂点の上の $\forall v\in V$・$\exists v\in V$
fn everywhere(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains("@deg") && !t.contains("∈E") || !tight(t).contains("∈V)") {
        return None;
    }
    let graph = Graph::read(sheet)?;
    let (mut heads, mut rest): (Vec<(bool, String)>, &str) = (Vec::new(), t);
    while let Some((all, r)) = rest.strip_prefix("@forall").map(|r| (true, r)).or_else(|| rest.strip_prefix("@exists").map(|r| (false, r))) {
        let end = matching(r)?;
        let over = tight(&r[1..end]);
        heads.push((all, over.strip_suffix("∈V")?.to_string()));
        rest = r[end + 1..].trim();
    }
    let body = bare(rest);
    // 満たさない（∃ なら満たす）頂点の組も返す
    fn decide(graph: &Graph, heads: &[(bool, String)], body: &str) -> Option<(bool, Vec<String>)> {
        let Some(((all, v), rest)) = heads.split_first() else { return Some((instance(graph, body)?, Vec::new())) };
        for x in &graph.vertices {
            let (held, mut with) = decide(graph, rest, &at_vertex(body, v, x)?)?;
            if held != *all {
                with.insert(0, format!("{} = {x}", crate::expand::screen_name(v)));
                return Some((held, with));
            }
        }
        Some((*all, Vec::new()))
    }
    let (held, with) = decide(&graph, &heads, body)?;
    let with = with.join("、");
    notes.push(listing(&graph));
    depends(t, vec!["V".into(), "E".into()]);
    let kind = match (held, heads.iter().all(|h| h.0), with.is_empty()) {
        (true, _, true) => "成り立つ（真）（頂点を全部調べました）".to_string(),
        (true, _, false) => format!("成り立つ（真）。例: {with}"),
        (false, true, false) => format!("成り立たない（偽）。反例: {with}"),
        (false, ..) => "成り立たない（偽）（頂点を全部調べました）".to_string(),
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

fn listing(graph: &Graph) -> String {
    format!("頂点 {} 個・辺 {} 本から数えました: {}", graph.vertices.len(), graph.edges.len(), graph.vertices.iter().filter_map(|x| Some(format!("deg({x}) = {}", graph.degree(x)?))).collect::<Vec<_>>().join("、"))
}

/// 書いたグラフの次数を数に
fn drawn(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let squeezed = tight(t);
    let alias = |l: &str| -> Option<String> {
        // $d(v)=\lvert\{e\in E\mid v\in e\}\rvert$ の名前
        let (h, b) = l.split_once('=')?;
        let (n, args) = crate::parser::definition_head(&format!("{h}=0"))?;
        let [v] = args.as_slice() else { return None };
        let inner = b.trim().strip_prefix("abs(")?.strip_suffix(')')?;
        (touching(braced(inner.trim())?)? == *v).then_some(n)
    };
    if !squeezed.contains("@deg") && !squeezed.contains("∈E") && !sheet.others.iter().any(|l| l.contains("∈E")) {
        return None;
    }
    let graph = Graph::read(sheet)?;
    if squeezed.starts_with("V=") || squeezed.starts_with("E=") {
        return None;
    }
    // 名前 d(v) を @deg(v) に
    let mut now = t.to_string();
    for n in sheet.others.iter().filter(|l| l.trim() != t).filter_map(|l| alias(l.trim())) {
        let s = Scan::new(&now)?;
        let mut out = String::new();
        let mut last = 0;
        for k in 0..s.len_tokens() {
            if matches!(s.tok(k), Some(Tok::Var(v)) if *v == n) && s.tok(k + 1) == Some(&Tok::LParen) {
                out += &s.chars(last, s.start(k));
                out += "@deg ";
                last = s.end(k);
            }
        }
        now = out + &s.chars(last, s.len());
    }
    // 次数の定義の行
    let head = tight(now.split('=').next()?);
    if let Some(v) = head.strip_prefix("@deg(").and_then(|r| r.strip_suffix(')')).filter(|v| v.len() == 1 && v.starts_with(|c: char| c.is_ascii_lowercase())) {
        let right = now.split_once('=')?.1.trim();
        let own = right.strip_prefix("abs(").and_then(|r| r.strip_suffix(')')).and_then(|r| touching(braced(r.trim())?));
        if own.as_deref() == Some(v) {
            let all: Vec<String> = graph.vertices.iter().filter_map(|x| Some(format!("deg({x}) = {}", graph.degree(x)?))).collect();
            return Some(answer(Answer { kind: format!("頂点 {v} の次数（{v} を端に持つ辺の数）の定義: {}", all.join("、")), latex: String::new() }));
        }
    }
    let mut hit = false;
    // $\{v\in V\mid\deg(v)=1\}$ を、頂点を並べた集合に
    let mut from = 0;
    while let Some(at) = now[from..].find('⦃').map(|k| k + from) {
        let end = at + matching(&now[at..])?;
        from = at + '⦃'.len_utf8();
        let inner = tight(&now[from..end]);
        let Some((v, cond)) = inner.split_once('∣').filter(|x| x.1.contains("@deg")) else { continue };
        let (v, cond) = match v.split_once('∈') {
            Some((v, "V")) => (v, cond.to_string()),
            Some(_) => return None,
            None => {
                let all = split(cond, |c| c == '∧');
                let (first, rest) = all.split_first()?;
                (bare(first) == format!("{v}∈V")).then_some(())?;
                (v, rest.join("∧"))
            }
        };
        let list: Vec<&str> = graph.vertices.iter().map(|x| Some((x.as_str(), instance(&graph, &at_vertex(&cond, v, x)?)?))).collect::<Option<Vec<_>>>()?.into_iter().filter(|x| x.1).map(|x| x.0).collect();
        let set = if list.is_empty() { "∅".to_string() } else { format!("⦃{}⦄", list.join(",")) };
        now = format!("{}{set}{}", &now[..at], &now[end + '⦄'.len_utf8()..]);
        from = at + set.len();
        hit = true;
    }
    // $\max_{v\in V}\deg(v)$ を、頂点の値の最大に
    for (word, f) in [("@choicemax(", "max"), ("@choicemin(", "min"), ("@max(", "max"), ("@min(", "min")] {
        while let Some(at) = now.find(word) {
            let open = at + word.len() - 1;
            let end = open + matching(&now[open..])?;
            let over = tight(&now[open + 1..end]);
            let v = over.strip_suffix("∈V")?;
            let body = &now[end + 1..];
            let stop = outside(body, |c| "+-=<>≤≥≠,∧⇒⇔".contains(c)).first().map_or(body.len(), |x| x.0);
            let terms: Vec<String> = graph.vertices.iter().map(|x| degrees(&body[..stop], &|w| graph.degree(if w == v { x } else { w }).map(|d| format!("({d})"))).filter(|r| r.1).map(|r| r.0.trim().to_string())).collect::<Option<_>>()?;
            let all = terms.into_iter().reduce(|a, b| format!("{f}({a},{b})"))?;
            now = format!("{}{all}{}", &now[..at], &body[stop..]);
            hit = true;
        }
    }
    // $\sum_{v\in V}$ を、頂点を並べた和に
    while let Some(at) = now.find("@sumset(") {
        let open = at + "@sumset".len();
        let end = open + matching(&now[open..])?;
        let over = tight(&now[open + 1..end]);
        let (v, range) = over.split_once(';')?;
        (range == format!("{v}∈V")).then_some(())?;
        let body = &now[end + 1..];
        // 和の中身は、次の +・−・関係まで
        let stop = outside(body, |c| "+-=<>≤≥≠,∧⇒⇔".contains(c)).first().map_or(body.len(), |x| x.0);
        let terms: Vec<String> = graph.vertices.iter().map(|x| {
            degrees(&body[..stop], &|w| graph.degree(if w == v { x } else { w }).map(|d| format!("({d})"))).filter(|r| r.1 && !Scan::new(&r.0).is_some_and(|s| s.names().iter().any(|n| n == v))).map(|r| r.0.trim().to_string())
        }).collect::<Option<_>>()?;
        now = format!("{}({}){}", &now[..at], terms.join("+"), &body[stop..]);
        hit = true;
    }
    let (mut now, more) = degrees(&now, &|v| graph.degree(v).map(|d| format!("({d})")))?;
    if !hit && !more {
        return None;
    }
    for (name, k) in [("V", graph.vertices.len()), ("E", graph.edges.len())] {
        for w in [format!("abs({name})"), format!("abs( {name} )"), format!("{{count}} ({name})")] {
            now = now.replace(&w, &format!("({k})"));
        }
    }
    notes.push(listing(&graph));
    depends(&now, vec!["V".into(), "E".into()]);
    Some(now)
}

/// 決めていないグラフの、次数の和
fn any(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let squeezed = tight(t);
    if !squeezed.contains("∈V)") || ["V", "E"].iter().any(|n| settled(sheet, t, n)) {
        return None;
    }
    let mut now = squeezed.clone();
    for v in ["v", "x", "u", "i", "w"] {
        for d in [format!("@deg({v})"), format!("@deg{v}"), format!("{{deg}}({v})"), format!("d({v})")] {
            now = now.replace(&format!("@sumset({v};{v}∈V){d}"), "{hat_s}");
        }
    }
    for (a, b) in [("abs(E)", "{hat_q}"), ("abs(V)", "{hat_p}"), ("{count}(E)", "{hat_q}"), ("{count}(V)", "{hat_p}")] {
        now = now.replace(a, b);
    }
    (now.contains("{hat_s}")).then_some(())?;
    let parts = split(&now, |c| c == '=');
    let [l, r] = parts.as_slice() else { return None };
    let side = |x: &str| {
        poly::read(&crate::parser::parse(x).ok()?, &|n| {
            Some(Frac::of(match n {
                "hat_s" => Poly::var("E").scale(&2.into()),
                "hat_q" => Poly::var("E"),
                "hat_p" => Poly::var("V"),
                _ => return None,
            }))
        })
    };
    let (l, r) = (side(l)?, side(r)?);
    // $\sum\deg(v)=6$ は条件
    if l.letters().is_empty() || r.letters().is_empty() {
        return None;
    }
    notes.push("V・E は、どの有限のグラフの頂点と辺の集合でもと読みました（自分に戻る辺は、次数に 2 を数えます）".into());
    let kind = if l.same(&r)? {
        "成り立つ（真）。次数の和は辺の数の 2 倍です（握手の補題: どの辺も、両端で 1 ずつ数えられます）".to_string()
    } else {
        // 頂点 2 つの辺 1 本・頂点 3 つの道・三角形
        let (v, e) = [(2i64, 1i64), (3, 2), (3, 3)].into_iter().find(|(v, e)| {
            let at = |f: &Frac| f.eval(&|n| Some(if n == "V" { *v } else { *e }.into()));
            at(&l) != at(&r)
        })?;
        let at = |f: &Frac| f.eval(&|n| Some(if n == "V" { v } else { e }.into())).map_or("（値なし）".into(), |x| x.to_string());
        format!("成り立たない（偽）。反例: 頂点 {v} 個・辺 {e} 本の{}では、左辺 {}・右辺 {}", if e == 3 { "三角形" } else { "道" }, at(&l), at(&r))
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 単純なグラフの辺の数の上限 $\lvert E\rvert\le\binom{\lvert V\rvert}2$。平面に描けるなどの条件が隠れていることがあるので、真のときだけ
fn simple(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let s = tight(t);
    if !s.contains("abs(E)") || !s.contains("abs(V)") || ["V", "E"].iter().any(|n| settled(sheet, t, n)) || sheet.others.iter().any(|l| l.trim() != t && (l.contains('V') || l.contains('E'))) {
        return None;
    }
    let mut now = s.replace("abs(E)", "{hat_q}").replace("abs(V)", "{hat_p}");
    for (a, b) in [("nCr({hat_p},2)", "(({hat_p}*({hat_p}-1))/2)"), ("≤", "<="), ("≥", ">=")] {
        now = now.replace(a, b);
    }
    let (l, r) = now.split_once("<=").or_else(|| now.split_once(">=").map(|(a, b)| (b, a)))?;
    let side = |x: &str| poly::read(&crate::parser::parse(x).ok()?, &|n| matches!(n, "hat_q" | "hat_p").then(|| Frac::of(Poly::var(n))));
    let gap = side(r)?.sub(&side(l)?)?;
    let d = gap.1.eval(&|_| None).filter(|d| *d > 0.into())?;
    (gap.0 .0.keys().all(|k| k.get("hat_q").copied().unwrap_or(0) <= 1)).then_some(())?;
    let _ = d;
    // 辺の数について 1 次なので、両端 0 と V(V−1)/2 で。頂点の数は 1+s と置いて、係数が全部 0 以上
    let v = Poly::var("s").add(&Poly::num(1.into()));
    let most = v.mul(&Poly::var("s"))?.scale(&(crate::exact::num::Rat::ONE / crate::exact::num::Rat::from(2)));
    let held = [Poly::num(0.into()), most].iter().all(|q| gap.0.put(&|n| Some(if n == "hat_q" { q.clone() } else { v.clone() })).is_some_and(|p| p.0.values().all(|c| *c >= 0.into())));
    held.then(|| {
        notes.push("V・E は、どの単純なグラフ（同じ 2 点を結ぶ辺は 1 本まで、自分に戻る辺は無い）の頂点と辺の集合でもと読みました".into());
        answer(Answer { kind: "成り立つ（真）。辺は頂点の 2 つ組なので、辺の数は頂点の数 V の V(V−1)/2 以下です".into(), latex: String::new() })
    })
}

/// 頂点・辺・面の数の 1 次式
fn plane(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    const LETTERS: [(&str, &str); 3] = [("V", "p"), ("E", "q"), ("F", "r")];
    if t.contains(['@', '⦃', '[', ';', '∈', '^', ',', '\'']) {
        return None;
    }
    // 関係のある 1 次式の文で、V・E・F のどれかを使う
    let turned = |l: &str| -> Option<String> {
        if l.contains(['@', '⦃', '[', ';', '∈', '^', ',', '\'']) {
            return None;
        }
        let s = Scan::new(l)?;
        let signs = s.outside(|t| matches!(t, Tok::Rel(_)));
        let names = s.names();
        let known = |n: &String| LETTERS.iter().any(|x| x.0 == n);
        (signs && !names.is_empty() && names.iter().all(known)).then_some(())?;
        let (mut out, mut last) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if let Some(Tok::Var(v)) = s.tok(k) {
                out += &s.chars(last, s.start(k));
                out += LETTERS.iter().find(|x| x.0 == v)?.1;
                last = s.end(k);
            }
        }
        Some(out + &s.chars(last, s.len()))
    };
    if LETTERS.iter().any(|(n, _)| t.contains(n) && settled(sheet, t, n)) {
        return None;
    }
    let own = turned(t)?;
    let used = |l: &str| LETTERS.iter().filter(|(n, _)| l.contains(n)).count();
    (used(t) >= 2 || t.contains('⇒')).then_some(())?;
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    let given: Vec<String> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t && !l.contains('⇒')).filter_map(turned).collect();
    let squeezed = tight(t);
    if given.is_empty() && !t.contains('⇒') {
        let euler = ["V-E+F=2", "V+F-E=2", "V-E+F=1+1", "V+F=E+2", "2=V-E+F"].contains(&squeezed.as_str());
        return euler.then(|| answer(Answer { kind: "オイラーの公式（連結で、平面に交わりなしに描いたグラフ・凸多面体の、頂点・辺・面の数の条件。下の行が使います）".into(), latex: String::new() }));
    }
    let text = if given.is_empty() { own } else { format!("({})⇒({own})", given.iter().map(|g| format!("({g})")).collect::<Vec<_>>().join("∧")) };
    let heads: String = LETTERS.iter().filter(|(_, v)| Scan::new(&text).is_some_and(|s| s.names().iter().any(|n| n == v))).map(|(_, v)| format!("@forall({v}∈ℕ) ")).collect();
    let text = format!("{heads}({text})");
    let kind = crate::expand::isolated(|| crate::judge::statement_row(&text, sheet.params)?.ok().map(|p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label())))?;
    (kind.starts_with("成り立つ（真）") || kind.starts_with("成り立たない（偽）")).then_some(())?;
    notes.push(format!("V・E・F は正の整数（頂点・辺・面の数）と読みました{}", if given.is_empty() { String::new() } else { format!("。上の {} 行を条件にしました", given.len()) }));
    // 反例の文字を戻す
    let kind = LETTERS.iter().fold(kind, |k, (n, v)| k.replace(&format!("{v} = "), &format!("{n} = ")));
    Some(answer(Answer { kind, latex: String::new() }))
}
