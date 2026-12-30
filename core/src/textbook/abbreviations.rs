//! 教科書で引数や定義を略した書き方を、略さない文にする。略した名前を自分で決めてある一覧では、読み替えない。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\int_0^1f\,dx$・$\iint_Df\,dA$・$\int_0^1fg\,dx$（$f$・$g$ は関数の行） | $\int_0^1f(x)\,dx$・$\iint_Df(x,y)\,dA$ |
//! | $D_xf(x)$・$D_x^2f(x)$・$D^2f(x)$（$f$ は 1 変数） | $\frac d{dx}f(x)$・$\frac{d^2}{dx^2}f(x)$ |
//! | $A^t$・$A'$・$A^H$（$A$ は行列の行） | 転置 $A^\top$・随伴 $A^\dagger$ |
//! | $\mathfrak R(z)$・$\mathfrak I(z)$・$\operatorname{Ln}z$ | $\operatorname{Re}z$・$\operatorname{Im}z$・主値 $\operatorname{Log}z$ |
//! | $\operatorname{frac}(x)$・$\operatorname{Vol}(\{\dots\})$ | $x-\lfloor x\rfloor$・$\lvert\{\dots\}\rvert$ |
//! | $E[X]$（$X\sim\dots$ の行がある） | 期待値 $\mathbb E[X]$ |
//! | $([0,1]^2\cup[1,2]^2)\setminus A$ の $[0,1]^2$ | $[0,1]\times[0,1]$ |
//! | $\{1/n\mid n\in\mathbb N\}'$ | 導集合 |
//! | $\overline A^X$（$X$ は区間か集合の行） | $X$ の中の閉包 $\operatorname{cl}_X(A)$ |
//! | $\sup g[S]$・$\max g(S)$（$g$ は 1 変数の関数の行） | $\sup\{g(x)\mid x\in S\}$ |
//! | $\overline{\mathbb Q\times\mathbb Z}$ | $\mathbb R\times\mathbb Z$（閉包の直積） |
//! | $\{p/q\mid\dots,\gcd(p,q)=1\}$ | $p,q\in\mathbb Z$ を足す |
//! | $\{(\cos t,\sin t)\mid\dots\}\setminus\{(1,0)\}$ | 条件に $(\cos t,\sin t)\ne(1,0)$ を足す |
//! | $2^A$（$A$ は波括弧の集合） | 冪集合 $\mathcal P(A)$ |
//! | $d(x,A)$（$A$ は集合） | 距離 $\operatorname{dist}(x,A)$ |
//! | $X\sim B(10,0.3)$（1 つ目が自然数、2 つ目が 1 以下） | 二項分布 |

use super::known_names::given;
use super::{Read, Sheet};
use crate::generic::body::Scan;
use crate::parser::{Rel, Tok};

pub(super) fn say(notes: &mut Vec<String>, text: String) {
    if !notes.contains(&text) {
        notes.push(text);
    }
}

fn var(t: Option<&Tok>) -> Option<&str> {
    match t {
        Some(Tok::Var(v)) => Some(v),
        _ => None,
    }
}

/// 積分の頭 `(x,0,1)`・`((x,y),(x,y)∈D)` の、動く文字
fn moving(head: &str) -> Option<Vec<String>> {
    let first = head.trim();
    let inner = first.strip_prefix('(').and_then(|r| r.strip_suffix(')')).unwrap_or(first);
    let v: Vec<String> = inner.split(',').map(|t| t.trim().to_string()).collect();
    v.iter().all(|t| !t.is_empty() && t.chars().all(char::is_alphabetic) && t.chars().count() == 1).then_some(v)
}

/// 積分の中の、引数の無い関数の名前に、積分の文字を渡す（`vars` は外側の積分の文字も）
fn integrands(text: &str, vars: &[String], sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    let composed = s.find_outside(|t| *t == Tok::Sym('∘')).is_some();
    while k < s.len_tokens() {
        match s.tok(k) {
            Some(Tok::Op(op)) if matches!(op.as_str(), "int" | "intset") && s.tok(k + 1) == Some(&Tok::LParen) => {
                let end = s.close(k + 1)?;
                let head = s.arguments(k + 1, end);
                let more = head.first().and_then(|h| moving(h));
                // 関数で測る積分 ∫ f dg の g は、動く文字ではない
                if let (Some(v), Some(Tok::LParen)) = (&more, s.tok(end + 1)) {
                    if v.iter().any(|v| sheet.functions().contains_key(v.as_str())) {
                        k = s.close(end + 1)? + 1;
                        continue;
                    }
                }
                if let (Some(more), Some(Tok::LParen)) = (more, s.tok(end + 1)) {
                    let close = s.close(end + 1)?;
                    let all: Vec<String> = vars.iter().cloned().chain(more).collect();
                    if let Some(body) = integrands(&s.chars(s.end(end + 1), s.start(close)), &all, sheet, notes) {
                        out += &s.chars(from, s.end(end + 1));
                        out += &body;
                        from = s.start(close);
                    }
                    k = close + 1;
                    continue;
                }
                k = end + 1;
            }
            // 中で別の文字を束縛する命令・微分の命令の中は、そのまま
            Some(Tok::Op(_)) if s.tok(k + 1) == Some(&Tok::LParen) => k = s.close(k + 1)? + 1,
            // 高さの集合 {f ≥ t} の f は、点を書かない関数のまま
            Some(Tok::Sym('⦃')) => k = s.close(k)? + 1,
            // 添字の名前 J_F・u_(f) は、関数の値ではない
            Some(Tok::Sub) => k = if s.tok(k + 1) == Some(&Tok::LParen) { s.close(k + 1)? + 1 } else { k + 2 },
            // ベクトル場 \vec F と、命令のすぐ後ろの名前 \operatorname{rot}F は、前から引数なしで読む
            // 引き戻し F^*ω の F は、関数の値ではない
            Some(Tok::Var(_)) if s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && matches!(s.tok(k + 3), Some(Tok::Var(v)) if v == "∗") => k += 5,
            Some(Tok::Var(n)) if n.starts_with("vec_") || k > 0 && matches!(s.tok(k - 1), Some(Tok::Op(_))) => k = s.after_primes(k),
            Some(Tok::Var(n)) if !vars.is_empty() && !composed => {
                let after = s.after_primes(k);
                let args = sheet.functions().get(n.as_str()).filter(|_| !matches!(s.tok(after), Some(Tok::LParen | Tok::Sub))).map(|f| &f.0);
                if let Some(args) = args {
                    let given = if args.iter().all(|a| vars.contains(a)) {
                        args.join(",")
                    } else if args.len() == vars.len() {
                        vars.join(",")
                    } else {
                        return None;
                    };
                    out += &s.chars(from, s.end(after - 1));
                    out += &format!("({given})");
                    from = s.end(after - 1);
                    let shown = crate::expand::screen_name(n);
                    say(notes, format!("積分の中の {shown} は {shown}({})", given.replace(',', ", ")));
                }
                k = after;
            }
            _ => k += 1,
        }
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 集合の行の名前か、区間・波括弧・ℝ で書いた集合か
pub(super) fn is_set(text: &str, sheet: &Sheet) -> bool {
    let t = text.trim();
    let written = |t: &str| t.starts_with(['⦃', '[', ']', 'ℝ', 'ℤ', 'ℕ', 'ℚ']) || t.contains(['∪', '∩', '∖']) || t.contains('∞') && t.starts_with('(') && t.ends_with(')');
    written(t)
        || crate::views::set_of_sets::name_of(t).is_some_and(|n| {
            sheet.lines.iter().filter_map(|l| l.split_once('=')).any(|(h, r)| crate::views::set_of_sets::name_of(h).as_deref() == Some(n.as_str()) && (written(r.trim()) || written(crate::views::set_of_sets::bare(r.trim()))))
        })
}

/// 条件で書いた集合の中身の、縦棒の前と後ろ
fn halves(set: &str) -> Option<(&str, &str)> {
    let inner = crate::views::set_of_sets::braced(crate::views::set_of_sets::bare(set))?;
    let (k, _) = *crate::views::set_of_sets::outside(inner, |c| c == '∣').first()?;
    Some((inner[..k].trim(), inner[k + '∣'.len_utf8()..].trim()))
}

/// コンマで並べた条件を ∧ に
fn conditions(cond: &str) -> String {
    crate::views::set_of_sets::split(cond, |c| c == ',').iter().map(|c| format!("({})", c.trim())).collect::<Vec<_>>().join("∧")
}

/// 整数と書いていない、gcd・lcm の引数の文字を整数に: `⦃p/q∣1<=q<=8,gcd(p,q)=1⦄`
fn whole(s: &Scan, k: usize, sheet: &Sheet) -> Option<(usize, String, String)> {
    let end = s.close(k)?;
    let set = s.chars(s.start(k), s.end(end));
    let (point, cond) = halves(&set)?;
    let c = Scan::new(cond)?;
    let mut letters: Vec<String> = Vec::new();
    for j in 0..c.len_tokens() {
        if matches!(c.tok(j), Some(Tok::Func(crate::functions::Func::Gcd | crate::functions::Func::Lcm))) && c.tok(j + 1) == Some(&Tok::LParen) {
            letters.extend(c.arguments(j + 1, c.close(j + 1)?).into_iter().filter(|a| a.chars().count() == 1 && a.chars().all(char::is_alphabetic)));
        }
    }
    letters.sort();
    letters.dedup();
    let told = |n: &String| given(sheet, n) || (0..c.len_tokens()).any(|j| var(c.tok(j)) == Some(n) && (c.tok(j + 1) == Some(&Tok::Sym('∈')) || (j + 1..c.len_tokens()).take_while(|i| matches!(c.tok(*i), Some(Tok::Comma | Tok::Var(_) | Tok::RParen))).last().is_some_and(|i| c.tok(i + 1) == Some(&Tok::Sym('∈')))));
    // 元に書いた文字だけ（a(n)=|{k ∣ gcd(k,n)=1}| の n は外の文字）
    let head = Scan::new(point)?;
    letters.retain(|n| !told(n) && (0..head.len_tokens()).any(|j| var(head.tok(j)) == Some(n)));
    if letters.is_empty() {
        return None;
    }
    let more: String = letters.iter().map(|n| format!("({n}∈ℤ)∧")).collect();
    Some((end + 1, format!("⦃{point}∣{more}{}⦄", conditions(cond)), format!("gcd に使った {} は整数", letters.join(", "))))
}

/// 元の名前が座標でない集合の条件に ∃ と ∀ が両方あれば、元を x にする: `⦃s∣∃y∀x |x−y|<=s⦄` は `⦃x∣∃y∀t |t−y|<=x⦄`
fn nested(s: &Scan, k: usize, sheet: &Sheet) -> Option<(usize, String, String)> {
    let end = s.close(k)?;
    let name = var(s.tok(k + 1)).filter(|n| s.tok(k + 2) == Some(&Tok::Sym('∣')) && crate::equation::coord_index(n).is_none() && !given(sheet, n))?;
    // ほかの行の式がこの文字で決まる（z_(n+1) = z_(n)² + c の c）なら、名前を替えると別の文字になる
    let row = s.chars(0, s.len());
    if sheet.lines.iter().any(|l| *l != row && l.contains('=') && Scan::new(l).is_some_and(|l| l.names().iter().any(|n| n == name))) {
        return None;
    }
    let quantified = |q: &str| (k..end).any(|j| matches!(s.tok(j), Some(Tok::Op(o)) if o == q));
    if !quantified("exists") || !quantified("forall") {
        return None;
    }
    let used: Vec<&str> = (k..end).filter_map(|j| var(s.tok(j))).collect();
    let free = ["t", "u", "v", "p", "q", "r"].into_iter().find(|v| !used.contains(v) && !given(sheet, v))?;
    // x が量化の文字でなければ、外の x なので替えない
    let bound = |j: usize| s.tok(j.wrapping_sub(1)) == Some(&Tok::LParen) && matches!(j.checked_sub(2).and_then(|i| s.tok(i)), Some(Tok::Op(o)) if o == "exists" || o == "forall");
    if used.contains(&"x") && !(k..end).any(|j| var(s.tok(j)) == Some("x") && bound(j)) {
        return None;
    }
    let (mut out, mut from) = (String::new(), s.start(k));
    for j in k..end {
        let new = match var(s.tok(j)) {
            Some("x") => free,
            Some(v) if v == name => "x",
            _ => continue,
        };
        out += &s.chars(from, s.start(j));
        out += new;
        from = s.end(j);
    }
    Some((end + 1, out + &s.chars(from, s.end(end)), String::new()))
}

/// 媒介変数で書いた集合から有限個の点を除く: `T∖⦃(1,0)⦄` は、条件に「点が (1,0) でない」を足したもの
fn without_points(s: &Scan, k: usize, sheet: &Sheet) -> Option<(usize, String, String)> {
    let end = if s.tok(k) == Some(&Tok::Sym('⦃')) { s.close(k)? } else { var(s.tok(k)).map(|_| k)? };
    if s.tok(end + 1) != Some(&Tok::Sym('∖')) || s.tok(end + 2) != Some(&Tok::Sym('⦃')) {
        return None;
    }
    // A∖B∖C・A∪T∖B は、左から読む
    if k > 0 && matches!(s.tok(k - 1), Some(Tok::Sym('∖' | '∩' | '∪' | '△' | '∁' | '∂') | Tok::Cross)) {
        return None;
    }
    let last = s.close(end + 2)?;
    let written = s.chars(s.start(k), s.end(end));
    let row = crate::views::set_of_sets::name_of(&written).and_then(|n| sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(h, _)| crate::views::set_of_sets::name_of(h).as_deref() == Some(n.as_str())).map(|x| x.1.trim().to_string()));
    let set = row.unwrap_or(written);
    let (point, cond) = halves(&set)?;
    let inside = point.strip_prefix('(').and_then(|r| r.strip_suffix(')'))?;
    let size = crate::views::set_of_sets::split(inside, |c| c == ',').len();
    // 座標だけの点 (x, y) は、今までの道
    let names = Scan::new(inside)?.names();
    if !(2..=3).contains(&size) || names.is_empty() || names.iter().any(|n| crate::equation::coord_index(n).is_some()) {
        return None;
    }
    let points = s.arguments(end + 2, last);
    let tuple = |p: &String| p.strip_prefix('(').and_then(|r| r.strip_suffix(')')).is_some_and(|r| crate::views::set_of_sets::split(r, |c| c == ',').len() == size);
    if points.is_empty() || !points.iter().all(tuple) || points.iter().any(|p| Scan::new(p).is_none_or(|q| q.names().iter().any(|n| names.contains(n)))) {
        return None;
    }
    let apart: String = points.iter().map(|p| format!("∧({point}≠{p})")).collect();
    Some((last + 1, format!("⦃{point}∣{}{apart}⦄", conditions(cond)), String::new()))
}

/// 関数の像の上限など `@supof(g) @gauss(S)`・`@maxof(g)(S)`
fn extremum(s: &Scan, k: usize, sheet: &Sheet) -> Option<(usize, String, String)> {
    let Some(Tok::Op(op)) = s.tok(k) else { return None };
    if !matches!(op.as_str(), "supof" | "infof" | "maxof" | "minof") || s.close(k + 1) != Some(k + 3) {
        return None;
    }
    let g = var(s.tok(k + 2))?;
    let f = sheet.functions().get(g).filter(|f| f.0.len() == 1)?;
    let open = if matches!(s.tok(k + 4), Some(Tok::Op(o)) if o == "gauss") { k + 5 } else { k + 4 };
    let end = s.close(open).filter(|_| s.tok(open) == Some(&Tok::LParen))?;
    let set = s.chars(s.end(open), s.start(end));
    is_set(&set, sheet).then(|| (end + 1, format!("@{op}(⦃{}({1})∣{1}∈{set}⦄)", crate::generic::body::written(g), f.0[0]), String::new()))
}

/// ℚ・ℤ・ℕ・ℝ の直積の閉包 `conj(ℚ×ℤ)`
fn closed_product(s: &Scan, k: usize) -> Option<(usize, String, String)> {
    let end = s.close(k + 1).filter(|_| s.tok(k + 1) == Some(&Tok::LParen))?;
    let inner = s.chars(s.end(k + 1), s.start(end));
    let mut factors: Vec<&str> = crate::views::set_of_sets::split(&inner, |c| c == '×').into_iter().map(str::trim).collect();
    let power = inner.trim().strip_suffix("^(2)").filter(|b| matches!(*b, "ℚ" | "ℤ"));
    if let Some(b) = power {
        factors = vec![b, b];
    }
    if factors.len() < 2 || !factors.iter().all(|f| matches!(*f, "ℚ" | "ℤ" | "ℕ" | "ℝ")) {
        return None;
    }
    let closed: Vec<&str> = factors.iter().map(|f| if *f == "ℚ" { "ℝ" } else { f }).collect();
    Some((end + 1, closed.join("×"), "直積の閉包は、閉包の直積（ℚ の閉包は ℝ）".into()))
}

/// 括弧で始まる集合の略した書き方: 区間の冪 `[0,1]^(2)`・導集合 `⦃…⦄'`・部分空間の中の閉包 `conj(A)^(X)`
fn after_group(s: &Scan, k: usize, sheet: &Sheet) -> Option<(usize, String, String)> {
    let power = |j: usize| (s.tok(j) == Some(&Tok::Caret) && s.tok(j + 1) == Some(&Tok::LParen)).then(|| s.close(j + 1)).flatten().map(|end| (end, s.chars(s.end(j + 1), s.start(end))));
    match s.tok(k)? {
        Tok::Sym('⦃') => {
            let end = s.close(k)?;
            let primes = (end + 1..s.len_tokens()).take_while(|j| s.tok(*j) == Some(&Tok::Prime)).count();
            let last = end + 1 + primes;
            // f(x) の前の ' ではないか
            if primes == 0 || s.tok(last) == Some(&Tok::LParen) {
                return None;
            }
            let set = (0..primes).fold(s.chars(s.start(k), s.end(end)), |t, _| format!("@derived({t})"));
            Some((last, format!(" {set} "), "′ は導集合（集積点全体の集合）".into()))
        }
        Tok::LBracket => {
            let end = s.close(k)?;
            let joins = |t: Option<&Tok>| matches!(t, Some(Tok::Sym('∪' | '∩' | '∖' | '△' | '⊆' | '⊂' | '⊇' | '⊃' | '∈' | '∉') | Tok::Cross));
            let (last, n) = power(end + 1)?;
            let n: usize = n.trim().parse().ok().filter(|n| (2..=9).contains(n))?;
            let beside = joins(k.checked_sub(1).and_then(|j| s.tok(j))) || joins(s.tok(last + 1));
            (beside && s.arguments(k, end).len() == 2).then(|| (last + 1, vec![s.chars(s.start(k), s.end(end)); n].join("×"), String::new()))
        }
        head => {
            let closure = matches!(head, Tok::Func(crate::functions::Func::Conj)) || matches!(head, Tok::Op(n) if n == "cl");
            if !closure || s.tok(k + 1) != Some(&Tok::LParen) {
                return None;
            }
            if let Some(found) = closed_product(s, k) {
                return Some(found);
            }
            let end = s.close(k + 1)?;
            let (last, space) = power(end + 1)?;
            let inner = s.chars(s.end(k + 1), s.start(end));
            (is_set(&space, sheet) && space.trim().parse::<f64>().is_err()).then(|| (last + 1, format!(" @relcl({}) ({}) ", space.trim(), inner.trim()), format!("上線の右上の {} は、その中での閉包", space.trim())))
        }
    }
}

/// 両辺が区間の等式 $(0,\infty)=(0,\infty)$・$(0,1]\ne(0,1)$ は、点の等式でなく集合の等式（左の丸括弧が点と読まれないよう、ℝ との共通部分に）
fn equal_intervals(text: &str) -> Option<String> {
    use crate::views::set_of_sets::{interval, outside};
    let t = text.trim();
    let signs = outside(t, |c| matches!(c, '=' | '≠'));
    let [(at, sign)] = signs.as_slice() else { return None };
    let (l, r) = (t[..*at].trim(), t[at + sign.len_utf8()..].trim());
    (l.starts_with('(') && interval(l) && (interval(r) || crate::views::matching(&r.chars().collect::<Vec<_>>(), 0).is_some_and(|e| e + 1 == r.chars().count()) && r.starts_with('('))).then(|| format!("{l}∩ℝ{sign}{r}"))
}

/// 冪集合の $2^A$（$A$ は波括弧で書いた集合か、そう決めた名前。リスト $A=[1,2]$ の $2^A$ は、成分ごとの累乗のまま）
fn all_subsets(s: &Scan, k: usize, sheet: &Sheet) -> Option<(usize, String, String)> {
    let (Some(Tok::Num(two)), Some(Tok::Caret), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1), s.tok(k + 2)) else { return None };
    // 積 3·2^A・x 2^A の中は、数の累乗のつもりかもしれない
    if *two != 2.0 || matches!(k.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Num(_) | Tok::Var(_) | Tok::Star | Tok::Slash | Tok::Caret | Tok::RParen)) {
        return None;
    }
    let end = s.close(k + 2)?;
    // 掛け算の中 2^A x と、曲線の行 y = 2^A … も、数の累乗（A の値ごとの曲線）
    let head = (s.tok(0), s.tok(1));
    if matches!(s.tok(end + 1), Some(Tok::Num(_) | Tok::Var(_) | Tok::Star | Tok::Slash | Tok::Caret | Tok::LParen | Tok::Plus)) || matches!(head, (Some(Tok::Var(v)), Some(Tok::Rel(Rel::Eq))) if matches!(v.as_str(), "x" | "y" | "z")) {
        return None;
    }
    let set = s.chars(s.end(k + 2), s.start(end)).trim().to_string();
    // 画面の $A=[1,2]$ は {x ∣ x∈[1,2]} の形で届く。区間（リスト）の 2^A は、成分ごとの累乗のまま
    let range = |t: &str| t.trim().strip_prefix('⦃').and_then(|t| t.split_once('∣')).is_some_and(|(x, c)| c.trim_start().strip_prefix(x.trim()).and_then(|c| c.trim_start().strip_prefix('∈')).is_some_and(|c| c.trim_start().trim_start_matches('(').starts_with('[')));
    let braces = |t: &str| !range(t) && (crate::views::set_of_sets::braced(crate::views::set_of_sets::bare(t.trim())).is_some() || t.trim() == "∅");
    let named = || {
        let name = crate::views::set_of_sets::name_of(&set)?;
        sheet.lines.iter().filter_map(|l| l.split_once('=')).any(|(h, r)| crate::views::set_of_sets::name_of(h).as_deref() == Some(name.as_str()) && braces(r)).then_some(())
    };
    (braces(&set) || named().is_some()).then(|| (end + 1, format!(" {{cal_P}} ({set}) "), "集合 A の 2^A は、A の部分集合全部の集合（冪集合）".into()))
}

/// 字句 `k` からの略した 1 つ（終わりの字句の次と、文と、注）
fn short(s: &Scan, k: usize, sheet: &Sheet) -> Option<(usize, String, String)> {
    let opened = matches!(s.tok(k), Some(Tok::Sym('⦃')));
    let found = after_group(s, k, sheet).or_else(|| extremum(s, k, sheet)).or_else(|| without_points(s, k, sheet)).or_else(|| if opened { whole(s, k, sheet).or_else(|| nested(s, k, sheet)) } else { None });
    if let Some(found) = found {
        return Some(found);
    }
    if let Some(found) = all_subsets(s, k, sheet) {
        return Some(found);
    }
    let name = var(s.tok(k))?;
    let called = s.tok(k + 1) == Some(&Tok::LParen);
    // 上付きの 1 字 `^(t)`
    let power = |j: usize| match (s.tok(j), s.tok(j + 1), s.tok(j + 3)) {
        (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::RParen)) => s.tok(j + 2),
        _ => None,
    };
    let function = |j: usize| var(s.tok(j)).and_then(|f| sheet.functions().get(f)).map(|f| f.0.clone());
    let place = |j: usize| s.tok(j + 1) == Some(&Tok::LParen);
    match name {
        "D" if !given(sheet, "D") => {
            // D_x f(x)・D_x^2 f(x)・D^2 f(x)
            let (by, next) = if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) && s.close(k + 2) == Some(k + 4) {
                (Some(var(s.tok(k + 3)).filter(|v| matches!(*v, "x" | "y" | "z" | "t"))?.to_string()), k + 5)
            } else {
                (None, k + 1)
            };
            let order = match power(next) {
                Some(Tok::Num(n)) if *n >= 1.0 && *n <= 20.0 && n.fract() == 0.0 => Some(*n as u32),
                Some(_) => return None,
                None => None,
            };
            let at = if order.is_some() { next + 4 } else { next };
            let args = function(at).filter(|a| a.len() == 1 && place(at))?;
            if by.is_none() && order.is_none() {
                return None;
            }
            let (v, n) = (by.unwrap_or_else(|| args[0].clone()), order.unwrap_or(1));
            let up = |n: u32| if n == 1 { String::new() } else { format!("^{n}") };
            let text = if n == 1 { format!(" @diff({v}) ") } else { format!(" @diff({v},{n}) ") };
            Some((at, text, format!("D は微分: d{0}/d{v}{0}", up(n))))
        }
        "frak_R" | "frak_I" if called && !given(sheet, name) => {
            let (text, letter) = if name == "frak_R" { ("Re", "実部") } else { ("Im", "虚部") };
            Some((k + 1, format!(" {text} "), format!("{} は{letter}", if name == "frak_R" { "ℜ" } else { "ℑ" })))
        }
        "Ln" if !given(sheet, "Ln") => Some((k + 1, "{Log}".into(), "Ln は、対数の主値 Log".into())),
        // Tr(A)（A は行列の行）
        "Tr" if called => {
            let end = s.close(k + 1)?;
            let inner = Scan::new(&s.chars(s.end(k + 1), s.start(end)))?;
            let matrix = |n: &String| sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| crate::views::set_of_sets::name_of(h).as_deref() == Some(n.as_str()) && r.trim_start().starts_with('⟦')));
            let own = sheet.others.iter().any(|l| l.trim_start().starts_with("{Tr}") && l.contains('=') && l.trim() != s.chars(0, s.len()).trim());
            (!own && !inner.names().is_empty() && inner.names().iter().any(matrix)).then(|| (k + 1, " @tr ".into(), String::new()))
        }
        "frac" if called && !given(sheet, "frac") => {
            let end = s.close(k + 1)?;
            let inner = s.chars(s.end(k + 1), s.start(end));
            Some((end + 1, format!("(({inner})-floor({inner}))"), "frac(x) は小数部分 x − ⌊x⌋".into()))
        }
        "Vol" if called && s.tok(k + 2) == Some(&Tok::Sym('⦃')) && !given(sheet, "Vol") => {
            let end = s.close(k + 1)?;
            Some((end + 1, format!("abs({})", s.chars(s.end(k + 1), s.start(end))), "Vol(A) は A の体積（平面の集合なら面積）".into()))
        }
        "E" if s.tok(k + 1) == Some(&Tok::LBracket) && !given(sheet, "E") => {
            let end = s.close(k + 1)?;
            let inner = Scan::new(&s.chars(s.end(k + 1), s.start(end)))?;
            let random = |n: &String| sheet.lines.iter().any(|l| l.split_once('∼').is_some_and(|(h, _)| h.split(',').any(|p| crate::views::set_of_sets::name_of(p).as_deref() == Some(n.as_str()))));
            inner.names().iter().any(random).then(|| (end + 1, format!("@mean({})", s.chars(s.end(k + 1), s.start(end))), "E[ ] は期待値".into()))
        }
        "d" if called && !given(sheet, "d") => {
            let end = s.close(k + 1)?;
            let args = s.arguments(k + 1, end);
            let [p, a] = args.as_slice() else { return None };
            // 数直線の点 x と開いた区間 (0, 1) の距離は、閉じた区間との距離と同じ
            let letter = crate::views::set_of_sets::name_of(p).is_some_and(|n| n.chars().count() == 1 && n.starts_with(char::is_lowercase)) && !given(sheet, p);
            let interval = a.strip_prefix('(').and_then(|r| r.strip_suffix(')')).filter(|r| letter && !r.contains('(') && crate::views::set_of_sets::split(r, |c| c == ',').len() == 2);
            let a = match interval {
                Some(r) => format!("[{r}]"),
                // 商の類どうしの距離 d([p]_X,[q]_X) は、類の行の読み
                None if is_set(a, sheet) && !p.trim_start().starts_with('[') && !a.contains("]_") => a.clone(),
                None => return None,
            };
            Some((end + 1, format!(" @dist({p},{a}) "), "d(p, A) は、点 p から集合 A までの距離".into()))
        }
        "B" if called && k > 0 && s.tok(k - 1) == Some(&Tok::Sym('∼')) && !given(sheet, "B") => {
            let end = s.close(k + 1)?;
            let args = s.arguments(k + 1, end);
            let [n, p] = args.as_slice() else { return None };
            let number = |t: &str| t.parse::<f64>().ok();
            let count = number(n).is_none_or(|v| v >= 1.0 && v.fract() == 0.0);
            let chance = number(p).is_none_or(|v| (0.0..=1.0).contains(&v));
            (count && chance && (number(n).is_some() || number(p).is_some() || (n.trim(), p.trim()) == ("n", "p"))).then(|| (k + 1, "{Bin}".into(), format!("B({n}, {p}) は二項分布")))
        }
        n => {
            let matrix = sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| crate::views::set_of_sets::name_of(h).as_deref() == Some(n) && r.trim_start().starts_with('⟦')));
            // 転置を A' と書く本もある（行列の関数の導関数 U'(t) は、後ろに括弧が来る）
            if matrix && s.tok(k + 1) == Some(&Tok::Prime) && !matches!(s.tok(k + 2), Some(Tok::Prime | Tok::LParen)) && s.names().iter().all(|n| n != "t") {
                let shown = crate::expand::screen_name(n);
                return Some((k + 2, format!("{}^(T)", crate::generic::body::written(n)), format!("{shown}' は {shown} の転置")));
            }
            let (mark, by, what) = match power(k + 1).and_then(|t| var(Some(t)))? {
                "t" => ("T", "t", "転置"),
                "H" => ("†", "H", "随伴（共役転置）"),
                _ => return None,
            };
            let shown = crate::expand::screen_name(n);
            (matrix && !given(sheet, by)).then(|| (k + 5, format!("{}^({mark})", crate::generic::body::written(n)), format!("{shown}^{by} は {shown} の{what}")))
        }
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut text = line.to_string();
    // 行の全体を括弧で包んだ文 (2∣4)
    let wrapped = line.trim().strip_prefix('(').and_then(|r| r.strip_suffix(')')).filter(|_| crate::views::set_of_sets::matching(line.trim()) == Some(line.trim().len() - 1));
    if let Some(inner) = wrapped.filter(|r| !crate::views::set_of_sets::outside(r, |c| c == '∣').is_empty() && crate::views::set_of_sets::outside(r, |c| c == ',').is_empty()) {
        text = inner.trim().to_string();
    }
    if let Some(new) = equal_intervals(&text) {
        return Ok(Some(new));
    }
    if line.contains("@int") {
        if let Some(new) = integrands(&text, &[], sheet, notes) {
            text = new;
        }
    }
    let marks = ["'", "D_(", "D^(", "{frak_", "{Ln}", "{frac}", "{Vol}", "{Tr}", "E[", "^(t)", "^(H)", "∼B(", "]^(", "⦄'", "⦄ '", "2^(", ")^(", ") ^(", "d(", "supof(", "infof(", "maxof(", "minof(", "∖⦃", "∖ ⦃", "gcd", "@forall(", "conj(", "@cl("];
    if marks.iter().any(|m| text.contains(m)) {
        if let Some(s) = Scan::new(&text) {
            let (mut out, mut from, mut k) = (String::new(), 0, 0);
            while k < s.len_tokens() {
                let Some((end, new, note)) = short(&s, k, sheet) else {
                    k += 1;
                    continue;
                };
                out += &s.chars(from, s.start(k));
                out += &new;
                from = s.end(end - 1);
                k = end;
                if !note.is_empty() {
                    say(notes, note);
                }
            }
            if from > 0 {
                text = out + &s.chars(from, s.len());
            }
        }
    }
    Ok((text != line).then_some(text))
}
