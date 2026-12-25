//! 教科書の短い書き方を、定義のままの書き方に開く段（文書 42 の ST10）。
//!
//! | 書き方 | 開いた文 |
//! |---|---|
//! | 作用素 $Tf(x)=\int_0^xf(t)\,dt$ の行と、$T\sin$・$TTf$・$T^2f(x)$・$(Tf)(x)$ | `T(f)(x)=…`・`T(sin)`・`T(T(f))`（一般の定義の呼び出し） |
//! | 主値 $\operatorname{Log}z$ | `ln z`（複素数の対数の、虚部が $(-\pi,\pi]$ の枝） |
//! | 台を書かない $\{z\mid\operatorname{Im}z>0\}$（実部・虚部・偏角を使う） | $\{z\in\mathbb C\mid\dots\}$（実数の集合と読むと空になる） |
//! | 零化する集合 $\{v\in\mathbb R^2\mid Bv=0\}$（$B$ は数の行列） | `@ker(B)`（読む行だけ） |
//! | 類の集合の中の、範囲を書かない $\exists b$ | 同じ $\mathbb Z/n\mathbb Z$ を動く $\exists b\in\mathbb Z/n\mathbb Z$ |
//! | 名前どうしの等式 $w(u,v)=-w(v,u)$・$f\circ g=g\circ f$（[`super::laws`]） | $\forall$ を付けた文 |
//!
//! 名前や式の形は決めておかない: 作用素は「大文字 1 つと小文字 1 つを並べた頭で、右辺がその小文字を関数に使う行」で見つける。
//! 読んだ決まりは行の注に出す（[`take`] を [`super::open`] が受け取る）

use std::cell::RefCell;

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::{split_outside, written};

/// 読む行ごとの、注と、文から消えた名前
#[derive(Debug, Clone, Default)]
pub(crate) struct Told {
    pub notes: Vec<String>,
    pub names: Vec<String>,
}

thread_local! {
    static TOLD: RefCell<Vec<Told>> = const { RefCell::new(Vec::new()) };
}

/// 読む行の注（1 回だけ渡す）
pub(super) fn take() -> Vec<Told> {
    TOLD.with(|t| std::mem::take(&mut *t.borrow_mut()))
}

/// 式の一覧と読む行を開く。変わらなければ None
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    TOLD.with(|t| t.borrow_mut().clear());
    let own: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let mut told: Vec<Told> = vec![Told::default(); rows.len()];
    let mut now = own.clone();

    // 1 つだけの波括弧の読み
    let sheet: Vec<String> = lines.iter().chain(&own).cloned().collect();
    lines.iter_mut().chain(now.iter_mut()).for_each(|l| *l = super::braces::open(l, &sheet).unwrap_or_else(|| l.clone()));

    let operators = Operators::read(&lines, &own, params);
    if let Some(o) = &operators {
        lines.iter_mut().for_each(|l| *l = o.line(l).unwrap_or_else(|| l.clone()));
        for (k, r) in now.iter_mut().enumerate() {
            if let Some(t) = o.row(r) {
                told[k].names.extend(o.used(r));
                *r = t;
            }
        }
    }
    if !lines.iter().chain(&own).any(|l| defines(l)) {
        lines.iter_mut().for_each(|l| *l = l.replace("{Log}", " ln "));
        for (k, r) in now.iter_mut().enumerate().filter(|(_, r)| r.contains("{Log}")) {
            *r = principal(&r.replace("{Log}", " ln "), &lines, params);
            told[k].notes.push("Log は主値（虚部が −π より大きく π 以下の対数）です。負の実数では虚部が π になり、そこが切れ目です".into());
        }
    }
    lines.iter_mut().chain(now.iter_mut()).for_each(|l| *l = complexed(l).unwrap_or_else(|| l.clone()));
    lines.iter_mut().for_each(|l| *l = ranged(l).unwrap_or_else(|| l.clone()));
    for (k, r) in now.iter_mut().enumerate() {
        if let Some(t) = ranged(r) {
            *r = t;
            told[k].notes.push("範囲を書いていない文字は、同じ剰余の集合を動くと読みました".into());
        }
        if let Some((t, notes)) = kernel(r, &lines, &own, params) {
            *r = t;
            told[k].notes.extend(notes);
        }
        if let Some((t, note)) = super::laws::read(r, &lines, params)? {
            *r = t;
            told[k].notes.push(note);
        }
    }
    let changed = now != own;
    if changed {
        rows.iter_mut().zip(&now).zip(&own).filter(|((_, n), o)| n != o).for_each(|((r, n), _)| *r = n.clone());
        TOLD.with(|t| *t.borrow_mut() = told);
    }
    let out = lines.join("\n");
    Ok((changed || out != src.lines().map(str::trim).collect::<Vec<_>>().join("\n")).then_some(out))
}

/// Log を自分で決めた行 `Log(x)=…` か（右辺が Log を使う行は、Log についての文）
fn defines(line: &str) -> bool {
    line.trim_start().starts_with("{Log}") && super::laws::head(line).is_some_and(|h| h.name == "Log" && !h.body.contains("{Log}"))
}

// ---------------------------------------------------------------------------
// 作用素
// ---------------------------------------------------------------------------

struct Operators {
    /// 作用素の名前と、関数の仮引数・値の仮引数の文字
    names: Vec<(String, String, String)>,
    /// 極限・積分・微分を使わない作用素（等式は「どの x でも」の判定へ。使うものは、式のまま計算する道がもう「どの x でも」と読む）
    plain: Vec<String>,
    /// 式の一覧の関数の名前
    functions: Vec<String>,
}

/// 定義の頭 `Tf(x)=…`・`(Tf)(x)=…` の (T, f, x)
fn operator_head(line: &str) -> Option<(String, String, String, String)> {
    let s = Scan::new(line)?;
    let wrapped = s.tok(0) == Some(&Tok::LParen);
    let at = usize::from(wrapped);
    let (Tok::Var(t), Tok::Var(f)) = (s.tok(at)?, s.tok(at + 1)?) else { return None };
    let open = at + 2 + usize::from(wrapped);
    if wrapped && s.tok(at + 2) != Some(&Tok::RParen) {
        return None;
    }
    let (Some(Tok::LParen), Some(Tok::Var(x)), Some(Tok::RParen), Some(Tok::Rel(Rel::Eq))) = (s.tok(open), s.tok(open + 1), s.tok(open + 2), s.tok(open + 3)) else { return None };
    let upper = t.chars().count() == 1 && t.starts_with(|c: char| c.is_uppercase());
    let lower = f.chars().next().is_some_and(char::is_lowercase) && crate::expand::callable(f);
    let body = s.from(open + 4);
    // 右辺が f を関数として使う（f(t)・f'・積分の中の f）
    let uses = Scan::new(&body)?.uses(f).next().is_some();
    (upper && lower && uses && t != f && f != x).then(|| (t.clone(), f.clone(), x.clone(), body))
}

impl Operators {
    fn read(lines: &[String], own: &[String], params: &Params) -> Option<Operators> {
        let mut names: Vec<(String, String, String)> = Vec::new();
        let mut plain: Vec<String> = Vec::new();
        let simple = |body: &str| !["@int", "@lim", "@diff", "@sum", "@prod", "'"].iter().any(|w| body.contains(w));
        for (t, f, x, body) in lines.iter().chain(own).filter_map(|l| operator_head(l)) {
            if simple(&body) && !plain.contains(&t) {
                plain.push(t.clone());
            }
            if !params.contains_key(&t) && !names.iter().any(|n| n.0 == t) {
                names.push((t, f, x));
            }
        }
        // T(f)(x)=… と書いた作用素にも、T\sin・TTf を
        for s in lines.iter().chain(own).filter_map(|l| Scan::new(l)) {
            let (Some(Tok::Var(t)), Some(Tok::LParen), Some(Tok::Var(f)), Some(Tok::RParen), Some(Tok::LParen), Some(Tok::Var(x)), Some(Tok::RParen), Some(Tok::Rel(Rel::Eq))) = (s.tok(0), s.tok(1), s.tok(2), s.tok(3), s.tok(4), s.tok(5), s.tok(6), s.tok(7)) else { continue };
            if t.starts_with(|c: char| c.is_uppercase()) && !params.contains_key(t) && !names.iter().any(|n| n.0 == *t) {
                names.push((t.clone(), f.clone(), x.clone()));
                if simple(&s.from(8)) {
                    plain.push(t.clone());
                }
            }
        }
        if names.is_empty() {
            return None;
        }
        // 名前がほかの行で別に決まっていれば、作用素でない
        names.retain(|n| !lines.iter().any(|l| Scan::new(l).is_some_and(|s| matches!(s.tok(0), Some(Tok::Var(v)) if *v == n.0) && s.tok(1) == Some(&Tok::Rel(Rel::Eq)))));
        let functions = lines.iter().chain(own).filter_map(|l| super::laws::head(l).map(|h| h.name)).collect();
        (!names.is_empty()).then_some(Operators { names, plain, functions })
    }

    fn operator(&self, t: Option<&Tok>) -> Option<&(String, String, String)> {
        if let Some(Tok::Var(v)) = t { self.names.iter().find(|n| n.0 == *v) } else { None }
    }

    /// 行が使う作用素の名前
    fn used(&self, line: &str) -> Vec<String> {
        Scan::new(line).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| self.names.iter().any(|x| x.0 == *n) || self.functions.contains(n)).collect()
    }

    /// 字句 `k` の作用素から始まる当てはめ `T sin`・`TTf`・`T^(2)f`・`T(…)` の文と、次の字句
    fn applied(&self, s: &Scan, k: usize) -> Option<(String, usize)> {
        let (name, dummy, _) = self.operator(s.tok(k))?;
        let mut j = k + 1;
        let mut times = 1;
        if let (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Num(n)), Some(Tok::RParen)) = (s.tok(j), s.tok(j + 1), s.tok(j + 2), s.tok(j + 3)) {
            if n.fract() != 0.0 || !(1.0..=16.0).contains(n) {
                return None;
            }
            times = *n as usize;
            j += 4;
        }
        let (mut out, next) = match s.tok(j)? {
            Tok::Func(_) => (s.chars(s.start(j), s.end(j)).trim().to_string(), j + 1),
            Tok::Var(v) if self.operator(Some(&Tok::Var(v.clone()))).is_some() => self.applied(s, j)?,
            Tok::Var(v) if v == dummy || self.functions.contains(v) => (written(v), j + 1),
            Tok::LParen => {
                let end = s.close(j)?;
                let inner = s.chars(s.end(j), s.start(end));
                (self.line(&inner).unwrap_or(inner).trim().to_string(), end + 1)
            }
            _ => return None,
        };
        // 後ろに積が続く T\sin 2x は、どこまでが関数か決まらない
        if !matches!(s.tok(next), None | Some(Tok::RParen | Tok::Comma | Tok::LParen | Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Prime | Tok::RBracket)) {
            return None;
        }
        for _ in 0..times {
            out = format!("{}({out})", written(name));
        }
        Some((out, next))
    }

    /// 行の中の当てはめを、全部開いた文
    fn line(&self, line: &str) -> Option<String> {
        if let Some((t, f, x, body)) = operator_head(line).filter(|h| self.names.iter().any(|n| n.0 == h.0 && n.1 == h.1)) {
            let body = self.inside(&body).unwrap_or(body);
            return Some(format!("{}({})({})={body}", written(&t), written(&f), written(&x)));
        }
        self.inside(line)
    }

    fn inside(&self, line: &str) -> Option<String> {
        let s = Scan::new(line)?;
        let mut out = String::new();
        let mut from = 0;
        let mut k = 0;
        while k < s.len_tokens() {
            // (Tf)(x) の外側の括弧は要らない
            let wrapped = s.tok(k) == Some(&Tok::LParen) && !(k > 0 && matches!(s.tok(k - 1), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_) | Tok::Sub | Tok::Caret)));
            let start = k + usize::from(wrapped);
            if let Some((t, next)) = self.operator(s.tok(start)).and_then(|_| self.applied(&s, start)) {
                let closes = wrapped && s.tok(next) == Some(&Tok::RParen) && s.tok(next + 1) == Some(&Tok::LParen);
                if !wrapped || closes {
                    let next = next + usize::from(closes);
                    out.push_str(&s.chars(from, s.start(k)));
                    out.push_str(&t);
                    from = if next < s.len_tokens() { s.start(next) } else { s.len() };
                    k = next;
                    continue;
                }
            }
            k += 1;
        }
        out.push_str(&s.chars(from, s.len()));
        (out != line).then_some(out)
    }

    /// 掛け算やずらしだけの作用素の等式 `M cos (x)=x cos(x)` を、「どの x でも」の文に
    fn everywhere(&self, s: &Scan, start: usize, text: &str) -> Option<String> {
        let Some(Tok::Var(name)) = s.tok(start) else { return None };
        // Mf(x)=x f(x) そのものは定義
        let defines = operator_head(text).is_some() || self.names.iter().any(|(t, f, _)| t == name && !self.functions.contains(f) && s.tok(start + 1) == Some(&Tok::Var(f.clone())) || t == name && s.tok(start + 1) == Some(&Tok::LParen) && s.tok(start + 2) == Some(&Tok::Var(f.clone())));
        if !self.plain.contains(name) || defines {
            return None;
        }
        let (_, next) = self.applied(s, start)?;
        let open = next + start;
        let (Some(Tok::LParen), Some(Tok::Var(x)), Some(Tok::RParen), Some(Tok::Rel(Rel::Eq))) = (s.tok(open), s.tok(open + 1), s.tok(open + 2), s.tok(open + 3)) else { return None };
        (x.chars().count() == 1 && !s.from(open + 4).contains(['=', '<', '>', '∈', ','])).then(|| format!("@forall({x}∈ℝ) {text}"))
    }

    /// 読む行。関数だけの行 `T\sin` は、そのグラフ `y=T(sin)(x)`
    fn row(&self, line: &str) -> Option<String> {
        let s = Scan::new(line)?;
        let new = self.line(line);
        let text = new.as_deref().unwrap_or(line);
        let start = usize::from(s.tok(0) == Some(&Tok::LParen));
        if self.operator(s.tok(start)).is_some() {
            let whole = self.applied(&s, 0).is_some_and(|(_, n)| n == s.len_tokens());
            // T(sin) まで。もう (x) の付いた値の行・T だけの行は、そのまま
            if whole {
                return Some(format!("y={text}(x)"));
            }
            if let Some(t) = self.everywhere(&s, start, text) {
                return Some(t);
            }
        }
        new
    }
}

// ---------------------------------------------------------------------------
// 主値の対数の等式
// ---------------------------------------------------------------------------

/// `ln` に直した行: 文字の無い等式は両辺を複素数の値として比べ、文字のある等式は「どの複素数でも」の文に
fn principal(line: &str, lines: &[String], params: &Params) -> String {
    let Some(s) = Scan::new(line) else { return line.into() };
    if line.trim_start().starts_with('@') || s.outside(|t| matches!(t, Tok::Sym('∀' | '∃' | '⇒' | '⇔' | '∧' | '∨' | '∈') | Tok::Comma)) {
        return line.into();
    }
    let relation = |t: &Tok| *t == Tok::Rel(Rel::Eq) || *t == Tok::Sym('≠');
    let Some(at) = s.find_outside(relation) else { return line.into() };
    let known = |n: &String| params.contains_key(n) || lines.iter().any(|l| super::laws::left_name(l).as_deref() == Some(n));
    let free: Vec<String> = s.names().into_iter().filter(|n| !known(n)).collect();
    let (left, right) = (s.until(at), s.from(at + 1));
    let bare = |t: &str| Scan::new(t).is_some_and(|s| s.len_tokens() == 1 && matches!(s.tok(0), Some(Tok::Var(_))));
    if free.is_empty() {
        // 実数の値を求める道に入らないように、複素数の式にする
        return format!("({left})+0i{}{right}", s.chars(s.start(at), s.end(at)));
    }
    // y=Log x はグラフ
    if bare(&left) || bare(&right) && !left.contains("ln") || free.iter().any(|n| n.chars().count() > 1) {
        return line.into();
    }
    let heads: String = free.iter().map(|n| format!("@forall({n}∈ℂ∖⦃0⦄) ")).collect();
    format!("{heads}{}", line.trim())
}

// ---------------------------------------------------------------------------
// 類の集合の中の、範囲の無い ∃
// ---------------------------------------------------------------------------

/// `⦃z∣Im z>0⦄` に、台 `z∈ℂ` を。条件に実部・虚部・偏角があり、z の台が書いていないときだけ
fn complexed(line: &str) -> Option<String> {
    use crate::functions::Func;
    if !line.contains('∣') || !["Im", "Re", "arg"].iter().any(|w| line.contains(w)) {
        return None;
    }
    let s = Scan::new(line)?;
    let hit = (0..s.len_tokens()).find_map(|o| {
        let (Some(Tok::Sym('⦃')), Some(Tok::Var(z)), Some(Tok::Sym('∣'))) = (s.tok(o), s.tok(o + 1), s.tok(o + 2)) else { return None };
        let end = s.close(o)?;
        let part = |k: usize| matches!(s.tok(k), Some(Tok::Func(Func::Im | Func::Re | Func::Arg)));
        let own = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if v == z);
        let taken = (o + 3..end).any(|k| part(k) && (own(k + 1) || s.tok(k + 1) == Some(&Tok::LParen) && own(k + 2)));
        let placed = (o + 3..end).any(|k| own(k) && matches!(s.tok(k + 1), Some(Tok::Sym('∈' | '∉'))));
        let coordinate = matches!(z.as_str(), "x" | "y" | "w");
        (taken && !placed && !coordinate).then(|| (z.clone(), o + 2, end))
    });
    let (z, bar, end) = hit?;
    Some(format!("{}({}∈ℂ)∧({}){}", s.chars(0, s.end(bar)), written(&z), s.chars(s.end(bar), s.start(end)).trim(), s.chars(s.start(end), s.len())))
}

/// `⦃a∣(a∈ℤ/12ℤ)∧(@exists(b) ab=1)⦄` の b に、a と同じ範囲を
fn ranged(line: &str) -> Option<String> {
    if !line.contains("∈ℤ/") || !["@exists(", "@forall("].iter().any(|q| line.contains(q)) {
        return None;
    }
    let s = Scan::new(line)?;
    let mut out = String::new();
    let mut from = 0;
    for k in 0..s.len_tokens() {
        let quantifier = matches!(s.tok(k), Some(Tok::Op(o)) if o == "exists" || o == "forall");
        let (true, Some(Tok::LParen), Some(Tok::Var(b)), Some(Tok::RParen)) = (quantifier, s.tok(k + 1), s.tok(k + 2), s.tok(k + 3)) else { continue };
        // 囲む集合の、類を動く文字と範囲
        let Some((a, ring)) = s.around(k).into_iter().find_map(|o| {
            if s.tok(o) != Some(&Tok::Sym('⦃')) {
                return None;
            }
            let end = s.close(o)?;
            let inner = s.chars(s.end(o), s.start(end));
            let (_, cond) = inner.split_once('∣')?;
            split_outside(cond, '∧')?.iter().find_map(|p| {
                let t = p.text.trim();
                let t = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t);
                let (v, r) = t.split_once('∈')?;
                (r.starts_with("ℤ/") && r.ends_with('ℤ') && !r.contains(' ')).then(|| (v.trim().to_string(), r.to_string()))
            })
        }) else {
            continue;
        };
        // 文の届く所で、類と一緒に使っているときだけ
        let end = s.around(k).first().and_then(|o| s.close(*o)).unwrap_or(s.len_tokens());
        let reach = Scan::new(&s.chars(s.end(k + 3), if end < s.len_tokens() { s.start(end) } else { s.len() }))?;
        if *b == a || reach.uses(&a).next().is_none() || reach.uses(b).next().is_none() {
            continue;
        }
        out.push_str(&s.chars(from, s.start(k + 3)));
        out.push_str(&format!("∈{ring}"));
        from = s.start(k + 3);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

// ---------------------------------------------------------------------------
// Bv = 0 の集合
// ---------------------------------------------------------------------------

/// `⦃v∣(v∈ℝⁿ)∧(Bv=0)⦄` と、その定義 `N=⦃…⦄` を、核の行に
fn kernel(line: &str, lines: &[String], own: &[String], params: &Params) -> Option<(String, Vec<String>)> {
    let at = line.find('⦃')?;
    let (head, set) = line.split_at(at);
    if !(head.trim().is_empty() || head.trim().strip_suffix('=').is_some_and(|h| crate::views::set_of_sets::name_of(h).is_some())) {
        return None;
    }
    let inner = set.trim().strip_prefix('⦃')?.strip_suffix('⦄')?;
    let (v, cond) = inner.split_once('∣')?;
    let v = v.trim();
    let parts = split_outside(cond, '∧')?;
    let [place, equation] = parts.as_slice() else { return None };
    let bare = |t: &str| t.trim().strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t).trim().to_string();
    let (member, whole) = bare(&place.text).split_once('∈').map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))?;
    let factors: Vec<&str> = whole.split('×').collect();
    if member != v || v.chars().count() != 1 || factors.iter().any(|f| f.trim() != "[-∞,∞]") {
        return None;
    }
    let equation = bare(&equation.text);
    let s = Scan::new(&equation)?;
    let eq = s.find_outside(|t| *t == Tok::Rel(Rel::Eq))?;
    if !matches!(s.from(eq + 1).trim(), "0" | "{vec_0}") || eq < 2 || !matches!(s.tok(eq - 1), Some(Tok::Var(n)) if n == v) || s.uses(v).count() != 1 {
        return None;
    }
    let matrix = s.until(eq - 1).trim().trim_end_matches('*').trim().to_string();
    let mut all = lines.to_vec();
    all.extend(own.iter().cloned());
    let linear = crate::space::linear_of(&all, params, &matrix).ok()??;
    if linear.matrix.cols != factors.len() {
        return None;
    }
    let mut notes = Vec::new();
    let mut names = vec![matrix.clone()];
    // 行列をたどって、小数・スライダーがあるか
    for _ in 0..8 {
        let more: Vec<String> = lines.iter().filter_map(|l| l.split_once('=')).filter(|(a, _)| names.iter().any(|n| crate::generic::uses(n, a.trim()))).map(|(_, b)| b.trim().to_string()).filter(|b| !names.contains(b)).collect();
        if more.is_empty() {
            break;
        }
        names.extend(more);
    }
    let sliders: Vec<String> = params.iter().filter(|(p, _)| names.iter().any(|n| crate::generic::uses(n, p))).map(|(p, v)| format!("{} = {}", crate::expand::screen_name(p), crate::sig3(v.re).replace('-', "−"))).collect();
    if !sliders.is_empty() {
        notes.push(format!("{} のときの答えです", sliders.join("、")));
    } else if names.iter().any(|n| n.as_bytes().windows(3).any(|w| w[0].is_ascii_digit() && w[1] == b'.' && w[2].is_ascii_digit())) {
        notes.push("小数の係数は、書いたとおりの分数（0.1 = 1/10）として正確に計算しました".into());
    }
    let matrix = matrix.strip_prefix('(').and_then(|m| m.strip_suffix(')')).unwrap_or(&matrix).to_string();
    Some((format!("{head}@ker({matrix})"), notes))
}
