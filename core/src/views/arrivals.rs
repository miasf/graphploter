//! ポアソン過程 $N_t$（文書 36 の RG9）: 宣言の行 $N\sim\operatorname{PP}(\lambda)$・$N_t\sim\operatorname{Poisson}(\lambda t)$ と、式の中の $N_t$・$N_3$。
//!
//! 率 1 の到着の時刻 $\Gamma_1<\Gamma_2<\cdots$（間は独立な $\operatorname{Exp}(1)$）を標本ごとに作り、$N_t=\#\{k\mid\Gamma_k\le\lambda t\}$ とする。
//! λ のスライダーを動かしても、同じ標本の跳びが詰まる・広がるだけで、引き直しにならない。跳びの時刻は刻みに丸めない。
//!
//! 値は [`Func::RandAt`] の種類 [`JUMP`]（表の番号・$\lambda t$・標本の番号）。平均・確率・共分散は標本でなく、重ならない時間の増えが独立な
//! ポアソン分布であることから（[`super::random::increments`]）。$N_t-\lambda t$・$(N_t,W_t)$ などの行の道の絵は [`super::sde`] と同じ

use std::cell::RefCell;
use std::rc::Rc;

use super::random::{self, num, rand_node, short, table_of, Table};
use super::{Claim, Known, Row, Shaped, Use};
use crate::expand::{current_defs, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::scene::{Act, Action};

/// 過程の値: [`JUMP`], 表の番号, 0, 0, 0, 率 × 時刻, 標本の番号
pub(super) const JUMP: usize = 18;

/// 率 × 時刻の上限（1 本の道に、これより多くの跳びは並べない）と、覚えておく到着の時刻の数
const FARTHEST: f64 = 1e5;
const KEPT: usize = 1 << 24;

/// 引き受けた行: 率の文
struct Held(String);

fn held(c: &Claim) -> Option<&Held> {
    c.data.as_ref()?.downcast_ref()
}

/// ポアソン過程を決めた行か
pub(super) fn is_counting(c: &Claim) -> bool {
    held(c).is_some()
}

/// 宣言の行の名前と、率の文（$\lambda t$ の形なら、t を除く前の文と `true`）
fn read(line: &str) -> Option<(Vec<String>, String, bool)> {
    let (left, right) = line.split_once('∼')?;
    let right = right.trim();
    let open = right.find('(')?;
    let inside = right[open..].strip_prefix('(')?.strip_suffix(')')?.trim();
    let word = right[..open].trim().trim_matches(['{', '}']);
    let args = super::split_args(inside)?;
    if args.len() != 1 || args[0].text.trim().is_empty() {
        return None;
    }
    let left = super::split_args(left)?;
    let timed = left.iter().all(|a| a.text.trim().ends_with("_(t)"));
    let whole = matches!(word, "PP" | "PoissonProcess" | "Poissonprocess");
    if !whole && !(timed && matches!(word, "Poisson" | "Po" | "Poi" | "Pois")) {
        return None;
    }
    let names: Vec<String> = left.iter().map(|a| super::unwritten(a.text.trim().trim_end_matches("_(t)"))).collect();
    let fine = |n: &String| !n.is_empty() && !n.starts_with(|c: char| c.is_ascii_digit()) && n.chars().all(|c| c.is_alphanumeric() || c == '_');
    names.iter().all(fine).then(|| (names, inside.to_string(), !whole))
}

pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    let (names, rate, marginal) = read(line)?;
    if names.iter().any(|n| known.params.contains_key(n) || !random::usable(n)) {
        return None;
    }
    // N_t ∼ Poisson(λt) は、t に比例する率だけ（ほかは誤りの文を行に出す）
    let rate = if marginal { format!("@margin({rate})") } else { rate };
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut c = Claim::new("ポアソン過程", line, &names);
    c.value = Some(value);
    c.data = Some(Rc::new(Held(rate)));
    Some(c)
}

/// 1 単位の時間あたりの率 λ の式
fn rate(x: &mut Expander, text: &str) -> Result<Expr, String> {
    let (text, marginal) = text.strip_prefix("@margin(").and_then(|t| t.strip_suffix(')')).map_or((text, false), |t| (t, true));
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let e = x.scalar(&e)?;
    let only = "率 λ は、時刻によらない 1 つの数にしてください（N ∼ PP(2)・N_t ∼ Poisson(2t)）";
    let rate = if marginal {
        let slope = crate::diff::diff(&e, "t")?;
        let start = e.substitute(&|v| (v == "t").then(|| num(0.0)));
        if slope.uses_var("t") || random::constant(&start, x.params) != Some(0.0) {
            return Err("ポアソン過程にするには、N_t ∼ Poisson(λt) のように、母数を t に比例する式にしてください".into());
        }
        slope
    } else {
        e
    };
    if random::random(&rate) {
        return Err(only.into());
    }
    if let Some(v) = random::free_vars(&rate, x.params).first() {
        return Err(crate::eval::param_error_in(&rate, &[], x.params).filter(|_| !matches!(v.as_str(), "x" | "y" | "z" | "t")).unwrap_or(only.into()));
    }
    match random::constant(&rate, x.params) {
        Some(v) if v >= 0.0 && v.is_finite() => Ok(rate),
        Some(v) => Err(format!("ポアソン過程の率 λ は 0 以上の数にしてください（今は {}）", short(v))),
        None => Err(only.into()),
    }
}

/// 式の中の `N_(t)`・`N_3`
fn value(x: &mut Expander, claim: &Claim, of: &Use) -> Result<Option<Val>, String> {
    let Some(index) = of.index else {
        return Err(format!("{0} は時刻 t ごとの値なので、{0}_t や {0}_1 のように時刻を付けてください", of.name));
    };
    if !of.args.is_empty() {
        return Ok(None);
    }
    crate::expand::note_used(claim.name());
    let Some(Held(text)) = held(claim) else { return Ok(None) };
    let (at, rate) = (x.scalar(index)?, rate(x, text)?);
    let at = match random::constant(&at, x.params) {
        Some(v) if v < 0.0 => return Err(format!("{0} は時刻 0 から始まるので、{0}_t の t は 0 以上にしてください（今は {1}）", of.name, short(v))),
        Some(v) => num(v),
        None => at,
    };
    let own = Expr::Bin(BinOp::Mul, Box::new(rate), Box::new(at));
    let own = random::constant(&own, x.params).map_or(own, num);
    if let Expr::Num(v) = own {
        if v > FARTHEST {
            return Err(format!("率 × 時刻が {} なので、跳びが多すぎて道を作れません（{} まで）", short(v), crate::timing::count_text(FARTHEST)));
        }
    }
    let seed = random::seed_of(claim.name()) as u64;
    let id = table_of(&format!("arrivals{seed}·{}", of.name), || Ok(Table::Arrivals(Arrivals { seed, name: fieldnum::rng::name_id(&format!("#arrivals{}", of.name)), times: RefCell::default() })))?;
    Ok(Some(Val::S(rand_node(vec![num(JUMP as f64), num(id as f64), num(0.0), num(0.0), num(0.0), own, random::sample_expr()]))))
}

/// 率 1 の到着の時刻（標本ごとに、頼まれた所まで）
pub(super) struct Arrivals {
    seed: u64,
    name: u64,
    times: RefCell<Kept>,
}

#[derive(Default)]
struct Kept {
    lists: Vec<Vec<f64>>,
    total: usize,
}

impl Arrivals {
    /// 時刻 `to`（率 1）までの跳びの数
    fn count(&self, to: f64, sample: usize) -> f64 {
        if !(0.0..=FARTHEST).contains(&to) {
            return f64::NAN;
        }
        let mut k = self.times.borrow_mut();
        if k.total > KEPT {
            *k = Kept::default();
        }
        if k.lists.len() <= sample {
            k.lists.resize(sample + 1, Vec::new());
        }
        let list = &mut k.lists[sample];
        let before = list.len();
        while list.last().is_none_or(|t| *t <= to) {
            let at = list.len();
            let u = fieldnum::rng::unit(self.seed, self.name, 0, sample as u64, at as u32);
            let last = list.last().copied().unwrap_or(0.0);
            list.push(last - u.ln());
        }
        let (count, added) = (list.partition_point(|t| *t <= to), list.len() - before);
        k.total += added;
        count as f64
    }
}

/// 命令 `Func::RandAt`（種類 [`JUMP`]）の値。`v` は種類の次から
pub(super) fn count_at(v: &[f64]) -> f64 {
    match random::table(v[0] as u64).as_deref() {
        // 書いた数の丸めで、ちょうどの時刻が負にならないように
        Some(Table::Arrivals(a)) if v[5] >= 0.0 && v[5] < 1e9 => a.count(if v[4] > -1e-12 { v[4].max(0.0) } else { v[4] }, v[5] as usize),
        _ => f64::NAN,
    }
}

/// 節がポアソン過程の値なら、表の番号と、率 × 時刻の式
pub(super) fn jump_of(e: &Expr) -> Option<(u64, &Expr)> {
    let Expr::Call(Func::RandAt, a) = e else { return None };
    match (&a[0], &a[1]) {
        (Expr::Num(k), Expr::Num(id)) if *k as usize == JUMP => Some((*id as u64, &a[5])),
        _ => None,
    }
}

pub(super) fn has_jumps(e: &Expr) -> bool {
    let mut found = false;
    random::walk(e, &mut |n| {
        found |= jump_of(n).is_some();
        found
    });
    found
}

/// 宣言の行の絵: 階段の道と、平均 λt・帯
pub fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.contains('∼') {
        return Ok(Shaped::No);
    }
    let defs = current_defs();
    let Some(own) = defs.views.iter().find(|c| c.line.trim() == row.source && is_counting(c)) else { return Ok(Shaped::No) };
    let Some(Held(text)) = held(own) else { return Ok(Shaped::No) };
    let rate = rate(&mut Expander::new(&defs, row.params), text)?;
    let l = random::constant(&rate, row.params).unwrap_or(f64::NAN);
    let name = crate::expand::screen_name(own.name());
    let at = Expr::Index { name: own.name().into(), index: Box::new(Expr::Var("t".into())) };
    let part = random::owned_by(own.name(), || random::all(|| crate::expand::expand(&at, row.params)))?;
    let mut s = super::sde::drawn(row, &[part], 0, &format!("ポアソン過程 {name}_t の道（率 {}）", short(l)), false)?;
    s.note(format!("0 から始まり、1 ずつ跳ぶ。跳びの間の長さは独立な Exp({0})、{name}_t は Poisson({0}t)（平均も分散も {0}t。重ならない時間の増えは独立）", short(l)));
    if own.names.len() > 1 {
        s.note(format!("{} は互いに独立。図は {name}_t", own.names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・")));
    }
    let seed = row.settings.number("seed", 1.0).abs().floor();
    s.actions.push(Action { label: "引き直す".into(), what: Act::Set("seed".into(), format!("{}", seed + 1.0)) });
    Ok(Shaped::Scene(s))
}
