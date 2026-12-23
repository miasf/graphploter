//! 余った番号 k を並べる（文書 28 の 2.3）: `f({zeta}_(k))`・`({zeta}_(k),f({zeta}_(k)))`・`[x_(k-1),x_(k)]` のように、番号つきの名前の番号に
//! 出てくる文字 k が決まっていなければ、番号の全部を並べて描く（k のスライダーがあれば、その 1 つ。今までの道）。
//!
//! 番号の範囲は、使った名前から決まる: 分割の点は 0〜n、幅 Δx_k は 1〜n、選んだ元はその番号、並び `L=[…]` は 1〜個数、数列は初項から（終わりなし）

use super::super::{Row, Shaped};
use super::{is_choice, num, outside, plain, short, Role, Scene};
use crate::expand::{sequence_index, Expander, Val};
use crate::parser::{Constant, Expr, Formula, Rel, SetE, Tok};
use crate::scene::{Layer, BREAK, P3};
use crate::timing::{note_unfinished, resume, save, Resumed};

/// これより多ければ、式の並びに書き直さず、値を順に計算して点で描く
const LISTED: i64 = 500;
/// 1 本ずつ描く線（`x=ζ_k`・`y=f(ζ_k)(x-ζ_k)`）の数の目安。多ければ間を飛ばし、そのことを知らせる
const ROWS: i64 = 300;
/// 点の並びを受け取る命令
const LISTERS: [&str; 7] = ["interp", "spline", "fit", "bezier", "hull", "voronoi", "delaunay"];

/// 番号つきの名前の使い方 1 つ: 名前_(coef k + shift)
#[derive(Debug, Clone, PartialEq)]
pub(super) struct IndexUse {
    pub name: String,
    coef: i64,
    shift: i64,
    /// 幅 Δx_k（番号は 1 から）
    width: bool,
    /// 番号が k の 1 次式でない
    bent: bool,
}

/// 文の中の 1 文字の名前 `letter`（番号の i は虚数単位の字句）を `with` に替えた文。字句に分けられなければ `None`
pub(super) fn replaced(text: &str, letter: &str, with: &str) -> Option<String> {
    let toks = crate::parser::tokenize(text).ok()?;
    let chars: Vec<char> = text.chars().collect();
    let c = letter.chars().next()?;
    let mut out = String::new();
    let mut from = 0;
    for t in &toks {
        if is_letter(&t.tok, letter) && chars.get(t.pos) == Some(&c) {
            out.extend(&chars[from..t.pos]);
            out.push_str(with);
            from = t.pos + 1;
        }
    }
    out.extend(&chars[from..]);
    Some(out)
}

fn is_letter(t: &Tok, letter: &str) -> bool {
    match t {
        Tok::Var(v) => v == letter,
        Tok::Const(Constant::I) => letter == "i",
        _ => false,
    }
}

fn collect(e: &Expr, letter: &str, out: &std::cell::RefCell<Vec<IndexUse>>) {
    let note = |name: &str, index: &Expr, width: bool| {
        // 番号の i は、式では虚数単位
        let index = index.rewrite(&|e| (letter == "i" && matches!(e, Expr::Const(Constant::I))).then(|| Expr::Var("i".into())));
        if index.uses_var(letter) {
            let (coef, shift, bent) = sequence_index(&index, letter).map_or((0, 0, true), |(c, s)| (c, s, false));
            out.borrow_mut().push(IndexUse { name: name.into(), coef, shift, width, bent });
        }
    };
    let _ = e.rewrite(&|n| {
        match n {
            Expr::Index { name, index } => note(name, index, false),
            Expr::Op { op, args } if op == "nodewidth" => {
                if let [Expr::Index { name, index }] = args.as_slice() {
                    note(name, index, true);
                }
            }
            Expr::Cond(f) => formula(f, letter, out),
            _ => {}
        }
        None
    });
}

fn formula(f: &Formula, letter: &str, out: &std::cell::RefCell<Vec<IndexUse>>) {
    match f {
        Formula::Chain(c) => c.exprs.iter().for_each(|e| collect(e, letter, out)),
        Formula::Ne(a, b) => {
            collect(a, letter, out);
            collect(b, letter, out);
        }
        Formula::Not(a) => formula(a, letter, out),
        Formula::And(v) | Formula::Or(v) => v.iter().for_each(|g| formula(g, letter, out)),
        Formula::In(p, s) => {
            collect(p, letter, out);
            set(s, letter, out);
        }
        Formula::Set(s) => set(s, letter, out),
        _ => {}
    }
}

fn set(s: &SetE, letter: &str, out: &std::cell::RefCell<Vec<IndexUse>>) {
    match s {
        SetE::Builder { point, cond } => {
            collect(point, letter, out);
            formula(cond, letter, out);
        }
        SetE::Finite(v) => v.iter().for_each(|e| collect(e, letter, out)),
        SetE::Interval { lo, hi, .. } => {
            collect(lo, letter, out);
            collect(hi, letter, out);
        }
        SetE::Product(v) => v.iter().for_each(|a| set(a, letter, out)),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => {
            set(a, letter, out);
            set(b, letter, out);
        }
        SetE::Complement(a) => set(a, letter, out),
        _ => {}
    }
}

/// 集合の中の、番号 `letter` の使い方
pub(super) fn uses_in_set(s: &SetE, letter: &str) -> Vec<IndexUse> {
    let out = std::cell::RefCell::new(Vec::new());
    set(s, letter, &out);
    out.into_inner()
}

fn uses_in(es: &[Expr], letter: &str) -> Vec<IndexUse> {
    let out = std::cell::RefCell::new(Vec::new());
    es.iter().for_each(|e| collect(e, letter, &out));
    out.into_inner()
}

/// 名前の番号の範囲（始まり, 終わり）。番号つきの名前でなければ `None`
fn range_of(x: &mut Expander, u: &IndexUse, depth: usize) -> Result<Option<(i64, Option<i64>)>, String> {
    let defs = x.defs;
    if let Some(c) = defs.views.get(&u.name) {
        if !is_choice(c) {
            return Ok(None);
        }
        return Ok(super::choices_of(x, &Expr::Var(u.name.clone()))?.filter(|c| c.index.is_some()).map(|c| c.numbers()));
    }
    if let Some(s) = defs.seq(&u.name) {
        // ζ_k=(x_{k-1}+x_k)/2 のように、番号の限られた名前で決めた数列は、その範囲だけ
        if let Some((var, shift, body)) = s.single_step().filter(|_| depth < 8) {
            let inner = uses_in(std::slice::from_ref(body), var);
            if !inner.is_empty() && inner.iter().all(|i| i.name != u.name) {
                if let Some((a, b)) = range(x, &inner, depth + 1)? {
                    if b.is_some() {
                        return Ok(Some((a + shift, b.map(|b| b + shift))));
                    }
                }
            }
            return Ok(Some((crate::expand::first_term(&u.name, x.params).unwrap_or(1), None)));
        }
        return Ok(Some((crate::expand::first_term(&u.name, x.params).unwrap_or(1), None)));
    }
    if defs.get(&u.name).is_some() {
        return Ok(match x.def_value(&u.name)? {
            Some(Val::S(Expr::List(v, ..))) => Some((1, Some(v.len() as i64))),
            _ => None,
        });
    }
    if !super::super::partition::is_letter(x, &u.name) {
        return Ok(None);
    }
    let n = super::nodes_of(x, &Expr::Var(u.name.clone()))?.count() as i64;
    Ok(Some((u.width as i64, Some(n))))
}

fn range(x: &mut Expander, uses: &[IndexUse], depth: usize) -> Result<Option<(i64, Option<i64>)>, String> {
    let (mut from, mut to): (Option<i64>, Option<i64>) = (None, None);
    for u in uses {
        let Some((first, last)) = range_of(x, u, depth)? else { return Ok(None) };
        if u.bent || u.coef == 0 {
            return Ok(None);
        }
        // first ≤ coef k + shift ≤ last
        let (c, s) = (u.coef as f64, u.shift as f64);
        let (mut a, mut b) = (Some((first as f64 - s) / c), last.map(|l| (l as f64 - s) / c));
        if c < 0.0 {
            (a, b) = (b, a);
        }
        if let Some(a) = a {
            from = Some(from.map_or(a.ceil() as i64, |f| f.max(a.ceil() as i64)));
        }
        if let Some(b) = b {
            to = Some(to.map_or(b.floor() as i64, |t| t.min(b.floor() as i64)));
        }
    }
    Ok(from.map(|f| (f, to)))
}

/// 番号の範囲（使っている名前の全部で番号が合う所）。番号つきの名前でないものがあれば `None`
pub(super) fn limits(x: &mut Expander, uses: &[IndexUse]) -> Result<Option<(i64, Option<i64>)>, String> {
    range(x, uses, 0)
}

/// 極限の → の左 `@mlim((a_(n)),(0)) …` の字句（そこの文字は、極限が動かす）
fn approached(toks: &[Tok]) -> Vec<&Tok> {
    let mut out = Vec::new();
    for (k, _) in toks.iter().enumerate().filter(|(_, t)| matches!(t, Tok::Op(n) if n == "mlim")) {
        let mut depth = 0i32;
        for t in &toks[k + 1..] {
            match t {
                Tok::LParen | Tok::LBracket => depth += 1,
                Tok::RParen | Tok::RBracket => depth -= 1,
                Tok::Comma if depth == 1 => break,
                _ => out.push(t),
            }
            if depth == 0 {
                break;
            }
        }
    }
    out
}

/// 番号に出てくる、決まっていない文字（1 つだけのとき）
fn leftover(text: &str, row: &Row) -> Option<String> {
    let toks: Vec<Tok> = crate::parser::tokenize(text).ok()?.into_iter().map(|t| t.tok).collect();
    let letter = |t: &Tok| match t {
        Tok::Var(v) if v.len() == 1 => Some(v.clone()),
        Tok::Const(Constant::I) => Some("i".to_string()),
        _ => None,
    };
    let defs = crate::expand::current_defs();
    let mut found: Vec<String> = Vec::new();
    // 番号の括弧の中（入れ子の深さ）
    let mut depth = 0i32;
    let mut inside: Vec<i32> = Vec::new();
    for (k, t) in toks.iter().enumerate() {
        match t {
            Tok::LParen | Tok::LBracket => {
                depth += 1;
                if k > 0 && toks[k - 1] == Tok::Sub {
                    inside.push(depth);
                }
            }
            Tok::RParen | Tok::RBracket => {
                if inside.last() == Some(&depth) {
                    inside.pop();
                }
                depth -= 1;
            }
            _ => {
                if let Some(l) = letter(t).filter(|_| !inside.is_empty()) {
                    if !found.contains(&l) {
                        found.push(l);
                    }
                }
            }
        }
    }
    let counted = defs.views.iter().any(|c| c.label == "分割" || is_choice(c));
    let approached = approached(&toks);
    found.retain(|l| {
        // Σ_{k=1}^{n}・{… ∣ k ∈ …} が束縛する文字、関数の引数 f(k) = …
        let bound = toks.windows(4).any(|w| matches!(w[0], Tok::Op(_)) && w[1] == Tok::LParen && letter(&w[2]).as_ref() == Some(l) && matches!(w[3], Tok::Comma | Tok::Semi | Tok::Sym('∈')))
            || toks.windows(2).any(|w| letter(&w[0]).as_ref() == Some(l) && w[1] == Tok::Sym('∈'));
        let head = toks.iter().position(|t| *t == Tok::Rel(Rel::Eq)).is_some_and(|e| matches!(toks[0], Tok::Var(_)) && toks[1] == Tok::LParen && toks[..e].iter().any(|t| letter(t).as_ref() == Some(l)));
        !bound
            && !head
            && !approached.iter().any(|t| letter(t).as_ref() == Some(l))
            && !row.params.contains_key(l)
            && defs.get(l).is_none()
            && defs.views.get(l).is_none()
            && crate::equation::coord_index(l).is_none()
            && !crate::equation::is_param_var(l)
            // 決めていない n は、分割の区間の数
            && !(l == "n" && counted)
    });
    if let [one] = found.as_slice() { Some(one.clone()) } else { None }
}

/// 余った番号を並べる行（`any`: 任意の選んだ元の行がある図か）
pub(super) fn row(row: &Row, any: bool) -> Result<Shaped, String> {
    let text = row.source;
    if !text.contains("_(") || text.contains(['∣', '∧', '∨', '⇒', '⇔', '∼', '⦃']) {
        return Ok(Shaped::No);
    }
    let defs = crate::expand::current_defs();
    let names = crate::expand::names();
    let relation = outside(text, "=<>≤≥");
    let exprs: Vec<Expr> = if relation {
        let Ok(chains) = crate::parser::parse_system_with(text, &names) else { return Ok(Shaped::No) };
        // 番号つきの名前の定義の行 ζ_k = (x_{k-1} + x_k)/2
        if let [chain] = chains.as_slice() {
            if let (Expr::Index { name, index }, [Rel::Eq]) = (&chain.exprs[0], chain.rels.as_slice()) {
                let Expr::Var(var) = &**index else { return Ok(Shaped::No) };
                return if defs.seq(name).is_some() { term_row(row, name, var, &chain.exprs[1]) } else { Ok(Shaped::No) };
            }
        }
        // = 0 の形の漸化式 a_(n+2)-5a_(n+1)+6a_(n)=0 は、数列の定義の行
        if crate::expand::sequence_row(&chains).is_some() {
            return Ok(Shaped::No);
        }
        chains.into_iter().flat_map(|c| c.exprs).collect()
    } else {
        Vec::new()
    };
    let Some(letter) = leftover(text, row) else { return Ok(Shaped::No) };
    let exprs = if relation {
        exprs
    } else {
        match crate::parser::parse_with(text, &names) {
            Ok(e) => vec![e],
            Err(_) => return Ok(Shaped::No),
        }
    };
    let x = &mut Expander::new(&defs, row.params);
    let uses = uses_in(&exprs, &letter);
    let Some((from, end)) = limits(x, &uses)? else { return Ok(Shaped::No) };
    if end.is_some_and(|e| e < from) {
        return Err(format!("番号 {letter} の範囲が空です（番号つきの名前の番号が合いません）"));
    }
    // 終わりの無い番号: k そのものを座標にも使うなら表示範囲の右の端まで、ほかは決まった数まで
    let alone = uses_outside(&exprs, &letter);
    let to = end.unwrap_or_else(|| {
        let right = row.view[1].min(1e6).floor() as i64;
        if alone && right > from { right } else { from + super::ENDLESS - 1 }
    });
    let put = |k: i64| replaced(text, &letter, &format!("({k})")).ok_or("内部エラー: 番号の置き換え");
    let count = to - from + 1;
    let shown = |step: i64| {
        let mut t = format!("番号 {letter} = {from}〜{to} を並べています");
        if end.is_none() {
            t.push_str("（番号は、この先も続きます）");
        }
        if step > 1 {
            t.push_str(&format!("。{step} つおき"));
        }
        t
    };
    // 点の並びを受け取る命令の中: その引数を並びに
    if let Some((a, b)) = lister(text, &letter) {
        let chars: Vec<char> = text.chars().collect();
        let part: String = chars[a..b].iter().collect();
        let items = (from..=to).map(|k| replaced(&part, &letter, &format!("({k})")).ok_or("内部エラー: 番号の置き換え")).collect::<Result<Vec<_>, _>>()?;
        crate::expand::add_note(&shown(1));
        let (head, tail): (String, String) = (chars[..a].iter().collect(), chars[b..].iter().collect());
        return Ok(Shaped::Rewrite(format!("{head}[{}]{tail}", items.join(","))));
    }
    // 線・曲線・領域の行: 番号ごとに 1 本
    if relation {
        // 数列だけの等式・不等式は、番号に終わりが無いので並べない
        if end.is_none() {
            return Ok(Shaped::No);
        }
        let step = (count - 1) / ROWS + 1;
        crate::expand::add_note(&shown(step));
        return (from..=to).step_by(step as usize).map(put).collect::<Result<Vec<_>, _>>().map(Shaped::Each).map_err(String::from);
    }
    let e = &exprs[0];
    if let Expr::List(ends, ..) = e {
        if let [a, b] = ends.as_slice() {
            return intervals(row, x, (a, b), &letter, (from, to), &shown);
        }
    }
    if any {
        if let Some(s) = super::reach::numbered_row(row, x, e, &letter, (from, to))? {
            return Ok(s);
        }
    }
    if count <= LISTED {
        crate::expand::add_note(&shown(1));
        let items = (from..=to).map(put).collect::<Result<Vec<_>, _>>()?;
        return Ok(Shaped::Rewrite(format!("[{}]", items.join(","))));
    }
    many(row, x, e, &letter, (from, to)).map(Shaped::Scene)
}

/// 文字が、番号の外にも出てくるか（`(k, a_k)`）
fn uses_outside(es: &[Expr], letter: &str) -> bool {
    es.iter().any(|e| e.rewrite(&|n| matches!(n, Expr::Index { .. }).then_some(Expr::Num(0.0))).uses_var(letter))
}

/// 点の並びを受け取る命令の 1 つ目の引数の中にだけ文字が出てくるなら、その引数の場所
fn lister(text: &str, letter: &str) -> Option<(usize, usize)> {
    let toks = crate::parser::tokenize(text).ok()?;
    let chars: Vec<char> = text.chars().collect();
    for (k, t) in toks.iter().enumerate() {
        let named = matches!(&t.tok, Tok::Var(n) | Tok::Op(n) if LISTERS.contains(&n.as_str()));
        if !named || toks.get(k + 1).map(|t| &t.tok) != Some(&Tok::LParen) {
            continue;
        }
        let open = toks[k + 1].pos;
        let close = super::super::matching(&chars, open)?;
        let inner: String = chars[open + 1..close].iter().collect();
        let first = super::super::split_args(&inner)?.into_iter().next()?;
        let (a, b) = (open + 1 + first.at, open + 1 + first.at + first.text.chars().count());
        let all = toks.iter().filter(|t| is_letter(&t.tok, letter)).all(|t| (a..b).contains(&t.pos));
        // もう並びになっている引数（[…]）は、そのまま
        return (all && !first.text.starts_with('[')).then_some((a, b));
    }
    None
}

/// 値を数にする
fn number(x: &mut Expander, e: &Expr, letter: &str, k: i64) -> Result<Vec<f64>, String> {
    let e = x.scalar(&at(e, letter, k))?;
    let items = if let Expr::Tuple(v) = e { v } else { vec![e] };
    items.iter().map(|i| x.constant_value(i).map(crate::eval::as_real).ok_or_else(|| format!("{letter} = {k} のときの値が、数になりません"))).collect()
}

/// 番号の文字に数を入れた式
pub(super) fn at(e: &Expr, letter: &str, k: i64) -> Expr {
    let e = if letter == "i" {
        e.rewrite(&|n| match n {
            Expr::Index { name, index } => Some(Expr::Index { name: name.clone(), index: Box::new(index.rewrite(&|n| matches!(n, Expr::Const(Constant::I)).then(|| num(k as f64)))) }),
            _ => None,
        })
    } else {
        e.clone()
    };
    e.substitute(&|v| (v == letter).then(|| num(k as f64)))
}

/// 区間の並び `[x_(k-1),x_(k)]`: 軸の上の区間（隣と見分けられるように、1 つおきに少し上）
fn intervals(row: &Row, x: &mut Expander, (a, b): (&Expr, &Expr), letter: &str, (from, to): (i64, i64), shown: &dyn Fn(i64) -> String) -> Result<Shaped, String> {
    let step = (to - from) / super::FINE + 1;
    let mut s = Scene::new(format!("区間の並び（{} 個）", to - from + 1));
    let tick = 0.02 * (row.view[3] - row.view[2]);
    let mut layers: [Vec<P3>; 2] = Default::default();
    let mut texts = Vec::new();
    for k in (from..=to).step_by(step as usize) {
        let (p, q) = (number(x, a, letter, k)?, number(x, b, letter, k)?);
        let ([p], [q]) = (p.as_slice(), q.as_slice()) else { return Ok(Shaped::No) };
        let (p, q) = (*p, *q);
        let side = (k - from) as usize % 2;
        let y = side as f64 * 0.8 * tick;
        layers[side].extend([
            row.place(&[p, y - tick, 0.0]), row.place(&[p, y + tick, 0.0]), BREAK,
            row.place(&[p, y, 0.0]), row.place(&[q, y, 0.0]), BREAK,
            row.place(&[q, y - tick, 0.0]), row.place(&[q, y + tick, 0.0]), BREAK,
        ]);
        if (texts.len() as i64) < super::SHOWN {
            texts.push(format!("[{}, {}]", short(p), short(q)));
        }
    }
    if to - from + 1 > texts.len() as i64 {
        texts.push("…".into());
    }
    s.note(texts.join(", "));
    s.note(shown(step));
    for (tone, l) in layers.iter().enumerate().filter(|l| !l.1.is_empty()) {
        s.line(Layer::new(Role::Main, l).tone(tone as u8));
    }
    Ok(Shaped::Scene(s))
}

/// 番号つきの名前の定義の行 `ζ_k=(x_{k-1}+x_k)/2`（番号の限られた名前を使うもの）: 値を軸の上（組なら平面）に描く
fn term_row(row: &Row, name: &str, var: &str, body: &Expr) -> Result<Shaped, String> {
    let defs = crate::expand::current_defs();
    let x = &mut Expander::new(&defs, row.params);
    let uses = uses_in(std::slice::from_ref(body), var);
    if uses.is_empty() || uses.iter().any(|u| u.name == name) || row.params.contains_key(var) {
        return Ok(Shaped::No);
    }
    let Some((from, Some(to))) = limits(x, &uses)? else { return Ok(Shaped::No) };
    if to < from {
        return Ok(Shaped::No);
    }
    let mut s = many(row, x, body, var, (from, to))?;
    s.kind = format!("番号つきの値（{} 個）", to - from + 1);
    crate::expand::mark_def_line(name, Some(s.kind.clone()));
    Ok(Shaped::Scene(s))
}

/// 番号ごとの値を順に計算し（時間で区切って続きから）、数は軸の上、組は平面・空間の点にする
fn many(row: &Row, x: &mut Expander, e: &Expr, letter: &str, (from, to): (i64, i64)) -> Result<Scene, String> {
    let total = to - from + 1;
    let mut s = Scene::new(format!("番号で並べた値（{total} 個）"));
    if !row.draw {
        return Ok(s);
    }
    let key = row.key("choice.index");
    let mut values: Vec<Vec<f64>> = match resume(&key) {
        Resumed::Done(v) | Resumed::Paused(v) | Resumed::Continue(Some(v)) => v,
        Resumed::Continue(None) => Vec::new(),
    };
    let job = crate::timing::job();
    while (values.len() as i64) < total {
        values.push(number(x, e, letter, from + values.len() as i64)?);
        if values.len() % 256 == 0 && job.out_of_time() {
            break;
        }
    }
    let done = values.len() as i64 == total;
    if !done {
        note_unfinished(&format!("{letter} = {} まで", from + values.len() as i64 - 1));
    }
    let dots: Vec<P3> = values.iter().map(|v| row.place(v)).collect();
    let text: Vec<String> = values
        .iter()
        .take(super::SHOWN as usize)
        .map(|v| {
            let c: Vec<String> = v.iter().map(|v| plain(short(*v).parse().unwrap_or(*v))).collect();
            if c.len() == 1 { c[0].clone() } else { format!("({})", c.join(", ")) }
        })
        .collect();
    s.note(format!("{}{}", text.join(", "), if total > super::SHOWN { ", …" } else { "" }));
    s.note(format!("番号 {letter} = {from}〜{} を並べています", from + values.len() as i64 - 1));
    s.point(Layer::new(Role::Main, &dots));
    save(&key, values, done);
    Ok(s)
}
