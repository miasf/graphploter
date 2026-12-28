//! 値を 1 つずつ書いて決めた演算（文書 43 の OP3 の、文字の元）: $a\star a=b$・$a\star b=e$・… の行と、左上に記号を書いた演算表。
//!
//! 元を書き並べた集合の行 $G=\{e,a,b\}$ があり、決まりの式 $x\star y=\dots$ が無いとき、両側が $G$ の元だけの行
//! （コンマで並べてもよい）を、場合分けの決まり 1 つ `x⋆y=@cases(b,(x=a)∧(y=a); …)` に直す。だから、この後の道
//! （法則・群の名前・∀x∈G の文・冪）は、式で決めた演算と同じ。元の文字は `generic::atoms` が、互いに違う目印にする。
//!
//! 足りない値・2 通りの値があれば、その演算を使う行が、それを言って断る。

use std::cell::RefCell;

use super::{name, sign_at, Key, SIGNS};
use crate::algebra::read::set_text;
use crate::eval::Params;
use crate::scene::Scene;
use crate::views::{split_args, split_outside, Row};

/// 読めた表 1 つ
#[derive(Debug, Clone)]
struct Table {
    key: Key,
    items: Vec<String>,
    /// 行（左の元）× n + 列の値
    cells: Vec<Option<String>>,
    /// 2 通りの値を書いた組と、その 2 つの値
    clash: Option<[String; 4]>,
}

thread_local! {
    /// 印の行の中身: 表と、行に書いた値（左・右・値）。演算表の行なら空
    static SHOWN: RefCell<Vec<(Table, Vec<[String; 3]>)>> = const { RefCell::new(Vec::new()) };
}

/// 印の行の名前
const ROW: &str = "@operationentry(";

/// 等式 1 つ `a⋆b=c` の、演算と 3 つの文
fn entry(t: &str) -> Option<(Key, [String; 3])> {
    let (l, r) = t.split_once('=')?;
    if r.contains(['=', '∣', '⇔', '⇒', '∧', '∨']) || l.contains('@') {
        return None;
    }
    let cs: Vec<char> = l.chars().collect();
    // 1 文字目は元の字
    let (at, (key, end)) = (1..cs.len()).find_map(|k| Some((k, sign_at(&cs, k)?)))?;
    let (a, b): (String, String) = (cs[..at].iter().collect(), cs[end..].iter().collect());
    let all = [a, b, r.to_string()].map(|t| t.trim().to_string());
    all.iter().all(|t| item(t)).then_some((key, all))
}

/// 元の書き方: 文字か数
fn item(t: &str) -> bool {
    name(t) || matches!(t, "e" | "i") || t.parse::<f64>().is_ok()
}

/// 行 `e⋆a=a, a⋆a=e` の等式の全部（どれも同じ演算）
fn entries(line: &str) -> Option<(Key, Vec<[String; 3]>)> {
    let mut key = None;
    let mut out = Vec::new();
    for p in split_outside(line, ',')? {
        let (k, e) = entry(&p.text)?;
        if *key.get_or_insert(k.clone()) != k {
            return None;
        }
        out.push(e);
    }
    Some((key?, out))
}

/// 元の並び `G=(⦃e,a,b⦄)`
fn listed(line: &str) -> Option<(String, Vec<String>)> {
    let (n, r) = line.split_once('=')?;
    let t = set_text(r);
    let inner = t.strip_prefix('⦃')?.strip_suffix('⦄')?;
    let items: Vec<String> = split_args(inner)?.into_iter().map(|a| a.text.trim().to_string()).collect();
    (name(n) && !items.is_empty() && items.iter().all(|t| item(t))).then(|| (n.trim().to_string(), items))
}

/// 記号を左上に書いた演算表の行 `⋆=@optable(e,a;e,e,a;a,a,e)`
fn tabled(line: &str) -> Option<Table> {
    let (l, r) = line.split_once('=')?;
    let cs: Vec<char> = l.trim().chars().collect();
    let (key, _) = sign_at(&cs, 0).filter(|s| s.1 == cs.len())?;
    let inner = r.trim().strip_prefix("@optable(")?.strip_suffix(')')?;
    let mut rows = split_outside(inner, ';')?.into_iter().map(|r| Some(split_args(&r.text)?.into_iter().map(|a| a.text.trim().to_string()).collect::<Vec<_>>()));
    let items = rows.next()??;
    let n = items.len();
    let mut cells = vec![None; n * n];
    for r in rows {
        let r = r?;
        let at = items.iter().position(|x| r.first() == Some(x))?;
        for (k, v) in r[1..].iter().enumerate().take(n).filter(|v| !v.1.is_empty()) {
            cells[at * n + k] = Some(v.clone());
        }
    }
    Some(Table { key, items, cells, clash: None })
}

/// 足りない値・2 通りの値の文（使える表なら None）
fn problem(t: &Table) -> Option<String> {
    let s = t.key.shown();
    if let Some([a, b, one, two]) = &t.clash {
        return Some(format!("{a} {s} {b} の値が 2 つあります（{one} と {two}）。どちらかの行を直してください"));
    }
    let n = t.items.len();
    let gone: Vec<String> = (0..n * n).filter(|k| t.cells[*k].is_none()).map(|k| format!("{} {s} {}", t.items[k / n], t.items[k % n])).collect();
    (!gone.is_empty()).then(|| {
        let more = if gone.len() > 4 { format!(" など {} 個", gone.len()) } else { String::new() };
        format!("{s} の表がまだ足りません: {}{more} の値の行を書いてください（{} 個のうち {} 個が決まっています）", gone.iter().take(4).cloned().collect::<Vec<_>>().join("・"), n * n, n * n - gone.len())
    })
}

/// 表を、場合分けの決まりの行に
fn rule(t: &Table, used: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut free = ["x", "y", "u", "v", "s", "t", "p", "q", "k", "l", "m", "n", "z", "w"].into_iter().filter(|c| !t.items.iter().any(|i| i == c) && !used(c));
    let (x, y) = (free.next()?, free.next()?);
    let n = t.items.len();
    let cases: Vec<String> = t.cells.iter().enumerate().map(|(k, v)| v.as_ref().map(|v| format!("({v}),({x}={})∧({y}={})", t.items[k / n], t.items[k % n]))).collect::<Option<_>>()?;
    let s = t.key.text();
    let s = if s.starts_with('{') { format!(" {s} ") } else { s };
    Some(format!("{x}{s}{y}=@cases({})", cases.join("; ")))
}

/// 表で決めた演算を、式の決まりに直す。直す所が無ければ None
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    SHOWN.with(|s| s.borrow_mut().clear());
    let has = |l: &str| l.contains('=') && (l.contains(|c| SIGNS.iter().any(|s| s.0 == c)) || l.contains('}'));
    let lines: Vec<String> = {
        let own: Vec<&str> = rows.iter().map(|r| r.trim()).filter(|r| !src.lines().any(|l| l.trim() == *r)).collect();
        src.lines().map(str::trim).chain(own).filter(|l| !l.is_empty()).map(String::from).collect()
    };
    if !lines.iter().any(|l| has(l)) || !lines.iter().any(|l| l.contains('⦃') || l.contains("=@optable(")) {
        return Ok(None);
    }
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let sets: Vec<(String, Vec<String>)> = lines.iter().filter_map(|l| listed(l)).collect();
    let mut tables: Vec<(Table, Vec<String>)> = Vec::new();
    for l in &lines {
        if let Some(t) = tabled(l) {
            if !tables.iter().any(|x| x.0.key == t.key) {
                tables.push((t, vec![l.clone()]));
            }
        }
    }
    let read: Vec<(&String, Key, Vec<[String; 3]>)> = lines.iter().filter(|l| has(l)).filter_map(|l| entries(l).map(|(k, e)| (l, k, e))).collect();
    let mut keys: Vec<&Key> = Vec::new();
    for (_, k, _) in &read {
        if !keys.contains(&k) && !tables.iter().any(|t| t.0.key == *k) {
            keys.push(k);
        }
    }
    for key in keys {
        // もとの意味のある記号 ⊕・∘ は、式の無い宣言 ⊕:G×G→G があるときだけ
        let typed = lines.iter().find_map(|l| {
            let r = l.strip_prefix("@op(")?;
            let cs: Vec<char> = r.chars().collect();
            let (k, _) = sign_at(&cs, 0).filter(|s| s.0 == *key)?;
            let _ = k;
            r.split(';').nth(1).map(|t| t.split('×').next().unwrap_or("").trim().to_string())
        });
        if typed.is_none() && SIGNS.iter().any(|s| s.1 && s.0 == key.first()) && key.of.is_none() {
            continue;
        }
        let mine: Vec<&(&String, Key, Vec<[String; 3]>)> = read.iter().filter(|r| r.1 == *key).collect();
        // 元の集合: 宣言・添字の名前か、書いた元の全部が入る集合
        let inside = |s: &&(String, Vec<String>)| {
            let own: Vec<_> = mine.iter().filter(|r| r.2.iter().all(|e| s.1.contains(&e[0]) && s.1.contains(&e[1]))).collect();
            own.iter().map(|r| r.2.len()).sum::<usize>() >= 1 && own.len() == mine.len()
        };
        let named = typed.as_ref().or(key.of.as_ref());
        let Some((_, items)) = sets.iter().filter(|s| named.is_none_or(|n| *n == s.0)).find(inside) else { continue };
        let own = |t: &str| items.iter().any(|i| i == t);
        // 決まりの式 x⋆y=… の行（元でない文字を使う）があれば、値の行は文
        let ruled = super::collected(&refs, params).into_iter().any(|f| f.key == *key && f.body.is_some() && !(own(&f.left) && f.right.as_deref().is_some_and(own)));
        let count: usize = mine.iter().map(|r| r.2.len()).sum();
        // 1 行だけの a⋆b=a は、決まりの式とも読める
        let single = count == 1 && super::declaration(mine[0].0, params, &|_| false).is_some();
        // 公理の行（元でない文字の、∀ の無い等式）がある
        let axioms = lines.iter().filter(|l| !l.starts_with('@') && l.contains(&key.text()) && entries(l).is_none()).any(|l| {
            crate::parser::tokenize(l).is_ok_and(|v| v.iter().any(|t| matches!(&t.tok, crate::parser::Tok::Var(n) if n.chars().count() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !own(n) && !super::taken(&refs, n))))
        });
        if ruled || single || axioms {
            continue;
        }
        let n = items.len();
        let mut t = Table { key: key.clone(), items: items.clone(), cells: vec![None; n * n], clash: None };
        for [a, b, v] in mine.iter().flat_map(|r| &r.2) {
            if !own(v) && v.parse::<f64>().is_err() {
                return Err(format!("{a} {} {b} の値 {v} は、元 {} のどれでもありません", key.shown(), items.join(", ")));
            }
            let at = |x: &str| items.iter().position(|i| i == x).unwrap_or(0);
            match &mut t.cells[at(a) * n + at(b)] {
                Some(old) if old != v => t.clash = Some([a.clone(), b.clone(), old.clone(), v.clone()]),
                cell => *cell = Some(v.clone()),
            }
        }
        tables.push((t, mine.iter().map(|r| r.0.clone()).collect()));
    }
    if tables.is_empty() {
        return Ok(None);
    }
    let bare = |l: &str, t: &Table| l.strip_prefix("@op(").is_some_and(|r| {
        let cs: Vec<char> = r.chars().collect();
        sign_at(&cs, 0).is_some_and(|s| s.0 == t.key)
    });
    let mut out: Vec<String> = src.lines().filter(|l| !tables.iter().any(|(t, own)| own.iter().any(|o| o == l.trim()) || bare(l.trim(), t))).map(String::from).collect();
    let used = |c: &str| params.contains_key(c);
    for r in rows.iter_mut() {
        let line = r.trim().to_string();
        for (t, own) in &tables {
            if own.contains(&line) || bare(&line, t) {
                *r = SHOWN.with(|s| {
                    let mut s = s.borrow_mut();
                    s.push((t.clone(), entries(&line).map(|e| e.1).unwrap_or_default()));
                    format!("{ROW}{})", s.len() - 1)
                });
                break;
            }
            // 記号が 1 つでも出てくれば、表の全部が要る
            let cs: Vec<char> = line.chars().collect();
            let uses = (0..cs.len()).any(|k| sign_at(&cs, k).is_some_and(|s| s.0 == t.key || s.0.sign == t.key.sign && s.0.of.is_none()));
            if let Some(why) = problem(t).filter(|_| uses) {
                return Err(why);
            }
        }
    }
    for (k, (t, _)) in tables.iter().enumerate().filter(|(_, t)| problem(&t.0).is_none()) {
        out.extend(rule(t, &used));
        // 演算表だけの行なら、見出しが元の集まり（文字を、数でない元と読むため）
        if !sets.iter().any(|s| t.items.iter().all(|i| s.1.contains(i))) {
            out.push(format!("{{entry{}set{k}}}=(⦃{}⦄)", crate::generic::MARK, t.items.join(",")));
        }
    }
    Ok(Some(out.join("\n")))
}

/// 値の行・演算表の行の答え（印の行でなければ None）
pub(crate) fn row(row: &Row) -> Option<Scene> {
    let k: usize = row.source.trim().strip_prefix(ROW)?.strip_suffix(')')?.parse().ok()?;
    let (t, own) = SHOWN.with(|s| s.borrow().get(k).cloned())?;
    let (s, n) = (t.key.shown(), t.items.len());
    crate::expand::note_used(&t.key.page());
    let known = t.cells.iter().flatten().count();
    let told: Vec<String> = own.iter().map(|[a, b, v]| format!("{a} {s} {b} = {v}")).collect();
    let mut out = Scene::new(match told.len() {
        0 => format!("演算 {s} の表（元 {n} 個）"),
        1..=3 => format!("演算 {s} の表の値: {}", told.join("、")),
        k => format!("演算 {s} の表の値 {k} 個"),
    });
    out.note(match problem(&t) {
        Some(why) => why,
        None => format!("{n} 個の元 {} の、{known} 個の組の値が全部決まっています（使うときは、組の行 (集合, {s}) で法則も調べられます）", t.items.join(", ")),
    });
    // 全部決まった表の絵（値も元のとき）
    let cells: Option<Vec<u8>> = t.cells.iter().map(|v| t.items.iter().position(|i| Some(i) == v.as_ref()).and_then(|k| u8::try_from(k).ok())).collect();
    if let Some(cells) = cells.filter(|_| row.draw && problem(&t).is_none() && row.settings.text("draw") != Some("none")) {
        let marks: Vec<[u32; 2]> = own.iter().filter_map(|[a, b, _]| Some([a, b].map(|x| t.items.iter().position(|i| i == x).unwrap_or(0) as u32))).collect();
        crate::structure::draw::small_table(&mut out, &t.items, &s, &cells, if marks.len() < n * n { &marks } else { &[] });
    }
    crate::expand::mark_def_line(&t.key.page(), None);
    crate::expand::set_kind(out.kind.clone());
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(src: &[&str], row: &str) -> Result<(Vec<String>, String), String> {
        let mut rows = [row.to_string()];
        let out = open(&src.join("\n"), &mut rows, &Params::default())?;
        Ok((out.unwrap_or_default().lines().map(String::from).collect(), rows[0].clone()))
    }

    #[test]
    fn value_rows_become_one_rule() {
        let src = ["G=(⦃e,a⦄)", "e⋆e=e, e⋆a=a", "a⋆e=a", "a⋆a=e"];
        let want = "x⋆y=@cases((e),(x=e)∧(y=e); (a),(x=e)∧(y=a); (a),(x=a)∧(y=e); (e),(x=a)∧(y=a))";
        assert_eq!(opened(&src, "(G,⋆)"), Ok((vec![src[0].into(), want.into()], "(G,⋆)".into())));
        assert_eq!(opened(&["⋆=@optable(e,a;e,e,a;a,a,e)"], "a⋆a"), Ok((vec![want.into(), "{entryǀset0}=(⦃e,a⦄)".into()], "a⋆a".into())));
        // x・y が元の名前なら、ほかの文字で
        let own = opened(&["G=(⦃x,y⦄)", "x⋆x=x", "x⋆y=y", "y⋆x=y", "y⋆y=x"], "(G,⋆)").unwrap().0;
        assert!(own[1].starts_with("u⋆v=@cases((x),(u=x)∧(v=x); "), "{own:?}");
    }

    #[test]
    fn missing_and_double_values_are_named() {
        let e = opened(&["G=(⦃p,q⦄)", "p⋆p=p", "q⋆q=p"], "(G,⋆)").unwrap_err();
        assert!(e.contains("p ⋆ q・q ⋆ p") && e.contains("4 個のうち 2 個"), "{e}");
        let e = opened(&["G=(⦃p,q⦄)", "p⋆p=p", "q⋆q=p", "p⋆q=q", "q⋆p=q", "p⋆p=q"], "p⋆q=q⋆p").unwrap_err();
        assert!(e.contains("2 つあります（p と q）"), "{e}");
    }

    /// 決まりの式・公理・1 行だけの式は、表と読まない
    #[test]
    fn rules_and_axioms_are_not_tables() {
        for src in [&["G=(⦃a,b⦄)", "x⋆y=x", "a⋆b=a", "a⋆a=a"][..], &["G=(⦃a,b⦄)", "a⋆b=a"], &["G=(⦃a,b⦄)", "(a⋆b)⋆c=a⋆(b⋆c)", "a⋆a=a"], &["G=(⦃0,1⦄)", "0⊕0=0", "1⊕1=0"], &["a⋆a=e"]] {
            assert_eq!(opened(src, "2+3"), Ok((Vec::new(), "2+3".into())), "{src:?}");
        }
    }
}
