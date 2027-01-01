//! 宣言の無い大文字を、行列と読む行・行列の値の関数 $X(t)=e^{tA}$ の行。
//!
//! $\operatorname{tr}(AB)=\operatorname{tr}A\operatorname{tr}B$・$\det(A+B)=\det A+\det B$・$(AB)^{\mathsf T}=A^{\mathsf T}B^{\mathsf T}$ は、A・B を数と読むと
//! 「真」になってしまう。行列にしか書かない記号（tr・det・rank・adj・転置・単位行列 I）があるか、一覧に行列の行があれば、
//! 大きさを決めない正方行列の文（一覧の行列と掛けるなら、その大きさ）として、頭に ∀ を付けて [`crate::judge::words`] に渡す。
//!
//! 同じ文字が左右の両方にある等式（公式の形）だけ。$AX=B$ のように、行列を求める式には付けない

use std::cell::RefCell;

use crate::eval::Params;
use crate::generic::{left_name, Scan};
use crate::parser::{Rel, Tok};

thread_local! {
    /// 頭に ∀ を付けた行と、行列と読んだ文字
    static READ: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
    /// 行の文でなく、ほかの文の一部（写像を決める条件など）を読んでいるか
    static INSIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 写像を決める条件 $B=v(A)\iff AB=I\land BA=I$ の右側のように、大文字の意味がもう決まっている文を読む
pub(crate) fn settled_letters<T>(run: impl FnOnce() -> T) -> T {
    let before = INSIDE.replace(true);
    let out = run();
    INSIDE.set(before);
    out
}

/// 行列と読んだ行なら、断りの文
pub(crate) fn note(source: &str) -> Option<String> {
    READ.with(|r| r.borrow().as_ref().filter(|r| r.0 == source.trim()).map(|r| r.1.clone()))
}

/// 行列の定義の行 `A=⟦…⟧` の名前と大きさ
fn matrix(line: &str) -> Option<(String, usize, usize)> {
    let name = left_name(line)?;
    let inner = line.split_once('=')?.1.trim().strip_prefix('⟦')?.strip_suffix('⟧')?;
    if inner.contains('⟦') {
        return None;
    }
    let mut depth = 0i32;
    let (mut rows, mut cols) = (1, 1);
    for c in inner.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ';' if depth == 0 => rows += 1,
            ',' if depth == 0 && rows == 1 => cols += 1,
            _ => {}
        }
    }
    Some((name, rows, cols))
}

fn capital(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase())
}

/// 宣言の無い大文字の行
pub(super) fn open(lines: &[&str], rows: &mut [String], params: &Params) {
    READ.with(|r| r.take());
    if INSIDE.get() {
        return;
    }
    for row in rows.iter_mut() {
        if let Some((text, names)) = stated(lines, row.trim(), params) {
            READ.with(|r| *r.borrow_mut() = Some((text.clone(), names)));
            *row = text;
        }
    }
}

fn stated(lines: &[&str], own: &str, params: &Params) -> Option<(String, String)> {
    if own.contains(['∈', '∣', '⦃', '∪', '∩', '⟦', '∀', '∃', '⊗', '†', '∼', '⇔']) || ["@forall", "@exists", "@unique", "@int", "@sum", "@prod", "@prob"].iter().any(|w| own.contains(w)) || !own.contains('=') || own.contains(',') && !own.contains("@lim") && !own.contains("@at") && !own.contains("@diff") {
        return None;
    }
    let s = Scan::new(own)?;
    if s.outside(|t| matches!(t, Tok::Rel(r) if *r != Rel::Eq)) {
        return None;
    }
    let others = || lines.iter().filter(|l| l.trim() != own);
    let settled = |n: &str| params.contains_key(n) || others().any(|l| left_name(l).as_deref() == Some(n));
    // 逆行列の転置 A^{-T} の T も
    let minus = |k: usize| k >= 3 && s.tok(k) == Some(&Tok::Var("T".into())) && s.tok(k - 1) == Some(&Tok::Minus) && s.tok(k - 2) == Some(&Tok::LParen) && s.tok(k - 3) == Some(&Tok::Caret);
    let turned = |k: usize| minus(k) || k >= 2 && s.tok(k) == Some(&Tok::Var("T".into())) && s.tok(k - 1) == Some(&Tok::LParen) && s.tok(k - 2) == Some(&Tok::Caret) && s.tok(k + 1) == Some(&Tok::RParen);
    let mut free: Vec<String> = Vec::new();
    let mut known: Vec<String> = Vec::new();
    let mut unit = false;
    let mut transposed = false;
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if turned(k) && !settled("T") {
            transposed = true;
            continue;
        }
        if !capital(v) {
            continue;
        }
        if settled(v) {
            if !known.contains(v) {
                known.push(v.clone());
            }
            continue;
        }
        if matches!(v.as_str(), "I" | "O") {
            unit |= v == "I";
            continue;
        }
        // 行列の関数 f(X)=\det X の値がある式は、その微分・値の道
        if k >= 2 && s.tok(k - 1) == Some(&Tok::LParen) && matches!(s.tok(k - 2), Some(Tok::Var(f)) if others().any(|l| l.trim_start().starts_with(&format!("{f}(")))) {
            return None;
        }
        // f(x) の形の関数・確率 P(A)・添字の付いた名前・プライム
        if matches!(s.tok(k + 1), Some(Tok::Prime | Tok::Sub)) || matches!(v.as_str(), "E" | "P" | "V" | "D" | "W") && s.tok(k + 1) == Some(&Tok::LParen) {
            return None;
        }
        if !free.contains(v) {
            free.push(v.clone());
        }
    }
    // 上の行を条件にする行は、textbook/matrix_rules.rs
    if free.is_empty() || free.len() > 4 || crate::textbook::matrix_rules::takes(lines, own, params) {
        return None;
    }
    // 条件として読めない行が、同じ文字を使っている（textbook/matrix_rules.rs が読まなかった）
    let plain = |l: &str| crate::textbook::matrix_rules::premises::said(l).is_some_and(|s| s.rows.is_empty() && s.definite.is_empty());
    let condition = |l: &str| left_name(l).is_none() && l.contains(['=', '≠', '<', '>', '≤', '≥', '∈', 'は', '≻']) && !l.contains(['⟦', '@']) && !plain(l);
    let unread = others().find(|l| condition(l) && free.iter().any(|n| crate::generic::uses(l, n)));
    // 仮定の行 QᵀQ = I・Sᵀ = S と、その下の行（`views/expansion/isotropy.rs`）
    if lines.iter().copied().chain([own]).any(|l| free.iter().any(|n| super::assumes(l, n))) {
        return None;
    }
    // 仮定の行 N² = 0・A³ = I の下の行も
    let given = |l: &str| l.split_once('=').is_some_and(|(a, b)| matches!(b.trim(), "0" | "O" | "I" | "-I") && free.iter().any(|n| crate::generic::uses(a, n)));
    if others().any(|l| given(l)) {
        return None;
    }
    // 微分だけの項 dU/dt = A(t)U・関数の形 U(t) の U は、求める関数か、ほかの行の解
    let sought = |n: &String| {
        s.uses(n).any(|k| {
            let slope = k > 0 && s.tok(k - 1) == Some(&Tok::RParen) && (0..k).any(|i| matches!(s.tok(i), Some(Tok::Op(o)) if o == "diff") && s.close(i + 1) == Some(k - 1));
            let called = s.tok(k + 1) == Some(&Tok::LParen) && matches!(s.tok(k + 2), Some(Tok::Var(v)) if matches!(v.as_str(), "t" | "s" | "x")) && s.tok(k + 3) == Some(&Tok::RParen);
            slope || called
        })
    };
    if free.iter().any(sought) {
        return None;
    }
    // A,B∈ℝ と宣言した文字は、数
    if free.iter().any(|n| others().any(|l| crate::declare::mentions(l, n))) {
        return None;
    }
    // 自分の行が決める名前
    if left_name(own).is_some_and(|n| !settled(&n)) {
        return None;
    }
    let matrices: Vec<(String, usize, usize)> = others().filter_map(|l| matrix(l)).collect();
    let used: Vec<&(String, usize, usize)> = matrices.iter().filter(|m| known.contains(&m.0)).collect();
    let words = ["@tr", "@det", "@rank", "{adj}"].iter().any(|w| own.contains(w));
    let listed = !used.is_empty() || free.len() >= 2 && !matrices.is_empty();
    if !(words || transposed || unit || listed) || known.iter().any(|n| !used.iter().any(|m| m.0 == *n)) {
        return None;
    }
    // どの文字も、左右の両方（⇒ のある文では 2 か所）にある公式の形
    let sides: Vec<Vec<usize>> = {
        let cut = |f: &dyn Fn(&Tok) -> bool| (0..s.len_tokens()).filter(|k| s.around(*k).is_empty() && s.tok(*k).is_some_and(f)).collect::<Vec<_>>();
        let arrows = cut(&|t| *t == Tok::Sym('⇒'));
        vec![if arrows.is_empty() { cut(&|t| *t == Tok::Rel(Rel::Eq)) } else { arrows }]
    };
    let cut = *sides[0].first()?;
    let shared = free.iter().all(|n| s.uses(n).any(|k| k < cut) && s.uses(n).any(|k| k > cut));
    // 値のある A との AB−BA=O も、AB=BA と同じ文
    let beside = |a: &str, b: &str| (1..s.len_tokens()).any(|k| matches!((s.tok(k - 1), s.tok(k)), (Some(Tok::Var(x)), Some(Tok::Var(y))) if x == a && y == b) && !matches!(s.tok(k + 1), Some(Tok::Var(_))) && !(k >= 2 && matches!(s.tok(k - 2), Some(Tok::Var(_)))));
    let shared = shared || free.iter().all(|n| known.iter().any(|m| beside(m, n) && beside(n, m)));
    let size = match used.first() {
        Some((_, r, c)) if r == c && *r >= 2 && used.iter().all(|m| (m.1, m.2) == (*r, *c)) => r.to_string(),
        Some(_) => return None,
        None => ["n", "m", "N"].into_iter().find(|n| !settled(n) || !generic_free(&s, n))?.to_string(),
    };
    let space = if size.len() == 1 && size.chars().all(|c| c.is_ascii_digit()) { format!("M_{size}(ℝ)") } else { format!("M_({size})(ℝ)") };
    let heads: String = free.iter().map(|n| format!("@forall({n}∈{space}) ")).collect();
    let proved = || always(own, &free, &size, params);
    if !shared && !(words && used.is_empty() && proved()) {
        return None;
    }
    // 数と読んだ答えも、条件を見ない反例も出さない
    if unread.is_some() && !proved() {
        let text = crate::derivatives::answer(crate::derivatives::Answer { kind: "真か偽か、この方法では決められません".into(), latex: String::new() });
        crate::derivatives::ahead::note(&text, vec!["上の行に、行列の条件として読めないものがあります".into()]);
        return Some((text, String::new()));
    }
    Some((format!("{heads}{own}"), format!("{} は、{size} 次の正方行列と読みました（積の順を保って計算します）", free.join("・"))))
}

fn generic_free(s: &Scan, n: &str) -> bool {
    s.uses(n).next().is_some()
}

/// 片側だけに文字のある $\operatorname{tr}(AB-BA)=0$ は、どの行列でも成り立つと示せるときだけ
fn always(own: &str, free: &[String], size: &str, params: &Params) -> bool {
    let Ok(f) = crate::parser::parse_formula(own, &crate::expand::names()) else { return false };
    crate::judge::words::always(&f, free, size, params)
}

// ---------------------------------------------------------------------------
// 行列の値の関数
// ---------------------------------------------------------------------------

/// 行列の値の関数の行 `X(t)=e^(tA)`: 名前・文字・右辺
pub(crate) fn curve(line: &str) -> Option<(String, String, String)> {
    let s = Scan::new(line)?;
    let (Some(Tok::Var(x)), Some(Tok::LParen), Some(Tok::Var(t)), Some(Tok::RParen), Some(Tok::Rel(Rel::Eq))) = (s.tok(0), s.tok(1), s.tok(2), s.tok(3), s.tok(4)) else { return None };
    Some((x.clone(), t.clone(), s.from(5)))
}

/// 文の中の $X(t)$・$X'(t)$・$X'$・$X(0)$ を、右辺の式に
pub(crate) fn applied(text: &str, (x, t, body): &(String, String, String)) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses(x).collect::<Vec<_>>() {
        if s.start(k) < from {
            continue;
        }
        let next = s.after_primes(k);
        let primes = next - k - 1;
        let (arg, end) = if s.tok(next) == Some(&Tok::LParen) {
            let c = s.close(next)?;
            (s.chars(s.end(next), s.start(c)).trim().to_string(), s.end(c))
        } else {
            (t.clone(), s.end(next - 1))
        };
        let piece = match primes {
            0 if arg == *t => format!("({body})"),
            0 => format!("({})", super::replaced(body, t, &format!("({arg})"))?),
            _ => {
                let d = if primes == 1 { format!("@diff({t}) ({body})") } else { format!("@diff({t},{primes}) ({body})") };
                if arg == *t { format!("({d})") } else { format!("@at({d},{t},{arg})") }
            }
        };
        out += &s.chars(from, s.start(k));
        out += &piece;
        from = end;
    }
    Some(out + &s.chars(from, s.len()))
}

/// 直交群を動く量化 `@exists(Q∈O) (2) 文`・`{SO}(3)` を、行列の全体と条件 $Q^{\mathsf T}Q=I$ に
pub(super) fn groups(line: &str, settled: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut now = line.to_string();
    let mut changed = false;
    'again: loop {
        for (q, link) in [("@exists(", "∧"), ("@forall(", "⇒")] {
            for (group, special) in [("∈O) (", false), ("∈SO) (", true), ("∈{SO}) (", true), ("∈O(", false), ("∈SO(", true), ("∈{SO}(", true)] {
                if settled(if special { "SO" } else { "O" }) {
                    continue;
                }
                for (at, _) in now.match_indices(q) {
                    let rest = &now[at + q.len()..];
                    let Some((n, after)) = rest.split_once(group).filter(|(n, _)| capital(n.trim())) else { continue };
                    let Some((size, body)) = after.split_once(')').filter(|(s, _)| s.len() == 1 && s.chars().all(|c| c.is_ascii_digit())) else { continue };
                    let body = if group.ends_with(") (") { body } else { body.strip_prefix(')').unwrap_or(body) };
                    let body = body.trim_start().trim_start_matches([',', ':']);
                    // 量化の中身は、囲む括弧の終わりまで
                    let mut depth = 0i32;
                    let end = body.char_indices().find(|(_, c)| {
                        depth += i32::from(matches!(c, '(' | '⦃' | '⟦')) - i32::from(matches!(c, ')' | '⦄' | '⟧'));
                        depth < 0
                    }).map_or(body.len(), |x| x.0);
                    let n = n.trim();
                    let condition = if special { format!("{n}^(T){n}=I∧@det({n})=1") } else { format!("{n}^(T){n}=I") };
                    now = format!("{}{q}{n}∈M_{size}(ℝ)) (({condition}){link}({})){}", &now[..at], body[..end].trim(), &body[end..]);
                    changed = true;
                    continue 'again;
                }
            }
        }
        return changed.then_some(now);
    }
}
