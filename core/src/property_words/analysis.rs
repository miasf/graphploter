//! 解析の言葉を、定義の式に。
//!
//! | 言葉 | 定義 |
//! |---|---|
//! | $f$ は $x=a$ で極小値 $m$ をとる | $f(a)=m\land\exists\delta>0\ \forall x\ (\lvert x-a\rvert<\delta\Rightarrow f(x)\ge f(a))$ |
//! | $f$ は（$X$ で）$x=a$ で最大値 $M$ をとる・$f$ の最大値は $M$ | $f(a)=M\land\forall x\in X\ f(x)\le M$ |
//! | $x=a$ は方程式の解 | 両辺に $a$ を入れた等式 |
//! | $y=g(x)$ は微分方程式の解 | $y$ に $g(x)$ を入れた等式が、値の決まるどの $x$ でも成り立つ |
//! | $u$ は調和関数 | $\frac{\partial^2u}{\partial x^2}+\frac{\partial^2u}{\partial y^2}=0$ が、値の決まるどの点でも成り立つ |
//! | $\mathbf F$ は保存場 | $\mathbf F=\nabla\varphi$ となる $\varphi$ がある（$P\,dx+Q\,dy$ が完全形式） |
//! | $\mathbf F$ は渦なし・湧き出しなし | $\operatorname{rot}\mathbf F=0$・$\operatorname{div}\mathbf F=0$ |
//!
//! 「どの点でも等しい」は、$\Delta u=0$ の行と同じ計算（[`crate::exact::vanish`]）で決める。

use super::*;
use crate::exact::vanish::{self, Zero};
use crate::parser::Tok;

/// 調べる関数: 名前か式と、動く文字
struct Func {
    args: Vec<String>,
    /// 名前（式なら None）
    name: Option<String>,
    body: String,
}

impl Func {
    fn read(sheet: &Sheet, t: &str) -> Option<Func> {
        let t = unlabelled(t);
        if let Some(n) = name_of(t.split_once('(').map_or(t, |(f, _)| f)) {
            if let Some((args, body)) = sheet.page.function(&n) {
                return Some(Func { args, name: Some(crate::views::written(&n)), body });
            }
            // y=x^2 の行の y
            if let Some(body) = sheet.row(&n) {
                return match sheet.kind(&body) {
                    Kind::Function(args) => Some(Func { args, name: None, body }),
                    _ => None,
                };
            }
        }
        // y=x^2-1 と書いた関数
        let body = t.split_once('=').filter(|(y, _)| name_of(y).is_some()).map_or(t, |(_, r)| r.trim());
        if !clean(body) || body.contains(['=', '<', '>', '∈']) {
            return None;
        }
        match sheet.kind(body) {
            Kind::Function(args) => Some(Func { args, name: None, body: body.to_string() }),
            _ => None,
        }
    }

    /// 点 `at` での値の文
    fn at(&self, at: &[String]) -> Option<String> {
        match &self.name {
            Some(f) => Some(format!("{f}({})", at.join(","))),
            None => crate::algebra::substitute(&self.body, &self.args.iter().collect::<Vec<_>>(), at).map(|t| format!("({t})")),
        }
    }

    fn here(&self) -> String {
        match &self.name {
            Some(f) => format!("{f}({})", self.args.join(",")),
            None => format!("({})", self.body),
        }
    }

    fn shown(&self) -> String {
        self.name.as_deref().map_or_else(|| "関数".into(), show)
    }
}

/// 組か、数 1 つの成分
fn parts(t: &str) -> Vec<String> {
    let t = t.trim();
    if t.starts_with('(') && matching(t) == Some(t.len() - 1) {
        let inner = split(&t[1..t.len() - 1], |c| c == ',');
        if inner.len() > 1 {
            return inner.iter().map(|x| x.to_string()).collect();
        }
    }
    vec![t.to_string()]
}

/// 場所「x=1」「(x,y)=(0,0)」「点 (0,0)」「1」の座標
fn point(f: &Func, t: &str) -> Option<Vec<String>> {
    let t = unlabelled(t);
    let at = match outside(t, |c| c == '=').as_slice() {
        [] => parts(t),
        [(k, _)] => {
            if parts(&t[..*k]) != f.args {
                return None;
            }
            parts(&t[k + 1..])
        }
        _ => return None,
    };
    (at.len() == f.args.len() && at.iter().all(|x| clean(x) && !x.contains(['∞', '[', ']', '⦃', '∈']))).then_some(at)
}

/// 「x=±1」「x=-1,1」の、1 つずつの点
fn points(f: &Func, t: &str) -> Option<Vec<Vec<String>>> {
    if f.args.len() > 1 {
        return point(f, t).map(|p| vec![p]);
    }
    let t = unlabelled(t);
    let values = match t.split_once('=') {
        Some((x, v)) if name_of(x).as_ref() == f.args.first() => v,
        Some(_) => return None,
        None => t,
    };
    if values.contains(['∞', '[', ']', '⦃', '∈']) {
        return None;
    }
    let all: Vec<Vec<String>> = split(values, |c| c == ',').iter().flat_map(|v| if let Some(a) = v.strip_prefix('±') { vec![vec![a.to_string()], vec![format!("-{a}")]] } else { vec![vec![v.to_string()]] }).collect();
    (!all.is_empty() && all.iter().all(|v| parts(&v[0]).len() == 1 && clean(&v[0]) && !v[0].contains('±'))).then_some(all)
}

#[derive(Clone, Copy, PartialEq)]
enum Extreme {
    Low,
    High,
    Lowest,
    Highest,
    /// 極値（極大か極小）
    Either,
}

const EXTREMES: [(&str, Extreme); 5] = [("極小", Extreme::Low), ("極大", Extreme::High), ("最小", Extreme::Lowest), ("最大", Extreme::Highest), ("極", Extreme::Either)];

/// 「極小値 -2 をとる」「極小となる」「極小点」の、種類と値
fn extreme(t: &str) -> Option<(Extreme, Option<String>)> {
    let t = t.trim();
    let (w, kind) = EXTREMES.iter().find(|(w, _)| t.starts_with(w))?;
    let rest = t[w.len()..].trim();
    let rest = rest.strip_prefix('値').unwrap_or(rest).trim();
    let rest = ["をとる", "を取る", "をもつ", "になる", "となる", "をとります", "点"].iter().find_map(|e| rest.strip_suffix(e)).unwrap_or(rest).trim();
    if rest.is_empty() {
        return Some((*kind, None));
    }
    clean(rest).then(|| (*kind, Some(rest.to_string())))
}

/// 点 `at` で極値・最大最小をとる文（`on` は、書いてある範囲）
fn attained(sheet: &mut Sheet, f: &Func, at: &[String], kind: Extreme, value: Option<&str>, on: Option<&str>) -> Text {
    let avoid: Vec<&str> = at.iter().map(String::as_str).chain(on).chain([f.body.as_str()]).collect();
    let d = sheet.fresh(&["delta", "epsilon", "eta"], 1, &avoid)?.remove(0);
    let n = f.args.len();
    let own: Vec<&str> = f.args.iter().map(String::as_str).filter(|a| sheet.page.free(a) && !at.iter().any(|t| Scan::new(t).is_some_and(|s| s.names().iter().any(|x| x == a)))).collect();
    let x = if own.len() == n { f.args.clone() } else { sheet.fresh(&["x", "y", "z", "t", "u", "v", "s"], n, &at.iter().map(String::as_str).collect::<Vec<_>>())? };
    let (Some(here), Some(there)) = (f.at(&x), f.at(at)) else { return Ok(None) };
    let all: String = if n == 1 { on.map_or_else(|| format!("@forall({}) ", x[0]), |s| format!("@forall({}∈{s}) ", x[0])) } else if on.is_some() { return Ok(None) } else { x.iter().map(|v| format!("@forall({v}) ")).collect() };
    let far = if n == 1 { format!("abs({}-({}))", x[0], at[0]) } else { format!("abs(({})-({}))", x.join(","), at.join(",")) };
    let near = |sign: &str| format!("@exists({{{d}}}∈(0,∞)) {all}{far}<{{{d}}}⇒{here}{sign}{there}");
    let name = f.shown();
    let (text, by) = match kind {
        Extreme::Low => (near(">="), format!("∃δ > 0 で、点からの距離が δ より小さいどの点でも、{name} の値はこの点の値以上")),
        Extreme::High => (near("<="), format!("∃δ > 0 で、点からの距離が δ より小さいどの点でも、{name} の値はこの点の値以下")),
        Extreme::Either => (format!("({})∨({})", near(">="), near("<=")), format!("∃δ > 0 で、点からの距離が δ より小さいどの点でも、{name} の値はこの点の値以上（または、どの点でも以下）")),
        Extreme::Lowest => (format!("{all}{here}>={there}"), format!("どの点でも、{name} の値はこの点の値以上")),
        Extreme::Highest => (format!("{all}{here}<={there}"), format!("どの点でも、{name} の値はこの点の値以下")),
    };
    sheet.by(by);
    let mut out = Vec::new();
    if let Some(v) = value {
        out.push(format!("({there}={v})"));
    }
    if let Some(s) = on {
        out.push(format!("({}∈{s})", wrap(&at[0])));
    }
    if out.is_empty() {
        return Ok(Some(text));
    }
    out.push(format!("({text})"));
    Ok(Some(out.join("∧")))
}

fn extremes(sheet: &mut Sheet, s: &Said) -> Text {
    if !s.word.contains("極") && !s.word.contains("最大") && !s.word.contains("最小") && !s.subject.contains("極") && !s.subject.contains("最大値") && !s.subject.contains("最小値") {
        return Ok(None);
    }
    // 「f の [0,3] での最大値は 4」「f の最小値は -2」
    for (w, kind) in [("最大値", Extreme::Highest), ("最小値", Extreme::Lowest)] {
        let Some(head) = cut(s.subject, &[w]) else { continue };
        let Some(m) = Some(s.rest.trim()).filter(|m| clean(m) && !m.contains(['=', '∈'])) else { return Ok(None) };
        let (head, on) = match cut(head, &["における", "での"]) {
            Some(h) => match h.split_once('の') {
                Some((f, d)) => (f, Some(d.trim().to_string())),
                None => return Ok(None),
            },
            None => (of(head).unwrap_or(head), None),
        };
        let Some(f) = Func::read(sheet, head) else { return Ok(None) };
        let x = sheet.fresh(&["x", "y", "z", "t", "u", "v", "s"], f.args.len(), &[m])?;
        let Some(here) = f.at(&x) else { return Ok(None) };
        let range = |v: &String| match &on {
            Some(d) if x.len() == 1 => format!("({v}∈{d}) "),
            _ => format!("({v}) "),
        };
        if on.is_some() && x.len() > 1 {
            return Ok(None);
        }
        let (some, all): (String, String) = (x.iter().map(|v| format!("@exists{}", range(v))).collect(), x.iter().map(|v| format!("@forall{}", range(v))).collect());
        let (sign, by) = if kind == Extreme::Highest { ("<=", "以下") } else { (">=", "以上") };
        sheet.by(format!("{} の値が {m} になる点があり、どの点でも値は {m} {by}", f.shown()));
        return Ok(Some(format!("({some}{here}={m})∧({all}{here}{sign}{m})")));
    }
    // 「f は（[0,3] で）x=1 で極小値 -2 をとる」「x=1 で f は極小値 -2 をとる」
    let (head, rest) = match s.subject.rsplit_once('で') {
        Some((p, f)) => (f.trim(), format!("{p}で{}", s.rest)),
        None => (s.subject, s.rest.clone()),
    };
    // 「x=2 で極小値 -16 をとり、x=-2 で極大値 16 をとる」
    let both: Vec<&str> = rest.split("をとり、").flat_map(|p| p.split("をとり")).map(str::trim).filter(|p| !p.is_empty()).collect();
    if both.len() > 1 {
        let mut parts = Vec::new();
        for p in both {
            let Some(t) = extremes(sheet, &Said { subject: head, rest: p.to_string(), word: tight(p), no: false })? else { return Ok(None) };
            parts.push(format!("({t})"));
        }
        return Ok(Some(parts.join("∧")));
    }
    let rest = rest.replace("において", "で");
    let Some(f) = Func::read(sheet, head) else { return Ok(None) };
    let pieces: Vec<&str> = split(&rest, |c| matches!(c, 'で' | '、')).into_iter().filter(|p| !p.is_empty()).collect();
    let Some((last, places)) = pieces.split_last() else { return Ok(None) };
    // 「において」
    let places: Vec<&str> = places.iter().map(|p| cut(p, &["において", "の上", "上"]).unwrap_or(p)).collect();
    let (last, places) = match last.split_once("において") {
        Some((p, l)) => (l, [places, vec![p.trim()]].concat()),
        None => (*last, places),
    };
    let Some((kind, value)) = extreme(last) else { return Ok(None) };
    // 値を書いていない「極小」「極値をとる」は、extrema/claims.rs が読む
    if value.is_none() && !matches!(kind, Extreme::Highest | Extreme::Lowest) {
        return Ok(None);
    }
    let (mut at, mut on) = (Vec::new(), None);
    for p in places {
        match points(&f, p) {
            Some(x) if at.is_empty() => at = x,
            _ if on.is_none() && clean(p) => on = Some(p.to_string()),
            _ => return Ok(None),
        }
    }
    if at.is_empty() || on.is_some() && !matches!(kind, Extreme::Highest | Extreme::Lowest) {
        return Ok(None);
    }
    let mut parts = Vec::new();
    for a in &at {
        let Some(t) = attained(sheet, &f, a, kind, value.as_deref(), on.as_deref())? else { return Ok(None) };
        parts.push(t);
    }
    Ok(Some(if parts.len() == 1 { parts.remove(0) } else { parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧") }))
}

/// 等式 `l=r` の並びが、`guard` の値の決まるどの点でも成り立つか
fn everywhere(sheet: &mut Sheet, equations: &[(String, String)], letters: &[String], guard: &[String]) -> Text {
    // ほかの文の中では、∀ の文で
    let plain = || {
        let all: String = letters.iter().map(|v| format!("@forall({v}) ")).collect();
        let each: Vec<String> = equations.iter().map(|(l, r)| format!("{all}{l}={r}")).collect();
        if each.len() == 1 { each[0].clone() } else { each.iter().map(|e| format!("({e})")).collect::<Vec<_>>().join("∧") }
    };
    if !sheet.whole {
        return Ok(Some(plain()));
    }
    let params = sheet.page.params;
    let mut free = params.clone();
    free.retain(|n, _| !letters.contains(n));
    let mut worst = None;
    let mut all = true;
    for (l, r) in equations {
        let found = sheet.page.with(&format!("({l})-({r})"), |t| {
            let guards = guard.iter().map(|g| vanish::term_with(g, &free, letters).map(|t| t.0)).collect::<Result<Vec<_>, _>>();
            Ok(match (vanish::term_with(t, &free, letters), guards) {
                (Ok((t, a)), Ok(g)) => vanish::decide(&t, &a, &g, &free),
                _ => Zero::Unknown,
            })
        });
        match found {
            Ok(Zero::Always(_)) => {}
            Ok(Zero::Never(p, d)) => {
                let at = if p.is_empty() { "どの点でも、".to_string() } else { format!("{} で ", vanish::point_text(&p)) };
                worst = Some(format!("{at}左 − 右 = {}", crate::critical::num_text(d)));
            }
            _ => all = false,
        }
    }
    if let Some(w) = worst {
        return sheet.verdict(false, &w).map(Some);
    }
    if !all {
        return Ok(Some(plain()));
    }
    let shown: Vec<String> = letters.iter().map(|v| crate::expand::screen_name(v)).collect();
    let shown = if shown.len() == 1 { shown[0].clone() } else { format!("({})", shown.join(", ")) };
    sheet.verdict(true, &format!("値が決まるどの {shown} でも等しい")).map(Some)
}

fn harmonic(sheet: &mut Sheet, s: &Said) -> Text {
    if !is(&s.word, &["調和関数", "調和", "調和である", "調和な関数", "harmonic", "harmonicfunction"]) {
        return Ok(None);
    }
    let head = unlabelled(s.subject);
    let Some(u) = Func::read(sheet, head) else {
        return if name_of(head).is_some() { sheet.known(head, "…").map(|()| None) } else { Ok(None) };
    };
    if u.args.len() < 2 {
        return Ok(None);
    }
    let here = u.here();
    let left = u.args.iter().map(|v| format!("@diff({v},2) {here}")).collect::<Vec<_>>().join("+");
    sheet.by(format!("Δ{} = 0（各座標の 2 階の偏導関数の和が、どこでも 0）", if u.name.is_some() { u.shown() } else { "u".into() }));
    everywhere(sheet, &[(left, "0".into())], &u.args.clone(), &[here])
}

/// ベクトル場の成分と座標
fn field(sheet: &Sheet, t: &str) -> Option<(Vec<String>, Vec<String>)> {
    let t = unlabelled(t);
    let (args, body) = match name_of(t.split_once('(').map_or(t, |(f, _)| f)).and_then(|n| sheet.page.function(&n)) {
        Some(f) => f,
        None if t.starts_with('(') => {
            let v = parts(t);
            (["x", "y", "z"].iter().take(v.len()).map(|x| x.to_string()).collect(), t.to_string())
        }
        None => return None,
    };
    let v = parts(&body);
    (v.len() == args.len() && matches!(v.len(), 2 | 3)).then_some((args, v))
}

fn fields(sheet: &mut Sheet, s: &Said) -> Text {
    let conservative = ["保存場", "保存力場", "保存的", "保存ベクトル場", "勾配場", "ポテンシャルをもつ", "conservative", "conservativefield", "conservativevectorfield", "gradientfield"];
    let curl = ["渦なし", "渦無し", "渦なしの場", "irrotational"];
    let div = ["湧き出しなし", "湧き出し無し", "ソレノイダル", "非圧縮", "管状", "solenoidal", "incompressible", "divergence-free"];
    if !is(&s.word, &conservative) && !is(&s.word, &curl) && !is(&s.word, &div) {
        return Ok(None);
    }
    let Some((args, v)) = field(sheet, s.subject) else {
        let f = show(unlabelled(s.subject));
        return Err(format!("{f} の成分を読めません（{f}(x, y) = (…, …) の行で決めてください）"));
    };
    let f = show(unlabelled(s.subject).split_once('(').map_or(unlabelled(s.subject), |(f, _)| f));
    if is(&s.word, &conservative) {
        // 微分形式の座標は x, y, z
        let own: Vec<String> = ["x", "y", "z"].iter().take(args.len()).map(|x| x.to_string()).collect();
        let terms: Option<Vec<String>> = v.iter().zip(&own).map(|(p, x)| crate::algebra::substitute(p, &args.iter().collect::<Vec<_>>(), &own).map(|p| format!("({p})*d{x}"))).collect();
        let Some(terms) = terms else { return Ok(None) };
        if !sheet.whole {
            return Err("「保存場」は、1 行に 1 つの文で書いてください（∀・⇒ などの中では、まだ使えません）".into());
        }
        sheet.by(format!("{f} = ∇φ となる関数 φ がある（{f} の成分を係数にした微分形式 ω が dφ になることと同じ。下の ω・η はその形式と φ）"));
        return Ok(Some(format!("{} は完全形式", terms.join("+"))));
    }
    let d = |v: &str, p: &str| format!("@diff({v}) ({p})");
    if is(&s.word, &div) {
        sheet.by(format!("div {f} = 0 が、どこでも成り立つ"));
        let left = v.iter().zip(&args).map(|(p, x)| d(x, p)).collect::<Vec<_>>().join("+");
        return everywhere(sheet, &[(left, "0".into())], &args, &v);
    }
    sheet.by(format!("rot {f} = 0 が、どこでも成り立つ"));
    let pairs: &[(usize, usize)] = if v.len() == 2 { &[(0, 1)] } else { &[(1, 2), (2, 0), (0, 1)] };
    let equations: Vec<(String, String)> = pairs.iter().map(|(i, j)| (d(&args[*i], &v[*j]), d(&args[*j], &v[*i]))).collect();
    everywhere(sheet, &equations, &args, &v)
}

/// 方程式の並びと、つなぐ記号
fn system(t: &str) -> Vec<String> {
    let t = unlabelled(t);
    split(t, |c| matches!(c, ',' | '∧' | ';')).iter().map(|x| bare(x).to_string()).filter(|x| !x.is_empty()).collect()
}

const RELATIONS: [char; 6] = ['=', '<', '>', '≠', '≤', '≥'];

fn solution(sheet: &mut Sheet, s: &Said) -> Text {
    let Some(rest) = cut(&s.rest, &["の実数解", "の整数解", "の特殊解", "の解", "を満たす", "をみたす"]).or_else(|| ["asolutionof", "asolutionto", "arootof"].iter().find_map(|h| s.rest.strip_prefix(h))) else { return Ok(None) };
    // 条件に言葉が混ざる文は、ほかの段へ
    let equations = system(rest);
    if equations.is_empty() || !equations.iter().all(|e| clean(e) && e.contains(RELATIONS)) {
        return Ok(None);
    }
    let head = unlabelled(s.subject);
    if !clean(&head.replace('と', ",")) {
        return Ok(None);
    }
    let differential = equations.iter().any(|e| e.contains('\'') || e.contains("@diff(") || e.contains("{dot_") || e.contains("{ddot_"));
    if differential {
        return ode(sheet, head, &equations);
    }
    // 左辺の文字に、右辺の値を
    let (names, values) = match outside(head, |c| c == '=').as_slice() {
        [] => {
            let mut free: Vec<String> = equations.iter().filter_map(|e| Scan::new(e)).flat_map(|s| s.names()).filter(|n| sheet.page.free(n) && n != "i").collect();
            free.sort();
            free.dedup();
            let each = listed(head);
            (free, if each.len() > 1 { each } else { parts(head) })
        }
        [(k, _)] => {
            let v = &head[k + 1..];
            let each = split(v, |c| c == ',');
            (parts(&head[..*k]), if each.len() > 1 { each.iter().map(|x| x.to_string()).collect() } else { parts(v) })
        }
        _ => {
            // x=1, y=2
            let each: Option<Vec<(String, String)>> = split(head, |c| c == ',').iter().map(|p| p.split_once('=').map(|(n, v)| (n.trim().to_string(), v.trim().to_string()))).collect();
            match each {
                Some(v) => v.into_iter().unzip(),
                None => return Ok(None),
            }
        }
    };
    // 「1 と 2 は … の解」「x=1,2 は … の解」: 1 つずつ
    if names.len() == 1 && values.len() > 1 {
        let mut parts = Vec::new();
        for v in &values {
            let one = format!("{}={v}", names[0]);
            let Some(t) = solution(sheet, &Said { subject: &one, rest: s.rest.clone(), word: s.word.clone(), no: false })? else { return Ok(None) };
            parts.push(format!("({t})"));
        }
        return Ok(Some(parts.join("∧")));
    }
    if names.len() != values.len() || names.is_empty() || !names.iter().all(|n| name_of(n).is_some()) {
        return Ok(None);
    }
    let names: Vec<String> = names.iter().filter_map(|n| name_of(n)).collect();
    let mut out = Vec::new();
    for e in &equations {
        let Some(t) = crate::algebra::substitute(e, &names.iter().collect::<Vec<_>>(), &values) else { return Ok(None) };
        out.push(t);
    }
    // まだ決まっていない文字が残れば、答えられない
    let left = out.iter().filter_map(|e| Scan::new(e)).flat_map(|s| s.names()).find(|n| sheet.page.free(n) && sheet.bound(n).is_none() && n != "i");
    if let Some(n) = left {
        return Err(format!("{} の値が決まっていません（解に書いてください）", crate::expand::screen_name(&n)));
    }
    sheet.by(format!("{} を入れて、等式が成り立つ", names.iter().zip(&values).map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), show(v))).collect::<Vec<_>>().join(", ")));
    Ok(Some(if out.len() == 1 { out.remove(0) } else { out.iter().map(|e| format!("({e})")).collect::<Vec<_>>().join("∧") }))
}

/// 微分方程式の解
fn ode(sheet: &mut Sheet, head: &str, equations: &[String]) -> Text {
    // y=e^x・y(x)=e^x か、決めた関数の名前
    let (unknown, f) = match outside(head, |c| c == '=').as_slice() {
        [] => {
            // y=x^2 の行の y も、決めた関数
            let Some(f) = Func::read(sheet, head).filter(|f| f.name.is_some() || name_of(head).is_some()) else { return Ok(None) };
            let own = name_of(head).unwrap_or_default();
            // 方程式の未知関数: 名前そのものか、微分の付いた文字
            let uses = |n: &str| equations.iter().any(|e| Scan::new(e).is_some_and(|s| s.uses(n).next().is_some()));
            let primed = equations.iter().filter_map(|e| Scan::new(e)).find_map(|s| (0..s.len_tokens()).find_map(|k| match (s.tok(k), s.tok(k + 1)) {
                (Some(Tok::Var(v)), Some(Tok::Prime)) => Some(v.clone()),
                _ => None,
            }));
            let y = if uses(&own) { own } else { primed.unwrap_or_else(|| "y".into()) };
            (y, f)
        }
        [(k, _)] => {
            let (l, body) = (head[..*k].trim(), head[k + 1..].trim());
            let (y, arg) = match l.split_once('(') {
                Some((y, x)) => (name_of(y), name_of(x.trim_end_matches(')'))),
                None => (name_of(l), None),
            };
            let Some(y) = y else { return Ok(None) };
            let args = match (arg, sheet.kind(body)) {
                (Some(x), _) => vec![x],
                (None, Kind::Function(v)) => v,
                // y=0 のような定数の解
                (None, Kind::Number) => vec![equations.iter().filter_map(|e| Scan::new(e)).flat_map(|s| s.names()).find(|n| matches!(n.as_str(), "x" | "t") && *n != y).unwrap_or_else(|| "x".into())],
                _ => return Ok(None),
            };
            (y, Func { args, name: None, body: body.to_string() })
        }
        _ => return Ok(None),
    };
    // 独立変数は x か t。ほかの文字 C は、どんな定数でもよい
    let constants: Vec<String> = f.args.iter().filter(|v| f.name.is_none() && f.args.len() > 1 && !matches!(v.as_str(), "x" | "t")).cloned().collect();
    let own: Vec<&String> = f.args.iter().filter(|v| !constants.contains(v)).collect();
    let [x] = own[..] else { return Ok(None) };
    let x = x.clone();
    let f = Func { args: vec![x.clone()], ..f };
    let g = f.here();
    let letters: Vec<String> = std::iter::once(x.clone()).chain(constants).collect();
    let mut always = Vec::new();
    let mut fixed = Vec::new();
    for e in equations {
        let Some((text, at)) = put(e, &unknown, &x, &f, &g) else { return Ok(None) };
        if at {
            fixed.push(text);
            continue;
        }
        let Some((l, r)) = text.split_once('=').filter(|(_, r)| !r.contains('=')) else { return Ok(None) };
        always.push((l.trim().to_string(), r.trim().to_string()));
    }
    sheet.by(format!("{} に {} を入れた等式が、値の決まるどの {x} でも成り立つ{}", crate::expand::screen_name(&unknown), f.name.as_ref().map_or_else(|| "書いてある式".into(), |_| f.shown()), if fixed.is_empty() { "" } else { "。初期条件も満たす" }));
    if always.is_empty() {
        return Ok(None);
    }
    if fixed.is_empty() {
        return everywhere(sheet, &always, &letters, &[g]);
    }
    let whole = std::mem::replace(&mut sheet.whole, false);
    let text = everywhere(sheet, &always, &letters, &[g]);
    sheet.whole = whole;
    Ok(text?.map(|t| format!("({t})∧{}", fixed.iter().map(|e| format!("({e})")).collect::<Vec<_>>().join("∧"))))
}

/// 方程式の未知関数 `y` を式に。返すのは、書き直した文と、値の条件（`y(0)=1`）か
fn put(e: &str, y: &str, x: &str, f: &Func, g: &str) -> Option<(String, bool)> {
    let s = Scan::new(e)?;
    let (mut out, mut from, mut k, mut at) = (String::new(), 0, 0, false);
    while k < s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Var(v)) if v == y) {
            k += 1;
            continue;
        }
        let next = s.after_primes(k);
        let order = next - k - 1;
        let mut end = next;
        let mut value = None;
        if s.tok(next) == Some(&Tok::LParen) {
            let close = s.close(next)?;
            let inner = s.chars(s.end(next), s.start(close)).trim().to_string();
            // y(x) は関数そのもの。y(0) は、その点の値。y(x+1) は受けない
            if inner != x {
                if Scan::new(&inner)?.names().iter().any(|n| n == x) {
                    return None;
                }
                value = Some(inner);
            }
            end = close + 1;
        }
        out += &s.chars(from, s.start(k));
        out += &match (order, value) {
            (0, None) => g.to_string(),
            (1, None) => format!("(@diff({x}) {g})"),
            (n, None) => format!("(@diff({x},{n}) {g})"),
            (0, Some(a)) => {
                at = true;
                f.at(&[a])?
            }
            (n, Some(a)) => {
                at = true;
                match &f.name {
                    Some(name) => format!("{name}{}({a})", "'".repeat(n)),
                    None => format!("@at(@diff({x},{n}) {g},{x},{a})"),
                }
            }
        };
        from = s.end(end - 1);
        k = end;
    }
    out += &s.chars(from, s.len());
    Some((out, at))
}

/// 座標の名前の関数 $x(r,\theta)=r\cos\theta$ の偏導関数 $x_r$・$x_{r\theta}$ を、決めた右辺の微分に。同じ行の x・$x(r,\theta)$ も右辺に
pub(super) fn coordinates(sheet: &mut Sheet, t: &str) -> Text {
    if t.contains(JAPANESE) {
        return Ok(None);
    }
    let Some(s) = Scan::new(t) else { return Ok(None) };
    let rule = |v: &str| crate::views::coordinate_functions::written(&sheet.page.lines, v).map(|(a, r)| (a, r.to_string()));
    let (mut out, mut from, mut changed, mut letters) = (String::new(), 0, false, Vec::<String>::new());
    let mut k = 0;
    while k < s.len_tokens() {
        let here = k;
        k += 1;
        let Some(Tok::Var(v)) = s.tok(here) else { continue };
        // x_θ は、字句では 1 つの名前 x_theta
        let (v, by) = match v.split_once('_') {
            Some((h, by)) if rule(h).is_some_and(|r| r.0.iter().any(|a| a == by)) => (h, Some(by)),
            _ => (v.as_str(), None),
        };
        let Some((args, right)) = rule(v).filter(|_| sheet.bound(v).is_none()) else { continue };
        let mut text = match by {
            Some(by) => format!("(@diff({}) ({right}))", crate::views::written(by)),
            None => format!("({right})"),
        };
        // ∂x/∂θ は @diff(theta) x
        changed |= by.is_some() || here > 0 && s.tok(here - 1) == Some(&Tok::RParen) && t[..].contains("@diff(") && s.chars(0, s.start(here)).trim_end().rsplit_once("@diff(").is_some_and(|(_, a)| args.iter().any(|x| a.trim_end().strip_suffix(')').is_some_and(|a| crate::views::unwritten(a.trim()) == *x)));
        if s.tok(k) == Some(&Tok::Sub) {
            let Some(end) = Some(k + 1).filter(|j| s.tok(*j) == Some(&Tok::LParen)).and_then(|j| s.close(j)) else { return Ok(None) };
            for j in k + 2..end {
                let Some(Tok::Var(by)) = s.tok(j).filter(|b| matches!(b, Tok::Var(by) if args.contains(by))) else { return Ok(None) };
                text = format!("(@diff({}) {text})", crate::views::written(by));
            }
            k = end + 1;
            changed = true;
        }
        if s.tok(k) == Some(&Tok::LParen) {
            let Some(end) = s.close(k) else { return Ok(None) };
            let given = s.arguments(k, end);
            let same = given.iter().map(|a| crate::views::unwritten(a.trim())).eq(args.iter().cloned());
            if !same {
                // x(2,0)=2 ∧ y(2,π/2)=2 は、右辺に値を入れる。1 つだけの等式と x_r(2,0) は、値を入れる段が読む
                let plain = text == format!("({right})") && given.len() == args.len() && t.contains('∧');
                let Some(b) = Scan::new(&right).filter(|_| plain) else { return Ok(None) };
                let (mut value, mut at) = (String::new(), 0);
                for j in 0..b.len_tokens() {
                    let Some(Tok::Var(a)) = b.tok(j) else { continue };
                    let Some(i) = args.iter().position(|x| x == a) else { continue };
                    value += &b.chars(at, b.start(j));
                    value += &format!("({})", given[i].trim());
                    at = b.end(j);
                }
                value += &b.chars(at, b.len());
                out += &s.chars(from, s.start(here));
                out += &format!("({value})");
                from = s.end(end);
                k = end + 1;
                changed = true;
                continue;
            }
            changed = true;
            k = end + 1;
        }
        args.iter().for_each(|a| if !letters.contains(a) { letters.push(a.clone()) });
        out += &s.chars(from, s.start(here));
        out += &text;
        from = s.end(k - 1);
    }
    if !changed {
        return Ok(None);
    }
    out += &s.chars(from, s.len());
    let alone = !out.contains(['⇒', '⇔', '∨', '¬', '<', '>', '≠', '≤', '≥']) && !["@forall(", "@exists("].iter().any(|q| out.contains(q));
    let pairs: Option<Vec<(String, String)>> = split(&out, |c| matches!(c, '∧' | ',')).iter().map(|p| p.split_once('=').filter(|(_, r)| !r.contains('=')).map(|(l, r)| (l.trim().to_string(), r.trim().to_string()))).collect();
    match pairs.filter(|_| alone && !letters.is_empty() && letters.iter().all(|l| sheet.page.free(l))) {
        Some(p) => everywhere(sheet, &p, &letters, &[]),
        None => Ok(Some(out)),
    }
}

/// 解と初期値の文 $y'=y^2\land y(0)=1$: 等式を $\land$ でつないだだけなら、1 つずつ式の計算で（文字の無い等式も）。決まらなければ None
fn joined_equations(sheet: &mut Sheet, text: &str, x: &str, body: &str) -> Text {
    if !text.contains('∧') || text.contains(['⇒', '⇔', '∨', '¬', '<', '>', '≠', '≤', '≥', '∈', ',']) && !text.contains("@diff(") || text.contains(['⇒', '⇔', '∨', '¬', '<', '>', '≠', '≤', '≥', '∈']) || text.contains("@forall") || text.contains("@exists") {
        return Ok(None);
    }
    let pairs: Option<Vec<(String, String)>> = split(text, |c| c == '∧').iter().map(|p| bare(p).split_once('=').filter(|(_, r)| !r.contains('=')).map(|(l, r)| (l.trim().to_string(), r.trim().to_string()))).collect();
    let Some(pairs) = pairs else { return Ok(None) };
    let mut letters = vec![x.to_string()];
    // 決めた関数 x(t)=c cos t の式の中の c も
    let mut texts: Vec<String> = pairs.iter().map(|(l, r)| format!("({l})-({r})")).collect();
    for n in Scan::new(text).map(|s| s.names()).unwrap_or_default() {
        texts.extend(sheet.page.function(&n).map(|f| f.1));
    }
    for t in &texts {
        for n in Scan::new(t).map(|s| s.names()).unwrap_or_default() {
            if n != "e" && n != "i" && n != "pi" && sheet.page.free(&n) && !letters.contains(&n) {
                letters.push(n);
            }
        }
    }
    let guard = [body.to_string()];
    let found = everywhere(sheet, &pairs, &letters, if body == "0" { &[] } else { &guard })?;
    Ok(found.filter(|t| t.starts_with(VERDICT)))
}

/// 微分方程式として解く形（$x'=\dots$ か、最も高い階の導関数の 1 次式）でない等式 $\frac{y'}{x'}=2t$・$x'^2+x^2=1$ か
pub(crate) fn not_solvable(t: &str) -> bool {
    // 添字の付いた c'^(i)c'^(j)・g_(ij) は、テンソルの式
    let index = |c: char| c.is_ascii_alphabetic() || c == '{';
    if t.contains('@') || t.contains("_(") || t.split("'^(").skip(1).any(|r| r.trim_start().starts_with(index)) || !outside(t, |c| c == ',').is_empty() {
        return false;
    }
    let Some((l, r)) = t.split_once('=').filter(|(l, r)| !r.contains('=') && !t.contains(['<', '>', '≠', '∈']) && !l.trim().is_empty()) else { return false };
    let (Ok(l), Ok(r)) = (crate::parser::parse(l), crate::parser::parse(r)) else { return false };
    if matches!(l, Expr::Prime { .. }) {
        return false;
    }
    let f = Expr::Bin(crate::parser::BinOp::Sub, Box::new(l), Box::new(r));
    let primes = f.primes();
    let Some((u, _)) = primes.first() else { return false };
    if primes.iter().any(|(n, _)| n != u) {
        return true;
    }
    let top = primes.iter().map(|p| p.1).max().unwrap_or(0);
    let mark = "top_derivative";
    let f = f.rewrite(&|e| matches!(e, Expr::Prime { name, order } if name == u && *order == top).then(|| Expr::Var(mark.into())));
    crate::diff::diff(&f, mark).is_ok_and(|d| d.uses_var(mark))
}

/// 決めた関数 `y=e^(2x)`・`x(t)=cos t` の、引数を書かない導関数 $y''$・$x'$ の入った文。
///
/// ∀・∧・⇒ などのある文は、決めた関数の値の文に直す（$\forall x\ (y''-3y'+2y=0)$・$x'=y\land y'=x$）。
/// 等式 1 つだけの行は微分方程式の解の図のままで、決めた $y$ がその解かを注に書く
pub(super) fn unknowns(sheet: &mut Sheet, t: &str) -> Text {
    if !t.contains('\'') || t.contains(JAPANESE) {
        return Ok(None);
    }
    let Some(s) = Scan::new(t) else { return Ok(None) };
    let logic = ["@forall(", "@exists("].iter().any(|h| t.contains(h)) || !outside(t, |c| matches!(c, '∧' | '⇒' | '⇔' | '∨' | '¬')).is_empty();
    // 括弧の付かない f' のある、決めた関数
    let mut functions: Vec<(String, String)> = Vec::new();
    let mut graph: Option<(String, Func)> = None;
    for k in 0..s.len_tokens() {
        let (Some(Tok::Var(v)), Some(Tok::Prime)) = (s.tok(k), s.tok(k + 1)) else { continue };
        if let Some((args, _)) = sheet.page.function(v) {
            if let ([a], false) = (args.as_slice(), s.tok(s.after_primes(k)) == Some(&Tok::LParen)) {
                functions.push((v.clone(), a.clone()));
            }
        } else if graph.is_none() {
            let body = sheet.row(v).filter(|b| clean(b) && !Scan::new(b).is_some_and(|b| b.uses(v).next().is_some()));
            if let Some(Kind::Function(args)) = body.as_ref().map(|b| sheet.kind(b)) {
                let own: Vec<&String> = args.iter().filter(|a| matches!(a.as_str(), "x" | "t" | "s")).collect();
                // z=ye^{x^2} の y の動き方を決める行 y'=… があれば、y は z のグラフの変数でなく x の関数（textbook/motions.rs）
                let moved = args.iter().filter(|a| !own.contains(a)).any(|a| sheet.page.lines.iter().any(|l| l.trim() != t.trim() && Scan::new(l).is_some_and(|s| s.uses(a).any(|k| s.tok(k + 1) == Some(&Tok::Prime)))));
                if moved {
                    continue;
                }
                if let ([x], Some(body)) = (own.as_slice(), body) {
                    graph = Some((v.clone(), Func { args: vec![x.to_string()], name: None, body }));
                }
            }
        }
    }
    if let Some((y, f)) = graph {
        let (x, g) = (f.args[0].clone(), f.here());
        let Some((text, at)) = put(&crate::textbook::motions::products(t, &y), &y, &x, &f, &g) else { return Ok(None) };
        if logic {
            let bound = [format!("@forall({x}"), format!("@exists({x}")].iter().any(|h| text.contains(h));
            sheet.note(format!("{0} は、一覧の {0} = {1} としました", crate::expand::screen_name(&y), show(&f.body)));
            if let Some(a) = joined_equations(sheet, &text, &x, &g)? {
                return Ok(Some(a));
            }
            return Ok(Some(if bound { text } else { format!("@forall({x}) ({text})") }));
        }
        let Some((l, r)) = text.split_once('=').filter(|(_, r)| !r.contains('=') && !at) else { return Ok(None) };
        // ほかの文字の残る式は、解の図だけ
        let constants: Vec<String> = Scan::new(&f.body).map(|b| b.names()).unwrap_or_default().into_iter().filter(|n| *n != x && sheet.page.free(n) && n != "e" && n != "i").collect();
        let letters: Vec<String> = std::iter::once(x).chain(constants).collect();
        let answer = everywhere(sheet, &[(l.trim().to_string(), r.trim().to_string())], &letters, &[g])?;
        let name = crate::expand::screen_name(&y);
        let told = match answer.as_deref().and_then(|a| a.strip_prefix(VERDICT)) {
            Some(a) if a.starts_with('T') => format!("一覧の {name} = {} は、この方程式の解です", show(&f.body)),
            Some(a) => format!("一覧の {name} = {} は、この方程式の解ではありません。{}", show(&f.body), &a[1..]),
            None => return Ok(None),
        };
        sheet.note(told);
        return Ok(Some(t.to_string()));
    }
    let Some((_, arg)) = functions.first().cloned().filter(|_| logic || not_solvable(t)) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let next = s.after_primes(k);
        if s.tok(next) == Some(&Tok::LParen) || sheet.bound(v).is_some() || sheet.page.function(v).is_none_or(|(a, _)| a != [arg.clone()]) {
            continue;
        }
        out += &s.chars(from, s.end(next - 1));
        out += &format!("({arg})");
        from = s.end(next - 1);
    }
    out += &s.chars(from, s.len());
    // |γ'|(t) は |γ'(t)|。引数を入れた括弧のすぐ後ろの (t) は、積でなく値の引数
    let value = format!("({arg})");
    let mut at = 0;
    while let Some(k) = out[at..].find(&value).map(|k| k + at) {
        let before = out[..k].trim_end();
        let closed = before.ends_with(')') && {
            let mut depth = 0i32;
            let open = before.char_indices().rev().find_map(|(j, c)| {
                depth += i32::from(c == ')') - i32::from(c == '(');
                (depth == 0).then_some(j)
            });
            open.is_some_and(|j| before[j..].contains(&format!("'{value}")))
        };
        if closed {
            out.replace_range(k..k + value.len(), "");
        } else {
            at = k + value.len();
        }
    }
    if !logic {
        // 両辺の値のある所で比べる（y'/x' は、x' = 0 の点では値が無い）
        let Some((l, r)) = out.split_once('=') else { return Ok(None) };
        let pair = [(l.trim().to_string(), r.trim().to_string())];
        return everywhere(sheet, &pair, &[arg], &[]);
    }
    if let Some(a) = joined_equations(sheet, &out, &arg, "0")? {
        return Ok(Some(a));
    }
    let bound = [format!("@forall({arg}"), format!("@exists({arg}")].iter().any(|h| out.contains(h));
    Ok(Some(if bound { out } else { format!("@forall({arg}) ({out})") }))
}

/// 「x=1 は f の臨界点・不動点・変曲点」（停留点・極小点は extrema/claims.rs が読む）
fn special(sheet: &mut Sheet, s: &Said) -> Text {
    let Some((f, w)) = s.rest.rsplit_once('の') else { return Ok(None) };
    let w = tight(w);
    if !["臨界点", "不動点", "変曲点"].contains(&w.as_str()) {
        return Ok(None);
    }
    let Some(f) = Func::read(sheet, f) else { return Ok(None) };
    // 変曲点は、グラフの上の点 (a, f(a)) でも書く
    if let ([_], "変曲点", Some(name), [a, b]) = (f.args.as_slice(), w.as_str(), &f.name, parts(unlabelled(s.subject)).as_slice()) {
        let on = format!("({name}({a})={b})");
        let one = Said { subject: a, rest: s.rest.clone(), word: s.word.clone(), no: false };
        return Ok(special(sheet, &one)?.map(|t| format!("{on}∧({t})")));
    }
    let (Some(at), Some(name)) = (point(&f, s.subject), f.name.clone()) else { return Ok(None) };
    if f.args.len() > 1 {
        if w != "臨界点" {
            return Ok(None);
        }
        sheet.by(format!("∇{}(a) = 0（どの偏導関数も 0）", f.shown()));
        return Ok(Some(f.args.iter().map(|v| format!("({name}_({})({})=0)", crate::views::written(v), at.join(","))).collect::<Vec<_>>().join("∧")));
    }
    let a = &at[0];
    let shown = f.shown();
    Ok(Some(match w.as_str() {
        "不動点" => {
            sheet.by(format!("{shown}(a) = a"));
            format!("{name}({a})={a}")
        }
        "変曲点" => {
            let l = sheet.fresh(&["h", "t", "s", "u"], 1, &[a])?;
            let h = &l[0];
            sheet.by(format!("この点の左右で {shown}″ の符号が変わる"));
            format!("@exists({{delta}}∈(0,∞)) @forall({h}) (0<{h}∧{h}<{{delta}})⇒{name}''(({a})-{h})*{name}''(({a})+{h})<0")
        }
        _ => {
            sheet.by(format!("{shown}′(a) = 0"));
            format!("{name}'({a})=0")
        }
    }))
}

pub(super) fn read(sheet: &mut Sheet, s: &Said) -> Text {
    for f in [extremes, harmonic, fields, solution, special] {
        if let Some(x) = f(sheet, s)? {
            return Ok(Some(x));
        }
    }
    Ok(None)
}
