//! 出力の情報の量 $\operatorname{entropy}(f)=-\sum_vp_v\log_2p_v$（文書 32 の BA11）。$p_v$ は、入力の組 $2^n$ 個のうち出力が v のものの割合。
//!
//! - f は 0・1 の関数の名前・式 `x∧y`・値が 0・1 の組の写像 $G(x,y)=(x\land y,x\lor y)$。0・1 でない値を取れば誤り
//! - 値は式のまま返す（$2-\frac34\log_23$。厳密値も出る）
//! - 行がそれだけなら、出力ごとの割合の棒。▶ で入力を 1 組ずつ入れる。棒と字の部品はスペクトルの図（`walsh::draw`）のもの

use std::collections::BTreeMap;

use super::super::walsh::draw::{bar, mark};
use super::super::{Row, Shaped};
use crate::diff::{add, mul, sub};
use crate::expand::{screen_name, Def, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::scene::{Act, Action, Frames, Layer, Part, Role, Scene, Target, Track, P3};
use crate::value_logic::table;

/// 棒で描く出力の数の上限
const BARS: usize = 64;
/// ▶ のコマの数の上限（これより入力が多ければ、まとめて入れる）
const STEPS: usize = 64;
/// 棒の間隔
const STEP: f64 = 0.8;

/// 入力の組の番号の順の、出力の番号（出力の組の先頭が最上位のビット）
struct Outputs {
    name: String,
    /// 入力の変数の数・出力の成分の数
    n: usize,
    m: usize,
    codes: Vec<usize>,
}

fn outputs(x: &mut Expander, f: &Expr) -> Result<Outputs, String> {
    let name = if let Expr::Var(n) = f { screen_name(n) } else { "この式".into() };
    // 成分の並びなら、成分ごとの表
    let several = match x.val(f)? {
        Val::Fn { arity, body: Expr::Tuple(items) } => {
            let vars = match f {
                Expr::Var(n) => match x.defs.get(n) {
                    Some(Def::Function { args, .. }) if args.len() == arity => args.clone(),
                    _ => (0..arity).map(crate::equation::coord_name).collect(),
                },
                _ => (0..arity).map(crate::equation::coord_name).collect::<Vec<_>>(),
            };
            Some((vars, items))
        }
        Val::S(e @ Expr::Tuple(_)) => match table::of_expression(&e, x.params) {
            Some((vars, Expr::Tuple(items))) => Some((vars, items)),
            _ => None,
        },
        _ => None,
    };
    let Some((vars, items)) = several else {
        let t = table::of(x, f)?;
        return Ok(Outputs { name, n: t.n(), m: 1, codes: t.values.iter().map(|v| usize::from(*v)).collect() });
    };
    let mut codes = vec![0; 1usize << vars.len().min(24)];
    for (k, item) in items.iter().enumerate() {
        let t = table::tabulate(&format!("{name} の {} 番目の成分", k + 1), vars.clone(), item, x.params)?;
        codes.iter_mut().zip(&t.values).for_each(|(c, v)| *c = 2 * *c + usize::from(*v));
    }
    Ok(Outputs { name, n: vars.len(), m: items.len(), codes })
}

impl Outputs {
    /// 出てくる出力（番号の小さい順）と、回数
    fn counts(&self) -> BTreeMap<usize, usize> {
        let mut out = BTreeMap::new();
        self.codes.iter().for_each(|c| *out.entry(*c).or_insert(0) += 1);
        out
    }

    /// 出力の文「0」「(1, 0)」
    fn text(&self, code: usize) -> String {
        bits(code, self.m)
    }
}

fn bits(code: usize, m: usize) -> String {
    let list: Vec<&str> = (0..m).map(|k| if code & fieldnum::cube::bit(m, k) != 0 { "1" } else { "0" }).collect();
    if m == 1 { list.concat() } else { format!("({})", list.join(", ")) }
}

fn fraction(p: i64, q: usize) -> Expr {
    let (mut p, mut q) = (p, q as i64);
    while p % 2 == 0 && q > 1 {
        p /= 2;
        q /= 2;
    }
    if q == 1 { Expr::Num(p as f64) } else { Expr::Bin(BinOp::Div, Box::new(Expr::Num(p as f64)), Box::new(Expr::Num(q as f64))) }
}

pub(super) fn value(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [f] = args else { return Err("entropy(f) の f は、0・1 の関数か、値が 0・1 の組の写像の名前 1 つです".into()) };
    let out = outputs(x, f)?;
    let counts: Vec<usize> = out.counts().into_values().collect();
    let (whole, odd) = fieldnum::edge_bits::information(&counts);
    let all = out.codes.len();
    // 同じ対数はまとめる
    let mut logs: BTreeMap<usize, i64> = BTreeMap::new();
    odd.iter().for_each(|(c, o)| *logs.entry(*o).or_insert(0) += *c as i64);
    let ln = |v: usize| Expr::Call(Func::Ln, vec![Expr::Num(v as f64)]);
    let logs = logs.into_iter().map(|(o, c)| mul(fraction(c, all), Expr::Bin(BinOp::Div, Box::new(ln(o)), Box::new(ln(2))))).reduce(add);
    let first = fraction(whole, all);
    Ok(Val::S(match logs {
        Some(l) => sub(first, l),
        None => first,
    }))
}

/// 出力が b になる割合の定義 $p(b)=2^{-2}\#\{v\in\{0,1\}^2\mid f(v)=b\}$: b が 0・1 のときの 2 点。
/// 個数が b で変わるので、今までは「有限集合と分からない」の誤りだった行だけ。整数を動く個数 $\#\{k\in\mathbb N\mid k\le n\}$ は、ふつうの関数
pub(super) fn shares(row: &Row) -> Result<Shaped, String> {
    // 終わりの無い番号 k ∈ ℕ を数える定義は、0・1 の 2 点の図にしない
    if crate::claim::uncounted(row.source).is_none() || row.source.contains(['ℕ', 'ℤ']) {
        return Ok(Shaped::No);
    }
    let Some((name, args)) = crate::parser::definition_head(row.source).filter(|h| h.1.len() == 1) else { return Ok(Shaped::No) };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let Ok(Val::Fn { arity: 1, body }) = x.val(&Expr::Var(name.clone())) else { return Ok(Shaped::No) };
    let mut values = Vec::new();
    for b in [0.0, 1.0] {
        let Ok(p) = row.compile(&crate::expand::apply_body(&body, &[Expr::Num(b)]), &[]) else { return Ok(Shaped::No) };
        let mut v = [0.0];
        p.eval_batch_real(&[], &mut v);
        if !v[0].is_finite() {
            return Ok(Shaped::No);
        }
        values.push(v[0]);
    }
    let (f, b) = (screen_name(&name), screen_name(&args[0]));
    let number = |v: f64| super::super::signal::num_short(v);
    let mut s = Scene::new(format!("{b} = 0, 1 での値"));
    crate::expand::mark_def_line(&name, Some(s.kind.clone()));
    crate::expand::note_used(&name);
    s.note(format!("{f}(0) = {}、{f}(1) = {}", number(values[0]), number(values[1])));
    let points: Vec<P3> = values.iter().enumerate().map(|(k, v)| super::super::walsh::draw::place_at(row, k as f64, *v)).collect();
    s.point(Layer { pieces: vec![0, 1], tags: (0..2).map(|k| format!("{f}({k}) = {}", number(values[k]))).collect(), ..Layer::new(Role::Closed, &points) });
    Ok(Shaped::Scene(s))
}

/// `entropy(f)` だけの行: 値に、割合の棒を重ねる
pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(args) = super::super::head(row.source).filter(|h| h.name == "entropy").and_then(|h| h.args) else { return Ok(Shaped::No) };
    let [arg] = args.as_slice() else { return Ok(Shaped::No) };
    if row.params.contains_key("entropy") {
        return Ok(Shaped::No);
    }
    // 誤りは、値を求める道が言う
    let Ok(f) = crate::parser::parse_with(&arg.text, &crate::expand::names()) else { return Ok(Shaped::No) };
    let defs = crate::expand::current_defs();
    let Ok(out) = outputs(&mut Expander::new(&defs, row.params), &f) else { return Ok(Shaped::No) };
    let mut s = Scene::new("");
    s.value_only = true;
    let counts = out.counts();
    let all = out.codes.len();
    s.note(format!("{} の入力 {all} 組を等しい割合で選んだとき、出力を知って得る情報の量（ビット）。−Σ p log₂ p、p は出力ごとの割合", out.name));
    if counts.len() > BARS {
        s.note(format!("違う出力が {} 個あるので、棒は描いていません", counts.len()));
    } else if row.draw {
        draw(row, &mut s, &out, &counts);
    }
    Ok(Shaped::Over(s))
}

fn draw(row: &Row, s: &mut Scene, out: &Outputs, counts: &BTreeMap<usize, usize>) {
    let all = out.codes.len();
    let at = |x: f64, h: f64| if row.flat { row.place(&[x, h, 0.0]) } else { row.place(&[x, 0.0, h]) };
    let place = |k: usize| STEP * (k as f64 + 0.5);
    let right = STEP * counts.len() as f64;
    let bars = |now: &[usize]| -> Vec<P3> { now.iter().enumerate().flat_map(|(k, c)| bar(row, place(k), 0.3, 0.0, *c as f64 / all as f64)).collect() };
    let keys: Vec<usize> = counts.keys().copied().collect();
    let done: Vec<usize> = counts.values().copied().collect();
    // 割合 1 と 0 の線
    s.line(Layer::new(Role::Aux, &[at(0.0, 0.0), at(right, 0.0)]));
    s.line(Layer::new(Role::Faint, &[at(0.0, 1.0), at(right, 1.0)]));
    let share = |c: usize| {
        let cut = (c.trailing_zeros()).min(all.trailing_zeros());
        if all >> cut == 1 { (c >> cut).to_string() } else { format!("{}/{}", c >> cut, all >> cut) }
    };
    let layer = s.fill(Layer {
        pieces: (0..keys.len() as u32).map(|k| 6 * k).collect(),
        tags: keys.iter().zip(&done).map(|(v, c)| format!("出力 {} の割合 {}（分かると {} ビット）", out.text(*v), share(*c), super::super::signal::num_short((all as f64 / *c as f64).log2()))).collect(),
        ..Layer::new(Role::Main, &bars(&done))
    });
    // 棒の上に、出力と割合（下に置くと、軸の目盛りの数と重なる）。多ければ、たたいたときの札だけ
    if keys.len() <= 8 {
        for (k, (v, c)) in keys.iter().zip(&done).enumerate() {
            mark(row, s, at(place(k), *c as f64 / all as f64), true, if keys.len() <= 4 { format!("出力 {} が {}", out.text(*v), share(*c)) } else { share(*c) });
        }
    }
    // ▶: 入力を順に入れる
    let jump = all.div_ceil(STEPS);
    let mut now = vec![0; keys.len()];
    let (mut data, mut texts, mut times) = (Vec::new(), Vec::new(), Vec::new());
    for k in 0..=all {
        if k > 0 {
            now[keys.binary_search(&out.codes[k - 1]).unwrap_or(0)] += 1;
        }
        if k % jump != 0 && k != all {
            continue;
        }
        data.extend(bars(&now).into_iter().flatten());
        times.push(k as f64);
        let tally: Vec<String> = if keys.len() <= 8 { keys.iter().zip(&now).map(|(v, c)| format!("{} が {c} 回", out.text(*v))).collect() } else { Vec::new() };
        texts.push(match k {
            0 => "入力をまだ入れていない".into(),
            _ => format!("入力 {} → 出力 {}。ここまで {}", bits(k - 1, out.n.max(1)), out.text(out.codes[k - 1]), if tally.is_empty() { format!("{k} 組") } else { tally.join("、") }),
        });
    }
    s.frames = Some(Frames { name: "入れた組".into(), at: times.len() - 1, times, tracks: vec![Track { target: Target::Fills(layer), part: Part::All, data }], texts });
    let half = 0.75 * right.max(1.4);
    s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom(if row.flat { [0.5 * right, 0.45, 0.0, half] } else { [0.5 * right, 0.0, 0.45, half] }) });
}
