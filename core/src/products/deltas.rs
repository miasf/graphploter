//! 番号が 3 つ以上のクロネッカーの $\delta_{ijk}=[i=j=k]$。
//!
//! 番号がすべて同じとき 1、ほかは 0（$\delta_{ijk}=\delta_{ij}\delta_{jk}$）。$\delta_{ijk}$ のある行だけをここで読む:
//!
//! - 定義の行 $\delta_{ijk}=[i=j=k]$ は、いつもの $\delta$ と同じかを確かめる
//! - $w_i=\sum_{j,k}\delta_{ijk}u_jv_k$・$D_{ij}=\sum_k\delta_{ijk}d_k$ は、成分を計算して、ふつうのベクトル・行列の定義に直す（後は今までの道）
//! - 等式 $\sum_{i,j,k}R_{ai}R_{bj}R_{ck}\delta_{ijk}=\delta_{abc}$ は、番号の全部の組を厳密に比べる

use std::cell::RefCell;

use super::calc::{advance, Env, Sheet};
use super::text::{self, own, Ref};
use super::{free_letters, sides, verdict, Shown, Verdict};
use crate::eval::Params;
use crate::exact::term::Term;
use crate::parser::Expr;
use crate::views::set_of_sets::split;

fn many(r: &Ref) -> bool {
    r.name == "delta" && r.lower.len() > 2 && r.upper.is_none()
}

/// ほかの行のベクトル・行列の成分として読む名前の、大きさと成分
fn array(sheet: &Sheet, name: &str) -> Option<(Vec<usize>, Vec<Term>)> {
    sheet.defs.get(name)?;
    let t = sheet.plain(&Expr::Var(name.into()), &Env::new()).ok()?;
    match t {
        Term::Tuple(v) => Some((vec![v.len()], v)),
        Term::Matrix(r, c, v) => Some((vec![r, c], v)),
        _ => None,
    }
}

/// $\delta_{ijk}$ のある行 1 つを読む。答えか、書き直した定義の行（$w_i=\dots$ は `w=(…)`、$D_{ij}=\dots$ は `D=⟦…⟧`）
enum Fate {
    Shown(Box<Shown>),
    Text(String),
}

fn fate(line: &str, lines: &[String], params: &Params) -> Result<Option<Fate>, String> {
    if !text::refs(line).iter().any(many) {
        return Ok(None);
    }
    if let Some(s) = defined(line, params) {
        return Ok(Some(Fate::Shown(Box::new(s))));
    }
    let parts: Vec<String> = split(line, |c| c == ',').iter().map(|t| t.to_string()).collect();
    let Some((left, right)) = sides(&parts[0]) else { return Err("δ_{ijk} の式は、Σ の入った等式か、w_i=… のような定義の形で書いてください".into()) };
    let mut sheet = Sheet::empty(params, super::plain_defs(lines, params), (1, 0));
    // 番号の付いた名前は、ほかの行のベクトルか行列
    let used: Vec<Ref> = text::refs(line).into_iter().filter(|r| !matches!(r.name.as_str(), "delta" | "varepsilon" | "epsilon")).collect();
    let head = text::refs(left).into_iter().find(|r| r.from == 0 && r.to == left.chars().count() && r.upper.is_none() && r.name != "delta" && sheet.defs.get(&r.name).is_none());
    let mut names: Vec<String> = Vec::new();
    for r in &used {
        if head.as_ref().is_some_and(|h| h.name == r.name) || names.contains(&r.name) {
            continue;
        }
        let Some(a) = array(&sheet, &r.name) else { return Err(format!("{} の成分が決まっていません。{} を決める行（ベクトルか行列）を足してください", r.name, r.name)) };
        sheet.arrays.insert(text::head(&r.name), a);
        names.push(r.name.clone());
    }
    sheet.names.extend(names.iter().map(|n| text::head(n)));
    // 番号の範囲: 行に書いた条件、Σ の端、ベクトル・行列の大きさ。どれも同じ 1 から n まで
    let letters: Vec<String> = text::refs(line).iter().flat_map(|r| r.lower.clone()).filter(|t| text::is_index(t.trim_matches(['{', '}']))).map(|t| t.trim_matches(['{', '}']).to_string()).collect();
    let tail: Vec<String> = parts[1..].to_vec();
    let mut found: Vec<(i64, i64)> = super::range(&tail, &letters, &sheet)?.into_iter().collect();
    found.extend(sheet.arrays.values().flat_map(|a| a.0.iter().map(|n| (1, *n as i64))));
    let form = |t: &str| -> Result<Expr, String> {
        let t = components(t, &names)?;
        let mut all: Vec<String> = letters.clone();
        all.extend(text::index_letters(&t, &|v| params.contains_key(v)).into_iter().filter(|v| !letters.contains(v)));
        let t = text::sealed(&t, &all).ok_or("この行の字を読めません")?;
        sheet.parse(&t).map_err(|h| h.text())
    };
    let (a, b) = (if head.is_some() { None } else { Some(form(left)?) }, form(right)?);
    a.iter().chain([&b]).for_each(|e| {
        e.rewrite(&|n| {
            if let Expr::Binder { op, args, .. } = n {
                if op == "sum" && args.len() == 2 {
                    SUMS.with(|s| s.borrow_mut().extend(sheet.whole(&args[0], &Env::new()).ok().zip(sheet.whole(&args[1], &Env::new()).ok())));
                }
            }
            None
        });
    });
    found.extend(SUMS.with(|s| std::mem::take(&mut *s.borrow_mut())));
    let Some(&range) = found.first() else { return Err("番号の範囲が決まりません。1 ≤ i, j, k ≤ 3 のように、行の終わりに書いてください".into()) };
    if let Some(other) = found.iter().find(|r| **r != range) {
        return Err(format!("番号の範囲がそろいません（{} から {} までと、{} から {} まで）", range.0, range.1, other.0, other.1));
    }
    sheet.range = range;
    let number = |env: &Env| sheet.number(&b, env).map_err(|h| h.text());
    let Some(h) = head else {
        let Some(a) = a else { return Ok(None) };
        let mut free = free_letters(&a, &sheet);
        free.extend(free_letters(&b, &sheet).into_iter().filter(|v| !free.contains(v)).collect::<Vec<_>>());
        let show = |v: &super::calc::Value| if let super::calc::Value::Number(t) = v { crate::textbook::hypercomplex::coefficient(t) } else { String::new() };
        let (kind, notes) = super::say::compared(&sheet, &a, &b, &free, &vec![range; free.len()], &show);
        let mut uses = names;
        uses.extend(crate::generic::Scan::new(line).map(|s| s.names()).unwrap_or_default().into_iter().filter(|v| params.contains_key(v)));
        return Ok(Some(Fate::Shown(Box::new(Shown { kind, notes, uses, ..Default::default() }))));
    };
    let at: Vec<String> = h.lower.iter().map(|t| own(t.trim_matches(['{', '}']))).collect();
    let n = range.1;
    if range.0 != 1 || at.len() > 2 {
        return Err(format!("{} の番号は、1 から始まる 1 つか 2 つにしてください", h.name));
    }
    if let Some(v) = free_letters(&b, &sheet).into_iter().find(|v| !at.contains(v)) {
        return Err(format!("右辺の番号 {} が、左辺にも Σ の下にもありません", text::restored(&v)));
    }
    let mut p = vec![1; at.len()];
    let mut cells = Vec::new();
    loop {
        let env: Env = at.iter().cloned().zip(p.iter().copied()).collect();
        cells.push(crate::exact::latex::to_engine(&number(&env)?));
        if !advance(&mut p, &vec![range; at.len()]) {
            break;
        }
    }
    let name = crate::views::written(&h.name);
    Ok(Some(Fate::Text(if at.len() == 1 {
        format!("{name}=({})", cells.join(","))
    } else {
        format!("{name}= ⟦{}⟧", cells.chunks(n as usize).map(|r| r.join(",")).collect::<Vec<_>>().join(";"))
    })))
}

thread_local! {
    /// 読んでいる行の Σ の端
    static SUMS: RefCell<Vec<(i64, i64)>> = const { RefCell::new(Vec::new()) };
}

/// `u_(j)`・`R_(ai)`・`u_1` を `{pzu}_(j)`・`{pzR}_(a,i)`・`{pzu}_(1)` に。δ・ε は [`text::normal`]
fn components(t: &str, names: &[String]) -> Result<String, String> {
    let t = text::normal(t, "", &[])?;
    let c: Vec<char> = t.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    for r in text::refs(&t).into_iter().filter(|r| names.contains(&r.name)) {
        out.extend(&c[at..r.from]);
        let power = r.upper.as_ref().map_or(String::new(), |p| format!("^({p})"));
        out += &format!("{{{}}}_({}){power}", text::head(&r.name), r.lower.join(","));
        at = r.to;
    }
    out.extend(&c[at..]);
    Ok(out)
}

/// δ_{ijk} のある行を、答えの印か、書き直した定義に。無ければ None
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    let has = |l: &str| l.contains("@cdiff") && text::refs(l).iter().any(many);
    if !src.lines().any(has) && !rows.iter().any(|r| has(r)) {
        return Ok(None);
    }
    let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    lines.extend(rows.iter().map(|r| r.trim().to_string()));
    lines.dedup();
    let plain: Vec<String> = lines.iter().filter(|l| !has(l)).cloned().collect();
    // 書き直した定義は、一覧にも入れる（自分の行が、値を決めた行と分かるように）
    let mut made: Vec<String> = Vec::new();
    for r in rows.iter_mut() {
        match fate(r.trim(), &plain, params)? {
            Some(Fate::Shown(s)) => *r = super::kept(*s),
            Some(Fate::Text(t)) => {
                made.push(t.clone());
                *r = t;
            }
            None => {}
        }
    }
    let mut out: Vec<String> = Vec::new();
    for l in src.lines() {
        match fate(l.trim(), &plain, params) {
            Ok(Some(Fate::Text(t))) => out.push(t),
            Ok(None) => out.push(l.to_string()),
            // 答えだけの行と、その行で言う誤りは、ほかの行に渡さない
            Ok(Some(Fate::Shown(_))) | Err(_) => {}
        }
    }
    made.retain(|t| !out.contains(t));
    out.extend(made);
    Ok(Some(out.join("\n")))
}

/// 左辺が $\delta_{ijk}$ だけの行の答え
pub(super) fn defined(line: &str, params: &Params) -> Option<Shown> {
    let (left, right) = sides(line)?;
    let refs = text::refs(left);
    let [d] = refs.as_slice() else { return None };
    let letters: Vec<String> = d.lower.iter().map(|t| t.trim_matches(['{', '}']).to_string()).collect();
    let distinct = letters.iter().enumerate().all(|(k, v)| text::is_index(v) && !letters[..k].contains(v));
    if !many(d) || !distinct || left.chars().take(d.from).chain(left.chars().skip(d.to)).any(|c| !c.is_whitespace()) {
        return None;
    }
    let n = letters.len();
    // 番号の文字が n 個なら、「どれとどれが同じか」の場合は、値が n 種類あれば全部出てくる
    let range = (1, n as i64);
    let sheet = Sheet::empty(params, std::rc::Rc::new(crate::expand::Defs::default()), range);
    // 番号の大小・値を使う式は、番号の種類だけでは決まらない
    let patterns = !right.contains(['<', '>', '+', '-', '/', '^']) && !right.contains("mod(");
    let read = |t: &str| super::compile(t, "", &[], &letters, &sheet).ok().map(|x| x.0);
    let (a, b) = (read(left)?, read(right)?);
    if free_letters(&b, &sheet).iter().any(|v| !letters.iter().any(|l| own(l) == *v)) {
        return None;
    }
    let names = letters.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>();
    let mut at = vec![1; n];
    loop {
        let env: Env = letters.iter().map(|v| own(v)).zip(at.iter().copied()).collect();
        let d = sheet.value(&a, &env).and_then(|x| sheet.differences(x, sheet.value(&b, &env)?)).ok()?;
        match verdict(&d, params) {
            Verdict::Always => {}
            Verdict::Unknown => return None,
            _ => {
                let same = at.windows(2).all(|w| w[0] == w[1]);
                let values = at.iter().map(i64::to_string).collect::<Vec<_>>().join(", ");
                return Some(Shown {
                    kind: format!("いつもの δ と違います。({}) = ({values}) で、δ は {}、右辺は別の値", names.join(", "), i32::from(same)),
                    notes: vec![format!("δ_{{{}}} は、番号がすべて同じとき 1、ほかは 0", names.join(""))],
                    ..Default::default()
                });
            }
        }
        if !advance(&mut at, &vec![range; n]) {
            break;
        }
    }
    let kind = format!("δ_{{{}}}: 番号がすべて同じとき 1、ほかは 0", names.join(""));
    let kind = if patterns { kind } else { format!("{kind}（番号 1〜{n} で右辺と一致）") };
    Some(Shown {
        kind,
        notes: vec![
            format!("番号 2 つの δ の積と同じ: {}", letters.windows(2).map(|w| format!("δ_{{{}{}}}", crate::expand::screen_name(&w[0]), crate::expand::screen_name(&w[1]))).collect::<Vec<_>>().join("")),
            "Σ_{j,k} δ_{ijk} u_j v_k = u_i v_i（要素ごとの積）、Σ_k δ_{ijk} d_k は対角行列。番号が 2 つの δ と違って、直交行列で座標を回すと同じ形のままではありません".into(),
        ],
        ..Default::default()
    })
}
