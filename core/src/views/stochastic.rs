//! 確率積分（文書 41 の CG5）: ブラウン運動の道に沿った積分を、伊藤とストラトノビッチを分けて計算する。
//!
//! | 書き方 | 届く文 | [`open`] が直した文 |
//! |---|---|---|
//! | $\int_0^TW_t\,dW_t$ | `@ito(t,W,0,T)(W_(t))` | 同じ |
//! | $\int_0^TW_t\circ dW_t$ | `@strat(t,W,0,T)(W_(t))` | 同じ |
//! | $\int_0^T2W\,dW$・$\int_0^T2W\circ dW$ | `@int(W,0,T)(2W)`・`@int(W,0,T)(2W∘)` | `@ito(t,W,0,T)(2W)`・`@strat(…)(2W)` |
//! | $\int_0^TW_t\,dt$ | `@int(t,0,T)(W_(t))` | `@dtint(t,0,T)(W_(t))` |
//! | $[W]_T$・$[W,B]_T$・$\langle W\rangle_T$ | `@class(W,T)` など | `@qvar(W,W,T)` |
//! | $W_T$ | `{W_T}` | `W_(T)` |
//!
//! # $W$ が何か
//!
//! 宣言の行 $W_t\sim\mathrm{Brown}$・確率微分方程式の $dW_t$ のどちらかがあれば、それ。どちらも無く、$W$（$B$ は $dB_t$ と時刻を付けて書いたとき）を
//! ほかの行・スライダーが決めていなければ、標準ブラウン運動とみて、宣言の行を隠れて足す。決めてあれば、そちらが勝つ（仕事 $W$ など）
//!
//! # 値・等式・平均
//!
//! 1 本の道の値は、道の表（[`super::sde`]）に量 $dI=f\,dW$ を足して計算する。だから $P(I>1)$・分布の絵・$y=\int_0^x$ など、乱数の行の機能がそのまま使える。
//! 等式と平均は、道の数値を使わずに、標準形（[`form`]）で決める。方程式の過程・2 つ以上のブラウン運動の等式は [`paths`]、分布の行と ∞ までの積分は [`normal`]。
//! 相関 ρ のブラウン運動の組は `(W_(t),B_(t))∼{Brown}(rho)`（[`correlated`]）。$d(W_t^3)=\dots$ の行は [`differentials`]、分割の和の極限は [`limits`]、柱の図は [`picture`]。
//! テストは `core/tests/stochastic.rs`

use std::cell::Cell;
use std::rc::Rc;

use super::random::{self, num, rand_node, short};
use super::sde::{self, meaning_of, state_letter, Integral, Kind, Meaning, PATH};
use super::{matching, split_args, split_outside, Row, Shaped};
use crate::diff::sub;
use crate::eval::Params;
use crate::expand::{current_defs, Expander, Val};
use crate::functions::Func;
use crate::parser::Expr;
use crate::scene::{Act, Action, Scene};

mod differentials;
mod form;
mod limits;
mod normal;
mod paths;
mod picture;
mod sums;

use form::{Reached, Verdict, OUTER};
pub(super) use limits::closed_integral;

/// 積分の中の時刻の、展開の間の名前（スライダー t と分ける）
const INSIDE: &str = "sdetime";

/// 2 乗が積分できないときの文
const ENDLESS: &str = "中身の 2 乗の平均が積分できません（∫E[f²]dt = ∞）。平均 0・等長性の成り立つ確率積分にならないので、値を答えません";
const UNSURE: &str = "中身の 2 乗の平均が積分できるか（∫E[f²]dt < ∞）を示せないので、平均は答えません（標本の平均は、有限でないときも数を出してしまうため）";

// ---------------------------------------------------------------------------
// 行の文を直す
// ---------------------------------------------------------------------------

/// ブラウン運動を隠れて足すときの宣言の行
fn declaration(name: &str) -> String {
    format!("{name}∼{{Brown}}")
}

/// 確率積分かもしれない文か（字の並びだけの、早い見分け）
fn maybe(l: &str) -> bool {
    l.contains("@ito(") || l.contains("@strat(") || l.contains("dW") || l.contains("dB_(") || l.contains("@int(W,") || l.contains('∼') && sde::wieners(l).is_some() || l.trim_start().starts_with('d') && l.contains("_(t)")
}

/// 名前 `n` を、利用者がほかの行・スライダーで決めているか
fn decided(n: &str, lines: &[&str], params: &Params) -> bool {
    let left = |l: &str| l.split(['=', '∼', '⇔']).next().map(|h| super::unwritten(h.split('(').next().unwrap_or("").trim().trim_end_matches('_')));
    params.contains_key(n) || lines.iter().any(|l| l.contains(['=', '∼', '⇔']) && left(l).as_deref() == Some(n))
}

/// 微分の記号 $dW_t$ が、ほかの行の中（方程式の行でなく）に、時刻を付けて書いてあるか
fn differential_of(l: &str, n: &str) -> bool {
    n == "W" && l.starts_with("d(") && l.contains("W_(t)") || l.contains(&format!("d{n}_(t)")) || l.contains(&format!("d {n}_(t)")) || n == "W" && (l.contains("dW dW") || l.contains("(dW)^(2)"))
}

/// 微分の等式 $d(W_t^3)=\dots$ の行か（関数 d の定義と読まないため）
pub(super) fn is_differential(l: &str) -> bool {
    l.trim_start().starts_with("d(") && l.contains("_(t)") && l.contains('=')
}

/// 相関 ρ のブラウン運動の組の宣言 `(W_(t),B_(t))∼{Brown}(rho)` の、2 つの名前と ρ の文
fn correlated(line: &str) -> Option<([String; 2], String)> {
    let (left, right) = line.split_once('∼')?;
    let right = right.trim();
    // `\mathrm{Brown}` は括弧の無い `Brown` で届く
    let word = ["{Brown}", "{Brownian}", "{Wiener}", "{BM}", "Brownian", "Brown", "Wiener", "BM"].iter().find_map(|w| right.strip_prefix(w))?.trim();
    let rho = word.strip_prefix('(')?.strip_suffix(')')?.trim();
    let left = left.trim();
    let left = left.strip_prefix('(').and_then(|l| l.strip_suffix(')')).filter(|l| l.contains(',')).unwrap_or(left);
    let names = split_args(left)?.iter().map(|a| super::unwritten(a.text.trim().trim_end_matches("_(t)"))).collect::<Vec<_>>();
    let fine = |n: &String| n.chars().count() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase());
    let [a, b] = <[String; 2]>::try_from(names).ok()?;
    (a != b && fine(&a) && fine(&b) && !rho.is_empty()).then(|| ([a, b], rho.to_string()))
}

/// 相関のある組の宣言を、教科書の作り方 $dB=\rho\,dW+\sqrt{1-\rho^2}\,dZ$（$Z$ は $W$ と独立）の 2 行に
fn spelled_out(line: &str, all: &[String]) -> Option<[String; 2]> {
    let ([a, b], rho) = correlated(line)?;
    let used = |n: &str| all.iter().any(|l| crate::generic::uses(l, n) || l.contains(&format!("d{n}_(")));
    let z = ["Z", "U", "V", "Q"].into_iter().find(|n| *n != a && *n != b && !used(n)).unwrap_or("Z");
    Some([format!("{a}_(t),{z}_(t)∼{{Brown}}"), format!("d{b}_(t)=({rho}) d{a}_(t)+sqrt(1-({rho})^(2)) d{z}_(t),{b}_0=0")])
}

/// 式の一覧の行 `src` と、これから読む行 `rows` の書き方をそろえる。過程が 1 つも無ければ `None`
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if src.lines().chain(rows.iter().map(String::as_str)).any(|l| correlated(l).is_some()) {
        let all: Vec<String> = src.lines().map(String::from).chain(rows.iter().cloned()).collect();
        // 読む行が一覧に無ければ（書いている途中）、その宣言も足す
        let mut lines: Vec<String> = Vec::new();
        for l in &all[..all.len() - rows.len()] {
            match spelled_out(l, &all) {
                Some(two) => lines.extend(two),
                None => lines.push(l.clone()),
            }
        }
        for r in rows.iter_mut() {
            let (Some(([a, b], _)), Some(two)) = (correlated(r), spelled_out(r, &all)) else { continue };
            two.into_iter().for_each(|l| if !lines.contains(&l) { lines.push(l) });
            // 宣言の行の絵は、2 つの道
            *r = format!("({a}_(t),{b}_(t))");
        }
        let made = lines.join("\n");
        return open(&made, rows, params).or(Some(made));
    }
    let own: Vec<String> = rows.to_vec();
    let lines: Vec<&str> = src.lines().chain(own.iter().map(String::as_str)).map(str::trim).filter(|l| !l.is_empty()).collect();
    if !lines.iter().any(|l| maybe(l)) {
        return None;
    }
    let (mut states, mut noises) = sde::named_processes(&lines);
    // スライダー・ほかの行で決めた名前は、方程式の右辺に dW_t と書いてあっても、そちら
    let declared: Vec<String> = lines.iter().filter_map(|l| sde::wieners(l)).flatten().collect();
    states.retain(|n| !params.contains_key(n));
    noises.retain(|n| !params.contains_key(n) && (declared.contains(n) || !decided(n, &lines, params)));
    let mut wanted: Vec<String> = Vec::new();
    for l in &lines {
        for op in ["@ito(", "@strat("] {
            wanted.extend(l.match_indices(op).filter_map(|(k, _)| Some(l[k + op.len()..].split(',').nth(1)?.trim().to_string())));
        }
        if l.contains("@int(W,") {
            wanted.push("W".into());
        }
        wanted.extend(["W", "B"].iter().filter(|n| differential_of(l, n)).map(|n| n.to_string()));
    }
    wanted.sort();
    wanted.dedup();
    let plain = |n: &str| n.starts_with(['W', 'B']) && n[1..].bytes().all(|b| b.is_ascii_digit());
    let hidden: Vec<String> = wanted.into_iter().filter(|n| plain(n) && !states.contains(n) && !noises.contains(n) && !decided(n, &lines, params)).collect();
    let names: Vec<String> = states.into_iter().chain(noises).chain(hidden.iter().cloned()).collect();
    if names.is_empty() {
        return None;
    }
    rows.iter_mut().for_each(|r| *r = rewritten(r, &names, params));
    let mut out: Vec<String> = src.lines().map(|l| rewritten(l, &names, params)).collect();
    out.extend(hidden.iter().map(|n| declaration(n)));
    Some(out.join("\n"))
}

/// 1 行の文の、過程の名前 `names` の書き方を直す
fn rewritten(line: &str, names: &[String], params: &Params) -> String {
    let c: Vec<char> = line.chars().collect();
    let starts = |k: usize, t: &str| t.chars().enumerate().all(|(j, t)| c.get(k + j) == Some(&t));
    let text = |a: usize, b: usize| c[a..b].iter().collect::<String>();
    let again = |t: &str| rewritten(t, names, params);
    let known = |n: &str| names.iter().any(|m| m == n);
    // 名前の引数の並び `W,B,T` → 2 つの過程と時刻
    let bracket = |args: Vec<String>, at: Option<String>| -> Option<String> {
        let (pair, at) = match at {
            Some(t) => (args, t),
            None => {
                let (t, rest) = args.split_last()?;
                (rest.to_vec(), t.clone())
            }
        };
        let (a, b) = match pair.as_slice() {
            [a] => (a, a),
            [a, b] => (a, b),
            _ => return None,
        };
        (known(a) && known(b)).then(|| format!("@qvar({a},{b},{at})"))
    };
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        if starts(k, "@int(") {
            let made = (|| {
                let open = k + 4;
                let close = matching(&c, open)?;
                let args: Vec<String> = split_args(&text(open + 1, close))?.into_iter().map(|a| a.text.trim().to_string()).collect();
                let from = (close + 1..c.len()).find(|j| c[*j] != ' ').filter(|j| c[*j] == '(')?;
                let end = matching(&c, from)?;
                let [v, a, b] = args.as_slice() else { return None };
                let body = text(from + 1, end);
                let (a, b) = (again(a), again(b));
                if known(v) {
                    let trimmed = body.trim_end();
                    let (op, inside) = trimmed.strip_suffix('∘').map_or(("ito", trimmed), |t| ("strat", t));
                    // 中身に W_s と書いてあれば、その文字が時刻
                    let time = names.iter().flat_map(|n| inside.match_indices(&format!("{n}_(")).map(|(j, s)| inside[j + s.len()..].chars()).collect::<Vec<_>>()).find_map(|mut t| {
                        let (l, next) = (t.next()?, t.next()?);
                        (l.is_ascii_lowercase() && next == ')').then_some(l)
                    });
                    let inside = if inside.trim().is_empty() { "1".to_string() } else { again(inside) };
                    return Some((format!("@{op}({},{v},{a},{b})({inside})", time.unwrap_or('t')), end + 1));
                }
                let path = v.chars().count() == 1 && names.iter().any(|n| body.contains(&format!("{n}_({v})")));
                path.then(|| (format!("@dtint({v},{a},{b})({})", again(&body)), end + 1))
            })();
            if let Some((t, next)) = made {
                out.push_str(&t);
                k = next;
                continue;
            }
        }
        // [W]_1 は、作用素の行列の左上 [D]_4（文書 37 の LN7）と同じ書き方なので、`{repr}` の印でも来る。W が過程のときだけ 2 次変分
        if let Some(open) = ["@class(", "{repr}(", "{repr} ("].iter().find(|t| starts(k, t)).map(|t| k + t.chars().count() - 1) {
            let made = matching(&c, open).and_then(|e| Some((bracket(split_args(&text(open + 1, e))?.into_iter().map(|a| a.text.trim().to_string()).collect(), None)?, e + 1)));
            if let Some((t, next)) = made {
                out.push_str(&t);
                k = next;
                continue;
            }
        }
        if c[k] == '{' {
            if let Some(end) = c[k..].iter().position(|c| *c == '}').map(|j| k + j) {
                let word = text(k + 1, end);
                // ⟨W⟩_T
                if let Some(at) = word.strip_prefix("gen_").filter(|_| c.get(end + 1) == Some(&'(')) {
                    let made = matching(&c, end + 1).and_then(|e| Some((bracket(split_args(&text(end + 2, e))?.into_iter().map(|a| a.text.trim().to_string()).collect(), Some(at.into()))?, e + 1)));
                    if let Some((t, next)) = made {
                        out.push_str(&t);
                        k = next;
                        continue;
                    }
                }
                if let Some(made) = Some(&word).filter(|w| *w == "gen" && starts(end + 1, "_(")).and_then(|_| {
                    let close = matching(&c, end + 2)?;
                    let e = matching(&c, close + 1).filter(|_| c.get(close + 1) == Some(&'('))?;
                    Some((bracket(split_args(&text(close + 2, e))?.into_iter().map(|a| a.text.trim().to_string()).collect(), Some(text(end + 3, close)))?, e + 1))
                }) {
                    out.push_str(&made.0);
                    k = made.1;
                    continue;
                }
                // {W_T} は時刻 T の値（同じ名前のスライダーがあれば、そちら）
                if let Some((n, at)) = word.split_once('_').filter(|(n, at)| known(n) && !at.is_empty() && at.chars().all(char::is_alphabetic)) {
                    if !params.contains_key(&word) {
                        out.push_str(&format!("{n}_({at})"));
                        k = end + 1;
                        continue;
                    }
                }
                out.push_str(&text(k, end + 1));
                k = end + 1;
                continue;
            }
        }
        out.push(c[k]);
        k += 1;
    }
    out
}

// ---------------------------------------------------------------------------
// 式の中の値
// ---------------------------------------------------------------------------

thread_local! {
    /// 決めていない文字（T など）を残したまま、式の意味だけを読んでいる間
    static LENIENT: Cell<bool> = const { Cell::new(false) };
}

/// 時刻のスライダーを、数にせず文字のまま残すか（等式を、どの値でも成り立つかまで調べるため）
pub(super) fn keeps_letters() -> bool {
    LENIENT.get()
}

fn leniently<T>(f: impl FnOnce() -> T) -> T {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            LENIENT.set(self.0);
        }
    }
    let _back = Back(LENIENT.replace(true));
    f()
}

/// 時刻 `at` の、表の量の値の節
fn node((id, column): (u64, usize), at: Expr) -> Val {
    Val::S(rand_node(vec![num(PATH as f64), num(id as f64), num(column as f64), num(0.0), num(0.0), at, random::sample_expr()]))
}

/// `@ito(t,W,a,b)(f)`: $\int_a^bf\,dW$
pub(crate) fn ito(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    along(x, Kind::Ito, args)
}

/// `@strat(t,W,a,b)(f)`: $\int_a^bf\circ dW$
pub(crate) fn strat(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    along(x, Kind::Strat, args)
}

fn along(x: &mut Expander, kind: Kind, args: &[Expr]) -> Result<Val, String> {
    let [Expr::Var(v), Expr::Var(by), a, b, body] = args else { return Err("確率積分は ∫_0^T f(W_t, t) dW_t の形で書いてください".into()) };
    if !x.defs.views.get(by).is_some_and(sde::is_process) {
        return Err(format!("{by} が何の過程か決まっていません（{by}_t ∼ Brown か、確率微分方程式 d{by}_t = … の行を足してください）"));
    }
    // 時刻の無い W は、その時刻の W_t
    let names: Vec<String> = x.defs.views.iter().filter(|c| sde::is_process(c)).flat_map(|c| c.names.clone()).filter(|n| n != v).collect();
    let body = timed(body, v, &names);
    integral(x, kind, by, v, a, b, &body)
}

/// 時刻の無い過程の名前を、時刻 `v` の値に。中の確率積分の「何で積むか」の名前は変えない（中身は、その積分の時刻で直す）
fn timed(e: &Expr, v: &str, names: &[String]) -> Expr {
    e.rewrite(&|n| match n {
        Expr::Var(w) if names.contains(w) => Some(Expr::Index { name: w.clone(), index: Box::new(Expr::Var(v.into())) }),
        Expr::Binder { op, var, args, body } if matches!(op.as_str(), "ito" | "strat") => {
            let args = args.iter().enumerate().map(|(k, a)| if k == 0 { a.clone() } else { timed(a, v, names) }).collect();
            Some(Expr::Binder { op: op.clone(), var: var.clone(), args, body: body.clone() })
        }
        Expr::Op { op, args } if op == "qvar" => Some(Expr::Op { op: op.clone(), args: args.iter().enumerate().map(|(k, a)| if k < 2 { a.clone() } else { timed(a, v, names) }).collect() }),
        _ => None,
    })
}

/// `@dtint(t,a,b)(f)`: 道に沿った $\int_a^bf(W_t,t)\,dt$。座標の入った中身などは、今までの積分で
pub(crate) fn dtint(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [Expr::Var(v), a, b, body] = args else { return Err("内部エラー: 時間の積分の形".into()) };
    match integral(x, Kind::Time, "", v, a, b, body) {
        Err(_) if !LENIENT.get() => x.val(&Expr::Binder { op: "int".into(), var: v.clone(), args: vec![a.clone(), b.clone()], body: Box::new(body.clone()) }),
        r => r,
    }
}

/// `@qvar(X,Y,T)`: 2 次変分 $[X,Y]_T$（$X$・$Y$ がどちらもブラウン運動なら、同じ名前で $T$、違う名前で 0）
pub(crate) fn qvar(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [Expr::Var(a), Expr::Var(b), at] = args else { return Err("2 次変分は [W]_T・[X, Y]_T の形で書いてください".into()) };
    crate::expand::note_used(a);
    crate::expand::note_used(b);
    let at = x.scalar(at)?;
    if sde::is_noise(a) && sde::is_noise(b) {
        return Ok(Val::S(if a == b { at } else { num(0.0) }));
    }
    let body = sde::bracket(a, b, x.params)?;
    let of = Rc::new(Integral { kind: Kind::Time, by: String::new(), body, from: num(0.0), inner: Vec::new() });
    Ok(node(sde::integral_paths(&of, x.params, LENIENT.get())?, at))
}

fn integral(x: &mut Expander, kind: Kind, by: &str, v: &str, a: &Expr, b: &Expr, body: &Expr) -> Result<Val, String> {
    let body = x.scalar(&body.substitute(&|n| (n == v).then(|| Expr::Var(INSIDE.into()))))?;
    let (from, to) = (x.scalar(a)?, x.scalar(b)?);
    if !by.is_empty() {
        crate::expand::note_used(by);
    }
    // 道の値の節を、時刻 t の過程の文字に
    let mut inner: Vec<(String, Rc<Integral>)> = Vec::new();
    let mut wrong = None;
    let found = form::nodes(&body);
    let mut table: Vec<(Expr, Expr)> = Vec::new();
    for n in found {
        let Some((what, at, name)) = meaning_of(&n) else { continue };
        if *at != Expr::Var(INSIDE.into()) {
            wrong = Some("確率積分の中身には、積む時刻と同じ時刻の値（W_t）だけを書けます（先の時刻の値 W_T が入ると、伊藤の積分になりません。積分の外に出してください）");
            continue;
        }
        let letter = match what {
            Meaning::Integral(i) => {
                let name = format!("inner{}", crate::timing::digest(&[&i]));
                if !inner.iter().any(|k| k.0 == name) {
                    inner.push((name.clone(), i));
                }
                name
            }
            _ => name,
        };
        table.push((n.clone(), Expr::Var(state_letter(&letter))));
    }
    if let Some(e) = wrong {
        return Err(e.into());
    }
    let body = body.rewrite(&|e| table.iter().find(|t| t.0 == *e).map(|t| t.1.clone()));
    if !form::only_paths(&body) {
        return Err("確率積分の中身に、ほかの乱数は使えません".into());
    }
    if matches!(body, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
        return Err("確率積分の中身は、数 1 つの式にしてください（成分ごとに書く）".into());
    }
    let body = body.substitute(&|n| match n {
        "t" => Some(Expr::Var(OUTER.into())),
        INSIDE => Some(Expr::Var("t".into())),
        _ => None,
    });
    let lenient = LENIENT.get();
    if !lenient {
        if let (Some(p), Some(q)) = (random::constant(&from, x.params), random::constant(&to, x.params)) {
            if q < p {
                return Err(format!("積分の上の端は、下の端以上にしてください（今は {} から {}）", short(p), short(q)));
            }
        }
        if body.uses_var(OUTER) {
            return Err("確率積分の中身に、積分の端の文字は使えません（端で変わらない部分に分けて、外に出してください）".into());
        }
    }
    let of = Rc::new(Integral { kind, by: by.into(), body, from, inner });
    Ok(node(sde::integral_paths(&of, x.params, lenient)?, to))
}

// ---------------------------------------------------------------------------
// 平均・分散（random/moments.rs と random/closed.rs から）
// ---------------------------------------------------------------------------

/// 何の値か
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum What {
    Mean,
    Var,
    Cov,
}

fn found(what: What, parts: &[&Expr], params: &Params) -> Reached {
    match (what, parts) {
        (What::Mean, [e]) => form::moment(e, false, params),
        (What::Var, [e]) => form::moment(e, true, params),
        (What::Cov, [a, b]) => form::covariance(a, b, params),
        _ => Reached::No,
    }
}

/// 道の値だけの式の平均・分散・共分散と、正確な式から出したか。有限と言えなければ誤り、この方法で求められなければ `None`
pub(super) fn known(what: What, parts: &[&Expr], params: &Params) -> Option<Result<(f64, bool), String>> {
    match found(what, parts, params) {
        Reached::Found(f) => Some(Ok((f.value, f.form.is_some()))),
        Reached::Endless => Some(Err(ENDLESS.into())),
        Reached::Unsure => Some(Err(UNSURE.into())),
        Reached::No => None,
    }
}

/// [`known`] の式（厳密値の欄）
pub(super) fn closed(what: What, parts: &[&Expr], params: &Params) -> Option<Expr> {
    match found(what, parts, params) {
        Reached::Found(f) => f.form,
        _ => None,
    }
}

/// 厳密値の欄: 確率積分の行は、標本で変わる値・真偽なので、式の下を見るように言う。標本で変わらない値（$[W]_T$）は、その式
pub(crate) fn report(source: &str, params: &Params) -> Option<crate::exact::Report> {
    use crate::exact::{Outcome, Report};
    let defs = current_defs();
    let said = |t: &str| Some(Report::new(Outcome::NotFound(t.into())));
    if !defs.views.iter().any(sde::is_process) || !written(source) && !differentials::shaped(source) {
        return None;
    }
    if source.contains('=') && !defs.views.iter().any(|c| c.line.trim() == source.trim()) || differentials::shaped(source) {
        return said("答えは式の下に書きました");
    }
    let text = random::spoken(source, source, params).unwrap_or_else(|| source.to_string());
    if ["@mean(", "@var(", "@cov(", "@corr(", "@prob("].iter().any(|n| text.contains(n)) {
        return None;
    }
    let e = crate::parser::parse_with(source, &crate::expand::names()).ok()?;
    let e = opened(&e, params).ok()?;
    if random::random(&e) || !form::nodes(&e).is_empty() {
        return said("標本の道ごとに変わる値なので、1 つの厳密値はありません。平均と分散は E[…]・V[…] の行で出ます");
    }
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    let (t, a) = crate::exact::vanish::expr_with(&e, params, &vars).ok()?;
    let t = crate::exact::vanish::simple(&t, &a);
    let style = |input| crate::exact::latex::Style { decimal: false, input };
    let mut rep = Report::new(Outcome::Found(t.clone()));
    rep.latex = crate::exact::latex::to_latex(&t, &style(false));
    rep.input_latex = crate::exact::latex::to_latex(&t, &style(true));
    Some(rep)
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 確率積分の命令のある文か
fn written(text: &str) -> bool {
    ["@ito(", "@strat(", "@qvar(", "@dtint("].iter().any(|n| text.contains(n))
}

/// 式を、標本の全部で展開する（決めていない文字は残す）
fn opened(e: &Expr, params: &Params) -> Result<Expr, String> {
    leniently(|| random::all(|| crate::expand::expand(e, params))).map_err(random::explain)
}

/// 標本 `k` 本目の道での値（決めていない文字があれば `None`）
fn on_path(e: &Expr, k: u64, params: &Params) -> Option<f64> {
    random::constant(&e.substitute(&|n| random::is_sample(n).then(|| num(k as f64))), params)
}

/// 行を直してから読む: 平均の書き方と、分割の和の極限
fn parsed(row: &Row, text: &str, notes: &mut Vec<String>) -> Result<Expr, String> {
    let defs = current_defs();
    let text = random::spoken(text, row.source, row.params).unwrap_or_else(|| text.to_string());
    let e = crate::parser::parse_with(&text, &crate::expand::names()).map_err(|e| e.to_string())?;
    drop(defs);
    limits::opened(&e, row.params, notes)
}

/// 等式の行の、道の入らない積分 $\int_0^Tt\,dt$ を、式のまま計算する（数値の積分にすると、文字の端の等式が決められないため）
fn integrated(e: &Expr, params: &Params) -> Expr {
    e.rewrite(&|n| {
        let Expr::Binder { op, var, args, body } = n else { return None };
        let [a, b] = args.as_slice() else { return None };
        if op != "int" {
            return None;
        }
        let body = body.substitute(&|v| (v == var).then(|| Expr::Var(INSIDE.into())));
        let all = [&body, a, b].map(|e| opened(e, params));
        let [Ok(body), Ok(a), Ok(b)] = all else { return None };
        limits::time_integral(&body, INSIDE, &a, &b, params)
    })
}

/// 確率積分の行（[`super::SHAPES`]）
pub fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    let defs = current_defs();
    let mine = written(text);
    if mine && text.contains('∼') {
        return Ok(normal::row(row)?.map_or(Shaped::No, Shaped::Scene));
    }
    if text.contains(['∼', '⇔', '<', '>', '≤', '≥', '∈']) || !defs.views.iter().any(sde::is_process) || defs.views.iter().any(|c| c.line.trim() == text && sde::is_process(c)) {
        return Ok(Shaped::No);
    }
    if let Some(s) = differentials::row(row)? {
        return Ok(Shaped::Scene(s));
    }
    let limit = text.contains("@lim(") && text.contains("@sum(");
    let Some(sides) = split_outside(text, '=') else { return Ok(Shaped::No) };
    if !mine && !limit && sides.len() != 2 || sides.iter().any(|s| s.text.trim().is_empty()) {
        return Ok(Shaped::No);
    }
    let mut notes = Vec::new();
    match sides.as_slice() {
        [e] => {
            let e = match parsed(row, &e.text, &mut notes) {
                Ok(e) => e,
                Err(e) if mine || !notes.is_empty() => return Err(e),
                Err(_) => return Ok(Shaped::No),
            };
            if !mine && notes.is_empty() {
                return Ok(Shaped::No);
            }
            value(row, &e, notes)
        }
        [a, b] => {
            let name = super::unwritten(a.text.trim());
            let named = defs.views.get(&name).is_some_and(|c| c.line.trim() == text);
            if named && (mine || limit) {
                let e = parsed(row, &b.text, &mut notes)?;
                return value(row, &e, notes);
            }
            // 方程式で決めた X の、時刻 T の値 X_T = e^{W_T − T/2} は、数列の定義でなく等式（文書 41 の CG9）
            let timed = |t: &str| defs.views.iter().filter(|c| sde::is_process(c)).flat_map(|c| &c.names).any(|n| t.trim().strip_prefix(n.as_str()).and_then(|r| r.strip_prefix("_(")?.strip_suffix(')')).is_some_and(|r| r.len() == 1 && r.starts_with(|c: char| c.is_ascii_alphabetic())));
            if timed(&a.text) && defs.views.iter().filter(|c| sde::is_process(c)).flat_map(|c| &c.names).any(|n| b.text.contains(&format!("{n}_("))) {
                return equality(row, [&a.text, &b.text], true, notes);
            }
            // 名前 1 つの左辺（y = …・スライダー）は、今までの道
            if crate::equation::coord_index(&name).is_some() || !mine && !limit && row.params.contains_key(&name) || crate::parser::assigns(text, &name) {
                return Ok(Shaped::No);
            }
            equality(row, [&a.text, &b.text], mine || limit, notes)
        }
        _ => Ok(Shaped::No),
    }
}

/// 値の行（積分 1 つなら柱の図、時刻 t が残れば道の図）。ほかは、乱数の行の分布の絵へ
fn value(row: &Row, e: &Expr, notes: Vec<String>) -> Result<Shaped, String> {
    let all = random::all(|| crate::expand::expand(e, row.params)).map_err(random::explain)?;
    let free = random::free_vars(&all, row.params);
    let whole = meaning_of(&all).filter(|m| matches!(&m.0, Meaning::Integral(i) if i.kind != Kind::Time));
    let mut s = if free.is_empty() {
        match whole {
            Some((Meaning::Integral(_), at, _)) if at.infinity_sign() == Some(1) => normal::endless(row, &opened(e, row.params)?)?,
            Some((Meaning::Integral(i), at, _)) => picture::scene(row, &all, &i, at)?,
            _ if notes.is_empty() => return Ok(Shaped::No),
            _ => {
                let k = random::single_sample().unwrap_or_else(|| row.settings.number("sample", 1.0).max(1.0) as u64 - 1);
                let v = on_path(&all, k, row.params).ok_or("この極限の値を計算できません")?;
                let which = if random::random(&all) { format!("（標本 {} 本目の道）", k + 1) } else { String::new() };
                Scene::new(format!("値 {}{which}", short(v)))
            }
        }
    } else if free == ["t"] && random::random(&all) && !form::nodes(&all).is_empty() {
        sde::drawn(row, &[all], 0, "時刻 t までの積分の道", false)?
    } else if let Some(e) = free.iter().find(|v| crate::equation::coord_index(v).is_none()).and_then(|_| crate::eval::param_error_in(&all, &["x", "y", "z", "t"], row.params)) {
        return Err(e);
    } else {
        return Ok(Shaped::No);
    };
    notes.into_iter().for_each(|n| s.note(n));
    hidden_note(&mut s);
    Ok(Shaped::Scene(s))
}

/// 宣言の行が無い $W$ を、標準ブラウン運動とみたことと、行を足すボタン
fn hidden_note(s: &mut Scene) {
    let defs = current_defs();
    // 隠れて足した宣言は、一覧の終わりにある
    let lines = defs.views.lines();
    for n in ["W", "B"] {
        let own = declaration(n);
        if defs.views.get(n).is_some_and(|c| c.line == own) && lines.iter().rev().take(2).any(|l| *l == own) {
            s.note(format!("{n} は標準ブラウン運動とみました（{n} をほかの行で決めれば、そちらを使います）"));
            s.actions.push(Action { label: format!("{n} の行を足す"), what: Act::AddRows(vec![format!("{n}_t\\sim\\operatorname{{Brown}}")]) });
        }
    }
}

/// 平均・分散の命令を、記号のままの値の式に直す。求められないものがあれば `None`
fn resolved(e: &Expr, params: &Params) -> Option<Expr> {
    let failed = Cell::new(false);
    let out = e.rewrite(&|n| {
        let Expr::Op { op, args } = n else { return None };
        let centred = match (op.as_str(), args.len()) {
            ("mean", 1) => false,
            ("var", 1) | ("cov", 2) => true,
            _ => return None,
        };
        let open: Option<Vec<Expr>> = args.iter().map(|a| opened(a, params).ok()).collect();
        let Some(open) = open else {
            failed.set(true);
            return None;
        };
        if open.iter().all(|e| form::nodes(e).is_empty()) {
            return None;
        }
        let mut refs: Vec<&Expr> = open.iter().collect();
        if op == "var" {
            refs.push(&open[0]);
        }
        let by_isometry = || -> Option<Expr> {
            // 端が ∞ の積分など: 等長性の ∫f² dt を、厳密な数に
            let Reached::Found(f) = (if centred { form::covariance(refs[0], refs[1], params) } else { form::moment(refs[0], false, params) }) else { return None };
            match crate::limits_state::eval::of_expr(&f.form?, params, crate::limits_state::eval::WORK).0 {
                Ok(crate::limits_state::State::Value(t)) if t.is_number() => crate::parser::parse_with(&crate::exact::latex::to_engine(&t), &[]).ok(),
                _ => None,
            }
        };
        match form::symbolic(&refs, centred, params, false).or_else(|_| form::symbolic(&refs, centred, params, true)).map(|v| v.1).or_else(|_| by_isometry().ok_or(())) {
            Ok(e) => Some(e),
            Err(()) => {
                failed.set(true);
                None
            }
        }
    });
    (!failed.get()).then_some(out)
}

/// 等式の行
fn equality(row: &Row, sides: [&str; 2], mine: bool, mut notes: Vec<String>) -> Result<Shaped, String> {
    let mut all = Vec::new();
    let mut averaged = false;
    for t in sides {
        let e = match parsed(row, t, &mut notes) {
            Ok(e) => e,
            Err(e) if mine => return Err(e),
            Err(_) => return Ok(Shaped::No),
        };
        random::walk(&e, &mut |n| {
            averaged |= matches!(n, Expr::Op { op, .. } if matches!(op.as_str(), "mean" | "var" | "cov"));
            averaged
        });
        // 記号で求められない平均は、値を並べる今までの行（`random::equality`）へ
        let Some(e) = resolved(&e, row.params) else { return Ok(Shaped::No) };
        match opened(&integrated(&e, row.params), row.params) {
            Ok(e) => all.push(e),
            Err(e) if mine => return Err(e),
            Err(_) => return Ok(Shaped::No),
        }
    }
    let paths = all.iter().any(|e| !form::nodes(e).is_empty());
    let coordinates = all.iter().flat_map(|e| random::free_vars(e, row.params)).any(|v| crate::equation::coord_index(&v).is_some());
    if coordinates || !mine && !averaged && !paths || all.iter().any(|e| matches!(e, Expr::Tuple(_) | Expr::List(..))) {
        return Ok(Shaped::No);
    }
    let verdict = form::judge(&all[0], &all[1], row.params);
    if !mine && !averaged && verdict == Verdict::Unknown {
        return Ok(Shaped::No);
    }
    // 使ったスライダー
    let mut used = Vec::new();
    all.iter().for_each(|e| e.collect_vars(&mut used));
    let nodes: Vec<Expr> = all.iter().flat_map(form::nodes).collect();
    for i in nodes.iter().filter_map(|n| if let Some((Meaning::Integral(i), ..)) = meaning_of(n) { Some(i) } else { None }) {
        i.body.collect_vars(&mut used);
        i.from.collect_vars(&mut used);
    }
    used.retain(|v| row.params.contains_key(v));
    crate::expand::note_params(&used);
    let sure = if paths { "（どの道でも。確率 0 の例外を除く）" } else { "" };
    let mut s = Scene::new(match &verdict {
        Verdict::Same(false) => format!("成り立つ（真）{sure}"),
        Verdict::Same(true) => format!("成り立つ（真）{sure}。スライダーの今の値で"),
        Verdict::Different(d) if d.is_empty() => "成り立たない（偽）".into(),
        Verdict::Different(d) => format!("成り立たない（偽）。左 − 右 = {d}"),
        Verdict::Endless => return Err(ENDLESS.into()),
        Verdict::Unknown => "真か偽か、この方法では決められません".into(),
    });
    if paths {
        s.note("両辺を、端の値と時間の積分 ∫ g(W_t, t) dt に直して（伊藤の公式）、式のまま比べました");
        let k = row.settings.number("sample", 1.0).max(1.0) as u64 - 1;
        if let (Some(a), Some(b)) = (on_path(&all[0], k, row.params), on_path(&all[1], k, row.params)) {
            s.note(format!("標本 {} 本目の道: 左 {}、右 {}", k + 1, short4(a), short4(b)));
            s.note(match verdict {
                Verdict::Unknown => "道の数値には刻みの誤差があるので、近くても等しいとは言えません",
                _ => "道の数値は参考です（刻みの幅の誤差を含みます。真偽には使っていません）",
            });
        }
    }
    notes.into_iter().for_each(|n| s.note(n));
    hidden_note(&mut s);
    Ok(Shaped::Scene(s))
}

/// 道の数値（刻みの誤差があるので、有効数字 4 桁）
fn short4(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return short(v);
    }
    let scale = 10f64.powi(3 - v.abs().log10().floor() as i32);
    short((v * scale).round() / scale)
}

/// 中身に使う文字 $W_t$ の、画面の字
fn shown_body(i: &Integral, params: &Params) -> Option<String> {
    let mut vars = Vec::new();
    i.body.collect_vars(&mut vars);
    if vars.iter().any(|v| v.starts_with("sdestate_inner")) {
        return None;
    }
    let e = i.body.substitute(&|v| vars.iter().position(|n| n == v && n.starts_with("sdestate_")).map(|k| Expr::Var(form::held(k))));
    let mut out = form::plain(&e, params)?;
    for (k, n) in vars.iter().enumerate().filter_map(|(k, v)| Some((k, v.strip_prefix("sdestate_")?))) {
        out = out.replace(&form::held(k), &format!("{}_t", crate::expand::screen_name(n)));
    }
    Some(out)
}

/// 差 `a − b` の、標本 `k` 本目の値
fn gap(a: &Expr, b: &Expr, k: u64, params: &Params) -> Option<f64> {
    on_path(&sub(a.clone(), b.clone()), k, params)
}

/// 絶対値などの、なめらかでない関数の無い式か
fn smooth(e: &Expr) -> bool {
    let mut fine = true;
    random::walk(e, &mut |n| {
        fine &= match n {
            Expr::Call(f, _) => matches!(f, Func::Exp | Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Atan | Func::Tanh),
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Neg(_) => true,
            Expr::Bin(crate::parser::BinOp::Pow, _, b) => matches!(**b, Expr::Num(n) if n.fract() == 0.0) || !matches!(**b, Expr::Num(_)),
            Expr::Bin(..) => true,
            _ => false,
        };
        !fine
    });
    fine
}
