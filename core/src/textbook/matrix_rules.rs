//! 値を決めていない正方行列の文を、上の行の等式の下で決める。計算は [`crate::judge::words`]（積の順を保った語の計算。どの大きさでも通用する）。
//!
//! | 上の行 | この行 |
//! |---|---|
//! | $A^2=A$ | $(E-A)^2=E-A$・$\operatorname{rank}A=\operatorname{tr}A$ |
//! | $P^{-1}AP=D$ | $A^n=PD^nP^{-1}$・$\det A=\det D$ |
//! | $A\vec v=\lambda\vec v$（$Av=\lambda v$） | $A^n\vec v=\lambda^n\vec v$ |
//! | $A^\top=A,\ A\vec u=\lambda\vec u,\ A\vec v=\mu\vec v,\ \lambda\ne\mu$ | $\vec u\cdot\vec v=0$ |
//! | $P=A(A^\top A)^{-1}A^\top$ | $P^2=P$（A は縦長でもよい） |
//! | （なし） | $A+B=AB\Rightarrow AB=BA$・$\operatorname{rank}(AB)\le\min(\operatorname{rank}A,\operatorname{rank}B)$ |
//!
//! - 読むのは、行列にしか書かない形（転置・単位行列 $I$・$E$・零行列 $O$・$\det$・$\operatorname{rank}$・$AB$ と $BA$・$P^{-1}AP$・行列とベクトルの積）のある文だけ
//! - 単位行列は $I$ でも $E$ でもよい。行列の右に書いた小文字 $Av$ は列ベクトル、ほかの小文字は数
//! - 「文字 = 式」の条件は、先に文字を消す。逆行列・分母のある文は、それが決まるときの文として読む（$\det A\ne0$ などを条件に足す）
//! - 「A は対称行列」「Q は直交行列」・$A\succ0$・$A,B\in M_n(\mathbb R)$ の行も条件にする（[`premises`]）
//! - 文字の番号の $A^n$ は、$A$ と交換する新しい文字に置いて、数学的帰納法で示す。反例は $n=1,2,3$ で探す

pub(crate) mod premises;

use std::cell::RefCell;

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::eval::Params;
use crate::functions::Func;
use crate::generic::Scan;
use crate::judge::words::{told as judged, Letters, Size, Told};
use crate::parser::{parse_formula, BinOp, Chain, Expr, Formula, Rel, Tok};

/// 番号を除いた名前（$P_1$ の字句は P1、$\lambda_2$ は lambda2）
fn head(n: &str) -> &str {
    n.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// 行列の文字: 大文字 1 つ（番号が付いてもよい）と、大文字のギリシャ文字
fn capital(n: &str) -> bool {
    let h = head(n);
    h.len() == 1 && h.starts_with(|c: char| c.is_ascii_uppercase()) && (h.len() == n.len() || !matches!(h, "I" | "E" | "O")) || matches!(h, "Sigma" | "Lambda" | "Gamma" | "Delta" | "Phi" | "Psi" | "Theta" | "Omega")
}

fn arrowed(n: &str) -> bool {
    let h = head(n);
    h.len() == 5 && h.starts_with("vec_") && h.ends_with(|c: char| c.is_ascii_lowercase())
}

fn small(n: &str) -> bool {
    head(n).len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase())
}

/// 小文字のギリシャ文字
fn greek(n: &str) -> bool {
    !capital(n) && crate::parser::is_greek_letter(head(n))
}

/// 行の中の、行列の右にあるベクトルの小文字と、行列にしか書かない形があるか
struct Look {
    vectors: Vec<String>,
    capitals: Vec<String>,
    /// 隣り合う大文字の組
    pairs: Vec<(String, String)>,
    sign: bool,
    /// I・E・O が、$E-A$・$=E$ のように 1 つの項として書いてあるか、$IR$・$EF$ のように大文字と並んでいるか
    unit: bool,
    fused: bool,
}

fn look(s: &Scan) -> Option<Look> {
    let var = |k: usize| match s.tok(k) {
        Some(Tok::Var(v)) => Some(v.as_str()),
        _ => None,
    };
    let turned = |k: usize| k >= 2 && var(k) == Some("T") && s.tok(k - 1) == Some(&Tok::LParen) && s.tok(k - 2) == Some(&Tok::Caret) && s.tok(k + 1) == Some(&Tok::RParen);
    let mut out = Look { vectors: Vec::new(), capitals: Vec::new(), pairs: Vec::new(), sign: false, unit: false, fused: false };
    // 字句 k から始まる因子の、べきも入れた終わり
    let past = |k: usize| -> Option<usize> {
        let end = if s.tok(k) == Some(&Tok::LParen) { s.close(k)? } else { k };
        Some(if s.tok(end + 1) == Some(&Tok::Caret) { if s.tok(end + 2) == Some(&Tok::LParen) { s.close(end + 2)? + 1 } else { end + 3 } } else { end + 1 })
    };
    let inverse = |k: usize| s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::Minus);
    for k in 0..s.len_tokens() {
        match s.tok(k)? {
            Tok::Op(o) => match o.as_str() {
                "det" | "tr" | "rank" => out.sign = true,
                "ker" | "dim" | "norm" => {}
                _ => return None,
            },
            Tok::Func(f) if matches!(f, Func::Sin | Func::Cos | Func::Tan) => return None,
            Tok::Var(_) if turned(k) => out.sign = true,
            Tok::Var(v) if v == "adj" => out.sign = true,
            Tok::Var(v) if capital(v) => {
                if matches!(s.tok(k + 1), Some(Tok::Prime | Tok::Sub)) {
                    return None;
                }
                // 関数・確率・期待値 F(x)・P(A)・E(X)。単位行列の E(…) とは書かない
                if s.tok(k + 1) == Some(&Tok::LParen) {
                    let close = s.close(k + 1)?;
                    let one = close == k + 3;
                    let inner = var(k + 2).unwrap_or("");
                    let listed = (k + 2..close).any(|j| s.tok(j) == Some(&Tok::Comma));
                    if listed || matches!(v.as_str(), "E" | "I" | "O") || one && (small(inner) || greek(inner) || matches!(v.as_str(), "P" | "V" | "F") && capital(inner)) {
                        return None;
                    }
                }
                if matches!(v.as_str(), "I" | "O" | "E") {
                    let beside = |j: usize| var(j).is_some_and(capital) && !turned(j);
                    let alone = !(k > 0 && (beside(k - 1) || s.tok(k - 1) == Some(&Tok::RParen) && (0..k - 1).any(|i| matches!(s.tok(i), Some(Tok::Caret)) && s.close(i + 1) == Some(k - 1))) || beside(k + 1) || s.tok(k + 1) == Some(&Tok::Caret) || var(k + 1).is_some_and(small));
                    out.unit |= alone && v != "O";
                    out.fused |= !alone && v != "O";
                    out.sign |= alone;
                } else if !out.capitals.contains(v) {
                    out.capitals.push(v.clone());
                }
                let next = past(k)?;
                match var(next) {
                    Some(w) if capital(w) && !turned(next) => {
                        out.pairs.push((v.clone(), w.to_string()));
                        // P⁻¹AP・PDP⁻¹
                        let third = past(next)?;
                        out.sign |= var(third) == Some(v.as_str()) && v != w && inverse(k) != inverse(third);
                    }
                    Some(w) if arrowed(w) => {
                        out.sign = true;
                        out.vectors.push(w.to_string());
                    }
                    Some(w) if small(w) && s.tok(next + 1) != Some(&Tok::LParen) => out.vectors.push(w.to_string()),
                    _ => {}
                }
            }
            // (A − λE)v
            Tok::LParen if k == 0 || !matches!(s.tok(k - 1), Some(Tok::Caret | Tok::Func(_) | Tok::Op(_))) => {
                let close = s.close(k)?;
                if (k..close).any(|j| var(j).is_some_and(capital)) {
                    if let Some(w) = var(past(k)?).filter(|w| small(w) || arrowed(w)) {
                        out.vectors.push(w.to_string());
                    }
                }
            }
            Tok::Var(v) if arrowed(v) || small(v) || greek(v) => {
                // xᵀ の x
                if s.tok(k + 1) == Some(&Tok::Caret) && turned(k + 3) {
                    out.vectors.push(v.clone());
                }
                if arrowed(v) {
                    out.vectors.push(v.clone());
                }
            }
            Tok::Var(_) | Tok::Prime | Tok::Sub => return None,
            _ => {}
        }
    }
    Some(out)
}

/// $A\vec x\cdot\vec y$ の点は内積: 項の中の `*` の両側が列ベクトルなら `@dot(…,…)`。$\vec a\perp\vec b$ も
fn dotted(text: &str, vectors: &[String]) -> Option<String> {
    let text = match text.split_once('⟂') {
        Some((l, r)) if !r.contains('⟂') && !text.contains(['⇒', '⇔', '=']) => format!("{}*{}=0", l.trim(), r.trim()),
        Some(_) => return None,
        None => text.to_string(),
    };
    let s = Scan::new(&text)?;
    let edge = |t: &Tok| matches!(t, Tok::Plus | Tok::Minus | Tok::Star | Tok::Rel(_) | Tok::Comma) || matches!(t, Tok::Sym('⇒' | '⇔' | '∧' | '∨' | '≠'));
    for k in (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Star)) {
        let mut from = k;
        while from > 0 {
            let j = from - 1;
            match s.tok(j)? {
                Tok::RParen => from = (0..j).rev().find(|i| s.tok(*i) == Some(&Tok::LParen) && s.close(*i) == Some(j))?,
                Tok::LParen => break,
                t if edge(t) => break,
                _ => from = j,
            }
        }
        let mut to = k + 1;
        while to < s.len_tokens() {
            match s.tok(to)? {
                Tok::LParen => to = s.close(to)? + 1,
                Tok::RParen => break,
                t if edge(t) => break,
                _ => to += 1,
            }
        }
        // 終わりの因子が列ベクトルか（( )の中は、どの項も）
        fn column(s: &Scan, a: usize, b: usize, vectors: &[String]) -> bool {
            if b <= a {
                return false;
            }
            match s.tok(b - 1) {
                Some(Tok::Var(v)) => vectors.contains(v) && (b - 1 == a || !matches!(s.tok(b - 2), Some(Tok::Caret))),
                Some(Tok::RParen) => {
                    let Some(open) = (a..b - 1).rev().find(|i| s.tok(*i) == Some(&Tok::LParen) && s.close(*i) == Some(b - 1)) else { return false };
                    let called = open > 0 && matches!(s.tok(open - 1), Some(Tok::Caret | Tok::Func(_) | Tok::Op(_)));
                    !called && (b - 1..b).chain((open + 1..b - 1).filter(|k| s.around(*k).last() == Some(&open) && matches!(s.tok(*k), Some(Tok::Plus | Tok::Minus)) && *k > open + 1)).all(|e| column(s, open + 1, e, vectors))
                }
                _ => false,
            }
        }
        if column(&s, from, k, vectors) && column(&s, k + 1, to, vectors) {
            let now = format!("{}@dot(({}),({})){}", s.chars(0, s.start(from)), s.chars(s.start(from), s.start(k)).trim(), s.chars(s.end(k), s.end(to - 1)).trim(), s.chars(s.end(to - 1), s.len()));
            return dotted(&now, vectors);
        }
    }
    Some(text)
}

/// 正方行列の $\dim\ker X$ は $n-\operatorname{rank}X$、$\dim\operatorname{Im}X$ は階数
fn dimensions(text: &str, size: &str) -> Option<String> {
    let mut now = text.to_string();
    for (head, from) in [("@dim @ker ", true), ("@dim Im ", false), ("@dim @im ", false)] {
        while let Some(at) = now.find(head) {
            let rest = &now[at + head.len()..];
            let s = Scan::new(rest)?;
            let end = if s.tok(0) == Some(&Tok::LParen) { s.end(s.close(0)?) } else { s.end(0) };
            let of = s.chars(0, end);
            let value = if from { format!("({size}- @rank ({of}))") } else { format!("( @rank ({of}))") };
            now = format!("{}{value}{}", &now[..at], s.chars(end, s.len()));
        }
    }
    (!now.contains("@dim") && !now.contains("@ker")).then_some(now)
}

/// 読んだ文
pub(crate) struct Case {
    given: Vec<Formula>,
    goal: Formula,
    letters: Letters,
    size: String,
    /// 条件にした上の行の数
    rows: usize,
    /// $AE=EA$ のように、E が単位行列とは書き方から分からない文か
    alone: bool,
    /// 単位行列を E と書いた文・零行列 O の文か
    identity: bool,
    /// 宣言した行列の大きさ
    fixed: Option<usize>,
    /// 正定値の行列と、$L^\top L$ の L
    roots: Vec<(String, String)>,
    /// 読めない条件の行があるか
    unread: bool,
    /// 偽と言ってよいか（結論の文字が、条件か結論の両辺にある）
    both: bool,
    /// 反例を探さずに、示すことだけをするか
    only: bool,
    /// どの辺にも行列の文字があり、2 つ以上の行列の、行列式・跡・階数の等式か（$\operatorname{rank}(ST)=\operatorname{rank}T$）
    shared: bool,
}

const ANY: [char; 27] = ['⦃', '⟦', '[', ';', '∈', '∉', '…', '\'', 'ʹ', '∪', '∩', '∅', '⊂', '⊆', '∣', '⊗', '†', '∼', '⊕', '∀', '∃', '∥', '∘', '⊙', '∇', '∂', '|'];

fn plain(row: &str) -> bool {
    !row.contains(ANY) && !["@forall", "@exists", "@unique", "@int", "@sum", "@prod", "@prob", "@lim", "@diff", "@at", "@derived"].iter().any(|w| row.contains(w))
}

/// 大文字の付いた行を、正方行列の文として読む
pub(crate) fn case(lines: &[&str], own: &str, params: &Params) -> Option<Case> {
    let named = |l: &str| ["I", "E", "O"].iter().fold(super::vector_rules::numbered_arrows(l.trim()), |t, u| t.replace(&format!("{u}_(n)"), u).replace(&format!("{u}_n"), u));
    // 言葉と宣言の行は、等式の条件に
    let mut definite: Vec<(String, bool)> = Vec::new();
    let mut sizes: Vec<String> = Vec::new();
    let mut words = 0;
    let unit = lines.iter().copied().chain([own]).any(|l| crate::generic::uses(l, "I"));
    let mut normal: Vec<String> = Vec::new();
    for l in lines {
        match premises::said(l) {
            Some(s) if l.trim() != own.trim() => {
                words += usize::from(!l.contains('∈') || !s.rows.is_empty());
                definite.extend(s.definite);
                sizes.extend(s.sizes);
                // 単位行列の字は、書いてある行に合わせる
                // 聞いている文と同じ条件（SO(3) の det Q=1）も、上の行として残るように括弧に入れる
                normal.extend(s.rows.into_iter().map(|r| format!("({})", if unit { r } else { r.replace('I', "E") })));
            }
            _ => normal.push(named(l)),
        }
    }
    sizes.dedup();
    if sizes.len() > 1 {
        return None;
    }
    let lines: Vec<&str> = normal.iter().map(String::as_str).collect();
    let lines = &lines[..];
    let own = named(own);
    let own = own.as_str();
    // 半正定値の比べ方 M≽O は、宣言を補う道（matrix_letters/undeclared.rs）が読む
    if !plain(own) || own.contains(['≽', '≻', '≼', '≺']) || !own.contains(['=', '<', '>', '≤', '≥', '≠', '⟂']) {
        return None;
    }
    let spelled = if own.contains("@dim") { dimensions(own, "n")? } else { own.to_string() };
    let mine = look(&Scan::new(&spelled)?)?;
    // 関数を決める行 p(λ)=… の p
    let function = |n: &str| lines.iter().filter(|l| l.trim() != own).any(|l| {
        let t: String = l.chars().filter(|c| !matches!(c, ' ' | '{' | '}')).collect();
        // f(X)=X² の f
        if (small(n) || greek(n)) && t.strip_prefix(n).filter(|r| r.starts_with('(')).is_some_and(|r| crate::views::set_of_sets::matching(r).is_some_and(|k| r[k + 1..].starts_with('='))) {
            return true;
        }
        t.strip_prefix(&format!("{n}(")).and_then(|r| r.split_once(")=")).is_some_and(|(a, _)| small(a) || greek(a))
    });
    let end = lines.iter().position(|l| l.trim() == own).unwrap_or(lines.len());
    let above: Vec<(&str, Look)> = lines[..end].iter().map(|l| l.trim()).filter(|l| *l != own && plain(l) && l.contains(['=', '<', '>', '≤', '≥', '≠', '⟂'])).filter_map(|l| Some((l, look(&Scan::new(l)?)?))).collect();
    // 文字でつながる行
    let free = |text: &str| -> Option<Vec<String>> {
        let s = Scan::new(text)?;
        let named = s.uses("T").any(|k| !(k >= 2 && s.tok(k - 1) == Some(&Tok::LParen) && s.tok(k - 2) == Some(&Tok::Caret) && s.tok(k + 1) == Some(&Tok::RParen)));
        Some(s.names().into_iter().filter(|n| !matches!(n.as_str(), "I" | "E" | "O" | "adj") && (n != "T" || named)).collect())
    };
    let mut letters = free(own)?;
    let mut used = vec![false; above.len()];
    while let Some(k) = (0..above.len()).find(|&k| !used[k] && free(above[k].0).is_some_and(|v| v.iter().any(|n| letters.contains(n)))) {
        used[k] = true;
        letters.extend(free(above[k].0)?);
    }
    letters.sort();
    letters.dedup();
    let given: Vec<&(&str, Look)> = above.iter().zip(&used).filter(|(_, u)| **u).map(|(r, _)| r).collect();
    if letters.len() > 9 || given.len() > 8 || letters.iter().any(|n| function(n)) {
        return None;
    }
    // 単位行列 E・I、零行列 O を自分で決めてあれば、読まない。文字の値が決まっていても
    let settled = |n: &str| params.contains_key(n) || lines.iter().any(|l| l.trim() != own && !given.iter().any(|g| g.0 == l.trim()) && (crate::generic::left_name(l).as_deref() == Some(n) || l.contains('∈') && crate::generic::uses(l, n)));
    // 番号の付いた $A_{12}$ は、A を決めた行があれば、その成分
    let entry = |n: &String| head(n).len() < n.len() && (lines.iter().any(|l| l.trim_start().starts_with(&format!("{}_(", head(n)))) || settled(head(n)) || lines.iter().any(|l| crate::generic::left_name(l).as_deref() == Some(head(n))));
    if letters.iter().any(entry) {
        return None;
    }
    if letters.iter().map(String::as_str).chain(["I", "E", "O", "T"]).any(settled) {
        return None;
    }
    // 線形写像 T:U→V の T は、写像
    if letters.iter().any(|n| n == "T") && lines.iter().any(|l| l.trim() != own && (l.contains("@spacemap(") || l.contains('→') || l.contains("@arrow")) && l.contains('T')) {
        return None;
    }
    // 条件の無い Sᵀ=S・QᵀQ=I は、S を決める条件の行
    if given.is_empty() && mine.capitals.len() == 1 && crate::matrix_letters::assumes(own, &mine.capitals[0]) {
        return None;
    }
    let all = || given.iter().map(|g| &g.1).chain([&mine]);
    let mut matrices: Vec<String> = all().flat_map(|l| l.capitals.clone()).collect();
    matrices.sort();
    matrices.dedup();
    definite.retain(|d| matrices.contains(&d.0));
    let pairs: Vec<&(String, String)> = all().flat_map(|l| &l.pairs).collect();
    let swapped = words > 0 || !sizes.is_empty() || pairs.iter().any(|(a, b)| a != b && pairs.iter().any(|(c, d)| a == d && b == c));
    // A² = A・A² = 3A（両辺が同じ文字のべき）の下の Aⁿ = A
    let powers = mine.capitals.len() == 1 && !given.is_empty() && all().all(|l| l.capitals == mine.capitals) && given.iter().any(|g| {
        let n = &mine.capitals[0];
        g.0.contains(&format!("{n}^(")) && crate::views::set_of_sets::split(g.0, |c| c == '=').iter().all(|t| crate::generic::uses(t, n))
    });
    // A² = A ⇒ A³ = A（1 つの大文字のべきだけの文）
    let powers = powers || mine.capitals.len() == 1 && letters.len() == 1 && given.is_empty() && own.contains('⇒') && own.contains(&format!("{}^(", mine.capitals[0])) && crate::views::set_of_sets::split(own, |c| "=⇒∧".contains(c)).iter().all(|t| crate::generic::uses(t, &mine.capitals[0]));
    // Av = λv・Ax = b の形
    let eigen = given.iter().map(|g| g.0).chain([own]).any(|t| {
        let sides = crate::views::set_of_sets::split(t, |c| c == '=');
        let [l, r] = sides.as_slice() else { return false };
        let ends = |t: &str| t.trim().chars().last().filter(char::is_ascii_lowercase);
        if l.starts_with(|c: char| c.is_ascii_uppercase()) && ends(l).is_some_and(|c| "xyzuvw".contains(c)) && (r.trim() == "0" || r.trim().len() == 1 && ends(r).is_some()) && all().any(|k| k.vectors.iter().any(|v| v.len() == 1)) {
            return true;
        }
        ends(l).is_some() && ends(l) == ends(r) && all().any(|k| k.vectors.iter().any(|v| v.len() == 1 && v.chars().next() == ends(l))) && l.contains(char::is_uppercase) != r.contains(char::is_uppercase)
    });
    // A + B = AB ⇒ A = B のような、大文字だけの文（V = IR のように文字を決める行を除く）
    let bare = (!pairs.is_empty() || own.contains("^(") || given.iter().any(|g| g.0.contains("^("))) && letters.iter().all(|n| capital(n)) && matrices.len() > 1 && (!given.is_empty() || own.contains('⇒')) && given.iter().map(|g| g.0).chain(own.split('⇒').next().filter(|t| t.len() < own.len())).any(|t| {
        let sides = crate::views::set_of_sets::split(t, |c| c == '=');
        sides.len() == 2 && sides[0].trim().len() > 1
    }) && !given.iter().any(|g| g.0.contains('I'));
    // 片側だけが数の A + B = 3 は、数の文字
    let number = |row: &str| {
        let sides = crate::views::set_of_sets::split(row, |c| "=≠<>≤≥⇒⇔∧∨".contains(c));
        !row.contains(['@', '^']) && sides.iter().any(|t| t.trim().parse::<f64>().is_ok_and(|v| v != 0.0))
    };
    // $V=IR$ の I は数の文字
    let units = all().any(|l| l.unit);
    // $AE=EA$・$AE=A$ の E は、どの A でも成り立つときだけ単位行列と読む（[`told`]）。$\operatorname{tr}(EF)$ の E は行列の文字
    let alone = all().any(|l| l.fused) && !units;
    if alone && !(given.is_empty() && matrices.len() == 1 && matrices[0] != "F" && crate::generic::uses(own, "E") && !own.contains('@')) {
        return None;
    }
    // e^A=e^B ⇒ A=B の大文字は、行列（数は小文字で書く）
    let exponential = own.contains(['⇒', '⇔']) && letters.iter().all(|n| capital(n)) && given.iter().map(|g| g.0).chain([own]).any(|t| matrices.iter().any(|n| t.contains(&format!("e^({n})")) || t.contains(&format!("exp ({n})"))));
    if !(swapped || powers || eigen || bare || alone || exponential || all().any(|l| l.sign)) || given.iter().any(|g| number(g.0) && g.1.vectors.is_empty() && !g.1.capitals.is_empty()) {
        return None;
    }
    if matrices.is_empty() && !units && !own.contains("^(T)") && !own.contains("e^(O)") {
        return None;
    }
    // E しか行列の印が無く、I もあるなら、E は行列の名前
    let has = |n: &str| given.iter().map(|g| g.0).chain([own]).any(|t| crate::generic::uses(t, n));
    if has("I") && has("E") {
        matrices.push("E".into());
    }
    let mut vectors: Vec<String> = all().flat_map(|l| l.vectors.clone()).collect();
    // Ax = b の b
    for t in given.iter().map(|g| g.0).chain([own]) {
        let sides = crate::views::set_of_sets::split(t, |c| "=≠⇒⇔∧∨".contains(c));
        let of = |t: &str| Scan::new(t).is_some_and(|s| matches!(s.tok(s.len_tokens() - 1), Some(Tok::Var(v)) if vectors.contains(v)) && look(&s).is_some_and(|l| !l.capitals.is_empty()) && !t.contains("^(T)"));
        if sides.iter().any(|t| of(t)) {
            let lone: Vec<String> = sides.iter().map(|t| t.trim()).filter(|t| small(t)).map(String::from).collect();
            vectors.extend(lone);
        }
    }
    vectors.sort();
    vectors.dedup();
    if vectors.iter().any(|v| matches!(v.as_str(), "n" | "m" | "k" | "i" | "j" | "e" | "t" | "s")) {
        return None;
    }
    let numbers: Vec<String> = letters.iter().filter(|n| !matrices.contains(n) && !vectors.contains(n)).cloned().collect();
    if !numbers.iter().all(|n| small(n) || greek(n)) {
        return None;
    }
    let size = ["n", "N", "m", "K"].into_iter().find(|n| !settled(n) && !matrices.iter().any(|m| m == n) && !given.iter().map(|g| g.0).chain([own]).any(|t| index(t, n)))?.to_string();
    let parse = |t: &str| -> Option<Formula> {
        let text = dimensions(&dotted(t, &vectors)?, &size)?;
        Some(bounds(&parse_formula(&text, &[]).ok()?))
    };
    // E=K+U のように、E・I を決める行があれば、単位行列ではない。初めて出る文字を決める行 K=E-U も読まない
    let defines = |t: &str| t.split_once('=').map(|(l, _)| l.trim().trim_matches(['{', '}']).to_string()).filter(|n| capital(n) || small(n) || arrowed(n));
    if given.iter().map(|g| g.0).chain([own]).filter_map(defines).any(|n| matches!(n.as_str(), "E" | "I" | "O")) {
        return None;
    }
    if !own.contains(['⇒', '⇔']) && defines(own).is_some_and(|n| !given.iter().any(|g| free(g.0).is_some_and(|v| v.contains(&n)))) {
        return None;
    }
    // 結論の文字が、条件にあるか、どの等式でも両辺にある
    let known: Vec<String> = given.iter().filter_map(|g| free(g.0)).flatten().chain(definite.iter().map(|d| d.0.clone())).collect();
    let goal = own.rsplit(['⇒', '⇔']).next().unwrap_or(own);
    let before: Vec<String> = if goal.len() == own.len() { Vec::new() } else { free(&own[..own.len() - goal.len()].trim_end_matches(['⇒', '⇔'])).unwrap_or_default() };
    let sides: Vec<Vec<String>> = crate::views::set_of_sets::split(goal, |c| "=≠<>≤≥".contains(c)).iter().filter(|t| !t.is_empty()).map(|t| free(t)).collect::<Option<_>>()?;
    let both = goal.contains("@dim") || free(goal)?.iter().filter(|n| **n != size && !given.iter().map(|g| g.0).chain([own]).any(|t| index(t, n))).all(|n| known.contains(n) || before.contains(n) || sides.iter().all(|s| s.contains(n)));
    let shared = goal.len() == own.len() && goal.contains('=') && letters.iter().all(|n| capital(n)) && letters.len() > 1 && ["@det", "@tr", "@rank"].iter().any(|w| own.contains(w)) && sides.len() == 2 && sides[0].iter().any(|n| sides[1].contains(n));
    // 正定値の A は LᵀL
    let roots: Vec<(String, String)> = definite.iter().zip(["L", "M", "G", "K"].iter().filter(|n| !matrices.iter().any(|m| m == *n))).map(|(d, n)| (d.0.clone(), n.to_string())).collect();
    if roots.len() < definite.len() {
        return None;
    }
    let parse = |t: &str| -> Option<Formula> {
        let f = parse(t)?;
        Some(crate::logic::substitute(&f, &|n| roots.iter().find(|r| r.0 == n).map(|(_, l)| {
            let l = Expr::Var(l.clone());
            mul(bin(BinOp::Pow, l.clone(), Expr::Var("T".into())), l)
        })))
    };
    matrices.retain(|m| !roots.iter().any(|r| r.0 == *m));
    matrices.extend(roots.iter().map(|r| r.1.clone()));
    let goal = parse(own)?;
    let mut given: Vec<Formula> = given.iter().map(|g| parse(g.0)).collect::<Option<_>>()?;
    given.extend(definite.iter().zip(&roots).filter(|(d, _)| d.1).map(|(_, r)| Formula::Ne(Expr::Op { op: "det".into(), args: vec![Expr::Var(r.1.clone())] }, Expr::Num(0.0))));
    let rows = given.len() + usize::from(!definite.is_empty() && definite.iter().all(|d| !d.1));
    let fixed = sizes.first().and_then(|s| s.parse::<usize>().ok());
    if fixed.is_some_and(|n| n > 4 || n == 0) {
        return None;
    }
    // 条件として読めない行が、同じ文字を使っていれば、偽とは言わない（$\vec e_1$ は、標準の基底と読む段が条件の行を書き直していることがある）
    let unread = vectors.iter().any(|v| v.starts_with("vec_e") && v.len() > 5) || lines[..end].iter().any(|l| *l != own && !above.iter().any(|a| a.0 == *l) && letters.iter().any(|n| crate::generic::uses(l, n)));
    // 条件の無い文でも、単位行列を E と書いた文はこの段が読む（ほかの段は、E をふつうの行列の文字と読む）
    let identity = alone || exponential || powers || (units && has("E") || has("O")) && !has("I");
    Some(Case { alone, identity, fixed, roots, unread, given, goal, letters: Letters { matrices, vectors, numbers: numbers.into_iter().filter(|n| *n != size).collect(), tall: Vec::new() }, size, rows, both, only: false, shared })
}

/// 行列にしか書かない形のある文か（数の文字の段 [`super::vector_rules`] が読まないように）
pub(crate) fn signed(own: &str, lines: &[String]) -> bool {
    let all: Vec<Look> = lines.iter().map(String::as_str).chain([own]).filter(|l| plain(l)).filter_map(|l| look(&Scan::new(l)?)).collect();
    let pairs: Vec<&(String, String)> = all.iter().flat_map(|l| &l.pairs).collect();
    let defines = |l: &String| l.split_once('=').is_some_and(|(l, _)| matches!(l.trim(), "E" | "I"));
    all.iter().any(|l| l.sign) && !lines.iter().any(defines) || pairs.iter().any(|(a, b)| a != b && pairs.iter().any(|(c, d)| a == d && b == c))
}

/// n が、行列のべきの番号に出るか
fn index(text: &str, n: &str) -> bool {
    let Some(s) = Scan::new(text) else { return false };
    (0..s.len_tokens()).any(|k| {
        let base = k > 0 && s.tok(k) == Some(&Tok::Caret) && match s.tok(k - 1) {
            Some(Tok::Var(v)) => capital(v),
            Some(Tok::RParen) => (0..k - 1).rev().find(|i| s.tok(*i) == Some(&Tok::LParen) && s.close(*i) == Some(k - 1)).is_some_and(|i| (i == 0 || !matches!(s.tok(i - 1), Some(Tok::Op(_)))) && !matches!(s.tok(i + 1), Some(Tok::Op(_))) && (i..k).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if capital(v)))),
            _ => false,
        };
        base && s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1).is_some_and(|c| (k + 1..c).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if v == n)))
    })
}

/// 最大・最小との比べ方を、「かつ」「または」に
fn bounds(f: &Formula) -> Formula {
    let chain = |a: &Expr, r: Rel, b: &Expr| Formula::Chain(Chain { exprs: vec![a.clone(), b.clone()], rels: vec![r], pos: vec![0, 0] });
    match f {
        Formula::Chain(Chain { exprs, rels, .. }) => {
            if let ([a, b], [r]) = (exprs.as_slice(), rels.as_slice()) {
                let back = match r {
                    Rel::Lt => Rel::Gt,
                    Rel::Le => Rel::Ge,
                    Rel::Gt => Rel::Lt,
                    Rel::Ge => Rel::Le,
                    Rel::Eq => Rel::Eq,
                };
                for (x, r, y) in [(a, *r, b), (b, back, a)] {
                    let Expr::Call(g @ (Func::Min | Func::Max), v) = y else { continue };
                    let least = *g == Func::Min;
                    let each = |r: Rel| v.iter().map(|y| bounds(&chain(x, r, y))).collect::<Vec<_>>();
                    return match r {
                        Rel::Le | Rel::Lt if least => Formula::And(each(r)),
                        Rel::Ge | Rel::Gt if !least => Formula::And(each(r)),
                        Rel::Eq => Formula::And(vec![Formula::And(each(if least { Rel::Le } else { Rel::Ge })), Formula::Or(each(Rel::Eq))]),
                        _ => Formula::Or(each(r)),
                    };
                }
            }
            f.clone()
        }
        Formula::Not(a) => Formula::Not(Box::new(bounds(a))),
        Formula::And(v) => Formula::And(v.iter().map(bounds).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(bounds).collect()),
        Formula::Implies(a, b) => Formula::Implies(Box::new(bounds(a)), Box::new(bounds(b))),
        Formula::Iff(a, b) => Formula::Iff(Box::new(bounds(a)), Box::new(bounds(b))),
        f => f.clone(),
    }
}

/// 宣言の無い大文字の行を、この段が読むか（[`crate::matrix_letters::undeclared`] は、上の行の条件を見ない）
pub(crate) fn takes(lines: &[&str], own: &str, params: &Params) -> bool {
    case(lines, own, params).is_some_and(|c| c.rows > 0 || c.identity || !c.letters.vectors.is_empty())
}

/// 宣言した行列の行に、等式の条件の行もあるとき。答えの文と注
pub(crate) fn under(lines: &[&str], own: &str, params: &Params) -> Option<(String, Vec<String>)> {
    let more = lines.iter().any(|l| l.trim() != own.trim() && !l.contains('∈') && (plain(l) && l.contains(['=', '≠']) && l.contains(|c: char| c.is_ascii_uppercase()) || premises::said(l).is_some()));
    let c = case(lines, own, params).filter(|c| more && c.rows > 0)?;
    let mut notes = Vec::new();
    told(c, params, &mut notes).map(|t| (t, notes))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // 「T は木」「G は連結な平面グラフ」の下の V・E・F は、頂点・辺・面の集合（graph_counts.rs）
    if sheet.lines.iter().filter_map(|l| l.trim().split_once('は')).any(|(_, w)| w.trim() == "木" || w.trim().ends_with("グラフ")) {
        return Ok(None);
    }
    // 肩が文字のべき零 A^k=O⇒det A=0
    if crate::first_sight::settles(line, sheet) {
        return Ok(None);
    }
    let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).collect();
    if let Some(kind) = characteristic(line, sheet) {
        return Ok(Some(answer(Answer { kind, latex: String::new() })));
    }
    let c = case(&lines, line, sheet.params).filter(|c| {
        let letters = [c.letters.matrices.clone(), c.letters.vectors.clone(), c.letters.numbers.clone()].concat();
        !super::foreign::foreign(line, &letters, sheet) && !super::vector_rules::parts(line, sheet)
    });
    // $A^k=O\Rightarrow\det A=0$ は first_sight が、1 次の行列の反例 A=5 で決まる行は次の段が決める
    let out = c.and_then(|c| told(c, sheet.params, notes));
    Ok(crate::derivatives::elsewhere::settled(out, &[crate::first_sight::read, super::vector_rules::read], line, sheet, notes))
}

/// 大文字が行列と分かっている行（交換子・転置の ' を書き直した行）。条件の行が無くても、ここで答える
pub(super) fn sure(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).collect();
    let c = case(&lines, line, sheet.params)?;
    told(Case { identity: true, ..c }, sheet.params, notes)
}

/// 行列の文 `line` が、上の行の下でいつも成り立つことを示せるか（反例は探さない）
pub(super) fn proved(line: &str, lines: &[String], params: &Params) -> bool {
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let found = case(&lines, line, params).and_then(|c| told(Case { identity: true, alone: false, only: true, ..c }, params, &mut Vec::new()));
    found.and_then(|t| crate::derivatives::answered(&t)).is_some_and(|a| a.kind.contains("（真）"))
}

/// ケーリー・ハミルトンの定理: $p(\lambda)=\det(\lambda E-A)$ の行の下の $p(A)=O$
fn characteristic(line: &str, sheet: &Sheet) -> Option<String> {
    let tight = |t: &str| t.chars().filter(|c| !matches!(c, ' ' | '{' | '}')).collect::<String>();
    let own = tight(line);
    let (left, right) = own.split_once('=')?;
    let (p, a) = left.strip_suffix(')')?.split_once('(')?;
    if !capital(a) || !matches!(right, "O" | "0") || sheet.lines.iter().any(|l| crate::generic::left_name(l).as_deref() == Some(a)) {
        return None;
    }
    let row = sheet.lines.iter().map(|l| tight(l)).find(|l| l.starts_with(&format!("{p}(")) && *l != own)?;
    let (head, body) = row.split_once(")=")?;
    let t = head.strip_prefix(&format!("{p}("))?;
    ["E", "I"].iter().any(|e| [format!("@det({t}{e}-{a})"), format!("@det({a}-{t}{e})")].contains(&body.to_string())).then(|| format!("成り立つ（真）。どの大きさの正方行列 {a} でも（{p} は {a} の固有多項式なので、ケーリー・ハミルトンの定理）"))
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn equals(a: Expr, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![Rel::Eq], pos: vec![0, 0] })
}

fn mul(a: Expr, b: Expr) -> Expr {
    bin(BinOp::Mul, a, b)
}

/// 行列の値の式か
fn square(e: &Expr, l: &Letters) -> bool {
    match e {
        Expr::Var(n) => l.matrices.contains(n) || matches!(n.as_str(), "I" | "E" | "O"),
        Expr::Neg(a) => square(a, l),
        Expr::Bin(BinOp::Pow | BinOp::Div, a, _) => square(a, l),
        Expr::Bin(_, a, b) => square(a, l) || square(b, l),
        Expr::Op { op, .. } => op == "adj",
        _ => false,
    }
}

/// 整数だけの式の値・$cn+k$
fn linear(e: &Expr, n: &str) -> Option<(i64, i64)> {
    Some(match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 100.0 => (0, *v as i64),
        Expr::Var(m) if m == n => (1, 0),
        Expr::Neg(a) => linear(a, n).map(|(c, k)| (-c, -k))?,
        Expr::Bin(BinOp::Add, a, b) => linear(a, n).zip(linear(b, n)).map(|((a, b), (c, d))| (a + c, b + d))?,
        Expr::Bin(BinOp::Sub, a, b) => linear(a, n).zip(linear(b, n)).map(|((a, b), (c, d))| (a - c, b - d))?,
        Expr::Bin(BinOp::Mul, a, b) => match (linear(a, n)?, linear(b, n)?) {
            ((0, k), (c, d)) | ((c, d), (0, k)) => (k * c, k * d),
            _ => return None,
        },
        _ => return None,
    })
}

fn whole(k: i64) -> Expr {
    if k < 0 { Expr::Neg(Box::new(Expr::Num(-k as f64))) } else { Expr::Num(k as f64) }
}

fn power(b: &Expr, k: i64) -> Option<Expr> {
    (k != 0).then(|| if k == 1 { b.clone() } else { bin(BinOp::Pow, b.clone(), whole(k)) })
}

fn told(mut c: Case, params: &Params, notes: &mut Vec<String>) -> Option<String> {
    // 「文字 = 式」の条件で、文字を消す
    while let Some((k, n, by)) = c.given.iter().enumerate().find_map(|(k, g)| {
        let Formula::Chain(Chain { exprs, rels, .. }) = g else { return None };
        let ([x, y], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
        [(x, y), (y, x)].into_iter().find_map(|(x, y)| match x {
            Expr::Var(n) if n != "T" && (c.letters.matrices.contains(n) || c.letters.vectors.contains(n) || c.letters.numbers.contains(n)) && !y.uses_var(n) => Some((k, n.clone(), y.clone())),
            _ => None,
        })
    }) {
        c.given.remove(k);
        let put = |f: &Formula| crate::logic::substitute(f, &|m| (m == n).then(|| by.clone()));
        c.given = c.given.iter().map(put).collect();
        c.goal = put(&c.goal);
        for v in [&mut c.letters.matrices, &mut c.letters.vectors, &mut c.letters.numbers] {
            v.retain(|m| *m != n);
        }
    }
    nilpotent(&mut c);
    // 条件の無い $AB\ne BA$ は、「等しいとは限らない」の意味で書く
    if c.rows == 0 && matches!(c.goal, Formula::Ne(..)) {
        return None;
    }
    let adjugate = {
        let hit = std::cell::Cell::new(false);
        let _ = c.goal.rewrite_exprs(&|e| {
            hit.set(hit.get() || matches!(e, Expr::Op { op, .. } if op == "adj"));
            None
        });
        hit.get()
    };
    let conditions = defined(&mut c);
    for (a, l) in &c.roots {
        notes.push(format!("正定値・半正定値の {a} は、{a} = {l}ᵀ{l} と書いて計算しました"));
    }
    let names = |v: &[String]| v.iter().map(|n| crate::views::choice::greek(n.trim_start_matches("vec_"))).collect::<Vec<_>>().join("、");
    if c.rows > 0 {
        notes.push(if c.rows == 1 { "上の行を条件にしました".into() } else { format!("上の {} 行を条件にしました", c.rows) });
    }
    if conditions {
        notes.push("逆行列・分母のある所は、それが決まるときの文として読みました".into());
    }
    // 行列のべきの、文字の番号
    let counter = c.letters.numbers.iter().find(|n| raised(&c, n)).cloned();
    let full = |given: &[Formula], goal: &Formula| match given {
        [] => goal.clone(),
        [one] => Formula::Implies(Box::new(one.clone()), Box::new(goal.clone())),
        v => Formula::Implies(Box::new(Formula::And(v.to_vec())), Box::new(goal.clone())),
    };
    let size = c.fixed.map_or_else(|| Size::Letter(c.size.clone()), Size::Fixed);
    // この段の言葉で書けない条件・結論（成分の組など）があれば、読まない
    let sample = |f: &Formula| counter.as_ref().map_or_else(|| f.clone(), |n| at(f, n, 2));
    if !c.given.iter().chain([&c.goal]).all(|f| crate::judge::words::readable(&sample(f), &c.letters, &size)) {
        return None;
    }
    let refuted = |given: &[Formula]| -> Option<(Told, Option<i64>)> {
        match &counter {
            None => judged(&full(given, &c.goal), &c.letters, &size, params, false, true).map(|t| (t, None)),
            Some(n) => [2, 3, 1].into_iter().find_map(|k| {
                let put = |f: &Formula| at(f, n, k);
                let given: Vec<Formula> = given.iter().map(put).collect();
                judged(&full(&given, &put(&c.goal)), &c.letters, &size, params, false, true).map(|t| (t, Some(k)))
            }),
        }
    };
    let proved = || match &counter {
        None => judged(&full(&c.given, &c.goal), &c.letters, &size, params, true, false).is_some(),
        Some(n) => inductive(&c, n, &full, &size, params),
    };
    let mut who = Vec::new();
    if !c.letters.matrices.is_empty() {
        let own: Vec<String> = c.letters.matrices.iter().map(|n| c.roots.iter().find(|r| r.1 == *n).map_or(n.clone(), |r| r.0.clone())).collect();
        let what = c.fixed.map_or("どの大きさの正方行列".to_string(), |n| format!("どの {n} 次の正方行列"));
        who.push(format!("{what} {}", names(&own)));
    }
    if !c.letters.vectors.is_empty() {
        who.push(format!("どのベクトル {}", names(&c.letters.vectors)));
    }
    if who.is_empty() {
        who.push(c.fixed.map_or("どの大きさの単位行列".to_string(), |n| format!("{n} 次の単位行列")));
    }
    let plain: Vec<String> = c.letters.numbers.iter().filter(|n| Some(*n) != counter.as_ref()).cloned().collect();
    if !plain.is_empty() {
        who.push(format!("どの数 {}", names(&plain)));
    }
    if let Some(n) = &counter {
        who.push(format!("どの自然数 {n}"));
    }
    let open = "真か偽か、この方法では決められません".to_string();
    let kind = match if c.only { None } else { refuted(&c.given) } {
        Some(_) if c.unread || c.alone => return None,
        Some((t, at)) => {
            // 零ベクトルだけが反例なら、固有ベクトルは 0 でないことを書いていないだけ
            let zero = t.at.iter().any(|(n, v)| c.letters.vectors.contains(n) && v.trim_start_matches("= (").trim_end_matches(')').split(", ").all(|x| x == "0"));
            let some: Vec<Formula> = c.letters.vectors.iter().map(|v| Formula::Ne(Expr::Var(v.clone()), Expr::Num(0.0))).collect();
            if zero && refuted(&c.given.iter().cloned().chain(some).collect::<Vec<_>>()).is_none() {
                notes.push(format!("{} が零ベクトルのときは成り立ちません。{} ≠ 0 の行を上に足すと、その条件で調べます", names(&c.letters.vectors), names(&c.letters.vectors)));
                open
            } else if !c.both && c.rows == 0 && c.letters.vectors.is_empty() && !adjugate && !c.identity && !c.shared {
                return None;
            } else {
                let mut list: Vec<String> = t.at.iter().map(|(n, v)| format!("{} {v}", crate::views::choice::greek(n.trim_start_matches("vec_")))).collect();
                list.extend(counter.iter().zip(at).map(|(n, k)| format!("{n} = {k}")));
                if list.is_empty() {
                    list.push(format!("{} = {}", c.size, t.size));
                }
                if c.both {
                    format!("成り立たない（偽）。反例（{} 次の行列）: {}", t.size, list.join("、"))
                } else {
                    format!("いつも成り立つ式ではありません（文字を決める条件の式と読みました）。成り立たない例: {}", list.join("、"))
                }
            }
        }
        None if proved() => format!("成り立つ（真）。{}でも（{}確かめました）", if who.len() == 1 && who[0].ends_with("単位行列") { who[0].clone() } else { format!("{} ", who.join("・")) }, if counter.is_some() { "積の順を保った計算と数学的帰納法で" } else { "積の順を保った計算で" }),
        // 条件の無い行は、ほかの道へ
        None if c.rows == 0 && (!c.identity || c.alone) => return None,
        None => open,
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 番号 k が条件だけにある $A^k=O$ は $\det A=0$、$A^k=E$ は $\det A\ne0$
fn nilpotent(c: &mut Case) {
    let mut goal = Vec::new();
    c.goal.collect_vars(&mut goal);
    let letters = c.letters.clone();
    for g in &mut c.given {
        let Formula::Chain(Chain { exprs, rels, .. }) = &*g else { continue };
        let ([Expr::Bin(BinOp::Pow, a, k), r], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { continue };
        let Expr::Var(k) = (**k).clone() else { continue };
        if goal.contains(&k) || !letters.numbers.contains(&k) || !square(a, &letters) {
            continue;
        }
        let det = Expr::Op { op: "det".into(), args: vec![(**a).clone()] };
        let fact = match r {
            Expr::Var(o) if o == "O" => equals(det, Expr::Num(0.0)),
            Expr::Num(z) if *z == 0.0 => equals(det, Expr::Num(0.0)),
            Expr::Var(e) if e == "E" || e == "I" => Formula::Ne(det, Expr::Num(0.0)),
            _ => continue,
        };
        *g = fact;
        c.letters.numbers.retain(|n| *n != k);
    }
}

/// 逆行列の中身の行列式・分母が 0 でないことを、条件に足す。$(A^\top A)^{-1}$ の A は、縦長でもよい文字に
fn defined(c: &mut Case) -> bool {
    let found = RefCell::new(Vec::<Formula>::new());
    let tall = RefCell::new(Vec::<String>::new());
    let letters = c.letters.clone();
    let see = |e: &Expr| {
        let add = |f: Formula| if !found.borrow().contains(&f) { found.borrow_mut().push(f) };
        match e {
            Expr::Bin(BinOp::Pow, a, k) if matches!(linear(k, ""), Some((0, k)) if k < 0) => {
                if !square(a, &letters) {
                    if a.uses_var("T") || !any_letter(a, &letters) {
                        return None;
                    }
                    add(Formula::Ne((**a).clone(), Expr::Num(0.0)));
                } else if let Some(n) = gram(a) {
                    tall.borrow_mut().push(n);
                } else {
                    add(Formula::Ne(Expr::Op { op: "det".into(), args: vec![(**a).clone()] }, Expr::Num(0.0)));
                }
            }
            Expr::Bin(BinOp::Div, _, b) if any_letter(b, &letters) => add(Formula::Ne((**b).clone(), Expr::Num(0.0))),
            _ => {}
        }
        None
    };
    for f in c.given.iter().chain([&c.goal]) {
        let _ = f.rewrite_exprs(&see);
    }
    let found = found.into_inner();
    c.letters.tall = tall.into_inner();
    c.letters.tall.retain(|n| letters.matrices.contains(n));
    let any = !found.is_empty();
    c.given.extend(found);
    any
}

fn any_letter(e: &Expr, l: &Letters) -> bool {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v.iter().any(|n| l.matrices.contains(n) || l.vectors.contains(n) || l.numbers.contains(n))
}

/// $A^\top A$ の A
fn gram(e: &Expr) -> Option<String> {
    let Expr::Bin(BinOp::Mul, a, b) = e else { return None };
    let (Expr::Bin(BinOp::Pow, x, t), Expr::Var(n)) = (&**a, &**b) else { return None };
    (matches!(&**x, Expr::Var(m) if m == n) && matches!(&**t, Expr::Var(t) if t == "T")).then(|| n.clone())
}

/// 番号 n の入った行列のべきがあるか
fn raised(c: &Case, n: &str) -> bool {
    let hit = std::cell::Cell::new(false);
    for f in c.given.iter().chain([&c.goal]) {
        let _ = f.rewrite_exprs(&|e| {
            hit.set(hit.get() || matches!(e, Expr::Bin(BinOp::Pow, a, k) if k.uses_var(n) && square(a, &c.letters)));
            None
        });
    }
    hit.get()
}

/// 番号 n に数を入れた文
fn at(f: &Formula, n: &str, k: i64) -> Formula {
    let f = f.rewrite_exprs(&|e| match e {
        Expr::Bin(BinOp::Pow, a, p) if p.uses_var(n) => linear(p, n).map(|(c, d)| {
            let base = a.rewrite(&|x| matches!(x, Expr::Var(m) if m == n).then(|| whole(k)));
            bin(BinOp::Pow, base, whole(c * k + d))
        }),
        _ => None,
    });
    crate::logic::substitute(&f, &|m| (m == n).then(|| whole(k)))
}

/// 数学的帰納法: $n=1$ と、$n$ で成り立てば $n+1$ でも。$B^n$ は B と交換する文字、$\lambda^n$ は数の文字に置く
fn inductive(c: &Case, n: &str, full: &dyn Fn(&[Formula], &Formula) -> Formula, size: &Size, params: &Params) -> bool {
    // 条件に番号があれば、読まない
    let uses = |f: &Formula| {
        let mut v = Vec::new();
        f.collect_vars(&mut v);
        v.iter().any(|m| m == n)
    };
    if c.given.iter().any(uses) || !matches!(c.goal, Formula::Chain(_)) {
        return false;
    }
    let bases = RefCell::new(Vec::<(Expr, String, bool)>::new());
    let negative = std::cell::Cell::new(false);
    let fine = std::cell::Cell::new(true);
    // `next` なら n + 1 のときの文
    let step = |next: bool| {
        let f = c.goal.rewrite_exprs(&|e| {
            let Expr::Bin(BinOp::Pow, a, p) = e else { return None };
            if !p.uses_var(n) {
                return None;
            }
            let Some((m, k)) = linear(p, n) else {
                fine.set(false);
                return None;
            };
            let name = {
                let mut all = bases.borrow_mut();
                match all.iter().find(|b| b.0 == **a) {
                    Some(b) => b.1.clone(),
                    None => {
                        let name = format!("Xₙ{}", all.len());
                        all.push(((**a).clone(), name.clone(), square(a, &c.letters)));
                        name
                    }
                }
            };
            negative.set(negative.get() || m < 0);
            let x = Expr::Var(name);
            let x = if next { mul((**a).clone(), x) } else { x };
            let parts: Vec<Expr> = [power(&x, m), power(a, k)].into_iter().flatten().collect();
            parts.into_iter().reduce(mul)
        });
        crate::logic::substitute(&f, &|m| (m == n).then(|| if next { bin(BinOp::Add, Expr::Var(n.into()), Expr::Num(1.0)) } else { Expr::Var(n.into()) }))
    };
    let (now, then) = (step(false), step(true));
    let bases = bases.into_inner();
    if !fine.get() || bases.len() > 5 {
        return false;
    }
    let mut letters = c.letters.clone();
    let mut given = c.given.clone();
    // XY = YX の形の条件
    let commuting: Vec<(Expr, Expr)> = c.given.iter().filter_map(|g| {
        let Formula::Chain(Chain { exprs, rels, .. }) = g else { return None };
        let ([Expr::Bin(BinOp::Mul, a, b), Expr::Bin(BinOp::Mul, d, e)], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
        (a == e && b == d).then(|| ((**a).clone(), (**b).clone()))
    }).collect();
    for (b, x, matrix) in &bases {
        if !matrix {
            letters.numbers.push(x.clone());
            if negative.get() {
                given.push(Formula::Ne(Expr::Var(x.clone()), Expr::Num(0.0)));
            }
            continue;
        }
        letters.matrices.push(x.clone());
        let v = Expr::Var(x.clone());
        given.push(equals(mul(v.clone(), b.clone()), mul(b.clone(), v.clone())));
        if negative.get() {
            given.push(Formula::Ne(Expr::Op { op: "det".into(), args: vec![v.clone()] }, Expr::Num(0.0)));
        }
        for (p, q) in &commuting {
            for (p, q) in [(p, q), (q, p)] {
                if p == b {
                    given.push(equals(mul(v.clone(), q.clone()), mul(q.clone(), v.clone())));
                    given.extend(bases.iter().filter(|o| o.0 == *q).map(|o| equals(mul(v.clone(), Expr::Var(o.1.clone())), mul(Expr::Var(o.1.clone()), v.clone()))));
                }
            }
        }
    }
    let holds = |given: &[Formula], goal: &Formula, letters: &Letters| judged(&full(given, goal), letters, size, params, true, false).is_some();
    if !holds(&c.given, &at(&c.goal, n, 1), &c.letters) {
        return false;
    }
    given.push(now);
    holds(&given, &then, &letters)
}
