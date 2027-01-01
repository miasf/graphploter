//! 集合の集合の文を読んで値にする。文は 1 度だけ式の木（[`Node`]・[`Cond`]）に読み、選ぶ計算 {X ∈ 𝒫(A) ∣ 条件} は木を要素ごとに計算する。

use std::rc::Rc;

use super::super::setmath::Num;
use super::chosen::{range, Chosen, Verdict};
use super::value::{chosen, Item, Set};
use super::{bare, braced, interval, is_family, is_family_name, name_of, outside, power, split, LABEL, OPERATIONS};
use crate::eval::{as_real, Program};
use crate::parser::{Expr, Formula, SetE};

/// 集合の式（文字の入らない部分は、読んだときに計算してある）
#[derive(Debug)]
pub(super) enum Node {
    Const(Set),
    /// 束縛した文字
    Var(String),
    Op(char, Box<Node>, Box<Node>),
    Power(Box<Node>),
    List(Vec<Elem>),
    /// 文字の入った、ふつうの集合 [0, n]
    Plain(SetE),
    /// 条件は、書いた文と一緒に
    Builder { binds: Vec<Bind>, conds: Rc<Vec<(String, Cond)>>, head: Box<Elem> },
    /// 段 v_(k)（番号の式）
    Stage(Rc<super::numerals::Tower>, Expr),
    /// 自作の定義 s(A)=A∪⦃A⦄ に集合を渡したもの
    Call { params: Vec<String>, args: Vec<Elem>, body: Box<Node> },
    /// 集合の集合の、要素のすべての和・共通部分
    Big(char, Box<Node>),
    /// 対称群 S_n（元は n! 個あるので、1 つずつ作る）
    Symmetric(usize),
}

/// 要素の式
#[derive(Debug)]
pub(super) enum Elem {
    Const(Item),
    Var(String),
    Set(Box<Node>),
    /// 文字の入った数・点の式
    Expr(Expr),
    /// 集合・置換の入った組 (A, B)
    Tuple(Vec<Elem>),
    Perm(super::perms::Perm),
    /// 個数・置換の値の入った数の式 |A|・σ(1)
    Number(Number),
}

/// 数の式の命令と、そこに入れる値
#[derive(Debug)]
pub(super) struct Number {
    program: Box<Program>,
    vars: Vec<Slot>,
}

/// 文字が動く集合
#[derive(Debug)]
pub(super) struct Bind {
    pub var: String,
    /// 組のまま動かす (A, B) ∈ E の、成分の文字
    pub parts: Vec<String>,
    pub over: Node,
}

impl Bind {
    /// 文字に値を入れる（組なら、成分ごとに）
    pub(super) fn put(&self, item: Item, env: &mut Env) -> Result<(), String> {
        if self.parts.is_empty() {
            env.push((self.var.clone(), item));
            return Ok(());
        }
        let values: Vec<Item> = match &item {
            Item::Tuple(v) => v.to_vec(),
            Item::Point(p) => p.iter().map(|n| Item::Point(vec![n.clone()])).collect(),
            i => vec![i.clone()],
        };
        if values.len() != self.parts.len() {
            return Err(format!("({}) の成分の数が、{} の成分の数と違います", self.parts.join(", "), item.text()));
        }
        env.extend(self.parts.iter().cloned().zip(values));
        Ok(())
    }
}

#[derive(Debug)]
pub(super) enum Cond {
    And(Vec<Cond>),
    Or(Vec<Cond>),
    Not(Box<Cond>),
    Iff(Box<Cond>, Box<Cond>),
    /// 要素・集合の関係
    Rel(char, Elem, Elem),
    /// 数の比べ（差の式の、文字と個数の値を入れる命令）。`order` は、文字どうし・文字と数の大小だけのときの、比べる数
    Num { program: Box<Program>, vars: Vec<Slot>, rel: char, order: Option<Vec<Num>> },
    Quant { all: bool, bind: Box<Bind>, body: Box<Cond> },
    /// ただ 1 つ ∃!
    One { bind: Box<Bind>, body: Box<Cond> },
}

/// 数の式に入れる値
#[derive(Debug)]
pub(super) enum Slot {
    /// 束縛した数の文字
    Var(String),
    /// 集合の個数（束縛した文字が数なら絶対値）
    Count(Node),
    /// 集合の階数
    Rank(Node),
    /// 置換の値 σ(k)
    Image(super::perms::Perm, Box<Number>),
    /// 置換の符号
    Sign(super::perms::Perm),
    /// 有限集合の元を動く和・積・最大・最小 $\sum_{a\in A}a$・$\max A$
    Over(Fold, String, Node, Box<Number>),
}

/// [`Slot::Over`] のまとめ方
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Fold {
    Sum,
    Product,
    Max,
    Min,
}

/// [`Slot::Over`] に読む書き方の頭
const FOLDS: [(&str, Fold); 6] = [("@sumset(", Fold::Sum), ("@prodset(", Fold::Product), ("@maxof(", Fold::Max), ("@supof(", Fold::Max), ("@minof(", Fold::Min), ("@infof(", Fold::Min)];

/// 動く集合 `A` の元をまとめる式 `@sumset(a; a∈A) a^(2)`・`@maxof(A)` の、初めの 1 つ: （始まり・終わり・まとめ方・文字・集合の文・中身の文）。
/// 集合が、動く文字を使わない式なら読まない（ふつうの数の式のまま）
fn folded(s: &str, scope: &[String]) -> Option<(usize, usize, Fold, String, String, String)> {
    let (at, (head, fold)) = FOLDS.iter().filter_map(|h| Some((s.find(h.0)?, *h))).min_by_key(|h| h.0)?;
    let open = at + head.len() - 1;
    let end = open + matching(&s[open..])?;
    let inner = &s[open + 1..end];
    if matches!(fold, Fold::Max | Fold::Min) {
        return mentions(inner, scope).then(|| (at, end + 1, fold, "a".into(), inner.trim().into(), "a".into()));
    }
    let (v, cond) = inner.split_once(';')?;
    let (w, set) = cond.split_once('∈')?;
    let v = name_of(v).filter(|v| name_of(w).as_ref() == Some(v))?;
    if !mentions(set, scope) || !outside(set, |c| ",∧∨".contains(c)).is_empty() {
        return None;
    }
    // 中身は、次の + − の手前まで（Σ の項の読み方と同じ）
    let rest = &s[end + 1..];
    let first = rest.len() - rest.trim_start().len();
    let stop = outside(rest, |c| matches!(c, '+' | '-')).into_iter().map(|p| p.0).find(|k| *k > first).unwrap_or(rest.len());
    let body = rest[..stop].trim();
    (!body.is_empty()).then(|| (at, end + 1 + stop, fold, v, set.trim().into(), body.into()))
}

/// 今の文字の値
pub(super) type Env = Vec<(String, Item)>;

/// 名前の定義を開く深さ（輪を止める）
const DEEP: usize = 32;

/// 文を読んで、値にする
pub(super) fn set(text: &str) -> Result<Set, String> {
    node(text, &[], 0)?.value(&mut Vec::new())
}

/// 段の右辺を、前の段と番号を値にして計算する
pub(super) fn stage(right: &str, last: (&str, Set), index: (&str, i64)) -> Result<Set, String> {
    // 前の段 v_(…) を、束縛した文字 1 つに替える
    let own = "laststage".to_string();
    let mut text = String::new();
    let mut rest = right;
    while let Some(k) = rest.find(&format!("{}_(", last.0)).or_else(|| rest.find(&format!("{{{}}}_(", last.0))) {
        let open = k + rest[k..].find('(').unwrap_or(0);
        let end = matching(&rest[open..]).ok_or("段の番号の括弧が閉じていません")?;
        text.push_str(&rest[..k]);
        text.push_str(&format!("{{{own}}}"));
        rest = &rest[open + end + 1..];
    }
    text.push_str(rest);
    let scope = [own.clone(), index.0.to_string()];
    let number = Item::Point(vec![Num::of(index.1 as f64)]);
    super::with_letters(&scope[..1], || node(&text, &scope, 0))?.value(&mut vec![(own, Item::Set(last.1)), (index.0.to_string(), number)])
}

/// 次の数 `n+1=右辺` を、`letter` に前の数の集合を入れて計算する
pub(super) fn successor(right: &str, letter: &str, last: Set) -> Result<Set, String> {
    let scope = [letter.to_string()];
    super::with_letters(&scope, || node(right, &scope, 0))?.value(&mut vec![(letter.to_string(), Item::Set(last))])
}

/// 文を条件の木に
pub(super) fn sentence(text: &str) -> Result<Cond, String> {
    condition(text, &[], 0)
}

/// 集合の階数
pub(super) fn rank(s: &Set) -> Result<f64, String> {
    super::universe::rank(s).map(|n| n as f64).ok_or_else(|| format!("{} の階数は決まりません（空集合から作った、有限の段の集合だけです）", s.text()))
}

pub(crate) fn quoted(text: &str) -> String {
    text.replace("{cal_P}", "𝒫").replace('⦃', "{").replace('⦄', "}").trim().to_string()
}

/// 読んだ式に、束縛した文字が残っていなければ計算しておく
fn fold(n: Node, free: bool) -> Result<Node, String> {
    match n {
        Node::Const(_) => Ok(n),
        n if !free => Ok(Node::Const(n.value(&mut Vec::new())?)),
        n => Ok(n),
    }
}

/// 文に、束縛した文字が出てくるか
fn mentions(text: &str, scope: &[String]) -> bool {
    !scope.is_empty() && words(text).any(|w| scope.contains(&w))
}

/// 文の中の名前（字句に分ける。分けられなければ全部の文字）
pub(super) fn words(text: &str) -> impl Iterator<Item = String> {
    // ⋃・⋂ の命令は、字句に分けられない
    let text = &text.replace("@cupof", " ").replace("@capof", " ");
    let toks: Vec<String> = match crate::parser::tokenize(text) {
        Ok(t) => t.into_iter().filter_map(|t| if let crate::parser::Tok::Var(v) = t.tok { Some(v) } else { None }).collect(),
        Err(_) => text.chars().filter(|c| c.is_alphabetic()).map(String::from).collect(),
    };
    toks.into_iter()
}

/// 集合の位置の文
pub(super) fn node(text: &str, scope: &[String], depth: usize) -> Result<Node, String> {
    if depth > DEEP {
        return Err("集合の定義が、自分自身を使っています".into());
    }
    let t = bare(text);
    // 有限集合の商 A/R は、類を書き並べた集合の集合（文書 36 の RG4）
    if let Some(made) = crate::views::quotient::finite::family(t) {
        return node(&made?, &[], depth + 1);
    }
    let free = mentions(t, scope);
    // 剰余の集合 ℤ/nℤ は、代表元 0〜n−1 の集合
    if let Some(n) = crate::textbook::residues(t).filter(|_| !free) {
        return Ok(Node::Const(Set::of((0..n).map(|v| Item::Point(vec![Num::of(v as f64)])).collect())));
    }
    if super::digits::is(t) {
        return super::digits::set(t).map(Node::Const);
    }
    // 文字も集合の集合も無い、ふつうの集合
    let calls = t.contains('(') && super::sentence::calls(t);
    // 置換を並べた {id, (1 2)}
    let permuted = || braced(t).is_some() && super::perms::parts(t).is_some_and(|v| v.iter().any(|p| super::perms::read(p, scope, depth).is_some()));
    if !free && !super::perms::is_group(t) && !is_family(t) && !permuted() && !calls && !super::labelled(t) && !super::over_families(t) {
        return ordinary(t).and_then(super::digits::lift_all).map(Node::Const);
    }
    if let Some(s) = super::numerals::all(t) {
        return Ok(Node::Const(s));
    }
    if t.strip_prefix("@bigcup").is_some_and(super::numerals::endless) {
        return Err("終わりの無い段の和（すべての有限の段の和集合）は、有限の計算では調べ切れません。V_4 のように、段を 1 つ決めてください".into());
    }
    if let Some(s) = super::super::set_algebra::family_value(t).filter(|_| super::from_algebra(t)) {
        return s.map(Node::Const);
    }
    if let Some(x) = crate::views::finite_topology::tops_of(t) {
        return crate::views::finite_topology::tops(x).map(Node::Const);
    }
    // 演算（∪・∖・△ は左から、∩ はそれより強い）
    for signs in [&['∪', '∖', '△'][..], &['∩'][..]] {
        if let Some((k, c)) = outside(t, |c| signs.contains(&c)).last() {
            let (a, b) = (node(&t[..*k], scope, depth + 1)?, node(&t[k + c.len_utf8()..], scope, depth + 1)?);
            return fold(Node::Op(*c, Box::new(a), Box::new(b)), free);
        }
    }
    if let Some(n) = super::perms::symmetric(t) {
        return n.map(Node::Symmetric);
    }
    if let Some((n, right)) = super::perms::named(t) {
        crate::expand::note_used(&name_of(t).unwrap_or_default());
        if super::perms::whole(n, &right) {
            return Ok(Node::Symmetric(n));
        }
        return super::perms::collected(n, &right).map(Node::Const);
    }
    let factors = factors(t);
    if factors.len() > 1 && (free || super::product(t) || factors.iter().any(|f| is_family(f))) {
        let mut out = node(&factors[0], scope, depth + 1)?;
        for f in &factors[1..] {
            out = Node::Op('×', Box::new(out), Box::new(node(f, scope, depth + 1)?));
        }
        return fold(out, free);
    }
    if let Some(inner) = power(t) {
        return fold(Node::Power(Box::new(node(inner, scope, depth + 1)?)), free);
    }
    if let Some(name) = name_of(t) {
        if scope.contains(&name) {
            return Ok(Node::Var(name));
        }
    }
    if let Some((tower, index)) = super::numerals::stage(t) {
        let e = crate::parser::parse_with(index, &crate::expand::names()).map_err(|e| format!("番号「{index}」を読めません: {e}"))?;
        crate::views::note_sliders(index, &crate::expand::sliders());
        return fold(Node::Stage(tower, e), free);
    }
    if let Some((params, args, body)) = super::call(t).or_else(|| super::sentence::call(t)) {
        crate::expand::note_used(&name_of(&t[..t.find('(').unwrap_or(0)]).unwrap_or_default());
        let args = args.iter().map(|a| elem(a, scope, depth + 1)).collect::<Result<_, _>>()?;
        let body = super::with_letters(&params, || node(&body, &params, depth + 1))?;
        return fold(Node::Call { params, args, body: Box::new(body) }, free);
    }
    if let Some((sign, inner)) = super::big(t) {
        return fold(Node::Big(sign, Box::new(node(inner, scope, depth + 1)?)), free);
    }
    if let Some(name) = name_of(t) {
        if is_family_name(&name) {
            let defs = crate::expand::current_defs();
            let claim = defs.views.get(&name).filter(|c| c.label == LABEL).ok_or_else(|| format!("集合 {name} は定義されていません"))?;
            crate::expand::note_used(claim.name());
            crate::views::note_sliders(&claim.line, &crate::expand::sliders());
            let right = claim.line.split_once('=').map_or("", |s| s.1);
            return node(right, &[], depth + 1);
        }
    }
    if let Some(inner) = braced(t) {
        // 商 D/R は、同値関係のときだけ
        if let Some(d) = crate::textbook::cosets::divided(t) {
            if let Some(why) = super::sentence::not_equivalence(&d)? {
                return Err(format!("{} は作れません。関係 {} が{why}", quoted(&d.shown), quoted(&d.relation)));
            }
        }
        let sides = split(inner, |c| c == '∣');
        return match sides.as_slice() {
            [""] => Ok(Node::Const(Set::empty())),
            [list] => {
                let parts = split(list, |c| c == ',');
                let read = |i: &str| crate::parser::parse_with(i, &crate::expand::names()).ok().filter(|_| !mentions(i, scope));
                let tags = parts.iter().any(|i| read(i).is_some_and(|e| tag(&e).is_some()));
                let one = |i: &str| match read(i).filter(|e| tags && matches!(e, Expr::Var(_) | Expr::Const(_))) {
                    Some(e) => member(&e, t).map(Elem::Const),
                    None => elem(i, scope, depth + 1),
                };
                fold(Node::List(parts.into_iter().map(one).collect::<Result<_, _>>()?), free)
            }
            [head, cond] => {
                // 外に同じ名前の文字があるときも、内側の文字が勝つ（計算は後ろから引く）
                let n = match builder(head, cond, scope, depth + 1) {
                    // 動く集合の決まっていない {y ∣ 0 ≤ y ≤ x} は、ふつうの集合
                    Err(e) if !is_family(t) => Node::Plain(crate::parser::parse_set(t, &crate::expand::names()).map_err(|_| e)?),
                    n => n?,
                };
                fold(n, free)
            }
            _ => Err(format!("{} の書き方が読めません", quoted(t))),
        };
    }
    let set = crate::parser::parse_set(t, &crate::expand::names()).map_err(|e| format!("集合「{}」を読めません: {e}", quoted(t)))?;
    Ok(Node::Plain(set))
}

/// ふつうの集合（名前・区間・数を並べたもの）
fn ordinary(t: &str) -> Result<Set, String> {
    if t == "∅" || braced(t) == Some("") {
        return Ok(Set::empty());
    }
    crate::views::note_sliders(t, &crate::expand::sliders());
    let set = crate::parser::parse_set(t, &crate::expand::names());
    let set = match set {
        Ok(s) => Ok(crate::views::topology::underived(&s)?),
        e => e,
    };
    if let Some(n) = crate::claim::undefined_name(t, set.as_ref().ok(), &crate::expand::sliders()) {
        return Err(crate::expand::cycles::undefined(&n));
    }
    let set = set.map_err(|e| format!("集合「{}」を読めません: {e}", quoted(t)))?;
    if let SetE::Named(n) = &set {
        if crate::expand::set_def(n).is_none() {
            return Err(crate::expand::cycles::undefined(&n));
        }
    }
    // 名前の先の、並べた集合
    let mut listed = set.clone();
    for _ in 0..DEEP {
        let SetE::Named(n) = &listed else { break };
        let Some(s) = crate::expand::set_def(n) else { break };
        listed = s;
    }
    let tags = matches!(&listed, SetE::Finite(items) if items.iter().any(|e| tag(e).is_some()));
    // 要素の値が無い・決めていない文字を使っている
    if let (SetE::Finite(items), true) = (&listed, tags || matches!(set, SetE::Finite(_))) {
        return Ok(Set::of(items.iter().map(|e| if tags { member(e, t) } else { point(e, t) }).collect::<Result<_, _>>()?));
    }
    super::plain(&set)
}

/// 値を決めていない 1 つの文字なら、その名前（$\mathcal P(\{a,b,c\})$ の a。数でなく、札として見分ける）
fn tag(e: &Expr) -> Option<String> {
    let Expr::Var(n) = e else { return None };
    super::letter(n).then(|| n.clone())
}

/// 札の混ざった並びの要素（$\{a,b,c,d,e\}$ の e も、数でなく札）
fn member(e: &Expr, text: &str) -> Result<Item, String> {
    use crate::parser::Constant;
    Ok(match e {
        Expr::Const(Constant::E) => Item::Tag("e".into()),
        Expr::Const(Constant::I) => Item::Tag("i".into()),
        // 札と並べた文字は、もとの集合に無くても札（{a, d} ∈ 𝒫({a, b, c}) は偽）
        Expr::Var(n) if super::free_letter(n) => Item::Tag(n.clone()),
        e => point(e, text)?,
    })
}

/// 数か点の式の値
pub(super) fn point(e: &Expr, text: &str) -> Result<Item, String> {
    let e = match e {
        Expr::Var(n) => crate::expand::defined_point(n).unwrap_or_else(|| e.clone()),
        e => e.clone(),
    };
    let sliders = crate::expand::sliders();
    let parts = match crate::expand::expand(&e, &sliders)? {
        Expr::Tuple(v) => v,
        e => vec![e],
    };
    let value = |e: &Expr| -> Result<Num, String> {
        if let Some(e) = crate::eval::param_error_in(e, &[], &sliders) {
            return Err(e);
        }
        super::super::setmath::number(e).ok_or_else(|| format!("{} の要素の値が決まりません（要素は、数・点・集合で書いてください）", quoted(text)))
    };
    parts.iter().map(value).collect::<Result<_, _>>().map(Item::Point)
}

/// 要素 1 つの文の値（決めていない 1 文字の名前は、札）
pub(super) fn item(text: &str) -> Result<Item, String> {
    if let Some(e) = crate::parser::parse_with(text, &crate::expand::names()).ok().filter(|e| matches!(e, Expr::Var(n) if super::free_letter(n))) {
        return member(&e, text);
    }
    elem(text, &[], 0)?.value(&mut Vec::new())
}

/// 数・点の式の値（引数を集合とは読まない）
pub(crate) fn point_of(text: &str) -> Result<Item, String> {
    point(&crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?, text)
}

/// 要素の位置の文
pub(super) fn elem(text: &str, scope: &[String], depth: usize) -> Result<Elem, String> {
    let t = bare(text);
    if t.is_empty() {
        return Err("集合の要素が書かれていません".into());
    }
    if let Some(n) = name_of(t).filter(|n| scope.contains(n)) {
        return Ok(Elem::Var(n));
    }
    // 巡回 (1 2) の括弧は外さない
    if let Some(p) = super::perms::read(text.trim(), scope, depth).or_else(|| super::perms::read(t, scope, depth)) {
        return p.map(|p| match p {
            super::perms::Perm::Known(p) => Elem::Const(Item::perm(p)),
            p => Elem::Perm(p),
        });
    }
    // 集合・置換を成分に持つ組
    if t.starts_with('(') && super::perms::parts(t).is_some_and(|v| v.iter().any(|p| super::component(p, scope))) {
        let parts = super::perms::parts(t).unwrap_or_default();
        // 1 要素の波括弧は、小数部分と同じ字で届く
        let read = |p: &str| elem(&crate::textbook::braces::as_set(p).unwrap_or_else(|| p.to_string()), scope, depth);
        let parts = parts.into_iter().map(read).collect::<Result<Vec<_>, _>>()?;
        return Ok(match parts.iter().map(|e| if let Elem::Const(i) = e { Some(i.clone()) } else { None }).collect::<Option<Vec<_>>>() {
            Some(v) => Elem::Const(Item::tuple(v)),
            None => Elem::Tuple(parts),
        });
    }
    if mentions(t, scope) && braced(t).is_none() && outside(t, |c| OPERATIONS.contains(&c)).is_empty() && (t.contains("abs(") || t.contains("{count}") || super::perms::called(t).is_some()) {
        return number(t, scope, depth).map(Elem::Number);
    }
    let named = || match crate::parser::parse_set(t, &[]) {
        Ok(SetE::Named(n)) => !crate::expand::sliders().contains_key(&n) && crate::expand::is_set_name(&n),
        Ok(SetE::Numbers(_)) => true,
        _ => false,
    };
    if is_family(t) || super::sentence::call(t).is_some() || super::numerals::stage(t).is_some() || super::big(t).is_some() || super::product(t) || t == "∅" || braced(t).is_some() || interval(t) || named() || !outside(t, |c| OPERATIONS.contains(&c)).is_empty() || super::super::families::alone(t).is_some() {
        return Ok(match node(t, scope, depth)? {
            Node::Const(s) => Elem::Const(Item::Set(s)),
            n => Elem::Set(Box::new(n)),
        });
    }
    let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| format!("要素「{}」を読めません: {e}", quoted(t)))?;
    if mentions(t, scope) {
        return Ok(Elem::Expr(e));
    }
    if let Some(n) = tag(&e) {
        return Ok(Elem::Const(Item::Tag(n)));
    }
    crate::views::note_sliders(t, &crate::expand::sliders());
    point(&e, t).and_then(super::digits::lift).map(Elem::Const)
}

const QUANTIFIERS: [&str; 3] = ["@forall", "@exists", "@unique"];

/// 途中から始まる ∀・∃ の位置まで（その後ろの記号は、∀・∃ の中のもの: `p∧∀x∈A (x∈F∨x∈G)`）
fn before_scope(t: &str) -> &str {
    let at = outside(t, |c| c == '@').into_iter().map(|p| p.0).find(|k| QUANTIFIERS.iter().any(|q| t[*k..].starts_with(q)));
    &t[..at.unwrap_or(t.len())]
}

/// 条件の「かつ」の並び（全体をくくる括弧・カンマも開く）
pub(crate) fn conjuncts(text: &str) -> Vec<&str> {
    let t = bare(text);
    // カンマで並べた条件の全体をくくる括弧（組 (0, 1) には関係の記号が無い）
    if t.starts_with('(') && matching(t) == Some(t.len() - 1) {
        let inner = &t[1..t.len() - 1];
        if split(inner, |c| c == ',').iter().all(|p| p.starts_with('@') || !outside(p, |c| super::RELATIONS.contains(&c) || "<>≤≥∨⇒⇔".contains(c)).is_empty()) {
            return conjuncts(inner);
        }
    }
    // ∃・∀ は後ろの全部に掛かる。ただし、動く文字の出てこない所からは、次の条件（∀x∈A ∃y∈A (x<y), A≠ℚ）
    if QUANTIFIERS.iter().any(|q| t.starts_with(q)) {
        return match after_scope(t) {
            Some((k, next)) => {
                let mut v = vec![t[..k].trim()];
                v.extend(conjuncts(&t[next..]));
                v
            }
            None => vec![t],
        };
    }
    let near = before_scope(t);
    match outside(t, |c| c == ',' || c == '∧').first() {
        _ if !outside(near, |c| "∨⇒⇔⊕".contains(c)).is_empty() && outside(t, |c| c == ',').is_empty() => vec![t],
        Some((k, c)) => {
            let mut v = conjuncts(&t[..*k]);
            v.extend(conjuncts(&t[k + c.len_utf8()..]));
            v
        }
        None => vec![t],
    }
}

/// ∀・∃ で始まる文の、量化の届く終わりと、次の条件の始まり
fn after_scope(t: &str) -> Option<(usize, usize)> {
    let mut vars = Vec::new();
    let mut at = 0;
    while let Some(open) = QUANTIFIERS.iter().find_map(|q| t[at..].strip_prefix(q)).map(|r| t.len() - r.trim_start().len()) {
        let end = open + matching(&t[open..]).filter(|_| t[open..].starts_with('('))?;
        vars.extend(words(t[open + 1..end].split(['∈', ';']).next()?));
        at = end + 1 + (t[end + 1..].len() - t[end + 1..].trim_start().len());
    }
    // 括弧で囲った中身の後の「かつ」は、量化の外
    let group = t[at..].starts_with('(').then(|| matching(&t[at..]).map(|e| at + e + 1)).flatten();
    let tail = |k: usize, c: char| (k, k + c.len_utf8());
    outside(&t[at..], |c| c == ',' || c == '∧').into_iter().map(|(k, c)| (k + at, c)).find_map(|(k, c)| {
        let rest = &t[k + c.len_utf8()..];
        let next = outside(rest, |c| c == ',').first().map_or(rest, |e| &rest[..e.0]);
        let mut own: Vec<String> = Vec::new();
        for q in ["@forall(", "@exists(", "@unique("] {
            own.extend(next.split(q).skip(1).filter_map(|p| words(p.split('∈').next()?).next()));
        }
        let free = words(next).any(|w| vars.contains(&w) && !own.contains(&w));
        let closed = group.is_some_and(|g| t[g..k].trim().is_empty());
        (!free && (c == ',' || closed)).then(|| tail(k, c))
    })
}

/// 直積の因子の文（`A×B`・`V^(2)` を開く。1 つだけなら、そのまま）
pub(super) fn factors(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for f in split(bare(text), |c| c == '×') {
        let up = outside(f, |c| c == '^').last().map(|p| p.0);
        let power = up.and_then(|k| {
            let n = f[k + 1..].trim().trim_start_matches('(').trim_end_matches(')').trim();
            let sliders = crate::expand::sliders();
            let v = n.parse::<f64>().ok().or_else(|| sliders.get(n).map(|v| v.re))?;
            // 数の集合・区間の冪（ℝ^2・{0,1}^4）は、今までの道
            let base = f[..k].trim();
            let own = name_of(base).is_some_and(|b| is_family_name(&b)) || super::perms::is_group(base) || is_family(base);
            (own && v.fract() == 0.0 && (1.0..=64.0).contains(&v)).then(|| {
                crate::views::note_sliders(n, &sliders);
                (base.to_string(), v as usize)
            })
        });
        match power {
            Some((base, n)) => out.extend(std::iter::repeat_n(base, n)),
            None => out.push(f.to_string()),
        }
    }
    out
}

/// 虚数単位と同じ字の番号 i を、1 つの名前に替えた文（範囲 $i\in\{1,2,3\}$・$1\le i<4$ が書いてあるときだけ）
const INDEX: &str = "indexi";

fn lettered(head: &str, parts: &[String]) -> Option<(String, Vec<String>)> {
    let given = parts.iter().chain([&head.to_string()]).any(|p| {
        let at = outside(p, |c| c == '∈' || "<>≤≥".contains(c)).first().copied();
        at.is_some() && split(&p.replace("<=", "≤").replace(">=", "≥"), |c| c == '∈' || "<>≤≥,".contains(c)).contains(&"i")
    });
    if !given || crate::expand::sliders().contains_key("i") {
        return None;
    }
    let put = |t: &str| crate::basis::renamed(t, "i", INDEX).unwrap_or_else(|| t.to_string());
    Some((put(head), parts.iter().map(|p| put(p)).collect()))
}

/// 不等式の連なり $1\le i<j\le3$ だけで範囲を書いた、整数の番号 `name` の動く数
fn index_range(name: &str, conds: &[String], letters: &[String]) -> Option<Result<Vec<Item>, String>> {
    let mut ends: [Option<f64>; 2] = [None, None];
    for c in conds {
        let c = c.replace("<=", "≤").replace(">=", "≥");
        let at = outside(&c, |c| "<>≤≥=".contains(c));
        let sides = split(&c, |c| "<>≤≥=".contains(c));
        let Some(k) = sides.iter().position(|s| name_of(s).as_deref() == Some(name)) else { continue };
        let up = |r: char| matches!(r, '<' | '≤');
        if at.is_empty() || !(at.iter().all(|r| up(r.1)) || at.iter().all(|r| matches!(r.1, '>' | '≥'))) {
            continue;
        }
        let rising = up(at[0].1);
        let value = |s: &str| {
            let v = crate::equation::eval_constant_with(s, &crate::expand::sliders()).ok()?.0;
            crate::views::note_sliders(s, &crate::expand::sliders());
            v.is_finite().then_some(v)
        };
        // 間の、まだ範囲の決まっていない番号は飛ばす
        let find = |mut it: Box<dyn Iterator<Item = usize>>| it.find(|j| !name_of(sides[*j]).is_some_and(|n| letters.contains(&n))).and_then(|j| value(sides[j]));
        let (before, after) = (find(Box::new((0..k).rev())), find(Box::new(k + 1..sides.len())));
        let (low, high) = if rising { (before, after) } else { (after, before) };
        ends[0] = [ends[0], low].into_iter().flatten().reduce(f64::max);
        ends[1] = [ends[1], high].into_iter().flatten().reduce(f64::min);
    }
    let [Some(a), Some(b)] = ends else { return None };
    let (a, b) = (a.ceil(), b.floor());
    if b - a > 1e7 {
        return Some(Err(format!("番号 {name} の範囲が広すぎて、1 つずつ動かせません")));
    }
    // 端の < は、条件として後で調べる
    Some(Ok((0..=(b - a).max(-1.0) as i64).map(|k| Item::Point(vec![Num::of(a + k as f64)])).filter(|_| b >= a).collect()))
}

/// {頭 ∣ 条件}
fn builder(head: &str, cond: &str, scope: &[String], depth: usize) -> Result<Node, String> {
    let mut parts: Vec<String> = conjuncts(cond).into_iter().map(String::from).collect();
    let mut head = head.trim().to_string();
    // {X ⊆ A ∣ …} の頭の条件
    if let [(k, _)] = outside(&head, |c| matches!(c, '∈' | '⊆' | '⊂')).as_slice() {
        parts.insert(0, head.clone());
        head.truncate(*k);
        head = head.trim().to_string();
    }
    if let Some((h, p)) = lettered(&head, &parts) {
        (head, parts) = (h, p);
    }
    let mut inner = scope.to_vec();
    let mut binds = Vec::new();
    // 条件は、動く文字が全部分かってから読む（{X ∣ 0 ∈ X, X ⊆ A} のように、先に書いてもよい）
    let mut later: Vec<String> = Vec::new();
    let mut used: Vec<String> = words(&head).collect();
    // m, n ∈ S の、カンマで分かれた前の名前
    let mut waiting: Vec<String> = Vec::new();
    // 集合の集合を動く文字（条件と頭の 𝒫(x) の中でも集合）と、置換を動く文字
    let mut sets: Vec<String> = Vec::new();
    let mut perms: Vec<String> = Vec::new();
    for p in &parts {
        let at = outside(p, |c| super::RELATIONS.contains(&c) || "<>≤≥".contains(c));
        if let ([], Some(n)) = (at.as_slice(), name_of(p)) {
            waiting.push(n);
            continue;
        }
        // (A, B) ∈ V×V
        if let [(k, '∈')] = at.as_slice() {
            let right = &p[k + '∈'.len_utf8()..];
            let names = tuple_names(&p[..*k]);
            let fresh = |n: &String| !binds.iter().any(|b: &Bind| b.var == *n || b.parts.contains(n)) && !scope.contains(n);
            if let Some(names) = names.filter(|v| v.iter().all(fresh)) {
                let t = tuple(names, right, &inner, depth, true)?;
                sets.extend(t.sets);
                perms.extend(t.perms);
                inner.extend(t.names);
                binds.extend(t.binds);
                continue;
            }
        }
        if let [(k, c @ ('∈' | '⊆' | '⊂' | '⊊'))] = at.as_slice() {
            if let Some(n) = name_of(&p[..*k]) {
                let names: Vec<String> = waiting.drain(..).chain([n]).collect();
                // 頭に出てくる、まだ動く集合の決まっていない文字: ここで動かす
                let free = |n: &String| !binds.iter().any(|b: &Bind| b.var == *n || b.parts.contains(n));
                let fresh = names.iter().all(|n| used.contains(n) && free(n)) && (!crate::expand::is_set_name(&names[0]) || super::perms::parts(&head).is_some());
                if fresh {
                    let right = &p[k + c.len_utf8()..];
                    if *c != '∈' || is_family(right) {
                        sets.extend_from_slice(&names);
                    }
                    let permuted = *c == '∈' && (super::perms::is_group(right) || super::braced(bare(right)).is_some_and(|i| split(i, |c| c == ',').iter().all(|e| super::perms::written(e))));
                    if permuted {
                        perms.extend_from_slice(&names);
                    }
                    for n in names {
                        let over = node(right, &inner, depth)?;
                        let over = if *c == '∈' { over } else { Node::Power(Box::new(over)) };
                        let over = match over {
                            Node::Power(b) if matches!(*b, Node::Const(_)) => Node::Const(Node::Power(b).value(&mut Vec::new())?),
                            o => o,
                        };
                        binds.push(Bind { var: n.clone(), parts: Vec::new(), over });
                        inner.push(n.clone());
                        // 真部分集合
                        if *c == '⊊' {
                            later.push(format!("{n}⊊{right}"));
                        }
                    }
                    continue;
                }
                for n in names {
                    later.push(format!("{n}{}", &p[*k..]));
                }
                continue;
            }
        }
        later.push(p.clone());
    }
    // 不等式だけで範囲を書いた番号 1 ≤ i < 4
    let sliders = crate::expand::sliders();
    used.retain(|n| !inner.contains(n) && (n.chars().count() == 1 || n == INDEX) && !sliders.contains_key(n) && !crate::expand::is_defined(n));
    used.dedup();
    let loose = used;
    for n in &loose {
        if inner.contains(n) {
            continue;
        }
        if let Some(range) = index_range(n, &later, &loose) {
            binds.push(Bind { var: n.clone(), parts: Vec::new(), over: Node::Const(Set::of(range?)) });
            inner.push(n.clone());
        }
    }
    if binds.is_empty() {
        return Err(format!("{} の中で動く文字の範囲を、X ⊆ A や n ∈ {{1, 2, 3}} のように書いてください", quoted(&head)));
    }
    super::with_letters(&sets, || {
        super::perms::with(&perms, || {
            let conds = later.iter().map(|p| Ok((p.clone(), condition(p, &inner, depth)?))).collect::<Result<_, String>>()?;
            Ok(Node::Builder { binds, conds: Rc::new(conds), head: Box::new(elem(&head, &inner, depth)?) })
        })
    })
}

/// 組を動かす束縛 $(A,B)\in E$
struct Tupled {
    names: Vec<String>,
    binds: Vec<Bind>,
    /// 値が集合・置換の文字
    sets: Vec<String>,
    perms: Vec<String>,
}

/// 組の文字 `names` が `right` を動く束縛。`apart` で、直積の因子の数が成分の数と同じなら、成分ごとに分ける。分けられなければ組のまま
fn tuple(names: Vec<String>, right: &str, scope: &[String], depth: usize, apart: bool) -> Result<Tupled, String> {
    let (mut sets, mut perms) = (Vec::new(), Vec::new());
    let each = factors(right);
    let matched = each.len() == names.len();
    for (n, r) in names.iter().zip(&each).filter(|_| matched) {
        if is_family(r) {
            sets.push(n.clone());
        }
        if super::perms::is_group(r) {
            perms.push(n.clone());
        }
    }
    if matched && apart {
        let binds = names.iter().zip(&each).map(|(n, r)| Ok(Bind { var: n.clone(), parts: Vec::new(), over: node(r, scope, depth)? })).collect::<Result<_, String>>()?;
        return Ok(Tupled { names, binds, sets, perms });
    }
    let bind = Bind { var: format!("({})", names.join(",")), parts: names.clone(), over: node(right, scope, depth)? };
    if !matched {
        // 名前の集合の成分が集合かは、元を 1 つ見る
        let sample = bind.over.value(&mut Vec::new()).ok().and_then(|s| s.items().and_then(|v| v.first().cloned()));
        if let Some(Item::Tuple(v)) = sample {
            for (n, i) in names.iter().zip(v.iter()) {
                match i {
                    Item::Set(_) => sets.push(n.clone()),
                    Item::Perm(_) => perms.push(n.clone()),
                    _ => {}
                }
            }
        }
    }
    Ok(Tupled { names, binds: vec![bind], sets, perms })
}

/// 組 `(A,B)` に書いた、互いに違う文字
fn tuple_names(text: &str) -> Option<Vec<String>> {
    let names: Vec<String> = super::perms::parts(text).filter(|_| text.trim().starts_with('('))?.into_iter().map(name_of).collect::<Option<_>>()?;
    (names.len() > 1 && names.iter().enumerate().all(|(k, n)| !names[..k].contains(n))).then_some(names)
}

/// 条件
pub(super) fn condition(text: &str, scope: &[String], depth: usize) -> Result<Cond, String> {
    let t = bare(text);
    let go = |s: &str| condition(s, scope, depth);
    if let (true, Some((k, next))) = (QUANTIFIERS.iter().any(|q| t.starts_with(q)), after_scope(t)) {
        return Ok(Cond::And(vec![go(&t[..k])?, go(&t[next..])?]));
    }
    for op in QUANTIFIERS {
        let Some(rest) = t.strip_prefix(op) else { continue };
        let bad = || format!("{} の書き方が読めません（∀a∈X, a>0 の形で書いてください）", quoted(t));
        let rest = rest.trim_start();
        let end = matching(rest).filter(|_| rest.starts_with('(')).ok_or_else(bad)?;
        // 範囲を書かない ∃m は、実数の全体
        let (var, over) = rest[1..end].split_once('∈').unwrap_or((&rest[1..end], "ℝ"));
        let body = rest[end + 1..].trim_start_matches([' ', ',']);
        // 組のまま動かす ∀(A,B)∈E。無限の直積の上なら成分ごとの量化に（∃! は、組の数を数えるので分けない）
        if let Some(names) = tuple_names(var) {
            let endless = op != "@unique" && node(over, scope, depth).and_then(|n| n.value(&mut Vec::new())).is_ok_and(|s| s.count().is_none());
            let t = tuple(names, over, scope, depth, endless)?;
            let inner: Vec<String> = scope.iter().cloned().chain(t.names).collect();
            let mut body = super::with_letters(&t.sets, || super::perms::with(&t.perms, || condition(body, &inner, depth)))?;
            for bind in t.binds.into_iter().rev() {
                let (bind, inside) = (Box::new(bind), Box::new(body));
                body = if op == "@unique" { Cond::One { bind, body: inside } } else { Cond::Quant { all: op == "@forall", bind, body: inside } };
            }
            return Ok(body);
        }
        let var = name_of(var).ok_or_else(bad)?;
        let bind = Bind { var: var.clone(), parts: Vec::new(), over: node(over, scope, depth)? };
        let inner: Vec<String> = scope.iter().cloned().chain([var]).collect();
        // 集合の集合を動く文字は、中身の 𝒫(x)・x∪⦃x⦄ の中でも集合
        let last = &inner[inner.len() - 1..];
        let body = if is_family(over) {
            super::with_letters(last, || condition(body, &inner, depth))
        } else if super::perms::is_group(over) {
            super::perms::with(last, || condition(body, &inner, depth))
        } else {
            condition(body, &inner, depth)
        };
        let (bind, body) = (Box::new(bind), Box::new(body?));
        return Ok(if op == "@unique" { Cond::One { bind, body } } else { Cond::Quant { all: op == "@forall", bind, body } });
    }
    let parts = split(t, |c| c == ',');
    if parts.len() > 1 {
        return parts.into_iter().map(go).collect::<Result<_, _>>().map(Cond::And);
    }
    let near = before_scope(t);
    if let Some((k, c)) = outside(near, |c| c == '⇔').first() {
        return Ok(Cond::Iff(Box::new(go(&t[..*k])?), Box::new(go(&t[k + c.len_utf8()..])?)));
    }
    if let Some((k, c)) = outside(near, |c| c == '⇒').first() {
        return Ok(Cond::Or(vec![Cond::Not(Box::new(go(&t[..*k])?)), go(&t[k + c.len_utf8()..])?]));
    }
    for (sign, make) in [('∨', Cond::Or as fn(Vec<Cond>) -> Cond), ('∧', Cond::And)] {
        if let Some((k, c)) = outside(near, |c| c == sign).first() {
            return Ok(make(vec![go(&t[..*k])?, go(&t[k + c.len_utf8()..])?]));
        }
    }
    if let Some(rest) = t.strip_prefix('¬') {
        return go(rest).map(|c| Cond::Not(Box::new(c)));
    }
    // 割り切る p ∣ x（余りが 0。0 では割り切れない）
    if let [(k, c)] = outside(t, |c| c == '∣').as_slice() {
        let (d, n) = (&t[..*k], &t[k + c.len_utf8()..]);
        if !outside(t, |c| super::RELATIONS.contains(&c) || "<>≤≥".contains(c)).is_empty() {
            return Err(format!("条件「{}」を読めません", quoted(t)));
        }
        return compare(&format!("mod ({n},{d})"), '=', "0", scope, depth);
    }
    // 関係の連鎖 1 ≤ |X| ≤ 2
    let t = &t.replace("<=", "≤").replace(">=", "≥");
    let at = outside(t, |c| super::RELATIONS.contains(&c) || "<>≤≥".contains(c));
    let sides = split(t, |c| super::RELATIONS.contains(&c) || "<>≤≥".contains(c));
    if at.is_empty() {
        return Err(format!("条件「{}」を読めません（0 ∈ X・|X| = 2・X ⊆ B のように書いてください）", quoted(t)));
    }
    let mut out = Vec::new();
    for (k, (_, c)) in at.iter().enumerate() {
        let (a, b) = (sides[k], sides[k + 1]);
        let number = |s: &str| s.contains("abs(") || s.contains("{count}") || s.contains("@rank") || folded(s, scope).is_some();
        let word = |s: &str| name_of(bare(s)).is_some_and(|n| scope.contains(&n));
        let named = |s: &str| name_of(bare(s)).is_some_and(|n| !scope.contains(&n) && !crate::expand::sliders().contains_key(&n) && crate::expand::is_set_name(&n));
        // = は、集合が見えるか、文字どうしなら要素の比べ
        let items = match c {
            '=' | '≠' if [a, b].iter().any(|s| super::perms::read(s, scope, depth).is_some()) => true,
            '=' | '≠' => !number(a) && !number(b) && ([a, b].iter().any(|s| super::sure_set(s) || super::settled(s) || super::sentence::call(s).is_some()) || (word(a) && word(b)) || (word(a) && named(b)) || (named(a) && word(b))),
            '<' | '>' | '≤' | '≥' => false,
            _ => true,
        };
        out.push(if items { Cond::Rel(*c, elem(a, scope, depth)?, elem(b, scope, depth)?) } else { compare(a, *c, b, scope, depth)? });
    }
    Ok(Cond::And(out))
}

use super::matching;

/// 式の中の、個数 |X|・#X・階数と、置換の値 σ(1)・sgn(σ) を、文字に替えた文
fn opened(s: &str, vars: &mut Vec<Slot>, names: &mut Vec<String>, scope: &[String], depth: usize) -> Result<String, String> {
    let fresh = |k: usize| format!("setcount{}", char::from(b'a' + (k % 26) as u8));
    if let Some((from, to, perm, at)) = super::perms::called(s) {
        let p = super::perms::read(&perm, scope, depth).ok_or_else(|| format!("置換「{}」を読めません", quoted(&perm)))??;
        let slot = match at {
            Some(k) => Slot::Image(p, Box::new(number(&k, scope, depth)?)),
            None => Slot::Sign(p),
        };
        let name = fresh(vars.len());
        vars.push(slot);
        names.push(name.clone());
        let chars: Vec<char> = s.chars().collect();
        let text = |a: usize, b: usize| chars[a.min(chars.len())..b.min(chars.len())].iter().collect::<String>();
        return opened(&format!("{} {{{name}}} {}", text(0, from), text(to, chars.len())), vars, names, scope, depth);
    }
    if let Some((from, to, fold, v, set, body)) = folded(s, scope) {
        let mut inner = scope.to_vec();
        inner.push(v.clone());
        let slot = Slot::Over(fold, v, node(&set, scope, depth)?, Box::new(number(&body, &inner, depth)?));
        let name = fresh(vars.len());
        vars.push(slot);
        names.push(name.clone());
        return opened(&format!("{} {{{name}}} {}", &s[..from], &s[to..]), vars, names, scope, depth);
    }
    let mut out = String::new();
    let mut rest = s;
    while let Some((at, head)) = ["abs(", "{count}", "@rank"].iter().filter_map(|h| Some((rest.find(h)?, *h))).min() {
        let after = rest[at + head.len() - usize::from(head == "abs(")..].trim_start();
        let (inner, tail) = if after.starts_with('(') {
            matching(after).map(|end| (&after[1..end], &after[end + 1..]))
        } else {
            let end = after.char_indices().find(|(_, c)| !(c.is_alphanumeric() || matches!(c, '_' | '{' | '}'))).map_or(after.len(), |p| p.0);
            Some((&after[..end], &after[end..]))
        }
        .ok_or_else(|| format!("「{}」の括弧が閉じていません", quoted(s)))?;
        let t = bare(inner);
        let word = name_of(t).is_some_and(|n| scope.contains(&n));
        if !word && !super::set_like(t) {
            // 数の絶対値
            out.push_str(&rest[..rest.len() - tail.len()]);
            rest = tail;
            continue;
        }
        let name = fresh(vars.len());
        let set = node(t, scope, depth)?;
        vars.push(if head == "@rank" { Slot::Rank(set) } else { Slot::Count(set) });
        names.push(name.clone());
        out.push_str(&rest[..at]);
        out.push_str(&format!(" {{{name}}} "));
        rest = tail;
    }
    out.push_str(rest);
    Ok(out)
}

/// 個数などを文字に替えた式の命令
fn compiled(text: &str, mut vars: Vec<Slot>, mut names: Vec<String>, scope: &[String]) -> Result<Number, String> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|_| format!("「{}」を読めません", quoted(text)))?;
    let sliders = crate::expand::sliders();
    crate::views::note_sliders(text, &sliders);
    // 束縛した文字は、同じ名前のスライダーより強い
    let inner: Vec<(String, String)> = scope.iter().filter(|v| e.uses_var(v)).enumerate().map(|(k, v)| (v.clone(), format!("boundletter{}", char::from(b'a' + (k % 26) as u8)))).collect();
    let e = e.substitute(&|n: &str| inner.iter().find(|i| i.0 == n).map(|i| Expr::Var(i.1.clone())));
    for (v, own) in inner {
        vars.push(Slot::Var(v));
        names.push(own);
    }
    let e = crate::expand::expand(&e, &sliders)?;
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    Ok(Number { program: Box::new(Program::compile_with(&e, &refs, &sliders)?), vars })
}

/// 数の式
pub(super) fn number(text: &str, scope: &[String], depth: usize) -> Result<Number, String> {
    let (mut vars, mut names) = (Vec::new(), Vec::new());
    let text = opened(text, &mut vars, &mut names, scope, depth)?;
    compiled(&text, vars, names, scope)
}

impl Number {
    pub(super) fn value(&self, env: &mut Env) -> Result<f64, String> {
        let (values, vague) = filled_slots(&self.vars, env)?;
        if vague || values.iter().any(|v| v.is_infinite()) {
            return Err("無限個か、数えられない集合の個数は、式に使えません".into());
        }
        Ok(run(&self.program, &values))
    }
}

fn run(program: &Program, values: &[f64]) -> f64 {
    let cols: Vec<&[f64]> = values.iter().map(std::slice::from_ref).collect();
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    program.eval_batch(&cols, &mut out);
    as_real(out[0])
}

/// 数の比べ
fn compare(a: &str, rel: char, b: &str, scope: &[String], depth: usize) -> Result<Cond, String> {
    let mut vars: Vec<Slot> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut opened = |s: &str| opened(s, &mut vars, &mut names, scope, depth);
    let (a, b) = (opened(a)?, opened(b)?);
    // 文字どうし・文字と数の大小だけか（無限個の数を動く ∀・∃ を、並び方で決めるため）
    let order = if vars.is_empty() {
        let side = |s: &str| -> Option<Option<Num>> {
            if name_of(bare(s)).is_some_and(|n| scope.contains(&n)) {
                return Some(None);
            }
            if mentions(s, scope) {
                return None;
            }
            let e = crate::parser::parse_with(s, &crate::expand::names()).ok()?;
            super::super::setmath::number(&crate::expand::expand(&e, &crate::expand::sliders()).ok()?).map(Some)
        };
        side(&a).zip(side(&b)).map(|(a, b)| [a, b].into_iter().flatten().collect())
    } else {
        None
    };
    let text = format!("({a})-({b})");
    if crate::parser::parse_with(&text, &crate::expand::names()).is_err() {
        return Err(format!("条件「{} {rel} {}」を読めません", quoted(&a), quoted(&b)));
    }
    let Number { program, vars } = compiled(&text, vars, names, scope)?;
    Ok(Cond::Num { program, vars, rel, order })
}

// ---------------------------------------------------------------------------
// 計算
// ---------------------------------------------------------------------------

fn look<'a>(env: &'a Env, name: &str) -> Result<&'a Item, String> {
    env.iter().rev().find(|e| e.0 == name).map(|e| &e.1).ok_or_else(|| format!("{name} の値が決まっていません"))
}

impl Node {
    pub(super) fn value(&self, env: &mut Env) -> Result<Set, String> {
        Ok(match self {
            Node::Const(s) => s.clone(),
            Node::Var(n) => match look(env, n)? {
                Item::Set(s) => s.clone(),
                i => return Err(format!("{n} は{}なので、集合としては使えません", if matches!(i, Item::Tag(_)) { "文字" } else { "数" })),
            },
            Node::Op(c, a, b) => {
                let a = a.value(env)?;
                a.combine(*c, &b.value(env)?)?
            }
            Node::Power(b) => Set::Power(Rc::new(b.value(env)?)),
            Node::Symmetric(n) => symmetric(*n)?,
            Node::List(v) => Set::of(v.iter().map(|e| e.value(env)).collect::<Result<_, _>>()?),
            Node::Plain(s) => super::digits::lift_all(super::plain(&filled(s, env))?)?,
            Node::Builder { binds, conds, head } => {
                // 無限個の部分集合から選ぶ {A ⊆ ℚ ∣ …} は、条件のまま持つ
                if let ([b], Elem::Var(h)) = (binds.as_slice(), &**head) {
                    if let (Set::Power(base), true) = (if matches!(b.over, Node::Symmetric(_)) { Set::empty() } else { b.over.value(env)? }, *h == b.var) {
                        if base.count().is_none() {
                            let made = Chosen { base: (*base).clone(), var: h.clone(), conds: conds.clone(), env: env.clone() };
                            return Ok(Set::Chosen(Rc::new(made)));
                        }
                    }
                }
                gather(binds, conds, head, env)?
            }
            Node::Stage(tower, index) => match Elem::Expr(index.clone()).value(env)? {
                Item::Point(p) if p.len() == 1 && p[0].v.fract() == 0.0 && p[0].v.abs() < 1e9 => tower.level(p[0].v as i64)?,
                i => return Err(format!("{} の番号は整数です（{} になっています）", tower.name, i.text())),
            },
            Node::Call { params, args, body } => {
                let values = args.iter().map(|a| a.value(env)).collect::<Result<Vec<_>, _>>()?;
                body.value(&mut params.iter().cloned().zip(values).collect())?
            }
            Node::Big(sign, inner) => {
                let all = inner.value(env)?;
                // ⋃ω = ω（どの n も {0, …, n−1}）
                if let Set::Numerals(w) = &all {
                    let least = (0..).find(|n| !w.contains(n)).unwrap_or(0);
                    return Ok(if *sign == '∪' { Set::Numerals(Rc::default()) } else { Set::of(super::numerals::first(least as usize, &[])) });
                }
                let all = all.listed()?;
                let items = all.items().ok_or_else(|| format!("⋃・⋂ の中の集まりは、{}ので、計算できません", all.unlisted()))?;
                let mut out: Option<Set> = None;
                for i in items {
                    let Item::Set(s) = i else { return Err(format!("{} は集合でないので、⋃・⋂ に入れられません", i.text())) };
                    out = Some(match out {
                        Some(o) => o.combine(*sign, s)?,
                        None => s.clone(),
                    });
                }
                match out {
                    Some(o) => o,
                    None if *sign == '∪' => Set::empty(),
                    None => return Err("空の集まりの ⋂ は、全体を決めないと決まりません".into()),
                }
            }
        })
    }
}

/// 1 度に全部の元を持てる対称群の、いちばん大きい n（10! = 3,628,800 個は、内包の中で 1 つずつ動かす）
const HELD: usize = 9;

fn symmetric(n: usize) -> Result<Set, String> {
    let all = crate::permutation::factorial(n);
    if n > HELD {
        return Err(format!("S_{n} の元は {n}! = {all} 個あり、1 度に全部は並べられません"));
    }
    Ok(Set::of((1..=all).filter_map(|r| crate::permutation::unrank(n, r)).map(Item::perm).collect()))
}

/// 数の文字に、値を入れた集合
fn filled(s: &SetE, env: &Env) -> SetE {
    let value = |n: &str| match env.iter().rev().find(|e| e.0 == n) {
        Some((_, Item::Point(p))) if p.len() == 1 => Some(p[0].expr()),
        Some((_, Item::Point(p))) => Some(Expr::Tuple(p.iter().map(Num::expr).collect())),
        _ => None,
    };
    match crate::logic::substitute(&Formula::Set(s.clone()), &value) {
        Formula::Set(s) => s,
        _ => s.clone(),
    }
}

impl Elem {
    pub(super) fn value(&self, env: &mut Env) -> Result<Item, String> {
        match self {
            Elem::Const(i) => Ok(i.clone()),
            Elem::Var(n) => look(env, n).cloned(),
            Elem::Set(n) => n.value(env).map(Item::Set),
            Elem::Tuple(v) => v.iter().map(|e| e.value(env)).collect::<Result<_, _>>().map(Item::tuple),
            Elem::Perm(p) => p.value(env).map(Item::perm),
            Elem::Number(n) => match n.value(env)? {
                v if v.is_finite() => Ok(Item::Point(vec![Num::of(v)])),
                _ => Err("組の成分の値が決まりません".into()),
            },
            Elem::Expr(e) => {
                let e = e.substitute(&|n: &str| match env.iter().rev().find(|e| e.0 == n) {
                    Some((_, Item::Point(p))) if p.len() == 1 => Some(p[0].expr()),
                    _ => None,
                });
                point(&e, "この集合").and_then(super::digits::lift)
            }
        }
    }
}

/// 数の式に入れる値の並びと、有限と分かるだけの個数があったか
fn filled_slots(vars: &[Slot], env: &mut Env) -> Result<(Vec<f64>, bool), String> {
    let mut values = Vec::with_capacity(vars.len());
    let mut vague = false;
    for v in vars {
        values.push(match v {
            Slot::Var(n) => match look(env, n)? {
                Item::Point(p) if p.len() == 1 => p[0].v,
                // 0=∅ のグラフの、数 n と同じ集合
                Item::Set(s) if super::digits::on() && s.numeral().is_some() => s.numeral().unwrap_or_default() as f64,
                _ => return Err(format!("{n} は数ではないので、大小の条件には使えません")),
            },
            Slot::Count(Node::Var(n)) if matches!(look(env, n)?, Item::Point(p) if p.len() == 1) => match look(env, n)? {
                Item::Point(p) => p[0].v.abs(),
                _ => f64::NAN,
            },
            Slot::Rank(n) => rank(&n.value(env)?)?,
            Slot::Image(p, k) => {
                let k = k.value(env)?;
                super::perms::apply(&p.value(env)?, k)?
            }
            Slot::Sign(p) => super::perms::sign(&p.value(env)?),
            Slot::Over(fold, v, set, body) => {
                let set = set.value(env)?.listed()?;
                let items = set.items().map(<[Item]>::to_vec).ok_or_else(|| format!("{} の元を並べられないので、和・最大を条件に使えません", set.text()))?;
                let mut each = Vec::with_capacity(items.len());
                for i in items {
                    env.push((v.clone(), i));
                    let got = body.value(env);
                    env.pop();
                    each.push(got?);
                }
                match fold {
                    Fold::Sum => crate::accurate::sum(&each),
                    Fold::Product => crate::accurate::product(&each),
                    // 空集合の最大・最小は無いので、どの大小の条件も成り立たない
                    Fold::Max => each.into_iter().reduce(f64::max).unwrap_or(f64::NAN),
                    Fold::Min => each.into_iter().reduce(f64::min).unwrap_or(f64::NAN),
                }
            }
            Slot::Count(n) => {
                let set = n.value(env)?;
                let endless = || if let Set::Region(r) = &set { super::tails::infinite(&r.set) } else { None };
                match set.count().or_else(|| endless().map(|e| if e { f64::INFINITY } else { f64::NAN })) {
                    // 有限と分かるが、数は分からない: ∞ とだけ比べられる
                    Some(n) if n.is_nan() => {
                        vague = true;
                        1.0
                    }
                    Some(n) => n,
                    None => return Err(format!("{} は、{}ので、個数を条件に使えません", set.text(), set.unlisted())),
                }
            }
        });
    }
    Ok((values, vague))
}

const UNDECIDED: &str = "条件に入るかどうかを数値では決められない要素があります";

/// 条件の全部が成り立つか
fn all_hold(conds: &[(String, Cond)], env: &mut Env) -> Result<bool, String> {
    for (_, c) in conds {
        if !c.holds(env)? {
            return Ok(false);
        }
    }
    Ok(true)
}

impl Cond {
    /// 成り立たない条件の、∀ の文字の値（外側から）
    pub(super) fn broken(&self, env: &mut Env) -> Vec<(String, Item)> {
        self.evidence(false, env)
    }

    /// 真偽が `truth` である訳: 偽なら ∀ の反例、真なら ∃ の例（外側の量化から順に）
    pub(super) fn evidence(&self, truth: bool, env: &mut Env) -> Vec<(String, Item)> {
        let (bind, body) = match self {
            Cond::Not(c) => return c.evidence(!truth, env),
            Cond::Quant { all, bind, body } if *all != truth => (bind, body),
            _ => return Vec::new(),
        };
        let Ok((items, _)) = moved(bind, body, env) else { return Vec::new() };
        for i in items.iter() {
            let before = env.len();
            let mut out = Vec::new();
            if bind.put(i.clone(), env).is_ok() && body.holds(env) == Ok(truth) {
                out.extend_from_slice(&env[before..]);
                out.extend(body.evidence(truth, env));
            }
            env.truncate(before);
            if !out.is_empty() {
                return out;
            }
        }
        Vec::new()
    }

    /// 外側の量化の、文字・範囲の元・中身（範囲の途中で区切って続きから調べるため）
    pub(super) fn outer(&self) -> Option<(bool, &Bind, &Cond)> {
        if let Cond::Quant { all, bind, body } = self { Some((*all, bind, body)) } else { None }
    }

    pub(super) fn holds(&self, env: &mut Env) -> Result<bool, String> {
        Ok(match self {
            Cond::And(v) => {
                for c in v {
                    if !c.holds(env)? {
                        return Ok(false);
                    }
                }
                true
            }
            Cond::Or(v) => {
                for c in v {
                    if c.holds(env)? {
                        return Ok(true);
                    }
                }
                false
            }
            Cond::Not(c) => !c.holds(env)?,
            Cond::Iff(a, b) => a.holds(env)? == b.holds(env)?,
            Cond::Rel(c, a, b) => {
                let a = a.value(env)?;
                related(*c, &a, &b.value(env)?)?.ok_or(UNDECIDED)?
            }
            Cond::Num { program, vars, rel, .. } => {
                let (values, vague) = filled_slots(vars, env)?;
                let v = run(program, &values);
                if vague && !v.is_infinite() {
                    return Err("有限個ですが、個数を数えられない集合です".into());
                }
                let endless = values.iter().filter(|v| v.is_infinite()).count();
                if endless > 1 {
                    return Err("無限個どうしの個数は比べられません".into());
                }
                // |A| と ∞ の比べ
                if endless == 1 && v.is_nan() {
                    return Ok(matches!(rel, '=' | '≤' | '≥'));
                }
                let same = v.is_finite() && v.abs() <= 1e-9 * values.iter().fold(1.0f64, |m, v| m.max(v.abs()));
                match rel {
                    // 値の無い条件は成り立たない
                    _ if v.is_nan() => false,
                    '=' => same,
                    '≠' => !same,
                    '<' => v < 0.0 && !same,
                    '>' => v > 0.0 && !same,
                    '≤' => v < 0.0 || same,
                    _ => v > 0.0 || same,
                }
            }
            Cond::Quant { all, bind, body } => {
                let (items, mut short) = moved(bind, body, env)?;
                let partial = short.is_some();
                for (k, i) in items.iter().enumerate() {
                    if k % 64 == 63 && super::axioms::late() {
                        return Err(super::axioms::LATE.into());
                    }
                    let before = env.len();
                    bind.put(i.clone(), env)?;
                    let hit = body.holds(env);
                    env.truncate(before);
                    match hit {
                        Ok(h) if h != *all => return Ok(!*all),
                        Ok(_) => {}
                        Err(e) if e == super::axioms::LATE => return Err(e),
                        // 決まらない数があっても、ほかの数の反例・例を探す
                        Err(e) if partial => {
                            short.get_or_insert(e);
                        }
                        Err(e) => return Err(e),
                    }
                }
                match short {
                    Some(why) => return Err(why),
                    None => *all,
                }
            }
            Cond::One { bind, body } => {
                if matches!(bind.over.value(env)?, Set::Region(_)) {
                    return Err("∃! の文字が動く集合の要素が無限個あるので、ただ 1 つかを調べられません".into());
                }
                let (items, _) = moved(bind, body, env)?;
                let mut found = 0;
                for (k, i) in items.iter().enumerate() {
                    if k % 64 == 63 && super::axioms::late() {
                        return Err(super::axioms::LATE.into());
                    }
                    let before = env.len();
                    bind.put(i.clone(), env)?;
                    let hit = body.holds(env);
                    env.truncate(before);
                    found += usize::from(hit?);
                    if found > 1 {
                        return Ok(false);
                    }
                }
                found == 1
            }
        })
    }
}

/// ∀・∃ の文字に入れる要素の並び
pub(super) enum Moved {
    /// 並べた集合の元（写さずに使う）
    Whole(Set),
    Picked(Vec<Item>),
}

impl std::ops::Deref for Moved {
    type Target = [Item];
    fn deref(&self) -> &[Item] {
        match self {
            Moved::Whole(s) => s.items().unwrap_or_default(),
            Moved::Picked(v) => v,
        }
    }
}

/// ∀・∃ の文字に入れる要素の全部（無限個の数なら、並び方の種類ごとに 1 つ。[`range`]）
pub(super) fn moved(bind: &Bind, body: &Cond, env: &mut Env) -> Result<(Moved, Option<String>), String> {
    let over = bind.over.value(env)?;
    if matches!(over, Set::Region(_)) {
        return range(&over, body, env).map(|(v, short)| (Moved::Picked(v), short));
    }
    let over = over.listed()?;
    over.items().ok_or_else(|| format!("∀・∃ の文字が動く集合は、{}ので、調べられません", over.unlisted()))?;
    Ok((Moved::Whole(over), None))
}

/// 要素どうしの関係
fn related(c: char, a: &Item, b: &Item) -> Result<Option<bool>, String> {
    let not = |v: Option<bool>| v.map(|b| !b);
    let sets = || match (a, b) {
        (Item::Set(a), Item::Set(b)) => Ok((a, b)),
        (Item::Set(_), p) | (p, _) => Err(format!("{} は数か点なので、集合との包含・∈ の右には使えません", p.text())),
    };
    let within = |x: &Set, y: &Set| x.within(y);
    let proper = |x: &Set, y: &Set| match (x.within(y), y.within(x)) {
        (Some(false), _) | (_, Some(true)) => Some(false),
        (Some(true), Some(false)) => Some(true),
        _ => None,
    };
    let belongs = |i: &Item, s: &Item| match s {
        Item::Set(s) => Ok(s.has(i)),
        p => Err(format!("{} は数か点なので、∈ の右には使えません", p.text())),
    };
    Ok(match c {
        '∈' => belongs(a, b)?,
        '∉' => not(belongs(a, b)?),
        '∋' => belongs(b, a)?,
        '=' => a.same(b),
        '≠' => not(a.same(b)),
        _ => {
            let (x, y) = sets()?;
            match c {
                '⊆' | '⊂' => within(x, y),
                '⊇' | '⊃' => within(y, x),
                '⊊' => proper(x, y),
                '⊋' => proper(y, x),
                '⊉' => not(within(y, x)),
                _ => not(within(x, y)),
            }
        }
    })
}

/// 選ぶ計算の途中（時間で区切る）
#[derive(Debug, Clone, Default)]
struct Work {
    next: u64,
    found: Vec<Item>,
}

/// 文字を全部の組で動かし、条件に合う頭を集める
fn gather(binds: &[Bind], cond: &Rc<Vec<(String, Cond)>>, head: &Elem, env: &mut Env) -> Result<Set, String> {
    let Some((first, rest)) = binds.split_first() else {
        return Ok(Set::of(if all_hold(cond, env)? { vec![head.value(env)?] } else { Vec::new() }));
    };
    // 対称群は、置換を 1 つずつ作る
    let group = if let Node::Symmetric(n) = &first.over { Some(*n) } else { None };
    let over = if group.is_some() { Set::empty() } else { first.over.value(env)? };
    // 冪集合は、部分集合を 1 つずつ作る（全部は持たない）
    let base = match &over {
        Set::Power(b) => Some(b.listed()?),
        _ => None,
    };
    let (items, total) = match &base {
        _ if group.is_some() => (&[][..], crate::permutation::factorial(group.unwrap_or(1))),
        Some(b) => {
            let items = b.items().ok_or_else(|| format!("{} は、もとの集合の{}ので、条件に合うものを並べられません", over.text(), b.unlisted()))?;
            if items.len() > 60 {
                return Err(format!("{} の要素は {} 個あり、1 つずつは調べられません", over.text(), super::value::power_text(items.len())));
            }
            (items, 1u64 << items.len())
        }
        None => {
            let items = over.items().ok_or_else(|| format!("{} は、{}ので、{} を 1 つずつ動かせません", over.text(), over.unlisted(), first.var))?;
            (items, items.len() as u64)
        }
    };
    let outer = env.is_empty();
    let key = if outer { crate::timing::digest(&[&"set_of_sets", &over, &group, &rest, &cond, &head, &crate::expand::sliders(), &crate::expand::current_defs()]) } else { String::new() };
    // 同じ頼みの中でもう一度呼ばれたら、進めずに途中の状態を使う
    let (mut work, paused) = match outer.then(|| crate::timing::resume::<Work>(&key)) {
        Some(crate::timing::Resumed::Done(w) | crate::timing::Resumed::Paused(w)) => (w, true),
        Some(crate::timing::Resumed::Continue(Some(w))) => (w, false),
        _ => (Work::default(), false),
    };
    // 内側の文字だけで 2²⁰ 個を超える冪集合を動かす組は、外側の 1 個分も時間の中に終わらない
    if let (true, Some(b)) = (outer && total > 1, rest.first()) {
        let inner = if matches!(b.over, Node::Symmetric(_)) { None } else { b.over.value(env).ok() };
        if let Some(n) = inner.as_ref().and_then(Set::base_len).filter(|n| *n > 20) {
            return Err(format!("{} は {} 個あるので、{} と {} の組を 1 つずつは調べられません", inner.map_or(String::new(), |s| s.text()), super::value::power_text(n), first.var, b.var));
        }
    }
    let job = crate::timing::job();
    let from = work.next;
    while !paused && work.next < total {
        // 内側の文字もあれば、1 個ずつが重いので毎回見る（1 回の頼みで 1 個は進める）
        if outer && (work.next % 64 == 63 || !rest.is_empty() && work.next > from) && job.out_of_time() {
            break;
        }
        let item = match group {
            Some(n) => Item::perm(crate::permutation::unrank(n, work.next + 1).unwrap_or_default()),
            None if base.is_some() => Item::Set(chosen(items, work.next)),
            None => items[work.next as usize].clone(),
        };
        let depth = env.len();
        first.put(item, env)?;
        let step = if rest.is_empty() {
            all_hold(cond, env).and_then(|yes| if yes { head.value(env).map(|h| vec![h]) } else { Ok(Vec::new()) })
        } else {
            gather(rest, cond, head, env).map(|s| s.items().map(<[Item]>::to_vec).unwrap_or_default())
        };
        env.truncate(depth);
        work.found.extend(step?);
        work.next += 1;
    }
    let done = work.next == total;
    if !done {
        super::PARTIAL.with(|p| p.set(true));
        let n = crate::timing::count_text;
        crate::timing::note_unfinished(&format!("{} 個のうち {} 個まで調べました", n(total as f64), n(work.next as f64)));
    }
    let out = Set::of(work.found.clone());
    if outer {
        crate::timing::save(&key, work, done);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// 主張
// ---------------------------------------------------------------------------

/// 関係で並べた文 `sides[0] rels[0] sides[1] …` の真偽の文
pub(super) fn claim(sides: &[&str], rels: &[char]) -> Result<String, String> {
    let mut items = Vec::new();
    for (k, s) in sides.iter().enumerate() {
        // ∈ の左だけは、数・点でもよい
        let left = matches!(rels.get(k), Some('∈' | '∉')) || (k > 0 && rels[k - 1] == '∋');
        items.push(if left {
            // 数の集合の部分集合の集まりに入るかを聞く (0,1) は、点でなく開区間
            let pair = matches!(rels.get(k), Some('∈' | '∉')) && s.starts_with('(') && matching(s) == Some(s.len() - 1) && split(&s[1..s.len() - 1], |c| c == ',').len() == 2;
            let line = pair && subsets_of_line(&set(sides[k + 1])?);
            if line {
                let ends = split(&s[1..s.len() - 1], |c| c == ',');
                Item::Set(set(&format!("⦃x∣{}<x∧x<{}⦄", ends[0], ends[1]))?)
            } else {
                // 集合の組の集まりに入るかを聞く ({1}, {1, 2}) の、1 要素の波括弧（小数部分と同じ字で届く）
                let right = if matches!(rels.get(k), Some('∈' | '∉')) { set(sides[k + 1]).ok() } else { None };
                let pairs = right.is_some_and(|r| r.items().is_some_and(|v| v.iter().any(|i| matches!(i, Item::Tuple(_)))));
                let parts = super::perms::parts(s).filter(|_| pairs && s.trim().starts_with('('));
                let parts = parts.map(|v| v.into_iter().map(|p| crate::textbook::braces::as_set(p).unwrap_or_else(|| p.to_string())).collect::<Vec<_>>());
                let text = parts.map_or_else(|| s.to_string(), |v| format!("({})", v.join(",")));
                elem(&text, &[], 0)?.value(&mut Vec::new())?
            }
        } else {
            Item::Set(set(s)?)
        });
    }
    if super::PARTIAL.with(|p| p.get()) {
        return Ok("真偽は、まだ調べている途中です".into());
    }
    if rels.iter().any(|c| matches!(c, '⊂' | '⊃')) {
        crate::ellipsis::record_note(r"\subset\ \text{を}\ \subseteq\ \text{（等しくてもよい）と読みました}".into());
    }
    let mut unsure = false;
    for (k, c) in rels.iter().enumerate() {
        let answer = related(*c, &items[k], &items[k + 1])?;
        // 条件で選んだ集まりへの所属は、理由を言う
        if let ('∈' | '∉', i, Item::Set(Set::Chosen(d))) = (*c, &items[k], &items[k + 1]) {
            match d.check(i) {
                Verdict::Unsure(why) => return Ok(format!("真偽は決められません（{why}）")),
                Verdict::No(why) if *c == '∈' => return Ok(format!("成り立たない（偽）: {why}")),
                _ => {}
            }
        }
        match answer {
            Some(true) => {}
            None => unsure = true,
            Some(false) => {
                let place = if rels.len() == 1 { String::new() } else { format!("{} つ目の {c} が成り立ちません。", k + 1) };
                let why = place + &reason(*c, &items[k], &items[k + 1]).unwrap_or_default();
                let why = why.trim_end_matches('。');
                return Ok(if why.is_empty() { "成り立たない（偽）".into() } else { format!("成り立たない（偽）: {why}") });
            }
        }
    }
    Ok(if unsure { "真偽は決められません（要素の集合の包含を、数値では決められません）".into() } else { "成り立つ（真）".into() })
}

/// 数の集合の、部分集合の集まりか
fn subsets_of_line(s: &Set) -> bool {
    let base = match s {
        Set::Power(b) => (**b).clone(),
        Set::Chosen(c) => c.base.clone(),
        _ => return false,
    };
    base.set_expr().is_some_and(|e| crate::logic::arity(&e, &crate::expand::set_def) == Ok(1))
}

/// 理由に書く文。`0=∅` のグラフでは、数に見えるものは数で。段 $V_4$ は $\mathcal P(\mathcal P(\dots))$ のまま持っているので、小さければ中を並べて書く
fn brief(s: &Set) -> String {
    match s {
        s if super::digits::on() => super::universe::name(&Item::Set(s.clone()), true),
        Set::Power(b) if matches!(**b, Set::Power(_)) => match s.base_len().filter(|n| *n <= 4).and_then(|_| s.listed().ok()) {
            Some(l) => l.text(),
            None => format!("𝒫({})", brief(b)),
        },
        s => s.text(),
    }
}

/// 偽の理由
fn reason(c: char, a: &Item, b: &Item) -> Option<String> {
    let item = |i: &Item| if let Item::Set(s) = i { brief(s) } else { i.text() };
    let missing = |x: &Set, y: &Set, side: [&str; 2]| x.outsider(y).map(|i| format!("{} は{}にあって{}にありません", item(&i), side[0], side[1]));
    match (c, a, b) {
        ('∈', Item::Point(_), Item::Set(Set::Power(_))) | ('∋', Item::Set(Set::Power(_)), Item::Point(_)) => Some("冪集合の要素は集合です（数や点は入りません）".into()),
        ('∈', Item::Set(s), Item::Set(Set::Power(base))) | ('∋', Item::Set(Set::Power(base)), Item::Set(s)) => {
            Some(s.outsider(base).map_or_else(|| format!("{} は {} に含まれません", brief(s), brief(base)), |i| format!("{} の要素 {} が {} にありません", brief(s), item(&i), brief(base))))
        }
        ('∈', Item::Set(s), Item::Set(o)) if o.items().is_none_or(|v| v.iter().all(|i| matches!(i, Item::Point(_)))) && o.count() != Some(0.0) => {
            Some(format!("{} の要素は数か点で、集合 {} は入っていません", o.text(), s.text()))
        }
        ('⊆' | '⊂', Item::Set(x), Item::Set(y)) => missing(x, y, ["左", "右"]),
        ('⊇' | '⊃', Item::Set(x), Item::Set(y)) => missing(y, x, ["右", "左"]),
        ('=', Item::Set(x), Item::Set(y)) => missing(x, y, ["左", "右"]).or_else(|| missing(y, x, ["右", "左"])),
        ('⊊', Item::Set(x), Item::Set(y)) => missing(x, y, ["左", "右"]).or(Some("左と右が等しい集合です".into())),
        ('⊋', Item::Set(x), Item::Set(y)) => missing(y, x, ["右", "左"]).or(Some("左と右が等しい集合です".into())),
        _ => None,
    }
}
