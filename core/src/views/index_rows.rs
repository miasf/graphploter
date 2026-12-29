//! 番号と範囲を付けた定義の族（$x_i=i+a,\ 1\le i\le n$・$T_{ijk}=\dots,\ (i,j,k)\in I^3$・$M_{ij}(a)=\dots$）。
//!
//! 行の文を 1 つの形 `T_(i,j,k)=@indexed(…)` に直すのは [`crate::textbook::index_rows`]。ここは、その行を引き受けて、式の中の
//! `T_(1,2,3)` の値を作る。
//!
//! - **使う番号だけ**計算する（族の全部は並べない）。番号の上限は無い
//! - 範囲の外の番号・整数でない番号・個数の合わない番号は、値にせず誤りにする（0 や端の値で埋めない）
//! - $i\in\mathbb Z/n\mathbb Z$ の番号は n で割った余りにしてから見る
//! - 別の行で 1 つだけ決めた値 `x_0=5` は、範囲の外の番号でだけ使う（範囲の中なら、どちらの値か決められないので誤り）
//! - 範囲を分けた行・段の行 $u_i^{(0)}=\dots$・$u_i^{(k+1)}=\dots$ は 2 行以上で 1 つの族。番号が 2 つの行の範囲に入れば誤り
//! - ほかの番号の値を使う族（漸化式）は、深くなりすぎないよう、足りない番号を先に計算してから戻る
//! - テストは `core/tests/index_rows.rs`

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::table::{self, Color, Paint, Place};
use super::{Claim, Known, Row, Shaped, Use};
use crate::expand::{Expander, Val};
use crate::parser::{Expr, Formula, Rel, SetE};
use crate::scene::{Label, Layer, Role, Scene};

use crate::textbook::index_rows::{self as rows, Row as Written};

const LABEL: &str = "番号の付いた族";
/// 入れ子のまま計算する深さ（これより深い番号は、先に計算してから戻る）
const DEEP: usize = 8;
/// 先に計算する番号が足りないことを知らせる印（式の外へは出ない）
const WAIT: &str = "族の番号を計算中";

/// 範囲の外の番号の誤りにいつも入る言葉
pub(super) const OUTSIDE: &str = "は範囲の外です";

/// 族 1 つの値の鍵: 名前と番号
type Key = (String, Vec<i64>);

/// 式を展開する間の覚え（[`Expander::families`]）
#[derive(Default)]
pub(crate) struct Memo {
    values: HashMap<Key, Result<Val, String>>,
    /// 今計算している番号（輪を見つける）
    open: Vec<Key>,
    /// 先に計算する番号
    needs: Option<Key>,
    /// 名前ごとの行
    groups: HashMap<String, Group>,
}

/// 同じ名前の行の全部（書いた順）
type Group = Rc<Vec<Rc<Family>>>;

/// 引き受けた行の中身
struct Family {
    written: Written,
    /// 読んだ右辺と条件（定義の表ができてから、初めに使うときに読む）
    read: RefCell<Option<Rc<Parsed>>>,
}

struct Parsed {
    /// 右辺（引数は `#0`・`#1`…）
    body: Expr,
    conditions: Vec<Formula>,
    /// 剰余の番号: 何番目の文字か・法
    cycles: Vec<(usize, Expr)>,
}

impl Family {
    fn parsed(&self) -> Result<Rc<Parsed>, String> {
        if let Some(p) = &*self.read.borrow() {
            return Ok(p.clone());
        }
        let p = Rc::new(parse(&self.written)?);
        // 定義の表を作っている間は、関数の名前がまだそろっていない
        if !super::families::in_scope() {
            *self.read.borrow_mut() = Some(p.clone());
        }
        Ok(p)
    }
}

fn index_expr(text: &str, letters: &[String]) -> Result<Expr, String> {
    let names = crate::expand::names();
    if !letters.iter().any(|l| l == "i") {
        return crate::parser::parse_with(text, &names).map_err(|e| e.message);
    }
    let mut chains = crate::parser::parse_system_indexed(text, &names).map_err(|e| e.message)?;
    match (chains.len(), chains.pop()) {
        (1, Some(c)) if c.rels.is_empty() => c.exprs.into_iter().next().ok_or_else(|| "式が空です".into()),
        _ => Err("式 1 つにしてください".into()),
    }
}

fn parse(w: &Written) -> Result<Parsed, String> {
    let whose = |e: String| format!("{} の定義が読めません: {e}", shown(w, &w.letters));
    let body = index_expr(&w.body, &w.letters).map_err(whose)?;
    let body = body.substitute(&|v: &str| w.params.iter().position(|p| p == v).map(|k| Expr::Var(format!("#{k}"))));
    let mut conditions = Vec::new();
    let mut cycles = Vec::new();
    for c in &w.conditions {
        if let Some((v, n)) = rows::cyclic(c) {
            let at = w.letters.iter().position(|l| l == v).ok_or("内部エラー: 剰余の番号")?;
            cycles.push((at, index_expr(n, &[]).map_err(whose)?));
            continue;
        }
        let f = crate::bound::naming(&w.letters, || crate::parser::parse_formula(c, &crate::expand::names())).map_err(|e| format!("{} の範囲 {c} が読めません: {}", shown(w, &w.letters), e.message))?;
        let f = if w.letters.iter().any(|l| l == "i") { f.rewrite_exprs(&crate::parser::imaginary_to_index) } else { f };
        conditions.push(f);
    }
    Ok(Parsed { body, conditions, cycles })
}

/// 説明に出す名前 $T_{1,2,3}$・$u_3^{(2)}$
fn shown(w: &Written, index: &[String]) -> String {
    if let (true, [stage, index @ ..]) = (w.staged, index) {
        let plain = Written { staged: false, letters: w.letters[1..].to_vec(), ..w.clone() };
        return format!("{}^{{({})}}", shown(&plain, index), crate::expand::pretty_name(stage));
    }
    let name = crate::expand::pretty_name(&w.name);
    let index: Vec<String> = index.iter().map(|t| crate::expand::pretty_name(t)).collect();
    let one = index.iter().all(|t| t.chars().count() == 1) && (index.len() == 1 || w.letters.len() == index.len() && index.iter().all(|t| t.chars().all(char::is_alphabetic)));
    if one && index.len() == 1 { format!("{name}_{}", index[0]) } else { format!("{name}_{{{}}}", index.join(if one { "" } else { "," })) }
}

fn numbered(w: &Written, k: &[i64]) -> String {
    shown(w, &k.iter().map(i64::to_string).collect::<Vec<_>>())
}

fn outside(g: &[Rc<Family>], k: &[i64]) -> String {
    let w = &g[0].written;
    let ranges: Vec<String> = g.iter().map(|f| f.written.shown()).collect();
    format!("{} {OUTSIDE}（{} の範囲は {}）", numbered(w, k), shown(w, &w.letters), ranges.join(" か "))
}

/// 番号 1 つか 2 つの、数の族の行の、書いた形と右辺（段のある族・集合の族・関数の族・剰余の番号は None）
pub(super) fn plain_rule(line: &str) -> Option<(Written, Expr)> {
    let w = Written::parse(line).filter(|w| w.params.is_empty() && !w.staged && !w.set && w.letters.len() <= 2)?;
    let p = parse(&w).ok().filter(|p| p.cycles.is_empty())?;
    Some((w, p.body))
}

pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    if !line.contains(rows::NAME) {
        return None;
    }
    let written = Written::parse(line)?;
    // 2 つ目からの行は、別の名前で引き受ける（値は [`group`] がまとめて見る）
    let before: Vec<_> = known.claims.iter().filter(|c| held(c).is_some_and(|f| f.written.name == written.name)).collect();
    let own = match before.iter().find(|c| held(c).is_some_and(|f| f.written == written)) {
        // 画面は、調べる行そのものも定義の一覧の終わりに足して渡す。同じ行は 1 つ
        Some(same) => same.name().to_string(),
        None if before.is_empty() => written.name.clone(),
        None => format!("{}[{}]", written.name, before.len() + 1),
    };
    let mut c = Claim::new(LABEL, line, &[&own]);
    c.value = Some(value);
    c.indexed = !written.params.is_empty();
    c.data = Some(Rc::new(Rc::new(Family { written, read: RefCell::new(None) })));
    Some(c)
}

fn held(c: &Claim) -> Option<&Rc<Family>> {
    c.data.as_ref().and_then(|d| d.downcast_ref::<Rc<Family>>())
}

/// 数か点の族の、名前と右辺（点の族から作った点 $m=\frac1n\sum_jp_j$ に名前を付けるため）
pub(crate) fn bodies(views: &super::Claims) -> Vec<(String, String)> {
    views.iter().filter_map(held).map(|f| &f.written).filter(|w| !w.set && w.params.is_empty()).map(|w| (w.name.clone(), w.body.clone())).collect()
}

/// 名前 `name` の行の全部。使った定義に数える
fn group(x: &mut Expander, name: &str) -> Group {
    if let Some(g) = x.families.groups.get(name) {
        return g.clone();
    }
    let mut out: Vec<Rc<Family>> = Vec::new();
    for c in x.defs.views.iter() {
        if let Some(f) = held(c).filter(|f| f.written.name == name && out.iter().all(|o| o.written != f.written)) {
            crate::expand::note_used(c.name());
            super::note_sliders(&c.line, x.params);
            out.push(f.clone());
        }
    }
    let g = Rc::new(out);
    x.families.groups.insert(name.into(), g.clone());
    g
}

/// 名前 `name` の族の行（番号 1 つ・範囲つきの、値の族）
fn ranged<'a>(defs: &'a crate::expand::Defs, name: &'a str) -> impl Iterator<Item = (&'a Rc<Family>, Rc<Parsed>)> + 'a {
    let plain = |w: &Written| w.letters.len() == 1 && !w.staged && !w.set && w.params.is_empty() && !w.conditions.is_empty();
    defs.views.iter().filter_map(held).filter(move |f| f.written.name == name && plain(&f.written)).filter_map(|f| Some((f, f.parsed().ok().filter(|p| p.cycles.is_empty())?)))
}

/// 番号 1 つ・範囲つきの族 `name` の右辺（族でなければ空）
pub(crate) fn ranged_bodies(defs: &crate::expand::Defs, name: &str) -> Vec<Expr> {
    ranged(defs, name).map(|f| f.1.body.clone()).collect()
}

/// 番号 1 つ・範囲つきの族 `name` の `k` 番目の値の式。範囲の外・2 つの行の範囲に入る番号は None
pub(crate) fn body_at(defs: &crate::expand::Defs, name: &str, k: i64, params: &crate::eval::Params) -> Option<Expr> {
    let mut x = Expander::new(defs, params);
    let mut found = None;
    for (f, p) in ranged(defs, name) {
        if fits(&mut x, &f.written, &p, &[k]).ok()? && found.replace(filled(&f.written, &p.body, &[k])).is_some() {
            return None;
        }
    }
    found
}

/// 族の値 $T_{1,2,3}$・$s_9$ を左辺に置いた行が、値についての主張か（番号 1 つなら、範囲の中の番号だけ。範囲の外は初めの値を決める行）。
/// 主張なら、族の値の式を返す
pub(crate) fn settled_item(e: &Expr, params: &crate::eval::Params) -> Option<Expr> {
    let (name, index) = match e {
        Expr::Index { name, index } => (name.as_str(), (**index).clone()),
        Expr::Var(v) => crate::expand::split_subscript(v).and_then(|(h, d)| Some((h, Expr::Num(d.parse().ok()?))))?,
        _ => return None,
    };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, params);
    let g = group(&mut x, name);
    let w = &g.first()?.written;
    let items = if let Expr::Tuple(v) = &index { v.clone() } else { vec![index.clone()] };
    if items.len() != w.letters.len() || !w.params.is_empty() || w.set {
        return None;
    }
    let item = Some(Expr::Index { name: name.into(), index: Box::new(index) });
    if items.len() > 1 {
        return item;
    }
    // 数で書いた値はスライダー
    if matches!(e, Expr::Var(v) if params.contains_key(v)) {
        return None;
    }
    let k = [x.integer(&items[0], "番号").ok()?];
    (g.iter().any(|f| !f.written.conditions.is_empty() && f.parsed().is_ok_and(|p| fits(&mut x, &f.written, &p, &k).unwrap_or(false)))).then_some(item)?
}

/// 式が、族の値を使っているか（Σ の項を、番号を入れてから 1 つずつ計算する）
pub(crate) fn used(x: &Expander, e: &Expr) -> bool {
    if !x.defs.views.iter().any(|c| held(c).is_some()) {
        return false;
    }
    let own = |n: &str| x.defs.views.get(n).is_some_and(|c| held(c).is_some());
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        match e {
            Expr::Index { name, .. } if own(name) => found.set(true),
            Expr::Op { op, args } if op == crate::parser::INDEXED && matches!(args.first(), Some(Expr::Var(n)) if own(n)) => found.set(true),
            _ => {}
        }
        None
    });
    found.get()
}

fn value(x: &mut Expander, claim: &Claim, u: &Use) -> Result<Option<Val>, String> {
    let Some(f) = held(claim) else { return Ok(None) };
    let w = &f.written;
    let g = group(x, &w.name);
    let Some(index) = u.index else {
        // 同じ文字の、番号の無い名前（座標 x・スライダー・別の定義）
        if crate::equation::coord_index(u.name).is_some() || !crate::expand::definable(u.name) || x.defs.get(u.name).is_some() || x.params.contains_key(u.name) {
            return Ok(None);
        }
        if let Some(m) = whole_matrix(x, &g) {
            return m.map(Some);
        }
        return Err(format!("{} は番号 {} 個の族です。{} のように、番号を付けて使ってください", crate::expand::pretty_name(&w.name), w.letters.len() - usize::from(w.staged), shown(w, &w.letters)));
    };
    let index: &[Expr] = if let Expr::Tuple(items) = index { items } else { std::slice::from_ref(index) };
    if index.len() != w.letters.len() {
        return Err(rows::count_error(w, index.len() - usize::from(w.staged && index.len() > 1), "…"));
    }
    if let Some(v) = opened(x, &g, index, u.args)? {
        return Ok(Some(v));
    }
    let what = format!("{} の番号", shown(w, &w.letters));
    let k = index.iter().map(|e| x.integer(e, &what)).collect::<Result<Vec<_>, _>>()?;
    let v = match at(x, &g, k)? {
        Val::Fn { arity, body } if !u.args.is_empty() => {
            let args = u.args.iter().map(|a| x.scalar(a)).collect::<Result<Vec<_>, _>>()?;
            x.val(&x.apply(&shown(w, &w.letters), arity, &body, args)?)?
        }
        v => v,
    };
    Ok(Some(v))
}

/// 1 行で決めた、範囲の無い関数の族 $f_{a,b}(x)=ax+b$ の、番号が整数でない・文字のままの値 $f_{\frac12,1}(3)$・$f_{a,b}(2)$。
/// 右辺の式に番号を入れるだけなので、番号は何でもよい。右辺に族や数列の項のある行・番号が全部整数の値は、今までの道（None）
fn opened(x: &mut Expander, g: &Group, index: &[Expr], given: &[Expr]) -> Result<Option<Val>, String> {
    let [f] = g.as_slice() else { return Ok(None) };
    let w = &f.written;
    if w.params.is_empty() || w.params.len() != given.len() || w.staged || w.set || !w.conditions.is_empty() {
        return Ok(None);
    }
    let whole = |x: &mut Expander, e: &Expr| crate::expand::isolated(|| x.integer(e, "番号")).is_ok();
    if index.iter().all(|e| whole(x, e)) {
        return Ok(None);
    }
    let p = f.parsed()?;
    let numbered = std::cell::Cell::new(false);
    p.body.rewrite(&|e| {
        numbered.set(numbered.get() || matches!(e, Expr::Index { .. }) || matches!(e, Expr::Op { op, .. } if op == crate::parser::INDEXED));
        None
    });
    if numbered.get() {
        return Ok(None);
    }
    let index = index.iter().map(|e| x.scalar(e)).collect::<Result<Vec<_>, _>>()?;
    let given = given.iter().map(|e| x.scalar(e)).collect::<Result<Vec<_>, _>>()?;
    let put = |v: &str| w.letters.iter().position(|l| l == v).map(|k| index[k].clone()).or_else(|| (0..given.len()).find(|k| v == format!("#{k}")).map(|k| given[k].clone()));
    x.val(&p.body.substitute(&put)).map(Some)
}

/// 番号が数に決まる点の族の項 `p_(2)` を、組に開いたもの（集合の要素を並べるとき）。点の族でなければ None
pub(crate) fn point(e: &Expr) -> Option<Expr> {
    let Expr::Index { name, .. } = e else { return None };
    if super::families::in_scope() {
        return None;
    }
    let defs = crate::expand::current_defs();
    defs.views.get(name).and_then(held)?;
    match Expander::new(&defs, &defs.sliders).val(e) {
        Ok(Val::S(p @ Expr::Tuple(_))) => Some(p),
        _ => None,
    }
}

/// 族の値 1 つ
fn at(x: &mut Expander, g: &Group, mut k: Vec<i64>) -> Result<Val, String> {
    let w = &g[0].written;
    // 剰余の番号は、余りにしてから見る
    for f in g.iter() {
        let p = f.parsed()?;
        if let false = p.cycles.is_empty() {
            for (at, n) in &p.cycles {
                let n = x.integer(n, &format!("{} の法", shown(w, &w.letters)))?;
                if n < 1 {
                    return Err(format!("{} の番号の法 {n} は、1 以上の整数にしてください", shown(w, &w.letters)));
                }
                k[*at] = k[*at].rem_euclid(n);
            }
            break;
        }
    }
    let key = (w.name.clone(), k);
    // 足りない番号が見つかった後の計算は使わない（同じ節を何度も読み直す道があるので、すぐ帰る）
    if x.families.needs.is_some() {
        return Err(WAIT.into());
    }
    if let Some(v) = x.families.values.get(&key) {
        return v.clone();
    }
    if x.families.open.contains(&key) {
        return Err(format!("{0} の値を決めるのに、{0} 自身を使っています", numbered(w, &key.1)));
    }
    if x.families.open.len() >= DEEP {
        x.families.needs = Some(key);
        return Err(WAIT.into());
    }
    if !x.families.open.is_empty() {
        return one(x, g, key);
    }
    // いちばん外: 足りない番号を先に計算する
    let job = crate::timing::job();
    let mut stack: Vec<Key> = vec![key];
    let mut waiting: std::collections::HashSet<Key> = Default::default();
    let mut steps = 0usize;
    loop {
        let Some(key) = stack.last().cloned() else { return Err("内部エラー: 族の番号".into()) };
        let own = if key.0 == w.name { g.clone() } else { group(x, &key.0) };
        if own.is_empty() {
            return Err("内部エラー: 族の行".into());
        }
        x.families.needs = None;
        let out = one(x, &own, key.clone());
        steps += 1;
        if job.out_of_time() || steps > 20_000_000 {
            return Err(format!("{} は、たどる番号が多く、時間の中で計算できませんでした（初めの番号の値の行があるかも確かめてください）", numbered(w, &stack[0].1)));
        }
        if let Some(next) = x.families.needs.take() {
            if next == stack[0] || !waiting.insert(next.clone()) {
                return Err(format!("{} の値を決めるのに、自分自身を使っています", numbered(&own[0].written, &next.1)));
            }
            stack.push(next);
            continue;
        }
        let v = out?;
        stack.pop();
        waiting.remove(&key);
        if stack.is_empty() {
            return Ok(v);
        }
        x.families.values.insert(key, Ok(v));
    }
}

/// 番号を入れた右辺の値（範囲の外なら誤り）
fn one(x: &mut Expander, g: &Group, key: Key) -> Result<Val, String> {
    let w = &g[0].written;
    let mut inside: Vec<(&Rc<Family>, Rc<Parsed>)> = Vec::new();
    for f in g.iter() {
        let p = f.parsed()?;
        if fits(x, &f.written, &p, &key.1).map_err(|e| format!("{} の範囲（{}）を決められません: {e}", shown(w, &w.letters), f.written.shown()))? {
            inside.push((f, p));
        }
    }
    // 別の行で 1 つだけ決めた値 x_0
    let single = (!w.staged && key.1.iter().all(|k| (0..10).contains(k) || key.1.len() == 1 && *k >= 0)).then(|| format!("{}{}", w.name, key.1.iter().map(i64::to_string).collect::<String>()));
    let single = single.filter(|n| x.params.contains_key(n) || x.defs.get(n).is_some());
    let (f, p) = match (single, inside.as_slice()) {
        // 名前のまま引くと、また族の番号として読む
        (Some(n), []) => {
            let own = match x.defs.get(&n) {
                Some(crate::expand::Def::Value(e)) if !x.params.contains_key(&n) => e.clone(),
                _ => Expr::Var(n),
            };
            return x.val(&own);
        }
        // 族の、範囲の中の番号の行 s_9=1 は、値についての主張（真か偽かは、その行に出る）
        (Some(n), [one]) if !x.params.contains_key(&n) && !matches!(x.defs.get(&n), Some(crate::expand::Def::Value(Expr::Tuple(_)))) => one.clone(),
        (Some(_), [(f, _), ..]) => return Err(format!("{0} は範囲（{1}）の中の番号ですが、{0} = … の行も別にあります。どちらかを外してください", numbered(w, &key.1), f.written.shown())),
        (None, []) => return Err(outside(g, &key.1)),
        (None, [one]) => one.clone(),
        (None, [(a, _), (b, _), ..]) => return Err(format!("{} は 2 つの行の範囲（{} と {}）に入るので、値を決められません", numbered(w, &key.1), a.written.shown(), b.written.shown())),
    };
    let w = &f.written;
    let put = |v: &str| w.letters.iter().position(|l| l == v).map(|j| Expr::Num(key.1[j] as f64));
    let body = p.body.substitute(&put);
    if !w.params.is_empty() {
        return Ok(Val::Fn { arity: w.params.len(), body });
    }
    x.families.open.push(key);
    let out = x.val(&body);
    let key = x.families.open.pop();
    // 途中で止まった計算の答え（誤りを別の道で補ったもの）は使わない
    if x.families.needs.is_some() {
        return Err(WAIT.into());
    }
    let nested = used(x, &p.body);
    // 番号をたどるごとに式が長くならないよう、数に決まる値は数に
    let out = match out {
        Ok(Val::S(e)) if nested => Ok(Val::S(settled(x, e))),
        out => out,
    };
    if let Some(key) = key.filter(|_| out.is_err() || nested) {
        x.families.values.insert(key, out.clone());
    }
    out
}

/// 番号を入れた右辺の式（厳密値の道が、そのまま計算する）。関数の族・段のある族・自分を使う漸化の族・1 つだけ別に決めた値は None
pub(crate) fn written_at(x: &mut Expander, name: &str, index: &Expr) -> Option<Expr> {
    let g = group(x, name);
    let w = &g.first()?.written;
    let items = if let Expr::Tuple(v) = index { v.as_slice() } else { std::slice::from_ref(index) };
    if w.staged || !w.params.is_empty() || items.len() != w.letters.len() {
        return None;
    }
    let k = items.iter().map(|e| x.integer(e, "番号").ok()).collect::<Option<Vec<_>>>()?;
    let mut inside = Vec::new();
    for f in g.iter() {
        let p = f.parsed().ok().filter(|p| p.cycles.is_empty())?;
        if fits(x, &f.written, &p, &k).ok()? {
            inside.push(p);
        }
    }
    let [p] = inside.as_slice() else { return None };
    (!uses(&p.body, name)).then(|| filled(w, &p.body, &k))
}

/// 右辺の番号の文字に、数を入れた式
fn filled(w: &Written, body: &Expr, k: &[i64]) -> Expr {
    body.substitute(&|v: &str| w.letters.iter().position(|l| l == v).map(|j| Expr::Num(k[j] as f64)))
}

/// 式が、族 `name` の値を使っているか
fn uses(e: &Expr, name: &str) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        if matches!(e, Expr::Index { name: n, .. } | Expr::Var(n) if n == name) {
            found.set(true);
        }
        None
    });
    found.get()
}

/// 番号が、行の範囲の条件を全部満たすか
fn fits(x: &mut Expander, w: &Written, p: &Parsed, k: &[i64]) -> Result<bool, String> {
    let put = |v: &str| w.letters.iter().position(|l| l == v).map(|j| Expr::Num(k[j] as f64));
    for c in &p.conditions {
        if !holds(x, &crate::logic::substitute(c, &put))? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// 数だけの式（と、その組・行列）を、1 つの数に。座標などの入る式は、そのまま
fn settled(x: &mut Expander, e: Expr) -> Expr {
    let mut one = |e: Expr| match e {
        Expr::Num(_) => e,
        e => x.number(&e, "値").map_or(e, Expr::Num),
    };
    match e {
        Expr::Tuple(items) => Expr::Tuple(items.into_iter().map(one).collect()),
        Expr::Matrix { rows, cols, items } => Expr::Matrix { rows, cols, items: items.into_iter().map(one).collect() },
        e => one(e),
    }
}

/// 番号 2 つの数の族を、番号の範囲だけ並べた行列（範囲が両方とも決まった長方形のときだけ。$\det(H)$ のように、名前だけで使ったとき）
fn whole_matrix(x: &mut Expander, g: &Group) -> Option<Result<Val, String>> {
    let [f] = g.as_slice() else { return None };
    let w = &f.written;
    if w.staged || w.letters.len() != 2 || !w.params.is_empty() || w.conditions.is_empty() {
        return None;
    }
    let p = match f.parsed() {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    let ends = ends(x, w, &p).ok()?;
    let [(a, Some(b)), (c, Some(d))] = ends[..] else { return None };
    let (rows, cols) = (usize::try_from(b - a + 1).ok()?, usize::try_from(d - c + 1).ok()?);
    if rows == 0 || cols == 0 || rows.saturating_mul(cols) > crate::expand::MAX_NODES / 8 {
        return None;
    }
    let mut items = Vec::with_capacity(rows * cols);
    for i in a..=b {
        for j in c..=d {
            match at(x, g, vec![i, j]) {
                Ok(Val::S(Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..)) | Val::Fn { .. }) => return None,
                Ok(Val::S(e)) => items.push(e),
                Err(e) => return Some(Err(e)),
            }
        }
    }
    Some(Ok(Val::S(Expr::Matrix { rows, cols, items })))
}

/// 数の入った条件が成り立つか
pub(crate) fn holds(x: &mut Expander, f: &Formula) -> Result<bool, String> {
    Ok(match f {
        Formula::True => true,
        Formula::False => false,
        Formula::Chain(c) => {
            let v = c.exprs.iter().map(|e| x.number(e, "番号の範囲")).collect::<Result<Vec<_>, _>>()?;
            v.windows(2).zip(&c.rels).all(|(p, r)| compare(p[0], *r, p[1]))
        }
        Formula::Ne(a, b) => !compare(x.number(a, "番号の範囲")?, Rel::Eq, x.number(b, "番号の範囲")?),
        Formula::Not(a) => !holds(x, a)?,
        Formula::And(v) => {
            for a in v {
                if !holds(x, a)? {
                    return Ok(false);
                }
            }
            true
        }
        Formula::Or(v) => {
            for a in v {
                if holds(x, a)? {
                    return Ok(true);
                }
            }
            false
        }
        Formula::In(e, s) => {
            let items: Vec<Expr> = if let Expr::Tuple(v) = e { v.clone() } else { vec![e.clone()] };
            let at = items.iter().map(|e| x.number(e, "番号")).collect::<Result<Vec<_>, _>>()?;
            member(x, &at, s, 0)?
        }
        _ => return Err("この条件は、番号の範囲としては読めません（1 ≤ i ≤ n や i ∈ I の形で書いてください）".into()),
    })
}

/// 端の計算の丸め（3·(1/3) など）だけを許して比べる
fn compare(a: f64, r: Rel, b: f64) -> bool {
    let near = (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0) && a.abs().max(b.abs()) < 1e9 || a == b;
    match r {
        Rel::Eq => near,
        Rel::Le => a <= b || near,
        Rel::Ge => a >= b || near,
        Rel::Lt => a < b && !near,
        Rel::Gt => a > b && !near,
    }
}

/// 番号（の組）が集合の元か
fn member(x: &mut Expander, at: &[f64], s: &SetE, depth: usize) -> Result<bool, String> {
    if depth > 32 {
        return Err("集合の定義の入れ子が深すぎます".into());
    }
    let whole = |v: f64| (v - v.round()).abs() <= 1e-9;
    Ok(match s {
        SetE::Named(n) => {
            let set = crate::expand::set_def(n).ok_or_else(|| format!("{} が、集合として定義されていません（{0} = {{1, 2, 3}} のように決めてください）", crate::expand::pretty_name(n)))?;
            crate::expand::note_used(n);
            member(x, at, &set, depth + 1)?
        }
        SetE::Empty => false,
        SetE::Finite(items) => {
            for e in items {
                let item: Vec<Expr> = if let Expr::Tuple(v) = e { v.clone() } else { vec![e.clone()] };
                if item.len() != at.len() {
                    return Err("番号の個数と、集合の元の成分の個数が違います".into());
                }
                let v = item.iter().map(|e| x.number(e, "集合の元")).collect::<Result<Vec<_>, _>>()?;
                if v.iter().zip(at).all(|(a, b)| compare(*a, Rel::Eq, *b)) {
                    return Ok(true);
                }
            }
            false
        }
        SetE::Numbers('ℤ') => at.iter().all(|v| whole(*v)),
        // このアプリの ℕ は 1 から
        SetE::Numbers('ℕ') => at.iter().all(|v| whole(*v) && *v >= 1.0),
        SetE::Numbers('ℝ' | 'ℚ' | 'ℂ') => true,
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            let [v] = at else { return Err("番号の個数と、集合の次元が違います".into()) };
            let end = |x: &mut Expander, e: &Expr| match e.infinity_sign() {
                Some(s) => Ok(f64::from(s) * f64::INFINITY),
                None => x.number(e, "区間の端"),
            };
            let (a, b) = (end(x, lo)?, end(x, hi)?);
            compare(a, if *lo_open { Rel::Lt } else { Rel::Le }, *v) && compare(*v, if *hi_open { Rel::Lt } else { Rel::Le }, b)
        }
        SetE::Union(a, b) => member(x, at, a, depth + 1)? || member(x, at, b, depth + 1)?,
        SetE::Inter(a, b) => member(x, at, a, depth + 1)? && member(x, at, b, depth + 1)?,
        SetE::Diff(a, b) => member(x, at, a, depth + 1)? && !member(x, at, b, depth + 1)?,
        SetE::SymDiff(a, b) => member(x, at, a, depth + 1)? != member(x, at, b, depth + 1)?,
        SetE::Product(v) if v.len() == at.len() => {
            for (a, s) in at.iter().zip(v) {
                if !member(x, &[*a], s, depth + 1)? {
                    return Ok(false);
                }
            }
            true
        }
        SetE::Builder { point, cond } => {
            let names: Vec<&str> = crate::bound::distinct_names(point).filter(|n| n.len() == at.len()).ok_or("この集合は、番号の範囲としては読めません")?;
            let put = |v: &str| names.iter().position(|n| *n == v).map(|k| Expr::Num(at[k]));
            holds(x, &crate::logic::substitute(cond, &put))?
        }
        _ => return Err("この集合は、番号の範囲としては読めません（{1, 2, 3} や {0, …, n − 1} の形で書いてください）".into()),
    })
}

/// 番号 1 つの動く範囲（両端。決まらない端は None）。条件の全部を満たす番号は、この中にある
fn span(x: &mut Expander, v: &str, letters: &[String], f: &Formula, depth: usize) -> [Option<i64>; 2] {
    let mut out: [Option<i64>; 2] = [None, None];
    let narrow = |out: &mut [Option<i64>; 2], new: [Option<i64>; 2]| {
        out[0] = [out[0], new[0]].into_iter().flatten().max();
        out[1] = [out[1], new[1]].into_iter().flatten().min();
    };
    if depth > 32 {
        return out;
    }
    let number = |x: &mut Expander, e: &Expr| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        (!names.iter().any(|n| letters.contains(n))).then(|| x.number(e, "番号の範囲").ok()).flatten().filter(|v| v.is_finite())
    };
    match f {
        Formula::And(items) => {
            for g in items {
                let s = span(x, v, letters, g, depth + 1);
                narrow(&mut out, s);
            }
        }
        Formula::Chain(c) => {
            let Some(at) = c.exprs.iter().position(|e| matches!(e, Expr::Var(n) if n == v)) else { return out };
            for (j, e) in c.exprs.iter().enumerate().filter(|(j, _)| *j != at) {
                let rels = if j < at { &c.rels[j..at] } else { &c.rels[at..j] };
                let up = rels.iter().all(|r| matches!(r, Rel::Le | Rel::Lt | Rel::Eq));
                let down = rels.iter().all(|r| matches!(r, Rel::Ge | Rel::Gt | Rel::Eq));
                let Some(n) = number(x, e) else { continue };
                let strict = rels.iter().any(|r| matches!(r, Rel::Lt | Rel::Gt));
                if up && j < at || down && j > at {
                    narrow(&mut out, [Some(first_from(n, strict)), None]);
                }
                if up && j > at || down && j < at {
                    narrow(&mut out, [None, Some(-first_from(-n, strict))]);
                }
            }
        }
        Formula::In(Expr::Var(n), s) if n == v => out = set_span(x, s, depth + 1),
        _ => {}
    }
    out
}

/// n 以上（`strict` なら n より大きい）の、いちばん小さい整数
fn first_from(n: f64, strict: bool) -> i64 {
    if strict { (n + 1e-9).floor() as i64 + 1 } else { (n - 1e-9).ceil() as i64 }
}

fn set_span(x: &mut Expander, s: &SetE, depth: usize) -> [Option<i64>; 2] {
    let both = |x: &mut Expander, a: &SetE, b: &SetE| (set_span(x, a, depth + 1), set_span(x, b, depth + 1));
    match s {
        _ if depth > 32 => [None, None],
        SetE::Named(n) => crate::expand::set_def(n).map_or([None, None], |s| set_span(x, &s, depth + 1)),
        SetE::Finite(items) => {
            let v: Vec<f64> = items.iter().filter_map(|e| x.number(e, "集合の元").ok()).collect();
            if v.len() != items.len() || v.is_empty() {
                return [None, None];
            }
            [Some(v.iter().copied().fold(f64::INFINITY, f64::min).ceil() as i64), Some(v.iter().copied().fold(f64::NEG_INFINITY, f64::max).floor() as i64)]
        }
        SetE::Numbers('ℕ') => [Some(1), None],
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            let [a, b] = [lo, hi].map(|e| x.number(e, "区間の端").ok().filter(|v| v.is_finite()));
            [a.map(|a| first_from(a, *lo_open)), b.map(|b| -first_from(-b, *hi_open))]
        }
        SetE::Union(a, b) => {
            let (p, q) = both(x, a, b);
            [p[0].zip(q[0]).map(|(a, b)| a.min(b)), p[1].zip(q[1]).map(|(a, b)| a.max(b))]
        }
        SetE::Inter(a, b) => {
            let (p, q) = both(x, a, b);
            [p[0].max(q[0]), [p[1], q[1]].into_iter().flatten().min()]
        }
        SetE::Diff(a, _) => set_span(x, a, depth + 1),
        SetE::Builder { point: Expr::Var(n), cond } => span(x, n, std::slice::from_ref(n), cond, depth + 1),
        _ => [None, None],
    }
}

/// 右辺が集合の族 `C_{ijk}` の番号が範囲の外なら、その誤り（番号が数に決まらないときは None）
pub(crate) fn set_outside(name: &str, args: &[Expr]) -> Option<String> {
    if super::families::in_scope() {
        return None;
    }
    let w = rows::set_row(name).filter(|w| !w.conditions.is_empty() && w.letters.len() == args.len())?;
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, &defs.sliders);
    let k = args.iter().map(|e| x.integer(e, "番号").ok()).collect::<Option<Vec<_>>>()?;
    let p = parse(&Written { body: "0".into(), ..w.clone() });
    let p = match p {
        Ok(p) => p,
        Err(e) => return Some(e),
    };
    match fits(&mut x, &w, &p, &k) {
        Ok(true) => None,
        Ok(false) => Some(outside(&[Rc::new(Family { written: w, read: RefCell::new(None) })], &k)),
        Err(e) => Some(e),
    }
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 番号ごとの動く範囲（下の端・上の端。上の端が決まらなければ None）
fn ends(x: &mut Expander, w: &Written, p: &Parsed) -> Result<Vec<(i64, Option<i64>)>, String> {
    let mut ends = Vec::new();
    for (j, v) in w.letters.iter().enumerate() {
        let mut s: [Option<i64>; 2] = [None, None];
        for c in &p.conditions {
            let t = span(x, v, &w.letters, c, 0);
            s[0] = [s[0], t[0]].into_iter().flatten().max();
            s[1] = [s[1], t[1]].into_iter().flatten().min();
        }
        if let Some((_, n)) = p.cycles.iter().find(|c| c.0 == j) {
            s = [Some(0), Some(x.integer(n, "番号の法")? - 1)];
        }
        // 上だけの範囲・範囲の無い番号は、1 から（上の端が 1 より小さければ、上の端だけ）
        let lo = s[0].unwrap_or_else(|| s[1].map_or(1, |h| h.min(1)));
        ends.push((lo, s[1]));
    }
    Ok(ends)
}

/// 番号 1 つの族 `name` の、番号の動く範囲（両端の決まったものだけ）
pub(super) fn extent(x: &mut Expander, name: &str) -> Option<(i64, i64)> {
    let g = group(x, name);
    let mut out: Option<(i64, i64)> = None;
    for f in g.iter().filter(|f| !f.written.conditions.is_empty()) {
        let p = f.parsed().ok().filter(|p| p.cycles.is_empty())?;
        let [(lo, Some(hi))] = ends(x, &f.written, &p).ok()?[..] else { return None };
        out = Some(out.map_or((lo, hi), |o| (o.0.min(lo), o.1.max(hi))));
    }
    out
}

/// 範囲の番号を、初めから `most` 個まで（最後の番号から動かす）。2 つ目は、まだ続くか
fn first_within(x: &mut Expander, w: &Written, p: &Parsed, ends: &[(i64, Option<i64>)], most: usize) -> Result<(Vec<Vec<i64>>, bool), String> {
    let mut out = Vec::new();
    if ends.iter().any(|(lo, hi)| hi.is_some_and(|h| h < *lo)) {
        return Ok((out, false));
    }
    let mut k: Vec<i64> = ends.iter().map(|e| e.0).collect();
    // 条件に合わない番号が続く所で止まらないよう、見る数を区切る
    for _ in 0..most.saturating_mul(64) {
        if fits(x, w, p, &k)? {
            if out.len() == most {
                return Ok((out, true));
            }
            out.push(k.clone());
        }
        let Some(j) = (0..k.len()).rev().find(|&j| ends[j].1.is_none_or(|h| k[j] < h)) else { return Ok((out, false)) };
        k[j] += 1;
        for (l, end) in ends.iter().enumerate().skip(j + 1) {
            k[l] = end.0;
        }
    }
    Ok((out, true))
}

/// 値の文（数・点・行列の成分）
fn value_text(x: &mut Expander, v: &Val) -> Option<String> {
    let Val::S(e) = v else { return None };
    let mut one = |e: &Expr| {
        if crate::missing::is(e) {
            return Some(crate::missing::NAME.into());
        }
        let v = x.number(e, "値").ok()?;
        // sin π = 1.2 × 10⁻¹⁶ のような丸めの残りは、0 と確かめられたときだけ 0 と書く
        let zero = v != 0.0 && v.abs() < 1e-13 && crate::claim::sign_of_difference(e, &Expr::Num(0.0), x.params) == Some(std::cmp::Ordering::Equal);
        Some(super::table::number_text(if zero { 0.0 } else { v }))
    };
    match e {
        Expr::Tuple(items) => Some(format!("({})", items.iter().map(&mut one).collect::<Option<Vec<_>>>()?.join(", "))),
        Expr::Matrix { rows, cols, items } => {
            let items = items.iter().map(&mut one).collect::<Option<Vec<_>>>()?;
            if *cols == 1 {
                return Some(format!("({})", items.join(", ")));
            }
            let _ = rows;
            Some(format!("[{}]", items.chunks(*cols).map(|r| r.join(", ")).collect::<Vec<_>>().join("; ")))
        }
        e => one(e),
    }
}

/// 番号の動く範囲を、右辺の族から借りる（範囲を書いていない $D_{ij}=\lVert p_i-p_j\rVert$ の i は、p の番号）
fn borrowed(x: &mut Expander, w: &Written, p: &Parsed) -> Vec<Option<(i64, Option<i64>)>> {
    let found: RefCell<Vec<(String, usize, usize)>> = RefCell::new(Vec::new());
    p.body.rewrite(&|e| {
        let (name, index) = match e {
            Expr::Index { name, index } => (name, index.as_ref()),
            Expr::Op { op, args } if op == crate::parser::INDEXED => match args.as_slice() {
                [Expr::Var(n), index, ..] => (n, index),
                _ => return None,
            },
            _ => return None,
        };
        let items = if let Expr::Tuple(v) = index { v.as_slice() } else { std::slice::from_ref(index) };
        for (at, e) in items.iter().enumerate() {
            if let Some(k) = w.letters.iter().position(|l| matches!(e, Expr::Var(v) if v == l)) {
                found.borrow_mut().push((name.clone(), at, k));
            }
        }
        None
    });
    let mut out = vec![None; w.letters.len()];
    for (name, at, k) in found.into_inner() {
        if out[k].is_some() || name == w.name {
            continue;
        }
        let g = group(x, &name);
        let Some(f) = g.first().filter(|f| !f.written.conditions.is_empty()) else { continue };
        let Ok(q) = f.parsed() else { continue };
        out[k] = ends(x, &f.written, &q).ok().and_then(|e| e.get(at).copied());
    }
    out
}

/// 絵に並べる番号 1 つの、初めと終わり。3 つ目は、途中までか
fn shown_range((lo, hi): (i64, Option<i64>), open: i64, most: i64) -> (i64, i64, bool) {
    let last = hi.unwrap_or(lo.saturating_add(open - 1));
    let end = last.min(lo.saturating_add(most - 1));
    (lo, end, hi != Some(end))
}

/// 数の族を、軸ごとの大きさと、行優先に並べた成分（後ろの番号がいちばん速く動く）にしたもの
pub(super) struct Numbered {
    pub name: String,
    pub letters: Vec<String>,
    pub shape: Vec<usize>,
    pub cells: Vec<Expr>,
}

/// 族の定義の行を、成分の並びに（族の行でなければ `None`）。番号の範囲が、どれも 1 から決まった端までで、全部の組に値があるときだけ
pub(super) fn tensor(r: &Row) -> Option<Result<Numbered, String>> {
    if !r.source.contains(rows::NAME) {
        return None;
    }
    let w = Written::parse(r.source)?;
    if w.set || w.staged || !w.params.is_empty() {
        return Some(Err("数の族ではありません".into()));
    }
    let made = || -> Result<Numbered, String> {
        let f = Rc::new(Family { written: w.clone(), read: RefCell::new(None) });
        let p = f.parsed()?;
        let defs = crate::expand::current_defs();
        let mut x = Expander::new(&defs, r.params);
        let mut g = group(&mut x, &w.name);
        if !g.iter().any(|o| o.written == w) {
            g = Rc::new(g.iter().cloned().chain([f.clone()]).collect());
            x.families.groups.insert(w.name.clone(), g.clone());
        }
        let mut shape = Vec::new();
        for (v, (lo, hi)) in w.letters.iter().zip(ends(&mut x, &w, &p)?) {
            let v = crate::expand::pretty_name(v);
            let Some(hi) = hi else { return Err(format!("番号 {v} の終わりが決まっていません（1≤{v}≤3 のように、範囲を書いてください）")) };
            if lo != 1 || hi < 1 {
                return Err(format!("番号 {v} の範囲が 1 から始まっていません（{lo}〜{hi}）"));
            }
            shape.push(hi as usize);
        }
        let count = shape.iter().try_fold(1usize, |n, k| n.checked_mul(*k)).ok_or("成分が多すぎて、並べられません")?;
        let job = crate::timing::job();
        let mut cells = Vec::new();
        for c in 0..count {
            let mut rest = c;
            let mut k: Vec<i64> = shape.iter().rev().map(|n| { let i = rest % n; rest /= n; i as i64 + 1 }).collect();
            k.reverse();
            if !fits(&mut x, &w, &p, &k)? {
                return Err(format!("{} に値がありません（番号の範囲が、すべての組ではありません）", numbered(&w, &k)));
            }
            match at(&mut x, &g, k.clone())? {
                Val::S(e) if !matches!(e, Expr::Tuple(_) | Expr::Matrix { .. }) => cells.push(e),
                _ => return Err(format!("{} は数ではありません", numbered(&w, &k))),
            }
            if job.out_of_time() {
                return Err(format!("成分が {count} 個あり、時間の中で並べられたのは {} 個までです", cells.len()));
            }
        }
        Ok(Numbered { name: crate::expand::pretty_name(&w.name), letters: w.letters.iter().map(|l| crate::expand::pretty_name(l)).collect(), shape, cells })
    };
    Some(made())
}

/// 族の定義の行。番号 1 つの数の族は点 $(i,x_i)$ の列、2 つは表（行 i・列 j）、3 つからは残りの番号を止めた面、点の族は点の集まり
pub fn row(r: &Row) -> Result<Shaped, String> {
    if !r.source.contains(rows::NAME) {
        return Ok(Shaped::No);
    }
    let Some(w) = Written::parse(r.source) else { return Ok(Shaped::No) };
    let f = Rc::new(Family { written: w, read: RefCell::new(None) });
    let w = &f.written;
    let p = f.parsed()?;
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, r.params);
    // この行が定義の一覧に無ければ（別の名前の行の後など）、この行だけの族
    let mut g = group(&mut x, &w.name);
    if !g.iter().any(|o| o.written == *w) {
        g = Rc::new(g.iter().cloned().chain([f.clone()]).collect());
        x.families.groups.insert(w.name.clone(), g.clone());
    }
    let range = if w.conditions.is_empty() { "番号の範囲は決めていません".to_string() } else { w.shown() };
    let titled = |what: &str| {
        crate::expand::set_kind(format!("{} の定義（番号の付いた{what}の族。{range}）", shown(w, &w.letters)));
        format!("番号の付いた{what}の族")
    };
    if !w.params.is_empty() {
        return Ok(Shaped::Scene(Scene::new(titled("関数"))));
    }
    let mut limits = ends(&mut x, w, &p)?;
    if w.conditions.is_empty() {
        for (own, new) in limits.iter_mut().zip(borrowed(&mut x, w, &p)) {
            *own = new.unwrap_or(*own);
        }
    }
    if limits.iter().any(|(lo, hi)| hi.is_some_and(|h| h < *lo)) {
        let mut s = Scene::new(titled("数"));
        s.note("範囲に入る番号がありません");
        return Ok(Shaped::Scene(s));
    }
    let mut first = x_first(&mut x, &g, w, &p, &limits)?;
    let what = if matches!(first.first(), Some((_, Val::S(Expr::Tuple(_) | Expr::Matrix { .. })))) { "点" } else { "数" };
    let mut s = Scene::new(titled(what));
    if !r.draw {
        return Ok(Shaped::Scene(s));
    }
    let job = crate::timing::job();
    // 番号ごとの値。範囲の外の番号（i < j でない所など）は None
    let value = |x: &mut Expander, k: Vec<i64>| -> Result<Option<Val>, String> {
        if !fits(x, w, &p, &k)? {
            return Ok(None);
        }
        match at(x, &g, k) {
            Ok(v) => Ok(Some(v)),
            Err(e) if w.conditions.is_empty() && e.contains(OUTSIDE) => Ok(None),
            Err(e) => Err(e),
        }
    };
    let axes: Vec<usize> = (usize::from(w.staged)..w.letters.len()).collect();
    let mut fixed: Vec<i64> = limits.iter().map(|e| e.0).collect();
    // 止める番号（段と、3 つ目からの番号）は、同じ名前のスライダーの値
    let mut held_at = Vec::new();
    let turning = if what == "数" { &axes[..axes.len().min(2)] } else { &axes[..] };
    for k in (0..w.letters.len()).filter(|k| !turning.contains(k)) {
        let letter = &w.letters[k];
        let own = r.params.get(letter).map(|v| v.re.round() as i64);
        if let Some(v) = own {
            crate::expand::note_params(std::slice::from_ref(letter));
            fixed[k] = v;
        }
        let (lo, hi) = limits[k];
        if fixed[k] < lo || hi.is_some_and(|h| fixed[k] > h) {
            s.note(format!("{letter} = {} は範囲の外なので、描く値がありません（{range}）", fixed[k]));
            return Ok(Shaped::Scene(s));
        }
        let only = hi == Some(lo);
        held_at.push((format!("{} = {}", crate::expand::pretty_name(letter), fixed[k]), (own.is_none() && !only).then(|| letter.clone())));
    }
    if !held_at.is_empty() {
        let at: Vec<&str> = held_at.iter().map(|h| h.0.as_str()).collect();
        let free: Vec<String> = held_at.iter().filter_map(|h| h.1.as_deref()).map(crate::expand::pretty_name).collect();
        let more = if free.is_empty() { String::new() } else { format!("（{} のスライダーを足すと、動かせます）", free.join(", ")) };
        s.note(format!("図は {} のところ{more}", at.join("、")));
        if !turning.is_empty() {
            first.retain(|(k, _)| (0..k.len()).all(|j| turning.contains(&j) || k[j] == fixed[j]));
        }
    }
    let texts: Vec<String> = first.iter().map_while(|(k, v)| Some(format!("{} = {}", numbered(w, k), value_text(&mut x, v)?))).collect();
    if let Some((k, Val::S(e))) = first.first().filter(|_| texts.is_empty()) {
        // 決まっていない文字が残る値は、何が足りないかを言う
        let mut open = Vec::new();
        e.collect_vars(&mut open);
        open.retain(|v| !r.params.contains_key(v));
        if !open.is_empty() {
            crate::expand::note_params(&open);
            let names: Vec<String> = open.iter().map(|v| crate::expand::pretty_name(v)).collect();
            s.note(format!("{} の値に、決まっていない文字 {} が残っています（スライダーか定義の行を足すと、値と図が出ます）", numbered(w, k), names.join(", ")));
            return Ok(Shaped::Scene(s));
        }
    }
    if what == "点" {
        // 点の集まり（番号の順に、2000 個まで）
        const MOST: usize = 2000;
        let (list, more) = first_within(&mut x, w, &p, &limits, MOST)?;
        let mut points: Vec<[f64; 3]> = Vec::new();
        let mut lacking = 0usize;
        for k in list {
            let Some(Val::S(Expr::Tuple(items) | Expr::Matrix { items, .. })) = value(&mut x, k)? else { continue };
            let Some(v) = items.iter().map(|e| if crate::missing::is(e) { Some(f64::NAN) } else { x.number(e, "値").ok().filter(|v| v.is_finite()) }).collect::<Option<Vec<f64>>>().filter(|v| v.len() > 1) else {
                points.clear();
                break;
            };
            // 4 次元からの点は、次元の設定・回転・表示する座標に従って射影
            if v.len() > r.space.dims.max(3) {
                s.note(format!("点の成分が {0} 個あります。次元を {0} にすると、図（射影）を描きます", v.len()));
                points.clear();
                break;
            }
            // 図の座標に使う成分が欠測なら、その点は描かない（使わない成分の欠測は、かまわない）
            let p = if r.space.dims > 3 { r.place(&v) } else { [v[0], v[1], v.get(2).copied().filter(|_| !r.flat).unwrap_or(0.0)] };
            if p.iter().any(|v| v.is_nan()) {
                lacking += 1;
                continue;
            }
            points.push(p);
            if job.out_of_time() {
                s.note(format!("時間の中で描けた {} 個まで", points.len()));
                break;
            }
        }
        say_first(&mut s, &texts, first.len(), more);
        if lacking > 0 {
            s.note(format!("図の座標に使う成分が欠測（NA）の {lacking} 個は、描いていません"));
        }
        if more && !points.is_empty() {
            s.note(format!("点は、初めの {} 個を描いています", points.len()));
        }
        if !points.is_empty() {
            s.point(Layer::new(Role::Main, &points).named(&crate::expand::pretty_name(&w.name)));
        }
        return Ok(Shaped::Scene(s));
    }
    match *turning {
        [i] => {
            // 点 (i, x_i)。長い範囲は、見えている所だけ
            let (lo, hi) = limits[i];
            let seen = [r.view[0].floor() as i64 - 1, r.view[1].ceil() as i64 + 1];
            let (a, b) = match hi {
                Some(h) if h.saturating_sub(lo) < 2000 => (lo, h),
                h => (lo.max(seen[0]), h.unwrap_or(i64::MAX).min(seen[1].max(lo.saturating_add(20)))),
            };
            let mut points: Vec<[f64; 3]> = Vec::new();
            let mut lacking = Vec::new();
            for k in a..=b {
                let mut at = fixed.clone();
                at[i] = k;
                let Some(Val::S(e)) = value(&mut x, at)? else { continue };
                if crate::missing::is(&e) {
                    lacking.push(k);
                    continue;
                }
                let Ok(v) = x.number(&e, "値") else { return Ok(Shaped::Scene(s)) };
                if v.is_finite() {
                    points.push([k as f64, v, 0.0]);
                }
                if job.out_of_time() {
                    s.note(format!("時間の中で描けた {} = {k} まで", w.letters[i]));
                    break;
                }
            }
            say_first(&mut s, &texts, first.len(), hi.is_none_or(|h| h.saturating_sub(lo) + 1 > first.len() as i64));
            if !lacking.is_empty() {
                let first: Vec<String> = lacking.iter().take(6).map(i64::to_string).collect();
                s.note(format!("{} = {}{} の値は欠測（NA）なので、点を描いていません", crate::expand::pretty_name(&w.letters[i]), first.join(", "), if lacking.len() > 6 { format!(", …（{} 個）", lacking.len()) } else { String::new() }));
            }
            s.point(Layer::new(Role::Main, &points).named(&shown(w, &w.letters)));
        }
        [i, j] => {
            let (r0, r1, cut) = shown_range(limits[i], 10, 100);
            let (c0, c1, more) = shown_range(limits[j], 10, 100);
            let (rows, cols) = ((r1 - r0 + 1) as usize, (c1 - c0 + 1) as usize);
            let mut values = vec![f64::NAN; rows * cols];
            // 欠測の升（範囲の外の空欄と区別する）
            let mut lacking = vec![false; rows * cols];
            // 積分などの族は、同じ式の升を 1 回だけ計算し、持ち時間を過ぎたら次の頼みで続ける（行列の成分と同じ道）
            let at: Vec<Vec<i64>> = (0..rows * cols).map(|c| vec![r0 + (c / cols) as i64, c0 + (c % cols) as i64]).collect();
            let whole = w.letters.len() == 2 && at.len() > 1 && crate::expand::slow_items::slow(&p.body) && !uses(&p.body, &w.name) && at.iter().all(|k| fits(&mut x, w, &p, k) == Ok(true));
            let done = if whole { x.val(&Expr::Matrix { rows, cols, items: at.iter().map(|k| filled(w, &p.body, k)).collect() }).ok() } else { None };
            let done = if let Some(Val::S(Expr::Matrix { items, .. })) = done { items.iter().map(|e| x.number(e, "値").ok()).collect::<Option<Vec<f64>>>() } else { None };
            if let Some(v) = &done {
                for (c, v) in v.iter().enumerate() {
                    values[(rows - 1 - c / cols) * cols + c % cols] = *v;
                }
            }
            'all: for a in 0..if done.is_some() { 0 } else { rows } {
                for b in 0..cols {
                    let mut at = fixed.clone();
                    (at[i], at[j]) = (r0 + a as i64, c0 + b as i64);
                    let Some(Val::S(e)) = value(&mut x, at)? else { continue };
                    // 升は、下の行から並べる
                    let cell = (rows - 1 - a) * cols + b;
                    if crate::missing::is(&e) {
                        lacking[cell] = true;
                        continue;
                    }
                    let Ok(v) = x.number(&e, "値") else { return Ok(Shaped::Scene(s)) };
                    values[cell] = v;
                    if job.out_of_time() {
                        s.note(format!("時間の中で計算できた {} = {} の途中まで", w.letters[i], r0 + a as i64));
                        break 'all;
                    }
                }
            }
            let paint = Paint::new(values.iter().copied(), Color::Auto);
            let texts = if lacking.contains(&true) {
                s.note("NA は欠測（値が無い）、空欄は番号の範囲の外");
                values.iter().zip(&lacking).map(|(v, na)| if *na { crate::missing::NAME.into() } else if v.is_nan() { String::new() } else { table::number_text(*v) }).collect()
            } else {
                Vec::new()
            };
            let (shift, many) = beside(&mut x, w);
            let place = Place::matrix([r0, c0], rows, cols);
            let left = c0 as f64 + shift;
            s.cells = Some(table::board(&values, &Place { corner: [left, place.corner[1]], ..place }, &paint, texts, true));
            super::grid::heads(&mut s, rows, r0, |k| [left - 1.0, -(r0 as f64 + k)]);
            super::grid::heads(&mut s, cols, c0, |k| [left + k, -(r0 as f64 - 1.0)]);
            if many {
                // どの表かを、見出しの角に
                s.labels.push(Label { at: [left - 1.0, 1.0 - r0 as f64, 0.0], text: crate::expand::pretty_name(&w.name), role: Role::Aux });
            }
            s.note(format!("表の行は {}（上から下）、列は {}（左から右）", crate::expand::pretty_name(&w.letters[i]), crate::expand::pretty_name(&w.letters[j])));
            if cut || more {
                s.note(format!("表は {} 行 {} 列までです（範囲のすべてではありません）", rows, cols));
            }
        }
        _ => say_first(&mut s, &texts, first.len(), false),
    }
    Ok(Shaped::Scene(s))
}

/// 表になる族（番号 2 つ以上の数の族）の、列の番号の初めと終わり。表にしない族は None
fn columns(x: &mut Expander, g: &Group) -> Option<(i64, i64)> {
    let f = g.first()?;
    let w = &f.written;
    if w.set || !w.params.is_empty() || w.letters.len() - usize::from(w.staged) < 2 {
        return None;
    }
    let p = f.parsed().ok()?;
    let mut limits = ends(x, w, &p).ok()?;
    if w.conditions.is_empty() {
        for (own, new) in limits.iter_mut().zip(borrowed(x, w, &p)) {
            *own = new.unwrap_or(*own);
        }
    }
    let first = x_first(x, g, w, &p, &limits).ok()?;
    if matches!(first.first(), None | Some((_, Val::Fn { .. } | Val::S(Expr::Tuple(_) | Expr::Matrix { .. })))) {
        return None;
    }
    let (lo, hi, _) = shown_range(limits[usize::from(w.staged) + 1], 10, 100);
    Some((lo, hi))
}

/// 表を右へずらす幅。式の一覧で前にある表が左から順に並び、隣と 1 列空ける（見出しの列も数える）。隠した行の場所も空けておくので、
/// 表示を切り替えても、ほかの表は動かない。2 つ目は、表の族が 2 つ以上あるか
fn beside(x: &mut Expander, w: &Written) -> (f64, bool) {
    let mut names: Vec<String> = Vec::new();
    for c in x.defs.views.iter() {
        if let Some(f) = held(c).filter(|f| !names.contains(&f.written.name)) {
            names.push(f.written.name.clone());
        }
    }
    let (mut own, mut count) = (0i64, 0);
    // 次の表の左の端（見出しの列）を置ける所
    let mut free: Option<i64> = None;
    for name in names {
        let g = group(x, &name);
        let Some((lo, hi)) = columns(x, &g) else { continue };
        count += 1;
        let shift = free.map_or(0, |at| at - (lo - 1));
        free = Some(shift + hi + 2);
        if name == w.name {
            own = shift;
        }
    }
    (own as f64, count > 1)
}

fn say_first(s: &mut Scene, texts: &[String], count: usize, more: bool) {
    if !texts.is_empty() {
        s.note(format!("{}{}", texts.join("、"), if more || texts.len() < count { "、…" } else { "" }));
    }
}

/// 初めの 6 個の番号と値
fn x_first(x: &mut Expander, g: &Group, w: &Written, p: &Parsed, limits: &[(i64, Option<i64>)]) -> Result<Vec<(Vec<i64>, Val)>, String> {
    let (first, _) = first_within(x, w, p, limits, 6)?;
    let mut out = Vec::new();
    for k in first {
        match at(x, g, k.clone()) {
            Ok(v) => out.push((k, v)),
            // 範囲を書いていない族は、右辺の番号が範囲の外になる所で止める
            Err(e) if w.conditions.is_empty() && !out.is_empty() && e.contains(OUTSIDE) => break,
            Err(e) => return Err(e),
        }
    }
    Ok(out)
}

/// 単位ベクトル `@unitvec(i,n)`（ℝⁿ の $e_i$）
pub(crate) fn unit_vector(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [i, n] = args else { return Err("内部エラー: 単位ベクトルの形".into()) };
    let (i, n) = (x.integer(i, "単位ベクトル e_i の番号")?, size(x, n)?);
    if !(1..=n as i64).contains(&i) {
        return Err(format!("e_{i} は ℝ^{n} にありません（番号は 1 から {n} まで）"));
    }
    Ok(Val::S(Expr::Tuple((1..=n as i64).map(|k| Expr::Num(f64::from(u8::from(k == i)))).collect())))
}

/// 全部の成分が 1 のベクトル `@onesvec(n)`（$\mathbf 1_n$）
pub(crate) fn ones_vector(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [n] = args else { return Err("内部エラー: 全部 1 のベクトルの形".into()) };
    let n = size(x, n)?;
    Ok(Val::S(Expr::Tuple(vec![Expr::Num(1.0); n])))
}

fn size(x: &mut Expander, n: &Expr) -> Result<usize, String> {
    let n = x.integer(n, "ベクトルの次元")?;
    usize::try_from(n).ok().filter(|n| (1..=100_000).contains(n)).ok_or_else(|| format!("ベクトルの次元 {n} は、1 以上の整数にしてください"))
}
