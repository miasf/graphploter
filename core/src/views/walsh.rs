//! ブール関数のスペクトル・雑音安定性・多重線形の拡張（文書 32 `docs/plan-boolean-algebra.md` の BA4）。
//!
//! | 書き方 | 値 |
//! |---|---|
//! | `{walsh}(f)` | 変数の選び方 $S \in \{0,1\}^n$ に係数 $\hat f(S) = 2^{-n}\sum_x(-1)^{f(x)+S\cdot x}$ を返す関数。行がそれだけなら棒の図（[`draw`]） |
//! | `{mle}(f)` | 変数ごとに 1 次の、実数への拡張 $\sum_b f(b)\prod_i x_i^{b_i}(1-x_i)^{1-b_i}$。行がそれだけなら $[0,1]^2$ の曲面と角の点 |
//! | `{Stab}_ρ(f)` | 雑音安定性 $\sum_S\rho^{\lvert S\rvert}\hat f(S)^2$。添字が無ければ ρ の関数。行がそれだけなら $-1\le\rho\le1$ の曲線 |
//!
//! - f は関数の名前か、値の演算の式 `x∧y`。0・1 でない値を取れば誤り（`value_logic::table`）
//! - `walsh(f)`・`mle(f)`・`Stab(f)` の値は関数（[`Val::Fn`]）。`z=mle(f)`・`2mle(f)+1` のように数の要る所では座標に当てはめ
//!   （`Expander::at_coordinates`）、`g(x,y)=mle(f)` では左辺の引数に当てはめる
//! - 式の $\land$ を積に置き換えて拡張を作ることはしない（$x\land x$ が $x^2$ になる。文書の 2.4）
//!
//! | ⚙ の鍵 | 中身 |
//! |---|---|
//! | `wpick` | 立方体に重ねる模様 $(-1)^{S\cdot x}$ の棒の番号（左から 0, 1, …。棒をたたくと入る） |
//! | `wsum` | 下に、足した分と $(-1)^f$ を並べるか（既定は入） |
//! | `mat2`・`mat3`, … | `mle(f)` の曲面の、3 番目・4 番目の変数の値（既定は 1/2） |

pub(super) mod draw;

use super::{Claim, Known, Row, Shaped};
use crate::diff::{add, mul, sub};
use crate::equation::format_number;
use crate::expand::{arg_name, screen_name, Expander, Val};
use crate::parser::{BinOp, Expr};
use crate::scene::{Act, Action, Layer, Role, Scene, SurfaceView, BREAK};
use crate::value_logic::table::{self, Table};

/// 値が関数になる命令（後ろの括弧は引数。`anf` は BA3）
pub(crate) const FUNCTIONS: &[&str] = &["walsh", "mle", "Stab", "anf"];

/// 式の中に、値が関数になる命令があるか
pub(crate) fn gives_function(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        if matches!(e, Expr::Op { op, .. } if FUNCTIONS.contains(&op.as_str())) {
            found.set(true);
        }
        found.get().then_some(Expr::Num(0.0))
    });
    found.get()
}

/// 形で見つける行: `mle(f)`・`Stab(f)` だけの行（曲面・曲線にして、見方を足す）と、`walsh(f)` に付けた名前だけの行
pub fn shape(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if text.starts_with('{') {
        let Some(h) = super::head(text) else { return Ok(Shaped::No) };
        let mine = crate::expand::current_defs().get(&h.name).is_some() || row.params.contains_key(&h.name);
        return match (h.name.as_str(), h.args.as_deref()) {
            ("mle", Some([f])) if !mine => extension(row, &f.text),
            ("Stab", Some([f])) if !mine => stable(row, &f.text),
            _ => Ok(Shaped::No),
        };
    }
    // W = walsh(f) の行と、その名前だけの行 W
    let inner = match text.split_once('=') {
        Some((name, right)) if is_name(name) => walsh_of(right.trim()),
        None if is_name(text) => match crate::expand::current_defs().get(&super::unwritten(text)) {
            Some(crate::expand::Def::Value(Expr::Op { op, args })) if op == "walsh" && args.len() == 1 => {
                crate::expand::note_used(&super::unwritten(text));
                return spectrum(row, &args[0]);
            }
            _ => None,
        },
        _ => None,
    };
    match inner {
        Some(f) if !row.params.contains_key("walsh") => spectrum(row, &read(&f)?),
        _ => Ok(Shaped::No),
    }
}

fn is_name(text: &str) -> bool {
    let t = text.trim();
    !t.is_empty() && t.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}'))
}

/// `{walsh}(f)` の f の文
fn walsh_of(text: &str) -> Option<String> {
    let h = super::head(text).filter(|h| h.name == "walsh")?;
    match h.args.as_deref() {
        Some([f]) => Some(f.text.clone()),
        _ => None,
    }
}

fn read(text: &str) -> Result<Expr, String> {
    crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())
}

/// ほかの行から名前で使われる行（`W = walsh(f)` は、ふつうの定義の行のまま使える）
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}

/// `{walsh}(…)` の行
pub fn walsh(row: &Row) -> Result<Shaped, String> {
    match row.args().as_slice() {
        [f] => spectrum(row, &read(&f.text)?),
        _ => Err("walsh(f) の f は、0・1 の関数の名前 1 つです".into()),
    }
}

fn table_of(row: &Row, f: &Expr) -> Result<Table, String> {
    let defs = crate::expand::current_defs();
    table::of(&mut Expander::new(&defs, row.params), f)
}

fn spectrum(row: &Row, f: &Expr) -> Result<Shaped, String> {
    let t = table_of(row, f)?;
    draw::spectrum(row, &t, &f_name(f)).map(Shaped::Scene)
}

/// 文の中での f の呼び名
fn f_name(f: &Expr) -> String {
    if let Expr::Var(n) = f { screen_name(n) } else { "f".into() }
}

// ---------------------------------------------------------------------------
// 式の中の値
// ---------------------------------------------------------------------------

fn one<'a>(args: &'a [Expr], name: &str) -> Result<&'a Expr, String> {
    match args {
        [f] => Ok(f),
        _ => Err(format!("{name}(f) の f は、0・1 の関数の名前 1 つです")),
    }
}

/// 式の中の `{walsh}(f)`: 変数の選び方 $S \in \{0,1\}^n$ に係数を返す関数。$\operatorname{walsh}(f)(0,0,1)$ は、3 番目の変数だけの係数。
/// 0・1 でない引数では値なし
pub(crate) fn value(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let table = table::of(x, one(args, "walsh")?)?;
    let c = fieldnum::walsh::coefficients(&table.values);
    let s = |k: usize| Expr::Var(arg_name(k));
    let bits = (1..table.n()).fold(s(0), |e, k| Expr::Call(crate::functions::Func::BXor, vec![e, s(k)]));
    // 1 ∨ (s₁ ⊕ s₂ ⊕ …) は、引数が 0・1 ならいつも 1、ほかは値なし
    let only_bits = Expr::Call(crate::functions::Func::BOr, vec![Expr::Num(1.0), bits]);
    Ok(Val::Fn { arity: table.n(), body: Expr::Bin(BinOp::Mul, Box::new(through(&c, 0)), Box::new(only_bits)) })
}

/// 分母が 2 のべきの数 3/4 を、分数の式で（厳密値の道が小数と読まないように）
fn dyadic(v: f64) -> Expr {
    let mut q = 1.0;
    while (v * q).fract() != 0.0 {
        q *= 2.0;
    }
    if q == 1.0 { Expr::Num(v) } else { Expr::Bin(BinOp::Div, Box::new(Expr::Num(v * q)), Box::new(Expr::Num(q))) }
}

/// $\{0,1\}^n$ の点の値 `values` を通り、引数 `#k`, `#k+1`, … のそれぞれに 1 次の式: a + #k (b − a) の入れ子（係数は多重線形の拡張のもの）
fn through(values: &[f64], k: usize) -> Expr {
    if let [v] = values {
        return dyadic(*v);
    }
    let (a, b) = values.split_at(values.len() / 2);
    let slope: Vec<f64> = a.iter().zip(b).map(|(a, b)| b - a).collect();
    let low = through(a, k + 1);
    if slope.iter().all(|v| *v == 0.0) {
        return low;
    }
    add(low, mul(Expr::Var(arg_name(k)), through(&slope, k + 1)))
}

/// スライダーを含む f の拡張を、f(b) の式のまま持つ大きさの上限（これより大きければ、今の値の数にする）
const HELD: usize = 4000;

/// 式の中の `{mle}(f)`: 多重線形の拡張。関数の名前なら関数、式 `x∧y` ならその変数の式
pub(crate) fn mle(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let f = one(args, "mle")?;
    let table = table::of(x, f)?;
    let (body, own) = match x.val(f)? {
        Val::Fn { body, .. } => (body, false),
        Val::S(e) => (table::of_expression(&e, x.params).map_or(e, |(_, b)| b), true),
    };
    let numbers = || through(&table.values.iter().map(|v| f64::from(u8::from(*v))).collect::<Vec<_>>(), 0);
    let mut used = Vec::new();
    body.collect_vars(&mut used);
    // f の中のスライダーは式に残す（動かしても式の形が変わらず、GLSL を組み直さない）
    let out = if used.iter().any(|v| x.params.contains_key(v)) && body.node_count() << table.n() <= HELD { held(&body, &mut Vec::new(), table.n()) } else { numbers() };
    Ok(if own {
        Val::S(crate::expand::apply_body(&out, &table.vars.iter().map(|v| Expr::Var(v.clone())).collect::<Vec<_>>()))
    } else {
        Val::Fn { arity: table.n(), body: out }
    })
}

/// (1 − #k)·(#k を 0 にしたもの) + #k·(1 にしたもの)
fn held(body: &Expr, bits: &mut Vec<Expr>, n: usize) -> Expr {
    let k = bits.len();
    if k == n {
        return crate::expand::apply_body(body, bits);
    }
    let mut side = |v: f64| {
        bits.push(Expr::Num(v));
        let e = held(body, bits, n);
        bits.pop();
        e
    };
    let (low, high) = (side(0.0), side(1.0));
    let t = Expr::Var(arg_name(k));
    add(mul(sub(Expr::Num(1.0), t.clone()), low), mul(t, high))
}

/// 式の中の `{Stab}(…)`: 雑音安定性 $\sum_S \rho^{|S|} \hat f(S)^2$。添字 ρ があれば数、無ければ ρ の関数
pub(crate) fn stability(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let (rho, f) = match args {
        [f] => (None, f),
        [rho, f] => (Some(x.scalar(rho)?), f),
        _ => return Err("Stab の書き方は Stab_ρ(f) です（f は 0・1 の関数の名前、ρ は添字に）".into()),
    };
    let w = fieldnum::walsh::weights(&fieldnum::walsh::coefficients(&table::of(x, f)?.values));
    let at = rho.clone().unwrap_or_else(|| Expr::Var(arg_name(0)));
    // W₀ + ρ(W₁ + ρ(W₂ + …))
    let sum = w.iter().rev().fold(Expr::Num(0.0), |e, w| add(dyadic(*w), mul(at.clone(), e)));
    Ok(match rho {
        Some(_) => Val::S(sum),
        None => Val::Fn { arity: 1, body: sum },
    })
}

// ---------------------------------------------------------------------------
// mle(f)・Stab(f) だけの行
// ---------------------------------------------------------------------------

/// `mle(f)` の行: 確率として読める範囲 $[0,1]^n$ の曲線・曲面と、角の点
fn extension(row: &Row, text: &str) -> Result<Shaped, String> {
    let f = read(text)?;
    let t = table_of(row, &f)?;
    let n = t.n();
    let name = f_name(&f);
    let named = matches!(f, Expr::Var(_));
    let vars: Vec<String> = t.vars.iter().map(|v| screen_name(v)).collect();
    if !named && n > 2 {
        return Err(format!("変数が {n} 個の式は、{} の行にしてから mle(f) と書いてください", "f(x, y, z) = …"));
    }
    if !named && t.vars.iter().zip(["x", "y"]).any(|(v, c)| v != c) {
        return Err("式の変数は x, y にしてください（ほかの文字なら、f(p, q) = … の行にしてから mle(f) と書く）".into());
    }
    let others: Vec<f64> = (2..n).map(|k| row.settings.number(&format!("mat{k}"), 0.5).clamp(0.0, 1.0)).collect();
    let more: String = others.iter().map(|v| format!(",{v}")).collect();
    let source = match (n, named) {
        (1, true) => format!("y= {{mle}}({text})(x),0<=x<=1"),
        (1, false) => format!("y= {{mle}}({text}),0<=x<=1"),
        (_, true) => format!("z= {{mle}}({text})(x,y{more}),0<=x<=1,0<=y<=1"),
        (_, false) => format!("z= {{mle}}({text}),0<=x<=1,0<=y<=1"),
    };
    let mut s = Scene::new("");
    let a = fieldnum::walsh::multilinear(&t.values);
    if let Some(p) = polynomial(&a, &vars) {
        s.note(format!("{name} の、0・1 の点の値を通り、変数ごとに 1 次の拡張: {p}"));
    }
    s.note(format!("{} が独立に、それぞれの値の確率で 1 になるとき、{name} = 1 になる確率", vars.join(", ")));
    if n > 2 {
        let fixed: Vec<String> = vars[2..].iter().zip(&others).map(|(v, c)| format!("{v} = {}", format_number(*c))).collect();
        s.note(format!("{} の切り口（⚙ で動かせます）", fixed.join("、")));
        // ⚙ の項目に渡す、切り口の変数の名前と値
        s.surface = Some(SurfaceView { names: vars[2..].to_vec(), ranges: vec![(0.0, 1.0); n - 2], at: others.clone(), ..Default::default() });
    }
    if row.draw {
        corners(row, &mut s, &t, &others);
        fit(row, &mut s, if n > 1 && !row.flat { [0.5, 0.5, 0.5] } else { [0.5, 0.5, 0.0] }, 0.8);
    }
    Ok(Shaped::Recast(source, s))
}

/// 角の点と、床から角への線。値は ● が 1、○ が 0、間の値（切り口）は印の色
fn corners(row: &Row, s: &mut Scene, t: &Table, others: &[f64]) {
    let n = t.n();
    let sides = n.min(2);
    // 残りの変数で平均した、角の値
    let rest = n - sides;
    let height = |corner: usize| -> f64 {
        (0..1usize << rest)
            .filter(|r| t.values[corner << rest | r])
            .map(|r| others.iter().enumerate().map(|(k, p)| if r & fieldnum::cube::bit(rest, k) != 0 { *p } else { 1.0 - p }).product::<f64>())
            .sum()
    };
    let mut groups = [(Role::Closed, Vec::new(), Vec::new()), (Role::Open, Vec::new(), Vec::new()), (Role::Result, Vec::new(), Vec::new())];
    let mut stems = Vec::new();
    for corner in 0..1usize << sides {
        let h = height(corner);
        let bits: Vec<f64> = (0..sides).map(|k| f64::from(u8::from(corner & fieldnum::cube::bit(sides, k) != 0))).collect();
        let (top, foot) = match bits.as_slice() {
            [x] => ([*x, h, 0.0], [*x, 0.0, 0.0]),
            [x, y] => ([*x, *y, h], [*x, *y, 0.0]),
            _ => return,
        };
        let g = &mut groups[if h == 1.0 { 0 } else if h == 0.0 { 1 } else { 2 }];
        g.1.push(row.place(&top));
        g.2.push(format!("({}): {}", bits.iter().map(|b| format_number(*b)).collect::<Vec<_>>().join(", "), format_number(h)));
        stems.extend([row.place(&foot), row.place(&top), BREAK]);
    }
    if sides == 2 && !row.flat {
        // 床の正方形
        stems.extend([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]].map(|p| row.place(&[p[0], p[1], 0.0])));
        s.line(Layer::new(Role::Aux, &stems));
    }
    for (role, points, tags) in groups.into_iter().filter(|g| !g.1.is_empty()) {
        s.point(Layer { pieces: (0..points.len() as u32).collect(), tags, ..Layer::new(role, &points) });
    }
}

/// 整数の係数の多項式の文「x + y − xy」。長すぎれば None
fn polynomial(a: &[f64], vars: &[String]) -> Option<String> {
    let mut out = String::new();
    let mut terms = 0;
    for s in fieldnum::walsh::by_degree(a.len()).into_iter().filter(|s| a[*s] != 0.0) {
        terms += 1;
        let v = a[s];
        let word = if s == 0 { String::new() } else { product(s, vars) };
        let size = if v.abs() == 1.0 && s != 0 { String::new() } else { format_number(v.abs()) };
        out += match (out.is_empty(), v < 0.0) {
            (true, true) => "−",
            (true, false) => "",
            (false, true) => " − ",
            (false, false) => " + ",
        };
        out += &size;
        out += &word;
    }
    if out.is_empty() {
        out.push('0');
    }
    (terms <= 16).then_some(out)
}

/// 選んだ変数の積「xy」。長い名前なら「x₁·x₂」のように間を空ける
fn product(s: usize, vars: &[String]) -> String {
    let chosen: Vec<&str> = vars.iter().enumerate().filter(|(k, _)| s & fieldnum::cube::bit(vars.len(), *k) != 0).map(|(_, v)| v.as_str()).collect();
    chosen.join(if chosen.iter().any(|v| v.chars().count() > 1) { "·" } else { "" })
}

/// `Stab(f)` の行: 横が ρ、縦が安定性の曲線
fn stable(row: &Row, text: &str) -> Result<Shaped, String> {
    let f = read(text)?;
    let t = table_of(row, &f)?;
    let name = f_name(&f);
    let w = fieldnum::walsh::weights(&fieldnum::walsh::coefficients(&t.values));
    let mut s = Scene::new("");
    s.note(format!("横は ρ（1 なら同じ入力、0 なら無関係な入力）、縦は {name} の値が同じ割合 − 違う割合。各変数を確率 (1−ρ)/2 で反転して比べる"));
    s.note(degree_note(&w, t.values.len()));
    s.actions.push(Action { label: "ρ をスライダーにした値を足す".into(), what: Act::AddRows(vec![r"\rho=0.5".into(), format!(r"\left(\rho,\operatorname{{Stab}}_{{\rho}}\left({}\right)\right)", latex(text)?)]) });
    fit(row, &mut s, [0.0; 3], 1.3);
    Ok(Shaped::Recast(format!("y= {{Stab}}_(x)({text}),-1<=x<=1"), s))
}

/// 図（中心 `at`、半分の幅 `half`）が表示範囲の外にあるか、小さすぎるときの「図に合わせて拡大」
fn fit(row: &Row, s: &mut Scene, at: [f64; 3], half: f64) {
    let v = &row.view;
    // 2D の範囲は横・縦、3D は横・奥・縦の順
    let inside = (0..if row.flat { 2 } else { 3 }).all(|k| v[2 * k] <= at[k] - 0.6 * half && v[2 * k + 1] >= at[k] + 0.6 * half);
    if !inside || v[1] - v[0] > 8.0 * half {
        s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([at[0], at[1], at[2], half]) });
    }
}

/// 行の中の f を LaTeX に（名前だけ。式なら誤りでなく、そのまま書ける形に限る）
fn latex(text: &str) -> Result<String, String> {
    let t = text.trim();
    Ok(match t.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
        Some(greek) => format!(r"\{greek}"),
        None => t.replace('∧', r"\land ").replace('∨', r"\lor ").replace('⊕', r"\oplus ").replace('¬', r"\lnot "),
    })
}

/// 次数ごとの二乗和の文
fn degree_note(w: &[f64], size: usize) -> String {
    let parts: Vec<String> = w.iter().enumerate().filter(|(_, v)| **v != 0.0).map(|(k, v)| format!("{k} 次 {}", share(*v, size * size))).collect();
    format!("次数ごとの二乗和: {}（合計 1）", parts.join("・"))
}

/// 分母が `whole`（2 のべき）で割り切れる数を、約分した分数で。分母が大きければ小数
pub(super) fn share(v: f64, whole: usize) -> String {
    let (mut p, mut q) = (v * whole as f64, whole);
    if p.fract() != 0.0 {
        return format_number(v);
    }
    while q > 1 && p % 2.0 == 0.0 {
        p /= 2.0;
        q /= 2;
    }
    match q {
        1 => format_number(p),
        2..=4096 => format!("{}/{q}", format_number(p)),
        _ => format!("約 {}", super::signal::num_short(v)),
    }
}
