//! 番号・点ごとの集合（文書 26 の SN16）: 左辺に添字か引数のある集合の定義 `F_(a)=⦃(x,y)∣y>=a x^2⦄`・`A_(n)=[0,1/n)`・`F(x)=([0,x])`・
//! 切り口 `S_(x)=⦃y∣(x,y)∈S⦄`・`S^(y)=⦃x∣(x,y)∈S⦄` と、その 1 つ `F_2`・`F_(1/2)`・`F_(b)`・`F(3)`・`S_(0.5)`・`S^(b)`。
//!
//! - 定義の行は [`claim`] が引き受ける（中身は [`Family`]）。族の 1 つを右辺に持つ集合の定義 `B=F_2`・`B=A∪F_(b)` も（右辺は使うときに読む）
//! - 族の 1 つは、**読むときに**文字へ値を入れた集合になる（[`member`]。解析器の `parser/notation.rs` が集合の位置で呼ぶ）。だから所属・∪・
//!   λ(F(2))・∫・sup・⋃・⋂ は、右辺を直に書いたときと同じ道で計算する。束縛の名前とぶつかれば付け替わる（`logic::substitute`）
//! - 定義の行の文字がスライダーなら、その値の集合を描く。決まっていなければ「F_a の定義（a ごとの集合）」と言い、スライダーを足すボタンを出す
//! - `F(x)=[0,x]`（関数の値が並び）・`A_(n)=[0,1/n]`（並びの列）は今までどおり関数・列で、集合の位置でだけ区間。新しく打った行の
//!   大文字の `F(x)=[0,x]` は、画面が `F(x)=([0,x])` にして送る（集合の印。`latex.ts` の `latexToSetText`）
//! - 名前: 添字 `F_a` と引数 `F(a)` は `F`、上の添字 `S^y` は `S^y`（画面の `viewNames.ts` の `viewDefinitionName` と同じ）
//! - 自分を使う定義・輪は、読む前に [`looped`] が見つけて誤りにする
//! - テストは `core/tests/set_indexed.rs`

use std::cell::RefCell;
use std::rc::Rc;

use super::measure;
use super::recursion::Recursion;
use super::{Claim, Claims, Known, Row, Shaped};
use crate::expand::split_subscript;
use crate::parser::{Constant, Expr, Formula, SetE, Tok, Token};
use crate::scene::{Act, Action, Scene};

/// 文字の付け方
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Style {
    /// 添字 `F_a`
    Sub,
    /// 上の添字 `S^y`
    Sup,
    /// 引数 `F(x)`
    Call,
}

/// 族の定義
#[derive(Debug, Clone)]
pub(crate) struct Family {
    name: String,
    style: Style,
    letters: Vec<String>,
    /// 右辺の文
    set: String,
    /// 同じ文字の、付け方の違う族（F_a と F(x)）がほかの行にある: 代表の名前を `F()`・`F_()` にして分ける
    second: bool,
    /// 前の段から次の段を作る行（漸化式 `C_(n+1)=…C_(n)…`。`recursion.rs`）
    step: Option<Rc<Recursion>>,
}

/// 引き受けた行の種類の文
const LABEL: &str = "番号つきの集合";
const ALIAS: &str = "集合";

impl Family {
    /// 引き受けた行の代表の名前
    fn key(&self) -> String {
        match self.style {
            Style::Sup => format!("{}^{}", self.name, self.letters[0]),
            Style::Sub if self.second => format!("{}_()", self.name),
            Style::Call if self.second => format!("{}()", self.name),
            _ => self.name.clone(),
        }
    }

    /// 説明に出す名前 `F_a`・`F(x)`・`S^y`（`args` は文字か、その値）
    fn shown(&self, args: &[String]) -> String {
        let name = crate::expand::pretty_name(&self.name);
        let args: Vec<String> = args.iter().map(|a| crate::expand::pretty_name(a)).collect();
        let sign = match self.style {
            Style::Call => return format!("{name}({})", args.join(", ")),
            Style::Sub => '_',
            Style::Sup => '^',
        };
        let one = args.len() == 1 && args[0].chars().count() == 1;
        if one { format!("{name}{sign}{}", args[0]) } else { format!("{name}{sign}{{{}}}", args.join(", ")) }
    }
}

// ---------------------------------------------------------------------------
// 行を読む
// ---------------------------------------------------------------------------

/// 文字の字句（`i`・`e` は定数の字句で届く）
fn letter(t: &Tok) -> Option<String> {
    match t {
        Tok::Var(v) if v.chars().count() == 1 || crate::parser::is_greek_letter(v) => Some(v.clone()),
        Tok::Const(Constant::I) => Some("i".into()),
        Tok::Const(Constant::E) => Some("e".into()),
        _ => None,
    }
}

/// `F_\alpha` は字句では 1 つの名前 `F_alpha`: 名前と添字の文字に分ける
fn greek(name: &str) -> Option<(&str, &str)> {
    name.split_once('_').filter(|(h, l)| h.chars().count() == 1 && l.chars().count() > 1 && crate::parser::is_greek_letter(l))
}

/// 左辺の形: 名前・文字の付け方・文字
fn head(left: &str) -> Option<(String, Style, Vec<String>)> {
    // 全部の行で見るので、字の並びで早く返す
    if !left.contains(['_', '(']) || left.contains(['⦃', '[', '@', ',']) && !left.contains('(') {
        return None;
    }
    let mut toks: Vec<Tok> = crate::parser::tokenize(left).ok()?.into_iter().map(|t| t.tok).collect();
    if toks.last() == Some(&Tok::Eof) {
        toks.pop();
    }
    let Tok::Var(name) = toks.first()? else { return None };
    if toks.len() == 1 {
        let (h, l) = greek(name)?;
        return Some((h.into(), Style::Sub, vec![l.into()]));
    }
    let (style, from) = match (&toks[1], toks.get(2)?) {
        (Tok::Sub, Tok::LParen) => (Style::Sub, 3),
        (Tok::Caret, Tok::LParen) => (Style::Sup, 3),
        (Tok::LParen, _) => (Style::Call, 2),
        _ => return None,
    };
    let mut letters = Vec::new();
    let mut k = from;
    loop {
        let l = letter(toks.get(k)?)?;
        if letters.contains(&l) || l == *name {
            return None;
        }
        letters.push(l);
        match toks.get(k + 1)? {
            Tok::Comma => k += 2,
            Tok::RParen if k + 2 == toks.len() => break,
            _ => return None,
        }
    }
    // A^c は補集合、A^T は転置
    (style != Style::Sup || letters.len() == 1 && letters[0] != "c" && letters[0] != "T").then(|| (name.clone(), style, letters))
}

/// 右辺が、書き方だけで集合と分かるか
pub(crate) fn set_text(right: &str) -> bool {
    if !measure::alone(right) || right.contains("⦄=") || measure::value_row(right) {
        return false;
    }
    let first = right.chars().next().unwrap_or(' ');
    let command = ["@bigcup", "@bigcap", "@cl(", "@interior(", "@ext("].iter().any(|h| right.starts_with(h));
    let marked = unmarked(right).is_some();
    if "⦃∅∁∂ℝℤℕℚℂ".contains(first) || command || marked || half(right) {
        return true;
    }
    // 直積 [0,1/n]×[0,1]（(1,n)×(2,3) はベクトルの外積）
    if crate::expand::product_of_sets(right, &[], &|_| false).is_some() {
        return true;
    }
    let mut depth = 0i32;
    right.chars().any(|c| {
        depth += i32::from("([⦃⟦".contains(c)) - i32::from(")]⦄⟧".contains(c));
        depth == 0 && "∪∩∖△ᶜ".contains(c)
    })
}

/// 集合の印の括弧 `([0,x])`（新しく打った行の閉区間）の中身
pub(super) fn unmarked(right: &str) -> Option<&str> {
    right.strip_prefix('(').and_then(|r| r.strip_suffix(')')).map(str::trim).filter(|r| r.starts_with('[') && r.ends_with(']') && pair(r).is_some())
}

/// 端の開閉が違う区間 `[0,x)`・`(0,x]`
pub(super) fn half(right: &str) -> bool {
    matches!((right.chars().next(), right.chars().last()), (Some('['), Some(')')) | (Some('('), Some(']'))) && pair(right).is_some()
}

/// 数 2 つの括弧 `[p,q]`・`(p,q)`・`[p,q)` の中の 2 つの文（組・並びの入ったものは None）
fn pair(text: &str) -> Option<[String; 2]> {
    let chars: Vec<char> = text.chars().collect();
    if !matches!(chars.first(), Some('[' | '(')) || super::matching(&chars, 0) != Some(chars.len() - 1) {
        return None;
    }
    let inner: String = chars[1..chars.len() - 1].iter().collect();
    let [a, b] = <[super::Arg; 2]>::try_from(super::split_args(&inner)?).ok()?;
    let plain = |t: &str| !t.is_empty() && !t.contains(['[', '⟦', '⦃', '∣', '=', '<', '>', '…']);
    (plain(&a.text) && plain(&b.text)).then_some([a.text, b.text])
}

/// 行が、書き方だけで族の定義と分かるもの
fn of(line: &str) -> Option<Family> {
    let (left, right) = line.split_once('=')?;
    let right = right.trim();
    if let Some((letter, set)) = super::table::numbered_set(line) {
        let name = super::unwritten(left.trim().rsplit_once("_(")?.0);
        return Some(Family { name, style: Style::Sub, letters: vec![letter], set, second: false, step: None });
    }
    if !set_text(right) {
        return None;
    }
    let (name, style, letters) = head(left.trim())?;
    // 小文字の関数 f(x)={1,2} は、ベクトルを波括弧で書いたもの（案内の誤り。`lines.rs`）
    if style == Style::Call && name.starts_with(|c: char| c.is_ascii_lowercase()) && right.starts_with('⦃') && !right.contains('∣') {
        return None;
    }
    Some(Family { name, style, letters, set: right.into(), second: false, step: None })
}

/// 引き受けない行 `F(x)=[p,q]`・`F(x)=(p,q)`（大文字の名前だけ）・`A_(n)=[p,q]`: 集合の位置でだけ区間
fn interval_line(line: &str, name: &str, style: Style) -> Option<Family> {
    let (left, right) = line.split_once('=')?;
    let right = right.trim();
    if style == Style::Sup || !left.trim_start().trim_start_matches('{').starts_with(name.chars().next()?) || !right.starts_with(['[', '(']) {
        return None;
    }
    let (n, s, letters) = head(left.trim())?;
    let capital = name.starts_with(|c: char| c.is_ascii_uppercase());
    (n == name && s == style && (capital || style == Style::Sub) && pair(right).is_some()).then(|| Family { name: n, style, letters, set: right.into(), second: false, step: None })
}

// ---------------------------------------------------------------------------
// 引き受ける
// ---------------------------------------------------------------------------

thread_local! {
    /// 定義の表を作っている間（まだ [`crate::expand::install`] していない）の、引き受けた行と関数の名前
    static SCOPE: RefCell<Option<Rc<(Claims, Vec<String>)>>> = const { RefCell::new(None) };
    /// 今読んでいる族（輪で終わらなくなるのを止める）
    static OPEN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// [`scope`] の戻り値。捨てると前に戻す
pub(crate) struct Scope(Option<Rc<(Claims, Vec<String>)>>);

impl Drop for Scope {
    fn drop(&mut self) {
        let prev = self.0.take();
        SCOPE.with(|s| *s.borrow_mut() = prev);
    }
}

/// 定義の表を作る間（[`crate::expand::Defs::parse`]）、族の 1 つをこの表から読む
pub(crate) fn scope(claims: &Claims, names: &[String]) -> Scope {
    Scope(SCOPE.with(|s| s.borrow_mut().replace(Rc::new((claims.clone(), names.to_vec())))))
}

/// 今の、引き受けた行の表で調べる
fn with_claims<T>(f: impl FnOnce(&Claims) -> T) -> T {
    match SCOPE.with(|s| s.borrow().clone()) {
        Some(s) => f(&s.0),
        None => f(&crate::expand::current_defs().views),
    }
}

/// 解析器に渡す関数の名前
fn names() -> Vec<String> {
    SCOPE.with(|s| s.borrow().clone()).map_or_else(crate::expand::names, |s| s.1.clone())
}

fn held(c: &Claim) -> Option<&Family> {
    c.data.as_ref().and_then(|d| d.downcast_ref::<Family>())
}

/// 定義の表を作っている間か（スライダーの値も定義も、まだ引けない）
pub(super) fn in_scope() -> bool {
    SCOPE.with(|s| s.borrow().is_some())
}

/// 集合の漸化式の段の行があるか
pub(super) fn any_recursion() -> bool {
    with_claims(|c| c.iter().filter_map(held).any(|f| f.step.is_some()))
}

/// 番号の付いた集合の行（族・集合の漸化式）で決めた名前か
pub(crate) fn is_family(name: &str) -> bool {
    with_claims(|c| c.iter().filter_map(held).any(|f| f.name == name))
}

/// 名前の漸化式
pub(super) fn recursion(name: &str) -> Option<Rc<Recursion>> {
    with_claims(|c| c.iter().filter_map(held).find(|f| f.name == name && f.step.is_some()).and_then(|f| f.step.clone()))
}

/// 段を重ねて作る列が、初めの 2 段の包含だけで縮む・広がると決まるなら、初めの段の番号（極限 `set_limit.rs` から）
pub(crate) fn monotone_steps(name: &str) -> Option<i64> {
    recursion(name)?.steady_from()
}

/// 名前と文字の付け方から、族の定義
fn find(name: &str, style: Style) -> Option<Family> {
    with_claims(|claims| {
        let own = claims.iter().filter_map(held).find(|f| f.style == style && f.name == name);
        own.cloned().or_else(|| {
            let slider = SCOPE.with(|s| s.borrow().is_none()) && crate::expand::is_slider(name);
            if slider { None } else { claims.lines().iter().find_map(|l| interval_line(l, name, style)) }
        })
    })
}

/// 族の 1 つ `F_2`・`F_(b)`・`F(3)`・`S^(y)` が、字句の `k` 番目から始まるか。始まれば、名前・付け方・終わりの次の位置
pub(crate) fn member_at(toks: &[Token], k: usize) -> Option<(String, Style, usize)> {
    let at = |j: usize| toks.get(j).map(|t| &t.tok);
    let Some(Tok::Var(name)) = at(k) else { return None };
    let close = |open: usize| {
        let mut depth = 0i32;
        (open..toks.len()).find(|&j| {
            match at(j) {
                Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')) => depth += 1,
                Some(Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄')) => depth -= 1,
                _ => {}
            }
            depth == 0
        })
    };
    let (n, style, end) = match (at(k + 1), at(k + 2)) {
        (Some(Tok::Sub), Some(Tok::LParen)) => (name.as_str(), Style::Sub, close(k + 2)? + 1),
        // f^(-1) は逆像、A^(c) は補集合
        (Some(Tok::Caret), Some(Tok::LParen)) if !matches!(at(k + 3), Some(Tok::Var(v)) if v == "c") && !(at(k + 3) == Some(&Tok::Minus) && at(k + 4) == Some(&Tok::Num(1.0)) && at(k + 5) == Some(&Tok::RParen)) => {
            (name.as_str(), Style::Sup, close(k + 2)? + 1)
        }
        (Some(Tok::Caret), Some(Tok::Num(_))) => (name.as_str(), Style::Sup, k + 3),
        (Some(Tok::LParen), _) => (name.as_str(), Style::Call, close(k + 1)? + 1),
        _ => {
            let (h, _) = split_subscript(name).or_else(|| greek(name)).filter(|_| !crate::expand::is_set_name(name) && !crate::expand::is_slider(name))?;
            (h, Style::Sub, k + 1)
        }
    };
    find(n, style)?;
    Some((n.into(), style, end))
}

/// 点とも開区間とも読める族の 1 つ `p_2`・`p_(k)`・`F(2)`（$p_k=(k,k^2)$・$F(t)=(\cos t,\sin t)$）が括弧 `open` の中身の全部で、
/// ほかで集合としてだけ使っているのでもなければ、点と読む（大きさ $|p_2|$ は長さでなくノルム）
pub(crate) fn point_inside(toks: &[Token], open: usize) -> bool {
    let Some((name, style, _)) = member_at(toks, open + 1).filter(|m| toks.get(m.2).is_some_and(|t| t.tok == Tok::RParen)) else { return false };
    if !either(&name, style) || used_as_interval(&name, style, toks) {
        return false;
    }
    if style == Style::Sub && name.starts_with(|c: char| c.is_ascii_uppercase()) || matches!(name.as_str(), "I" | "J") {
        crate::expand::add_note(&format!("{name} は点とも開区間とも読めるので、点の大きさ（原点からの距離）です。区間の長さなら λ(…) と書いてください"));
    }
    true
}

/// 右辺が `(p,q)` だけの、点とも開区間とも読める族か（`[p,q]`・`(p,q]`・集合の式なら偽）
fn either(name: &str, style: Style) -> bool {
    let own = with_claims(|c| c.iter().filter_map(held).any(|f| f.style == style && f.name == name));
    !own && find(name, style).is_some_and(|f| f.set.starts_with('(') && f.set.ends_with(')'))
}

/// $F(x,y)=(x^2-y,xy)$ のように、値が組だけの写像か（[`either`] の、括弧の引数の形）
pub(crate) fn pair_valued(name: &str) -> bool {
    // (0,1)∪(2,3) は、組でなく集合の計算
    let whole = |t: &str| crate::generic::Scan::new(t).is_some_and(|s| s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1));
    either(name, Style::Call) && find(name, Style::Call).is_some_and(|f| whole(&f.set))
}

/// 画面が知らせる、開区間として使っている族の印の行 `@interval(I_)`・`@interval(I())`（定義でない行 `x∈I_2` は、計算エンジンに届かないので）
fn interval_mark(name: &str, style: Style) -> String {
    format!("@interval({name}{})", if style == Style::Call { "()" } else { "_" })
}

/// 点とも開区間とも読める族を、この行 `toks` か定義の行が、集合としてだけ使っているか（点としての計算が 1 つでもあれば点。文書 33 の TI1 と同じ決まり）
fn used_as_interval(name: &str, style: Style, toks: &[Token]) -> bool {
    let mark = interval_mark(name, style);
    let lines: Vec<String> = with_claims(|c| c.lines().iter().map(|l| l.to_string()).collect());
    if lines.iter().any(|l| *l == mark) {
        return true;
    }
    let mut uses = uses_of(name, style, toks);
    for l in lines.iter().filter(|l| l.contains(name)) {
        // 定義の行の左辺は使い方でない
        let own = interval_line(l, name, style).is_some();
        uses.extend(crate::parser::tokenize(l).ok().filter(|_| !own).map_or_else(Vec::new, |t| uses_of(name, style, &t)));
    }
    !uses.is_empty() && uses.iter().all(|set| *set)
}

/// 字句の中の、族の 1 つの使われ方: 集合なら真、点の計算なら偽（どちらとも言えない所は数えない）
fn uses_of(name: &str, style: Style, toks: &[Token]) -> Vec<bool> {
    let at = |j: Option<usize>| j.and_then(|j| toks.get(j)).map(|t| &t.tok);
    let joins = |t: Option<&Tok>| matches!(t, Some(Tok::Sym(c)) if "∪∩∖△".contains(*c) || crate::parser::SUBSET_CHARS.contains(*c));
    let sums = |t: Option<&Tok>| matches!(t, Some(Tok::Plus | Tok::Minus | Tok::Star));
    // 括弧 `)` の前の命令の名前: ⋃_{n=1}^{3} の `@bigcup(…)`
    let command = |k: usize| {
        let mut depth = 0i32;
        let open = (0..=k).rev().find(|&j| {
            depth += i32::from(toks[j].tok == Tok::RParen) - i32::from(toks[j].tok == Tok::LParen);
            depth == 0
        });
        at(open.and_then(|o| o.checked_sub(1)))
    };
    let mut out = Vec::new();
    for k in 0..toks.len() {
        if !matches!(&toks[k].tok, Tok::Var(v) if v.starts_with(name)) {
            continue;
        }
        let Some(end) = member_at(toks, k).filter(|m| m.0 == name && m.1 == style).map(|m| m.2) else { continue };
        let (mut i, mut j) = (k.checked_sub(1), end);
        // 集合を測る命令 μ(I_2)・λ(I_2)・sup I_2
        let measured = at(i) == Some(&Tok::LParen)
            && match at(i.and_then(|i| i.checked_sub(1))) {
                Some(Tok::Var(v)) => matches!(v.as_str(), "mu" | "lambda" | "length" | "diam" | "count") && crate::expand::function_arity(v).is_none(),
                Some(Tok::Op(v)) => matches!(v.as_str(), "supof" | "infof"),
                _ => false,
            };
        // 掛け算・群の括弧だけ外す（|I_2|+1 の + は、I_2 の計算でない）
        let grouped = |i: Option<usize>| at(i) == Some(&Tok::LParen) && !matches!(at(i.and_then(|i| i.checked_sub(1))), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_) | Tok::Sub | Tok::Caret));
        while grouped(i) && at(Some(j)) == Some(&Tok::RParen) {
            (i, j) = (i.and_then(|i| i.checked_sub(1)), j + 1);
        }
        let (before, after) = (at(i), at(Some(j)));
        let member = |t: Option<&Tok>| matches!(t, Some(Tok::Sym('∈' | '∉')));
        let united = before == Some(&Tok::RParen) && matches!(i.and_then(command), Some(Tok::Op(v)) if matches!(v.as_str(), "bigcup" | "bigcap"));
        if member(after) || sums(before) || sums(after) {
            out.push(false);
        } else if member(before) || joins(before) || joins(after) || after == Some(&Tok::Sym('ᶜ')) || measured || united {
            out.push(true);
        }
    }
    out
}

/// 字句の全部が、族の 1 つか（集合の計算 `A+F_2` の項。文書 26 の SN18）: 集合の定義なら真、集合の位置でだけ区間と読む
/// 並び `F(x)=[p,q]`・`A_(n)=[p,q]` なら偽、族の 1 つでなければ None
pub(super) fn whole(toks: &[Token]) -> Option<bool> {
    let (name, style, end) = member_at(toks, 0)?;
    if !matches!(toks.get(end..)?, [] | [Token { tok: Tok::Eof, .. }]) {
        return None;
    }
    let own = with_claims(|c| c.iter().filter_map(held).any(|f| f.style == style && f.name == name));
    // 曲線の点 F(t)=(p,q) は、式の中では点
    (own || find(&name, style)?.set.starts_with('[')).then_some(own)
}

/// 字句 1 つの族の 1 つ `F_2`（`F2`）・`F_\alpha`（`F_alpha`）の添字
pub(crate) fn plain_index(name: &str) -> Option<Expr> {
    match split_subscript(name) {
        Some((_, d)) => d.parse().ok().map(Expr::Num),
        None => greek(name).map(|(_, l)| Expr::Var(l.into())),
    }
}

/// 文が、族の 1 つを使っているか
fn mentions(text: &str) -> bool {
    crate::parser::tokenize(text).is_ok_and(|toks| (0..toks.len()).any(|k| member_at(&toks, k).is_some_and(|(name, style, _)| !is_map(&name, style))))
}

/// 引数が 2 つ以上で、値が丸括弧の組の `G(x,y)=(y,1-x)` は、点を点に写す写像: 合成の定義 `H(x,y)=G(G(x,y))` を区間の族と読まない（文書 32）
fn is_map(name: &str, style: Style) -> bool {
    style == Style::Call && find(name, style).is_some_and(|f| f.letters.len() > 1 && f.set.starts_with('(') && f.set.ends_with(')') && unmarked(&f.set).is_none())
}

/// 族の定義の行と、族の 1 つを右辺に持つ集合の定義の行を引き受ける
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    let (left, right) = line.split_once('=')?;
    let (left, right) = (left.trim(), right.trim());
    let family = |mut f: Family| {
        f.second = known.claims.get(&f.key()).and_then(held).is_some_and(|g| g.style != f.style);
        let taken = known.params.contains_key(&f.name) || f.style == Style::Call && !crate::expand::definable(&f.name);
        let mut c = Claim::new(LABEL, line, &[&f.key()]);
        c.data = Some(Rc::new(f));
        (!taken).then_some(c)
    };
    if let Some(r) = super::recursion::of(line, known.lines) {
        let (name, letters, set) = (r.name().to_string(), vec![r.letter().to_string()], r.right().to_string());
        return family(Family { name, style: Style::Sub, letters, set, second: false, step: Some(Rc::new(r)) });
    }
    if let Some(f) = of(line) {
        return family(f);
    }
    // ほかの族を見て決まる行。族が 1 つも無ければ、字の並びも見ない
    let any = known.claims.iter().any(|c| held(c).is_some()) || known.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| h.contains(['_', '(']) && r.trim_start().starts_with(['[', '('])));
    if !any || !measure::alone(right) {
        return None;
    }
    let _scope = scope(&Claims { lines: super::Lines(known.lines.iter().map(|l| l.to_string()).collect()), ..known.claims.clone() }, &[]);
    if !mentions(right) || measure::value_row(right) || crate::parser::parse_set(right, &[]).is_err() {
        return None;
    }
    if let Some((name, style, letters)) = head(left) {
        return family(Family { name, style, letters, set: right.into(), second: false, step: None });
    }
    let name = crate::expand::set_def_name(left);
    // F_2 = F_1 は定義でなく、等しさの主張（`claim/sets.rs`）
    if mentions(left) || name.is_empty() || !name.chars().all(char::is_alphanumeric) || !crate::expand::definable(&name) || known.params.contains_key(&name) {
        return None;
    }
    let mut c = Claim::new(ALIAS, line, &[&name]);
    c.data = Some(measure::set_data(right));
    Some(c)
}

// ---------------------------------------------------------------------------
// 族の 1 つ
// ---------------------------------------------------------------------------

/// 族の 1 つの集合（文字に `args` を入れる）。族が無ければ None。読めない・輪になるものは、理由を持つ「たどれない集合」
pub(crate) fn member(name: &str, style: Style, args: &[Expr]) -> Option<SetE> {
    let f = find(name, style)?;
    crate::expand::note_used(&f.key());
    // 画面は、式の形から F_a・F(x) の行の名前をどちらも F と決める
    if f.second {
        crate::expand::note_used(&f.name);
    }
    Some(opened(&f, args).unwrap_or_else(|e| crate::expand::cycles::broken(&e)))
}

/// 族の定義の右辺に、文字の値を入れた集合
fn opened(f: &Family, args: &[Expr]) -> Result<SetE, String> {
    if let Some(r) = &f.step {
        return super::recursion::member(r, args);
    }
    if args.len() != f.letters.len() {
        return Err(format!("{} の文字は {} 個です", f.shown(&f.letters), f.letters.len()));
    }
    if let Some(e) = looped(&f.key(), &f.shown(&f.letters)) {
        return Err(e);
    }
    // 番号の範囲を書いた族（$C_i=[i,i+1),\ 0\le i<n$）の、範囲の外の番号
    if let Some(e) = super::index_rows::set_outside(&f.name, args).filter(|_| f.style == Style::Sub) {
        return Err(e);
    }
    let key = f.key();
    if OPEN.with(|o| o.borrow().contains(&key)) {
        return Err(uses_itself(&f.shown(&f.letters), &[]));
    }
    OPEN.with(|o| o.borrow_mut().push(key));
    // 番号の文字 i・e は、虚数単位・ネイピア数でない
    let read = crate::bound::naming(&f.letters, || crate::parser::parse_set(&f.set, &names()));
    OPEN.with(|o| o.borrow_mut().pop());
    let s = read.map_err(|e| format!("{} の右辺が読めません: {}", f.shown(&f.letters), e.message))?;
    let put = |v: &str| f.letters.iter().position(|l| l == v).map(|k| args[k].clone());
    match crate::logic::substitute(&Formula::Set(s), &put) {
        Formula::Set(s) => Ok(s),
        _ => Err("内部エラー: 族の集合の形".into()),
    }
}

fn uses_itself(shown: &str, way: &[String]) -> String {
    let way = if way.len() > 2 { format!("（{}）", way.join(" → ")) } else { String::new() };
    format!("集合 {shown} の定義が、自分（{shown}）を使っています{way}。右辺から {shown} を外すか、左辺を別の名前にしてください")
}

/// 引き受けた行の名前 `key` の定義が、ほかの集合の定義を通って自分に戻るなら、その誤りの文
pub(crate) fn looped(key: &str, shown: &str) -> Option<String> {
    with_claims(|claims| {
        // 代表の名前・名前・文字の付け方（ふつうの集合は None）・説明の名前・右辺（集合の定義の行だけ）
        struct Def {
            key: String,
            name: String,
            style: Option<Style>,
            shown: String,
            set: String,
        }
        let mut rows: Vec<Def> = Vec::new();
        for c in claims.iter() {
            if let Some(f) = held(c) {
                rows.push(Def { key: f.key(), name: f.name.clone(), style: Some(f.style), shown: f.shown(&f.letters), set: f.set.clone() });
            }
        }
        for l in claims.lines() {
            let Some((h, r)) = l.split_once('=') else { continue };
            let name = crate::expand::set_def_name(h);
            let own = claims.iter().any(|c| c.line == l && held(c).is_some());
            let set = r.contains(|c| crate::parser::LOGIC_CHARS.contains(c)) || claims.iter().any(|c| c.line == l && c.label == ALIAS);
            if !own && set && name.chars().all(char::is_alphanumeric) && !measure::value_row(r) {
                rows.push(Def { key: name.clone(), shown: crate::expand::pretty_name(&name), name, style: None, set: r.trim().into() });
            }
        }
        let uses = |text: &str| -> Vec<usize> {
            let Ok(toks) = crate::parser::tokenize(text) else { return Vec::new() };
            (0..toks.len())
                .filter_map(|k| {
                    let Tok::Var(v) = &toks[k].tok else { return None };
                    let next = toks.get(k + 1).map(|t| &t.tok);
                    let base = split_subscript(v).or_else(|| greek(v)).map(|(h, _)| h);
                    let style = match next {
                        Some(Tok::Sub) => Some(Style::Sub),
                        Some(Tok::Caret) => Some(Style::Sup),
                        Some(Tok::LParen) => Some(Style::Call),
                        _ => None,
                    };
                    // S_x・S^y は、集合 S とは別の名前
                    let member = |r: &Def| r.style.is_some() && (r.name == *v && r.style == style || r.style == Some(Style::Sub) && base == Some(r.name.as_str()));
                    let plain = |r: &Def| r.style.is_none() && r.name == *v && style != Some(Style::Sub);
                    rows.iter().position(plain).filter(|_| style.is_none()).or_else(|| rows.iter().position(member)).or_else(|| rows.iter().position(plain))
                })
                .collect()
        };
        let start = rows.iter().position(|r| r.key == key)?;
        let mut from: Vec<Option<usize>> = vec![None; rows.len()];
        let mut queue = std::collections::VecDeque::from([start]);
        while let Some(n) = queue.pop_front() {
            for m in uses(&rows[n].set) {
                if m == start {
                    let mut way = vec![shown.to_string()];
                    let mut at = n;
                    while at != start {
                        way.push(rows[at].shown.clone());
                        at = from[at]?;
                    }
                    way.push(shown.to_string());
                    way.reverse();
                    return Some(uses_itself(shown, &way));
                }
                if from[m].is_none() {
                    from[m] = Some(n);
                    queue.push_back(m);
                }
            }
        }
        None
    })
}

/// 座標の文字を番号にした集合の ⋃・⋂（$\bigcup_{x\in[0,1]}F(x)$）: 描くときの点の座標 x とぶつかるので、番号の名前を付け替える
pub(crate) fn index_apart(vars: Expr, cond: Formula, body: Formula) -> (Expr, Formula, Formula) {
    let mut names = Vec::new();
    vars.collect_vars(&mut names);
    names.retain(|n| crate::equation::coord_index(n).is_some());
    if names.is_empty() || crate::logic::as_set(&body).is_none() {
        return (vars, cond, body);
    }
    let put = |v: &str| names.iter().any(|n| n == v).then(|| Expr::Var(format!("{v}'")));
    (vars.substitute(&put), crate::logic::substitute(&cond, &put), crate::logic::substitute(&body, &put))
}

/// 族の ⋃・⋂ を、量化で書いた集合 $\{p\mid\exists a\in S,\ p\in F_a\}$・$\forall$ に（文書 26 の SN7・SN10 の道が描く）: 番号の範囲が
/// 区間・$\mathbb R$（$a\in[0,1]$）のものと、平面・空間の集合の終わりの無い番号（$1\le n\le\infty$・$n\in\mathbb N$）。
/// 有限個の番号・数直線の終わりの無い番号（端の極限を取る `measure/tail.rs`）は `None`（今までの ⋃・⋂）
pub(crate) fn quantified(union: bool, vars: &Expr, cond: &Formula, body: &Formula) -> Option<SetE> {
    let Expr::Var(var) = vars else { return None };
    let set = crate::logic::as_set(body)?;
    let size = crate::logic::arity(&set, &crate::expand::set_def).ok()?;
    let endless = |e: &Expr| e.infinity_sign() == Some(1);
    // 番号の範囲と、範囲のほかの条件
    let (range, more) = match cond {
        Formula::In(Expr::Var(v), s) if v == var => match s {
            SetE::Numbers('ℕ' | 'ℤ') if size >= 2 => (s.clone(), None),
            SetE::Numbers('ℕ' | 'ℤ') | SetE::Finite(_) | SetE::Empty => return None,
            // {1, 2, 3} を名前で決めた範囲などは、今までどおり数え上げる
            _ if finite(s) => return None,
            s => (s.clone(), None),
        },
        Formula::Chain(c) if size >= 2 => match c.exprs.as_slice() {
            [from, Expr::Var(v), to] if v == var && endless(to) && matches!(c.rels[0], crate::parser::Rel::Le) => {
                let first = matches!(from, Expr::Num(n) if *n == 1.0);
                let after = crate::parser::Chain { exprs: vec![from.clone(), vars.clone()], rels: vec![crate::parser::Rel::Le], pos: vec![0, 0] };
                (SetE::Numbers(if first { 'ℕ' } else { 'ℤ' }), (!first).then_some(Formula::Chain(after)))
            }
            _ => return None,
        },
        _ => return None,
    };
    let point = crate::logic::standard_point(size.max(1)).ok()?;
    let inside = Formula::In(point.clone(), set);
    let inside = match (more, union) {
        (None, _) => inside,
        (Some(m), true) => Formula::And(vec![m, inside]),
        (Some(m), false) => Formula::Implies(Box::new(m), Box::new(inside)),
    };
    let cond = Formula::Quant { exists: union, var: var.clone(), range: Some(Box::new(range)), body: Box::new(inside) };
    Some(SetE::Builder { point, cond: Box::new(cond) })
}

/// 番号の範囲が実数の区間・$\mathbb R$ か（$a\in[0,1]$。名前で決めた区間・その和も）
pub(crate) fn over_reals(cond: &Formula) -> bool {
    fn real(s: &SetE) -> bool {
        match s {
            SetE::Interval { .. } | SetE::Numbers('ℝ') => true,
            SetE::Named(n) => crate::expand::set_def(n).is_some_and(|s| !matches!(s, SetE::Named(_)) && real(&s)),
            SetE::Union(a, b) => real(a) || real(b),
            _ => false,
        }
    }
    matches!(cond, Formula::In(Expr::Var(_), s) if real(s))
}

/// 要素を数え上げる範囲か（名前で決めた有限集合も）
fn finite(s: &SetE) -> bool {
    match s {
        SetE::Finite(_) | SetE::Empty | SetE::Numbers('ℕ' | 'ℤ') => true,
        SetE::Named(n) => crate::expand::set_def(n).is_some_and(|s| !matches!(s, SetE::Named(_)) && finite(&s)),
        SetE::Union(a, b) => finite(a) && finite(b),
        SetE::Inter(a, b) => finite(a) || finite(b),
        SetE::Diff(a, _) => finite(a),
        SetE::Builder { point: Expr::Var(v), cond } => {
            let mut parts = Vec::new();
            crate::relation::conjuncts(cond, &mut parts);
            parts.iter().any(|f| matches!(f, Formula::In(Expr::Var(p), s) if p == v && finite(s)))
        }
        _ => false,
    }
}

/// 式として読んだもの（$F_2$・$F_b$・$F(3)$・$S^{1/2}$）が族の 1 つなら、その集合（`conj(F_2)` の中など）
pub(crate) fn of_expr(e: &Expr) -> Option<SetE> {
    use crate::parser::BinOp;
    let one = |e: &Expr| if let Expr::Tuple(v) = e { v.clone() } else { vec![e.clone()] };
    match e {
        Expr::Var(n) => {
            let (h, _) = split_subscript(n).or_else(|| greek(n)).filter(|_| !crate::expand::is_set_name(n))?;
            member(h, Style::Sub, &[plain_index(n)?])
        }
        Expr::Index { name, index } => member(name, Style::Sub, &one(index)),
        Expr::Apply { name, primes: 0, args } => member(name, Style::Call, args),
        Expr::Bin(BinOp::Pow, a, k) if !k.is_minus_one() && !matches!(&**k, Expr::Var(v) if v == "c") => match &**a {
            Expr::Var(n) => member(n, Style::Sup, &one(k)),
            _ => None,
        },
        Expr::Bin(BinOp::Mul, a, x) => match &**a {
            Expr::Var(n) => member(n, Style::Call, &one(x)),
            _ => None,
        },
        _ => None,
    }
}

/// 論理・集合の記号の無い行 `F_2`・`F(b)`・`conj(F_2)`・`F_2^(c)` の集合（`equation.rs` の名前だけの行の隣から）
pub(crate) fn alone(text: &str) -> Option<SetE> {
    let text = text.trim();
    // 終わりの無い ⋃・上極限は、測度の機能が区間の和に直す（`measure.rs`）
    let command = text.match_indices('@').any(|(k, _)| !["@cl(", "@interior(", "@ext("].iter().any(|c| text[k..].starts_with(c)));
    if command || with_claims(|c| c.lines().is_empty()) || !measure::alone(text) || !mentions(text) {
        return None;
    }
    // 引き受けない行の族 F(x) = [0, x] の F(3) は、今までどおり値の並び
    let toks = crate::parser::tokenize(text).ok()?;
    let claimed = (0..toks.len()).filter_map(|k| member_at(&toks, k)).all(|(n, s, _)| with_claims(|c| c.iter().filter_map(held).any(|f| f.name == n && f.style == s)));
    if !claimed || measure::value_row(text) {
        return None;
    }
    crate::parser::parse_set(text, &names()).ok()
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 集合の文を、今までの道が読む行に: 条件で書いた集合と有限集合はそのまま、ほかは ⦃x∣x∈(…)⦄
fn drawable(text: &str) -> Result<String, String> {
    let s = crate::parser::parse_set(text, &names()).map_err(|e| e.message)?;
    if matches!(&s, SetE::Builder { .. }) {
        return Ok(text.into());
    }
    let k = crate::logic::arity(&s, &crate::expand::set_def)?;
    let point = ["x", "x", "(x,y)", "(x,y,z)"].get(k).ok_or("4 次元以上の集合は描けません")?;
    Ok(format!("⦃{point}∣{point}∈({text})⦄"))
}

/// 足すスライダーの LaTeX での名前
fn latex(letter: &str) -> String {
    if letter.chars().count() > 1 { format!("\\{letter}") } else { letter.into() }
}

/// 族の定義の行・族の 1 つの行・族を使う集合の定義の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    match super::recursion::row(row)? {
        Shaped::No => {}
        s => return Ok(s),
    }
    let defs = crate::expand::current_defs();
    let own = defs.views.iter().find(|c| c.line == text).cloned().or_else(|| {
        let c = claim(text, &Known { claims: &defs.views, params: row.params, lines: &defs.views.lines() })?;
        // 同じ名前を、ほかの行が決めている
        defs.views.get(c.name()).is_none().then_some(c)
    });
    if let Some(f) = own.as_ref().and_then(held) {
        return definition(row, f);
    }
    if let Some(c) = own.as_ref().filter(|c| c.label == ALIAS) {
        if let Some(body) = measure::text_of(c).filter(|b| mentions(b)) {
            if let Some(e) = looped(c.name(), &crate::expand::pretty_name(c.name())) {
                return Err(e);
            }
            // ⋃・上極限は、測度の機能が描く
            return if body.contains("@big") || body.contains("@lim") { Ok(Shaped::No) } else { drawable(&body).map(Shaped::Rewrite) };
        }
    }
    // 名前だけの行 B（B = F_2）
    if text.chars().count() <= 24 {
        let body = defs.views.get(&crate::expand::set_def_name(text)).filter(|c| c.label == ALIAS).and_then(measure::text_of).filter(|b| mentions(b) && !b.contains("@big") && !b.contains("@lim"));
        if let Some(body) = body {
            crate::expand::note_used(&crate::expand::set_def_name(text));
            return drawable(&body).map(Shaped::Rewrite);
        }
    }
    // 族の ⋃・⋂ だけの行（数直線の、終わりの無い番号のものは `measure.rs`）
    if (text.starts_with("@bigcup(") || text.starts_with("@bigcap(")) && measure::alone(text) && mentions(text) {
        if let Ok(s) = crate::parser::parse_set(text, &names()) {
            if let Some(e) = crate::expand::broken_use(&s) {
                return Err(e);
            }
            let size = crate::logic::arity(&s, &crate::expand::set_def)?;
            let quantified = matches!(&s, SetE::Builder { cond, .. } if matches!(**cond, Formula::Quant { .. }));
            let signs = text.contains(|c| crate::parser::LOGIC_CHARS.contains(c));
            // 論理の記号の無い文（番号が 1 ≤ n ≤ 3）は、条件で書いた集合に直さないと、今までの道が読めない
            match size {
                // 区間の和に直せる集合の極限の定義 ⋂_{r>0} ⋃_{0<t<r} A_t も `measure.rs`
                0 | 1 if !quantified && !text.contains("∞)") && !(super::nets::defines(&s, row.params) && measure::open_endless(&s, row.params).is_some()) => return Ok(Shaped::Rewrite(format!("⦃x∣x∈({text})⦄"))),
                2 if !signs => return Ok(Shaped::Rewrite(format!("⦃(x,y)∣(x,y)∈({text})⦄"))),
                3 if !signs => return Ok(Shaped::Rewrite(format!("⦃(x,y,z)∣(x,y,z)∈({text})⦄"))),
                _ => {}
            }
        }
    }
    if let Some(s) = alone(text) {
        if let Some(e) = crate::expand::broken_use(&s) {
            return Err(e);
        }
        return drawable_member(text, &s).map(Shaped::Rewrite);
    }
    Ok(Shaped::No)
}

/// 族の 1 つだけの行: 条件で書いた集合は名前のまま（[`alone`] の道）、ほかは ⦃x∣x∈(F_2)⦄
fn drawable_member(text: &str, s: &SetE) -> Result<String, String> {
    if matches!(s, SetE::Builder { .. }) {
        return Ok(text.into());
    }
    let k = crate::logic::arity(s, &crate::expand::set_def)?;
    let point = ["x", "x", "(x,y)", "(x,y,z)"].get(k).ok_or("4 次元以上の集合は描けません")?;
    Ok(format!("⦃{point}∣{point}∈({text})⦄"))
}

/// 族の定義の行
fn definition(row: &Row, f: &Family) -> Result<Shaped, String> {
    let shown = f.shown(&f.letters);
    let vars: Vec<Expr> = f.letters.iter().map(|l| Expr::Var(l.clone())).collect();
    // 輪・読めない右辺
    let set = opened(f, &vars)?;
    if let Some(e) = crate::expand::broken_use(&set) {
        return Err(e);
    }
    let size = crate::logic::arity(&set, &crate::expand::set_def)?;
    let missing: Vec<&String> = f.letters.iter().filter(|l| !row.params.contains_key(*l)).collect();
    // まだ無いスライダーも「使った」に数える: ボタンか行で足したら、この行を描き直すため
    crate::expand::note_params(&f.letters.iter().filter(|l| crate::equation::coord_index(l).is_none()).cloned().collect::<Vec<_>>());
    // 文字が全部スライダーなら、その値の集合
    if missing.is_empty() && !f.letters.iter().any(|l| l == "i") {
        let text = drawable(&f.set)?;
        return Ok(Shaped::Rewrite(text));
    }
    let letters = f.letters.iter().map(|l| crate::expand::pretty_name(l)).collect::<Vec<_>>().join(", ");
    // 1 文字の添字の、数の集合: 段に積む絵（table）がある
    let numbered = f.style == Style::Sub && f.letters.len() == 1 && size <= 1 && crate::equation::coord_index(&f.letters[0]).is_none();
    if numbered {
        // 今までの説明の行（`table.rs` の `lattice_row`。ボタンは [`slider_button`]）
        return Ok(Shaped::No);
    }
    let kind = format!("{letters} ごとの集合");
    crate::expand::set_kind(format!("{shown} の定義（{kind}）"));
    let mut s = Scene::new(kind);
    let example = f.shown(&vec!["2".to_string(); f.letters.len()]);
    s.note(format!("{letters} に数を入れた {example} が、1 つの集合です（ほかの行で使えます）"));
    s.actions.extend(button(row, f));
    s.actions.extend(limit_button(f));
    Ok(Shaped::Scene(s))
}

/// 番号つきの集合の定義の行の、スライダーを足すボタンと、極限の行を足すボタン（`table.rs` の説明の行に付ける）
pub(super) fn buttons(row: &Row) -> Vec<Action> {
    of(row.source).map_or(Vec::new(), |f| button(row, &f).into_iter().chain(limit_button(&f)).collect())
}

/// $\lim_{n\to\infty}A_n$ の行を足すボタン（番号の文字 i〜n の、1 文字の添字だけ）
fn limit_button(f: &Family) -> Option<Action> {
    let [n] = f.letters.as_slice() else { return None };
    if f.style != Style::Sub || !matches!(n.as_str(), "i" | "j" | "k" | "l" | "m" | "n") {
        return None;
    }
    Some(Action { label: format!("{n} → ∞ の極限を描く"), what: Act::AddRows(vec![format!("\\lim_{{{n}\\to\\infty}}{}_{{{n}}}", latex_name(&f.name))]) })
}

fn button(row: &Row, f: &Family) -> Option<Action> {
    let missing: Vec<&String> = f.letters.iter().filter(|l| !row.params.contains_key(*l)).collect();
    if missing.is_empty() {
        return None;
    }
    // 座標の文字はスライダーにできないので、別の文字で 1 つを描く
    let fixed = |l: &str| crate::equation::coord_index(l).is_some() || matches!(l, "e" | "i" | "r" | "theta" | "phi" | "rho");
    if missing.iter().any(|l| fixed(l)) {
        let used: Vec<String> = defs_words(row);
        let mut free = ["b", "c", "p", "q", "h", "k", "m", "d", "a"].iter().filter(|c| !used.iter().any(|u| u == *c));
        let picked = f.letters.iter().map(|l| if row.params.contains_key(l) { Some(l.clone()) } else { free.next().map(|c| c.to_string()) }).collect::<Option<Vec<String>>>()?;
        {
            let args = picked.iter().map(|l| latex(l)).collect::<Vec<_>>().join(",");
            let name = latex_name(&f.name);
            let one = match f.style {
                Style::Sub => format!("{name}_{{{args}}}"),
                Style::Sup => format!("{name}^{{{args}}}"),
                Style::Call => format!("{name}\\left({args}\\right)"),
            };
            let new: Vec<String> = picked.iter().filter(|l| !row.params.contains_key(*l)).map(|l| format!("{}=1", latex(l))).collect();
            let label = format!("{} をスライダーにして {} を描く", picked.join(", "), f.shown(&picked));
            Some(Action { label, what: Act::AddRows(new.into_iter().chain([one]).collect()) })
        }
    } else {
        let names = missing.iter().map(|l| crate::expand::pretty_name(l)).collect::<Vec<_>>().join(", ");
        Some(Action { label: format!("{names} をスライダーにして描く"), what: Act::AddRows(missing.iter().map(|l| format!("{}=1", latex(l))).collect()) })
    }
}

/// 族の名前の LaTeX
fn latex_name(name: &str) -> String {
    match split_subscript(name) {
        Some((h, d)) => format!("{}_{{{d}}}", latex(h)),
        None => match name.strip_prefix("cal_") {
            Some(l) => format!("\\mathcal{{{l}}}"),
            None => latex(name),
        },
    }
}

/// ほかの行とこの行に出てくる名前（新しいスライダーの名前がぶつからないように）
fn defs_words(row: &Row) -> Vec<String> {
    let defs = crate::expand::current_defs();
    let mut out: Vec<String> = row.params.keys().cloned().collect();
    for l in defs.views.lines().into_iter().chain([row.source]) {
        out.extend(crate::parser::tokenize(l).into_iter().flatten().filter_map(|t| if let Tok::Var(v) = t.tok { Some(v) } else { None }));
    }
    out
}
