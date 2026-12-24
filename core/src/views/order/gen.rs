//! 演算の組から作れる 0・1 の関数の全部 $\operatorname{gen}(\land,\lor)$（文書 32 の BA5）。
//!
//! 変数だけの関数から始めて、演算を 1 回ずつ使った関数を、増えなくなるまで足す。絵は、関数を点にしたハッセ図（$f \le g$ は、$f=1$ なら
//! いつも $g=1$）: 作れるものは ●、作れないものは ○。▶ で、段ごとに増える

use fieldnum::poset::{generated, Gate, Made};

use crate::parser::Expr;
use crate::scene::{Act, Action, Frames, Label, Layer, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::views::{split_args, Row, Shaped};

/// 引数の演算 1 つ
struct Named {
    gate: Gate,
    /// 見せ方の記号・名前
    sign: String,
    /// 2 つの引数の間に書く記号か
    infix: bool,
}

/// 引数の文から演算を読む
fn gates(text: &str, params: &crate::eval::Params) -> Result<Vec<Named>, String> {
    let usage = "gen(∧, ∨) のように、演算の記号（∧・∨・¬・⇒・⊕・⊼ など）・0・1・0 と 1 の関数の名前を並べてください";
    let args = split_args(text).filter(|v| !v.is_empty()).ok_or(usage)?;
    args.iter()
        .map(|a| {
            let t = a.text.trim();
            let sign = |table, arity| Ok(Named { gate: Gate { arity, table }, sign: t.to_string(), infix: arity == 2 });
            // 真理値の表は、00・01・10・11 の順に下のビットから
            match t {
                "∧" => return sign(0b1000, 2),
                "∨" => return sign(0b1110, 2),
                "⊕" => return sign(0b0110, 2),
                "⇒" => return sign(0b1011, 2),
                "⇐" => return sign(0b1101, 2),
                "⇔" | "⊙" => return sign(0b1001, 2),
                "⊼" => return sign(0b0111, 2),
                "⊽" => return sign(0b0001, 2),
                "¬" => return sign(0b01, 1),
                "0" | "⊥" => return sign(0, 0),
                "1" | "⊤" => return sign(1, 0),
                _ => {}
            }
            let name = crate::views::unwritten(t);
            let table = if let Some((vars, body)) = t.split_once('↦') {
                mapping(vars, body, params)?
            } else if crate::expand::current_defs().get(&name).is_some() {
                crate::expand::note_used(&name);
                crate::value_logic::table::named(&name, params)?
            } else {
                return Err(format!("{t} を演算として読めません。{usage}"));
            };
            if table.n() > 6 {
                return Err(format!("{} は {} 変数です。gen に入れる関数は 6 変数までにしてください", crate::expand::pretty_name(&name), table.n()));
            }
            let bits = table.values.iter().enumerate().filter(|v| *v.1).fold(0u64, |m, v| m | 1 << v.0);
            let sign = if t.contains('↦') { "g".to_string() } else { crate::expand::pretty_name(&name) };
            Ok(Named { gate: Gate { arity: table.n(), table: bits }, sign, infix: false })
        })
        .collect()
}

/// 名前の無い関数 (x,y)↦¬(x∧y) の表
fn mapping(vars: &str, body: &str, params: &crate::eval::Params) -> Result<crate::value_logic::table::Table, String> {
    let inner = vars.trim().trim_start_matches('(').trim_end_matches(')');
    let names: Vec<String> = split_args(inner).unwrap_or_default().iter().map(|a| crate::views::unwritten(&a.text)).collect();
    // 定義の行の形にして、∧・¬ を値の演算に書き直す
    let line = format!("{{genmap}}({})={}", names.iter().map(|n| crate::views::written(n)).collect::<Vec<_>>().join(","), body.trim());
    let line = crate::value_logic::row(&line, params)?.unwrap_or(line);
    let e = crate::parser::parse_with(line.split_once('=').map_or("", |l| l.1), &crate::expand::names()).map_err(|e| e.to_string())?;
    let e = crate::expand::expand(&e, params)?;
    let e = e.substitute(&|v| names.iter().position(|n| n == v).map(|k| Expr::Var(crate::expand::arg_name(k))));
    crate::value_logic::table::tabulate("この演算", names, &e, params)
}

/// 変数の名前
fn letters(vars: usize) -> Vec<&'static str> {
    ["x", "y", "z", "w"][..vars.min(4)].to_vec()
}

/// 関数を、使った演算で書いた式
fn written(all: &[Made], gates: &[Named], names: &[&str], k: usize) -> String {
    let Some((g, args)) = &all[k].from else { return names.get(k).map_or(String::new(), |n| n.to_string()) };
    let g = &gates[*g];
    let inner = |k: usize| {
        let t = written(all, gates, names, k);
        let plain = all[k].from.as_ref().is_none_or(|(h, _)| gates[*h].gate.arity == 0 || !gates[*h].infix);
        if plain { t } else { format!("({t})") }
    };
    match (g.infix, &args[..]) {
        (true, [a, b]) => format!("{}{}{}", inner(*a), g.sign, inner(*b)),
        (_, []) => g.sign.clone(),
        (_, [a]) if g.sign == "¬" => format!("¬{}", inner(*a)),
        _ => format!("{}({})", g.sign, args.iter().map(|a| written(all, gates, names, *a)).collect::<Vec<_>>().join(", ")),
    }
}

/// 作れる 2 変数の関数の個数（式の中の `{count}{gen}(∧,∨)`）
fn count(text: &str, params: &crate::eval::Params) -> Result<usize, String> {
    let named = gates(text, params)?;
    let (all, whole) = generated(2, &named.iter().map(|g| g.gate).collect::<Vec<_>>(), &mut || true);
    if whole { Ok(all.len()) } else { Err("途中まで".into()) }
}

/// `{count}{gen}(∧,∨)`・`{count}{gen}(…)=4` の行を、個数の数に替える
pub(super) fn counted_row(row: &Row) -> Result<Shaped, String> {
    if !row.source.contains("{gen}") || !row.source.contains("{count}") {
        return Ok(Shaped::No);
    }
    let mut out = String::new();
    let mut rest = row.source;
    while let Some(at) = rest.find("{count}") {
        let after = rest[at + "{count}".len()..].trim_start();
        let wrapped = after.strip_prefix('(').map(str::trim_start).filter(|t| t.starts_with("{gen}"));
        let Some(call) = wrapped.or(Some(after)).and_then(|t| t.strip_prefix("{gen}")).map(str::trim_start) else {
            out += &rest[..at + "{count}".len()];
            rest = &rest[at + "{count}".len()..];
            continue;
        };
        let chars: Vec<char> = call.chars().collect();
        let end = crate::views::matching(&chars, 0).ok_or("gen(…) の括弧が閉じていません")?;
        let inner: String = chars[1..end].iter().collect();
        out += &rest[..at];
        out += &format!("({})", count(&inner, row.params)?);
        let used = chars[..=end].iter().map(|c| c.len_utf8()).sum::<usize>();
        rest = &call[used..];
        if wrapped.is_some() {
            rest = rest.trim_start().strip_prefix(')').ok_or("#(gen(…)) の括弧が閉じていません")?;
        }
    }
    out += rest;
    Ok(if out == row.source { Shaped::No } else { Shaped::Rewrite(out) })
}

/// `{gen}(…)` の行
pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.args().iter().map(|a| a.text.clone()).collect::<Vec<_>>().join(",");
    let named = gates(&text, row.params)?;
    let vars = (row.settings.number("genvars", 2.0) as usize).clamp(1, 3);
    let gates: Vec<Gate> = named.iter().map(|g| g.gate).collect();
    // 3 変数までは関数が 256 個までなので、いつも最後まで調べ終わる
    let (all, _) = generated(vars, &gates, &mut || true);
    let size = 1usize << (1 << vars);
    let stages = all.last().map_or(0, |m| m.stage);
    let list = named.iter().map(|g| g.sign.as_str()).collect::<Vec<_>>().join(", ");
    let mut s = Scene::new(format!("{list} から作れる {vars} 変数の関数は {} 個（全部で {size} 個のうち）", all.len()));
    s.note(if all.len() == size {
        "全部の関数が作れます。どんな真理値の表も、この演算だけで書けます".to_string()
    } else {
        format!("{stages} 段で増えなくなりました。● が作れる関数、○ が作れない {} 個", size - all.len())
    });
    s.note("上にある関数ほど、1 になる組が多い（線でつながった 2 つは、値が 1 か所だけ違う）");
    if !row.draw {
        return Ok(Shaped::Scene(s));
    }
    draw(row, vars, &named, &all, stages, &mut s);
    Ok(Shaped::Scene(s))
}

fn draw(row: &Row, vars: usize, gates: &[Named], all: &[Made], stages: usize, s: &mut Scene) {
    let size = 1usize << (1 << vars);
    let bits = 1usize << vars;
    let names = letters(vars);
    // 1 の個数の段に、表の小さい順に並べる
    let mut rows: Vec<Vec<usize>> = vec![Vec::new(); bits + 1];
    for t in 0..size {
        rows[t.count_ones() as usize].push(t);
    }
    let widest = rows.iter().map(Vec::len).max().unwrap_or(1) as f64;
    // 2 変数は、式を書けるだけ広く。3 変数は 256 個を幅 8 に
    let step = if vars <= 2 { 1.5 } else { 8.0 / (widest - 1.0) };
    let tall = if vars <= 2 { 1.0 } else { 0.8 };
    let mut at = vec![[0.0; 3]; size];
    for (l, r) in rows.iter().enumerate() {
        for (k, t) in r.iter().enumerate() {
            let (x, y) = ((k as f64 - (r.len() as f64 - 1.0) / 2.0) * step, l as f64 * tall);
            at[*t] = if row.flat { row.place(&[x, y, 0.0]) } else { row.place(&[x, 0.0, y]) };
        }
    }
    let digits = |t: usize| (0..bits).map(|c| if t >> c & 1 == 1 { '1' } else { '0' }).collect::<String>();
    let lines: Vec<P3> = (0..size).flat_map(|t| (0..bits).filter(move |b| t >> b & 1 == 0).map(move |b| (t, t | 1 << b))).flat_map(|(a, b)| [at[a], at[b], BREAK]).collect();
    s.line(Layer::new(Role::Faint, &lines));
    let made = |t: usize| all.iter().position(|m| m.table as usize == t);
    let formula = |k: usize| written(all, gates, &names, k);
    let mut base = Layer::new(Role::Faint, &at);
    base.pieces = (0..size as u32).collect();
    let order = names.join("");
    base.tags = (0..size)
        .map(|t| match made(t) {
            Some(k) => format!("{}（{} 段目）。{order} の順の値 {}", formula(k), all[k].stage, digits(t)),
            None => format!("作れない関数。{order} の順の値 {}", digits(t)),
        })
        .collect();
    s.point(base);
    let missing: Vec<P3> = (0..size).filter(|t| made(*t).is_none()).map(|t| at[t]).collect();
    if !missing.is_empty() {
        s.point(Layer::new(Role::Open, &missing));
    }
    // 段ごとに増える点（作れた順に並んでいる）
    let points: Vec<P3> = all.iter().map(|m| at[m.table as usize]).collect();
    let grown = s.point(Layer::new(Role::Closed, &points));
    if vars <= 2 {
        for (k, m) in all.iter().enumerate() {
            let mut p = at[m.table as usize];
            p[0] += 0.02;
            p[if row.flat { 1 } else { 2 }] += 0.06;
            let t = formula(k);
            // 長い式は、値の並びで
            let text = if t.chars().count() <= 9 { t } else { digits(m.table as usize) };
            s.labels.push(Label { at: p, text, role: Role::Main });
        }
        if all.iter().enumerate().any(|(k, _)| formula(k).chars().count() > 9) {
            let how = if vars == 1 { "x = 0, 1".to_string() } else { "xy = 00, 01, 10, 11".to_string() };
            s.note(format!("0・1 の並びの名前は、式の長い関数の {how} での値（たたくと式が出ます）"));
        }
    }
    if stages > 0 {
        let known = |stage: usize| all.iter().filter(|m| m.stage <= stage).count();
        s.frames = Some(Frames {
            name: "段".into(),
            times: (0..=stages).map(|k| k as f64).collect(),
            at: stages,
            tracks: vec![Track { target: Target::Points(grown), part: Part::Shown, data: (0..=stages).flat_map(|k| [0.0, known(k) as f64]).collect() }],
            texts: (0..=stages)
                .map(|k| {
                    let n = known(k);
                    if k == 0 { format!("変数だけ: {n} 個") } else { format!("{k} 段目: {} 個増えて {n} 個", n - known(k - 1)) }
                })
                .collect(),
        });
    }
    let (w, h) = (0.5 * (widest - 1.0) * step, bits as f64 * tall);
    let half = (w + 0.9).max(0.62 * h);
    let up = if row.flat { 2 } else { 4 };
    let v = &row.view;
    if v[0] > -w || v[1] < w || v[up] > 0.0 || v[up + 1] < h || v[1] - v[0] > 6.0 * half {
        let to = if row.flat { [0.2, h / 2.0, 0.0, half] } else { [0.2, 0.0, h / 2.0, half] };
        s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom(to) });
    }
}
