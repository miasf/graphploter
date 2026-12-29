//! 決めていないベクトルの宣言 $u,v\in\mathbb R^3$ と、そのベクトルを使う行
//!
//! | 行 | 直した文 |
//! |---|---|
//! | `u,v∈ℝ^(3)` と `u×v=-v×u` | `@forall(u∈ℝ^(3)) @forall(v∈ℝ^(3)) (u×v=-v×u)` |
//! | `c=u×v` もあるときの `c*u=0` | `… ((u×v)*u=0)` |
//! | 仮定の行 `abs(u)=1`・`u*v=0`・`u≠0` | `… ((abs(u)=1)⇒(文))` |
//! | `d(u,v)`（d の定義が無いとき） | `abs((u)-(v))`（ユークリッド距離） |
//! | `u∈ℝ^(n)`（n のスライダーが無い） | n = 2, 3, 4 の文を ∧ でつなぐ。どれも真でも「真」とは言わない（[`limited`]） |
//!
//! - 数の宣言 $k\in\mathbb R$ があれば、その k も ∀ に付ける。宣言も値も無い文字は、スライダーを勧める誤りにする
//! - 決めた名前・スライダーは、今までどおり。行列の文字の入った行は、親の段が読む
//! - 座標の文字 1 つだけの $x\in\mathbb R^3$・複素数の $Z\in\mathbb C^2$ 1 つは、図の点の座標（`crate::numbered`・`declare/vectors.rs`）。x と y のように 2 つ以上あれば、ベクトル
//! - 座標の文字がほかに残る行（$u\cdot(x,y,z)=1$）は変えない

use std::cell::RefCell;

use super::{replaced, states};
use crate::eval::Params;
use crate::generic::body::written;
use crate::generic::{left_name, Scan};
use crate::parser::{Rel, Tok};

/// 宣言したベクトル 1 つ: 名前と、成分の個数の文（`3`・`n`）
#[derive(Debug, Clone, PartialEq)]
struct Letter {
    name: String,
    size: String,
}

thread_local! {
    /// 描く行の文（直した後）と、種類の文
    static TOLD: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
    /// 描く行の文（直した後）と、調べた大きさの文字の値の文（`n = 2, 3, 4`）
    static SIZED: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

/// 描く行を替えた文（ほかの機能が、所属の文と読まないように）
const MARK: &str = "@matrixletters";

/// n のスライダーが無いときに調べる大きさ
const SIZES: [usize; 3] = [2, 3, 4];

pub(super) fn forget() {
    TOLD.with(|t| t.take());
    SIZED.with(|t| t.take());
}

pub(super) fn told(source: &str) -> Option<String> {
    TOLD.with(|t| t.borrow().clone()).filter(|t| t.0 == source.trim()).map(|t| t.1)
}

/// $\mathbb R^n$ の文の答え。調べた n で真でも、どの n でも真とは言わない
pub(super) fn limited(sizes: &str, kind: &str) -> Option<String> {
    if kind.starts_with("成り立つ（真）") {
        return Some(format!("{sizes} のどれでも成り立つ（ほかの大きさは確かめていません）"));
    }
    (kind.starts_with("成り立たない（偽）") && !kind.contains("のどれかで")).then(|| format!("{kind}（{sizes} のどれかで成り立ちません）"))
}

pub(super) fn sizes(source: &str) -> Option<String> {
    SIZED.with(|t| t.borrow().clone()).filter(|t| t.0 == source.trim()).map(|t| t.1)
}

/// 図の座標の文字
pub(super) fn coordinate(name: &str) -> bool {
    matches!(name, "x" | "y" | "z" | "w" | "t" | "r" | "theta" | "phi" | "rho")
}

/// 宣言の行 `u,v∈ℝ^(3)`・`u∈ℝ^(n)`・`u∈ℝ^(3),v∈ℝ^(3)` のベクトルと、成分が複素数の宣言か
fn read(line: &str) -> Option<(Vec<Letter>, bool)> {
    if !line.contains('∈') || line.contains(['@', '⦃', '∧', '⇒', '∣']) || line.contains('=') {
        return None;
    }
    let s = Scan::new(line.trim())?;
    let mut out = Vec::new();
    let mut complex = false;
    let mut waiting = Vec::new();
    let mut k = 0;
    loop {
        let Tok::Var(v) = s.tok(k)? else { return None };
        waiting.push(v.clone());
        match s.tok(k + 1)? {
            Tok::Comma => k += 2,
            Tok::Sym('∈') => {
                let end = (k + 2..s.len_tokens()).find(|j| s.tok(*j) == Some(&Tok::Comma) && s.around(*j).is_empty());
                let text: String = s.chars(s.start(k + 2), end.map_or(s.len(), |e| s.start(e))).chars().filter(|c| !c.is_whitespace()).collect();
                // 画面は ℝ^2・ℝ^3 を [-∞,∞]×[-∞,∞]×… で渡す
                let factors: Vec<&str> = text.split('×').collect();
                let size = if factors.len() > 1 && factors.iter().all(|f| matches!(*f, "[-∞,∞]" | "ℝ")) {
                    factors.len().to_string()
                } else {
                    let field = text.chars().next().filter(|c| "ℝℂ".contains(*c))?;
                    complex |= field == 'ℂ';
                    let size = text.strip_prefix(field)?.strip_prefix('^')?;
                    size.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(size).to_string()
                };
                let letter = size.len() == 1 && size.chars().all(|c| c.is_ascii_lowercase());
                if !letter && !size.parse::<usize>().is_ok_and(|n| n > 1) {
                    return None;
                }
                out.extend(waiting.drain(..).map(|name| Letter { name, size: size.clone() }));
                match end {
                    Some(e) => k = e + 1,
                    None => return Some((out, complex)),
                }
            }
            _ => return None,
        }
    }
}

/// 字句に、文字 `n` か、その成分 `n_1`（字句では 1 つの名前 `n1`）があるか
fn uses(s: &Scan, n: &str, params: &Params) -> bool {
    let entry = |v: &str| v == n || v.strip_prefix(n).is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit())) && !params.contains_key(v);
    (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if entry(v)))
}

/// 行が、名前 `n` を決める行か。$k(u+v)=ku+kv$ の頭の k は、決めた名前でない
pub(super) fn settles(line: &str, n: &str) -> bool {
    left_name(line).as_deref() == Some(n) && (Scan::new(line).is_none_or(|s| s.tok(1) != Some(&Tok::LParen)) || crate::parser::definition_head(line).is_some())
}

/// 数の宣言 `k∈ℝ`・`m,n∈ℤ` の文字と、範囲
pub(super) fn scalars(line: &str) -> Vec<(String, String)> {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let Some((left, right)) = t.split_once('∈').filter(|(_, r)| matches!(*r, "ℝ" | "ℤ" | "ℚ" | "ℕ")) else { return Vec::new() };
    let one = |n: &str| match Scan::new(n)?.tok(0)? {
        Tok::Var(v) if written(v) == n => Some((v.clone(), right.to_string())),
        _ => None,
    };
    left.split(',').map(one).collect::<Option<_>>().unwrap_or_default()
}

/// 宣言したベクトルの距離 `d(u,v)`（d の定義が無いとき）を、$\lvert u-v\rvert$ に
fn distances(line: &str, all: &[Letter]) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut at) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Var(v)) if v == "d") || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let e = s.close(k + 1)?;
        let args = s.arguments(k + 1, e);
        let [a, b] = args.as_slice() else { return None };
        let vector = |t: &str| Scan::new(t).is_some_and(|s| all.iter().any(|l| s.uses(&l.name).next().is_some()));
        if !vector(a) || !vector(b) {
            return None;
        }
        out.push_str(&s.chars(at, s.start(k)));
        out.push_str(&format!("abs(({a})-({b}))"));
        at = s.end(e);
    }
    (at > 0).then(|| out + &s.chars(at, s.len()))
}

/// 宣言も値も無い文字 1 つ（番号や積分の変数を持つ行は調べない）
fn unknown(t: &Scan, known: &dyn Fn(&str) -> bool) -> Option<String> {
    let binds = (0..t.len_tokens()).any(|k| matches!(t.tok(k), Some(Tok::Op(o)) if !matches!(o.as_str(), "norm" | "dot" | "tr" | "det" | "rank" | "angle" | "dist")));
    if binds {
        return None;
    }
    (0..t.len_tokens()).find_map(|k| match t.tok(k) {
        Some(Tok::Var(v)) if v.chars().count() == 1 && v.chars().all(|c| c.is_ascii_lowercase()) && !matches!(v.as_str(), "e" | "i") && t.tok(k + 1) != Some(&Tok::LParen) && !known(v) => Some(v.clone()),
        _ => None,
    })
}

/// 仮定の行なら、その文と使うベクトル: $\lvert u\rvert=1$・$u\cdot u=1$・$u\cdot v=0$・$u\ne0$
fn assumes(line: &str, all: &[Letter]) -> Option<(String, Vec<String>)> {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    for a in all {
        let n = written(&a.name);
        if [format!("abs({n})=1"), format!("@norm({n})=1"), format!("{n}*{n}=1")].contains(&t) {
            return Some((format!("abs({n})=1"), vec![a.name.clone()]));
        }
        if [format!("{n}≠0"), format!("abs({n})≠0"), format!("@norm({n})≠0")].contains(&t) {
            return Some((format!("abs({n})≠0"), vec![a.name.clone()]));
        }
        for b in all.iter().filter(|b| b.name != a.name) {
            if t == format!("{n}*{}=0", written(&b.name)) {
                return Some((t, vec![a.name.clone(), b.name.clone()]));
            }
        }
    }
    None
}

/// 描く行が、宣言したベクトルの文なら、∀ を付けた文に直す（行列 `matrices` の入った行は変えない）
pub(super) fn open(lines: &[&str], rows: &mut [String], params: &Params, matrices: &[&str]) -> Result<(), String> {
    let settled = |n: &str| params.contains_key(n) || lines.iter().any(|l| settles(l, n));
    // 宣言の行そのもの
    for r in rows.iter_mut() {
        let Some((v, complex)) = read(r.trim()).filter(|(v, _)| !v.iter().any(|l| settled(&l.name))) else { continue };
        // 座標の文字 1 つは、図の点の座標
        if v.len() == 1 && (complex || coordinate(&v[0].name)) || matrices.iter().any(|m| v.iter().any(|l| l.name == **m)) {
            continue;
        }
        let names = v.iter().map(|l| crate::expand::screen_name(&l.name).to_string()).collect::<Vec<_>>().join("、");
        let mut sizes: Vec<&str> = v.iter().map(|l| l.size.as_str()).collect();
        sizes.dedup();
        let field = if complex { "複素数" } else { "実数" };
        let kind = format!("{names} は、成分が{field}の {} 次元のベクトル（決めていない）。{names} の入ったほかの等式・不等式は、どのベクトルでも成り立つかを確かめます", sizes.join("・"));
        TOLD.with(|t| *t.borrow_mut() = Some((MARK.into(), kind)));
        *r = MARK.into();
    }
    let mut letters: Vec<Letter> = Vec::new();
    let mut complex: Vec<String> = Vec::new();
    for (v, c) in lines.iter().filter_map(|l| read(l)) {
        for l in v {
            letters.retain(|m| m.name != l.name);
            if c {
                complex.push(l.name.clone());
            }
            letters.push(l);
        }
    }
    letters.retain(|l| !settled(&l.name));
    if letters.is_empty() {
        return Ok(());
    }
    // ベクトルから決めた名前 c=u×v の右辺（中の名前も開いたもの）
    let own: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    let mut made: Vec<(String, String)> = Vec::new();
    for l in lines.iter().copied().chain(own.iter().map(String::as_str)) {
        let Some(name) = left_name(l).filter(|n| !made.iter().any(|m| m.0 == *n) && !letters.iter().any(|x| x.name == *n)) else { continue };
        let Some(right) = Scan::new(l).filter(|s| s.tok(1) == Some(&Tok::Rel(Rel::Eq))).map(|s| s.from(2)) else { continue };
        let opened = made.iter().try_fold(right, |t, (n, v)| replaced(&t, n, &format!("({v})")));
        if let Some(t) = opened.filter(|t| Scan::new(t).is_some_and(|s| letters.iter().any(|x| uses(&s, &x.name, params)) && !matrices.iter().any(|m| uses(&s, m, params)))) {
            made.push((name, t));
        }
    }
    for (row, own) in rows.iter_mut().zip(&own) {
        let Some(s) = Scan::new(own).filter(states) else { continue };
        if own.contains('∣') || own.starts_with("@forall") || own.starts_with("@exists") || read(own).is_some() {
            continue;
        }
        // c=u×v は、決める行
        if let Some((n, text)) = left_name(own).and_then(|n| made.iter().find(|m| m.0 == n)).filter(|(n, _)| s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && lines.iter().filter(|l| l.trim() != own).all(|l| left_name(l).as_ref() != Some(n))) {
            let by: Vec<String> = letters.iter().filter(|x| Scan::new(text).is_some_and(|t| uses(&t, &x.name, params))).map(|x| crate::expand::screen_name(&x.name).to_string()).collect();
            // 座標の文字 1 つだけの式は、今までの読み方
            if by.len() == 1 && letters.iter().any(|x| coordinate(&x.name) && crate::expand::screen_name(&x.name) == by[0]) {
                continue;
            }
            crate::expand::mark_def_line(n, None);
            let (n, by) = (crate::expand::screen_name(n).to_string(), by.join("、"));
            TOLD.with(|t| *t.borrow_mut() = Some((MARK.into(), format!("{n} の定義（決めていないベクトル {by} の式。{n} の入ったほかの等式は、どの {by} でも成り立つかを確かめます）"))));
            *row = MARK.into();
            continue;
        }
        // 関数を決める行 f(u)=|u|²
        if crate::parser::definition_head(own).is_some() && !lines.iter().any(|l| l.trim() != own && crate::parser::definition_head(l).map(|h| h.0) == crate::parser::definition_head(own).map(|h| h.0)) {
            continue;
        }
        let own_distance = if settled("d") { None } else { distances(own, &letters) };
        let Some(text) = made.iter().try_fold(own_distance.unwrap_or_else(|| own.clone()), |t, (n, v)| replaced(&t, n, &format!("({v})"))) else { continue };
        let Some(t) = Scan::new(&text) else { continue };
        let used: Vec<&Letter> = letters.iter().filter(|l| uses(&t, &l.name, params)).collect();
        if used.is_empty() || used.len() == 1 && (coordinate(&used[0].name) || complex.contains(&used[0].name)) || matrices.iter().any(|m| uses(&t, m, params)) {
            continue;
        }
        // 図の座標が残る行（u·(x,y,z)=1）
        if (0..t.len_tokens()).any(|k| matches!(t.tok(k), Some(Tok::Var(v)) if coordinate(v) && !used.iter().any(|l| l.name == *v) && !settled(v))) {
            continue;
        }
        if let Some(l) = used.iter().find(|l| complex.contains(&l.name)) {
            return Err(format!("成分が複素数のベクトル {} を動く文は、まだ調べられません（成分を決めるか、ℝ^n と宣言してください）", crate::expand::screen_name(&l.name)));
        }
        // 上の行と同じ条件（|n|=1 の後の n·n=1）は、仮定でなく、確かめる文
        let above = |t: &str| lines.iter().take_while(|l| l.trim() != own).filter_map(|l| assumes(l, &letters)).any(|a| a.0 == t);
        if let Some((_, names)) = assumes(own, &letters).filter(|a| !above(&a.0)) {
            let names = names.iter().map(|n| crate::expand::screen_name(n).to_string()).collect::<Vec<_>>().join("、");
            TOLD.with(|t| *t.borrow_mut() = Some((MARK.into(), format!("{names} についての仮定。{names} の入ったほかの等式・不等式は、この条件の下で成り立つかを確かめます"))));
            *row = MARK.into();
            continue;
        }
        let assumed: Vec<String> = lines.iter().filter(|l| l.trim() != own).filter_map(|l| assumes(l, &letters)).filter(|a| a.1.iter().all(|n| used.iter().any(|l| l.name == *n))).map(|a| a.0).collect::<Vec<_>>();
        // 数の文字
        let numbers: Vec<(String, String)> = lines.iter().flat_map(|l| scalars(l)).filter(|(n, _)| !settled(n) && !used.iter().any(|l| l.name == *n) && t.uses(n).next().is_some()).collect();
        if let Some(v) = unknown(&t, &|v| settled(v) || numbers.iter().any(|n| n.0 == v) || used.iter().any(|l| l.name == v || l.size == v)) {
            return Err(format!("変数 '{v}' はここでは使えません（パラメータとして定義してください）"));
        }
        let assumed: Vec<String> = assumed.into_iter().chain(super::scalars::ranges(lines, own, &numbers.iter().map(|n| n.0.clone()).collect::<Vec<_>>())).collect();
        // 大きさの文字
        let mut free: Vec<&str> = used.iter().map(|l| l.size.as_str()).filter(|z| z.parse::<usize>().is_err() && !params.contains_key(*z)).collect();
        free.sort_unstable();
        free.dedup();
        let one = |sizes: &dyn Fn(&str) -> Option<usize>| -> Option<String> {
            let size = |z: &str| z.parse::<usize>().ok().or_else(|| sizes(z));
            let mut heads: String = numbers.iter().map(|(n, set)| format!("@forall({}∈{set}) ", written(n))).collect();
            for l in &used {
                heads += &format!("@forall({}∈ℝ^({})) ", written(&l.name), size(&l.size).filter(|n| *n > 1)?);
            }
            let mut body = text.clone();
            for l in &used {
                if l.size.parse::<usize>().is_err() {
                    body = replaced(&body, &l.size, &size(&l.size)?.to_string())?;
                }
            }
            Some(match assumed.as_slice() {
                [] => format!("{heads}({body})"),
                v => format!("{heads}(({})⇒({body}))", v.iter().map(|a| format!("({a})")).collect::<Vec<_>>().join("∧")),
            })
        };
        let slid = |z: &str| params.get(z).filter(|v| v.im == 0.0 && v.re.fract() == 0.0 && v.re > 1.0 && v.re < 1e3).map(|v| v.re as usize);
        if free.is_empty() {
            if let Some(t) = one(&slid) {
                *row = t;
            }
            continue;
        }
        // 文字ごとに違う大きさも試す
        let parts: Option<Vec<String>> = SIZES.iter().enumerate().map(|(k, _)| one(&|z| slid(z).or_else(|| free.iter().position(|f| *f == z).map(|j| SIZES[(k + j) % SIZES.len()])))).collect();
        if let Some(p) = parts {
            let names = |k: usize| free.iter().enumerate().map(|(j, _)| SIZES[(k + j) % SIZES.len()].to_string()).collect::<Vec<_>>().join(", ");
            let shown = match free.as_slice() {
                [n] => format!("{n} = 2, 3, 4"),
                many => format!("({}) = {}", many.join(", "), (0..SIZES.len()).map(|k| format!("({})", names(k))).collect::<Vec<_>>().join(", ")),
            };
            *row = p.iter().map(|t| format!("({t})")).collect::<Vec<_>>().join("∧");
            SIZED.with(|t| *t.borrow_mut() = Some((row.clone(), shown)));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::open;
    use super::MARK;
    use crate::eval::Params;

    fn row(src: &str, own: &str) -> String {
        let mut rows = [own.to_string()];
        open(src, &mut rows, &Params::new()).unwrap();
        rows[0].clone()
    }

    #[test]
    fn declared_vectors_get_their_quantifiers() {
        assert_eq!(row("u,v∈ℝ^(3)", "u×v=-v×u"), "@forall(u∈ℝ^(3)) @forall(v∈ℝ^(3)) (u×v=-v×u)");
        assert_eq!(row("u∈ℝ^(3)\nv∈ℝ^(3)\nc=u×v", "c*u=0"), "@forall(u∈ℝ^(3)) @forall(v∈ℝ^(3)) ((u×v)*u=0)");
        assert_eq!(row("u,v∈ℝ^(2)\nu*v=0", "abs(u+v)=1"), "@forall(u∈ℝ^(2)) @forall(v∈ℝ^(2)) (((u*v=0))⇒(abs(u+v)=1))");
        assert_eq!(row("x,y∈ℝ^(3)", "x*y=y*x"), "@forall(x∈ℝ^(3)) @forall(y∈ℝ^(3)) (x*y=y*x)");
        assert_eq!(row("u,v∈ℝ^(3)", "u,v∈ℝ^(3)"), MARK);
        // 画面が渡す形
        assert_eq!(row("u∈[-∞,∞]×[-∞,∞], v∈[-∞,∞]×[-∞,∞]", "u*v=v*u"), "@forall(u∈ℝ^(2)) @forall(v∈ℝ^(2)) (u*v=v*u)");
        assert_eq!(row("{vec_u}∈ℝ×ℝ", "abs({vec_u})>=0"), "@forall({vec_u}∈ℝ^(2)) (abs({vec_u})>=0)");
        // 変えない行
        for (src, own) in [("x∈ℝ^(3)", "abs(x)<=1"), ("u∈ℝ^(3)\nu=(1,2,3)", "abs(u)=2"), ("u∈ℝ^(3)", "u*(x,y,z)=1"), ("u∈ℝ^(3)", "f(u)=abs(u)^(2)"), ("u∈ℝ^(3)", "a=1"), ("x∈ℝ^(3)", "x∈ℝ^(3)")] {
            assert_eq!(row(src, own), own, "{src}");
        }
        assert_eq!(row("u∈ℝ^(3)\nk∈ℝ", "abs(ku)=k*abs(u)"), "@forall(k∈ℝ) @forall(u∈ℝ^(3)) (abs(ku)=k*abs(u))");
        assert!(open("u∈ℝ^(3)", &mut ["abs(ku)=k*abs(u)".into()], &Params::new()).unwrap_err().contains("変数 'k'"));
        assert!(row("u,v∈ℝ^(n)", "u*v=v*u").matches("@forall(u∈").count() == 3);
        assert!(row("u∈ℝ^(m)\nv∈ℝ^(n)", "abs(u)+abs(v)=0").contains("@forall(u∈ℝ^(2)) @forall(v∈ℝ^(3))"));
    }
}
