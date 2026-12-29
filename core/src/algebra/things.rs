//! 行列・複素数・関数を書き並べた台の演算の表（文書 43 の OP3）: $G=\{E,R\}$（行列の名前か行列そのもの）・$\{1,-1,i,-i\}$・$\{f,g\}$（関数の名前）。
//!
//! どれも、演算の値を**正確な式**（[`Term`]）にして、台の元と 1 つずつ比べる。差が 0 と示せれば同じ元、0 でない値と確かめられれば違う元。
//! どちらとも決まらない組があれば、表を作らずにそう言う（近い数を同じとは言わない）。

use super::eval::{Elem, Opened, NO_VALUE};
use super::{Algebra, Form, OpDef, Role, Source};
use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::diff::subst_checked;
use crate::exact::term::{add, neg, Term};
use crate::expand::Def;
use crate::parser::{tokenize, Tok};

/// 関数の引数の文字
const NAME: &str = "x";

/// 元の種類
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// 行列・複素数: 値を比べる
    Value,
    /// 1 変数の関数: どの x でも同じかを比べる
    Function,
}

/// 名前が、1 変数の関数か（真）・行列か（偽）
fn defined(n: &str) -> Option<bool> {
    let n = crate::views::unwritten(n);
    match crate::expand::current_defs().get(&n)? {
        Def::Function { args, .. } => (args.len() == 1).then_some(true),
        Def::Value(crate::parser::Expr::Matrix { .. }) => Some(false),
        _ => None,
    }
}

/// 並べた元の種類。数・組・文字だけの台なら None（今までの表で）
fn kind(items: &[String], params: &Params) -> Option<Kind> {
    if items.iter().all(|t| defined(t) == Some(true)) {
        return Some(Kind::Function);
    }
    let matrix = |t: &String| t.contains('⟦') || defined(t) == Some(false);
    if items.iter().all(matrix) {
        return Some(Kind::Value);
    }
    // 数（ほかの行で決めた名前も）。{e,i,j} の i のような文字と混ざれば、文字の元。分数で書ける数だけなら、今までの表で
    let exact = |t: &String| super::eval::number(t, params).is_some();
    let value = |t: &String| term(t, Kind::Value, params).is_some_and(|v| crate::exact::ball::value(&v, 64).is_ok() || v.is_zero());
    (!items.iter().all(exact) && items.iter().all(value)).then_some(Kind::Value)
}

/// 式 `text` を正確な式に
fn term(text: &str, kind: Kind, params: &Params) -> Option<Term> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    let defs = crate::expand::current_defs();
    let free: Vec<String> = if kind == Kind::Function { vec![NAME.into()] } else { Vec::new() };
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || Converter::new(&defs, params).with_letters(&free, &[], &e).ok()).0
}

/// 同じ値か（決まらなければ None）
fn same(a: &Term, b: &Term, kind: Kind) -> Option<bool> {
    if let (Term::Matrix(r, c, x), Term::Matrix(s, d, y)) = (a, b) {
        if (r, c) != (s, d) {
            return Some(false);
        }
        let each: Vec<Option<bool>> = x.iter().zip(y).map(|(x, y)| same(x, y, kind)).collect();
        return if each.contains(&Some(false)) { Some(false) } else { each.into_iter().collect::<Option<Vec<_>>>().map(|_| true) };
    }
    if matches!(a, Term::Matrix(..) | Term::Tuple(_)) || matches!(b, Term::Matrix(..) | Term::Tuple(_)) {
        return None;
    }
    let d = add(vec![a.clone(), neg(b.clone())]);
    if d.is_zero() || crate::exact::commands::expand(&d).is_zero() || crate::exact::zero_test::is_zero(&d, NAME) == crate::exact::zero_test::Verdict::Zero {
        return Some(true);
    }
    // 0 でない値と確かめられる所があるか
    let apart = |t: &Term| crate::exact::ball::value(t, 64).is_ok_and(|b| {
        let (re, im) = b.to_f64();
        re.is_finite() && im.is_finite() && re.hypot(im) > 1e-9
    });
    let found = match kind {
        Kind::Value => apart(&d),
        Kind::Function => [(1, 1), (2, 1), (1, 2), (-1, 1), (3, 1), (-5, 3)].iter().any(|(p, q)| subst_checked(&d, NAME, &Term::rat(*p, *q)).is_ok_and(|t| apart(&t))),
    };
    found.then_some(false)
}

/// 演算の式の文: 引数の文字を、元の文に
fn applied(op: &OpDef, x: &str, y: &str, kind: Kind) -> Option<String> {
    let whole = |t: &str| if kind == Kind::Function { t.to_string() } else { format!("({t})") };
    let put = |ps: &[Vec<String>], body: &str| -> Option<String> {
        let [a, b] = [ps.first()?.first()?, ps.get(1)?.first()?];
        let cs: Vec<char> = body.chars().collect();
        let mut out = String::new();
        let mut from = 0;
        for t in tokenize(body).ok()? {
            let Tok::Var(v) = &t.tok else { continue };
            let put = if v == a { x } else if v == b { y } else { continue };
            out.extend(&cs[from..t.pos]);
            out.push_str(&whole(put));
            from = t.pos + v.chars().count();
        }
        out.extend(&cs[from..]);
        Some(out)
    };
    if let OpDef::Sign(c) = op {
        if let Some((ps, body)) = crate::operations::formula(*c) {
            return put(&ps, &body);
        }
    }
    match op {
        OpDef::Sign(c @ ('*' | '+' | '-' | '×')) if kind == Kind::Value => Some(format!("{}{}{}", whole(x), if *c == '×' { '*' } else { *c }, whole(y))),
        OpDef::Sign('*' | '∘') => Some(format!("{x}({y}({NAME}))")),
        OpDef::Sign(c @ ('+' | '-')) => Some(format!("{x}({NAME}){c}{y}({NAME})")),
        OpDef::Rule(ps, body) => put(ps, body),
        _ => None,
    }
}

/// 値の、画面での文
fn shown(t: &Term) -> String {
    let one = crate::limits_state::say::term;
    match t {
        Term::Matrix(_, c, v) => format!("[{}]", v.chunks(*c).map(|r| format!("[{}]", r.iter().map(one).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(", ")),
        t => one(t),
    }
}

/// 台が、行列・複素数・関数を並べたものなら、演算の表。ほかの台は None
pub(super) fn open(s: &Source, a: impl Fn(Vec<Elem>) -> Algebra, params: &Params) -> Result<Option<Opened>, String> {
    let Some(Form::Listed(items)) = s.carrier.as_ref().map(|c| &c.form) else { return Ok(None) };
    let Some(kind) = kind(items, params) else {
        return if s.ops.values().any(|o| *o == OpDef::Sign('∘')) { Err("演算 ∘ が決まっていません（x ∘ y = … の行を書いてください。関数の名前を並べた集合なら、合成として読みます）".into()) } else { Ok(None) };
    };
    let face = |t: &String, v: &Term| if t.contains('⟦') { shown(v) } else { t.replace('-', "−") };
    let value = |t: &str| term(&if kind == Kind::Function { format!("{t}({NAME})") } else { t.to_string() }, kind, params);
    let mut values: Vec<Term> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for t in items {
        let v = value(t).ok_or_else(|| format!("台の元 {t} を、正確な式にできません"))?;
        for (k, old) in values.iter().enumerate() {
            match same(old, &v, kind) {
                Some(false) => {}
                Some(true) => return Err(format!("台の {} と {} は、同じものです（1 つにしてください）", names[k], face(t, &v))),
                None => return Err(format!("台の {} と {} が同じかどうか、決められません", names[k], face(t, &v))),
            }
        }
        names.push(face(t, &v));
        values.push(v);
    }
    let n = values.len();
    let mut tables = Vec::new();
    for role in [Role::And, Role::Or] {
        let Some(op) = s.ops.get(&role) else { continue };
        let mut cells = Vec::with_capacity(n * n);
        for k in 0..n * n {
            let (x, y) = (&items[k / n], &items[k % n]);
            let text = applied(op, x, y, kind).ok_or("この演算は、行列・複素数・関数を並べた台には使えません（x ⋆ y = … の行で決めてください）")?;
            // 値の無い組（逆行列の無い行列など）
            let Some(v) = term(&text, kind, params) else {
                cells.push(NO_VALUE);
                continue;
            };
            let mut at = None;
            // 同じ形の式があれば、比べるまでもない
            let quick = values.iter().position(|old| *old == v);
            for (j, old) in values.iter().enumerate().filter(|(j, _)| quick.is_none_or(|q| q == *j)) {
                match same(old, &v, kind) {
                    Some(true) => {
                        at = Some(j);
                        break;
                    }
                    Some(false) => {}
                    None => return Err(format!("{} と {} の演算の値 {} が、台の {} と同じかどうか、決められません", names[k / n], names[k % n], shown(&v), names[j])),
                }
            }
            cells.push(at.unwrap_or_else(|| {
                names.push(shown(&v));
                values.push(v);
                values.len() - 1
            }) as u32);
        }
        tables.push(cells);
    }
    Ok(Some(Opened { a: a(names.into_iter().map(Elem::Tag).collect()), n, tables }))
}
