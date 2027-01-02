//! 値を決めていない文字の元（文書 42 の ST1・D1）: $X=\{a,b,c\}$ の $a$ は、数でなく「ほかのどれとも違う元」。
//!
//! 波括弧に並べた 1 文字の名前が、どの行でも決まっていなければ、文字ごとに互いに違う**目印の数**（$k+p\cdot2^{-13}$。$p$ は文字ごとに違う奇数）
//! に置き換える。所属・包含・$\cup\cap\setminus$・直積・関係・商・∀∃・冪集合は、数の有限集合の道がそのまま答える。
//! 答えの文と図の名前は [`shown`]・[`name_of`]・[`dress`] で文字に戻す。
//!
//! - 目印は元の見分けにだけ使う。計算（$a+b$）・大小（$a<b$）・数の関数（$\max X$）は断る。間接に計算した値は、目印の和や積の形を見て断る
//!   （[`strange`]。$p$ が奇数どうしなので、2 つの和・$a+1$ がほかの文字の目印に重なることは無い）
//! - ∀・∃・仮引数・関係の定義で束縛した文字は、置き換えない
//! - 値を決める行（$a=3$・スライダー・$a\in\mathbb R$）があれば、数の集合のまま
//! - 座標 $x,y,z,w$ は、文字だけを並べた集合に名前を付けた行 $X=\{x,y,z\}$ があり、一覧のどの行でも元の位置（並び・$\in X$・等号・∀∃）にしか
//!   使っていないときだけ（[`coordinate`]）。$y=x^2$・$x\in[0,1]$・$\{x\mid\dots\}$・$f(x)=x+1$ のある一覧は、今までどおり座標

use std::cell::{Cell, RefCell};

use super::body::Scan;
use crate::eval::Params;
use crate::parser::{Constant, Rel, Tok};
use crate::scene::{Act, Action, Label, Role, Scene};

/// 目印の細かさ 2⁻¹³
const FINE: f64 = 8192.0;
/// 目印を付けられる文字の数（ずれが 0.02 より小さく、図の位置では見えない）
const MOST: usize = 64;
/// 点に名前を書く図の、点の数
const LABELS: usize = 40;

struct Atom {
    name: String,
    value: f64,
    /// 書き直した文の中の数（`1.0003662109375`）と、分数で出た文（`8195/8192`）
    written: String,
    fraction: String,
}

thread_local! {
    static ATOMS: RefCell<Vec<Atom>> = const { RefCell::new(Vec::new()) };
    /// 座標の文字で決めた写像 q(x)=… の行と、名前
    static CALLED: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    /// 決まりの式の行 x⋆y=…（元でない文字で書いた）がある記号
    static RULED: RefCell<Vec<char>> = const { RefCell::new(Vec::new()) };
    /// 目印を計算した値を文にしたか
    static STRANGE: Cell<bool> = const { Cell::new(false) };
    /// これから読む行の文に並べてある文字（行の注と、数にするボタンに使う）
    static TOLD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 値の表 `f(a)=1`・`f(b)=2` の行がある名前（[`tabled`]）
    static TABLES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn any() -> bool {
    ATOMS.with(|a| !a.borrow().is_empty())
}

/// 目印の値か
pub(crate) fn is(v: f64) -> bool {
    ATOMS.with(|a| a.borrow().iter().any(|a| a.value == v))
}

/// 目印の値なら、文字の名前
pub(crate) fn name_of(v: f64) -> Option<String> {
    let hit = ATOMS.with(|a| a.borrow().iter().find(|a| a.value == v).map(|a| crate::expand::screen_name(&a.name)));
    if hit.is_none() && any() && strange(v) {
        STRANGE.with(|s| s.set(true));
    }
    hit
}

/// 目印どうし・目印と数の、和や積の形の値か
fn strange(v: f64) -> bool {
    let whole = |s: f64| (v * s).fract() == 0.0;
    whole(FINE * FINE) && !whole(64.0)
}

/// 文の中の目印を、文字に戻す
pub(crate) fn shown(text: &str) -> String {
    ATOMS.with(|a| {
        let a = a.borrow();
        if a.is_empty() || !text.contains(".0") && !text.contains("/8192") {
            return text.into();
        }
        a.iter().fold(text.to_string(), |t, a| t.replace(&a.written, &crate::expand::screen_name(&a.name)).replace(&a.fraction, &crate::expand::screen_name(&a.name)))
    })
}

/// 数だけを受ける所に渡したときの誤り（画面は、この文の頭から「a のスライダーを追加」を出す）
fn refuse(name: &str) -> String {
    let n = crate::expand::screen_name(name);
    format!("変数 '{name}' はここでは使えません（{n} は値を決めていない元なので、計算や大小には使えません。数として使うなら、{n} の値を決めてください）")
}

/// 名前が、値を決めていない文字の元になれる形か
fn letter(name: &str) -> bool {
    let mut c = name.chars();
    c.next().is_some_and(|c| c.is_ascii_lowercase()) && c.all(|c| c.is_ascii_digit()) && crate::equation::coord_index(name).is_none()
}

/// 波括弧 `open` の前の字句から、元を並べた集合を受ける所か（`span{a,b}`・`max{a,b}` の波括弧は、数やベクトルの並び）
fn collects(scan: &Scan, open: usize) -> bool {
    let mut k = open;
    if k > 0 && scan.tok(k - 1) == Some(&Tok::Sub) {
        return false;
    }
    while k > 0 && matches!(scan.tok(k - 1), Some(Tok::LParen | Tok::Comma)) {
        if scan.tok(k - 1) == Some(&Tok::Comma) {
            return true;
        }
        k -= 1;
    }
    taker(scan, k)
}

/// 括弧の始まり `k` の前の名前が、集合を集合として受けるか
fn taker(scan: &Scan, k: usize) -> bool {
    match k.checked_sub(1).and_then(|j| scan.tok(j)) {
        // conj(A) は、空間の行 (X,T) があれば閉包（文書 42 の ST6）
        Some(Tok::Func(f)) => matches!(f, crate::functions::Func::Abs | crate::functions::Func::Conj),
        Some(Tok::Op(o)) => matches!(o.as_str(), "forall" | "exists" | "unique" | "cupof" | "capof" | "bigcup" | "bigcap" | "arrow" | "cl" | "interior" | "ext" | "derived"),
        // A_({i,j}) の番号の集合
        Some(Tok::Sub) => false,
        Some(Tok::Var(n)) => n.chars().count() == 1 || n.ends_with("_P") || n == "wp" || n == "count" || n == "Top" || n.starts_with("top") || n.len() == 2 && n.ends_with(|c: char| c.is_ascii_digit()) || TABLES.with(|t| t.borrow().contains(n)),
        _ => true,
    }
}

/// 波括弧に並べた元の位置か（字句 `k` の前後がコンマか括弧。組 `(a,b)` の成分も）
fn listed(scan: &Scan, k: usize) -> bool {
    let left = k.checked_sub(1).and_then(|j| scan.tok(j));
    matches!(left, Some(Tok::Comma | Tok::LParen | Tok::Sym('⦃'))) && matches!(scan.tok(k + 1), Some(Tok::Comma | Tok::RParen | Tok::Sym('⦄')))
}

/// 字句 `k` を囲む、並べた集合の波括弧（条件 ∣ の無いもの）。間の括弧が組だけのとき
fn within(scan: &Scan, k: usize) -> Option<usize> {
    for o in scan.around(k) {
        match scan.tok(o)? {
            Tok::Sym('⦃') => {
                let end = scan.close(o)?;
                let bar = (o + 1..end).any(|j| scan.tok(j) == Some(&Tok::Sym('∣')) && scan.around(j).first() == Some(&o));
                return (!bar && collects(scan, o)).then_some(o);
            }
            Tok::LParen if o == 0 || matches!(scan.tok(o - 1), Some(Tok::Comma | Tok::LParen | Tok::Sym(_))) => {}
            _ => return None,
        }
    }
    None
}

/// 字句 `k` の名前が束縛した文字か（∀(a∈…) の頭の a も）
fn is_bound(s: &Scan, k: usize, name: &str) -> bool {
    let head = || {
        let o = *s.around(k).first()?;
        let binder = s.tok(o) == Some(&Tok::LParen) && matches!(o.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Op(q)) if super::body::binds(q));
        (binder && !(o + 1..k).any(|j| matches!(s.tok(j), Some(Tok::Sym('∈' | '⊆' | '⊂') | Tok::Rel(_))))).then_some(())
    };
    head().is_some() || s.bound_at(k).contains(name)
}

/// 行の頭で束縛した文字: `f(a)=…`・`a⋆b=…`・`a∼b⇔…`・`P(a):⇔…`
fn heads(line: &str, scan: &Scan) -> Vec<String> {
    let names = |from: usize, to: usize| (from..to).filter_map(|k| if let Some(Tok::Var(v)) = scan.tok(k) { Some(v.clone()) } else { None }).collect::<Vec<_>>();
    if line.contains('⇔') {
        if let Some((_, l, r, _)) = crate::parser::relation_head(line) {
            return [l, r].concat();
        }
    }
    let Some(eq) = scan.find_outside(|t| *t == Tok::Rel(Rel::Eq) || *t == Tok::Sym('⇔')) else { return Vec::new() };
    // 値の表の行 f(a)=1 の a は、仮引数でなく元
    if let (Some(Tok::Var(f)), Some(Tok::LParen), Some(a), Some(Tok::RParen)) = (scan.tok(0), scan.tok(1), name_at(scan, 2), scan.tok(3)) {
        if TABLES.with(|t| t.borrow().contains(f)) && ATOMS.with(|x| x.borrow().iter().any(|x| x.name == a)) {
            return Vec::new();
        }
    }
    // f({a,c})=…・f(f(a))=… の中は、元
    let braced = |e: usize| (2..e).any(|k| scan.tok(k) == Some(&Tok::Sym('⦃')) || matches!(scan.tok(k), Some(Tok::Var(_))) && scan.tok(k + 1) == Some(&Tok::LParen));
    if matches!(scan.tok(0), Some(Tok::Var(_))) && scan.tok(1) == Some(&Tok::LParen) && scan.close(1).is_some_and(|e| e < eq) {
        // 別の行で決めた写像の値の文 q(a)=q(b) は、定義でない
        if CALLED.with(|c| c.borrow().iter().any(|(l, n)| l != line && matches!(scan.tok(0), Some(Tok::Var(v)) if v == n))) {
            return Vec::new();
        }
        if !scan.close(1).is_some_and(braced) {
            return names(2, eq);
        }
    }
    // 番号つきの名前 C_(n)=…・A_(m,n)=…
    if matches!(scan.tok(0), Some(Tok::Var(_))) && scan.tok(1) == Some(&Tok::Sub) {
        return names(2, eq);
    }
    // 数の決め方 n+1=⦃n⦄
    if (0..eq).any(|k| matches!(scan.tok(k), Some(Tok::Plus))) && !line[..line.find('=').unwrap_or(0)].contains('⦃') {
        return names(0, eq);
    }
    // 決めた演算 a⋆b=…・(a,b)⋆(c,d)=…
    let own = (0..eq).any(|k| matches!(scan.tok(k), Some(Tok::Sym(c)) if crate::operations::is_star(*c)) || matches!(scan.tok(k), Some(Tok::Ast)));
    // 決まりの式が別の行にあれば、元だけの行 a⋆b=c・(a⋆a)⋆b=c は文
    let sign = (0..eq).find_map(|k| if let Some(Tok::Sym(c)) = scan.tok(k) { Some(*c) } else { None });
    let elements = || names(0, eq).iter().all(|n| ATOMS.with(|a| a.borrow().iter().any(|a| a.name == *n)));
    if sign.is_some_and(|c| RULED.with(|r| r.borrow().contains(&c))) && elements() {
        return Vec::new();
    }
    if own && line.split_once('=').is_some_and(|(l, _)| !l.contains('⦃')) {
        return names(0, eq);
    }
    Vec::new()
}

/// 値の表の行がある名前: $f(a)=1$ のように、元の文字 1 つを渡した値の行があり、$f(x)=\dots$・$f(a)=a^2$（右辺に仮引数）で決めていないもの
fn tabled(scans: &[(&str, Scan)], atoms: &[String]) -> Vec<String> {
    let mut found: Vec<(String, String, bool, bool)> = Vec::new();
    for (line, _) in scans {
        let Some(parts) = crate::views::split_outside(line, ',') else { continue };
        for part in parts {
            let Some(s) = Scan::new(&part.text) else { continue };
            let (Some(Tok::Var(f)), Some(Tok::LParen), Some(a), Some(Tok::RParen), Some(Tok::Rel(Rel::Eq))) = (s.tok(0), s.tok(1), name_at(&s, 2), s.tok(3), s.tok(4)) else { continue };
            let itself = (5..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == f));
            // f(X)={1,2} の X は集合
            if itself || !lettered(a) {
                continue;
            }
            let inside = (5..s.len_tokens()).any(|k| name_at(&s, k) == Some(a));
            found.push((f.clone(), a.to_string(), inside, inside && s.len_tokens() == 6));
        }
    }
    let mut out: Vec<String> = Vec::new();
    for (f, ..) in &found {
        let mine: Vec<_> = found.iter().filter(|x| x.0 == *f).collect();
        let element = mine.iter().all(|x| atoms.contains(&x.1));
        // f(a)=a だけなら、恒等写像の仮引数。ほかの元の値の行もあれば、表
        let value = mine.iter().any(|x| !x.2) || mine.iter().all(|x| x.3) && mine.iter().any(|x| x.1 != mine[0].1);
        if element && value && !out.contains(f) {
            out.push(f.clone());
        }
    }
    // 2 つ組の表 f={(a,1),(b,2)}: f(a)=f(b) の a も元
    for (line, s) in scans {
        let Some(Tok::Var(f)) = s.tok(0).filter(|_| s.tok(1) == Some(&Tok::Rel(Rel::Eq))) else { continue };
        let keys = crate::textbook::value_tables::keys(line);
        if f.starts_with(|c: char| c.is_lowercase()) && !out.contains(f) && !keys.is_empty() && keys.iter().any(|k| atoms.contains(k)) {
            out.push(f.clone());
        }
    }
    out
}

/// 式の一覧のどこかで、値・種類を決めてある名前か
fn settled(name: &str, scans: &[(&str, Scan)]) -> bool {
    let base = name.trim_end_matches(|c: char| c.is_ascii_digit());
    scans.iter().any(|(_, s)| {
        // 段・数列 v_(n+1)=… の v_0
        if base != name && matches!(s.tok(0), Some(Tok::Var(v)) if v == base) && s.tok(1).is_some_and(|t| matches!(t, Tok::Sub | Tok::Rel(Rel::Eq) | Tok::LParen)) {
            return true;
        }
        if !matches!(s.tok(0), Some(Tok::Var(v)) if v == name) {
            return false;
        }
        match s.tok(1) {
            Some(Tok::Rel(Rel::Eq)) => !matches!(s.tok(2), Some(Tok::Var(v)) if s.len_tokens() == 3 && lettered(v)),
            Some(Tok::Rel(_) | Tok::Sub | Tok::Prime) => true,
            Some(Tok::LParen) => s.close(1).is_some_and(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq))),
            Some(Tok::Sym('∈')) => matches!(s.tok(2), Some(Tok::Sym('ℝ' | 'ℤ' | 'ℕ' | 'ℚ' | 'ℂ'))),
            _ => false,
        }
    })
}

/// 計算・大小の字句か（この隣に、元は書けない）
fn reckons(t: Option<&Tok>) -> bool {
    matches!(t, Some(Tok::Plus | Tok::Minus | Tok::Slash | Tok::Star | Tok::Caret | Tok::Mod | Tok::Bang | Tok::PlusMinus | Tok::MinusPlus))
}

/// 字句が名前なら、その字（$e$・$i$ も、文字と並べれば名前）
fn name_at(s: &Scan, k: usize) -> Option<&str> {
    match s.tok(k)? {
        Tok::Var(v) => Some(v),
        Tok::Const(Constant::E) => Some("e"),
        Tok::Const(Constant::I) => Some("i"),
        _ => None,
    }
}

/// 定数の $e$・$i$ が、どの行でも元の位置（並び・∈ などの隣）にだけあるか。$e^x$・$2i$ のように計算に使っていれば数
fn only_listed(name: &str, scans: &[(&str, Scan)]) -> bool {
    let edge = |t: Option<&Tok>| matches!(t, None | Some(Tok::Comma | Tok::LParen | Tok::RParen | Tok::Rel(Rel::Eq) | Tok::Sym(_)));
    scans.iter().all(|(_, s)| (0..s.len_tokens()).filter(|&k| name_at(s, k) == Some(name)).all(|k| edge(k.checked_sub(1).and_then(|j| s.tok(j))) && edge(s.tok(k + 1)) && !matches!((k.checked_sub(2).and_then(|j| s.tok(j)), k.checked_sub(1).and_then(|j| s.tok(j))), (Some(Tok::Func(_)), Some(Tok::LParen)))))
}

/// 座標の文字 `name` を、元として読むか。`sets` は、文字だけを並べた集合の名前
fn coordinate(name: &str, scans: &[(&str, Scan)], sets: &[String]) -> bool {
    let finite = |s: &Scan, k: usize| match s.tok(k) {
        Some(Tok::Var(n)) => sets.contains(n),
        Some(Tok::LParen) => s.tok(k + 1) == Some(&Tok::Sym('⦃')) || matches!(s.tok(k + 1), Some(Tok::Var(n)) if sets.contains(n)),
        Some(Tok::Sym('⦃')) => s.close(k).is_some_and(|e| !(k..e).any(|j| s.tok(j) == Some(&Tok::Sym('∣')))),
        _ => false,
    };
    !sets.is_empty()
        && scans.iter().all(|(_, s)| {
            // 点の集まり {(x,y)∣…}・{x∣…} の文字
            let gathered = (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Sym('∣'))).any(|bar| s.around(bar).first().is_some_and(|&o| s.uses(name).any(|k| o < k && k < bar)));
            !gathered
                && s.uses(name).all(|k| {
                    let left = k.checked_sub(1).and_then(|j| s.tok(j));
                    let edge = |t: Option<&Tok>| matches!(t, None | Some(Tok::Comma | Tok::LParen | Tok::RParen | Tok::Rel(Rel::Eq) | Tok::Sym(_)));
                    // x∈[0,1]・x∈ℝ は座標。(x,y)∈R は、組の外の ∈
                    let place = s.tok(k + 1) != Some(&Tok::Sym('∈' )) || finite(s, k + 2);
                    // sin(x)・sqrt(x) の中
                    let function = matches!(left, Some(Tok::LParen | Tok::Comma)) && s.around(k).first().and_then(|o| o.checked_sub(1)).is_some_and(|j| matches!(s.tok(j), Some(Tok::Func(_))));
                    edge(left) && edge(s.tok(k + 1)) && place && !function
                })
                // x=3・y=1 は、座標の直線
                && !(s.len_tokens() > 2 && matches!(s.tok(0), Some(Tok::Var(v)) if v == name) && s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && !matches!(s.tok(2), Some(Tok::Var(v)) if s.len_tokens() == 3 && lettered(v)))
        })
}

/// 1 文字（座標も）か、数字の付いた文字
fn lettered(name: &str) -> bool {
    let mut c = name.chars();
    c.next().is_some_and(|c| c.is_ascii_lowercase()) && c.all(|c| c.is_ascii_digit())
}

/// 文字だけを 2 つ以上並べた集合に名前を付けた行 `X=(⦃x,y,z⦄)` の名前
fn letter_sets(scans: &[(&str, Scan)]) -> Vec<String> {
    scans
        .iter()
        .filter_map(|(_, s)| {
            let (Some(Tok::Var(n)), Some(Tok::Rel(Rel::Eq))) = (s.tok(0), s.tok(1)) else { return None };
            let open = if s.tok(2) == Some(&Tok::LParen) { 3 } else { 2 };
            let end = (s.tok(open) == Some(&Tok::Sym('⦃'))).then(|| s.close(open))??;
            let items = open + 1..end;
            let plain = items.len() >= 3 && items.clone().all(|k| if (k - open) % 2 == 1 { matches!(s.tok(k), Some(Tok::Var(v)) if lettered(v)) } else { s.tok(k) == Some(&Tok::Comma) });
            let upper = n.chars().next().is_some_and(char::is_uppercase);
            (plain && upper && end + 1 + (open - 2) == s.len_tokens()).then(|| n.clone())
        })
        .collect()
}

/// 目印を付ける文字（書いてある順）
fn letters(scans: &[(&str, Scan)], params: &Params) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut counted: Vec<String> = Vec::new();
    let named = letter_sets(scans);
    let coordinates: Vec<&str> = ["x", "y", "z", "w"].into_iter().filter(|c| !named.is_empty() && !params.contains_key(*c) && coordinate(c, scans, &named)).collect();
    // {x,y} の片方だけが座標のままでは、集合が 1 つの種類にならない
    let clear = scans.iter().filter(|(_, s)| matches!(s.tok(0), Some(Tok::Var(n)) if named.contains(n))).all(|(_, s)| (2..s.len_tokens()).all(|k| !matches!(s.tok(k), Some(Tok::Var(v)) if crate::equation::coord_index(v).is_some() && !coordinates.contains(&v.as_str()))));
    let letter = |v: &str| letter(v) || clear && coordinates.contains(&v);
    for (line, s) in scans.iter().filter(|(l, _)| l.contains('⦃')) {
        let head = heads(line, s);
        for k in 0..s.len_tokens() {
            let name = match s.tok(k) {
                Some(Tok::Var(v)) if letter(v) && !head.contains(v) => v.clone(),
                Some(Tok::Const(_)) => match name_at(s, k) {
                    Some(n) => n.to_string(),
                    None => continue,
                },
                _ => continue,
            };
            if within(s, k).is_none() || is_bound(s, k, &name) {
                continue;
            }
            if !listed(s, k) {
                counted.push(name);
            } else if !out.contains(&name) {
                out.push(name);
            }
        }
    }
    // {a, a+1} の a は数
    out.retain(|n| !counted.contains(n) && !params.contains_key(n) && !settled(n, scans));
    // e・i は、ほかの文字と並べたときだけ
    let constant = |n: &str| matches!(n, "e" | "i");
    let alone = out.iter().all(|n| constant(n));
    out.retain(|n| !constant(n) || !alone && only_listed(n, scans));
    // 媒介変数の名前だけの波括弧 {t}・{(t,t²)} は、今までの読み
    if out.iter().all(|n| crate::equation::is_param_var(n)) && out.len() < 2 {
        out.clear();
    }
    out.truncate(MOST);
    out
}

/// 波括弧に書いた数の、いちばん大きいもの（目印を、書いてある数の右に置く）
fn beyond(scans: &[(&str, Scan)]) -> f64 {
    let numbers = scans.iter().filter(|(l, _)| l.contains('⦃')).flat_map(|(_, s)| (0..s.len_tokens()).filter(|&k| listed(s, k)).filter_map(|k| if let Some(Tok::Num(v)) = s.tok(k) { Some(*v) } else { None }));
    numbers.filter(|v| *v < 1e6).fold(0.0, f64::max).ceil()
}

/// 行の文字を目印の数に置き換えた文。束縛した所はそのまま
fn replaced(line: &str, s: &Scan) -> String {
    let head = heads(line, s);
    ATOMS.with(|atoms| {
        let atoms = atoms.borrow();
        let mut out = String::new();
        let mut from = 0;
        for k in 0..s.len_tokens() {
            let Some(v) = name_at(s, k) else { continue };
            let Some(a) = atoms.iter().find(|a| a.name == v && !head.iter().any(|h| h == v)) else { continue };
            if is_bound(s, k, v) {
                continue;
            }
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&a.written);
            from = s.start(k) + if s.chars(s.start(k), s.len()).starts_with(v) { v.chars().count() } else { s.end(k) - s.start(k) };
        }
        out.push_str(&s.chars(from, s.len()));
        out
    })
}

/// これから読む行で、文字の元を数として使っていれば、その誤り
fn misused(line: &str, s: &Scan, scans: &[(&str, Scan)]) -> Option<String> {
    let own: Vec<String> = ATOMS.with(|a| a.borrow().iter().map(|a| a.name.clone()).collect());
    let head = heads(line, s);
    let atom = |s: &Scan, k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if own.contains(v));
    // 文字の元を並べた集合の名前と、その 1 つ目の文字
    let sets: Vec<(String, String)> = scans
        .iter()
        .filter_map(|(l, s)| {
            let Some(Tok::Var(n)) = s.tok(0).filter(|_| s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && l.contains('⦃')) else { return None };
            let k = (2..s.len_tokens()).find(|&k| atom(s, k) && s.around(k).iter().filter(|o| s.tok(**o) == Some(&Tok::Sym('⦃'))).count() == 1 && s.around(k).iter().all(|o| s.tok(*o) != Some(&Tok::LParen) || *o == 2))?;
            if let Some(Tok::Var(v)) = s.tok(k) { Some((n.clone(), v.clone())) } else { None }
        })
        .collect();
    let ordered = scans.iter().any(|(l, _)| l.contains('⇔') && crate::parser::relation_head(l).is_some_and(|r| ["≤", "<", "≥", ">", "<=", ">="].contains(&r.0.as_str())));
    let compares = |t: Option<&Tok>| !ordered && matches!(t, Some(Tok::Rel(Rel::Lt | Rel::Le | Rel::Gt | Rel::Ge)));
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let (left, right) = (k.checked_sub(1).and_then(|j| s.tok(j)), s.tok(k + 1));
        // 元: 文字と、X を動く x
        let moving = || {
            (0..s.len_tokens()).find_map(|j| {
                let over = matches!((s.tok(j), s.tok(j + 1)), (Some(Tok::Var(n)), Some(Tok::Sym('∈'))) if n == v);
                if !over { return None; }
                if let Some(Tok::Var(n)) = s.tok(j + 2) { sets.iter().find(|x| x.0 == *n).map(|x| x.1.clone()) } else { None }
            })
        };
        let element = if own.contains(v) && !head.contains(v) && !is_bound(s, k, v) { Some(v.clone()) } else { moving() };
        if let Some(a) = element {
            let beside = |t: Option<&Tok>| matches!(t, Some(Tok::Var(_) | Tok::Num(_) | Tok::Const(_)));
            let function = left == Some(&Tok::LParen) && k > 1 && matches!(s.tok(k - 2), Some(Tok::Func(_) | Tok::Recip(..)));
            // 決めた演算の冪 a^(⋆3) は、数の計算でない
            let repeated = right == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && matches!(s.tok(k + 3), Some(Tok::Sym(c)) if crate::operations::signed(*c));
            if reckons(left) || reckons(right) && !repeated || compares(left) || compares(right) || beside(left) || beside(right) || function {
                return Some(refuse(&a));
            }
        }
        // 集合: 数の並びとして受ける所・ずらし
        if let Some((_, a)) = sets.iter().find(|x| x.0 == *v) {
            let sum = |t: Option<&Tok>| matches!(t, Some(Tok::Plus | Tok::Minus | Tok::Star | Tok::Num(_)));
            let inside = |t: Option<&Tok>| t == Some(&Tok::Func(crate::functions::Func::Conj)) || matches!(t, Some(Tok::Op(o)) if matches!(o.as_str(), "cl" | "interior" | "ext" | "derived"));
            let closure = k > 1 && inside(s.tok(k - 2)) && !crate::views::finite_topology::spoken(&scans.iter().map(|(l, _)| l.to_string()).collect::<Vec<_>>());
            let passed = left == Some(&Tok::LParen) && matches!(right, Some(Tok::RParen | Tok::Comma)) && (closure || !taker(s, k - 1));
            let told = matches!(left, Some(Tok::Op(o)) if matches!(o.as_str(), "maxof" | "minof" | "supof" | "infof" | "sum" | "mean"));
            if sum(left) || sum(right) || passed || told {
                return Some(refuse(a));
            }
        }
    }
    None
}

/// 式の一覧の行 `src` と、これから読む行 `rows` の、値を決めていない文字の元を目印の数に。変わらなければ None
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    ATOMS.with(|a| a.borrow_mut().clear());
    TABLES.with(|t| t.borrow_mut().clear());
    RULED.with(|r| r.borrow_mut().clear());
    STRANGE.with(|s| s.set(false));
    TOLD.with(|t| t.borrow_mut().clear());
    // 波括弧に 1 文字の元を並べた行が無ければ、字の並びだけ見て帰る
    let quick = |l: &str| {
        let c: Vec<char> = l.chars().collect();
        c.contains(&'⦃') && c.windows(3).any(|w| matches!(w[0], '⦃' | ',' | '(' | ' ') && w[1].is_ascii_lowercase() && matches!(w[2], '⦄' | ',' | ')' | ' ' | '_'))
    };
    // 束・ブール代数の行と演算表は、文字の元を自分で持つ（文書 32）
    let tables = |l: &str| ["@optable(", "¬_(", "∨_(", "∧_("].iter().any(|w| l.contains(w)) || l.contains(['⊨', '⊭', '↦']) && !l.starts_with("@arrow") || l.contains("=(") && l.contains(",∩,") || l.contains(",∪,");
    if !src.lines().chain(rows.iter().map(String::as_str)).any(quick) || src.lines().chain(rows.iter().map(String::as_str)).any(tables) {
        return Ok(None);
    }
    let read = rows.to_vec();
    let scans: Vec<(&str, Scan)> = src.lines().chain(read.iter().map(String::as_str)).filter_map(|l| Some((l, Scan::new(l)?))).collect();
    let called = |(l, s): &(&str, Scan)| match (s.tok(0), s.tok(1), s.tok(2), s.tok(3), s.tok(4)) {
        (Some(Tok::Var(f)), Some(Tok::LParen), Some(Tok::Var(x)), Some(Tok::RParen), Some(Tok::Rel(Rel::Eq))) if crate::equation::coord_index(x).is_some() => Some((l.to_string(), f.clone())),
        _ => None,
    };
    CALLED.with(|c| *c.borrow_mut() = scans.iter().filter_map(called).collect());
    let names = letters(&scans, params);
    if names.is_empty() {
        return Ok(None);
    }
    let tables = tabled(&scans, &names);
    TABLES.with(|t| *t.borrow_mut() = tables);
    let from = beyond(&scans);
    let atoms = names.into_iter().enumerate().map(|(k, name)| {
        let value = from + (k + 1) as f64 + (2 * k + 3) as f64 / FINE;
        Atom { name, value, written: format!("{value}"), fraction: format!("{}/8192", value * FINE) }
    });
    ATOMS.with(|a| *a.borrow_mut() = atoms.collect());
    let ruled = scans.iter().filter_map(|(_, s)| match (s.tok(0), s.tok(1), s.tok(2), s.tok(3)) {
        (Some(Tok::Var(a)), Some(Tok::Sym(c)), Some(Tok::Var(b)), Some(Tok::Rel(Rel::Eq))) if a != b && ATOMS.with(|x| !x.borrow().iter().any(|x| x.name == *a || x.name == *b)) => Some(*c),
        _ => None,
    });
    RULED.with(|r| *r.borrow_mut() = ruled.collect());
    for r in rows.iter_mut() {
        let Some(s) = Scan::new(r) else { continue };
        if let Some(e) = misused(r, &s, &scans) {
            ATOMS.with(|a| a.borrow_mut().clear());
            return Err(e);
        }
        let own = |n: &String| s.uses(n).any(|k| listed(&s, k) && within(&s, k).is_some());
        TOLD.with(|t| t.borrow_mut().extend(ATOMS.with(|a| a.borrow().iter().map(|a| a.name.clone()).filter(own).collect::<Vec<_>>())));
        *r = replaced(r, &s);
    }
    Ok(Some(src.lines().map(|l| scans.iter().find(|s| s.0 == l).map_or(l.to_string(), |s| replaced(l, &s.1))).collect::<Vec<_>>().join("\n")))
}

/// 目印の点に付ける名前（点・組。目印の入っていない点は None）
fn point_name(at: &[f64; 3]) -> Option<String> {
    let used = at.iter().rposition(|v| *v != 0.0)? + 1;
    let named: Vec<Option<String>> = at[..used].iter().map(|v| name_of(*v)).collect();
    named.iter().any(Option::is_some).then_some(())?;
    let texts: Vec<String> = named.into_iter().zip(at).map(|(n, v)| n.unwrap_or_else(|| crate::views::table::number_text(*v))).collect();
    Some(if used == 1 { texts.into_iter().next()? } else { format!("({})", texts.join(", ")) })
}

/// 文字を並べた行の絵に、読み方の注と、数にするボタンを付ける（1 回だけ）
pub(crate) fn explain(s: &mut Scene) {
    let names = TOLD.with(|t| std::mem::take(&mut *t.borrow_mut()));
    if names.is_empty() {
        return;
    }
    let list = names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
    s.note(if names.len() == 1 { format!("{list} は値を決めていないので、数でない元と読みました") } else { format!("{list} は値を決めていないので、互いに違う、数でない元と読みました") });
    let written = |n: &String| {
        let (head, low) = n.split_at(n.chars().next().map_or(0, char::len_utf8));
        if low.is_empty() { head.to_string() } else { format!("{head}_{{{low}}}") }
    };
    let rows = names.iter().enumerate().map(|(k, n)| format!("{}={}", written(n), k + 1)).collect();
    s.actions.push(Action { label: format!("{list} を数にする"), what: Act::AddRows(rows) });
}

/// 描いた絵の文を文字に戻し、点に名前を付ける
pub(crate) fn dress(s: &mut Scene) {
    if !any() {
        s.notes.retain(|n| !line_only(n));
        return;
    }
    let back = |t: &mut String| *t = shown(t);
    back(&mut s.kind);
    s.notes.iter_mut().for_each(back);
    // 数直線の集合としての開閉・長さは、文字の元には無い
    s.notes.retain(|n| !line_only(n));
    s.labels.iter_mut().for_each(|l| back(&mut l.text));
    s.actions.iter_mut().for_each(|a| back(&mut a.label));
    // 演算の表などの、升の字と色の見出し
    if let Some(c) = &mut s.cells {
        c.texts.iter_mut().chain(&mut c.raster.labels).for_each(back);
    }
    if s.labels.is_empty() {
        let at: Vec<[f64; 3]> = s.points.iter().flat_map(|l| l.points.chunks_exact(3).map(|p| [p[0], p[1], p[2]])).collect();
        if at.len() <= LABELS {
            s.labels = at.iter().filter_map(|p| Some(Label { at: *p, text: point_name(p)?, role: Role::Main })).collect();
        }
    }
}

/// 数直線の集合としての開閉・長さの注か（文字の元には無い）
pub(crate) fn line_only(note: &str) -> bool {
    note.starts_with("ℝ の") && !note.starts_with("ℝ の中で読みました") && (any() || crate::views::finite_topology::answered())
}

/// 行の種類の文・注を文字に戻す。目印を計算した値が出ていれば、その誤り
pub(crate) fn text(t: String) -> String {
    let t = crate::own_parameter::shown(crate::own_constants::shown(t));
    if !any() {
        return t;
    }
    let mut t = shown(&t);
    while let Some(k) = t.find("（ℝ の") {
        let Some(end) = t[k..].find('）') else { break };
        t.replace_range(k..k + end + '）'.len_utf8(), "");
    }
    t
}

/// 読み終わった行の答えに、目印を計算した値があったか
pub(crate) fn checked() -> Result<(), String> {
    let first = ATOMS.with(|a| a.borrow().first().map(|a| a.name.clone()));
    match first.filter(|_| STRANGE.with(|s| s.replace(false))) {
        Some(n) => Err(refuse(&n)),
        None => Ok(()),
    }
}
