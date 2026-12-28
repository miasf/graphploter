//! 平面・空間の写像で生成した群 $G=\langle r,s\rangle$（$r(x,y)=(-y,x)$・$s(x,y)=(x,-y)$）の位数・軌道・固定部分群。
//!
//! 写像の行を、点 $0,e_1,e_2,\dots$ での値から行列と平行移動に直し（別の点でも合うかを見る。合わなければ読まない）、合成で増えなくなるまで並べる。
//! 逆にできる写像の有限個の集まりが合成で閉じていれば、群になる。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\lvert G\rvert$ | 元の数 |
//! | $O(p)=\{g(p)\mid g\in G\}$ の $O(p)$・$\lvert O(p)\rvert$ | 軌道の点の集合・個数 |
//! | $H(p)=\{g\in G\mid g(p)=p\}$ の $\lvert H(p)\rvert$ | 点を動かさない元の数 |

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, matching, name_of, outside, split};

/// 元の数の上限。超えたら、有限かどうかを言わない
const MOST: usize = 400;

/// $x\mapsto Ax+b$（行ごとに $A$ の行と $b$）
type Map = Vec<Vec<f64>>;

struct Group {
    dims: usize,
    maps: Vec<Map>,
    names: String,
}

/// 組 `(a,b)` の成分
fn parts(t: &str) -> Option<Vec<&str>> {
    let t = t.trim();
    (t.starts_with('(') && matching(t) == Some(t.len() - 1)).then(|| split(&t[1..t.len() - 1], |c| c == ',')).filter(|v| (2..=3).contains(&v.len()))
}

/// 文の中の名前 `names` を数に替えた式の値
fn at(text: &str, names: &[String], point: &[f64], sheet: &Sheet) -> Option<f64> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(j) = (if let Some(Tok::Var(v)) = s.tok(k) { names.iter().position(|n| n == v) } else { None }) else { continue };
        out += &s.chars(from, s.start(k));
        out += &format!("({})", point[j]);
        from = s.end(k);
    }
    out += &s.chars(from, s.len());
    crate::equation::eval_constant_with(&out, sheet.params).ok().map(|v| v.0).filter(|v| v.is_finite())
}

fn apply(m: &Map, p: &[f64]) -> Vec<f64> {
    m.iter().map(|r| r.iter().zip(p).map(|(a, x)| a * x).sum::<f64>() + r[p.len()]).collect()
}

fn far(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

/// 写像の行 `r(x,y)=(-y,x)`
fn map(name: &str, sheet: &Sheet) -> Option<Map> {
    let (args, body) = sheet.functions().get(name)?;
    let rows = parts(body).filter(|r| r.len() == args.len())?;
    let n = args.len();
    let value = |p: &[f64]| rows.iter().map(|r| at(r, args, p, sheet)).collect::<Option<Vec<f64>>>();
    let zero = value(&vec![0.0; n])?;
    let units: Vec<Vec<f64>> = (0..n).map(|k| value(&(0..n).map(|j| f64::from(u8::from(j == k))).collect::<Vec<_>>())).collect::<Option<_>>()?;
    let m: Map = (0..n).map(|i| (0..n).map(|k| units[k][i] - zero[i]).chain([zero[i]]).collect()).collect();
    let linear = [[2.0, -3.0, 5.0], [-0.5, 7.0, 0.25]].iter().all(|p| value(&p[..n]).is_some_and(|v| far(&v, &apply(&m, &p[..n])) < 1e-9));
    let det = if n == 2 { m[0][0] * m[1][1] - m[0][1] * m[1][0] } else { (0..3).map(|k| m[0][k] * (m[1][(k + 1) % 3] * m[2][(k + 2) % 3] - m[1][(k + 2) % 3] * m[2][(k + 1) % 3])).sum() };
    // 有限の群の元は、面積・体積を変えない
    linear.then_some(m).filter(|_| det.abs() > 1e-9)
}

/// 生成元が 1 つの行 `G= @gen(r)`（$r$ は平面・空間の写像の行）を、ほかの生成の行と同じ `G= @dot(r,r)` に
pub(crate) fn single(src: &str, rows: &mut [String]) -> Option<String> {
    if !src.lines().chain(rows.iter().map(String::as_str)).any(|l| l.contains("@gen(")) {
        return None;
    }
    let lines: Vec<String> = src.lines().map(String::from).chain(rows.iter().cloned()).collect();
    let functions = crate::derivatives::functions(&lines);
    let new = |l: &str| {
        let (head, r) = l.split_once("@gen(")?;
        let n = name_of(r.trim().strip_suffix(')')?)?;
        let point = functions.get(&n).is_some_and(|(args, body)| args.len() >= 2 && parts(body).is_some_and(|p| p.len() == args.len()));
        (point && head.trim_end().ends_with('=')).then(|| format!("{head}@dot({n},{n})"))
    };
    let read: Vec<String> = src.lines().map(|l| new(l).unwrap_or_else(|| l.to_string())).collect();
    let read = read.join("\n");
    let mut changed = read != src;
    for r in rows.iter_mut() {
        if let Some(t) = new(r) {
            *r = t;
            changed = true;
        }
    }
    changed.then_some(read)
}

/// 生成した群の行 `G= @dot(r,s)`・`G= @gen(r)` を読む。写像の群でなければ None、終わらなければ誤り
fn group(name: &str, sheet: &Sheet) -> Option<Result<Group, String>> {
    let right = sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(l, _)| name_of(l).as_deref() == Some(name))?.1.trim();
    let inside = right.strip_prefix("@dot").or_else(|| right.strip_prefix("@gen"))?.trim();
    let mut names: Vec<&str> = split(inside.strip_prefix('(')?.strip_suffix(')')?, |c| c == ',').into_iter().map(str::trim).collect();
    names.dedup();
    let made: Vec<Map> = names.iter().map(|n| map(n, sheet)).collect::<Option<_>>()?;
    let dims = made[0].len();
    if made.iter().any(|m| m.len() != dims) {
        return None;
    }
    let same = |a: &Map, b: &Map| a.iter().zip(b).map(|(x, y)| far(x, y)).fold(0.0, f64::max);
    let mut maps: Vec<Map> = vec![(0..dims).map(|i| (0..=dims).map(|k| f64::from(u8::from(i == k))).collect()).collect()];
    let mut k = 0;
    while k < maps.len() {
        for g in &made {
            // g ∘ maps[k]
            let old = &maps[k];
            let new: Map = (0..dims).map(|i| (0..=dims).map(|c| (0..dims).map(|j| g[i][j] * old[j][c]).sum::<f64>() + if c == dims { g[i][dims] } else { 0.0 }).collect()).collect();
            let gap = maps.iter().map(|m| same(m, &new)).fold(f64::INFINITY, f64::min);
            if gap < 1e-9 {
                continue;
            }
            // 近すぎて区別の付かない元（とても小さい回転）
            if gap < 1e-5 || maps.len() >= MOST || new.iter().flatten().any(|v| v.abs() > 1e6) {
                return Some(Err(format!("{} で作られる群の元が {} 個より多いので、並べられません（有限でないかもしれません）", names.join("・"), maps.len())));
            }
            maps.push(new);
        }
        k += 1;
    }
    Some(Ok(Group { dims, maps, names: names.join(", ") }))
}

/// 点の文の成分の値（決めた点の名前も）
fn point(t: &str, sheet: &Sheet) -> Option<Vec<f64>> {
    let t = t.trim();
    let own = name_of(t).and_then(|n| sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(l, _)| name_of(l).as_deref() == Some(&n)).map(|x| x.1.to_string()));
    parts(own.as_deref().unwrap_or(t))?.iter().map(|c| at(c, &[], &[], sheet)).collect()
}

/// 数の、ちょうどの書き方: 分数か、分数と √2・√3・√5 の積
fn exact(v: f64) -> Option<String> {
    let close = |a: f64| (v - a).abs() < 1e-11 * v.abs().max(1.0);
    for (root, text) in [(1.0, ""), (2f64.sqrt(), "*sqrt(2)"), (3f64.sqrt(), "*sqrt(3)"), (5f64.sqrt(), "*sqrt(5)")] {
        for d in 1..=60 {
            let n = (v / root * f64::from(d)).round();
            if close(n * root / f64::from(d)) {
                return Some(if n == 0.0 { "0".into() } else if d == 1 { format!("{n}{text}") } else { format!("{n}{text}/{d}") });
            }
        }
    }
    None
}

enum Kind {
    Orbit,
    Fixed,
}

/// 軌道 `⦃g(p)∣g∈G⦄`・固定部分群 `⦃g∣(g∈G)∧(g(p)=p)⦄` の、群の名前と点の文
fn family(set: &str) -> Option<(Kind, String, String)> {
    let set = bare(set);
    let inner = set.strip_prefix('⦃')?.strip_suffix('⦄')?;
    let cut = outside(inner, |c| c == '∣').first()?.0;
    let (left, right) = (inner[..cut].trim(), inner[cut + '∣'.len_utf8()..].trim());
    let member = |t: &str| {
        let t = t.trim();
        let t = if t.starts_with('(') && matching(t) == Some(t.len() - 1) { &t[1..t.len() - 1] } else { t };
        t.split_once('∈').and_then(|(g, n)| Some((name_of(g)?, name_of(n)?)))
    };
    let called = |t: &str, g: &str| t.trim().strip_prefix(g).map(str::trim).filter(|r| r.starts_with('(') && matching(r) == Some(r.len() - 1)).map(|r| r[1..r.len() - 1].trim().to_string());
    if let Some((g, n)) = member(right) {
        return called(left, &g).map(|p| (Kind::Orbit, n, p));
    }
    let g = name_of(left)?;
    let both = split(right, |c| c == '∧');
    let [m, fixed] = both.as_slice() else { return None };
    let (h, n) = member(m)?;
    let fixed = fixed.trim();
    let (a, b) = fixed.strip_prefix('(').and_then(|r| r.strip_suffix(')')).unwrap_or(fixed).split_once('=')?;
    let p = called(a, &g)?;
    (h == g && p == b.trim()).then_some((Kind::Fixed, n, p))
}

/// 定義の行 `O(p)=⦃…⦄` の、関数の引数と右辺
fn defined<'a>(name: &str, sheet: &'a Sheet) -> Option<(String, &'a str)> {
    sheet.lines.iter().find_map(|l| {
        let (head, set) = l.split_once('=')?;
        let (n, arg) = head.trim().split_once('(')?;
        let arg = arg.strip_suffix(')')?.trim();
        (n.trim() == name && name_of(arg).is_some() && family(set).is_some_and(|f| f.2 == arg)).then(|| (arg.to_string(), set.trim()))
    })
}

/// 集合の文の値: 軌道なら点の並び（ちょうど書けないときは個数だけ）、固定部分群なら個数
fn count(set: &str, p: Option<&str>, sheet: &Sheet, notes: &mut Vec<String>) -> Option<Result<(usize, Option<String>), String>> {
    let (kind, n, own) = family(set)?;
    let g = match group(&n, sheet)? {
        Ok(g) => g,
        Err(e) => return Some(Err(e)),
    };
    let p = point(p.unwrap_or(&own), sheet).filter(|p| p.len() == g.dims)?;
    let said = format!("{} = ⟨{}⟩ は、合成で増えなくなるまで並べて {} 個の元の群", crate::expand::screen_name(&n), g.names, g.maps.len());
    if !notes.contains(&said) {
        notes.push(said);
    }
    let images: Vec<Vec<f64>> = g.maps.iter().map(|m| apply(m, &p)).collect();
    let size = p.iter().fold(1.0, |a: f64, b| a.max(b.abs()));
    if matches!(kind, Kind::Fixed) {
        return Some(Ok((images.iter().filter(|q| far(q, &p) < 1e-9 * size).count(), None)));
    }
    let mut orbit: Vec<Vec<f64>> = Vec::new();
    for q in images {
        if orbit.iter().all(|o| far(o, &q) >= 1e-9 * size) {
            orbit.push(q);
        }
    }
    let text: Option<Vec<String>> = orbit.iter().map(|q| q.iter().map(|v| exact(*v)).collect::<Option<Vec<_>>>().map(|v| format!("({})", v.join(",")))).collect();
    Some(Ok((orbit.len(), text.map(|t| format!("⦃{}⦄", t.join(","))))))
}

/// 群の行そのもの `G= @dot(r,s,q)`（生成元 3 つ以上）。3 つ以上の組は内積に無いので、初めの 2 つの行にして、群のことは注に書く
fn generators(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let Some((head, right)) = line.split_once('=') else { return Ok(None) };
    let Some(n) = name_of(head) else { return Ok(None) };
    let inside = right.trim().strip_prefix("@dot").and_then(|r| r.trim().strip_prefix('(')?.strip_suffix(')'));
    let names = inside.map(|i| split(i, |c| c == ',')).unwrap_or_default();
    if names.len() < 3 {
        return Ok(None);
    }
    let Some(g) = group(&n, sheet) else { return Ok(None) };
    let g = g?;
    notes.push(format!("⟨{}⟩ は、合成で増えなくなるまで並べて {} 個の元の群", g.names, g.maps.len()));
    Ok(Some(format!("{}= @dot({},{})", head.trim(), names[0].trim(), names[1].trim())))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    if !sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(_, r)| r.trim().starts_with("@dot") || r.trim().starts_with("@gen"))) {
        return Ok(None);
    }
    // 軌道・固定部分群の定義の行そのもの
    if line.split_once('=').is_some_and(|(h, r)| h.contains('(') && !h.contains("abs") && family(r).is_some()) {
        return Ok(None);
    }
    if let Some(first) = generators(line, sheet, notes)? {
        return Ok(Some(first));
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let name = |k: usize| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.as_str()) } else { None };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        // |…| の中の全部
        let mut hit: Option<(usize, String)> = None;
        if s.tok(k) == Some(&Tok::Func(crate::functions::Func::Abs)) && s.tok(k + 1) == Some(&Tok::LParen) {
            if let Some(end) = s.close(k + 1) {
                let inside = s.chars(s.end(k + 1), s.start(end)).trim().to_string();
                let called = || {
                    let (n, p) = inside.split_once('(')?;
                    defined(n.trim(), sheet).map(|d| (d.1.to_string(), p.strip_suffix(')').map(str::to_string)))
                };
                if let Some(n) = name_of(&inside) {
                    if let Some(g) = group(&n, sheet) {
                        let g = g?;
                        notes.push(format!("{} = ⟨{}⟩ は、合成で増えなくなるまで並べて {} 個の元の群", crate::expand::screen_name(&n), g.names, g.maps.len()));
                        hit = Some((end, format!("({})", g.maps.len())));
                    }
                } else if let Some((set, p)) = called().or_else(|| family(&inside).map(|_| (inside.clone(), None))) {
                    if let Some(r) = count(&set, p.as_deref(), sheet, notes) {
                        hit = Some((end, format!("({})", r?.0)));
                    }
                }
            }
        } else if let Some((_, set)) = name(k).filter(|_| s.tok(k + 1) == Some(&Tok::LParen)).and_then(|n| defined(n, sheet)) {
            if let Some(end) = s.close(k + 1) {
                let p = s.chars(s.end(k + 1), s.start(end));
                if let Some(r) = count(set, Some(&p), sheet, notes) {
                    hit = r?.1.map(|t| (end, t));
                }
            }
        }
        let Some((end, text)) = hit else {
            k += 1;
            continue;
        };
        out += &s.chars(from, s.start(k));
        out += &text;
        from = s.end(end);
        k = end + 1;
    }
    if from > 0 {
        return Ok(Some(out + &s.chars(from, s.len())));
    }
    // 行の全部が ⦃g(p)∣g∈G⦄
    match count(line, None, sheet, notes) {
        Some(r) => Ok(r?.1),
        None => Ok(None),
    }
}
