//! 漸化式の番号を進める命令（[`crate::orbit::Orbit`]）の GLSL。値・二重数・飾り付きの区間の 3 つとも、計算エンジンの
//! [`Orbit::eval`]・[`Orbit::interval_dec`] と同じ形のくり返しにする（初項・規則・余裕は、式ごとの下請けの関数）

use super::{to_glsl_used, GlslOptions};
use crate::orbit::{Kind, Orbit, Range};
use std::fmt::Write;

/// 飛び飛びの番号を並べて書く個数の上限
const LISTED: usize = 64;

/// くり返しに要る下請け
pub(super) const NEEDS: &[&str] = &["gp_fin", "gp_nan", "gi_core"];

/// 値・二重数・区間の関数 `{name}`・`{name}d`・`{name}i`（引数は、使う座標 `coords` 個の配列。無ければ 1 個のから）
pub(super) struct Loops {
    pub value: String,
    pub dual: String,
    pub interval: String,
    pub used: Vec<&'static str>,
}

pub(super) fn loops(m: &Orbit, coords: usize, name: &str) -> Result<Loops, String> {
    let any = match m.kind {
        Kind::All => false,
        Kind::Any => true,
        _ => return Err("条件に合う初めの番号は GPU の描き方では使えません".into()),
    };
    let has = match &m.range {
        Range::Span(a, b) => format!("n >= {a} && n <= {b}"),
        Range::List(v) if v.windows(2).all(|w| w[1] == w[0] + 1) => format!("n >= {} && n <= {}", v[0], v[v.len() - 1]),
        Range::List(v) if v.len() <= LISTED => v.iter().map(|k| format!("n == {k}")).collect::<Vec<_>>().join(" || "),
        Range::List(_) => return Err("番号が多すぎて GPU の描き方では使えません".into()),
    };
    let (from, last, ns) = (m.from, m.range.last(), m.starts.len());
    let total = coords + ns + 1;
    let (mut value, mut dual, mut interval, mut used) = (String::new(), String::new(), String::new(), NEEDS.to_vec());
    let parts = m.starts.iter().enumerate().map(|(k, p)| (format!("{name}s{k}"), p));
    let parts = parts.chain(m.rules.iter().enumerate().map(|(k, p)| (format!("{name}r{k}"), p)));
    for (n, p) in parts.chain([(format!("{name}g"), &m.margin)]) {
        let (code, more) = to_glsl_used(&p.code, p.vars.len(), &GlslOptions { name: n, ..Default::default() })?;
        value.push_str(&code.value);
        dual.push_str(&code.dual);
        interval.push_str(&code.interval);
        more.into_iter().filter(|u| !used.contains(u)).collect::<Vec<_>>().into_iter().for_each(|u| used.push(u));
    }
    let arr = coords.max(1);
    let each = |f: &dyn Fn(usize) -> String| (0..ns).map(f).collect::<Vec<_>>();
    // 状態の大きさ・有限か（f32 では 10³⁸ であふれる。8 乗までの規則で 10⁴ を超えた後の値なしは、桁あふれとみなす）
    let sum = |f: &dyn Fn(usize) -> String| each(&|k| format!("abs({})", f(k))).join(" + ");
    let start = if any { "1.0" } else { "-1.0" };
    let worse = if any { "<" } else { ">" };
    let broken = if any { "" } else { "if (before < 1e4) best = BAD; " };

    let head = |ty: &str, index: &str| {
        let mut s = format!("  {ty} q[{total}];\n");
        (0..coords).for_each(|k| {
            let _ = writeln!(s, "  q[{k}] = c[{k}];");
        });
        (0..ns).for_each(|k| {
            let _ = writeln!(s, "  q[{}] = {ty}(0.0);", coords + k);
        });
        let _ = writeln!(s, "  q[{}] = {};", total - 1, index.replace('n', &format!("{from}")));
        s
    };

    // --- 値 ---
    let _ = write!(value, "float {name}(float c[{arr}]) {{\n{}", head("float", "float(n)"));
    each(&|k| format!("  float t{k} = {name}s{k}(q);\n")).iter().for_each(|l| value.push_str(l));
    let _ = write!(
        value,
        "  float best = {start};\n  float before = 0.0;\n  for (int n = {from}; n <= {last}; n++) {{\n    float size = {};\n    if (!gp_fin(size)) {{ {}break; }}\n{}    q[{}] = float(n);\n    if ({has}) {{\n      float g = {name}g(q);\n      if (gp_fin(g)) {{\n        float m = g / (1.0 + abs(g));\n        if (m {worse} best) best = m;\n        if ({} > 1e6) break;\n      }} else {{ {}break; }}\n    }}\n    before = size;\n{}  }}\n  return best;\n}}\n",
        sum(&|k| format!("t{k}")),
        broken.replace("BAD", "1.0"),
        each(&|k| format!("    q[{}] = t{k};\n", coords + k)).concat(),
        total - 1,
        if any { "-g" } else { "g" },
        broken.replace("before", "size").replace("BAD", "1.0"),
        each(&|k| format!("    t{k} = {name}r{k}(q);\n")).concat(),
    );

    // --- 二重数（m = g/(1 + |g|) の微分は g′/(1 + |g|)²） ---
    let _ = write!(dual, "vec4 {name}d(vec4 c[{arr}]) {{\n{}", head("vec4", "vec4(float(n), 0.0, 0.0, 0.0)"));
    each(&|k| format!("  vec4 t{k} = {name}s{k}d(q);\n")).iter().for_each(|l| dual.push_str(l));
    let _ = write!(
        dual,
        "  vec4 best = vec4({start}, 0.0, 0.0, 0.0);\n  float before = 0.0;\n  for (int n = {from}; n <= {last}; n++) {{\n    float size = {};\n    if (!gp_fin(size)) {{ {}break; }}\n{}    q[{}] = vec4(float(n), 0.0, 0.0, 0.0);\n    if ({has}) {{\n      vec4 g = {name}gd(q);\n      if (gp_fin(g.x)) {{\n        float w = 1.0 / (1.0 + abs(g.x));\n        if (g.x * w {worse} best.x) best = vec4(g.x * w, g.yzw * w * w);\n        if ({} > 1e6) break;\n      }} else {{ {}break; }}\n    }}\n    before = size;\n{}  }}\n  return best;\n}}\n",
        sum(&|k| format!("t{k}.x")),
        broken.replace("BAD", "vec4(1.0, 0.0, 0.0, 0.0)"),
        each(&|k| format!("    q[{}] = t{k};\n", coords + k)).concat(),
        total - 1,
        if any { "-g.x" } else { "g.x" },
        broken.replace("before", "size").replace("BAD", "vec4(1.0, 0.0, 0.0, 0.0)"),
        each(&|k| format!("    t{k} = {name}r{k}d(q);\n")).concat(),
    );

    // --- 飾り付きの区間: 状態の矩形が広がりすぎたら、分かっている側の端だけを言う ---
    // 途中で止めたときの飾り: 式の全部が多項式なら連続（2）、そうでなければ何も言えない（0）
    let rest = if m.smooth() { 2 } else { 0 };
    let stopped = if any { format!("Div(-1.0, hi, {rest})") } else { format!("Div(lo, 1.0, {rest})") };
    let (pick, sure) = if any { ("min", "hi < 0.0") } else { ("max", "lo > 0.0") };
    let _ = write!(interval, "Div {name}i(vec2 c[{arr}]) {{\n{}", head("vec2", "vec2(float(n))"));
    each(&|k| format!("  Div t{k} = {name}s{k}i(q);\n")).iter().for_each(|l| interval.push_str(l));
    let _ = write!(interval, "  float lo = {start};\n  float hi = {start};\n  int d = 3;\n  for (int n = {from}; n <= {last}; n++) {{\n");
    for k in 0..ns {
        // 空・値なし・広すぎる矩形は、比べが偽になる
        let _ = writeln!(interval, "    if (!(t{k}.hi - t{k}.lo >= 0.0)) return {stopped};\n    if (!(t{k}.hi - t{k}.lo <= 1000.0)) return {stopped};\n    if (!(abs(t{k}.lo) <= 1e12)) return {stopped};\n    d = min(d, t{k}.d);\n    q[{}] = vec2(t{k}.lo, t{k}.hi);", coords + k);
    }
    let _ = write!(
        interval,
        "    q[{}] = vec2(float(n));\n    if ({has}) {{\n      Div g = {name}gi(q);\n      if (!(g.lo <= g.hi)) return {stopped};\n      if (!gp_fin(g.lo)) return {stopped};\n      if (!gp_fin(g.hi)) return {stopped};\n      d = min(d, g.d);\n      float a = g.lo / (1.0 + abs(g.lo));\n      float b = g.hi / (1.0 + abs(g.hi));\n      lo = {pick}(lo, a - 1e-6 * abs(a));\n      hi = {pick}(hi, b + 1e-6 * abs(b));\n      if ({sure}) return {stopped};\n    }}\n{}  }}\n  return Div(lo, hi, d);\n}}\n",
        total - 1,
        each(&|k| format!("    t{k} = {name}r{k}i(q);\n")).concat(),
    );
    Ok(Loops { value, dual, interval, used })
}
