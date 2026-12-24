//! L システム（文書 3 `docs/plan-fractal-hyperbolic.md` の I0）。
//!
//! 文字の置き換えを $n$ 回くり返して長い文字列を作り、亀（タートル）が文字の命令どおりに進んで線を引く。
//! 書き方は `@lsystem("F", "F=F+F--F+F", 60°, n)`（初めの文字列・規則・角度・回数。D4）。5 つ目に 1 歩の長さを書ける
//! （`@lsystem("F", "F=F+F--F+F", 60°, n, 3^(-n))`。省略で 1。$n$ で大きさが変わらないように、文書 3 の I2 のサンプルで使う）。
//!
//! | 文字 | 命令 |
//! |---|---|
//! | `F`・`G` | 1 歩進んで線を引く |
//! | `f` | 1 歩進む（線を引かない） |
//! | `+`・`-` | 角度だけ左（反時計回り）・右に回る |
//! | `\|` | 向きを反対にする |
//! | `[`・`]` | 今の位置と向きを覚える・戻る |
//! | ほか（`X`・`Y` など） | 何もしない（置き換えにだけ使う） |
//!
//! 数の爆発（6 章）に備えて、文字列を作る前に長さと線分の数を数え、上限を超えたら作らずに誤りにする。
//! 回数 $n$ そのものには上限を付けない（利用者の決まり）。止まらない守りとして、置き換えの途中の長さと、
//! 置き換えの計算の量（1 段ごとの $\max(\text{長さ}, 128)$ の合計）にも上限を置く（文書 3 の I2）。

use crate::eval::{Params, Program};
use num_complex::Complex64 as C;
use crate::parser::{parse_with, Expr};

/// 文字列の長さの上限
pub const MAX_LEN: usize = 4_000_000;
/// 線分の数の上限
pub const MAX_SEGMENTS: usize = 500_000;
/// 置き換えの計算の量の上限（1 段ごとに $\max(\text{長さ}, 128)$ を足した合計。文字列が伸びない規則で $n$ がとても大きいときに止まるため。
/// 伸びる規則では文字列の長さの上限が先に効く）
pub const MAX_WORK: u64 = 16_000_000;

/// 規則の表の大きさ（ASCII の文字だけ）
const TABLE: usize = 128;

const TOO_MANY: &str = "L システムの線が多すぎます（n を小さく）";
const USAGE: &str = "L システムは lsystem(\"F\", \"F=F+F--F+F\", 60°, n)（初めの文字列・規則・角度・回数。5 つ目に 1 歩の長さも書ける）の形で書いてください";
const RULE_FORM: &str = "L システムの規則は F=F+F--F+F のように「1 文字=置き換える文字列」を , で並べて書いてください";

/// L システム（初めの文字列・文字ごとの規則・回る角度（ラジアン）・1 歩の長さ）
#[derive(Debug, Clone)]
pub struct LSystem {
    pub axiom: Vec<u8>,
    /// 文字 `c` の置き換え先（`rules[c]`。無ければその文字のまま）
    pub rules: Vec<Option<Vec<u8>>>,
    pub angle: f64,
    /// 1 歩の長さ（既定 1。0 でない有限の数。負なら向きが反対）
    pub step: f64,
}

/// L システムの文字列に使える文字か（ASCII の、空白・制御文字・`,`・`=`・`"` でない文字）
fn usable(c: u8) -> bool {
    c.is_ascii_graphic() && !matches!(c, b',' | b'=' | b'"')
}

fn ascii(s: &str, what: &str) -> Result<Vec<u8>, String> {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    match s.chars().find(|&c| !c.is_ascii() || !usable(c as u8)) {
        Some(c) => Err(format!("L システムの{what}に使えない文字があります（{c}）")),
        None => Ok(s.into_bytes()),
    }
}

impl LSystem {
    /// 初めの文字列 `axiom`・規則 `rules`（`F=F+F--F+F` を `,` で並べたもの。空でもよい）・角度（ラジアン）から作る
    pub fn new(axiom: &str, rules: &str, angle: f64) -> Result<LSystem, String> {
        let axiom = ascii(axiom, "初めの文字列")?;
        if axiom.is_empty() {
            return Err("L システムの初めの文字列が空です".into());
        }
        let mut table = vec![None; TABLE];
        for rule in rules.split(',') {
            let rule: String = rule.chars().filter(|c| !c.is_whitespace()).collect();
            if rule.is_empty() {
                continue;
            }
            let Some((lhs, rhs)) = rule.split_once('=') else { return Err(RULE_FORM.into()) };
            let lhs = ascii(lhs, "規則")?;
            let [c] = lhs.as_slice() else { return Err(RULE_FORM.into()) };
            if table[*c as usize].is_some() {
                return Err(format!("L システムの {} の規則が 2 つあります", *c as char));
            }
            table[*c as usize] = Some(ascii(rhs, "規則")?);
        }
        if !angle.is_finite() {
            return Err("L システムの角度は数にしてください".into());
        }
        Ok(LSystem { axiom, rules: table, angle, step: 1.0 })
    }

    /// $n$ 回置き換えた後の、文字列の長さと線分（`F`・`G`）の数。文字ごとの数を 1 段ずつ数える（文字列は作らない）。
    /// 大きい数は `u64::MAX` で止める。途中の段の長さが [`MAX_LEN`] を超える・計算の量が [`MAX_WORK`] を超えるときも、
    /// 両方 `u64::MAX`（文字列を作れない。$n$ がとても大きくても、ここで止まる）
    pub fn counts(&self, n: u32) -> (u64, u64) {
        let mut len = [1_u64; TABLE];
        let mut seg = [0_u64; TABLE];
        seg[b'F' as usize] = 1;
        seg[b'G' as usize] = 1;
        let total = |t: &[u64; TABLE]| self.axiom.iter().fold(0_u64, |a, &d| a.saturating_add(t[d as usize]));
        let mut work = 0_u64;
        for _ in 0..n {
            let now = total(&len);
            work = work.saturating_add(now.max(TABLE as u64));
            if now > MAX_LEN as u64 || work > MAX_WORK {
                return (u64::MAX, u64::MAX);
            }
            let (mut l2, mut s2) = (len, seg);
            for c in 0..TABLE {
                if let Some(r) = &self.rules[c] {
                    l2[c] = r.iter().fold(0_u64, |a, &d| a.saturating_add(len[d as usize]));
                    s2[c] = r.iter().fold(0_u64, |a, &d| a.saturating_add(seg[d as usize]));
                }
            }
            (len, seg) = (l2, s2);
        }
        (total(&len), total(&seg))
    }
}

/// $n$ 回置き換えた文字列。長さが `max_len` を超えるなら、作る前に誤り
pub fn expand(ls: &LSystem, n: u32, max_len: usize) -> Result<Vec<u8>, String> {
    let (len, _) = ls.counts(n);
    if len > max_len as u64 {
        return Err(TOO_MANY.into());
    }
    let mut s = ls.axiom.clone();
    for _ in 0..n {
        let mut next = Vec::with_capacity(s.len() * 2);
        for &c in &s {
            match &ls.rules[c as usize] {
                Some(r) => next.extend_from_slice(r),
                None => next.push(c),
            }
        }
        s = next;
    }
    Ok(s)
}

/// 亀の状態（位置と、向きの「角度の何回分」と「半周の何回分」。向きを数えて持つので、回るたびの丸めの誤差がたまらない）
#[derive(Clone, Copy)]
struct Turtle {
    x: f64,
    y: f64,
    turns: i64,
    halves: i64,
}

/// 命令の列を亀で描いた折れ線（`[x, y, 0]` の点の列。線の切れ目は NaN）。1 歩の長さは 1、初めは原点で右（$+x$）向き。
/// 続けて引く線は 1 本の折れ線にまとめ、`f`・`]` で切る。線分が `max_segments` を超えるなら誤り
pub fn turtle(cmds: &[u8], angle: f64, max_segments: usize) -> Result<Vec<[f64; 3]>, String> {
    let segments = cmds.iter().filter(|&&c| c == b'F' || c == b'G').count();
    if segments > max_segments {
        return Err(TOO_MANY.into());
    }
    let mut pts: Vec<[f64; 3]> = Vec::with_capacity(segments + segments / 4 + 2);
    let mut t = Turtle { x: 0.0, y: 0.0, turns: 0, halves: 0 };
    let mut stack: Vec<Turtle> = Vec::new();
    // 今、折れ線を引いている途中か（最後の点が亀の位置）
    let mut drawing = false;
    let cut = |pts: &mut Vec<[f64; 3]>, drawing: &mut bool| {
        if *drawing {
            pts.push([f64::NAN; 3]);
            *drawing = false;
        }
    };
    for &c in cmds {
        match c {
            b'F' | b'G' | b'f' => {
                let th = t.turns as f64 * angle + t.halves as f64 * std::f64::consts::PI;
                let (s, co) = th.sin_cos();
                if c == b'f' {
                    cut(&mut pts, &mut drawing);
                } else if !drawing {
                    pts.push([t.x, t.y, 0.0]);
                    drawing = true;
                }
                t.x += co;
                t.y += s;
                if c != b'f' {
                    pts.push([t.x, t.y, 0.0]);
                }
            }
            b'+' => t.turns += 1,
            b'-' => t.turns -= 1,
            b'|' => t.halves += 1,
            b'[' => stack.push(t),
            b']' => {
                t = stack.pop().ok_or("L システムの ] に対応する [ がありません")?;
                cut(&mut pts, &mut drawing);
            }
            _ => {}
        }
    }
    if pts.last().is_some_and(|p| p[0].is_nan()) {
        pts.pop();
    }
    Ok(pts)
}

/// 折れ線（NaN で切ったもの）の線分の数
pub fn segment_count(pts: &[[f64; 3]]) -> usize {
    pts.windows(2).filter(|w| !w[0][0].is_nan() && !w[1][0].is_nan()).count()
}

/// 数とパラメータだけの式の値（実数）
fn number(e: &Expr, params: &Params, what: &str) -> Result<f64, String> {
    let p = Program::compile_with(&crate::expand::expand(e, params)?, &[], params).map_err(|err| crate::eval::param_error(err, || format!("L システムの{what}は、数とパラメータだけで書いてください")))?;
    crate::expand::note_params(p.used_params());
    let mut o = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut o);
    if o[0].im.abs() > 1e-12 || !o[0].re.is_finite() {
        return Err(format!("L システムの{what}は実数にしてください"));
    }
    Ok(o[0].re)
}

/// 行 `@lsystem("F", "F=F+F--F+F", 60°, n)`（5 つ目に 1 歩の長さ）の L システムと回数
pub fn lsystem_of_line(source: &str, params: &Params) -> Result<(LSystem, u32), String> {
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(USAGE.into()) };
    let (axiom, rules, angle, n, step) = match args.as_slice() {
        [a, r, t, n] => (a, r, t, n, None),
        [a, r, t, n, s] => (a, r, t, n, Some(s)),
        _ => return Err(USAGE.into()),
    };
    if op != "lsystem" {
        return Err(USAGE.into());
    }
    let (Expr::Text(axiom), Expr::Text(rules)) = (axiom, rules) else {
        return Err("L システムの初めの文字列と規則は、\\text{F}・\\text{F=F+F--F+F} のように文字列で書いてください".into());
    };
    if matches!(angle, Expr::Text(_)) || matches!(n, Expr::Text(_)) || matches!(step, Some(Expr::Text(_))) {
        return Err("L システムの角度・回数・1 歩の長さは、文字列ではなく数で書いてください（角度は 60° のように）".into());
    }
    let angle = number(angle, params, "角度")?;
    let n = number(n, params, "回数 n")?;
    // 上限は付けない（利用者の決まり）。u32 に入らない大きさは、線の数の上限で必ず誤りになるので、u32 の端に寄せて数える
    if (n - n.round()).abs() > 1e-9 || n.round() < 0.0 {
        return Err("L システムの回数 n は 0 以上の整数にしてください".into());
    }
    let mut ls = LSystem::new(axiom, rules, angle)?;
    if let Some(s) = step {
        let s = number(s, params, "1 歩の長さ")?;
        if s == 0.0 {
            return Err("L システムの 1 歩の長さは 0 でない数にしてください".into());
        }
        ls.step = s;
    }
    Ok((ls, n.round().min(f64::from(u32::MAX)) as u32))
}

/// 行 `@lsystem(…)` を、2D の線（`Plot::Points { line: true }`）にする。表示範囲には合わせず、1 歩の長さ（既定 1）で描く
pub(crate) fn lsystem_line(source: &str, params: &Params) -> Result<crate::equation::Plot, String> {
    let (ls, n) = lsystem_of_line(source, params)?;
    let (len, segs) = ls.counts(n);
    if len > MAX_LEN as u64 || segs > MAX_SEGMENTS as u64 {
        return Err(TOO_MANY.into());
    }
    let cmds = expand(&ls, n, MAX_LEN)?;
    let mut points = turtle(&cmds, ls.angle, MAX_SEGMENTS)?;
    if ls.step != 1.0 {
        for p in &mut points {
            p[0] *= ls.step;
            p[1] *= ls.step;
        }
    }
    crate::expand::set_kind(format!("L システム（{n} 回・線分 {segs} 本）"));
    Ok(crate::equation::Plot::Points { points, line: true, sequence: None })
}
