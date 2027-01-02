//! 描く行に関係の無い行とスライダーの値を、読み始める前に外す段（壊す検査 `core/scripts/fuzz/around.mjs` で見つけた取り違えの共通の直し）。
//!
//! 下の段（[`crate::generic::install`]）は、一覧の全部の行とスライダーの値を見て、読み方を決める。そのため、
//!
//! - $\sum_{k=1}^n$ の $k$ と同じ名前のスライダー $k=3$ があると、中の $k$ に 3 が入って、正しい公式が「偽」になる
//! - 使っていない $Q=\begin{pmatrix}1&2\\3&4\end{pmatrix}$ があると、「条件の行」と数えられて、真偽が決まらなくなる
//!
//! ことがあった。段ごとに直すのでなく、ここで 1 回だけ、字句だけを見て外す。
//!
//! | 始めから外すもの（[`kept`]） | 条件 |
//! |---|---|
//! | スライダーの値 | その名前が、一覧か描く行に出てきて、**どれも束縛された所**（∀・∃・∫・Σ・lim の中、集合の中、`f(x)=` の引数） |
//! | `名前=式` の行 | その名前が、ほかの行では束縛された所だけに出てくる |
//! | 空の行・括弧の閉じていない行 | いつも（その行の誤りは、その行を描くときに出る） |
//!
//! どの行にも名前の出てこない `名前=式`・`名前(文字)=式` の行は、始めからは外さない。行列 $A$ と成分 $a_{1j}$、三角形の角 $\angle A$、曲面 $X(u,v)$ と $K=0$、
//! 群 $G$ と $\langle2\rangle$ のように、名前を書かずに使う機能がたくさんあるため。全部の行で読んで**答えが決まらなかったときだけ**、
//! 右辺だけで決まる行（[`IMPLIED`] の名前を除く）を外して読み直し、真か偽に決まれば、それを答える（[`settled`]）
//!
//! 束縛された所は狭めに取る。迷う所は「自由に出てくる」と見て、何も外さない。条件の行・宣言・漸化式・言葉の行は、いつも残す

use crate::equation::{Plot, Space};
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
    /// `f(t)=…` の行の、関数の名前と引数
    called: Option<(String, Vec<String>)>,
    /// `x'`・`r''` のように、導関数で出てくる名前と、括弧もプライムも付けずに出てくる名前
    primed: BTreeSet<String>,
    bare: BTreeSet<String>,
    /// 束縛されていない所に出てくる名前（`head` の名前を除く）
    free: BTreeSet<String>,
    /// 束縛された所に出てくる名前
    bound: BTreeSet<String>,
    /// 空か、括弧の閉じていない行
    broken: bool,
    /// 何も決めない行か（値だけの式 `B(2,3)`）。一覧に描く行と同じ行があっても、描く行の条件ではない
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
    /// 読んでいる行: 外すと変わるかもしれない行があるときだけ（[`settled`]）
    static GIVEN: RefCell<Option<Given>> = const { RefCell::new(None) };
    /// 読み直している間
    static INSIDE: Cell<bool> = const { Cell::new(false) };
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

/// 読んでいる行: 一覧・使わない行を外した一覧・書いたままの文・書き直した後の文
#[derive(Clone)]
struct Given {
    src: String,
    fewer: String,
    /// 使わないスライダー
    sliders: Vec<String>,
    row: String,
    read: String,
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
                // ∫x dP・∫W dW の大文字は、積分の変数でなく、測度・確率過程の名前
                if op == "int" && name.starts_with(|c: char| c.is_uppercase()) {
                    continue;
                }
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
                // 条件に出てこない成分 ⦃(a,y)∣0≤y≤1⦄ の a は、外の文字
                let inside = |v: &str, a: usize, b: usize| t[a..b].iter().any(|x| matches!(x, Tok::Var(n) if n == v));
                if whole {
                    out.extend(names.into_iter().filter(|n| inside(n, bar + 1, end)).map(|n| (n, k, end)));
                }
                // ⦃式∣k∈ℤ, …⦄
                let mut from = bar + 1;
                // ⦃T⊆𝒫(X)∣X∈T⦄ の左は、式でなく宣言
                let declares = t[k + 1..bar].iter().any(|x| matches!(x, Tok::Sym('∈' | '⊂' | '⊆')));
                while from < end && !declares {
                    if let (Some(v), Some(Tok::Sym('∈'))) = (var(t.get(from)), t.get(from + 1)) {
                        // 左の式に出てくる名前だけ（⦃T∣X∈T⦄ の X は、外の文字）
                        if inside(&v, k + 1, bar) {
                            out.push((v, k, end));
                        }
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
    let mut out = Fact { plain: value && matches!(t.first(), Some(Tok::Var(_))), ..Fact::default() };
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
        if only_names(&t[at + 1..]) {
            let scalar = args.is_empty() || args.len() == 1 && !(t.get(at + 1) == Some(&&Tok::LParen) && closing(&t, at + 1) == Some(t.len() - 1)) && !t.contains(&&Tok::LMat);
            // 作用素 D(p)=p' は、D と書かない行（ker M）の読み方も決める
            out.closed = scalar && !t.contains(&&Tok::Prime) && out.free.iter().all(|n| n == "x" && name == "y");
            out.head = Some((name.clone(), !args.is_empty()));
        }
        if !args.is_empty() {
            out.called = Some((name, args));
        }
    }
    out
}

/// 名前を決めるだけの右辺か（深さ 0 に、関係・論理・2 つ目の式が無い）
fn only_names(t: &[&Tok]) -> bool {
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

type Line<'a> = (&'a str, bool, Rc<Fact>);

/// 名前ごとの、自由に・束縛されて出てくる行の数（行の多い一覧でも、行を外すたびに全部を見直さない）
#[derive(Default)]
struct Uses<'a> {
    free: HashMap<&'a str, usize>,
    bound: HashMap<&'a str, usize>,
    /// 引数の文字のうち、外の文字でもあるもの（[`outer_arguments`]）
    outer: BTreeSet<&'a str>,
}

impl<'a> Uses<'a> {
    fn of(facts: impl Iterator<Item = &'a Fact>, outer: BTreeSet<&'a str>) -> Self {
        let mut out = Uses { outer, ..Uses::default() };
        for f in facts {
            f.free.iter().for_each(|n| *out.free.entry(n).or_default() += 1);
            f.bound.iter().for_each(|n| *out.bound.entry(n).or_default() += 1);
        }
        out
    }

    fn remove(&mut self, f: &Fact) {
        for (names, count) in [(&f.free, &mut self.free), (&f.bound, &mut self.bound)] {
            names.iter().for_each(|n| {
                if let Some(c) = count.get_mut(n.as_str()) {
                    *c -= 1;
                }
            });
        }
    }

    /// 同じ名前を決める行 `same` を除いて、自由に出てくるか
    fn free(&self, name: &str, same: &[&Fact]) -> bool {
        self.outer.contains(name) || self.free.get(name).copied().unwrap_or(0) > same.iter().filter(|f| f.free.contains(name)).count()
    }

    fn bound(&self, name: &str, same: &[&Fact]) -> bool {
        self.bound.get(name).copied().unwrap_or(0) > same.iter().filter(|f| f.bound.contains(name)).count()
    }
}

/// 関数の行 `f(t)=…` の引数のうち、外の文字でもあるもの: 同じ関数の行がほかにもある `F(x)=…`・`F(a)=b`（値の条件）か、
/// 括弧の無い `x`（今の位置 x(t)）のある行があるとき。`x'` と書く行があれば、`x` は関数
fn outer_arguments<'a>(facts: &[&'a Fact]) -> BTreeSet<&'a str> {
    let mut count: HashMap<&str, usize> = HashMap::new();
    facts.iter().filter_map(|f| f.called.as_ref()).for_each(|c| *count.entry(&c.0).or_default() += 1);
    let moving = facts.iter().any(|f| f.primed.iter().any(|p| PLACES.contains(&p.as_str())));
    let place = |n: &str| !moving && PLACES.contains(&n) && facts.iter().any(|f| f.bare.contains(n));
    facts.iter().filter_map(|f| f.called.as_ref()).filter(|(n, _)| count[n.as_str()] > 1 || place(n)).flat_map(|c| c.1.iter().map(String::as_str)).collect()
}

/// 残す行。`unused`: どの行にも名前の出てこない行も外す。`idle`: 偽の所の行は、残しても使い方に数えない
fn left_after(lines: &[Line], own: &[Rc<Fact>], unused: bool, idle: Option<&[bool]>) -> Vec<bool> {
    let mut keep: Vec<bool> = lines.iter().map(|(_, mine, f)| if *mine { !f.plain } else { !f.broken }).collect();
    let counted = |k: usize| !lines[k].1 && idle.is_none_or(|i| i[k]);
    let mut heads: HashMap<&str, Vec<usize>> = HashMap::new();
    for (k, (_, mine, f)) in lines.iter().enumerate() {
        if let Some((n, _)) = f.head.as_ref().filter(|_| !mine) {
            heads.entry(n).or_default().push(k);
        }
    }
    if heads.is_empty() {
        return keep;
    }
    let facts: Vec<&Fact> = (0..lines.len()).filter(|&k| keep[k] && counted(k)).map(|k| &*lines[k].2).chain(own.iter().map(|f| &**f)).collect();
    let mut uses = Uses::of(facts.iter().copied(), outer_arguments(&facts));
    loop {
        let mut moved = false;
        for (k, (_, mine, f)) in lines.iter().enumerate() {
            let Some((name, called)) = f.head.as_ref().filter(|_| keep[k] && !mine) else { continue };
            let all = &heads[name.as_str()];
            // 同じ名前の行どうしは、互いの使い方に数えない
            let same: Vec<&Fact> = all.iter().filter(|&&j| keep[j] && counted(j)).map(|&j| &*lines[j].2).collect();
            // A_1 は、A_(i)・A_1,…,A_n でも使う
            let base = name.chars().next().map(|c| c.to_string()).filter(|b| b != name);
            if uses.free(name, &same) || base.is_some_and(|b| uses.free(&b, &[])) {
                continue;
            }
            let bound = uses.bound(name, &same);
            // A=(行列) と A=LU のように、2 行で決めている名前は残す
            let drop = bound && !called || unused && !bound && f.closed && !implied(name, *called) && all.iter().all(|&j| lines[j].2.closed);
            if drop {
                keep[k] = false;
                moved = true;
                if counted(k) {
                    uses.remove(f);
                }
            }
        }
        if !moved {
            return keep;
        }
    }
}

/// 一覧 `src` から、いつも関係の無い行を外した一覧と、外すスライダーの名前
pub(crate) fn kept(src: &str, rows: &[String], params: &Params) -> (Option<String>, Vec<String>) {
    chosen(src, rows, params, false)
}

/// [`kept`]。`unused`: どの行にも名前の出てこない行も外す
fn chosen(src: &str, rows: &[String], params: &Params, unused: bool) -> (Option<String>, Vec<String>) {
    if OFF.with(Cell::get) || rows.is_empty() {
        return (None, Vec::new());
    }
    // ⚙ の値などの式も、描く行と同じに数える
    let aside = crate::needed_rows::mentioned();
    let own: Vec<Rc<Fact>> = rows.iter().map(String::as_str).chain(aside.iter().flat_map(|a| a.lines()).flat_map(settings)).map(|r| fact(r.trim(), true)).collect();
    let mine = |l: &str| !l.trim().is_empty() && rows.iter().any(|r| r.trim() == l.trim());
    // 描く行と同じ行は、描く行として数えてある
    let lines: Vec<Line> = src.lines().map(|l| (l, mine(l), fact(l.trim(), false))).collect();
    // どの行も使わない行 y=sin x に出てくる x は、x の使い方に数えない
    let idle = left_after(&lines, &own, true, None);
    let keep = if unused { idle.clone() } else { left_after(&lines, &own, false, Some(&idle)) };
    let facts: Vec<&Fact> = lines.iter().zip(keep.iter().zip(&idle)).filter(|((_, mine, _), (k, i))| **k && **i && !mine).map(|((.., f), _)| &**f).chain(own.iter().map(|f| &**f)).collect();
    let uses = Uses::of(facts.iter().copied(), outer_arguments(&facts));
    let heads: BTreeSet<&str> = facts.iter().filter_map(|f| f.head.as_ref()).map(|h| h.0.as_str()).collect();
    let hidden = params.keys().filter(|n| (uses.bound(n, &[]) || unused && n.len() == 1 && !SIZES.contains(n.as_str())) && !uses.free(n, &[]) && !heads.contains(n.as_str())).cloned().collect();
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

fn implied(name: &str, called: bool) -> bool {
    let list = if called { IMPLIED_FUNCTIONS } else { IMPLIED };
    name.chars().next().is_none_or(|c| list.contains(c)) || !name.chars().skip(1).all(|c| c.is_ascii_digit())
}

/// スライダーから、`hidden` の名前を除いたもの
pub(crate) fn without(params: &Params, hidden: &[String]) -> Params {
    params.iter().filter(|(n, _)| !hidden.contains(n)).map(|(n, v)| (n.clone(), *v)).collect()
}

/// 一覧を入れた後に、外したスライダーの名前を覚える（[`crate::generic::install`]）。`given` は書いたままの描く行、`row` は書き直した後の描く行
pub(crate) fn remember(src: &str, given: Option<String>, row: Option<&String>, hidden: Vec<String>, params: &Params) {
    if !INSIDE.with(Cell::get) {
        let again = given.zip(row).and_then(|(g, r)| {
            let (fewer, sliders) = chosen(src, std::slice::from_ref(&g), params, true);
            (fewer.is_some() || !sliders.is_empty()).then(|| Given { src: src.into(), fewer: fewer.unwrap_or_else(|| src.into()), sliders, row: g, read: r.clone() })
        });
        GIVEN.with(|g| *g.borrow_mut() = again);
    }
    HIDDEN.with(|h| *h.borrow_mut() = row.filter(|_| !hidden.is_empty()).map(|r| (r.clone(), hidden)));
}

/// 描く行 `row`（書き直した後の文）に関係のあるスライダーだけ。一覧を入れた（[`crate::generic::install`]）すぐ後に呼ぶ
pub fn seen<'a>(row: &str, params: &'a Params) -> std::borrow::Cow<'a, Params> {
    HIDDEN.with(|h| match &*h.borrow() {
        Some((r, hidden)) if r == row => std::borrow::Cow::Owned(without(params, hidden)),
        _ => std::borrow::Cow::Borrowed(params),
    })
}

/// これから読む行の控え（読む間に、ほかの行の読み込みで消えるので、先に取っておく）
pub(crate) struct Kept(Option<Given>);

pub(crate) fn given(source: &str) -> Kept {
    Kept(if INSIDE.with(Cell::get) { None } else { GIVEN.with(|g| g.borrow().clone().filter(|g| g.read == source)) })
}

/// 答えの決まらなかった行を、使わない行を外して読み直す。真か偽に決まらなければ、元の答えのまま
pub(crate) fn settled(read: Result<Plot, String>, kept: Kept, params: &Params, space: &Space) -> Result<Plot, String> {
    let Some(given) = kept.0 else { return read };
    let kind = |plot: &Plot| crate::expand::kind_label().unwrap_or_else(|| plot.kind_label());
    // n∈ℕ を、選んだ 1 つの値だけで調べた答えも、決まっていない
    const ONE: &str = "選んだ元の今の値で調べました";
    if read.as_ref().is_ok_and(|p| !kind(p).contains("決められません") && !kind(p).contains("だけでは決まりません")) && !crate::expand::noted(&|n| n.contains(ONE)) {
        return read;
    }
    let sliders = without(params, &given.sliders);
    INSIDE.with(|i| i.set(true));
    let (found, ..) = crate::expand::recorded(|| {
        let found = crate::expand::isolated(|| {
            let mut own = [given.row.clone()];
            let _defs = crate::generic::install(&given.fewer, &mut own, &sliders).ok()?;
            let plot = crate::equation::compile_with(&own[0], &sliders, space).ok()?;
            let k = kind(&plot);
            let sure = ["成り立つ（真）", "成り立たない（偽）", "一般には成り立たない（偽）"].iter().any(|w| k.starts_with(w));
            (sure && !crate::expand::noted(&|n| n.contains(ONE))).then(|| (k, crate::expand::notes(), plot))
        });
        // 段ごとの「今の行」の記録を、この行のものに戻す
        let mut own = [given.row.clone()];
        crate::expand::isolated(|| drop(crate::generic::install(&given.src, &mut own, params)));
        found
    });
    INSIDE.with(|i| i.set(false));
    let Some((k, notes, plot)) = found else { return read };
    crate::expand::clear_notes();
    crate::expand::set_kind(k);
    notes.iter().for_each(|n| crate::expand::add_note(n));
    Ok(plot)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left(src: &[&str], row: &str, sliders: &[&str]) -> (Vec<String>, Vec<String>) {
        let params: Params = sliders.iter().map(|n| (n.to_string(), 2.0.into())).collect();
        let text = src.join("\n");
        let (kept, hidden) = chosen(&text, &[row.to_string()], &params, true);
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
        // 出てこない名前は、そのまま（大きさを決める n など）
        assert!(!hidden(&[], "y=x", "n"));
        // 条件の無い成分・左に出てこない名前・測度の名前
        assert!(!hidden(&[], "⦃(a,y)∣0<=y<=1⦄", "a") && hidden(&[], "⦃(a,y)∣0<=y<=a⦄", "a"));
        assert!(!hidden(&[], "⦃s∣s>0∧a∈B⦄", "a") && !hidden(&[], "⦃T⊆ {cal_P} (X)∣X∈T⦄", "X"));
        // 値の条件 F(a)=b の a
        assert!(!hidden(&["F(x)=x^(2)", "F(a)=b"], "F(3)=6", "a"));
        assert!(!hidden(&[], "@int(W,0,1)(2W)", "W"));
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
    fn unused_rows_stay_at_first() {
        let first = |src: &str| kept(src, &["A∩B=B∩A".into()], &Params::new()).0;
        assert_eq!(first("q=3\nQ= ⟦1,2;3,4⟧"), None);
        assert_eq!(first("q=3\n\ny=((").as_deref(), Some("q=3"));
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
