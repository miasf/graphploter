//! 集合の上の最大・最小の短い書き方と、それを取る点の集合の等式。
//!
//! | 書き方（$D$ は集合の行、$f$ は関数の行） | 読み |
//! |---|---|
//! | $\max_Df$・$\min_Df$・$\sup_Df$・$\inf_Df$ | $\max_{(x,y)\in D}f(x,y)$ |
//! | $\operatorname{argmax}_{x^2+y^2\le4}f(x,y)$ | $\operatorname{argmax}_{(x,y)\in\{(x,y)\mid x^2+y^2\le4\}}f(x,y)$ |
//! | $\operatorname{argmax}_{(x,y)\in D}f(x,y)=\{P_1,\dots,P_k\}$ | 下の「かつ」の文 |
//! | $\{(x,y)\in D\mid\forall(u,v)\in D\ f(u,v)\le f(x,y)\}=\{P_1,\dots,P_k\}$ | 同じ文 |
//!
//! 平面・空間の点を探すだけでは、同じ値を取る点が全部そろったとは言えない。点を書き並べた等式は
//! 「$P_1\in D$・どの $q\in D$ も $f(q)\le f(P_1)$・ほかの $P_j$ も $D$ の点で同じ値・$f(q)=f(P_1)$ となる $q\in D$ は $P_1,\dots,P_k$ だけ」と同じなので、
//! その文にして、文の判定（[`crate::judge`]）が答える

use super::{depends, Read, Sheet};
use crate::views::set_of_sets::{matching, name_of, split};

const HEADS: [(&str, &str); 4] = [("@choicemax(", "@max("), ("@choicemin(", "@min("), ("@choicesup(", "@sup("), ("@choiceinf(", "@inf(")];
/// 書き並べる点の数の目安
const POINTS: usize = 12;

/// これから読む行の `@choicemax(D) f` を、点の文字を書いた形に（ほかの段が、選ぶ集合の名前と読む前に。[`crate::generic::open`] が呼ぶ）
pub(crate) fn named(src: &str, rows: &mut [String], params: &crate::eval::Params) {
    if !rows.iter().any(|r| HEADS.iter().any(|(h, _)| r.contains(h))) {
        return;
    }
    let others: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let sheet = Sheet::new(params, &others, &[]);
    for r in rows.iter_mut() {
        let new = over_named(r, &sheet);
        if new != *r {
            *r = new;
        }
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut now = line.to_string();
    if HEADS.iter().any(|(h, _)| line.contains(h)) {
        now = over_named(&now, sheet);
    }
    if now.contains("{argmax}_(") || now.contains("{argmin}_(") {
        now = conditions(&now, sheet).unwrap_or(now);
    }
    if let Some((t, names)) = places(&now, sheet) {
        notes.push("最大（最小）を取る点の集合の等式を、「書いた点がその値を取り、ほかに同じ値の点が無い」という文にして調べました".into());
        depends(&t, names);
        now = t;
    }
    Ok((now != line).then_some(now))
}

/// 集合の行 `D=⦃点∣条件⦄` の右辺
fn set_row<'a>(name: &str, sheet: &'a Sheet) -> Option<&'a str> {
    sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(h, _)| h.trim() == name).map(|p| p.1.trim()).filter(|r| r.starts_with('⦃') || r.starts_with('['))
}

/// `@choicemax(D) f` の `D`（集合の行）と `f`（関数の行。後ろに括弧は無い）を、点の文字を書いた形に
fn over_named(line: &str, sheet: &Sheet) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some((at, (head, plain))) = HEADS.iter().filter_map(|h| Some((rest.find(h.0)?, *h))).min_by_key(|x| x.0) {
        out += &rest[..at];
        let tail = &rest[at + head.len()..];
        let made = (|| {
            let (set, body) = tail.split_once(')')?;
            let set = set.trim();
            // 範囲の無い文字 $\max_xf(x)$ は、上の行 $x\in[0,1]$・$0\le x\le1$ の範囲で
            if !set.contains(['∈', ';']) {
                let mut rows = sheet.others.iter().filter_map(|l| super::ranged_letters::range(l.trim())).filter(|r| crate::generic::written(&r.0) == set);
                if let (Some((_, over)), None) = (rows.next(), rows.next()) {
                    return Some((format!("{head}{}", over.strip_prefix("@forall(")?.trim_end()), body));
                }
            }
            set_row(set, sheet)?;
            let body = body.trim_start();
            // 名前を式に開いた後の形 @choicemax(D) (xy): 文字は、集合の行の点から
            if body.starts_with('(') {
                let end = matching(body)?;
                let point = set_row(set, sheet)?.strip_prefix('⦃')?.split_once('∣')?.0.trim();
                let vars = point.trim_start_matches('(').trim_end_matches(')');
                if vars.split(',').any(|v| name_of(v.trim()).is_none()) {
                    return None;
                }
                return Some((format!("{plain}{vars}; {point}∈{set}) {}", &body[..=end]), &body[end + 1..]));
            }
            let end = body.char_indices().find(|(_, c)| !c.is_alphanumeric() && *c != '_').map_or(body.len(), |p| p.0);
            let (args, _) = sheet.functions().get(&body[..end])?;
            let after = &body[end..];
            if after.trim_start().starts_with(['(', '\'', '^', '[', '*', '/']) || args.is_empty() {
                return None;
            }
            let vars = args.join(",");
            let point = if args.len() == 1 { vars.clone() } else { format!("({vars})") };
            Some((format!("{plain}{vars}; {point}∈{set}) {}({vars})", &body[..end]), after))
        })();
        match made {
            Some((t, after)) => {
                out += &t;
                rest = after;
            }
            None => {
                out += head;
                rest = tail;
            }
        }
    }
    out + rest
}

/// `{argmax}_(条件)f(x,y)`（∈ の無い条件）を、`{argmax}_((x,y)∈⦃(x,y)∣条件⦄)f(x,y)` に
fn conditions(line: &str, sheet: &Sheet) -> Option<String> {
    let (at, head) = ["{argmax}_(", "{argmin}_("].iter().filter_map(|h| Some((line.find(h)?, *h))).min()?;
    let open = at + head.len() - 1;
    let end = open + matching(&line[open..])?;
    let cond = &line[open + 1..end];
    // 動く範囲を略した \\operatorname{argmin}_{(a,b)} は、平面・空間の全体
    if let Some(vars) = letters(cond).filter(|v| v.len() > 1) {
        return Some(format!("{}{head}({})∈{}){}", &line[..at], vars.join(","), vec!["[-∞,∞]"; vars.len()].join("×"), &line[end + 1..]));
    }
    if cond.contains(['∈', ';', '⦃']) || !cond.contains(['=', '<', '>', '≤', '≥']) {
        return None;
    }
    let body = line[end + 1..].trim_start();
    let (name, args) = body.split_once('(')?;
    let args = &args[..args.find(')')?];
    let vars: Vec<&str> = args.split(',').map(str::trim).collect();
    if vars.len() < 2 || vars.iter().any(|v| name_of(v).is_none()) || !sheet.functions().contains_key(name.trim()) {
        return None;
    }
    Some(format!("{}{head}({args})∈⦃({args})∣{}⦄){}", &line[..at], split(cond, |c| c == ',').join("∧"), &line[end + 1..]))
}

/// 点の並びの右辺 `⦃(1,1),(-1,-1)⦄` の、点ごとの成分
fn listed(text: &str, n: usize) -> Option<Vec<Vec<String>>> {
    let inner = text.trim().strip_prefix('⦃')?.strip_suffix('⦄')?;
    if inner.contains(['∣', '⦃', '…']) || inner.trim().is_empty() {
        return None;
    }
    let points: Vec<Vec<String>> = split(inner, |c| c == ',')
        .into_iter()
        .map(|p| {
            if n == 1 {
                return Some(vec![p.to_string()]);
            }
            let p = p.strip_prefix('(')?.strip_suffix(')')?;
            Some(split(p, |c| c == ',').into_iter().map(String::from).collect::<Vec<_>>()).filter(|v| v.len() == n)
        })
        .collect::<Option<_>>()?;
    (points.len() <= POINTS).then_some(points)
}

/// 左辺が表す「D の上で f が最大（最小）」: 動く文字・集合の文・式の文・最大か
struct Best {
    vars: Vec<String>,
    set: String,
    body: String,
    most: bool,
}

/// `{argmax}_((x,y)∈D)f(x,y)`
fn by_name(left: &str) -> Option<Best> {
    let (most, rest) = match left.strip_prefix("{argmax}_") {
        Some(r) => (true, r),
        None => (false, left.strip_prefix("{argmin}_")?),
    };
    let end = crate::views::set_of_sets::thin(rest)?;
    let (vars, set) = rest[1..end].split_once('∈')?;
    let vars = letters(vars)?;
    let body = rest[end + 1..].trim();
    (!body.is_empty()).then(|| Best { vars, set: set.trim().into(), body: body.into(), most })
}

fn letters(text: &str) -> Option<Vec<String>> {
    let text = text.trim();
    let text = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(text);
    let v: Vec<String> = text.split(',').map(|v| v.trim().to_string()).collect();
    v.iter().all(|v| name_of(v).is_some()).then_some(v)
}

/// 外側の括弧を、付いていれば外す
fn bare(text: &str) -> &str {
    let t = text.trim();
    if t.starts_with('(') && matching(t) == Some(t.len() - 1) { bare(&t[1..t.len() - 1]) } else { t }
}

/// `⦃(x,y)∣((x,y)∈D)∧(@forall((u,v)∈D) f(u,v)<=f(x,y))⦄`
fn by_definition(left: &str) -> Option<Best> {
    let inner = left.strip_prefix('⦃')?.strip_suffix('⦄')?;
    let parts = split(inner, |c| c == '∣');
    let [point, cond] = parts.as_slice() else { return None };
    let vars = letters(point)?;
    let conds = split(cond, |c| c == '∧');
    let [first, second] = conds.as_slice() else { return None };
    let (own, set) = bare(first).split_once('∈')?;
    if letters(own)? != vars {
        return None;
    }
    let set = set.trim();
    let rest = bare(second).strip_prefix("@forall")?;
    let end = crate::views::set_of_sets::thin(rest)?;
    let (moving, range) = rest[1..end].split_once('∈')?;
    let moving = letters(moving)?;
    if bare(range) != bare(set) || moving.len() != vars.len() || moving.iter().any(|m| vars.contains(m)) {
        return None;
    }
    let body = bare(&rest[end + 1..]);
    let rel = ["<=", ">=", "≤", "≥"].into_iter().find(|r| body.contains(r))?;
    let (l, r) = body.split_once(rel)?;
    if r.contains(['<', '>', '=', '≤', '≥', '⇒', '∧', '∨']) || l.contains(['⇒', '∧', '∨', '@']) {
        return None;
    }
    // 動く側の式の文字を替えると、点の側の式になる
    let up = matches!(rel, "<=" | "≤");
    let swap = |t: &str| renamed(t, &moving, &vars).split_whitespace().collect::<String>();
    let tight = |t: &str| t.split_whitespace().collect::<String>();
    let (l, r) = (l.trim(), r.trim());
    let (body, most) = if swap(l) == tight(r) && !uses(l, &vars) {
        (r, up)
    } else if swap(r) == tight(l) && !uses(r, &vars) {
        (l, !up)
    } else {
        return None;
    };
    Some(Best { vars, set: set.into(), body: body.into(), most })
}

fn words(text: &str) -> Vec<(usize, usize)> {
    crate::generic::body::Scan::new(text).map_or(Vec::new(), |s| {
        let mut out = Vec::new();
        for k in 0..s.len_tokens() {
            if matches!(s.tok(k), Some(crate::parser::Tok::Var(_))) {
                out.push((s.start(k), s.end(k)));
            }
        }
        out
    })
}

fn uses(text: &str, names: &[String]) -> bool {
    let chars: Vec<char> = text.chars().collect();
    words(text).into_iter().any(|(a, b)| names.contains(&chars[a..b].iter().collect::<String>()))
}

/// 名前 `from` を `to` に替えた文
fn renamed(text: &str, from: &[String], to: &[String]) -> String {
    let chars: Vec<char> = text.chars().collect();
    let (mut out, mut at) = (String::new(), 0);
    for (a, b) in words(text) {
        let name: String = chars[a..b].iter().collect();
        out.extend(&chars[at..a]);
        match from.iter().position(|n| *n == name) {
            Some(k) => out += &to[k],
            None => out += &name,
        }
        at = b;
    }
    out.extend(&chars[at..]);
    out
}

/// 点を書き並べた等式の、「かつ」の文
fn places(line: &str, sheet: &Sheet) -> Option<(String, Vec<String>)> {
    if !line.contains('⦃') || !(line.contains("{argm") || line.contains("@forall")) || line.contains(['⇔', '⇒']) {
        return None;
    }
    let sides = split(line, |c| c == '=');
    let [a, b] = sides.as_slice() else { return None };
    let (best, points) = [(a, b), (b, a)].into_iter().find_map(|(l, r)| {
        let best = by_name(l).or_else(|| by_definition(l))?;
        // 数直線の上の argmax は、今までの道（導関数の零点の全部）で
        if best.vars.len() < 2 {
            return None;
        }
        let points = listed(r, best.vars.len())?;
        Some((best, points))
    })?;
    // 書き並べた点の集合の上なら、点ごとに比べる今までの道で
    let own = set_row(&best.set, sheet).unwrap_or(&best.set);
    if own.starts_with('⦃') && !own.contains('∣') || own.contains(['ℤ', 'ℕ']) {
        return None;
    }
    let Best { vars, set, body, most } = best;
    let put = |p: &[String]| {
        let to: Vec<String> = p.iter().map(|c| format!("({c})")).collect();
        format!("({})", renamed(&body, &vars, &to))
    };
    let head = format!("(({})∈{set})", vars.join(","));
    let head = &head[1..head.len() - 1];
    let top = put(&points[0]);
    let mut out: Vec<String> = points.iter().map(|p| format!("(({})∈{set})", p.join(","))).collect();
    out.extend(points[1..].iter().map(|p| format!("({}={top})", put(p))));
    out.push(format!("(@forall({head}) {body}{}{top})", if most { "<=" } else { ">=" }));
    let one = |p: &Vec<String>| format!("({})", vars.iter().zip(p).map(|(v, c)| format!("({v}={c})")).collect::<Vec<_>>().join("∧"));
    out.push(format!("(@forall({head}) {body}={top}⇒({}))", points.iter().map(one).collect::<Vec<_>>().join("∨")));
    Some((out.join("∧"), Vec::new()))
}
