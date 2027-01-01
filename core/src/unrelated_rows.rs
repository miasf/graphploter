//! 描く行に関係の無い行とスライダーの値を、読み始める前に外す段（壊す検査 `core/scripts/fuzz/around.mjs` で見つけた取り違えの共通の直し）。
//!
//! 下の段（[`crate::generic::install`]）は、一覧の全部の行とスライダーの値を見て、読み方を決める。そのため、
//!
//! - $\sum_{k=1}^n$ の $k$ と同じ名前のスライダー $k=3$ があると、中の $k$ に 3 が入って、正しい公式が「偽」になる
//! - 使っていない $Q=\begin{pmatrix}1&2\\3&4\end{pmatrix}$ があると、「条件の行」と数えられて、真偽が決まらなくなる
//!
//! ことがあった。段ごとに直すのでなく、ここで 1 回だけ、字句だけを見て外す。
//!
//! | 外すもの | 条件 |
//! |---|---|
//! | スライダーの値 | その名前が、一覧か描く行に出てきて、**どれも束縛された所**（∀・∃・∫・Σ・lim の中、集合の中、`f(x)=` の引数） |
//! | 1 文字のスライダーの値 | その名前が、どこにも出てこない（[`SIZES`] を除く）。読む段が、中で使う文字に同じ字を選んでも、値が入らない |
//! | `名前=式` の行 | その名前が、ほかの行では束縛された所だけに出てくる |
//! | `名前=式`・`名前(文字)=式` の行 | その名前が、ほかのどの行にも出てこず、式の中に決めていない文字も無い（[`IMPLIED`] の名前・面や曲線の行を除く） |
//! | 空の行・括弧の閉じていない行 | いつも（その行の誤りは、その行を描くときに出る） |
//!
//! 束縛された所は狭めに取る。迷う所は「自由に出てくる」と見て、何も外さない。条件の行・宣言・漸化式・言葉の行は、いつも残す

use crate::eval::Params;
use crate::parser::{written_tokens, Rel, Tok};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

/// 名前を書かずに使う機能のある名前の、頭の 1 文字（計量 $g$・確率 $P$・頂点と辺 $V,E$・微分 $d$・単位行列 $I$・群 $G$・体 $K$・枠 $W$・母数 $k,m$・
/// 曲率を測る面と曲線 $X,S,c$ など）と、座標・媒介変数
const IMPLIED: &str = "gPVEdeiIOCDJGKWSXHNFTnkmftruvwxz";
/// 出てこなくても使うことのあるスライダー（大きさ $n$・時刻 $t$・母数 $k,m$・次元 $d$）
const SIZES: &str = "ntkmd";
/// 引数のある行（1 変数の数の関数）で、同じく残す名前
const IMPLIED_FUNCTIONS: &str = "fxyzrPpEVFHT";
/// `x(t)=…` を、括弧の無い `x` でも使う名前（位置）
const PLACES: &[&str] = &["x", "y", "z", "r", "theta", "phi", "rho"];

/// 行 1 つの、文だけで決まること
#[derive(Default)]
struct Fact {
    /// 外してよい形の行（`名前=式`・`名前(文字)=式`）の名前と、引数があるか
    head: Option<(String, bool)>,
    /// 右辺だけで決まる行か（`h(s)=s²`・`Q=(行列)`。面 `X(u,v)=…`・曲線 `c(t)=(…)` の行と、決めていない文字のある行は違う）
    closed: bool,
    /// `x(t)=…` の行の、関数の名前と引数（[`PLACES`]）
    place: Option<(String, Vec<String>)>,
    /// `x'`・`r''` のように、導関数で出てくる名前と、括弧もプライムも付けずに出てくる名前
    primed: BTreeSet<String>,
    bare: BTreeSet<String>,
    /// 束縛されていない所に出てくる名前（`head` の名前を除く）
    free: BTreeSet<String>,
    /// 束縛された所に出てくる名前
    bound: BTreeSet<String>,
    /// 空か、括弧の閉じていない行
    broken: bool,
    /// 何も決めない行か（値だけの式 `B(2,3)`・`d/dx …=…`）。一覧に描く行と同じ行があっても、描く行の条件ではない
    plain: bool,
}

/// 覚えておく行の数。超えたら忘れて、また読む（答えは変わらない）
const KEEP: usize = 8192;

thread_local! {
    static FACTS: RefCell<HashMap<String, Rc<Fact>>> = RefCell::new(HashMap::new());
    /// 描く行（書き直した後の文）と、その行で外したスライダーの名前
    static HIDDEN: RefCell<Option<(String, Vec<String>)>> = const { RefCell::new(None) };
    static OFF: Cell<bool> = const { Cell::new(false) };
    static LEVEL: Cell<usize> = const { Cell::new(0) };
}

/// 一覧を入れている間（中で、書き直した一覧をもう 1 度入れる段がある）
pub(crate) struct Level;

impl Drop for Level {
    fn drop(&mut self) {
        LEVEL.with(|l| l.set(l.get() - 1));
    }
}

/// 一覧を入れ始める。ほかの一覧を入れている途中でなければ、`fresh` を呼ぶ
pub(crate) fn entered(fresh: impl FnOnce()) -> Level {
    let level = LEVEL.with(|l| l.replace(l.get() + 1));
    if level == 0 {
        fresh();
    }
    Level
}

/// 何も外さない（外しても同じ答えかを比べるテスト用）
#[doc(hidden)]
pub fn set_whole(on: bool) {
    OFF.with(|o| o.set(on));
}

/// `open` で開く括弧の、閉じる所
fn closing(t: &[&Tok], open: usize) -> Option<usize> {
    let mut depth = 0;
    for (k, x) in t.iter().enumerate().skip(open) {
        depth += step(x);
        if depth == 0 {
            return Some(k);
        }
    }
    None
}

fn step(t: &Tok) -> i32 {
    match t {
        Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃') => 1,
        Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => -1,
        _ => 0,
    }
}

/// `from` から、今の括弧の終わりか、深さ 0 で `stop` に当たる所まで
fn until(t: &[&Tok], from: usize, stop: impl Fn(&Tok) -> bool) -> usize {
    let mut depth = 0;
    for (k, x) in t.iter().enumerate().skip(from) {
        if depth == 0 && stop(x) {
            return k;
        }
        depth += step(x);
        if depth < 0 {
            return k;
        }
    }
    t.len()
}

fn var(t: Option<&&Tok>) -> Option<String> {
    match t {
        Some(Tok::Var(v)) => Some(v.clone()),
        _ => None,
    }
}

/// 項の終わり（Σ・lim の中身の端）
fn ends_term(t: &Tok) -> bool {
    matches!(t, Tok::Plus | Tok::Minus | Tok::PlusMinus | Tok::MinusPlus | Tok::Comma | Tok::Semi | Tok::Rel(_) | Tok::Sym('∈' | '∉' | '∋' | '≠' | '∧' | '∨' | '⇒' | '⇐' | '⇔' | '∣' | '∪' | '∩' | '∖' | '△'))
}

/// 束縛する範囲（名前・始め・終わり）
fn scopes(t: &[&Tok]) -> Vec<(String, usize, usize)> {
    let mut out = Vec::new();
    for (k, x) in t.iter().enumerate() {
        match x {
            Tok::Op(op) if t.get(k + 1) == Some(&&Tok::LParen) => {
                let (Some(name), Some(shut)) = (var(t.get(k + 2)), closing(t, k + 1)) else { continue };
                let head = (name.clone(), k + 2, k + 3);
                match (op.as_str(), t.get(k + 3)) {
                    ("forall" | "exists" | "unique", Some(Tok::RParen | Tok::Sym('∈'))) => out.extend([head, (name, shut, until(t, shut + 1, |_| false))]),
                    // ∃! u∈[0,π] は @unique(u,0,π)
                    ("unique", Some(Tok::Comma)) => out.extend([head, (name, shut, until(t, shut + 1, |_| false))]),
                    ("int", Some(Tok::Comma)) if t.get(shut + 1) == Some(&&Tok::LParen) => {
                        let Some(end) = closing(t, shut + 1) else { continue };
                        out.extend([head, (name, shut, end)]);
                    }
                    ("sum" | "prod" | "lim" | "limsup" | "liminf" | "bigcup" | "bigcap", Some(Tok::Comma | Tok::Sym('∈'))) => out.extend([head, (name, shut, until(t, shut + 1, ends_term))]),
                    ("sumset" | "prodset", Some(Tok::Semi)) => out.push((name, k + 2, until(t, shut + 1, ends_term))),
                    _ => {}
                }
            }
            Tok::Sym('⦃') => {
                let Some(end) = closing(t, k) else { continue };
                let bar = until(t, k + 1, |x| *x == Tok::Sym('∣'));
                if t.get(bar) != Some(&&Tok::Sym('∣')) {
                    continue;
                }
                // ⦃x∣…⦄・⦃x∈A∣…⦄・⦃(x,y)∣…⦄
                let first = if t.get(k + 1) == Some(&&Tok::LParen) { k + 2 } else { k + 1 };
                let mut names = Vec::new();
                let mut at = first;
                while let Some(v) = var(t.get(at)) {
                    names.push(v);
                    at += 1;
                    if t.get(at) != Some(&&Tok::Comma) {
                        break;
                    }
                    at += 1;
                }
                let whole = if first == k + 2 { t.get(at) == Some(&&Tok::RParen) && at + 1 == bar } else { at == bar || t.get(at) == Some(&&Tok::Sym('∈')) };
                if whole {
                    out.extend(names.into_iter().map(|n| (n, k, end)));
                }
                // ⦃式∣k∈ℤ, …⦄
                let mut from = bar + 1;
                while from < end {
                    if let (Some(v), Some(Tok::Sym('∈'))) = (var(t.get(from)), t.get(from + 1)) {
                        out.push((v, k, end));
                    }
                    from = until(t, from, |x| matches!(x, Tok::Comma | Tok::Sym('∧'))) + 1;
                }
            }
            _ => {}
        }
    }
    out
}

/// 関数の行の頭 `名前(文字, …)=` の、名前・引数・`=` の所。引数が無ければ空
fn head(t: &[&Tok]) -> Option<(String, Vec<String>, usize)> {
    let name = var(t.first())?;
    let mut args = Vec::new();
    let mut at = 1;
    if t.get(1) == Some(&&Tok::LParen) {
        loop {
            args.push(var(t.get(at + 1)).filter(|a| *a != name && !args.contains(a))?);
            at += 2;
            match t.get(at)? {
                Tok::Comma => {}
                Tok::RParen => break,
                _ => return None,
            }
        }
        at += 1;
    }
    (t.get(at) == Some(&&Tok::Rel(Rel::Eq)) && t.len() > at + 1).then_some((name, args, at))
}

/// 名前 1 つか、`{by_F}`・`{dX}` のような言葉の中の名前
fn names_in(v: &str) -> Vec<String> {
    let mut out = vec![v.to_string()];
    if v.chars().count() > 1 && !v.chars().skip(1).all(|c| c.is_ascii_digit()) {
        for part in v.split('_') {
            out.push(part.to_string());
            out.extend(part.strip_prefix('d').filter(|r| !r.is_empty()).map(String::from));
            // {vec_AB} は点 A・B
            if part.chars().all(|c| c.is_ascii_uppercase()) {
                out.extend(part.chars().map(|c| c.to_string()));
            }
        }
    }
    // f_1 は f も使うと見る
    out.extend(v.char_indices().nth(1).filter(|(at, _)| v[*at..].bytes().all(|b| b.is_ascii_digit())).map(|(at, _)| v[..at].to_string()));
    out
}

/// 行を読む。`own`: 描く行（頭の名前も引数も、ほかの行が決めていれば使う名前）
fn read(line: &str, own: bool) -> Fact {
    let mut depth = 0i32;
    let mut low = 0;
    for c in line.chars() {
        depth += i32::from("([⦃⟦".contains(c)) - i32::from(")]⦄⟧".contains(c));
        low = low.min(depth);
    }
    // 半開区間 [0,1) があるので、角括弧と丸括弧は区別しない
    if line.trim().is_empty() || depth > 0 && low >= 0 {
        return Fact { broken: true, ..Fact::default() };
    }
    let all = |line: &str| line.chars().filter(|c| c.is_alphabetic()).map(|c| c.to_string()).collect();
    let Ok(tokens) = written_tokens(line) else { return Fact { free: all(line), ..Fact::default() } };
    let t: Vec<&Tok> = tokens.iter().map(|t| &t.tok).filter(|t| **t != Tok::Eof).collect();
    let mut spans = scopes(&t);
    let named = if own { None } else { head(&t) };
    if let Some((_, args, _)) = &named {
        spans.extend(args.iter().map(|a| (a.clone(), 0, t.len())));
    }
    let states = |x: &Tok| matches!(x, Tok::Rel(_) | Tok::Comma | Tok::Semi | Tok::Ellipsis | Tok::Sym('∈' | '∉' | '≠' | '⇔' | '⇒' | '⇐' | '∧' | '∨' | '∣')) || !matches!(x, Tok::Sym(_)) && crate::parser::is_convergence(x);
    let value = until(&t, 0, states) == t.len() && !line.contains(['∼', '∽', '≈', '→', '↦', ':', '⟂', '⊨', 'は', 'が', 'の']);
    let mut out = Fact { plain: value || t.first() == Some(&&Tok::Op("diff".into())), ..Fact::default() };
    for (k, x) in t.iter().enumerate() {
        match x {
            Tok::Var(v) => {
                match t.get(k + 1) {
                    Some(Tok::Prime) => out.primed.insert(v.clone()),
                    Some(Tok::LParen) => false,
                    _ => out.bare.insert(v.clone()),
                };
                for n in names_in(v) {
                    if spans.iter().any(|(s, a, b)| *s == n && (*a..*b).contains(&k)) {
                        out.bound.insert(n);
                    } else if k > 0 || named.is_none() {
                        out.free.insert(n);
                    }
                }
            }
            Tok::Str(s) => out.free.extend(s.chars().filter(|c| c.is_alphabetic()).map(|c| c.to_string())),
            _ => {}
        }
    }
    if let Some((name, args, at)) = named {
        if settled(&t[at + 1..]) {
            let scalar = args.is_empty() || args.len() == 1 && !(t.get(at + 1) == Some(&&Tok::LParen) && closing(&t, at + 1) == Some(t.len() - 1)) && !t.contains(&&Tok::LMat);
            // 作用素 D(p)=p' は、D と書かない行（ker M）の読み方も決める
            out.closed = scalar && !t.contains(&&Tok::Prime) && out.free.iter().all(|n| n == "x" && name == "y");
            out.head = Some((name.clone(), !args.is_empty()));
        }
        if PLACES.contains(&name.as_str()) && !args.is_empty() {
            out.place = Some((name, args));
        }
    }
    out
}

/// 名前を決めるだけの右辺か（深さ 0 に、関係・論理・2 つ目の式が無い）
fn settled(t: &[&Tok]) -> bool {
    until(t, 0, |x| matches!(x, Tok::Comma | Tok::Semi | Tok::Rel(_) | Tok::Ellipsis | Tok::Str(_) | Tok::Sym('∈' | '∉' | '≠' | '⇔' | '⇒' | '⇐' | '∧' | '∨' | '∣'))) == t.len()
}

fn fact(line: &str, own: bool) -> Rc<Fact> {
    let key = format!("{}{line}", if own { '>' } else { ' ' });
    if let Some(f) = FACTS.with(|f| f.borrow().get(&key).cloned()) {
        return f;
    }
    let new = Rc::new(read(line, own));
    FACTS.with(|f| {
        let mut f = f.borrow_mut();
        if f.len() >= KEEP {
            f.clear();
        }
        f.insert(key, new.clone());
    });
    new
}

/// 一覧 `src` から関係の無い行を外した一覧と、外すスライダーの名前
pub(crate) fn kept(src: &str, rows: &[String], params: &Params) -> (Option<String>, Vec<String>) {
    if OFF.with(Cell::get) || rows.is_empty() {
        return (None, Vec::new());
    }
    // ⚙ の値などの式も、描く行と同じに数える
    let aside = crate::needed_rows::mentioned();
    let own: Vec<Rc<Fact>> = rows.iter().map(String::as_str).chain(aside.iter().flat_map(|a| a.lines()).flat_map(settings)).map(|r| fact(r.trim(), true)).collect();
    let mine = |l: &str| !l.trim().is_empty() && rows.iter().any(|r| r.trim() == l.trim());
    // 描く行と同じ行は、描く行として数えてある
    let lines: Vec<(&str, bool, Rc<Fact>)> = src.lines().map(|l| (l, mine(l), fact(l.trim(), false))).collect();
    let mut keep: Vec<bool> = lines.iter().map(|(_, mine, f)| if *mine { !f.plain } else { !f.broken }).collect();
    loop {
        let drop = lines.iter().enumerate().find(|(k, (_, mine, f))| {
            let Some((name, called)) = f.head.as_ref().filter(|_| keep[*k] && !mine) else { return false };
            // 同じ名前の行どうしは、互いの使い方に数えない
            let others = lines.iter().zip(&keep).filter(|((_, mine, o), k)| **k && !mine && o.head.as_ref().is_none_or(|h| h.0 != *name)).map(|((.., o), _)| o).chain(&own);
            // A_1 は、A_(i)・A_1,…,A_n でも使う
            let base = name.chars().next().map(|c| c.to_string()).filter(|b| b != name);
            let mut bound = false;
            for o in others {
                if o.free.contains(name) || base.as_ref().is_some_and(|b| o.free.contains(b)) || soft(o, name, &lines, &own) {
                    return false;
                }
                bound |= o.bound.contains(name);
            }
            // A=(行列) と A=LU のように、2 行で決めている名前は残す
            let alone = || lines.iter().filter(|(.., o)| o.head.as_ref().is_some_and(|h| h.0 == *name)).all(|(.., o)| o.closed);
            bound && !called || !bound && f.closed && !implied(name, *called) && alone()
        });
        let Some((k, _)) = drop else { break };
        keep[k] = false;
    }
    let left: Vec<&Rc<Fact>> = lines.iter().zip(&keep).filter(|((_, mine, _), k)| **k && !mine).map(|((.., f), _)| f).chain(&own).collect();
    let apart = |n: &str| n.len() == 1 && !SIZES.contains(n);
    let hidden = params
        .keys()
        .filter(|n| (apart(n) || left.iter().any(|f| f.bound.contains(*n))) && !left.iter().any(|f| f.free.contains(*n) || f.head.as_ref().is_some_and(|h| h.0 == **n) || soft(f, n, &lines, &own)))
        .cloned()
        .collect();
    let src = keep.contains(&false).then(|| lines.iter().zip(&keep).filter(|(_, k)| **k).map(|((l, ..), _)| *l).collect::<Vec<_>>().join("\n"));
    (src, hidden)
}

/// ⚙ の値の行（`鍵=値`・`@名前 鍵=値`）の中の式と名前。鍵の字（`line`）と、`true`・`stft` のような言葉は、名前でない
fn settings(line: &str) -> impl Iterator<Item = &str> {
    let (head, value) = line.split_once('=').map_or(("", line), |(k, v)| (k.trim(), v));
    let word = |t: &str| t.len() > 1 && t.bytes().all(|b| b.is_ascii_alphabetic());
    let name = head.strip_prefix('@').and_then(|k| k.split_once(' ')).map(|(n, _)| n);
    name.into_iter().chain(Some(value.trim()).filter(|v| head.is_empty() || !word(v)))
}

/// 行 `f`（`x(t)=cos t`）の引数 `name` が、ほかの行の括弧の無い `x`（今の位置 x(t)）にも効くか。`x'` と書く行があれば、`x` は関数
fn soft(f: &Fact, name: &str, lines: &[(&str, bool, Rc<Fact>)], own: &[Rc<Fact>]) -> bool {
    let Some((place, _)) = f.place.as_ref().filter(|p| p.1.iter().any(|a| a == name)) else { return false };
    let others = || lines.iter().filter(|l| !l.1).map(|l| &l.2).chain(own).filter(|o| !std::ptr::eq(&***o, f));
    others().any(|o| o.bare.contains(place)) && !others().any(|o| o.primed.iter().any(|p| PLACES.contains(&p.as_str())))
}

fn implied(name: &str, called: bool) -> bool {
    let list = if called { IMPLIED_FUNCTIONS } else { IMPLIED };
    name.chars().next().is_none_or(|c| list.contains(c)) || !name.chars().skip(1).all(|c| c.is_ascii_digit())
}

/// スライダーから、`hidden` の名前を除いたもの
pub(crate) fn without(params: &Params, hidden: &[String]) -> Params {
    params.iter().filter(|(n, _)| !hidden.contains(n)).map(|(n, v)| (n.clone(), *v)).collect()
}

/// 一覧を入れた後に、外したスライダーの名前を覚える（[`crate::generic::install`]）。`row` は書き直した後の描く行
pub(crate) fn remember(row: Option<&String>, hidden: Vec<String>) {
    HIDDEN.with(|h| *h.borrow_mut() = row.filter(|_| !hidden.is_empty()).map(|r| (r.clone(), hidden)));
}

/// 描く行 `row`（書き直した後の文）に関係のあるスライダーだけ。一覧を入れた（[`crate::generic::install`]）すぐ後に呼ぶ
pub fn seen<'a>(row: &str, params: &'a Params) -> std::borrow::Cow<'a, Params> {
    HIDDEN.with(|h| match &*h.borrow() {
        Some((r, hidden)) if r == row => std::borrow::Cow::Owned(without(params, hidden)),
        _ => std::borrow::Cow::Borrowed(params),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left(src: &[&str], row: &str, sliders: &[&str]) -> (Vec<String>, Vec<String>) {
        let params: Params = sliders.iter().map(|n| (n.to_string(), 2.0.into())).collect();
        let text = src.join("\n");
        let (kept, hidden) = kept(&text, &[row.to_string()], &params);
        (kept.unwrap_or(text).lines().map(String::from).collect(), hidden)
    }

    #[test]
    fn sliders_of_bound_letters() {
        let hidden = |src: &[&str], row: &str, n: &str| left(src, row, &[n]).1 == [n.to_string()];
        assert!(hidden(&[], "@sum(k,1,n) k=((n(n+1))/(2))", "k"));
        assert!(!hidden(&[], "@sum(k,1,n) k=((n(n+1))/(2))", "n"));
        assert!(!hidden(&[], "@sum(k,1,k) k=1", "k"));
        assert!(!hidden(&[], "@sum(k,1,3) k+k", "k"));
        assert!(hidden(&[], "@int(t,0,x)(f(t)) =1", "t"));
        assert!(!hidden(&[], "@int(t,0,t)(f(t)) =1", "t"));
        assert!(hidden(&[], "@forall(a∈ℝ) a^(2)>=0", "a"));
        assert!(!hidden(&[], "(@forall(a∈ℝ) a^(2)>=0)∧a=1", "a"));
        assert!(hidden(&[], "⦃a∣(a∈ℝ)∧(a>1)⦄=(1,∞)", "a"));
        assert!(!hidden(&[], "⦃x∣(x∈ℝ)∧(x>a)⦄=(1,∞)", "a"));
        assert!(hidden(&[], "⦃2k∣k∈ℤ⦄", "k"));
        assert!(!hidden(&[], "⦃ax∣x∈S⦄", "a"));
        // 引数の文字と、その関数を値で使う行
        assert!(hidden(&["f(a)=a^(2)"], "f(3)=9", "a"));
        assert!(!hidden(&["f(a)=a^(2)"], "f(a)=9", "a"));
        assert!(!hidden(&["x(t)=cos t"], "x=1", "t"));
        assert!(hidden(&["x(t)=cos t"], "x'^(2)+x^(2)=1", "t"));
        assert!(hidden(&["x(t)=cos t"], "x(0)=1", "t"));
        // 描く行の頭
        assert!(!hidden(&[], "f(a)=3", "a"));
        // 出てこない名前。大きさを決める n などは、そのまま
        assert!(hidden(&[], "y=x", "b") && !hidden(&[], "y=x", "n") && !hidden(&[], "y=x", "a1"));
    }

    #[test]
    fn names_in_the_settings() {
        let of = |t: &'static str| settings(t).collect::<Vec<_>>();
        assert_eq!(of("line=true"), Vec::<&str>::new());
        assert_eq!(of("tfMap=stft"), Vec::<&str>::new());
        assert_eq!(of("point=(a,1)"), ["(a,1)"]);
        assert_eq!(of("@A seed=7"), ["A", "7"]);
        assert_eq!(of("(k,2)"), ["(k,2)"]);
    }

    #[test]
    fn rows_that_nothing_uses() {
        let stay = |src: &[&str], row: &str| left(src, row, &[]).0;
        assert!(stay(&["q=3", "h(s)=s^(2)", "Q= ⟦1,2;3,4⟧", "U=(⦃1,2⦄)", "", "y=((", "y=sin(x)"], "A∩B=B∩A").is_empty());
        // 使う行・使う行が使う行
        assert_eq!(stay(&["h(s)=qs", "q=3", "a=2"], "h(1)=3"), ["h(s)=qs", "q=3"]);
        // 束縛された名前を決める行
        assert!(stay(&["x=2", "k=3"], "@sum(k,1,9) k=@int(x,0,3)(x)").is_empty());
        assert_eq!(stay(&["x=2"], "@int(t,0,x)(t) =2"), ["x=2"]);
        // 番号で使う行・描く行の左辺で使う行
        assert_eq!(stay(&["A_1=[0,1]", "A_2=[1,2]"], "@bigcup(i,1,2) A_(i)=[0,2]").len(), 2);
        assert_eq!(stay(&["A= ⟦1,2;3,4⟧"], "{kappa} (A)=3").len(), 1);
        assert_eq!(stay(&["B=(1,2)"], "f(B)=3").len(), 1);
        assert_eq!(stay(&["A=(1,2)", "B=(4,6)"], "abs({vec_AB})=5").len(), 2);
        assert_eq!(stay(&["A= ⟦2,1;6,5⟧", "A=LU"], "U_22=2").len(), 2);
        assert_eq!(stay(&["D(p)=p'", "M(p)=xp"], "@ker M=⦃0⦄").len(), 2);
        // 条件・宣言・乱数・名前を書かずに使うもの
        let given = ["a>0", "A∈M_2(ℝ)", "X∼N(0,1)", "a_(n+1)=2a_(n)", "g=dx^(2)+dy^(2)", "k=a=3", "Y(u,v)=(u,v,uv)", "A= ⟦a,b;b,a⟧", "G=ℤ/6ℤ"];
        assert_eq!(stay(&given, "b=1"), given);
        // 描く行そのもの
        assert_eq!(stay(&["h(x)=x^(2)"], "h(x)=x^(2)"), ["h(x)=x^(2)"]);
    }
}
