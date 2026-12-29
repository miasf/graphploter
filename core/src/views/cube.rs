//! ブール関数の立方体・ブール微分・影響度・代数標準形・点を選んだ展開（文書 32 `docs/plan-boolean-algebra.md` の BA3）。
//!
//! | 行 | 絵 |
//! |---|---|
//! | $f(x,y,z)=(x\land\lnot y)\lor z$（2 変数から）・$\operatorname{cube}(f)$・$\operatorname{anf}(f)$ | 頂点が 0・1 の組の立方体。値 1 は ●、0 は ○ |
//! | $\frac{\partial f}{\partial x}$・$D_xf$・$f(0,y,z)\oplus f(1,y,z)$・$f(x,y,z)\oplus f(x\oplus1,y,z)$ | その向きの辺のうち、両端で値が違うものを光らせる |
//! | $D_xD_yf$ と、4 つの角の XOR | 角の XOR が 1 の面を塗る（3 階は立体） |
//! | $D_{(1,1,0)}f$・$f(x,y,z)\oplus f(x\oplus1,y\oplus1,z)$ | 向きの両端で値が違う線分 |
//! | $\operatorname{Inf}_x(f)$ | 値と、光る辺（割合が影響度） |
//! | $\frac{\partial f}{\partial x}=\lnot y\land\lnot z$（$f$ の行が無い） | 解 $f$ の 1 つと、解の全体の数 |
//!
//! - **微分の絵は、書き方によらず同じ**: 記号でも、値を入れた 2 つの値の ⊕ でも、[`change`] が同じ「どの向きの差分か」に直す
//! - 式の全体が 0・1 の演算の関数だけを受ける（[`crate::value_logic::is_boolean`]。$f(x,y)=xy$ は今までの曲面のまま。文書 32 の D3）
//! - ⚙: `cubelit`（光らせる向き。変数の番号か `all`）・`cubesens`（感度を大きさで）・`cubeplay`（点を選んだ展開）・`cubeat`（選んだ頂点の番号）・
//!   `cubeto`（反転する変数の番号の並び `mask`）・`cubeform`（`table` なら色の表）・`cubeh`（解の番号）
//! - 計算の芯は `fieldnum::cube`、真理値の表は [`crate::value_logic::table`]、絵は [`draw`]

mod change;
mod draw;

use fieldnum::cube as core;

use super::{Claim, Known, Row, Shaped};
use crate::diff::{add, mul, sub};
use crate::expand::{arg_name, balanced, screen_name, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Rel};
use crate::scene::{Act, Action};
use crate::value_logic::{is_boolean, table, table::Table, uses};

/// 形で見つける行
pub fn shape(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    // 値の演算（と、その微分）が、この行かほかの行にあるときだけ
    let own = ["@b", "@diff(", "@ddir(", "@dirv(", "D_(", "{Inf}", "{anf}", "{maj}"].iter().any(|t| s.contains(t));
    if !own && !(s.contains('(') && crate::expand::current_defs().views.lines().iter().any(|l| l.contains("@b") || l.contains("{anf}") || l.contains("{maj}"))) {
        return Ok(Shaped::No);
    }
    let Ok(chains) = crate::parser::parse_system_with(s, &crate::expand::names()) else { return Ok(Shaped::No) };
    let [chain] = chains.as_slice() else { return Ok(Shaped::No) };
    match (chain.rels.as_slice(), chain.exprs.as_slice()) {
        ([], [Expr::Op { op, args }]) if op == "Inf" => influence_row(row, args),
        ([], [Expr::Op { op, args }]) if op == "anf" => match args.as_slice() {
            [f] => normal_form(row, f),
            _ => Ok(Shaped::No),
        },
        ([], [e]) => value_row(row, e, false),
        ([Rel::Eq], [l, r]) => {
            if let Some(shaped) = solutions(row, l, r)? {
                return Ok(shaped);
            }
            match l {
                Expr::Var(v) if *v == "z" => value_row(row, r, true),
                Expr::Apply { name, primes: 0, args } => definition(row, name, args, r),
                _ => Ok(Shaped::No),
            }
        }
        _ => Ok(Shaped::No),
    }
}

/// ほかの行から名前で使われる行
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}

/// 名前か式の、0・1 の関数の表。x, y, z, … の式 $x\land y$ なら、座標の関数（いちばん後ろの座標までの全部の変数）
fn function(x: &mut Expander, e: &Expr) -> Result<Table, String> {
    let (name, vars, body) = function_body(x, e)?;
    table::tabulate(&name, vars, &body, x.params)
}

/// [`function`] の、画面に出す名前・変数・引数を `#0, #1, …` にした本体（4 つの展開の図も使う）
pub(super) fn function_body(x: &mut Expander, e: &Expr) -> Result<(String, Vec<String>, Expr), String> {
    if matches!(e, Expr::Var(_)) {
        return table::body_of(x, e);
    }
    match x.val(e)? {
        Val::S(body) if !matches!(body, Expr::Tuple(_)) => {
            let mut vars = Vec::new();
            body.collect_vars(&mut vars);
            vars.retain(|v| !x.params.contains_key(v));
            let last = vars.iter().map(|v| crate::equation::coord_index(v)).collect::<Option<Vec<_>>>().and_then(|k| k.into_iter().max());
            let Some(last) = last else {
                return Err("0・1 の関数の名前か、x, y, z の式を入れてください（例: f(x, y) = x ∧ y の f）".into());
            };
            // D_y f のように、書いた変数が消えても、f の変数の数のまま
            let n = change::arity(x, e).unwrap_or(0).max(last + 1);
            let vars: Vec<String> = (0..n).map(crate::equation::coord_name).collect();
            let body = in_arguments(&vars, &body);
            Ok(("この式".into(), vars, body))
        }
        _ => table::body_of(x, e),
    }
}

/// 変数 `vars` の式の表
fn over(name: &str, vars: Vec<String>, body: &Expr, params: &crate::eval::Params) -> Result<Table, String> {
    let body = in_arguments(&vars, body);
    table::tabulate(name, vars, &body, params)
}

/// 変数 `vars` を、引数 `#0, #1, …` に
fn in_arguments(vars: &[String], body: &Expr) -> Expr {
    body.substitute(&|v| vars.iter().position(|c| c == v).map(|k| Expr::Var(arg_name(k))))
}

/// 代数標準形の文 `x ⊕ z ⊕ xy`（決定図の札も使う）
pub(crate) fn polynomial(t: &Table) -> String {
    draw::polynomial(t)
}

/// 0・1 でない引数なら値なし、0・1 なら 1（引数ごとの 1 ∨ a の積）
fn only_bits(args: &[Expr]) -> Expr {
    if args.is_empty() {
        return Expr::Num(1.0);
    }
    balanced(args.iter().map(|a| Expr::Call(Func::BOr, vec![Expr::Num(1.0), a.clone()])).collect(), BinOp::Mul)
}

/// 分数 `count` / 2ⁿ
fn share(count: usize, n: usize) -> Expr {
    Expr::Bin(BinOp::Div, Box::new(Expr::Num(count as f64)), Box::new(Expr::Num((1u64 << n) as f64)))
}

/// 約分した分数の文
fn share_text(count: usize, n: usize) -> String {
    let cut = if count == 0 { n } else { (count.trailing_zeros() as usize).min(n) };
    match 1u64 << (n - cut) {
        1 => (count >> cut).to_string(),
        d => format!("{}/{d}", count >> cut),
    }
}

fn name_of(e: &Expr) -> String {
    if let Expr::Var(n) = e { screen_name(n) } else { "f".into() }
}

/// 変数の番号（`x` は名前、`1` は 1 番目）。名前がどの変数でもなければ、番号の文字（Σ_i の i・スライダー）として None
fn variable(t: &Table, f: &Expr, sub: &Expr) -> Result<Option<usize>, String> {
    let known = || t.vars.iter().map(|v| screen_name(v)).collect::<Vec<_>>().join(", ");
    match sub {
        Expr::Var(v) => match t.vars.iter().position(|a| a == v) {
            Some(k) => Ok(Some(k)),
            None if crate::equation::coord_index(v).is_some() => Err(format!("{} の変数は {} です（{} はありません）", name_of(f), known(), screen_name(v))),
            None => Ok(None),
        },
        Expr::Num(k) if k.fract() == 0.0 && *k >= 1.0 && *k <= t.n() as f64 => Ok(Some(*k as usize - 1)),
        Expr::Num(k) => Err(format!("Inf の添字は、{} の変数 {} か、1 から {} までの番号です（{} が入っています）", name_of(f), known(), t.n(), crate::equation::format_number(*k))),
        _ => Ok(None),
    }
}

/// 式の中の `{Inf}(x,f)`: 変数 x を反転すると値が変わる割合 $2^{-n}\#\{v\mid f(v)\ne f(v\oplus e_x)\}$。`{Inf}(f)` は全部の変数の合計
pub(crate) fn influence(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let (sub_, f) = match args {
        [f] => (None, f),
        [s, f] => (Some(s), f),
        _ => return Err("影響度は Inf_x(f) のように、変数を添字に、0・1 の関数を括弧の中に書いてください".into()),
    };
    let t = function(x, f)?;
    let n = t.n();
    let count = |k: usize| core::changes(n, &t.values, k);
    let Some(s) = sub_ else { return Ok(Val::S(share((0..n).map(count).sum(), n))) };
    if let Some(k) = variable(&t, f, s)? {
        return Ok(Val::S(share(count(k), n)));
    }
    // 番号が文字（Σ_{i=1}^{n} Inf_i(f)）: Σ_k [i = k] Inf_k。どの番号でもなければ 0/0 で値なし
    let i = x.scalar(s)?;
    if let Some(k) = variable(&t, f, &i).ok().flatten().filter(|_| matches!(i, Expr::Num(_))) {
        return Ok(Val::S(share(count(k), n)));
    }
    let hit = |k: usize| sub(Expr::Num(1.0), Expr::Call(Func::Sign, vec![Expr::Call(Func::Abs, vec![sub(i.clone(), Expr::Num(k as f64 + 1.0))])]));
    let (mut top, mut one) = (Expr::Num(0.0), Expr::Num(0.0));
    for k in 0..n {
        top = add(top, mul(hit(k), share(count(k), n)));
        one = add(one, hit(k));
    }
    Ok(Val::S(Expr::Bin(BinOp::Div, Box::new(top), Box::new(one))))
}

/// 式の中の `{anf}(f)`: 代数標準形 $\bigoplus_S a_S\prod_{i\in S}x_i$ の関数（$a_S=\bigoplus_{b\subseteq S}f(b)$）
pub(crate) fn anf(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [f] = args else { return Err("anf(f) の f は、0・1 の関数 1 つです".into()) };
    let t = function(x, f)?;
    let vars: Vec<Expr> = (0..t.n()).map(|k| Expr::Var(arg_name(k))).collect();
    let terms = core::monomials(t.n(), &core::anf(&t.values));
    // 10 変数なら 1,023 項になる。1 列につなぐと、式をたどる再帰が深すぎてスタックがあふれる（ブラウザでは 1 MB）
    let product = |m: &Vec<usize>| if m.is_empty() { Expr::Num(1.0) } else { balanced(m.iter().map(|k| vars[*k].clone()).collect(), BinOp::Mul) };
    let sum = balanced(terms.iter().map(product).collect(), BinOp::Add);
    let body = Expr::Call(Func::BAnd, vec![Expr::Call(Func::Mod, vec![sum, Expr::Num(2.0)]), only_bits(&vars)]);
    Ok(Val::Fn { arity: t.n(), body })
}

/// 式の中の `{maj}(a,b,…)`: 1 の個数が半分より多ければ 1。引数はいくつでも、組 1 つでもよい
pub(crate) fn maj(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let mut bits = Vec::new();
    for a in args {
        match x.val(a)? {
            Val::S(Expr::Tuple(v) | Expr::List(v, _)) => bits.extend(v),
            Val::S(e) => bits.push(e),
            Val::Fn { .. } => return Err("maj(x, y, z) の引数は、0・1 の値です（関数なら f(x) のように引数を書いてください）".into()),
        }
    }
    if bits.is_empty() {
        return Err("maj(x, y, z) のように、0・1 の値を並べてください".into());
    }
    crate::value_logic::explain(&bits, x.params);
    if bits.len() % 2 == 0 {
        crate::expand::add_note("maj の引数が偶数個なので、1 と 0 が同じ数のときは 0");
    }
    let n = bits.len() as f64;
    // (1 + sign(2Σ − n − 1/2))/2
    let twice = mul(Expr::Num(2.0), balanced(bits.clone(), BinOp::Add));
    let side = Expr::Call(Func::Sign, vec![sub(twice, Expr::Num(n + 0.5))]);
    let value = Expr::Bin(BinOp::Div, Box::new(add(Expr::Num(1.0), side)), Box::new(Expr::Num(2.0)));
    Ok(Val::S(Expr::Call(Func::BAnd, vec![value, only_bits(&bits)])))
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// `{cube}(f)` の行
pub fn cube(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let [arg] = args.as_slice() else { return Err("cube(f) の f は、0・1 の関数 1 つです".into()) };
    let e = crate::parser::parse_with(&arg.text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let defs = crate::expand::current_defs();
    let t = function(&mut Expander::new(&defs, row.params), &e)?;
    Ok(Shaped::Scene(draw::Picture { row, name: name_of(&e), t: &t, change: None }.function()))
}

/// 定義の行 `f(x,y,z)=…`
fn definition(row: &Row, name: &str, args: &[Expr], right: &Expr) -> Result<Shaped, String> {
    let vars: Option<Vec<String>> = args.iter().map(|a| if let Expr::Var(v) = a { Some(v.clone()) } else { None }).collect();
    let Some(vars) = vars.filter(|v| v.len() >= 2) else { return Ok(Shaped::No) };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let own = Expr::Var(name.into());
    // この行が定義そのものか（f(x,y)=g(x,y) が方程式なら、今までの道）
    if !matches!(defs.get(name), Some(crate::expand::Def::Function { args, .. }) if *args == vars) || !matches!(x.val(&own), Ok(Val::Fn { body, .. }) if is_boolean(&body)) {
        return Ok(Shaped::No);
    }
    // 0・1 でない値が混ざる関数（スライダーが 0.5 など）は、今までの道が案内する
    let Ok(t) = table::of(&mut x, &own) else { return Ok(Shaped::No) };
    let change = change::find(&mut x, right, &t.vars);
    let picture = draw::Picture { row, name: screen_name(name), t: &t, change: change.as_ref() };
    let scene = if change.is_some() { picture.change() } else { picture.function() };
    crate::expand::mark_def_line(name, Some(scene.kind.clone()));
    crate::expand::note_used(name);
    Ok(Shaped::Scene(scene))
}

/// 値の行 `∂f/∂x`・`z = f(0,y) ⊕ f(1,y)`・`x ∧ y ∨ z`
fn value_row(row: &Row, e: &Expr, height: bool) -> Result<Shaped, String> {
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let Ok(value) = x.val(e) else { return Ok(Shaped::No) };
    // 値の決まった f(1,0,0)・f(0,1)⊕f(1,1) は、数の行。座標の消えた微分（∂f/∂x がいつも 1）は、立方体のまま
    let whole = matches!(e, Expr::Binder { .. } | Expr::Op { .. });
    let (body, n) = match value {
        Val::S(body) if uses(&body) => {
            let mut vars = Vec::new();
            body.collect_vars(&mut vars);
            vars.retain(|v| !row.params.contains_key(v));
            if vars.is_empty() && !whole {
                return Ok(Shaped::No);
            }
            let Some(last) = vars.iter().map(|v| crate::equation::coord_index(v).map(|k| k + 1)).collect::<Option<Vec<_>>>() else {
                return if height { Ok(Shaped::No) } else { named_change(row, &mut x, e, &body, &vars) };
            };
            (body, last.into_iter().max().unwrap_or(0).max(change::arity(&mut x, e).unwrap_or(0)))
        }
        _ => return Ok(Shaped::No),
    };
    let vars: Vec<String> = (0..n).map(crate::equation::coord_name).collect();
    let change = change::find(&mut x, e, &vars);
    // 2 変数の値の行は、微分だけを受ける（ほかは今までの点の図）。3 変数からは、高さにできる座標が残っていない
    if n < 2 || height && n > 2 || n == 2 && change.is_none() || !is_boolean(&body) {
        return Ok(Shaped::No);
    }
    let Ok(t) = over("この式", vars, &body, row.params) else { return Ok(Shaped::No) };
    let picture = draw::Picture { row, name: "この式".into(), t: &t, change: change.as_ref() };
    Ok(Shaped::Scene(if change.is_some() { picture.change() } else { picture.function() }))
}

/// 引数が座標でない関数 $f(p,q)$ の、微分だけの行 $\frac{\partial f}{\partial p}$: 引数を成分の順に並べた立方体（$g(p,q)=\frac{\partial f}{\partial p}$ と同じ絵）
fn named_change(row: &Row, x: &mut Expander, e: &Expr, body: &Expr, vars: &[String]) -> Result<Shaped, String> {
    let mut f = e;
    while let Expr::Binder { op, body, .. } = f {
        if op != "diff" {
            return Ok(Shaped::No);
        }
        f = body;
    }
    if let Expr::Op { op, args } = f {
        f = args.get(1).filter(|_| matches!(op.as_str(), "ddir" | "dirv")).unwrap_or(f);
    }
    if std::ptr::eq(f, e) {
        return Ok(Shaped::No);
    }
    let args = match f {
        Expr::Var(name) => match x.defs.get(name) {
            Some(crate::expand::Def::Function { args, .. }) => args.clone(),
            _ => return Ok(Shaped::No),
        },
        // 引数の名前を並べた f(p,q)
        Expr::Apply { primes: 0, args, .. } => {
            let names: Vec<String> = args.iter().filter_map(|a| if let Expr::Var(v) = a { Some(v.clone()) } else { None }).collect();
            if names.len() != args.len() || names.iter().enumerate().any(|(k, n)| names[..k].contains(n)) {
                return Ok(Shaped::No);
            }
            names
        }
        _ => return Ok(Shaped::No),
    };
    if args.len() < 2 || !vars.iter().all(|v| args.contains(v)) || !is_boolean(body) {
        return Ok(Shaped::No);
    }
    let Some(change) = change::find(x, e, &args) else { return Ok(Shaped::No) };
    let Ok(t) = over("この式", args, body, row.params) else { return Ok(Shaped::No) };
    Ok(Shaped::Scene(draw::Picture { row, name: "この式".into(), t: &t, change: Some(&change) }.change()))
}

/// `Inf_x(f)` だけの行: 値の図の代わりに、光る辺の立方体
fn influence_row(row: &Row, args: &[Expr]) -> Result<Shaped, String> {
    let Some(f) = args.last() else { return Ok(Shaped::No) };
    let defs = crate::expand::current_defs();
    // 誤りは、値を求める道が言う
    let Ok(t) = function(&mut Expander::new(&defs, row.params), f) else { return Ok(Shaped::No) };
    let lit = match args {
        [s, _] => match variable(&t, f, s) {
            Ok(Some(k)) => draw::Lit::One(k),
            Ok(None) if matches!(s, Expr::Var(v) if !row.params.contains_key(v) && defs.get(v).is_none()) => {
                let known = t.vars.iter().map(|v| screen_name(v)).collect::<Vec<_>>().join(", ");
                return Err(format!("Inf の添字は、{} の変数 {known} か、番号にしてください", name_of(f)));
            }
            _ => return Ok(Shaped::No),
        },
        _ => draw::Lit::All,
    };
    let mut scene = draw::Picture { row, name: name_of(f), t: &t, change: None }.lit(lit);
    scene.value_only = true;
    let n = t.n();
    let count = |k: usize| core::changes(n, &t.values, k) / 2;
    scene.notes = vec![match lit {
        draw::Lit::One(k) => format!("光る辺は、{} を反転すると値が変わる {} 本（この向きの辺は {} 本）。その割合が影響度", screen_name(&t.vars[k]), count(k), 1usize << (n - 1)),
        _ => format!("光る辺は、値が変わる {} 本（1 つの向きの辺は {} 本）。向きごとの割合の合計", (0..n).map(count).sum::<usize>(), 1usize << (n - 1)),
    }];
    Ok(Shaped::Over(scene))
}

/// `anf(f)` だけの行
fn normal_form(row: &Row, f: &Expr) -> Result<Shaped, String> {
    let defs = crate::expand::current_defs();
    let t = function(&mut Expander::new(&defs, row.params), f)?;
    let mut scene = draw::Picture { row, name: name_of(f), t: &t, change: None }.function();
    scene.kind = format!("代数標準形 {}", draw::polynomial(&t));
    scene.notes.retain(|n| !n.starts_with("代数標準形"));
    Ok(Shaped::Scene(scene))
}

/// 逆: `∂f/∂x = g` の f（f の行が無いとき）。g が x によらなければ、解の全体は $x\land g\oplus h$（h は x によらない関数）
fn solutions(row: &Row, left: &Expr, right: &Expr) -> Result<Option<Shaped>, String> {
    // ∂f/∂x か、読み替えていない D_(x) f
    let (var, body) = match left {
        Expr::Binder { op, var, args, body } if op == "diff" && args.is_empty() => (var, &**body),
        Expr::Bin(BinOp::Mul, d, body) => match &**d {
            Expr::Index { name, index } if name == "D" => match &**index {
                Expr::Var(v) => (v, &**body),
                _ => return Ok(None),
            },
            _ => return Ok(None),
        },
        _ => return Ok(None),
    };
    let Expr::Var(f) = body else { return Ok(None) };
    let defs = crate::expand::current_defs();
    let Some(k) = crate::equation::coord_index(var) else { return Ok(None) };
    if defs.get(f).is_some() || row.params.contains_key(f) || crate::equation::coord_index(f).is_some() {
        return Ok(None);
    }
    let mut x = Expander::new(&defs, row.params);
    let Ok(Val::S(g)) = x.val(right) else { return Ok(None) };
    if !is_boolean(&g) {
        return Ok(None);
    }
    let mut vars = Vec::new();
    g.collect_vars(&mut vars);
    vars.retain(|v| !row.params.contains_key(v));
    let Some(used) = vars.iter().map(|v| crate::equation::coord_index(v)).collect::<Option<Vec<_>>>() else { return Ok(None) };
    let n = used.into_iter().max().unwrap_or(0).max(k).max(1) + 1;
    let t = over("右辺", (0..n).map(crate::equation::coord_name).collect(), &g, row.params)?;
    let name = screen_name(f);
    let solved = match core::antiderivative(n, &t.values, k) {
        Ok(f) => f,
        Err(at) => {
            let picture = draw::Picture { row, name, t: &t, change: None };
            return Ok(Some(Shaped::Scene(picture.unsolvable(k, at))));
        }
    };
    // 解の番号 h: x によらない関数の真理値の並び（ほかの変数の組の番号のビット）
    let b = core::bit(n, k);
    let rest: Vec<usize> = (0..t.values.len()).filter(|c| c & b == 0).collect();
    let all = 2f64.powi(rest.len() as i32);
    let number = row.settings.number("cubeh", 0.0).max(0.0).round() % all;
    let h: Vec<bool> = {
        let mut left = number;
        rest.iter()
            .map(|_| {
                let one = left % 2.0 == 1.0;
                left = (left / 2.0).floor();
                one
            })
            .collect()
    };
    let value = |c: usize| rest.binary_search(&(c & !b)).is_ok_and(|i| h[i]);
    let one = Table { vars: t.vars.clone(), values: solved.iter().enumerate().map(|(c, v)| v ^ value(c)).collect() };
    let mut scene = draw::Picture { row, name: name.clone(), t: &one, change: None }.lit(draw::Lit::One(k));
    let count = if rest.len() <= 32 { crate::timing::count_text(all) } else { format!("2^{}", rest.len()) };
    let others = t.vars.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, v)| screen_name(v)).collect::<Vec<_>>().join(", ");
    let x_ = screen_name(&t.vars[k]);
    scene.kind = format!("解 {name} は {count} 個。その 1 つ {}", draw::polynomial(&one));
    scene.notes = vec![format!("解の全体は {name} = ({x_} ∧ 右辺) ⊕ h({others})。h は {others} のどんな 0・1 の関数でもよい（⚙ で選ぶ）")];
    scene.actions.insert(0, Action {
        label: format!("この {name} を行にする"),
        what: Act::AddRows(vec![format!("{}\\left({}\\right)={}", crate::ellipsis::tex_of(&Expr::Var(f.clone())), t.vars.join(","), draw::polynomial_latex(&one))]),
    });
    Ok(Some(Shaped::Scene(scene)))
}
