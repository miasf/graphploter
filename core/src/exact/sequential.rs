//! 同期式の順序回路（計画 `docs/plan-logic-circuits.md` の SQ0・SQ1）。
//!
//! 入力（D12）: `@fsm ⟦見出し; 状態, 次/出力, …; …⟧`（LaTeX の `\operatorname{fsm}\begin{pmatrix} … \end{pmatrix}`）。
//! - 見出しの行（無くてもよい）: 1 列目は何でもよく、2 列目から入力の値（`0`・`1`、2 ビットなら `00` など）。ムーアは最後の列が `z`
//! - 状態の行: 1 列目が状態の名前、中は「次の状態/出力」（ミーリ）。ムーアは中が次の状態だけで、最後の列が出力
//! - 見出しが無ければ、入力は 2 列なら `0`・`1`
//!
//! 最小化は、到達できない状態を除いてから分割法（出力で分け、次の状態の属する組で細かくし、変わらなくなるまで）

use super::{Outcome, Report};
use crate::eval::Params;

/// 状態機械（完全に決まったもの）
#[derive(Debug, Clone, PartialEq)]
pub struct Fsm {
    pub states: Vec<String>,
    pub inputs: Vec<String>,
    /// next[s][i]: 状態 s で入力 i のときの次の状態
    pub next: Vec<Vec<usize>>,
    /// ミーリ: out[s][i]、ムーア: out[s][0]（出力の 0・1 の並び）
    pub out: Vec<Vec<String>>,
    pub moore: bool,
}

impl Fsm {
    /// 状態 s から入力の列 xs を入れたときの出力の列（ミーリは遷移ごと、ムーアは遷移した後の状態の出力）
    pub fn run(&self, mut s: usize, xs: &[usize]) -> Vec<String> {
        let mut out = Vec::new();
        for &x in xs {
            if self.moore {
                s = self.next[s][x];
                out.push(self.out[s][0].clone());
            } else {
                out.push(self.out[s][x].clone());
                s = self.next[s][x];
            }
        }
        out
    }
}

fn e<T>(m: impl Into<String>) -> Result<T, String> {
    Err(m.into())
}

/// `@fsm ⟦…⟧` の行なら、中身（行列の中）
pub fn unwrap(source: &str) -> Option<&str> {
    let s = source.trim().strip_prefix("@fsm")?.trim();
    let s = s.strip_prefix('(').and_then(|t| t.strip_suffix(')')).map(str::trim).unwrap_or(s);
    s.strip_prefix('⟦')?.strip_suffix('⟧')
}

fn is_bits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c == '0' || c == '1')
}

/// 状態の名前を整える（空白を除く）
fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 状態遷移表を読む
pub fn parse_fsm(body: &str) -> Result<Fsm, String> {
    let mut rows: Vec<Vec<String>> = body.split(';').map(|r| r.split(',').map(clean).collect()).filter(|r: &Vec<String>| r.iter().any(|c| !c.is_empty())).collect();
    if rows.is_empty() {
        return e("状態遷移表が空です");
    }
    let width = rows[0].len();
    if width < 2 || rows.iter().any(|r| r.len() != width) {
        return e("状態遷移表の行は、どれも同じ数の列にしてください（1 列目が状態、2 列目から入力ごとの「次の状態/出力」）");
    }
    // 見出しの行: / を含まず、2 列目から入力の値（0・1 の並び）か、最後が z
    let first = &rows[0];
    let header = !first.iter().any(|c| c.contains('/')) && first[1..].iter().enumerate().all(|(j, c)| is_bits(c) || (j == width - 2 && (c == "z" || c == "Z")));
    let header_row = if header { Some(rows.remove(0)) } else { None };
    if rows.is_empty() {
        return e("状態の行がありません");
    }
    // 入力の無い機械（計数器）: 見出しが無く、2 列で / が無い（`S0, S1; S1, S2; …`）。出力も無い
    if header_row.is_none() && width == 2 && !rows.iter().any(|r| r[1].contains('/')) {
        let states: Vec<String> = rows.iter().map(|r| r[0].clone()).collect();
        let mut next = Vec::new();
        for r in &rows {
            next.push(vec![states.iter().position(|s| *s == r[1]).ok_or_else(|| format!("次の状態 {} が表の 1 列目にありません", r[1]))?]);
        }
        if states.len() > 16 {
            return e("状態は 16 個までです");
        }
        return Ok(Fsm { out: vec![vec![String::new()]; states.len()], states, inputs: vec![String::new()], next, moore: true });
    }
    // ムーア: 見出しの最後が z か、見出しが無くて中に / が 1 つも無い
    let moore = match &header_row {
        Some(h) => h.last().is_some_and(|c| c == "z" || c == "Z"),
        None => !rows.iter().any(|r| r[1..].iter().any(|c| c.contains('/'))),
    };
    let n_in = if moore { width - 2 } else { width - 1 };
    if n_in == 0 {
        return e("入力の列がありません");
    }
    let inputs: Vec<String> = match &header_row {
        Some(h) => h[1..1 + n_in].to_vec(),
        None if n_in == 2 => vec!["0".into(), "1".into()],
        None => return e("入力が 3 列以上のときは、1 行目に入力の値の見出し（00, 01, 11, 10 など）を書いてください"),
    };
    if inputs.iter().any(|x| !is_bits(x)) || inputs.iter().map(|x| x.len()).collect::<std::collections::BTreeSet<_>>().len() != 1 {
        return e("入力の値の見出しは、同じ長さの 0・1 の並びにしてください");
    }
    let states: Vec<String> = rows.iter().map(|r| r[0].clone()).collect();
    if states.iter().any(|s| s.is_empty()) {
        return e("1 列目に状態の名前を書いてください");
    }
    for (j, s) in states.iter().enumerate() {
        if states[..j].contains(s) {
            return e(format!("状態 {s} が 2 回あります"));
        }
    }
    if states.len() > 16 {
        return e("状態は 16 個までです");
    }
    let find = |name: &str| states.iter().position(|s| s == name).ok_or_else(|| format!("次の状態 {name} が表の 1 列目にありません"));
    let mut next = Vec::new();
    let mut out = Vec::new();
    let mut out_len = None;
    for r in &rows {
        let mut nr = Vec::new();
        let mut or = Vec::new();
        for c in &r[1..1 + n_in] {
            if moore {
                nr.push(find(c)?);
            } else {
                let (ns, o) = c.split_once('/').ok_or_else(|| format!("「{c}」は「次の状態/出力」の形で書いてください"))?;
                if !is_bits(o) {
                    return e(format!("出力「{o}」は 0・1 で書いてください"));
                }
                nr.push(find(ns)?);
                or.push(o.to_string());
            }
        }
        if moore {
            let o = &r[width - 1];
            if !is_bits(o) {
                return e(format!("出力「{o}」は 0・1 で書いてください"));
            }
            or.push(o.clone());
        }
        for o in &or {
            if *out_len.get_or_insert(o.len()) != o.len() {
                return e("出力の桁の数をそろえてください");
            }
        }
        next.push(nr);
        out.push(or);
    }
    Ok(Fsm { states, inputs, next, out, moore })
}

/// 最初の状態から到達できる状態（番号の順）
pub fn reachable(m: &Fsm) -> Vec<usize> {
    let mut seen = vec![false; m.states.len()];
    let mut stack = vec![0];
    seen[0] = true;
    while let Some(s) = stack.pop() {
        for &t in &m.next[s] {
            if !seen[t] {
                seen[t] = true;
                stack.push(t);
            }
        }
    }
    (0..m.states.len()).filter(|&s| seen[s]).collect()
}

/// 最小化: (最小の機械, 元の状態の組（到達できる状態だけ）)。組の名前は組の最初の状態の名前
pub fn minimize(m: &Fsm) -> (Fsm, Vec<Vec<usize>>) {
    let live = reachable(m);
    // 組の番号（到達できない状態は usize::MAX）
    let mut class = vec![usize::MAX; m.states.len()];
    // 最初の分け方: 出力の列。出力の無い機械（計数器）は、状態そのものが結果なので分けたまま（まとめない）
    let no_output = m.out.iter().all(|o| o.iter().all(|x| x.is_empty()));
    let mut keys: Vec<Vec<String>> = Vec::new();
    for &s in &live {
        let k = if no_output { vec![s.to_string()] } else { m.out[s].clone() };
        let c = keys.iter().position(|x| *x == k).unwrap_or_else(|| {
            keys.push(k);
            keys.len() - 1
        });
        class[s] = c;
    }
    loop {
        let mut keys2: Vec<(usize, Vec<usize>)> = Vec::new();
        let mut next_class = vec![usize::MAX; m.states.len()];
        for &s in &live {
            let k = (class[s], m.next[s].iter().map(|&t| class[t]).collect::<Vec<_>>());
            let c = keys2.iter().position(|x| *x == k).unwrap_or_else(|| {
                keys2.push(k);
                keys2.len() - 1
            });
            next_class[s] = c;
        }
        let done = keys2.len() == live.iter().map(|&s| class[s]).collect::<std::collections::BTreeSet<_>>().len();
        class = next_class;
        if done {
            break;
        }
    }
    // 組を、最初の状態の順に並べる（最初の状態の組が 0 番）
    let mut order: Vec<usize> = Vec::new();
    for &s in &live {
        if !order.contains(&class[s]) {
            order.push(class[s]);
        }
    }
    let classes: Vec<Vec<usize>> = order.iter().map(|&c| live.iter().copied().filter(|&s| class[s] == c).collect()).collect();
    let idx = |s: usize| order.iter().position(|&c| c == class[s]).unwrap_or(0);
    let min = Fsm {
        states: classes.iter().map(|g| m.states[g[0]].clone()).collect(),
        inputs: m.inputs.clone(),
        next: classes.iter().map(|g| m.next[g[0]].iter().map(|&t| idx(t)).collect()).collect(),
        out: classes.iter().map(|g| m.out[g[0]].clone()).collect(),
        moore: m.moore,
    };
    (min, classes)
}

/// 状態の名前の LaTeX（`S_0` → `S_{0}`、`S0` → `S_{0}`）
pub fn state_latex(s: &str) -> String {
    if let Some((a, b)) = s.split_once('_') {
        return format!("{a}_{{{}}}", b.trim_matches(|c| c == '{' || c == '}'));
    }
    let k = s.find(|c: char| c.is_ascii_digit()).unwrap_or(s.len());
    if k > 0 && k < s.len() && s[k..].chars().all(|c| c.is_ascii_digit()) {
        format!("{}_{{{}}}", &s[..k], &s[k..])
    } else {
        s.to_string()
    }
}

fn fsm_json(m: &Fsm) -> String {
    use super::logic_json::json_str;
    let list = |v: &[String]| v.iter().map(|x| json_str(x)).collect::<Vec<_>>().join(",");
    format!(
        "{{\"states\":[{}],\"latex\":[{}],\"inputs\":[{}],\"moore\":{},\"next\":[{}],\"out\":[{}]}}",
        list(&m.states),
        m.states.iter().map(|s| json_str(&state_latex(s))).collect::<Vec<_>>().join(","),
        list(&m.inputs),
        m.moore,
        m.next.iter().map(|r| format!("[{}]", r.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(","),
        m.out.iter().map(|r| format!("[{}]", list(r))).collect::<Vec<_>>().join(",")
    )
}

/// 厳密値の道の入口: `@fsm ⟦…⟧` の行なら、最小化した状態の数と同値な組
pub fn report(source: &str, _params: &Params, _work: u64) -> Option<Report> {
    let body = unwrap(source)?;
    let m = match parse_fsm(body) {
        Ok(m) => m,
        Err(x) => return Some(Report::new(Outcome::NotFound(x))),
    };
    let (min, classes) = minimize(&m);
    // 照らし合わせ: 組の中の状態は、長さ 6 までの全部の入力の列で、組の代表と同じ出力
    let k = m.inputs.len();
    let mut seqs: Vec<Vec<usize>> = Vec::new();
    let mut frontier: Vec<Vec<usize>> = vec![Vec::new()];
    for _ in 0..6 {
        let longer: Vec<Vec<usize>> = frontier.iter().flat_map(|s| (0..k).map(move |x| [s.as_slice(), &[x]].concat())).collect();
        if seqs.len() + longer.len() > 20000 {
            break;
        }
        seqs.extend(longer.iter().cloned());
        frontier = longer;
    }
    for (c, g) in classes.iter().enumerate() {
        for &s in g {
            if seqs.iter().any(|xs| m.run(s, xs) != min.run(c, xs)) {
                return Some(Report::new(Outcome::Rejected("最小化した機械の出力が元と合いません".into())));
            }
        }
    }
    let live = reachable(&m);
    let mut rep = Report::new(Outcome::Found(super::term::Term::Sym(String::new())));
    let merged: Vec<String> = classes
        .iter()
        .filter(|g| g.len() > 1)
        .map(|g| format!("\\{{{}\\}}", g.iter().map(|&s| state_latex(&m.states[s])).collect::<Vec<_>>().join(",")))
        .collect();
    let mut text = format!("\\text{{{} 状態（{} → {}）}}", min.states.len(), m.states.len(), min.states.len());
    if !merged.is_empty() {
        text.push_str(&format!("\\ \\text{{同値: }}{}", merged.join(",\\ ")));
    }
    if live.len() < m.states.len() {
        let gone: Vec<String> = (0..m.states.len()).filter(|s| !live.contains(s)).map(|s| state_latex(&m.states[s])).collect();
        text.push_str(&format!("\\ \\text{{到達できない: }}{}", gone.join(",")));
    }
    rep.latex = text;
    rep.equation = true;
    rep.rules = vec!["分割法"];
    rep.logic = Some(format!(
        "{{\"fsm\":true,\"original\":{},\"minimized\":{},\"designs\":{},\"classes\":[{}]}}",
        fsm_json(&m),
        fsm_json(&min),
        designs_json(&min),
        classes.iter().map(|g| format!("[{}]", g.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(",")
    ));
    Some(rep)
}

/// 描く道の説明（図形は無い）
pub fn kind_label(body: &str) -> Result<String, String> {
    let m = parse_fsm(body)?;
    let inputs = if m.inputs == [""] { "入力なし".to_string() } else { format!("入力 {} 通り", m.inputs.len()) };
    Ok(format!("順序回路（{}・状態 {}、{inputs}）", if m.moore { "ムーア" } else { "ミーリ" }, m.states.len()))
}

// ---------------------------------------------------------------- SQ1: 状態割り当てとフリップフロップの入力方程式

/// フリップフロップの種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlipFlop {
    D,
    T,
    Jk,
    Sr,
}

impl FlipFlop {
    pub const ALL: [FlipFlop; 4] = [FlipFlop::D, FlipFlop::T, FlipFlop::Jk, FlipFlop::Sr];
    /// 入力の名前（D・T・J と K・S と R）
    pub fn inputs(self) -> &'static [&'static str] {
        match self {
            FlipFlop::D => &["D"],
            FlipFlop::T => &["T"],
            FlipFlop::Jk => &["J", "K"],
            FlipFlop::Sr => &["S", "R"],
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            FlipFlop::D => "D",
            FlipFlop::T => "T",
            FlipFlop::Jk => "JK",
            FlipFlop::Sr => "SR",
        }
    }
    /// 励起表: 今の値 q から次の値 q⁺ にするための入力（None はドントケア）
    pub fn excitation(self, q: bool, q1: bool) -> Vec<Option<bool>> {
        match self {
            FlipFlop::D => vec![Some(q1)],
            FlipFlop::T => vec![Some(q != q1)],
            FlipFlop::Jk => match (q, q1) {
                (false, false) => vec![Some(false), None],
                (false, true) => vec![Some(true), None],
                (true, false) => vec![None, Some(true)],
                (true, true) => vec![None, Some(false)],
            },
            FlipFlop::Sr => match (q, q1) {
                (false, false) => vec![Some(false), None],
                (false, true) => vec![Some(true), Some(false)],
                (true, false) => vec![Some(false), Some(true)],
                (true, true) => vec![None, Some(false)],
            },
        }
    }
    /// 特性: 入力 v（ドントケアは無い）で、今の値 q の次の値
    pub fn next(self, q: bool, v: &[bool]) -> bool {
        match self {
            FlipFlop::D => v[0],
            FlipFlop::T => q != v[0],
            FlipFlop::Jk => (v[0] && !q) || (!v[1] && q),
            FlipFlop::Sr => v[0] || (!v[1] && q),
        }
    }
}

/// 設計の結果
#[derive(Debug, Clone)]
pub struct Design {
    /// 状態ごとの符号
    pub codes: Vec<u16>,
    /// 状態の桁の数（フリップフロップの数）
    pub bits: usize,
    /// 論理関数の変数（Q の上の桁から、入力の上の桁から）
    pub vars: Vec<String>,
    /// 入力方程式（名前, 最小積和形）。名前は `D_1` など
    pub eqs: Vec<(String, super::boolean::Dnf)>,
    /// 出力方程式（名前, 最小積和形）
    pub outs: Vec<(String, super::boolean::Dnf)>,
}

/// 状態割り当て: `gray` ならグレイ符号の順、そうでなければ 2 進の順
pub fn assignment(states: usize, gray: bool) -> (Vec<u16>, usize) {
    let bits = (usize::BITS - (states.max(2) - 1).leading_zeros()) as usize;
    ((0..states as u16).map(|i| if gray { i ^ (i >> 1) } else { i }).collect(), bits)
}

/// 状態遷移表から、フリップフロップの入力方程式と出力方程式を作る（使わない符号はドントケア）
pub fn design(m: &Fsm, codes: &[u16], bits: usize, ff: FlipFlop) -> Result<Design, String> {
    use super::boolean::minimize_with_dc;
    let k = m.inputs.len();
    let in_bits = m.inputs.first().map_or(0, |s| s.len());
    let n = bits + in_bits;
    if n > super::boolean::MAX_VARS {
        return e("状態の桁と入力の桁が多すぎます（8 まで）");
    }
    let mut vars: Vec<String> = (0..bits).rev().map(|b| format!("Q{b}")).collect();
    if in_bits == 1 {
        vars.push("x".into());
    } else {
        vars.extend((0..in_bits).rev().map(|b| format!("x{b}")));
    }
    let input_value = |i: usize| -> u16 { u16::from_str_radix(&m.inputs[i], 2).unwrap_or(0) };
    // 組 m = (符号 << 入力の桁) | 入力の値
    let mut rows: Vec<(u16, usize, usize)> = Vec::new(); // (組, 状態, 入力)
    for s in 0..m.states.len() {
        for i in 0..k {
            rows.push(((codes[s] << in_bits) | if in_bits > 0 { input_value(i) } else { 0 }, s, i));
        }
    }
    let size = 1u32 << n;
    let used: Vec<u16> = rows.iter().map(|r| r.0).collect();
    let unused: Vec<u16> = (0..size as u16).filter(|x| !used.contains(x)).collect();
    let limit = 20_000_000;
    let mut eqs = Vec::new();
    for b in (0..bits).rev() {
        let names = ff.inputs();
        for (j, nm) in names.iter().enumerate() {
            let (mut on, mut dc) = (Vec::new(), unused.clone());
            for &(code, s, i) in &rows {
                let q = codes[s] >> b & 1 == 1;
                let q1 = codes[m.next[s][i]] >> b & 1 == 1;
                match ff.excitation(q, q1)[j] {
                    Some(true) => on.push(code),
                    Some(false) => {}
                    None => dc.push(code),
                }
            }
            on.sort_unstable();
            dc.sort_unstable();
            dc.dedup();
            let d = minimize_with_dc(n, &on, &dc, limit).ok_or("時間切れ")?;
            eqs.push((format!("{nm}{b}"), d));
        }
    }
    // 出力方程式（出力の桁ごと）
    let out_len = m.out.first().and_then(|o| o.first()).map_or(0, |o| o.len());
    let mut outs = Vec::new();
    for j in 0..out_len {
        let mut on = Vec::new();
        for &(code, s, i) in &rows {
            let o = if m.moore { &m.out[s][0] } else { &m.out[s][i] };
            if o.as_bytes()[j] == b'1' {
                on.push(code);
            }
        }
        on.sort_unstable();
        on.dedup();
        let d = minimize_with_dc(n, &on, &unused, limit).ok_or("時間切れ")?;
        let name = if out_len == 1 { "z".to_string() } else { format!("z{}", out_len - 1 - j) };
        outs.push((name, d));
    }
    // 照らし合わせ: 作った回路を全部の状態・入力で 1 クロック動かし、表の次の状態・出力と同じ
    for &(code, s, i) in &rows {
        let mut next_code = 0u16;
        for b in (0..bits).rev() {
            let q = codes[s] >> b & 1 == 1;
            let names = ff.inputs().len();
            let base = (bits - 1 - b) * names;
            let v: Vec<bool> = (0..names).map(|j| eqs[base + j].1.value(code)).collect();
            if ff.next(q, &v) {
                next_code |= 1 << b;
            }
        }
        if next_code != codes[m.next[s][i]] {
            return Err("作った回路の次の状態が表と合いません".into());
        }
        let o = if m.moore { &m.out[s][0] } else { &m.out[s][i] };
        for (j, (_, d)) in outs.iter().enumerate() {
            if d.value(code) != (o.as_bytes()[j] == b'1') {
                return Err("作った回路の出力が表と合いません".into());
            }
        }
    }
    Ok(Design { codes: codes.to_vec(), bits, vars, eqs, outs })
}

fn design_json(d: &Design, ff: FlipFlop, gray: bool) -> String {
    use super::bool_notation::sop_texts;
    use super::logic_json::json_str;
    let eq = |(name, dnf): &(String, super::boolean::Dnf)| {
        format!(
            "[{},{},[{}]]",
            json_str(&state_latex(name)),
            json_str(&sop_texts(dnf, &d.vars).0),
            dnf.terms.iter().map(|t| format!("[{},{}]", t.bits, t.mask)).collect::<Vec<_>>().join(",")
        )
    };
    format!(
        "{{\"ff\":{},\"gray\":{},\"bits\":{},\"codes\":[{}],\"vars\":[{}],\"eqs\":[{}],\"outs\":[{}]}}",
        json_str(ff.name()),
        gray,
        d.bits,
        d.codes.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(","),
        d.vars.iter().map(|v| json_str(&state_latex(v))).collect::<Vec<_>>().join(","),
        d.eqs.iter().map(eq).collect::<Vec<_>>().join(","),
        d.outs.iter().map(eq).collect::<Vec<_>>().join(",")
    )
}

/// 最小の機械の設計を、割り当て（2 進・グレイ）× フリップフロップ（D・T・JK・SR）の全部で（JSON の並び）
pub fn designs_json(min: &Fsm) -> String {
    let mut out = Vec::new();
    for gray in [false, true] {
        let (codes, bits) = assignment(min.states.len(), gray);
        for ff in FlipFlop::ALL {
            if let Ok(d) = design(min, &codes, bits, ff) {
                out.push(design_json(&d, ff, gray));
            }
        }
    }
    format!("[{}]", out.join(","))
}
