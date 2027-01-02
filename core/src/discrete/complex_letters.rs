//! 決めていない文字の恒等式 $e^{it}=\cos t+i\sin t$・$\lvert e^{(2+3i)t}\rvert=e^{2t}$・$(a+bi)(a-bi)=a^2+b^2$ の行（文書 44）。
//!
//! 座標の無い等式は描くものが無いので、前は「座標のどれかを使った式に」の誤りだった。文字は実数（番号の名前 n・k・m は整数、r・R・ρ は正）として:
//!
//! 1. 文字に数を入れて両辺を比べる。違えば、それを反例に「偽」（$\sqrt{t^2}=t$ は t = −0.7）
//! 2. 違わず、両辺を指数関数の式に直した差が、式の計算だけで 0 になれば「真」
//! 3. どちらでもなければ「調べた何組では成り立つ」
//!
//! 偽・未決定と言うのは、$i$ の入った式か、角の文字 $t,\theta,\varphi$ だけの式で、両辺に同じ文字があるか、差がいつも同じ数のとき。
//! $\sin t=\frac12$・$t^2=4$（値を決める式）と、$a+b=2$（スライダーの案内）は、今までのまま。

use num_complex::Complex64 as C;

use super::letters::is_head;
use super::shown;
use crate::eval::{Params, Program};
use crate::exact::assume::{self, Assumptions, Props};
use crate::exact::num;
use crate::exact::term::{add, call, mul, neg, pow, Atom, Term};
use crate::functions::Func;
use crate::parser::{Constant, Expr};
use crate::scene::Scene;
use crate::views::{Row, Shaped};

/// 角・時刻の文字
const ANGLES: [&str; 6] = ["t", "theta", "phi", "varphi", "psi", "tau"];
/// 大きさの文字（正の数として）
const SIZES: [&str; 3] = ["r", "R", "rho"];
/// 整数の文字
const NUMBERS: [&str; 5] = ["n", "k", "m", "j", "l"];

/// 番号の入らない項の和 $\sum_{i=1}^n\frac1n\log_2\frac1n$ は、項の数（端が 1 から番号の文字まで）の倍
pub(super) fn constant_sums(e: &Expr) -> Expr {
    e.rewrite(&|x| {
        let Expr::Binder { op, var, args, body } = x else { return None };
        let [Expr::Num(lo), hi @ Expr::Var(n)] = args.as_slice() else { return None };
        // 空の和にならない: 番号の文字は自然数で、下の端は 1
        (op == "sum" && *lo == 1.0 && NUMBERS.contains(&n.as_str()) && !body.uses_var(var)).then(|| crate::diff::mul(hi.clone(), constant_sums(body)))
    })
}

pub(super) fn identity(row: &Row, sides: &[Expr]) -> Option<Shaped> {
    let opened: Vec<Expr> = sides.iter().map(constant_sums).collect();
    if opened != sides {
        return identity(row, &opened);
    }
    let params = row.params;
    let definition = |e: &Expr| match e {
        Expr::Apply { primes: 0, args, .. } => args.iter().all(|a| matches!(a, Expr::Var(_))),
        e => is_head(e),
    };
    // u^T・A^H・A^t の肩の字は、転置の印
    // （$\det((DF)^TDF)=1+u^2+v^2$ のように、命令の中の転置なら値は数）
    let turned = sides.iter().any(|e| transposes(e));
    if definition(&sides[0]) || turned && !sides.iter().any(works_out) {
        return None;
    }
    let letters = |e: &Expr| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        let bound = super::moving::letters(e);
        names.retain(|n| !bound.contains(n) && !params.contains_key(n) && !crate::expand::is_defined(n));
        names
    };
    let mut free: Vec<String> = sides.iter().flat_map(letters).collect();
    if turned {
        free.retain(|n| !matches!(n.as_str(), "T" | "H" | "∗" | "†"));
    }
    free.sort();
    free.dedup();
    // $\det(2A)-2\det A=0$ の A は行列。数と読むと、中身の違う式が等しくなる（A∈ℝ と書いた行は数）
    let inside = ["@det", "@tr", "@rank"].iter().any(|w| row.source.contains(w)) && !sides.iter().any(has_matrix);
    if inside && free.iter().any(|n| n.len() == 1 && n.chars().all(|c| c.is_ascii_uppercase()) && !crate::high_rows::others(row.source).iter().any(|l| crate::declare::mentions(l, n))) && free.iter().filter(|n| n.chars().all(|c| c.is_ascii_uppercase())).count() == 1 {
        return None;
    }
    // f^{(k)}(0)・f'(a) のある行の f は関数で、f(x) は数 f と x の積ではない。上の行 f(a)=0 は、f がいつも 0 という定義ではない
    let orders = |n: &String| {
        let mark = format!("{n}^((");
        // f^((k))(0): 肩のかっこの後ろに、引数のかっこが続く（a^((m)/(n)) はべき）
        row.source.match_indices(&mark).any(|(k, _)| {
            let t = &row.source[k + n.len() + 1..];
            crate::views::set_of_sets::matching(t).is_some_and(|e| t[e + 1..].starts_with('(') && t[1..e].starts_with('(') && crate::views::set_of_sets::matching(&t[1..e]) == Some(e - 2))
        })
    };
    let differentiated_name = |n: &String| orders(n) || row.source.contains(&format!("{n}'"));
    let others = crate::high_rows::others(row.source);
    let valued = || others.iter().filter_map(|l| crate::derivatives::value_at_point(l)).any(|n| row.source.contains(&format!("{n}(")) || row.source.contains(&format!("{n}'")));
    if free.iter().any(differentiated_name) || valued() {
        return None;
    }
    // 群の元 a,b∈G の積は、順番を替えられない
    if crate::high_rows::others(row.source).iter().filter_map(|l| l.split_once('∈')).any(|(names, set)| !names.contains(['@', '⦃', '(', '=']) && (matches!(set.trim(), "G" | "H" | "K") || set.trim().starts_with("S_")) && names.split(',').any(|n| free.iter().any(|f| f == n.trim()))) {
        return None;
    }
    let short = |n: &String| ANGLES.contains(&n.as_str()) || SIZES.contains(&n.as_str()) || super::letters::GREEK.contains(&n.as_str()) || n == "omega" || n.chars().count() == 1 && n.chars().all(char::is_alphabetic);
    let taken = |n: &String| crate::equation::coord_index(n).is_some() || matches!(n.as_str(), "x" | "y" | "z" | "w" | "D" | "I" | "E");
    // $\cos(n+1)x+\cos(n-1)x=2\cos nx\cos x$: 座標 x と決まっていない文字の式は、文字のまま等しいと示せたときだけ、公式の主張
    // （$x^2+ax=ax+1$ は、a の値を決めれば描ける方程式。今までの案内へ）
    let axis = |n: &String| matches!(n.as_str(), "x" | "y");
    if (2..=4).contains(&free.len()) && free.iter().any(axis) && !free.iter().all(axis) && free.iter().all(|n| short(n) && (axis(n) || !taken(n))) && !turned {
        // 大文字 2 つ以上の積 AB は、行列かもしれない
        if free.iter().filter(|n| n.chars().all(|c| c.is_ascii_uppercase())).count() >= 2 {
            return None;
        }
        let ints: Vec<String> = whole(&free).into_iter().filter(|n| !sides.iter().any(|e| super::letters::differentiates(e, n))).collect();
        let shared = free.iter().all(|n| sides.iter().all(|e| letters(e).contains(n)));
        // $\frac{x-b}{a-b}+\frac{x-a}{b-a}=1$ のように片側に無い文字があっても、等しいと示せれば公式
        if !shared && free.len() < 3 || sides.iter().any(|e| uses_i(e, 0)) || !sides.windows(2).all(|p| super::letters::proved(&p[0], &p[1], &free, &ints, params)) {
            return None;
        }
        let names = free.iter().map(|n| format!("{}{}", if ints.contains(n) { "整数 " } else { "" }, crate::expand::screen_name(n))).collect::<Vec<_>>().join("、");
        return Some(Shaped::Scene(Scene::new(format!("成り立つ（真）。両辺が決まるどの {names} でも（両辺を別々に計算した式が同じ）"))));
    }
    if free.is_empty() || free.len() > 4 || !free.iter().all(short) || free.iter().any(taken) {
        return None;
    }
    // シートの行が複素数と決めた文字（letter_kinds.rs）は、実数の値で比べない
    if free.iter().any(|n| crate::letter_kinds::is_complex(n)) {
        return None;
    }
    // $\bar\omega=\omega$ の ω は、実数の文字でない
    let barred = std::cell::Cell::new(false);
    sides.iter().for_each(|e| {
        let _ = e.rewrite(&|x| {
            barred.set(barred.get() || matches!(x, Expr::Call(Func::Conj | Func::Re | Func::Im, a) if matches!(&a[0], Expr::Var(n) if matches!(n.as_str(), "omega" | "zeta") && free.contains(n))));
            None
        });
    });
    if barred.get() {
        return None;
    }
    if let Some(shaped) = super::counting::identity(row, sides, &free) {
        return Some(shaped);
    }
    // 曲面の媒介変数の文字 u・v: 真と示せるときと、決めた関数・行列式などの値の式だけを判定する（$u=v^2$ は、今までの案内）
    let surface = free.iter().any(|n| matches!(n.as_str(), "u" | "v"));
    // 行列の式なら、極座標の r・θ も（$r=1+\cos\theta$ は曲線の式のまま）
    let turning = free.iter().any(|n| matches!(n.as_str(), "r" | "theta" | "phi" | "rho"));
    // 決めた関数の 2 つ目の式 $h(u,v)=u^2+v^2$（文は `0+h(u,v)=…`。textbook/again.rs）も
    let again = matches!(&sides[0], Expr::Bin(crate::parser::BinOp::Add, zero, call) if **zero == Expr::Num(0.0) && matches!(&**call, Expr::Apply { args, .. } if args.iter().all(|a| matches!(a, Expr::Var(_)))));
    let worked = again || surface && sides.iter().any(works_out) || turning && sides.iter().any(has_matrix);
    let complex = sides.iter().any(|e| uses_i(e, 0));
    let angles = free.iter().all(|n| ANGLES.contains(&n.as_str()));
    // 定義した関数の導関数のある式（$x''+x=0$）は、t の方程式でなく、どの t でも成り立つかの文
    let moving = sides.iter().any(differentiated);
    let shared = moving || free.iter().all(|n| sides.iter().all(|e| letters(e).contains(n)));

    // 文字のままの行列式の公式 $\det\begin{pmatrix}a&b\\c&d\end{pmatrix}=ad+bc$（どの文字も両辺にある）は、方程式でなく公式の主張
    let formula = shared && free.len() >= 2 && sides.iter().any(has_matrix);
    // 決めた演算の法則 $(a\star b)\star c=a\star(b\star c)$ も、どの文字も両辺にあれば公式の主張
    let formula = formula || shared && free.len() >= 2 && sides.iter().any(uses_operation);
    // $a^2+b^2=(a+b)^2$・$\sin(\alpha+\beta)=\sin\alpha+\sin\beta$: 2 つ以上の文字がどれも両辺にあり、どちらの辺も 1 文字でなければ、公式の主張
    // （1 次式どうしの $a+b=a-b$ は、方程式のまま）
    // ほかの行が $a,b>0$ のように文字の範囲を決めていれば、その範囲で調べる道（`high_rows/ranges.rs`）に任せる
    let ranged = || free.iter().any(|n| crate::high_rows::ranged(row.source, n, params));
    let plain = shared && free.len() >= 2 && !surface && !turning && !sides.iter().any(|e| matches!(e, Expr::Var(_))) && !sides.iter().all(first_degree) && !ranged();
    let worked = worked || formula || plain || polar_slopes(sides);

    let title = |n: &String| crate::expand::screen_name(n).to_string();
    let (mut good, mut broken) = (0, None);
    let mut gaps: Vec<C> = Vec::new();
    // 上の行に文字の範囲 $0<\theta<\pi$ があれば、その中の値で
    let limited = crate::textbook::letter_conditions::about(&free);
    let chosen: Vec<Vec<(String, f64)>> = if limited {
        crate::textbook::letter_conditions::points(&free, &whole(&free), &[], params, SAMPLES.len())
    } else {
        (0..SAMPLES.len()).map(|k| free.iter().enumerate().map(|(i, n)| (n.clone(), sample(n, i, k))).collect()).collect()
    };
    for at in chosen {
        let mut own = params.clone();
        own.extend(at.iter().map(|(n, v)| (n.clone(), C::new(*v, 0.0))));
        let values: Option<Vec<(C, bool)>> = sides.iter().map(|e| value(e, &own)).collect();
        let Some(values) = values else { continue };
        for p in values.windows(2) {
            let (a, b) = (p[0].0, p[1].0);
            gaps.push(a - b);
            if (a - b).norm() > if p[0].1 || p[1].1 { 1e-4 } else { 1e-8 } * a.norm().max(b.norm()).max(1.0) && broken.is_none() {
                broken = Some((at.clone(), a, b));
            }
        }
        good += 1;
    }
    if good == 0 {
        return None;
    }
    if let Some((at, a, b)) = broken {
        let fixed = sides.len() == 2 && gaps.iter().all(|g| (g - gaps[0]).norm() <= 1e-9 * (1.0 + gaps[0].norm()));
        // 差がどの値でも同じ 0 でない数なら、どの文字でも偽（$a^2+1=a^2$）
        if worked {
            // 片側だけの文字でも、反例のある等式は恒等式ではない
        } else if !(complex || angles || moving || fixed && good >= 4) || !(shared || fixed) && !(complex && sides.len() == 2 && gaps.iter().all(|g| g.norm() > 1e-6)) {
            return None;
        }
        crate::views::note_sliders(row.source, params);
        let when = at.iter().map(|(n, v)| format!("{} = {}", title(n), shown(*v))).collect::<Vec<_>>().join("、");
        // $e^{it}=1$ は、成り立つ t もある式
        let head = if (shared && !formula) || fixed { "成り立たない（偽）" } else { "いつでも成り立つ式ではありません（偽）" };
        return Some(Shaped::Scene(Scene::new(format!("{head}。反例: {when} のとき、左辺 {}・右辺 {}", complex_text(a), complex_text(b)))));
    }
    // その文字で微分しているなら、整数の番号でない
    let ints: Vec<String> = whole(&free).into_iter().filter(|n| !sides.iter().any(|e| super::letters::differentiates(e, n))).collect();
    let proved = sides.windows(2).all(|p| super::letters::proved(&p[0], &p[1], &free, &ints, params) || same(&p[0], &p[1], &free, params) || transformed(&p[0], &p[1], &free, params));
    if !proved && !(complex || angles || moving || worked) {
        return None;
    }
    crate::views::note_sliders(row.source, params);
    let kind = if proved {
        let mut about: Vec<String> = Vec::new();
        for n in &free {
            about.push(match n.as_str() {
                v if counts(v) && !sides.iter().any(|e| super::letters::differentiates(e, v)) => format!("整数 {}", title(n)),
                v if sized(v) => format!("{} > 0", title(n)),
                _ => title(n),
            });
        }
        if let Some(k) = by_matrices(row.source, sides, &free, params) {
            return Some(Shaped::Scene(Scene::new(k)));
        }
        as_numbers(&free);
        format!("成り立つ（真）。両辺が決まるどの {} でも（両辺を別々に計算した式が同じ）", about.join("、"))
    } else {
        format!("調べた {good} 組の値では成り立つ（すべてで成り立つかは決められません）")
    } + if limited { crate::textbook::letter_conditions::SAID } else { "" };
    Some(Shaped::Scene(Scene::new(kind)))
}

/// ラプラス変換・逆変換のある等式 $\mathcal L[e^{at}\cos bt](s)=\frac{s-a}{(s-a)^2+b^2}$: 変換を式のまま計算した差が 0 か
fn transformed(a: &Expr, b: &Expr, free: &[String], params: &Params) -> bool {
    use crate::exact::vanish::{self, Zero};
    let hit = std::cell::Cell::new(false);
    [a, b].iter().for_each(|e| {
        let _ = e.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Binder { op, .. } if op == "laplace" || op == "ilaplace"));
            None
        });
    });
    hit.get() && vanish::expr_with(&crate::diff::sub(a.clone(), b.clone()), params, free).is_ok_and(|(t, asm)| matches!(vanish::decide(&t, &asm, &[], params), Zero::Always(_)))
}

/// 決めていない大文字を数と読めば成り立つが、行列と読むと崩れる等式（$(A+B)^2=A^2+2AB+B^2$）: どちらと書いていないので、「真」とは言わない
pub(super) fn by_matrices(source: &str, sides: &[Expr], free: &[String], params: &Params) -> Option<String> {
    let (capital, others): (Vec<String>, Vec<String>) = free.iter().cloned().partition(|n| n.len() == 1 && n.chars().all(|c| c.is_ascii_uppercase()));
    // A,B∈ℝ と宣言した文字は、数
    let lines = crate::high_rows::others(source);
    if capital.len() < 2 || capital.iter().any(|n| lines.iter().any(|l| crate::declare::mentions(l, n))) {
        return None;
    }
    let at = crate::judge::words::broken(sides, &capital, &others, params)?;
    let names = capital.join("・");
    let list = capital.join(",");
    Some(format!("{names} が数なら成り立ちますが、行列なら成り立つとは限りません（行列での反例: {at}）。{list} ∈ ℝ か {list} ∈ M_n(ℝ) の行を足すと、真か偽かを答えます"))
}

/// 行列どうしの等式の、値を決めていない文字 `letters` に大文字があり、ℝ の元とも M_n(ℝ) の元とも書いていなければ、[`as_either`]
pub(crate) fn beside_matrices(letters: &[String]) -> Option<String> {
    let capital: Vec<String> = letters.iter().filter(|n| n.len() == 1 && !matches!(n.as_str(), "I" | "O" | "E") && n.starts_with(|c: char| c.is_ascii_uppercase())).cloned().collect();
    let lines = crate::high_rows::others("");
    (!capital.is_empty() && !capital.iter().any(|n| lines.iter().any(|l| crate::declare::mentions(l, n)))).then(|| as_either(&capital))
}

/// 数とも行列とも読める大文字 `capital` の等式の、数と読めば成り立つときの答え
pub(crate) fn as_either(capital: &[String]) -> String {
    let (names, list) = (capital.join("・"), capital.join(","));
    format!("{names} を数と読めば成り立ちます。行列のときは別に調べるので、{list} ∈ ℝ か {list} ∈ M_n(ℝ) の行を足してください")
}

/// 決めていない大文字が 2 つ以上あれば、数と読んだと断る（$(A+B)^2=A^2+2AB+B^2$ は、行列では成り立つとは限らない）
pub(super) fn as_numbers(free: &[String]) {
    let capital: Vec<String> = free.iter().filter(|n| n.chars().count() == 1 && n.chars().all(|c| c.is_ascii_uppercase())).map(|n| crate::expand::screen_name(n).to_string()).collect();
    if capital.len() >= 2 {
        crate::expand::add_note(&format!("{} は数と読みました。行列では、積の順を変えると等しいとは限りません", capital.join("・")));
    }
}

/// 転置の印（肩の T・H と、行列・ベクトルの名前の肩の t）があるか
fn transposes(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let defs = crate::expand::current_defs();
    let list = |b: &Expr| match b {
        Expr::Matrix { .. } | Expr::Tuple(_) => true,
        Expr::Var(n) => matches!(defs.get(n), Some(crate::expand::Def::Value(Expr::Matrix { .. } | Expr::Tuple(_)))),
        _ => false,
    };
    let _ = e.rewrite(&|x| {
        if let Expr::Bin(crate::parser::BinOp::Pow, base, sign) = x {
            found.set(found.get() || matches!(&**sign, Expr::Var(t) if matches!(t.as_str(), "T" | "H" | "∗" | "†") || t == "t" && list(base)));
        }
        None
    });
    found.get()
}

/// 書いた式を角・半径の文字で微分している等式か（未知の関数の微分 $\frac{dy}{d\theta}$ のある方程式は除く）
pub(super) fn polar_slopes(sides: &[Expr]) -> bool {
    let (found, unknown) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    let mut names = Vec::new();
    sides.iter().for_each(|e| {
        e.collect_vars(&mut names);
        let _ = e.rewrite(&|x| {
            if let Expr::Binder { op, var, body, .. } = x {
                found.set(found.get() || op == "diff" && (ANGLES[1..].contains(&var.as_str()) || SIZES.contains(&var.as_str())));
                unknown.set(unknown.get() || op == "diff" && matches!(&**body, Expr::Var(n) if n != var));
            }
            unknown.set(unknown.get() || matches!(x, Expr::Prime { .. }));
            None
        });
    });
    found.get() && !unknown.get() && names.iter().any(|n| ANGLES[1..].contains(&n.as_str()) || SIZES.contains(&n.as_str()))
}

/// 文字の 1 次式か
fn first_degree(e: &Expr) -> bool {
    use crate::parser::BinOp;
    let number = |e: &Expr| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.is_empty()
    };
    match e {
        Expr::Var(_) | Expr::Num(_) => true,
        Expr::Neg(a) => first_degree(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => first_degree(a) && first_degree(b),
        Expr::Bin(BinOp::Mul, a, b) => number(a) && first_degree(b) || number(b) && first_degree(a),
        Expr::Bin(BinOp::Div, a, b) => number(b) && first_degree(a),
        e => number(e),
    }
}

/// 自分で決めた演算（`operations.rs`）を使った式か
fn uses_operation(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Apply { name, .. } if name.trim_matches(['{', '}']).strip_suffix("op").is_some_and(|n| n.ends_with(crate::generic::MARK))));
        None
    });
    found.get()
}

/// 行列を書いた式か
fn has_matrix(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Matrix { .. }));
        None
    });
    found.get()
}

/// 行列式・トレースなどの命令を計算する式か（決めた関数の値 $g(v,v)$ は、v がベクトルのこともある）
fn works_out(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Op { .. } | Expr::Matrix { .. }));
        None
    });
    found.get()
}

/// 試す値（正負・1 より大きい・小さい・π を超える）
const SAMPLES: [f64; 8] = [0.7, -0.7, 1.3, 2.1, -3.7, 4.2, 0.4, -1.9];

fn sample(name: &str, place: usize, k: usize) -> f64 {
    if counts(name) {
        return if crate::letter_kinds::of(name) == Some(crate::letter_kinds::Kind::Natural) { [2, 3, 1, 4, 5, 7, 1, 6] } else { [2, 3, -1, 4, 5, -2, 1, 6] }[(k + place) % 8] as f64;
    }
    let v = SAMPLES[(k + 3 * place) % 8] + 0.1 * place as f64;
    if sized(name) { v.abs() } else { v }
}

fn whole(free: &[String]) -> Vec<String> {
    free.iter().filter(|n| counts(n)).cloned().collect()
}

/// 整数の文字か・正の文字か（宣言があれば宣言で。[`crate::letter_kinds`]）
fn counts(name: &str) -> bool {
    crate::letter_kinds::whole_or(name, NUMBERS.contains(&name))
}

fn sized(name: &str) -> bool {
    crate::letter_kinds::positive_or(name, SIZES.contains(&name))
}

/// 値（複素数）と、数値の手続きを通ったか
/// 定義した関数の導関数 $x'(t)$ があるか
fn differentiated(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Apply { primes, args, .. } if *primes > 0 && args.iter().all(|a| matches!(a, Expr::Var(_)))));
        None
    });
    found.get()
}

pub(crate) fn value(e: &Expr, params: &Params) -> Option<(C, bool)> {
    let (out, rough) = crate::expand::numeric_in(|| {
        crate::expand::isolated(|| {
            let e = crate::expand::expand(e, params).ok()?;
            let p = Program::compile_with(&e, &[], params).ok()?;
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            Some(out[0]).filter(|v| v.re.is_finite() && v.im.is_finite())
        })
    });
    out.map(|v| (v, rough))
}

pub(crate) fn complex_text(v: C) -> String {
    let tiny = |x: f64| x.abs() <= 1e-12 * (1.0 + v.norm());
    match (tiny(v.re), tiny(v.im)) {
        (_, true) => shown(if tiny(v.re) { 0.0 } else { v.re }),
        (true, false) => format!("{}i", shown(v.im)),
        _ => format!("{} {} {}i", shown(v.re), if v.im < 0.0 { "−" } else { "+" }, shown(v.im.abs())),
    }
}

/// $i$ が、式か、式の使う定義の中にあるか
fn uses_i(e: &Expr, depth: usize) -> bool {
    let found = std::cell::Cell::new(false);
    let defs = crate::expand::current_defs();
    let _ = e.rewrite(&|x| {
        let hit = match x {
            Expr::Const(Constant::I) => true,
            Expr::Call(Func::Conj | Func::Re | Func::Im, _) => true,
            Expr::Var(n) | Expr::Apply { name: n, .. } if depth < 4 => match defs.get(n) {
                Some(crate::expand::Def::Value(b) | crate::expand::Def::Function { body: b, .. }) => uses_i(b, depth + 1),
                _ => false,
            },
            _ => false,
        };
        found.set(found.get() || hit);
        None
    });
    found.get()
}

/// 両辺を指数関数の式に直した差が 0 か
pub(crate) fn same(a: &Expr, b: &Expr, free: &[String], params: &Params) -> bool {
    // $(e^z)^w=e^{zw}$・$\sqrt{e^{it}}=e^{it/2}$ は、式の計算では同じになっても、枝の選び方で違う
    if ![a, b].iter().all(|e| one_valued(e, free)) {
        return false;
    }
    let defs = crate::expand::current_defs();
    let ints = whole(free);
    let props = |n: &String| {
        if ints.contains(n) {
            Props::INTEGER
        } else if sized(n) {
            Props::POSITIVE
        } else {
            Props::REAL
        }
    };
    let asm = free.iter().fold(Assumptions::new(), |s, n| s.with(n, props(n)));
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || {
        let side = |e: &Expr| {
            let mut c = crate::exact::convert::Converter::new(&defs, params);
            let t = c.with_letters(free, &ints, e).ok().filter(|t| !t.has_division_by_zero())?;
            Some(assume::refine(&crate::exact::commands::expand(&flat(&t, &asm)?), &asm))
        };
        let (Some(p), Some(q)) = (side(a), side(b)) else { return false };
        let gap = crate::exact::commands::expand(&add(vec![p, neg(q)]));
        gap.is_zero() || crate::exact::commands::expand(&assume::refine(&gap, &asm)).is_zero()
    })
    .0
}

/// 複素数の値の式の、整数でないべき・平方根・対数・偏角が無いか（枝の選び方で値が変わるものが無いか）
fn one_valued(e: &Expr, free: &[String]) -> bool {
    use crate::parser::BinOp;
    fn whole_power(p: &Expr) -> bool {
        match p {
            Expr::Num(v) => v.fract() == 0.0,
            Expr::Var(v) => counts(v),
            Expr::Neg(a) => whole_power(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => whole_power(a) && whole_power(b),
            _ => false,
        }
    }
    /// 見た目で 0 以上の実数と分かるか
    fn size(e: &Expr) -> bool {
        match e {
            Expr::Num(v) => *v >= 0.0,
            Expr::Const(c) => *c != Constant::I,
            Expr::Var(v) => sized(v),
            Expr::Call(Func::Abs, _) => true,
            Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => size(a) && size(b),
            Expr::Bin(BinOp::Pow, a, p) => size(a) && !uses_i(p, 0) || matches!(&**p, Expr::Num(v) if v.rem_euclid(2.0) == 0.0) && !uses_i(a, 0),
            _ => false,
        }
    }
    if !uses_i(e, 0) && !free.iter().any(|n| e.uses_var(n)) {
        return true;
    }
    let bad = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        let hit = match x {
            Expr::Bin(BinOp::Pow, b, p) => !whole_power(p) && !size(b),
            Expr::Call(Func::Sqrt | Func::Ln | Func::Log10 | Func::Arg | Func::Asin | Func::Acos | Func::Atan, a) => !a.iter().all(size),
            _ => false,
        };
        bad.set(bad.get() || hit);
        None
    });
    !bad.get()
}

/// 三角関数・双曲線関数を指数関数に、共役・実部・虚部・絶対値を $u\bar u$ の式に
fn flat(t: &Term, asm: &Assumptions) -> Option<Term> {
    let i = || Term::Atom(Atom::I);
    let expand = crate::exact::commands::expand;
    let go = |u: &Term| flat(u, asm);
    let all = |v: &[Term]| v.iter().map(go).collect::<Option<Vec<_>>>();
    let bar = |u: &Term| assume::conjugate(u, asm).map(|v| expand(&v));
    Some(match t {
        Term::Add(v) => add(all(v)?),
        Term::Mul(v) => mul(all(v)?),
        Term::Pow(b, e) => pow(go(b)?, expand(&go(e)?)),
        Term::Fn(f, a) if a.len() == 1 => {
            let u = expand(&go(&a[0])?);
            match f {
                Func::Sin | Func::Cos | Func::Sinh | Func::Cosh => {
                    let w = expand(&if matches!(f, Func::Sin | Func::Cos) { mul(vec![i(), u]) } else { u });
                    let e = |w: Term| pow(Term::Atom(Atom::E), w);
                    let (p, m) = (e(w.clone()), e(expand(&neg(w))));
                    match f {
                        Func::Cos | Func::Cosh => mul(vec![Term::rat(1, 2), add(vec![p, m])]),
                        Func::Sin => mul(vec![Term::rat(-1, 2), i(), add(vec![p, neg(m)])]),
                        _ => mul(vec![Term::rat(1, 2), add(vec![p, neg(m)])]),
                    }
                }
                Func::Conj => bar(&u)?,
                Func::Re => mul(vec![Term::rat(1, 2), add(vec![u.clone(), bar(&u)?])]),
                Func::Im => mul(vec![Term::rat(-1, 2), i(), add(vec![u.clone(), neg(bar(&u)?)])]),
                Func::Abs if !assume::is_real(&u, asm) => root(&expand(&mul(vec![u.clone(), bar(&u)?]))),
                f => call(*f, vec![u]),
            }
        }
        _ => t.clone(),
    })
}

/// $\sqrt q$（$q\ge0$）。$e^{4t}$ は $e^{2t}$ に
fn root(q: &Term) -> Term {
    let half = |f: &Term| match f {
        Term::Pow(b, e) if crate::exact::term::is_positive_number(b) && !e.as_rat().is_some_and(|r| num::as_int(r).is_none()) => pow((**b).clone(), mul(vec![Term::rat(1, 2), (**e).clone()])),
        f => pow(f.clone(), Term::rat(1, 2)),
    };
    match q {
        Term::Mul(v) if v.iter().all(|f| crate::exact::term::is_positive_number(f) || matches!(f, Term::Pow(b, _) if crate::exact::term::is_positive_number(b))) => mul(v.iter().map(half).collect()),
        q => half(q),
    }
}
