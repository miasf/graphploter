//! 数の文字の条件と主張: 条件を満たす点をいくつか求め、主張の外れる点を探す。
//!
//! 条件は、上の行のうち、主張の文字（とそこからつながる文字）のある行の全部と、行の中の ∀ の範囲・⇒ の左。
//! 等式の条件はニュートン法で解く（わかりやすい値から始め、分数に丸めて合えばその値にする）。
//! 1 つでも読めない条件があれば、反例と言えないので何もしない。

use super::{Asked, Found};
use crate::critical::num_text;
use crate::eval::{Params, Program};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};
use num_complex::Complex64;

/// 求める点の数
const WANTED: usize = 48;
/// 始める点の数
const STARTS: usize = 240;
const MOST: usize = 8;

/// 座標の文字
fn axis(n: &str) -> bool {
    matches!(n, "x" | "y" | "z")
}

fn greek(n: &str) -> bool {
    ["alpha", "beta", "gamma", "delta", "varepsilon", "epsilon", "theta", "phi", "varphi", "lambda", "mu", "nu", "rho", "sigma", "tau", "xi", "eta", "kappa"].contains(&n)
}

/// 数の文字として読んでよい名前（番号付き $x_1$ も）。大文字は、三角関数の角のときだけ（行列・集合・事象かもしれない）
fn number_name(n: &str, angled: &[String]) -> bool {
    let base = n.trim_end_matches(|c: char| c.is_ascii_digit());
    greek(base) || base.len() == 1 && (base.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(base, "e" | "i") || base.starts_with(|c: char| c.is_ascii_uppercase()) && angled.iter().any(|a| a == n))
}

/// 数の式として、数値で比べてよい形か（行列・組・極限・無限和は受けない）
fn plain(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => v.is_finite(),
        Expr::Const(c) => *c != crate::parser::Constant::I,
        Expr::Var(_) => true,
        Expr::Neg(a) => plain(a),
        Expr::Bin(_, a, b) => plain(a) && plain(b),
        Expr::Call(_, v) => v.iter().all(plain),
        Expr::Apply { name, args, .. } => crate::expand::is_defined(name) && args.iter().all(plain),
        Expr::Op { op, args } => op == "logbase" && args.iter().all(plain),
        Expr::Binder { op, args, body, .. } => matches!(op.as_str(), "int" | "sum" | "prod") && args.len() == 2 && args.iter().all(plain) && plain(body),
        _ => false,
    }
}

/// 三角関数の中に出てくる文字
fn angles(e: &Expr, out: &mut Vec<String>) {
    use crate::functions::Func;
    let found = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        if let Expr::Call(Func::Sin | Func::Cos | Func::Tan, v) = x {
            v.iter().for_each(|a| a.collect_vars(&mut found.borrow_mut()));
        }
        None
    });
    out.append(&mut found.into_inner());
}

/// 整数のための関数（余り・最大公約数）のある式か
fn whole(e: &Expr) -> bool {
    use crate::functions::Func;
    let hit = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Call(Func::Mod | Func::Gcd | Func::Lcm, _)));
        None
    });
    hit.get()
}

/// 文の中の、関係の式の全部
fn each(f: &Formula, on: &mut dyn FnMut(&Expr)) -> bool {
    match f {
        Formula::Chain(c) => {
            c.exprs.iter().for_each(&mut *on);
            true
        }
        Formula::Ne(a, b) => {
            on(a);
            on(b);
            true
        }
        Formula::And(v) | Formula::Or(v) => v.iter().all(|f| each(f, on)),
        Formula::Not(a) => each(a, on),
        _ => false,
    }
}

/// 1 つの式の値。文字を残したまま展開できれば 1 回だけ、できなければ点ごとに展開する
struct Side {
    ready: Option<Program>,
    raw: Expr,
}

struct Values<'a> {
    names: Vec<String>,
    params: &'a Params,
    /// 点ごとに展開した回数（積分などの重い式の守り）
    slow: std::cell::Cell<usize>,
}

impl Values<'_> {
    fn side(&self, e: &Expr) -> Side {
        let names: Vec<&str> = self.names.iter().map(String::as_str).collect();
        let heavy = std::cell::Cell::new(false);
        let _ = e.rewrite(&|x| {
            heavy.set(heavy.get() || matches!(x, Expr::Binder { .. }));
            None
        });
        let ready = if heavy.get() { None } else { crate::expand::expand(e, self.params).ok().and_then(|e| Program::compile_with(&e, &names, self.params).ok()) };
        Side { ready, raw: e.clone() }
    }

    fn at(&self, side: &Side, point: &[f64]) -> Option<f64> {
        let filled;
        let program = match &side.ready {
            Some(p) => p,
            None => {
                self.slow.set(self.slow.get() + 1);
                if self.slow.get() > 120 {
                    return None;
                }
                let e = side.raw.substitute(&|v: &str| self.names.iter().position(|n| n == v).map(|k| Expr::Num(point[k])));
                filled = Program::compile_with(&crate::expand::expand(&e, self.params).ok()?, &[], self.params).ok()?;
                let v = value(&filled, &[])?;
                return Some(v);
            }
        };
        value(program, point)
    }
}

fn value(p: &Program, point: &[f64]) -> Option<f64> {
    let columns: Vec<[f64; 1]> = point.iter().map(|v| [*v]).collect();
    let point: Vec<&[f64]> = columns.iter().map(|c| c.as_slice()).collect();
    let mut out = [Complex64::new(0.0, 0.0)];
    p.eval_batch(&point, &mut out);
    (out[0].re.is_finite() && out[0].im.abs() <= 1e-9 * (1.0 + out[0].re.abs())).then_some(out[0].re)
}

/// 数値で見分けられる文
enum Test {
    Chain(Vec<Side>, Vec<Rel>),
    Ne(Side, Side),
    And(Vec<Test>),
    Or(Vec<Test>),
    Not(Box<Test>),
}

/// 比べた結果。際どい所は、どちらとも言わない
fn close(a: f64, b: f64, at: f64) -> bool {
    (a - b).abs() <= at * (1.0 + a.abs().max(b.abs()))
}

impl Test {
    fn new(f: &Formula, v: &Values) -> Option<Test> {
        Some(match f {
            Formula::Chain(c) if !c.rels.is_empty() && c.exprs.iter().all(plain) => Test::Chain(c.exprs.iter().map(|e| v.side(e)).collect(), c.rels.clone()),
            Formula::Ne(a, b) if plain(a) && plain(b) => Test::Ne(v.side(a), v.side(b)),
            Formula::And(x) => Test::And(x.iter().map(|f| Test::new(f, v)).collect::<Option<_>>()?),
            Formula::Or(x) => Test::Or(x.iter().map(|f| Test::new(f, v)).collect::<Option<_>>()?),
            Formula::Not(x) => Test::Not(Box::new(Test::new(x, v)?)),
            _ => return None,
        })
    }

    /// 真偽。両辺のどれかに値が無い・差が小さくて決められないときは None
    fn holds(&self, v: &Values, p: &[f64]) -> Option<bool> {
        match self {
            Test::Chain(sides, rels) => {
                let at: Vec<f64> = sides.iter().map(|s| v.at(s, p)).collect::<Option<_>>()?;
                let mut all = true;
                for (k, r) in rels.iter().enumerate() {
                    let (a, b) = (at[k], at[k + 1]);
                    let (same, near) = (close(a, b, 1e-9), close(a, b, 1e-4));
                    let ok = match r {
                        Rel::Eq if same => true,
                        Rel::Le | Rel::Ge if same => true,
                        Rel::Lt | Rel::Gt if same => false,
                        _ if near => return None,
                        Rel::Eq => false,
                        Rel::Lt | Rel::Le => a < b,
                        Rel::Gt | Rel::Ge => a > b,
                    };
                    all &= ok;
                }
                Some(all)
            }
            Test::Ne(a, b) => {
                let (a, b) = (v.at(a, p)?, v.at(b, p)?);
                if close(a, b, 1e-9) { Some(false) } else if close(a, b, 1e-4) { None } else { Some(true) }
            }
            Test::And(x) => x.iter().map(|t| t.holds(v, p)).try_fold(true, |a, b| Some(a & b?)),
            Test::Or(x) => x.iter().map(|t| t.holds(v, p)).try_fold(false, |a, b| Some(a | b?)),
            Test::Not(x) => x.holds(v, p).map(|b| !b),
        }
    }

    /// 等号を狭く・厳しい不等号を端から離して見た、条件としての真偽
    fn given(&self, v: &Values, p: &[f64]) -> bool {
        self.holds(v, p) == Some(true)
    }

    /// 等式の条件の、両辺の差
    fn gaps(&self, v: &Values, p: &[f64], out: &mut Vec<f64>) -> Option<()> {
        match self {
            Test::Chain(sides, rels) => {
                for (k, _) in rels.iter().enumerate().filter(|r| *r.1 == Rel::Eq) {
                    out.push(v.at(&sides[k], p)? - v.at(&sides[k + 1], p)?);
                }
                Some(())
            }
            Test::And(x) => x.iter().try_for_each(|t| t.gaps(v, p, out)),
            _ => Some(()),
        }
    }

    fn equation(&self) -> bool {
        match self {
            Test::Chain(_, rels) => rels.contains(&Rel::Eq),
            Test::And(x) => x.iter().any(Test::equation),
            _ => false,
        }
    }
}

/// 文字の動く所
#[derive(Clone, Debug)]
enum Room {
    Real,
    Angle,
    Whole(f64),
    Between(f64, f64),
}

/// 読んだ問題
struct Problem<'a> {
    values: Values<'a>,
    rooms: Vec<Room>,
    given: Vec<Test>,
    claim: Test,
    /// 主張の形
    shape: Formula,
    /// 条件の行の文（書いたまま）
    rows: Vec<Formula>,
    /// 主張の文字が全部、∀ で束ねてあるか
    bound: bool,
    /// 行の中の「ならば」か、名前を決める上の行があるか
    related: bool,
    used: Vec<String>,
}

fn formula(t: &str) -> Option<Formula> {
    crate::parser::parse_formula(t, &crate::expand::names()).ok()
}

/// 名前・関数を決める行か。決めた中身は、式を展開するときに入る
fn defining(f: &Formula) -> Option<(Vec<String>, &Expr)> {
    let Formula::Chain(c) = f else { return None };
    let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    match l {
        Expr::Var(n) if crate::expand::is_defined(n) => Some((Vec::new(), r)),
        Expr::Apply { name, primes: 0, args } if crate::expand::is_defined(name) => {
            let own = args.iter().map(|a| if let Expr::Var(v) = a { Some(v.clone()) } else { None }).collect::<Option<Vec<_>>>()?;
            Some((own, r))
        }
        _ => None,
    }
}

/// 行の中の、自由な文字
fn letters(f: &Formula, params: &Params) -> Option<Vec<String>> {
    let mut all = Vec::new();
    if !each(f, &mut |e| e.collect_vars(&mut all)) {
        return None;
    }
    all.retain(|n| !params.contains_key(n));
    Some(all)
}

fn has_bare_log(t: &str) -> bool {
    t.replace("@logbase", "").contains("log")
}

/// 一覧の行を、コンマの外で分ける
fn parts(l: &str) -> Vec<String> {
    crate::views::set_of_sets::split(l, |c| c == ',').into_iter().map(|t| t.trim().trim_start_matches(',').trim().to_string()).filter(|t| !t.is_empty()).collect()
}

/// 宣言 $n\in\mathbb N$・$\theta\in(0,\pi)$
fn declared(l: &str, params: &Params) -> Option<(Vec<String>, Room)> {
    let (head, set) = l.split_once('∈')?;
    let names: Vec<String> = head.split(',').map(|n| crate::views::unwritten(n.trim())).collect();
    let set = set.trim();
    let room = match set {
        "ℝ" => Room::Real,
        "ℤ" => Room::Whole(-4.0),
        "ℕ" => Room::Whole(1.0),
        _ => match formula(&format!("{}∈{set}", head.split(',').next()?.trim()))? {
            Formula::In(_, s) => interval(&s, params)?,
            _ => return None,
        },
    };
    Some((names, room))
}

fn interval(s: &SetE, params: &Params) -> Option<Room> {
    match s {
        SetE::Numbers('ℝ') => Some(Room::Real),
        SetE::Numbers('ℤ') => Some(Room::Whole(-4.0)),
        SetE::Numbers('ℕ') => Some(Room::Whole(1.0)),
        SetE::Interval { lo, hi, .. } => {
            let end = |e: &Expr| e.infinity_sign().map(|s| f64::from(s) * f64::INFINITY).or_else(|| value(&Program::compile_with(&crate::expand::expand(e, params).ok()?, &[], params).ok()?, &[]));
            let (a, b) = (end(lo)?, end(hi)?);
            (a < b).then_some(Room::Between(a, b))
        }
        _ => None,
    }
}

fn problem<'a>(asked: &Asked, params: &'a Params) -> Option<Problem<'a>> {
    let row = asked.row.as_str();
    if row.contains(['⦃', '⟦', '…', '∣', '≈', '≡', '∼', '≅', '\n']) || has_bare_log(row) || row.contains("{vec_") || row.contains("∂") {
        return None;
    }
    let mut shape = formula(row)?;
    let mut rooms: Vec<(String, Room)> = Vec::new();
    let mut given: Vec<Formula> = Vec::new();
    let mut bound: Vec<String> = Vec::new();
    let shape = loop {
        shape = match shape {
            Formula::Quant { exists: false, var, range, body } => {
                let room = match range {
                    None => Room::Real,
                    Some(s) => interval(&s, params)?,
                };
                bound.push(var.clone());
                rooms.push((var, room));
                *body
            }
            Formula::Implies(a, b) => {
                given.push(*a);
                *b
            }
            other => break other,
        };
    };
    let mut related = !given.is_empty();
    let mut names = letters(&shape, params)?;
    for g in &given {
        names.extend(letters(g, params)?);
    }
    // 上の行を、文字のつながる所までたどる
    let rows: Vec<String> = asked.above.iter().flat_map(|l| if l.contains('∈') { vec![l.trim().to_string()] } else { parts(l) }).collect();
    let mut taken = vec![false; rows.len()];
    let (mut conditions, mut defined) = (Vec::new(), Vec::<String>::new());
    while let Some(k) = (0..rows.len()).find(|k| !taken[*k] && names.iter().any(|n| !bound.contains(n) && crate::generic::uses(&rows[*k], n))) {
        taken[k] = true;
        let l = &rows[k];
        if let Some((own, room)) = l.contains('∈').then(|| declared(l, params)).flatten() {
            rooms.extend(own.into_iter().map(|n| (n, room.clone())));
            continue;
        }
        // 座標のグラフの行 y=x² と、値を決めた行も、ほかの等式と同じ条件
        if has_bare_log(l) || l.contains(['⦃', '⟦', '…', '∣', '∈', '≡', '∼', '\'']) {
            return None;
        }
        let f = formula(l)?;
        if let Some((args, body)) = defining(&f) {
            // 2 度決めた名前は、どちらの行も条件になる
            let head = l.split(['=', '(']).next().unwrap_or("").trim().to_string();
            if defined.contains(&head) || args.is_empty() && crate::expand::is_slider(&head) {
                return None;
            }
            related |= args.is_empty();
            defined.push(head);
            let mut more = Vec::new();
            body.collect_vars(&mut more);
            names.extend(more.into_iter().filter(|n| !args.contains(n) && !params.contains_key(n)));
            continue;
        }
        names.extend(letters(&f, params)?);
        given.push(f.clone());
        conditions.push(f);
    }
    // 関数の引数 x と、決めた名前を外す
    names.retain(|n| !crate::expand::is_defined(n));
    names.sort();
    names.dedup();
    let mut angled = Vec::new();
    for f in given.iter().chain(std::iter::once(&shape)) {
        each(f, &mut |e| angles(e, &mut angled));
    }
    if names.len() > MOST || !names.iter().all(|n| number_name(n, &angled)) {
        return None;
    }
    // d の後ろに文字のある d·x は、微分のつもりかもしれない
    if names.iter().any(|n| n == "d") && crate::generic::Scan::new(row).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!((s.tok(k), s.tok(k + 1)), (Some(crate::parser::Tok::Var(d)), Some(crate::parser::Tok::Var(_))) if d == "d"))) {
        return None;
    }
    // 大文字の角 A, B, C は、三角形の角（和が π）のつもりかもしれない。∀ で範囲を書いたときだけ読む
    if names.iter().any(|n| n.starts_with(|c: char| c.is_ascii_uppercase()) && !bound.contains(n)) {
        return None;
    }
    // 2 度宣言した文字（n∈ℤ と n∈(0,3)）は、両方を守れないので読まない
    if names.iter().any(|n| rooms.iter().filter(|r| r.0 == *n).count() > 1) {
        return None;
    }
    // 合同式・最大公約数の文字は整数
    let mut counted = false;
    for f in given.iter().chain(std::iter::once(&shape)) {
        each(f, &mut |e| counted |= whole(e));
    }
    let rooms = names
        .iter()
        .map(|n| match rooms.iter().rev().find(|r| r.0 == *n) {
            Some((_, r)) => r.clone(),
            None if counted || matches!(n.as_str(), "n" | "m" | "k") => Room::Whole(1.0),
            None if angled.contains(n) && !axis(n) => Room::Angle,
            None => Room::Real,
        })
        .collect();
    let bound = letters(&shape, params)?.iter().filter(|n| !crate::expand::is_defined(n)).all(|n| bound.contains(n));
    let values = Values { names, params, slow: std::cell::Cell::new(0) };
    let claim = Test::new(&shape, &values)?;
    let tests = given.iter().map(|g| Test::new(g, &values)).collect::<Option<Vec<_>>>()?;
    let mut used = crate::expand::reached_by(&shape, params);
    given.iter().for_each(|g| used.extend(crate::expand::reached_by(g, params)));
    used.sort();
    used.dedup();
    Some(Problem { values, rooms, given: tests, claim, shape, rows: conditions, bound, related, used })
}

/// 規則で決まる、乱数の代わりの番号
fn step(seed: &mut u64) -> usize {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*seed >> 33) as usize
}

impl Problem<'_> {
    fn start(&self, room: &Room, k: usize) -> f64 {
        use std::f64::consts::PI;
        const REAL: [f64; 12] = [1.0, 2.0, 3.0, 0.5, -1.0, 4.0, 1.5, -2.0, 0.25, 5.0, -3.0, -0.5];
        const ANGLE: [f64; 10] = [6.0, 4.0, 3.0, 2.4, 1.5, 1.2, 0.8, -3.0, 5.0, 0.6];
        const PART: [f64; 8] = [0.5, 0.25, 0.75, 0.1, 0.9, 1.0 / 3.0, 0.6, 0.05];
        match room {
            Room::Real => REAL[k % REAL.len()],
            Room::Angle => PI / ANGLE[k % ANGLE.len()],
            Room::Whole(from) => from + (k % 9) as f64,
            Room::Between(a, b) => {
                let t = PART[k % PART.len()];
                match (a.is_finite(), b.is_finite()) {
                    (true, true) => a + (b - a) * t,
                    (true, false) => a + [1.0, 2.0, 0.5, 3.0, 0.1, 5.0, 10.0, 1.5][k % 8],
                    (false, true) => b - [1.0, 2.0, 0.5, 3.0, 0.1, 5.0, 10.0, 1.5][k % 8],
                    _ => REAL[k % REAL.len()],
                }
            }
        }
    }

    fn inside(&self, p: &[f64]) -> bool {
        self.rooms.iter().zip(p).all(|(r, v)| match r {
            Room::Between(a, b) => *v > a + 1e-9 && *v < b - 1e-9,
            Room::Whole(from) => v.fract() == 0.0 && *v >= *from,
            _ => v.abs() < 1e6,
        })
    }

    fn gaps(&self, p: &[f64]) -> Option<Vec<f64>> {
        let mut out = Vec::new();
        self.given.iter().try_for_each(|t| t.gaps(&self.values, p, &mut out))?;
        Some(out)
    }

    /// 差の、動かせる文字での傾き（行ごと）
    fn slopes(&self, p: &[f64], at: &[f64], moving: &[usize]) -> Option<Vec<Vec<f64>>> {
        let mut out = vec![vec![0.0; moving.len()]; at.len()];
        for (j, k) in moving.iter().enumerate() {
            let h = 1e-6 * (1.0 + p[*k].abs());
            let mut q = p.to_vec();
            q[*k] += h;
            for (i, v) in self.gaps(&q)?.iter().enumerate() {
                out[i][j] = (v - at[i]) / h;
            }
        }
        Some(out)
    }

    /// 等式の条件を満たす所まで、`moving` の文字を動かす
    fn solved(&self, mut p: Vec<f64>, moving: &[usize]) -> Option<Vec<f64>> {
        for _ in 0..40 {
            let gap = self.gaps(&p)?;
            let size = gap.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            if size < 1e-12 {
                break;
            }
            let slopes = self.slopes(&p, &gap, moving)?;
            let d = least(&slopes, &gap)?;
            let far = d.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            let rate = if far > 2.0 { 2.0 / far } else { 1.0 };
            moving.iter().zip(&d).for_each(|(k, d)| p[*k] -= rate * d);
            if far < 1e-15 {
                break;
            }
        }
        // 分かりやすい分数に丸めても合えば、その値で
        let nice: Vec<f64> = p.iter().map(|v| [1.0, 2.0, 3.0, 4.0, 5.0].iter().map(|d| (v * d).round() / d).find(|r| (r - v).abs() < 1e-5).unwrap_or(*v)).collect();
        let fits = |p: &[f64]| self.gaps(p).is_some_and(|g| g.iter().all(|v| v.abs() < 1e-10));
        if fits(&nice) { Some(nice) } else { fits(&p).then_some(p) }
    }

    /// 条件を満たす点。終わりの 2 つ目は、条件の等式だけで点が決まるか（どの点でも）
    fn points(&self) -> (Vec<Vec<f64>>, bool) {
        let n = self.values.names.len();
        let free: Vec<usize> = (0..n).filter(|k| !matches!(self.rooms[*k], Room::Whole(_))).collect();
        let equations = self.given.iter().any(Test::equation);
        let (mut out, mut alone, mut seed) = (Vec::<Vec<f64>>::new(), equations, 42u64);
        for t in 0..STARTS {
            if out.len() >= WANTED || t > 60 && out.is_empty() && self.values.slow.get() > 60 {
                break;
            }
            let p: Vec<f64> = self.rooms.iter().enumerate().map(|(k, r)| self.start(r, if t < 6 { t + k } else { step(&mut seed) })).collect();
            let p = if equations {
                let Some(gap) = self.gaps(&p) else { continue };
                // 始めは、等式の数だけの文字を動かして、ほかは分かりやすい値のまま
                let few = gap.len().min(free.len());
                let moving: Vec<usize> = if t % 3 == 2 { free.clone() } else { (0..few).map(|k| free[(k + t) % free.len()]).collect() };
                if moving.is_empty() && gap.iter().any(|g| g.abs() > 1e-10) {
                    continue;
                }
                let Some(p) = (if moving.is_empty() { Some(p) } else { self.solved(p, &moving) }) else { continue };
                p
            } else {
                p
            };
            if !self.inside(&p) || !self.given.iter().all(|g| g.given(&self.values, &p)) || out.iter().any(|q| q.iter().zip(&p).all(|(a, b)| (a - b).abs() < 1e-7)) {
                continue;
            }
            if alone {
                let gap = self.gaps(&p).unwrap_or_default();
                alone = free.len() == n && self.slopes(&p, &gap, &free).is_some_and(|m| rank(m) == n);
            }
            out.push(p);
        }
        let alone = alone && !out.is_empty();
        (out, alone)
    }

    /// 文字の値「a = 1、b = 2」
    fn place(&self, p: &[f64]) -> String {
        let own: Vec<String> = self.values.names.iter().zip(p).map(|(n, v)| format!("{} {} {}", crate::expand::screen_name(n), if num_text(*v).contains('.') && (v * 1e6).fract().abs() > 1e-9 { "≈" } else { "=" }, num_text(*v))).collect();
        own.join("、")
    }

    /// 反例の点での両辺の値
    fn sides(&self, p: &[f64]) -> String {
        let Test::Chain(s, _) = &self.claim else { return String::new() };
        let [l, r] = s.as_slice() else { return String::new() };
        match (self.values.at(l, p), self.values.at(r, p)) {
            (Some(l), Some(r)) => format!("（左辺 {}・右辺 {}）", num_text(l), num_text(r)),
            _ => String::new(),
        }
    }
}

/// $JJ^{\mathsf T}y=g$ を解いて $J^{\mathsf T}y$（長さのいちばん短い動かし方）
fn least(j: &[Vec<f64>], g: &[f64]) -> Option<Vec<f64>> {
    let (m, n) = (j.len(), j.first()?.len());
    let size = j.iter().flatten().fold(0.0f64, |a, v| a.max(v.abs()));
    if size == 0.0 || !size.is_finite() {
        return None;
    }
    let mut a: Vec<Vec<f64>> = (0..m).map(|i| (0..m).map(|k| (0..n).map(|c| j[i][c] * j[k][c]).sum::<f64>() + if i == k { 1e-13 * size * size } else { 0.0 }).chain([g[i]]).collect()).collect();
    for c in 0..m {
        let top = (c..m).max_by(|x, y| a[*x][c].abs().total_cmp(&a[*y][c].abs()))?;
        a.swap(c, top);
        if a[c][c] == 0.0 {
            return None;
        }
        for r in 0..m {
            if r != c {
                let q = a[r][c] / a[c][c];
                for k in c..=m {
                    a[r][k] -= q * a[c][k];
                }
            }
        }
    }
    let y: Vec<f64> = (0..m).map(|i| a[i][m] / a[i][i]).collect();
    let d: Vec<f64> = (0..n).map(|c| (0..m).map(|i| j[i][c] * y[i]).sum()).collect();
    d.iter().all(|v| v.is_finite()).then_some(d)
}

fn rank(mut a: Vec<Vec<f64>>) -> usize {
    let n = a.first().map_or(0, Vec::len);
    let size = a.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    let mut r = 0;
    for c in 0..n {
        let Some(top) = (r..a.len()).max_by(|x, y| a[*x][c].abs().total_cmp(&a[*y][c].abs())) else { break };
        if a[top][c].abs() <= 1e-4 * size {
            continue;
        }
        a.swap(r, top);
        for k in r + 1..a.len() {
            let q = a[k][c] / a[r][c];
            for j in c..n {
                a[k][j] -= q * a[r][j];
            }
        }
        r += 1;
    }
    r
}

fn sides(f: &Formula) -> Option<(&Expr, &Expr, Rel)> {
    let Formula::Chain(Chain { exprs, rels, .. }) = f else { return None };
    let ([l, r], [rel]) = (exprs.as_slice(), rels.as_slice()) else { return None };
    Some((l, r, *rel))
}

fn free(e: &Expr, params: &Params) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v.retain(|n| !params.contains_key(n) && !crate::expand::is_defined(n));
    v.sort();
    v.dedup();
    v
}

/// 誤り・「決められません」の行。`every`: 前の段が、もう「どの値でも」の主張と読んだか
pub(super) fn refuted(asked: &Asked, params: &Params, every: bool) -> Option<Found> {
    let q = problem(asked, params)?;
    let conditioned = !q.rows.is_empty() || q.related;
    // a≠b・a>b だけの行は、次の条件
    let single = |e: &Expr| matches!(e, Expr::Var(_));
    if !q.bound && (matches!(q.shape, Formula::Ne(..) | Formula::Not(_)) || sides(&q.shape).is_some_and(|(l, r, rel)| rel != Rel::Eq && single(l) && single(r))) {
        return None;
    }
    // 決めた関数の等式 H(p)=H(2−p): 両辺とも、決めた関数の、同じ文字の値
    let function = || sides(&q.shape).is_some_and(|(l, r, _)| {
        let calls = |e: &Expr| matches!(e, Expr::Apply { name, args, .. } if crate::expand::is_defined(name) && args.iter().any(|a| !matches!(a, Expr::Num(_) | Expr::Const(_))));
        calls(l) && calls(r) && !free(l, params).is_empty() && free(l, params) == free(r, params)
    });
    // 整数の文字だけの「または」の文は、文字を求める方程式ではない
    let either = || matches!(q.shape, Formula::Or(_)) && q.rooms.iter().all(|r| matches!(r, Room::Whole(_)));
    if !q.bound && !conditioned && !function() && !either() {
        return None;
    }
    let coordinates: Vec<&String> = q.values.names.iter().filter(|n| axis(n)).collect();
    let equation = sides(&q.shape).filter(|s| s.2 == Rel::Eq);
    // 図を描く式 x²+y²=r² の r が決まっていないだけの行は、条件 r>0 があっても主張ではない
    if !q.bound && !coordinates.is_empty() {
        let (l, r, _) = equation?;
        let ([x], true) = (coordinates.as_slice(), q.rows.iter().any(|f| sides(f).is_some_and(|s| s.2 == Rel::Eq))) else { return None };
        let inside = |e: &Expr| {
            let mut v = Vec::new();
            angles(e, &mut v);
            v.contains(x)
        };
        if !inside(l) || !inside(r) {
            return None;
        }
    }
    // θ>0 の下の sin θ=1/2・a>0 の下の a²=b は、文字を求める方程式か次の条件。等式の条件で文字がつながっているときだけ主張と読む
    let joined = q.related || q.rows.iter().any(|f| matches!(f, Formula::Chain(c) if c.rels.contains(&Rel::Eq)));
    if equation.is_some() && !q.bound && !joined && !every && !function() {
        return None;
    }
    let (points, alone) = q.points();
    let seen: Vec<(&Vec<f64>, bool)> = points.iter().filter_map(|p| Some((p, q.claim.holds(&q.values, p)?))).collect();
    // 分かりやすい値の反例を先に
    let plain = |p: &&Vec<f64>| p.iter().filter(|v| num_text(**v).contains('.')).count();
    let bad = seen.iter().filter(|s| !s.1).map(|s| s.0).min_by_key(plain)?;
    let good = seen.iter().filter(|s| s.1).map(|s| s.0).min_by_key(plain);
    let used = q.used.clone();
    if let (Some((l, r, _)), false) = (equation, q.bound) {
        // 名前を決める形・片側が数だけの等式は、次の条件かもしれない
        let naming = matches!(l, Expr::Var(v) if !r.uses_var(v)) || matches!(r, Expr::Var(v) if !l.uses_var(v)) || free(l, params).is_empty() || free(r, params).is_empty();
        // 上の行に出てこない文字を決める行
        let fresh = matches!(l, Expr::Var(v) if !asked.above.iter().any(|a| crate::generic::uses(a, v)));
        if fresh {
            return None;
        }
        if let (true, Some(good)) = (naming, good) {
            return Some(Found { kind: format!("上の行だけからは決まりません（{} では成り立ち、{} では成り立ちません）", q.place(good), q.place(bad)), used });
        }
        if naming && !alone {
            return None;
        }
    } else if let (Some((l, r, _)), false, true) = (sides(&q.shape), q.bound, conditioned) {
        // a<3 のような、1 文字の範囲の行
        let fixed = [free(l, params).is_empty(), free(r, params).is_empty()];
        if single(l) && fixed[1] || single(r) && fixed[0] {
            return None;
        }
        // 等式の条件に続く、片側が数だけの大小は、次の条件かもしれない
        if let (true, Some(good), true) = (fixed[0] || fixed[1], good, q.rows.iter().any(|f| sides(f).is_some_and(|s| s.2 == Rel::Eq))) {
            return Some(Found { kind: format!("上の行だけからは決まりません（{} では成り立ち、{} では成り立ちません）", q.place(good), q.place(bad)), used });
        }
    }
    let at = q.place(bad);
    let from = if q.rows.is_empty() { "" } else { "上の行の条件を満たす値での" };
    let at = if at.is_empty() { String::new() } else { format!("。{from}反例: {at}") };
    Some(Found { kind: format!("成り立たない（偽）{at}{}", q.sides(bad)), used })
}

/// 1 次式か
fn linear(e: &Expr) -> bool {
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => linear(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => linear(a) && linear(b),
        Expr::Bin(BinOp::Mul, a, b) => linear(a) && free(b, &Params::new()).is_empty() || linear(b) && free(a, &Params::new()).is_empty(),
        Expr::Bin(BinOp::Div, a, b) => linear(a) && free(b, &Params::new()).is_empty(),
        _ => false,
    }
}

/// 多項式か
fn polynomial(e: &Expr) -> bool {
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => polynomial(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => polynomial(a) && polynomial(b),
        Expr::Bin(BinOp::Div, a, b) => polynomial(a) && free(b, &Params::new()).is_empty(),
        Expr::Bin(BinOp::Pow, a, n) => polynomial(a) && matches!(**n, Expr::Num(v) if v >= 0.0 && v.fract() == 0.0),
        _ => false,
    }
}

/// 指数・対数・三角関数などのある式か（根号・分数だけの式は、そうでない）
fn transcendental(e: &Expr) -> bool {
    use crate::functions::Func;
    let hit = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        let own = match x {
            Expr::Call(f, _) => !matches!(f, Func::Sqrt | Func::Abs),
            Expr::Bin(BinOp::Pow, _, n) => !free(n, &Params::new()).is_empty(),
            Expr::Op { op, .. } => op == "logbase",
            _ => false,
        };
        hit.set(hit.get() || own);
        None
    });
    hit.get()
}

/// 図になる行の注。スライダーのある式は、動かすたびに注が変わるので書かない
pub(super) fn note(asked: &Asked, params: &Params) -> Option<String> {
    if asked.row.contains(['@', '⇒', '⇔', '∧', '∨', '¬', '\'', ',']) && !asked.row.contains("@logbase") || asked.above.is_empty() {
        return None;
    }
    let q = problem(asked, params)?;
    if q.rows.is_empty() || !q.used.is_empty() || !q.values.names.iter().all(|n| axis(n)) || q.values.names == ["z"] {
        return None;
    }
    let (l, r, rel) = sides(&q.shape)?;
    let single = |e: &Expr| matches!(e, Expr::Var(_));
    if single(l) || single(r) {
        return None;
    }
    let lines = |f: &Formula| sides(f).is_some_and(|(l, r, _)| linear(l) && linear(r));
    if rel == Rel::Eq {
        // 直線・曲線を並べて描いただけの行と分かれるように、1 次式でない条件で点が決まり、主張も 1 次式でないときだけ
        if lines(&q.shape) || q.rows.iter().all(lines) || q.rows.iter().any(|f| sides(f).is_some_and(|(l, r, rel)| rel == Rel::Eq && (single(l) || single(r)))) {
            return None;
        }
        let (points, alone) = q.points();
        if !alone {
            return None;
        }
        let seen: Vec<(&Vec<f64>, bool)> = points.iter().map(|p| Some((p, q.claim.holds(&q.values, p)?))).collect::<Option<_>>()?;
        // どの点でも外れるときだけ
        if seen.iter().any(|s| s.1) {
            return None;
        }
        let bad = seen.first()?.0;
        return Some(format!("上の行の条件を満たす所では、成り立たない（偽）。反例: {}{}", q.place(bad), q.sides(bad)));
    }
    // 不等式: 文字の範囲だけを条件にした、片側が多項式で、もう片側がそうでない大小の文 $e^x>1+x$・$x+y\ge2\sqrt{xy}$。
    // $\ln x<1$・$\sin x>\cos x$・$\sqrt x>x-2$ は、解く不等式のことが多いので、何も言わない
    let range = |f: &Formula| sides(f).is_some_and(|(l, r, rel)| rel != Rel::Eq && (single(l) && free(r, params).is_empty() || single(r) && free(l, params).is_empty())) || matches!(f, Formula::Ne(..)) || matches!(f, Formula::Chain(c) if c.rels.len() == 2 && !c.rels.contains(&Rel::Eq) && single(&c.exprs[1]));
    let (a, b) = (free(l, params), free(r, params));
    let whole = q.values.names.len() == 1 || a == b && a == q.values.names;
    let other = match (polynomial(l) && !a.is_empty(), polynomial(r) && !b.is_empty()) {
        (true, false) => r,
        (false, true) => l,
        _ => return None,
    };
    if !q.rows.iter().all(range) || !whole || a != b || a.len() == 1 && !transcendental(other) {
        return None;
    }
    let (points, _) = q.points();
    let bad = points.iter().filter(|p| q.claim.holds(&q.values, p) == Some(false)).min_by_key(|p| p.iter().filter(|v| num_text(**v).contains('.')).count())?;
    Some(format!("上の行の条件を満たすどの点でも成り立つ式としては偽。反例: {}{}。図は、成り立つ点", q.place(bad), q.sides(bad)))
}

/// ほかの段が長くかかる形（角の和の条件のある、文字が 3 つ以上の三角関数の ∀ の文）か
pub(super) fn heavy(row: &str) -> bool {
    row.starts_with("@forall(") && row.matches("@forall(").count() > 2 && row.contains('⇒') && ["sin", "cos", "tan"].iter().any(|w| row.contains(w)) && row.split('⇒').next().is_some_and(|g| g.contains('='))
}

/// 整数の文字を動く、虚数単位のある積分の等式 $\forall n\in\mathbb Z\ (n\ne0\Rightarrow\int_0^\pi e^{inx}dx=0)$ の反例。小さい番号を順に入れる
pub(super) fn whole_numbers(row: &str, params: &Params) -> Option<Found> {
    if !row.starts_with("@forall(") || !row.contains("@int(") || row.matches('=').count() != 1 || row.contains(['<', '>', '≤', '≥', '⦃', '∞']) {
        return None;
    }
    let (mut names, mut f) = (Vec::new(), formula(row)?);
    let mut given = Vec::new();
    let (l, r) = loop {
        f = match f {
            Formula::Quant { exists: false, var, range: Some(s), body } if matches!(*s, SetE::Numbers('ℤ' | 'ℕ')) => {
                names.push((var, matches!(*s, SetE::Numbers('ℤ'))));
                *body
            }
            Formula::Implies(a, b) => {
                given.push(*a);
                *b
            }
            Formula::Chain(c) => {
                let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
                break (l.clone(), r.clone());
            }
            _ => return None,
        };
    };
    if names.is_empty() || names.len() > 2 || !crate::parser::uses_i(&l) && !crate::parser::uses_i(&r) {
        return None;
    }
    let values = Values { names: names.iter().map(|n| n.0.clone()).collect(), params, slow: std::cell::Cell::new(0) };
    let tests = given.iter().map(|g| Test::new(g, &values)).collect::<Option<Vec<_>>>()?;
    let number = |e: &Expr, p: &[f64]| {
        let e = e.substitute(&|v: &str| values.names.iter().position(|n| n == v).map(|k| Expr::Num(p[k])));
        let program = Program::compile_with(&crate::expand::expand(&e, params).ok()?, &[], params).ok()?;
        let mut out = [Complex64::new(0.0, 0.0)];
        program.eval_batch(&[], &mut out);
        out[0].is_finite().then_some(out[0])
    };
    let points: Vec<Vec<f64>> = if names.len() == 1 { vec![vec![1.0], vec![2.0], vec![3.0]] } else { vec![vec![1.0, 2.0], vec![2.0, 1.0], vec![1.0, 1.0], vec![1.0, 3.0]] };
    points.into_iter().filter(|p| tests.iter().all(|t| t.given(&values, p))).find_map(|p| {
        let (a, b) = (number(&l, &p)?, number(&r, &p)?);
        let at = values.names.iter().zip(&p).map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), num_text(*v))).collect::<Vec<_>>().join("、");
        ((a - b).norm() > 1e-3 * (1.0 + a.norm().max(b.norm()))).then(|| Found { kind: format!("成り立たない（偽）。反例: {at}（両辺の差の大きさ {}）", num_text((a - b).norm())), used: Vec::new() })
    })
}
