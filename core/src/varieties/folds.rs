//! 折り返す写像 $\varphi(u,v)=(u,\sin v)$ の 3 つの量を、同じ範囲 $D$ で並べる:
//! 向き付きの $\iint_D\det D\varphi$・重なりを数える $\iint_D\lvert\det D\varphi\rvert$・像の面積 $\operatorname{Area}(\varphi(D))$。
//!
//! - 範囲は長方形 $[a,b]\times[c,d]$（$D$ の名前・`\iint_{[0,1]\times[0,\pi]}` でも）。前の 2 つは、端が数の 2 重積分に直して正確に計算する
//! - 像の面積は、成分がそれぞれ 1 つの文字だけの写像 $(g(u),h(v))$（か、文字を入れ替えたもの）では、像が区間の直積になるので
//!   $(\max g-\min g)(\max h-\min h)$。端と、$g'=0$ の点の値から厳密に決める。ほかの写像は、今までの数値の近似

use crate::complex_rows::{latex, neat, number, said, words, Page, Told};
use crate::exact::term::{add, mul, neg, Term};
use crate::exact::Outcome;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, matching, name_of, split};

/// 長方形の範囲（文字ごとの下の端・上の端の文）
type Box2 = [(String, String); 2];

struct Map {
    name: String,
    args: [String; 2],
    parts: [String; 2],
}

fn map(page: &Page, name: &str) -> Option<Map> {
    let (args, body) = page.function(name)?;
    let args = <[String; 2]>::try_from(args).ok()?;
    let t = body.trim();
    let inner = t.strip_prefix('(').filter(|_| matching(t) == Some(t.len() - 1))?.strip_suffix(')')?;
    let parts: Vec<String> = split(inner, |c| c == ',').into_iter().map(|p| p.trim().to_string()).collect();
    Some(Map { name: name.into(), args, parts: <[String; 2]>::try_from(parts).ok()? })
}

/// 閉区間 `[a,b]`
fn interval(t: &str) -> Option<(String, String)> {
    let t = t.trim();
    let inner = t.strip_prefix('[')?.strip_suffix(']').filter(|_| matching(t) == Some(t.len() - 1))?;
    let v = split(inner, |c| c == ',');
    let [a, b] = v[..] else { return None };
    Some((a.trim().into(), b.trim().into()))
}

/// `[0,1]×[0, pi ]`・`⦃(x,y)∣(x,y)∈[0,1]×[0,pi]⦄`・その名前
fn rectangle(page: &Page, t: &str, depth: usize) -> Option<Box2> {
    let t = bare(t).trim();
    if depth > 8 {
        return None;
    }
    if let Some(v) = name_of(t).and_then(|n| page.value(&n)) {
        return rectangle(page, &v, depth + 1);
    }
    if let Some(inner) = t.strip_prefix('⦃').and_then(|r| r.strip_suffix('⦄')) {
        let (p, cond) = inner.split_once('∣')?;
        let (q, set) = cond.split_once('∈')?;
        return if tight(p) == tight(q) { rectangle(page, set, depth + 1) } else { None };
    }
    let v = split(t, |c| c == '×');
    let [a, b] = v[..] else { return None };
    Some([interval(a)?, interval(b)?])
}

fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 文の正確な値
fn exact(page: &Page, t: &str) -> Option<Term> {
    page.with(t, |t| Ok(match crate::exact::without_guess(|| crate::exact::evaluate(t, page.params)).outcome {
        Outcome::Found(v) => Some(neat(&v)),
        _ => None,
    })).ok().flatten()
}

/// 1 文字の式 `g` の、区間の上の最大 − 最小
fn width(page: &Page, g: &str, v: &str, r: &(String, String)) -> Option<Term> {
    let one = |op: &str| page.with(&format!("@{op}({v},{},{}) ({g})", r.0, r.1), |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        let defs = crate::expand::current_defs();
        let mut c = crate::exact::convert::Converter::new(&defs, page.params);
        c.as_written = true;
        Ok(c.term(&e).ok())
    }).ok().flatten();
    Some(neat(&add(vec![one("max")?, neg(one("min")?)])))
}

/// 文が、文字のうち `v` だけを使うか（どちらも使わなければ None）
fn only(t: &str, args: &[String; 2]) -> Option<usize> {
    let names = Scan::new(t)?.names();
    match args.each_ref().map(|a| names.contains(a)) {
        [true, false] => Some(0),
        [false, true] => Some(1),
        _ => None,
    }
}

fn area(page: &Page, m: &Map, b: &Box2) -> Option<Term> {
    // 動く成分が 1 つ以下か、どちらも同じ 1 文字の式なら、像は曲線か点
    let used = |t: &str| Some(m.args.iter().filter(|a| Scan::new(t).is_some_and(|s| s.names().contains(a))).cloned().collect::<Vec<String>>());
    let (x, y) = (used(&m.parts[0])?, used(&m.parts[1])?);
    if x.is_empty() || y.is_empty() || x.len() == 1 && x == y {
        return Some(Term::zero());
    }
    let (p, q) = (only(&m.parts[0], &m.args)?, only(&m.parts[1], &m.args)?);
    if p == q {
        return None;
    }
    let side = |k: usize, v: usize| width(page, &m.parts[k], &m.args[v], &b[v]);
    Some(neat(&mul(vec![side(0, p)?, side(1, q)?])))
}

/// 行列式 $\det D\varphi$ を計算した式の文
fn jacobian(page: &Page, m: &Map) -> Option<String> {
    let [u, v] = &m.args;
    let letters = [(u.as_str(), Term::Sym(u.clone()), Default::default()), (v.as_str(), Term::Sym(v.clone()), Default::default())];
    let [p, q] = [&m.parts[0], &m.parts[1]].map(|t| page.term(t, &letters).ok());
    let (p, q) = (p?, q?);
    let d = |t: &Term, x: &str| crate::exact::diff::diff(t, x).ok();
    let det = add(vec![mul(vec![d(&p, u)?, d(&q, v)?]), neg(mul(vec![d(&p, v)?, d(&q, u)?]))]);
    Some(crate::complex_rows::text(&neat(&det)))
}

/// 端が数の 2 重積分の文
fn integral(det: &str, m: &Map, b: &Box2, signed: bool) -> String {
    let [u, v] = &m.args;
    format!("@int({v},{},{})(@int({u},{},{})({}))", b[1].0, b[1].1, b[0].0, b[0].1, if signed { det.to_string() } else { format!("abs( {det} )") })
}

#[derive(Clone, Copy, PartialEq)]
enum Asked {
    Signed,
    Counted,
    Image,
}

/// `@det D phi`・`@det DF`・`@det J_(F)` の写像の名前
fn determinant(page: &Page, t: &str) -> Option<String> {
    let t = tight(bare(t));
    let r = t.strip_prefix("@det")?;
    let r = r.strip_prefix("J_").or_else(|| r.strip_prefix('D')).or_else(|| r.strip_prefix("{J}_"))?;
    // 自分の文字の点 φ(u,v) を付けた形も
    let r = bare(r);
    // J_({phi})(u,v)
    let opened = r.strip_prefix('(').and_then(|x| x.split_once(')')).map(|(n, rest)| format!("{n}{rest}"));
    let r = opened.as_deref().unwrap_or(r);
    let own = r.find('(').filter(|k| matching(&r[*k..]) == Some(r.len() - k - 1));
    let name = name_of(own.map_or(r, |k| &r[..k]))?;
    match own {
        Some(k) => (map(page, &name)?.args.join(",") == r[k + 1..r.len() - 1]).then_some(name),
        None => Some(name),
    }
}

/// 被積分関数が det Dφ か |det Dφ|
fn integrand(page: &Page, t: &str) -> Option<(String, Asked)> {
    let t = bare(t).trim();
    match t.strip_prefix("abs").map(str::trim).filter(|r| r.starts_with('(') && matching(r) == Some(r.len() - 1)) {
        Some(r) => Some((determinant(page, r)?, Asked::Counted)),
        None => Some((determinant(page, t)?, Asked::Signed)),
    }
}

/// 頭の `@名前(…)` を外した、引数の文と残り
fn operator<'a>(t: &'a str, name: &str) -> Option<(&'a str, &'a str)> {
    let r = t.trim().strip_prefix(name)?;
    let end = matching(r).filter(|_| r.starts_with('('))?;
    Some((&r[1..end], r[end + 1..].trim()))
}

/// 行の全体が、3 つの量のどれかなら
fn asked(page: &Page, line: &str) -> Option<(Map, Box2, Asked)> {
    let t = line.trim();
    // ∬_D …・∬_{[0,1]×[0,π]} …
    if let Some((head, body)) = operator(t, "@intset") {
        let (f, what) = integrand(page, body)?;
        let m = map(page, &f)?;
        let (region, letters) = head.rsplit_once(';')?;
        let letters = tight(letters);
        let [u, v] = &m.args;
        if letters != format!("{{d_{u}}},{{d_{v}}}") && letters != format!("{{d_{v}}},{{d_{u}}}") && letters != "{d_A}" {
            return None;
        }
        let parts = split(region, |c| c == ',');
        let b = if let Some((_, set)) = region.split_once('∈') {
            rectangle(page, set, 0)?
        } else {
            // (u,v),0<=u<=1,0<=v<=pi
            let own = |x: &str| parts.iter().find_map(|p| {
                let v: Vec<&str> = p.split("<=").map(str::trim).collect();
                matches!(v[..], [_, m, _] if m == x).then(|| (v[0].to_string(), v[2].to_string()))
            });
            if parts.len() != 3 {
                return None;
            }
            [own(u)?, own(v)?]
        };
        return Some((m, b, what));
    }
    // ∫∫ … du dv
    if let Some((outer, rest)) = operator(t, "@int") {
        let (inner, body) = operator(bare(rest), "@int")?;
        let (f, what) = integrand(page, body)?;
        let m = map(page, &f)?;
        let read = |t: &str| { let v = split(t, |c| c == ','); if let [x, a, b] = v[..] { Some((x.trim().to_string(), (a.trim().to_string(), b.trim().to_string()))) } else { None } };
        let (a, b) = (read(outer)?, read(inner)?);
        let free = |r: &(String, String)| !m.args.iter().any(|x| [&r.0, &r.1].iter().any(|t| Scan::new(t).is_none_or(|s| s.names().contains(x))));
        if !free(&a.1) || !free(&b.1) {
            return None;
        }
        let b = if a.0 == m.args[1] && b.0 == m.args[0] { [b.1, a.1] } else if a.0 == m.args[0] && b.0 == m.args[1] { [a.1, b.1] } else { return None };
        return Some((m, b, what));
    }
    // Area(φ(D))・|φ(D)|
    let s = Scan::new(t)?;
    let word = matches!(s.tok(0), Some(Tok::Var(v)) if matches!(v.as_str(), "Area" | "area" | "lambda") && page.function(v).is_none() && page.value(v).is_none() && !page.params.contains_key(v)) || s.tok(0) == Some(&Tok::Func(crate::functions::Func::Abs));
    if word && s.tok(1) == Some(&Tok::LParen) && s.close(1) == Some(s.len_tokens() - 1) {
        let inner = s.chars(s.end(1), s.start(s.len_tokens() - 1));
        let i = Scan::new(&inner)?;
        let Some(Tok::Var(f)) = i.tok(0) else { return None };
        if i.tok(1) != Some(&Tok::LParen) || i.close(1) != Some(i.len_tokens() - 1) {
            return None;
        }
        let m = map(page, f)?;
        let b = rectangle(page, &i.chars(i.end(1), i.start(i.len_tokens() - 1)), 0)?;
        return Some((m, b, Asked::Image));
    }
    None
}

/// 主張の行 $\operatorname{Area}(\varphi(D))=1$: 面積が正確に求まれば、その値を入れた文
fn claimed(page: &Page, line: &str) -> Option<(String, Told)> {
    let v = split(line, |c| matches!(c, '=' | '≠' | '<' | '>' | '≤' | '≥'));
    let [a, b] = v[..] else { return None };
    let value = |t: &str| {
        let (m, d, _) = asked(page, t).filter(|x| x.2 == Asked::Image)?;
        Some((area(page, &m, &d)?, m.name))
    };
    let (x, y) = (value(a), value(b));
    if x.is_none() && y.is_none() {
        return None;
    }
    let mut told = Told::default();
    let mut put = |t: &str, v: Option<(Term, String)>| match v {
        Some((v, name)) => {
            told.note(format!("像の面積（重なりは 1 回）= {}", words(&v)));
            told.uses([name]);
            crate::complex_rows::text(&v)
        }
        None => t.to_string(),
    };
    let (x, y) = (put(a, x), put(b, y));
    told.uses(Scan::new(line).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| page.taken(n)));
    Some((format!("{x}{}{y}", &line[a.len()..line.len() - b.len()]), told))
}

pub(super) fn answer(page: &Page, line: &str) -> Option<(String, Told)> {
    if line.contains("rea}") || line.contains("{lambda}") {
        if let Some(r) = claimed(page, line) {
            return Some(r);
        }
    }
    if !(line.contains("@det") || line.contains("rea}") || line.contains("{lambda}") || line.contains("abs(")) || line.contains(['=', '<', '>']) && !line.contains("@intset") {
        return None;
    }
    let (m, b, what) = asked(page, line)?;
    // 1 次の写像などの、今までの道の答えは変えない（折り返しも、像の面積の式も要らない）
    let det = jacobian(page, &m)?;
    let signed = exact(page, &integral(&det, &m, &b, true));
    let counted = exact(page, &integral(&det, &m, &b, false));
    let image = area(page, &m, &b);
    let own = match what {
        Asked::Signed => signed.clone(),
        Asked::Counted => counted.clone(),
        Asked::Image => image.clone(),
    }?;
    let mut told = Told::default();
    let show = |t: &Option<Term>| t.as_ref().map_or_else(|| "正確な値は求められません".to_string(), words);
    told.note(format!("向き付きの ∬ det D{0} = {1} ／ 重なりを数える ∬ |det D{0}| = {2} ／ 像の面積（重なりは 1 回）= {3}", crate::expand::screen_name(&m.name), show(&signed), show(&counted), show(&image)));
    let close = |a: &Option<Term>, b: &Option<Term>| match (a.as_ref().and_then(number), b.as_ref().and_then(number)) { (Some(a), Some(b)) => Some((a - b).norm() < 1e-9), _ => None };
    let thin = image.as_ref().is_some_and(Term::is_zero);
    told.note(if thin { "像は曲線か点につぶれるので、面積は 0 です" } else { match (close(&counted, &image), close(&signed.clone().map(|t| if number(&t).is_some_and(|v| v.re < 0.0) { neg(t) } else { t }), &counted)) {
        (_, Some(false)) => "det の符号が範囲の中で変わるので、折り返しがあります。折り目は det = 0 の点の像です",
        (Some(false), Some(true)) => "det の符号は変わりませんが、像に重なりがあります",
        (Some(true), Some(true)) => "折り返しも重なりもないので、3 つの大きさは同じです",
        _ => "像の面積は、成分がそれぞれ 1 つの文字だけの写像のときに正確に求めます",
    } });
    told.uses(Scan::new(line).map_or(Vec::new(), |s| s.names()).into_iter().chain([m.name.clone()]).filter(|n| page.taken(n)));
    // 値の図（高さの面）は今までどおり: 積分は、端が数の 2 重積分の文に
    // 像の面積が分からなければ、並べる注は付けない
    if image.is_none() {
        told.notes.clear();
    }
    // 範囲を名前で書いた行は、今までの道が正確に計算するので、文を変えずに注だけを足す
    let whole = line.contains('∈') || image.is_none() && !line.contains("@intset");
    let text = match what {
        Asked::Signed | Asked::Counted if whole => line.to_string(),
        Asked::Signed => integral(&det, &m, &b, true),
        Asked::Counted => integral(&det, &m, &b, false),
        Asked::Image => said(format!("面積 {}", words(&own)), latex(&own)),
    };
    Some((text, told))
}
