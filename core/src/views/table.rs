//! 格子の絵と表（文書 25 の 2.9・FV5）: `table(c, m, n)`・`table(f, N)`・整数の点の集合 `{(x,y) ∈ ℤ² | gcd(x,y) = 1}`・番号つきの集合の段。
//!
//! - 届く文: `@table(c,12,12)` か `{table}(c,12,12)`（[`Row::args`] はどちらも同じに読む）・`⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(gcd(x,y)=1)⦄`・
//!   `C_(n)=⦃x∣mod(x,n)<(1)/(2)⦄`
//! - [`lattice_row`] は全部の行で呼ばれる。`ℤ`・`ℕ` も番号つきの集合の左辺も無い行は、文字の並びを見ただけで [`Shaped::No`]
//! - 番号つきの集合の定義は [`claim`]。中身は使うときに [`indexed_set`] で読み直す（読むときの定義の名前が、引き受けるときにはまだ無いため）
//! - **升の絵は [`Paint`]・[`board`]・[`steps`]・[`reveal`]**（格子の漸化式 FV22 も使う。式を知らない。升の値の並びを受けて絵の部品を返すだけ）
//! - 値は、整数・分数だけで計算できる式なら任意の桁の整数で求める（[`Node`]。$\binom{63}{31}$ の偶奇は f64 では分からない）
//! - テストは `core/tests/view_table.rs`

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use dashu::base::UnsignedAbs;
use num_complex::Complex64;

use super::{unwritten, Claim, Known, Row, Shaped};
use crate::eval::Program;
use crate::exact::num::{as_int, exact_root, gcd, is_prime, lcm, mod_inverse, mod_pow, modulo, rat_of_literal, totient, Int, Rat};
use crate::exact::Budget;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::interval::Interval;
use crate::logic::Op;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};
use crate::raster::{Raster, RasterKind};
use crate::relation::finite;
use crate::scene::{CellIndex, Cells, Frames, Label, Layer, Palette, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::timing::{note_unfinished, resume, save, Resumed};

// ---------------------------------------------------------------------------
// 升の絵（FV22 も使う）
// ---------------------------------------------------------------------------

/// 自動で「値ごと」の色にする、値の種類の数の上限（凡例を読み分けられる数。数の上限ではなく、超えたら「大きさ」の色にする）
const CLASSES: usize = 12;
/// f64 がそのまま表せる整数の上限
const WHOLE: f64 = 9_007_199_254_740_992.0;

/// 升の色の付け方（⚙「色」）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Color {
    /// 整数で 12 種類までなら値ごと、ほかは大きさ
    #[default]
    Auto,
    /// 値ごと（余りなど）
    Class,
    /// 大きさ
    Value,
    /// 桁の大きさ（$\operatorname{sign}(v)\log_{10}(1 + |v|)$）
    Log,
}

impl Color {
    /// ⚙ の値から
    pub fn read(text: Option<&str>) -> Color {
        match text {
            Some("class") => Color::Class,
            Some("value") => Color::Value,
            Some("log") => Color::Log,
            _ => Color::Auto,
        }
    }
}

/// 値から塗りの数への写し方。段のある絵では、**全部の段の値**から 1 つ作る（段ごとに色が変わらないように）
#[derive(Debug, Clone, PartialEq)]
pub enum Paint {
    /// 値ごとの番号（小さい順の値。番号 k の値が `[k]`）
    Class(Vec<f64>),
    /// 値の大きさ
    Value,
    /// 桁の大きさ
    Log,
}

impl Paint {
    /// 値の全部（空白は `NaN`）から決める
    pub fn new(values: impl Iterator<Item = f64> + Clone, color: Color) -> Paint {
        let limit = if color == Color::Class { usize::MAX } else { CLASSES };
        match color {
            Color::Value => Paint::Value,
            Color::Log => Paint::Log,
            Color::Auto | Color::Class => {
                let mut seen: Vec<f64> = Vec::new();
                for v in values.clone().filter(|v| v.is_finite()) {
                    let v = v + 0.0; // −0 は 0 と同じ
                    if color == Color::Auto && v.fract() != 0.0 {
                        return Paint::sized(values);
                    }
                    if let Err(k) = seen.binary_search_by(|s| s.total_cmp(&v)) {
                        if seen.len() == limit {
                            return Paint::sized(values);
                        }
                        seen.insert(k, v);
                    }
                }
                Paint::Class(seen)
            }
        }
    }

    /// 「大きさ」の色。桁が大きく違えば（$10^9$ から）桁の大きさ（1 つの大きな値のほかが同じ色に見えるため）
    fn sized(values: impl Iterator<Item = f64>) -> Paint {
        if values.filter(|v| !v.is_nan()).any(|v| v.abs() >= 1e9) { Paint::Log } else { Paint::Value }
    }

    /// 値の塗りの数（[`Raster::data`]・[`Layer::values`] に入れる）
    pub fn number(&self, v: f64) -> f32 {
        match self {
            _ if v.is_nan() => f32::NAN,
            Paint::Class(list) => list.binary_search_by(|s| s.total_cmp(&(v + 0.0))).map_or(f32::NAN, |k| k as f32),
            Paint::Value => v.clamp(f64::from(f32::MIN), f64::from(f32::MAX)) as f32,
            Paint::Log => (v.signum() * v.abs().ln_1p() / std::f64::consts::LN_10).clamp(-1e30, 1e30) as f32,
        }
    }

    /// 番号ごとの説明（値ごとの色だけ）
    pub fn labels(&self) -> Vec<String> {
        match self {
            Paint::Class(list) => list.iter().map(|v| number_text(*v)).collect(),
            _ => Vec::new(),
        }
    }

    /// 塗りの数が、書いてよい値そのものか（違えば、升の字を `texts` で渡す）
    fn plain(&self, values: &[f64]) -> bool {
        match self {
            Paint::Class(list) => list.iter().enumerate().all(|(k, v)| k as f64 == *v),
            Paint::Value => values.iter().all(|v| v.is_nan() || (v.fract() == 0.0 && v.abs() <= 16_777_216.0)),
            Paint::Log => false,
        }
    }
}

/// 升に書く数（整数はそのまま、ほかは有効数字 4 桁）
pub fn number_text(v: f64) -> String {
    if let Some(name) = crate::generic::atoms::name_of(v) {
        return name;
    }
    let text = if v.is_nan() {
        String::new()
    } else if v.is_infinite() {
        "∞".to_string()
    } else if v.fract() == 0.0 && v.abs() <= WHOLE {
        format!("{}", v.abs())
    } else if v.abs() >= 1e6 || v.abs() < 1e-3 {
        let e = v.abs().log10().floor();
        format!("{:.2}×10{}", v.abs() / 10f64.powf(e), superscript(&format!("{e}")))
    } else {
        let digits = (3.0 - v.abs().log10().floor()).max(0.0) as usize;
        let s = format!("{:.digits$}", v.abs());
        if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
    };
    if v < 0.0 { format!("−{text}") } else { text }
}

fn superscript(digits: &str) -> String {
    digits.chars().map(|c| match c { '-' => '⁻', c => "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10).unwrap_or(0) as usize).unwrap_or(c) }).collect()
}

/// 升目の置き場所
#[derive(Debug, Clone)]
pub struct Place {
    /// 横・縦の升の数
    pub w: usize,
    pub h: usize,
    /// 左下の升の**中心**（1 升は 1 × 1）
    pub corner: [f64; 2],
    /// 升の番号の付け方（カーソルの札）
    pub index: Option<CellIndex>,
}

impl Place {
    /// 横が番号 $i$・縦が番号 $j$ の升目（升の中心は点 $(i, j)$）。`first` は左下の番号
    pub fn plane(first: [i64; 2], w: usize, h: usize) -> Place {
        Place { w, h, corner: [first[0] as f64, first[1] as f64], index: Some(CellIndex { first, right: [1, 0], up: [0, 1] }) }
    }

    /// 行列と同じ向きの表（行 $i$ は上から、列 $j$ は左から。升の中心は点 $(j, -i)$）。`first` は左上の番号
    pub fn matrix(first: [i64; 2], rows: usize, cols: usize) -> Place {
        let last = first[0] + rows as i64 - 1;
        Place { w: cols, h: rows, corner: [first[1] as f64, -(last as f64)], index: Some(CellIndex { first: [last, first[1]], right: [0, 1], up: [-1, 0] }) }
    }
}

/// 升目の絵。`values` は**下の行から**、行の中は左から（空白は `NaN`）。`texts` は升の字（空なら値を書く）、`write` は字を書くか
pub fn board(values: &[f64], place: &Place, paint: &Paint, texts: Vec<String>, write: bool) -> Cells {
    let [x, y] = place.corner;
    let rect = [x - 0.5, x - 0.5 + place.w as f64, y - 0.5, y - 0.5 + place.h as f64];
    let kind = if matches!(paint, Paint::Class(_)) { RasterKind::Class } else { RasterKind::Value };
    let raster = Raster {
        kind,
        w: place.w,
        h: place.h,
        rect,
        channels: 1,
        data: values.iter().map(|v| paint.number(*v)).collect(),
        labels: paint.labels(),
        blobs: Vec::new(),
        blob_class: Vec::new(),
        slice: None,
    };
    let texts = match texts {
        t if !t.is_empty() || !write || paint.plain(values) => t,
        _ => values.iter().map(|v| number_text(*v)).collect(),
    };
    Cells { raster, numbers: write, texts, index: place.index.clone() }
}

/// 升目の値を段ごとに替える ▶（格子の漸化式）。`values` は段ごとの値を続けたもの（1 段は [`board`] と同じ並び）、`times` は段の番号、
/// `at` は初めに出す段（[`board`] に渡した段）
pub fn steps(name: &str, times: Vec<f64>, at: usize, values: &[f64], paint: &Paint, texts: Vec<String>) -> Frames {
    let data = values.iter().map(|v| f64::from(paint.number(*v))).collect();
    Frames { name: name.into(), times, at, tracks: vec![Track { target: Target::Cells, part: Part::Values, data }], texts }
}

/// ▶ のコマの数の目安（升の値は 1 コマに全部の升を渡すので、升が多い表では何行かずつ増やす）
const REVEAL_NUMBERS: usize = 4_000_000;
const REVEAL_FRAMES: usize = 240;

/// `count` 個の段を順に見せるときの、コマごとの最後の段（全部は `each` 個の数を渡す）。1 つずつでは多すぎれば、何段かずつ
fn stops(count: usize, each: usize) -> Vec<usize> {
    let most = (REVEAL_NUMBERS / each.max(1)).clamp(2, REVEAL_FRAMES);
    let step = count.div_ceil(most).max(1);
    let mut out: Vec<usize> = (0..count).skip(step - 1).step_by(step).collect();
    if out.last() != Some(&(count - 1)) {
        out.push(count - 1);
    }
    out
}

/// 升を順に見せる ▶。`order` は升ごとの順番（0 から。[`board`] と同じ並び。`count` は順番の数）、`first` は順番 0 の番号、`name` は番号の名前
pub fn reveal(cells: &Cells, order: &[usize], count: usize, first: i64, name: &str) -> Frames {
    let data = &cells.raster.data;
    let stops = stops(count, data.len());
    let shown = stops.iter().flat_map(|&s| data.iter().zip(order).map(move |(v, o)| if *o <= s { f64::from(*v) } else { f64::NAN })).collect();
    frames_of(&stops, first, name, vec![Track { target: Target::Cells, part: Part::Values, data: shown }])
}

fn frames_of(stops: &[usize], first: i64, name: &str, tracks: Vec<Track>) -> Frames {
    let times: Vec<f64> = stops.iter().map(|s| (first + *s as i64) as f64).collect();
    let texts = times.iter().map(|t| format!("{name} = {t} まで")).collect();
    Frames { name: name.into(), at: times.len() - 1, times, tracks, texts }
}

// ---------------------------------------------------------------------------
// 任意の桁の整数・分数での計算
// ---------------------------------------------------------------------------

/// べき・階乗・二項係数の途中の大きさの上限 [ビット]（超えたら f64 の値を使う）
const BITS: usize = 1 << 20;

/// 整数・分数だけで正確に計算できる式（変数は番号）
#[derive(Debug, Clone)]
enum Node {
    Num(Rat),
    Var(usize),
    Neg(Box<Node>),
    Bin(BinOp, Box<Node>, Box<Node>),
    Fun(Func, Vec<Node>),
}

impl Node {
    /// 展開した式から（`vars` のほかの文字・無理数の定数・整数にならない関数があれば `None`）
    fn of(e: &Expr, vars: &[&str]) -> Option<Node> {
        let sub = |e: &Expr| Node::of(e, vars).map(Box::new);
        Some(match e {
            Expr::Num(v) => Node::Num(rat_of_literal(*v)?),
            Expr::Var(v) => Node::Var(vars.iter().position(|n| n == v)?),
            Expr::Neg(a) => Node::Neg(sub(a)?),
            Expr::Bin(op, a, b) => Node::Bin(*op, sub(a)?, sub(b)?),
            Expr::Call(f, args) => match f {
                Func::Floor | Func::Ceil | Func::Abs | Func::Sign | Func::Mod | Func::Min | Func::Max | Func::NCr | Func::Gcd | Func::Lcm
                | Func::Totient | Func::ModInv | Func::IsPrime | Func::Moebius | Func::DivisorSigma | Func::PrimeOmega | Func::PrimeBigOmega | Func::PrimePi
                | Func::LegendreSymbol | Func::JacobiSymbol | Func::Gamma | Func::Sqrt | Func::Piece => {
                    Node::Fun(*f, args.iter().map(|a| Node::of(a, vars)).collect::<Option<_>>()?)
                }
                _ => return None,
            },
            _ => return None,
        })
    }

    fn whole(&self, at: &[Int]) -> Option<Int> {
        as_int(&self.eval(at)?)
    }

    fn eval(&self, at: &[Int]) -> Option<Rat> {
        Some(match self {
            Node::Num(r) => r.clone(),
            Node::Var(k) => Rat::from(at[*k].clone()),
            Node::Neg(a) => -a.eval(at)?,
            Node::Bin(op, a, b) => {
                let (a, b) = (a.eval(at)?, b.eval(at)?);
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div if b == Rat::ZERO => return None,
                    BinOp::Div => a / b,
                    BinOp::Pow => {
                        let n = small(&as_int(&b)?)?;
                        let size = bits(a.numerator()).max(bits(&Int::from(a.denominator().clone())));
                        if size.checked_mul(n.unsigned_abs() as usize)? > BITS || (n <= 0 && a == Rat::ZERO) {
                            return None;
                        }
                        let p = a.pow(n.unsigned_abs() as isize);
                        if n < 0 { Rat::ONE / p } else { p }
                    }
                }
            }
            Node::Fun(f, args) => return call(*f, args, at),
        })
    }

    /// 法 m（2 以上）での値。大きな数を作らずに計算できる所だけ（ほかは値を求めてから割る）
    fn modulo(&self, m: &Int, at: &[Int]) -> Option<Int> {
        let r = match self {
            Node::Neg(a) => -a.modulo(m, at)?,
            Node::Bin(BinOp::Add, a, b) => a.modulo(m, at)? + b.modulo(m, at)?,
            Node::Bin(BinOp::Sub, a, b) => a.modulo(m, at)? - b.modulo(m, at)?,
            Node::Bin(BinOp::Mul, a, b) => a.modulo(m, at)? * b.modulo(m, at)?,
            Node::Bin(BinOp::Pow, a, b) => {
                let n = b.whole(at).filter(|n| *n > Int::ZERO)?;
                mod_pow(&a.modulo(m, at)?, &n.unsigned_abs(), m)
            }
            Node::Fun(Func::NCr, args) if *m <= Int::from(1000) && is_prime(m) => lucas(args[0].whole(at)?, args[1].whole(at)?, m)?,
            _ => self.whole(at)?,
        };
        Some(modulo(&r, m))
    }
}

fn small(v: &Int) -> Option<i64> {
    i64::try_from(v).ok()
}

fn bits(v: &Int) -> usize {
    (v.to_f64().value().abs() + 1.0).log2().min(1e9).ceil() as usize + 1
}

/// 二項係数を素数 p で割った余り（リュカの定理: p 進の桁ごとの二項係数の積）
fn lucas(mut n: Int, mut k: Int, p: &Int) -> Option<Int> {
    if n < Int::ZERO {
        return None;
    }
    if k < Int::ZERO || k > n {
        return Some(Int::ZERO);
    }
    let q = small(p)?;
    let mut out = 1i64;
    while k > Int::ZERO {
        let (a, b) = (small(&(&n % p))?, small(&(&k % p))?);
        if b > a {
            return Some(Int::ZERO);
        }
        // 桁どうしの二項係数（p ≤ 1000 なので i64 で足りる）。分母は p と互いに素
        let (mut top, mut bottom) = (1i64, 1i64);
        for t in 0..b {
            top = top * (a - t) % q;
            bottom = bottom * (t + 1) % q;
        }
        out = out * top % q * small(&mod_inverse(&Int::from(bottom), p)?)? % q;
        (n, k) = (n / p, k / p);
    }
    Some(Int::from(out))
}

/// 数だけの引数での、関数の正確な値（分数にならなければ None）
pub(crate) fn exact_call(f: Func, args: Vec<Rat>) -> Option<Rat> {
    call(f, &args.into_iter().map(Node::Num).collect::<Vec<_>>(), &[])
}

/// 2 つの分数の計算（÷0・分数にならないべきは None）
pub(crate) fn exact_bin(op: BinOp, a: Rat, b: Rat) -> Option<Rat> {
    Node::Bin(op, Box::new(Node::Num(a)), Box::new(Node::Num(b))).eval(&[])
}

fn call(f: Func, args: &[Node], at: &[Int]) -> Option<Rat> {
    let whole = |k: usize| args.get(k)?.whole(at);
    let value = |k: usize| args.get(k)?.eval(at);
    let truth = |b: bool| if b { Rat::ONE } else { Rat::ZERO };
    Some(match f {
        Func::Mod => {
            let m = value(1)?;
            match as_int(&m) {
                Some(m) if m > Int::ONE => {
                    if let Some(r) = args[0].modulo(&m, at) {
                        return Some(Rat::from(r));
                    }
                }
                _ if m == Rat::ZERO => return None,
                _ => {}
            }
            let a = value(0)?;
            let q = Rat::from((&a / &m).floor());
            a - m * q
        }
        Func::Floor => Rat::from(value(0)?.floor()),
        Func::Ceil => Rat::from(value(0)?.ceil()),
        Func::Abs => {
            let a = value(0)?;
            if a < Rat::ZERO { -a } else { a }
        }
        Func::Sign => {
            let a = value(0)?;
            if a < Rat::ZERO { -Rat::ONE } else { truth(a > Rat::ZERO) }
        }
        Func::Min | Func::Max => {
            let mut best = value(0)?;
            for k in 1..args.len() {
                let v = value(k)?;
                if (f == Func::Min) == (v < best) && v != best {
                    best = v;
                }
            }
            best
        }
        Func::Gcd => Rat::from(gcd(&whole(0)?, &whole(1)?)),
        Func::Lcm => Rat::from(lcm(&whole(0)?, &whole(1)?)),
        Func::ModInv => Rat::from(mod_inverse(&whole(0)?, &whole(1)?)?),
        Func::Totient => Rat::from(totient(&whole(0).filter(|n| *n > Int::ZERO)?, &Budget::new(1_000_000)).ok()?),
        Func::IsPrime => truth(is_prime(&whole(0)?)),
        Func::CondInt => {
            let x: Vec<f64> = (0..args.len()).map(|k| value(k).map(|v| v.to_f64().value())).collect::<Option<_>>()?;
            let v = crate::implicit_maps::whole::value(&x);
            Rat::from(Int::from(v.is_finite().then_some(v as i64)?))
        }
        Func::Moebius | Func::PrimeOmega | Func::PrimeBigOmega | Func::PrimePi | Func::DivisorSigma | Func::LegendreSymbol | Func::JacobiSymbol => {
            let at: Option<Vec<f64>> = (0..args.len()).map(|k| small(&whole(k)?).map(|v| v as f64)).collect();
            let v = crate::arith::call(f, &at?).filter(|v| v.fract() == 0.0 && v.abs() < 9_007_199_254_740_992.0)?;
            Rat::from(Int::from(v as i64))
        }
        Func::Perm => {
            let args: Option<Vec<f64>> = (0..args.len()).map(|k| small(&whole(k)?).map(|v| v as f64)).collect();
            Rat::from(Int::from(crate::permutation::value(&args?)? as i64))
        }
        Func::Sqrt => {
            let a = value(0).filter(|a| *a >= Rat::ZERO)?;
            Rat::from(exact_root(a.numerator(), 2)?) / Rat::from(exact_root(&Int::from(a.denominator().clone()), 2)?)
        }
        Func::NCr => {
            let (n, k) = (small(&whole(0)?).filter(|n| *n >= 0)?, small(&whole(1)?)?);
            let k = k.min(n - k);
            if k < 0 {
                return Some(Rat::ZERO);
            }
            if k as usize > BITS / 64 {
                return None;
            }
            Rat::from((0..k).fold(Int::ONE, |c, t| c * Int::from(n - t) / Int::from(t + 1)))
        }
        // 第 2 種・第 1 種スターリング数。S(n + 1, k) = k S(n, k) + S(n, k − 1)・c(n + 1, k) = n c(n, k) + c(n, k − 1) を整数のまま
        Func::Stirling2 | Func::Stirling1 => {
            let (n, k) = (small(&whole(0)?).filter(|n| (0..=400).contains(n))?, small(&whole(1)?)?);
            if k < 0 || k > n {
                return Some(Rat::ZERO);
            }
            let mut row = vec![Int::ONE];
            for i in 0..n {
                let mut next = vec![Int::ZERO; row.len() + 1];
                for (j, v) in row.iter().enumerate() {
                    next[j] = &next[j] + v * Int::from(if f == Func::Stirling2 { j as i64 } else { i });
                    next[j + 1] = &next[j + 1] + v;
                }
                row = next;
            }
            Rat::from(row[k as usize].clone())
        }
        // 階乗 n! は Γ(n + 1)
        Func::Gamma => {
            let n = small(&whole(0)?).filter(|n| (1..=20_000).contains(n))?;
            Rat::from((1..n).fold(Int::ONE, |c, t| c * Int::from(t)))
        }
        // 場合分け（[`crate::functions::piece_index`] と同じ形。余裕の大きさでなく符号だけを使う）
        Func::Piece => {
            let mut at_case = 0;
            while at_case + 2 < args.len() {
                let (k, strict) = (small(&whole(at_case)?)? as usize, small(&whole(at_case + 1)?)?);
                let mut ok = true;
                for j in 0..k {
                    let m = value(at_case + 2 + j)?;
                    ok &= m > Rat::ZERO || (m == Rat::ZERO && strict >> j & 1 == 0);
                }
                if ok {
                    return value(at_case + 2 + k);
                }
                at_case += 3 + k;
            }
            return None;
        }
        _ => return None,
    })
}

/// スライダーの値を数にした式（正確な計算は、変数のほかに文字の無い式だけ）
fn fixed(row: &Row, e: &Expr, vars: &[&str]) -> Expr {
    e.substitute(&|v: &str| row.params.get(v).filter(|z| z.im == 0.0 && !vars.contains(&v)).map(|z| Expr::Num(z.re)))
}

// ---------------------------------------------------------------------------
// 番号の式の値
// ---------------------------------------------------------------------------

/// 番号の並びでの値: f64 の値と、f64 で表せない大きな整数の字（位置, 字）
#[derive(Debug, Clone, Default)]
struct Column {
    values: Vec<f64>,
    big: Vec<(usize, String)>,
}

/// 番号の式
enum Rule {
    /// まとめて計算する命令と、正確な式
    Whole(Program, Option<Node>),
    /// 番号を入れてから 1 つずつ展開する式（漸化式の数列など、番号が文字のままでは展開できないもの）
    Each(Expr),
}

impl Rule {
    fn new(row: &Row, e: Expr, vars: &[&str]) -> Result<Rule, String> {
        let ready = row.expanded(&e).and_then(|list| match list.as_slice() {
            [one] => Ok((row.compile(one, vars)?, one.clone())),
            _ => Err(format!("表のマスに入る値は、数 1 つにしてください（この式の値は {} 個の組です）", list.len())),
        });
        match ready {
            Ok((p, one)) => {
                let one = fixed(row, &one, vars);
                // f64 の整数の計算で正確に求まる式は、そのまま
                let names: Vec<String> = vars.iter().map(|v| v.to_string()).collect();
                let node = if finite::exact_in_f64(&one, &names) { None } else { Node::of(&one, vars) };
                Ok(Rule::Whole(p, node))
            }
            Err(e1) => {
                // 番号を入れれば展開できるか、初めの方で試す
                let rule = Rule::Each(e.clone());
                let trial = [1.0, 2.0, 3.0, 0.0].iter().any(|k| {
                    let cols: Vec<Vec<f64>> = vars.iter().map(|_| vec![*k]).collect();
                    rule.eval(row, &cols, vars).is_ok_and(|c| c.values[0].is_finite())
                });
                if trial {
                    return Ok(rule);
                }
                // 番号の文字のせいの誤り（漸化式）なら、番号を入れて展開したときの誤り（「初項 F_1 を…」）のほうが分かる
                let blames_index = vars.iter().any(|v| e1.starts_with(&format!("変数 '{v}'")));
                let numbered = e.substitute(&|name: &str| vars.contains(&name).then_some(Expr::Num(3.0)));
                Err(row.expanded(&numbered).err().filter(|_| blames_index).unwrap_or(e1))
            }
        }
    }

    fn eval(&self, row: &Row, cols: &[Vec<f64>], vars: &[&str]) -> Result<Column, String> {
        let n = cols[0].len();
        let mut out = Column { values: vec![f64::NAN; n], big: Vec::new() };
        match self {
            Rule::Whole(p, node) => {
                let inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
                p.eval_batch_real(&inputs, &mut out.values);
                if let Some(node) = node {
                    let mut at = vec![Int::ZERO; cols.len()];
                    for (k, v) in out.values.iter_mut().enumerate() {
                        for (a, c) in at.iter_mut().zip(cols) {
                            *a = Int::from(c[k] as i64);
                        }
                        if let Some(r) = node.eval(&at) {
                            // f64 に入らない大きさは、最大値の色（字は正確）
                            *v = r.to_f64().value().clamp(f64::MIN, f64::MAX);
                            if v.abs() > WHOLE {
                                if let Some(i) = as_int(&r) {
                                    out.big.push((k, big_text(&i)));
                                }
                            }
                        }
                    }
                }
            }
            Rule::Each(e) => {
                let defs = crate::expand::current_defs();
                let mut x = Expander::new(&defs, row.params);
                for (k, v) in out.values.iter_mut().enumerate() {
                    let e = e.substitute(&|name: &str| vars.iter().position(|n| *n == name).map(|i| Expr::Num(cols[i][k])));
                    // 値の無い番号（初項より前など）は空白
                    let Ok(Val::S(e)) = x.val(&e) else { continue };
                    let Ok(p) = row.compile(&e, &[]) else { continue };
                    let mut z = [Complex64::new(0.0, 0.0)];
                    p.eval_batch(&[], &mut z);
                    *v = crate::eval::as_real(z[0]);
                }
            }
        }
        // 0 で割った所などは値なし
        out.values.iter_mut().filter(|v| v.is_infinite()).for_each(|v| *v = f64::NAN);
        Ok(out)
    }
}

/// 大きな整数の字（長ければ桁数の形）
fn big_text(v: &Int) -> String {
    let s = v.to_string().replace('-', "−");
    let digits = s.trim_start_matches('−');
    if digits.len() <= 21 {
        return s;
    }
    let sign = if s.starts_with('−') { "−" } else { "" };
    format!("{sign}{}.{}×10{}", &digits[..1], &digits[1..3], superscript(&(digits.len() - 1).to_string()))
}

/// 小分けの計算を時間まで進める。`step(状態)` は 1 区切り進めて、終わったら `true`。返すのは状態と、最後まで終わったか
fn run<S: Clone + 'static>(key: &str, fresh: impl FnOnce() -> S, mut step: impl FnMut(&mut S) -> Result<bool, String>) -> Result<(S, bool), String> {
    let mut state = match resume::<S>(key) {
        Resumed::Done(s) => {
            save(key, s.clone(), true);
            return Ok((s, true));
        }
        Resumed::Paused(s) => {
            save(key, s.clone(), false);
            return Ok((s, false));
        }
        Resumed::Continue(s) => s.unwrap_or_else(fresh),
    };
    let job = crate::timing::job();
    let done = loop {
        if step(&mut state)? {
            break true;
        }
        if job.out_of_time() {
            break false;
        }
    };
    save(key, state.clone(), done);
    Ok((state, done))
}

/// 1 区切りで計算する升の数
const CHUNK: usize = 4096;

/// `count` 個の升の値（番号は `at(k)`。`Column::values` は計算した所まで）
fn fill(row: &Row, rule: &Rule, vars: &[&str], count: usize, what: &str, at: impl Fn(usize) -> [f64; 2]) -> Result<(Column, bool), String> {
    run(&row.key(what), Column::default, |s| {
        let from = s.values.len();
        let to = count.min(from + CHUNK);
        let cols: Vec<Vec<f64>> = (0..vars.len()).map(|d| (from..to).map(|k| at(k)[d]).collect()).collect();
        let c = rule.eval(row, &cols, vars)?;
        s.values.try_reserve(c.values.len()).map_err(|_| "マスが多すぎて、記憶の場所が足りません（行と列の数を減らしてください）".to_string())?;
        s.values.extend(c.values);
        s.big.extend(c.big.into_iter().map(|(k, t)| (k + from, t)));
        Ok(to == count)
    })
}

// ---------------------------------------------------------------------------
// table(…) の行
// ---------------------------------------------------------------------------

/// 正の整数の引数（端数は最も近い整数にして知らせる。スライダーを動かしている間に誤りにならないように）
fn count(row: &Row, text: &str, what: &str, scene: &mut Scene) -> Result<usize, String> {
    let v = row.number(text, what)?;
    let n = v.round();
    if !(1.0..=WHOLE).contains(&n) {
        return Err(format!("{what}は、1 以上の整数にしてください（今は {}）", number_text(v)));
    }
    if (v - n).abs() > 1e-9 {
        scene.note(format!("{what} {} を {n} に丸めました", number_text(v)));
    }
    Ok(n as usize)
}

const FORMS: &str = "table(c, m, n)（m 行 n 列）・table(f, N)（1 から N まで）・table(A)（行列・有限の関係）・table(C, N)（番号つきの集合の段）のどれかの形で書いてください";

/// `table(…)` の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    if args.is_empty() || args.len() > 3 {
        return Err(format!("{FORMS}（今は引数が {} 個）", args.len()));
    }
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new("表")));
    }
    let first = args[0].text.as_str();
    let name = plain_name(first);
    let mut s = Scene::new("表");
    if let Some(name) = &name {
        // 集合の漸化式の段（初めの段から）
        if let Some(r) = super::families::recursion(name) {
            let [_, n] = args.as_slice() else { return Err(format!("集合の漸化式 {name} は、table({name}, 段の数) と書いてください")) };
            crate::expand::note_used(name);
            let n = count(row, &n.text, "段の数", &mut s)?;
            let start = row.settings.text("zero").map_or(super::recursion::first(&r), |_| first_index(row));
            return stacked(row, s, n, name, start, |k| Ok(Bands::of(&*super::recursion::stage(&r, k)?, row.view[0], row.view[1])));
        }
        // 番号つきの集合（段に積む）
        if let Some(set) = row.claim(name).and_then(|c| indexed_set(&c.line)) {
            let [_, n] = args.as_slice() else { return Err(format!("番号つきの集合 {name} は、table({name}, 段の数) と書いてください")) };
            let n = count(row, &n.text, "段の数", &mut s)?;
            return stacked(row, s, n, name, first_index(row), |k| Bands::read(row, &level_set(&set, k)?));
        }
        if let ([_, n], true) = (args.as_slice(), interval_sequence(row, name)) {
            let n = count(row, &n.text, "段の数", &mut s)?;
            s.note(format!("{name} の番号ごとの [a, b] を区間と読みました"));
            return stacked(row, s, n, name, first_index(row), |k| Bands::read(row, &level_interval(row, name, k)?));
        }
        if crate::expand::is_set_name(name) {
            return relation(row, s, name, &args);
        }
    }
    if let Some((m, n, items)) = matrix(row, first, name.as_deref()) {
        return matrix_table(row, s, first, (m, n, items), &args);
    }
    let (rule, vars) = rule_of(row, first, name.as_deref(), args.len())?;
    if vars.len() == 2 {
        let [_, m, n] = args.as_slice() else {
            return Err(format!("{first} は番号が 2 つの式なので、table({first}, m, n) のように行の数と列の数を書いてください"));
        };
        let (m, n) = (count(row, &m.text, "行の数", &mut s)?, count(row, &n.text, "列の数", &mut s)?);
        let start = first_index(row);
        let total = m.checked_mul(n).ok_or("マスが多すぎます（行と列の数を減らしてください）")?;
        let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
        let (c, done) = fill(row, &rule, &refs, total, "table", |k| [(start + (k / n) as i64) as f64, (start + (k % n) as i64) as f64])?;
        return grid(row, s, c, done, (m, n), Color::read(row.settings.text("color")));
    }
    let n = count(row, &args[1].text, "並べる数 N ", &mut s)?;
    line_up(row, s, &rule, &vars, n, args.get(2).map(|a| a.text.as_str()))
}

/// ⚙「番号を 0 から」
fn first_index(row: &Row) -> i64 {
    i64::from(!row.settings.on("zero", false))
}

/// 引数の文が名前 1 つ（`c`・`c_1`・`{alpha}`・`isprime`）なら、その名前
fn plain_name(text: &str) -> Option<String> {
    let name = unwritten(text);
    let ok = !text.contains(['(', ' ']) && name.chars().next().is_some_and(char::is_alphabetic) && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    ok.then_some(name)
}

/// 番号の式の文（関係の無い式 1 つ。$i$ は番号と読む）
fn index_expr(text: &str) -> Result<Expr, String> {
    let chains = crate::parser::parse_system_indexed(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    match chains.as_slice() {
        [c] if c.rels.is_empty() => Ok(c.exprs[0].clone()),
        _ => Err(format!("表の 1 つ目は、番号の式にしてください（{text} は等式か不等式です）")),
    }
}

/// 1 つ目の引数の、番号の式と番号の名前（1 つか 2 つ）
fn rule_of(row: &Row, text: &str, name: Option<&str>, args: usize) -> Result<(Rule, Vec<String>), String> {
    if args < 2 {
        return Err(match name {
            Some(n) if crate::expand::current_defs().get(n).is_none() && !row.params.contains_key(n) => {
                format!("{n} という行列・関係がありません（{n} = … の行を足すか、table({n}, m, n) のように大きさを書いてください）")
            }
            _ => FORMS.to_string(),
        });
    }
    let owned = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<String>>();
    if let Some(name) = name {
        let written = super::written(name);
        let as_function = |k: usize| -> Result<(Rule, Vec<String>), String> {
            let vars: &[&str] = if k == 1 { &["n"] } else { &["i", "j"] };
            Ok((Rule::new(row, index_expr(&format!("{written}({})", vars.join(",")))?, vars)?, owned(vars)))
        };
        match crate::expand::function_arity(name) {
            Some(k @ 1..=2) => return as_function(k),
            Some(k) => return Err(format!("{name} は引数が {k} 個の関数です。表にできるのは、番号 1 つの f(n) か 2 つの c(i, j) です")),
            None => {}
        }
        // 数列 a_n
        if crate::expand::current_defs().seq(name).is_some() {
            crate::expand::note_used(name);
            return Ok((Rule::new(row, index_expr(&format!("{written}_(n)"))?, &["n"])?, owned(&["n"])));
        }
        // 用意された関数（isprime・gcd など）
        if let Ok(e) = index_expr(&format!("{name}(n)")) {
            if matches!(&e, Expr::Call(_, a) if a.len() == 1) {
                return Ok((Rule::new(row, e, &["n"])?, owned(&["n"])));
            }
        }
        if let Ok(e) = index_expr(&format!("{name}(i,j)")) {
            if matches!(&e, Expr::Call(_, a) if a.len() == 2) {
                return Ok((Rule::new(row, e, &["i", "j"])?, owned(&["i", "j"])));
            }
        }
        if !["i", "j", "k", "n", "x"].contains(&name) && !row.params.contains_key(name) && crate::expand::current_defs().get(name).is_none() {
            let hint = if name == "phi" { "。オイラーの関数は totient と書きます" } else { "" };
            return Err(format!("{name} という番号の関数がありません（{name}(i, j) = … か {name}(n) = … の行を足してください{hint}）"));
        }
    }
    let e = index_expr(text)?;
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    let known = crate::expand::current_defs();
    // 番号の i, j は、同じ名前のスライダー・定義があっても番号（行の左辺の c(i, j) と同じ）
    let pair = vars.iter().any(|v| v == "i" || v == "j");
    if pair && args == 3 {
        return Ok((Rule::new(row, e, &["i", "j"])?, owned(&["i", "j"])));
    }
    vars.retain(|v| v == "i" || v == "j" || (!row.params.contains_key(v) && known.get(v).is_none() && known.seq(v).is_none()));
    match vars.as_slice() {
        [v] => {
            let v = v.clone();
            Ok((Rule::new(row, e, &[&v])?, vec![v]))
        }
        [] => match e.uses_var("n") || e.uses_var("k") {
            // 番号の n と同じ名前のスライダーがある
            true => {
                let v = if e.uses_var("n") { "n" } else { "k" };
                crate::expand::add_note(&format!("{v} はスライダーでなく、並べる番号と読みました"));
                Ok((Rule::new(row, e, &[v])?, owned(&[v])))
            }
            false => Err(format!("{text} に番号の文字がありません（表は i, j の式、並べるときは n の式にしてください）")),
        },
        many if pair => Err(format!("番号 i, j の式は、table({text}, m, n) のように行の数と列の数を書いてください（決まっていない文字: {}）", many.join(", "))),
        many => Err(format!("番号の文字は 1 つにしてください（決まっていない文字: {}。表にするなら i, j で書きます）", many.join(", "))),
    }
}

/// 表の絵（行 i は上から、列 j は左から）。`c` は上の行から
fn grid(row: &Row, mut s: Scene, c: Column, done: bool, (m, n): (usize, usize), color: Color) -> Result<Shaped, String> {
    let start = first_index(row);
    let up = row.settings.on("up", false);
    s.kind = format!("{m} × {n} の表");
    // 途中なら、計算した行まで（上から）
    let rows = c.values.len().div_ceil(n);
    if !done {
        note_unfinished(&format!("表の {rows} 行目まで"));
    }
    let mut values = Vec::new();
    values.try_reserve(rows * n).map_err(|_| "マスが多すぎて、記憶の場所が足りません（行と列の数を減らしてください）".to_string())?;
    // 下の行から並べる
    let order: Vec<usize> = if up { (0..rows).collect() } else { (0..rows).rev().collect() };
    for i in &order {
        let line = &c.values[i * n..((i + 1) * n).min(c.values.len())];
        values.extend_from_slice(line);
        values.resize(values.len() + n - line.len(), f64::NAN);
    }
    check_values(&c.values, &mut s)?;
    let place = if up {
        let p = Place::plane([start, start], n, rows);
        Place { index: Some(CellIndex { first: [start, start], right: [0, 1], up: [1, 0] }), ..p }
    } else {
        Place::matrix([start, start], rows, n)
    };
    let paint = Paint::new(values.iter().copied(), color);
    // f64 で表せない大きな整数の字
    let big: BTreeMap<usize, &String> = c.big.iter().map(|(k, t)| (*k, t)).collect_tree();
    let write = row.settings.on("numbers", true);
    let texts = if big.is_empty() || !write {
        Vec::new()
    } else {
        order.iter().flat_map(|i| (0..n).map(move |j| i * n + j)).map(|k| big.get(&k).map_or_else(|| number_text(c.values.get(k).copied().unwrap_or(f64::NAN)), |t| t.to_string())).collect()
    };
    s.note(if up { "行 i は下から上へ、列 j は左から右へ" } else { "行 i は上から下へ、列 j は左から右へ" });
    if paint == Paint::Log {
        s.note("色は桁の大きさ（対数）");
    }
    let cells = board(&values, &place, &paint, texts, write);
    heads(&mut s, rows, n, start, up, |k| (start + k as i64).to_string(), |k| (start + k as i64).to_string());
    let reveal_by = row.settings.text("play").unwrap_or("none");
    if matches!(reveal_by, "rows" | "cols") {
        let by_row = reveal_by == "rows";
        let ranks: Vec<usize> = order.iter().flat_map(|i| (0..n).map(move |j| if by_row { *i } else { j })).collect();
        s.frames = Some(reveal(&cells, &ranks, if by_row { rows } else { n }, start, if by_row { "i" } else { "j" }));
    }
    s.cells = Some(cells);
    Ok(Shaped::Scene(s))
}

/// 値の無いマスを知らせる（全部無ければ誤り）
fn check_values(values: &[f64], s: &mut Scene) -> Result<(), String> {
    let none = values.iter().filter(|v| v.is_nan()).count();
    if none == values.len() {
        return Err("どのマスにも実数の値がありません（番号の始まりを ⚙ で 0 にするか、式を確かめてください）".into());
    }
    if none > 0 {
        s.note(format!("実数の値の無いマス {none} 個は空白"));
    }
    Ok(())
}

/// 行と列の見出し（表の左と上。40 個を超えたら飛ばして書く）
fn heads(s: &mut Scene, rows: usize, cols: usize, start: i64, up: bool, row_text: impl Fn(usize) -> String, col_text: impl Fn(usize) -> String) {
    let f = start as f64;
    let y = |k: f64| if up { f + k } else { -(f + k) };
    let label = |x: f64, y: f64, text: String| Label { at: [x, y, 0.0], text, role: Role::Aux };
    s.labels.extend((0..rows).step_by(rows.div_ceil(40).max(1)).map(|k| label(f - 1.0, y(k as f64), row_text(k))));
    s.labels.extend((0..cols).step_by(cols.div_ceil(40).max(1)).map(|k| label(f + k as f64, y(-1.0), col_text(k))));
}

/// 1 つ目の引数が行列なら、その行の数・列の数・成分
fn matrix(row: &Row, text: &str, name: Option<&str>) -> Option<(usize, usize, Vec<Expr>)> {
    let is = name.map_or_else(|| text.trim_start().starts_with('⟦'), |n| crate::expand::current_defs().get(n).is_some() && crate::expand::function_sides(n).is_none());
    if !is {
        return None;
    }
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    crate::expand::matrix_value(&e, row.params).ok().flatten()
}

fn matrix_table(row: &Row, s: Scene, text: &str, (m, n, items): (usize, usize, Vec<Expr>), args: &[super::Arg]) -> Result<Shaped, String> {
    if args.len() > 1 {
        let size = args[1..].iter().map(|a| row.number(&a.text, "表の大きさ")).collect::<Result<Vec<_>, _>>()?;
        if size != [m as f64, n as f64] {
            return Err(format!("行列 {text} は {m} 行 {n} 列なので、table({text}) と書いてください"));
        }
    }
    let values = items
        .iter()
        .map(|e| {
            let p = row.compile(e, &[])?;
            let mut z = [Complex64::new(0.0, 0.0)];
            p.eval_batch(&[], &mut z);
            Ok(crate::eval::as_real(z[0]))
        })
        .collect::<Result<Vec<f64>, String>>()?;
    // 行列は、既定で成分の大きさを色にする
    let color = row.settings.text("color").map_or(Color::Value, |c| Color::read(Some(c)));
    let Shaped::Scene(mut s) = grid(row, s, Column { values, big: Vec::new() }, true, (m, n), color)? else { return Ok(Shaped::No) };
    s.kind = format!("{m} 行 {n} 列の行列の表");
    Ok(Shaped::Scene(s))
}

// ---------------------------------------------------------------------------
// 1 から N までを並べる
// ---------------------------------------------------------------------------

/// 並べ方（⚙「並べ方」）
#[derive(Clone, Copy, PartialEq)]
enum Layout {
    Grid,
    Spiral,
    Golden,
    Circle,
    Triangle,
}

/// 四角のらせんの k 番目（0 から）の升: (0,0), (1,0), (1,1), (0,1), (−1,1), …（右・上・左・下と反時計回り）
pub fn spiral(k: usize) -> [i64; 2] {
    if k == 0 {
        return [0, 0];
    }
    // 輪 r の升は (2r−1)² ≤ k < (2r+1)²
    let mut r = (((k as f64).sqrt() + 1.0) / 2.0) as i64;
    while (2 * r - 1).pow(2) > k as i64 {
        r -= 1;
    }
    while (2 * r + 1).pow(2) <= k as i64 {
        r += 1;
    }
    let d = k as i64 - (2 * r - 1).pow(2);
    match (d / (2 * r), d % (2 * r)) {
        (0, t) => [r, 1 - r + t],
        (1, t) => [r - 1 - t, r],
        (2, t) => [-r, r - 1 - t],
        (_, t) => [1 - r + t, -r],
    }
}

fn line_up(row: &Row, mut s: Scene, rule: &Rule, vars: &[String], n: usize, width: Option<&str>) -> Result<Shaped, String> {
    let start = first_index(row);
    let layout = match row.settings.text("layout") {
        Some("spiral") => Layout::Spiral,
        Some("golden") => Layout::Golden,
        Some("circle") => Layout::Circle,
        Some("triangle") => Layout::Triangle,
        _ => Layout::Grid,
    };
    let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
    let (c, done) = fill(row, rule, &refs, n, "line", |k| [(start + k as i64) as f64, 0.0])?;
    let got = c.values.len();
    if !done {
        note_unfinished(&format!("{} まで", start + got as i64 - 1));
    }
    check_values(&c.values, &mut s)?;
    let paint = Paint::new(c.values.iter().copied(), Color::read(row.settings.text("color")));
    if paint == Paint::Log {
        s.note("色は桁の大きさ（対数）");
    }
    let last = start + n as i64 - 1;
    // 1 段の幅: 3 つ目の引数 → ⚙ → 既定（100 個までは 10、ほかは正方形に近く）
    let width = width.or(row.settings.text("width")).filter(|t| !t.trim().is_empty());
    let play = row.settings.text("play").is_some_and(|p| p != "none");
    let value_text = |k: usize| c.big.iter().find(|b| b.0 == k).map_or_else(|| number_text(c.values[k]), |b| b.1.clone());
    match layout {
        Layout::Grid | Layout::Spiral => {
            let spots: Vec<[i64; 2]>;
            if layout == Layout::Grid {
                let w = match width {
                    Some(t) => count(row, t, "1 段の幅", &mut s)?,
                    None if n <= 100 => 10,
                    None => (n as f64).sqrt().ceil() as usize,
                };
                spots = (0..got).map(|k| [(k % w) as i64 + 1, -((k / w) as i64) - 1]).collect();
                s.kind = format!("{start}〜{last} を幅 {w} で並べた表");
            } else {
                spots = (0..got).map(spiral).collect();
                s.kind = format!("{start}〜{last} を四角のらせんに並べた表");
            }
            let (lo, hi) = spots.iter().fold(([i64::MAX; 2], [i64::MIN; 2]), |(a, b), p| ([a[0].min(p[0]), a[1].min(p[1])], [b[0].max(p[0]), b[1].max(p[1])]));
            let (w, h) = ((hi[0] - lo[0] + 1) as usize, (hi[1] - lo[1] + 1) as usize);
            let (mut values, mut order) = (vec![f64::NAN; w * h], vec![0; w * h]);
            // 升の字は番号 n（色が値）。⚙ で値にできる
            let write = row.settings.on("numbers", true);
            let as_value = row.settings.text("write") == Some("value");
            let mut texts = if write { vec![String::new(); w * h] } else { Vec::new() };
            for (k, p) in spots.iter().enumerate() {
                let cell = (p[1] - lo[1]) as usize * w + (p[0] - lo[0]) as usize;
                values[cell] = c.values[k];
                order[cell] = k;
                if write {
                    texts[cell] = if as_value { value_text(k) } else { (start + k as i64).to_string() };
                }
            }
            if write {
                s.note(if as_value { "マスの数は値" } else { "マスの数は番号、色が値" });
            }
            let place = Place { w, h, corner: [lo[0] as f64, lo[1] as f64], index: None };
            let cells = board(&values, &place, &paint, texts, write);
            if play {
                s.frames = Some(reveal(&cells, &order, got, start, &vars[0]));
            }
            s.cells = Some(cells);
        }
        Layout::Golden | Layout::Circle | Layout::Triangle => {
            let w = match (layout, width) {
                (Layout::Circle, Some(t)) => row.number(t, "円周を分ける数").and_then(|w| if w > 0.0 { Ok(w) } else { Err("円周を分ける数は、正の数にしてください".to_string()) })?,
                _ => 10.0,
            };
            let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
            let spot = |k: usize| -> [f64; 2] {
                match layout {
                    // 点 1 つの広さが 1 になる半径
                    Layout::Golden => {
                        let (r, a) = ((k as f64 + 0.5).sqrt() / std::f64::consts::PI.sqrt(), k as f64 * golden);
                        [r * a.cos(), r * a.sin()]
                    }
                    Layout::Circle => {
                        let v = (start + k as i64) as f64;
                        let (r, a) = (1.0 + v / w, std::f64::consts::TAU * (v / w).fract());
                        [r * a.cos(), r * a.sin()]
                    }
                    _ => {
                        // 上から r 段目（0 から）に r + 1 個
                        let mut r = (((8.0 * k as f64 + 1.0).sqrt() - 1.0) / 2.0) as usize;
                        while r * (r + 1) / 2 > k {
                            r -= 1;
                        }
                        while (r + 1) * (r + 2) / 2 <= k {
                            r += 1;
                        }
                        [(k - r * (r + 1) / 2) as f64 - r as f64 / 2.0, -(r as f64)]
                    }
                }
            };
            s.kind = match layout {
                Layout::Golden => format!("{start}〜{last} を黄金角の渦に並べた点"),
                Layout::Circle => format!("{start}〜{last} を円周 {} 等分に並べた点", number_text(w)),
                _ => format!("{start}〜{last} を三角に並べた表"),
            };
            // 値ごとの色なら層を分ける（層の名前が凡例になる）
            let groups: Vec<(u8, String, Vec<usize>)> = match &paint {
                Paint::Class(list) => {
                    let mut of: Vec<Vec<usize>> = vec![Vec::new(); list.len()];
                    for (k, v) in c.values.iter().enumerate() {
                        let g = paint.number(*v);
                        if !g.is_nan() {
                            of[g as usize].push(k);
                        }
                    }
                    paint.labels().into_iter().zip(of).enumerate().map(|(g, (name, ks))| ((g % 250) as u8, name, ks)).collect()
                }
                _ => vec![(0, String::new(), (0..got).filter(|k| !c.values[*k].is_nan()).collect())],
            };
            let square = layout == Layout::Triangle;
            let each = if square { 6 } else { 1 };
            let stops = stops(got, 1);
            let mut tracks = Vec::new();
            for (tone, name, ks) in groups {
                let mut points: Vec<P3> = Vec::with_capacity(ks.len() * each);
                for &k in &ks {
                    let [x, y] = spot(k);
                    if square {
                        let q = |a: f64, b: f64| row.place(&[x + 0.46 * a, y + 0.46 * b]);
                        points.extend([q(-1.0, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(-1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0)]);
                    } else {
                        points.push(row.place(&[x, y]));
                    }
                }
                let mut layer = Layer::new(Role::Main, &points).tone(tone).named(&name);
                if !matches!(paint, Paint::Class(_)) {
                    layer = layer.colored(ks.iter().flat_map(|&k| std::iter::repeat_n(paint.number(c.values[k]), each)).collect(), Palette::Value);
                }
                layer.pieces = (0..ks.len()).map(|k| (k * each) as u32).collect();
                layer.tags = ks.iter().map(|&k| format!("{} = {}: {}", vars[0], start + k as i64, value_text(k))).collect();
                let target = if square { Target::Fills(s.fill(layer)) } else { Target::Points(s.point(layer)) };
                let shown = stops.iter().flat_map(|&stop| [0.0, (ks.partition_point(|&k| k <= stop) * each) as f64]).collect();
                tracks.push(Track { target, part: Part::Shown, data: shown });
            }
            if play {
                s.frames = Some(frames_of(&stops, start, &vars[0], tracks));
            }
        }
    }
    Ok(Shaped::Scene(s))
}

// ---------------------------------------------------------------------------
// 有限の関係・平面の集合の表
// ---------------------------------------------------------------------------

/// 集合の名前を開いて、内包的表記か有限集合にする
fn opened(name: &str) -> Option<SetE> {
    let mut s = crate::expand::set_def(name)?;
    for _ in 0..8 {
        match &s {
            SetE::Named(n) => s = crate::expand::set_def(n)?,
            _ => break,
        }
    }
    Some(s)
}

/// 関係（平面の集合）の表: `table(R)` は台の要素を並べ、`table(S, m, n)` は番号の点 (i, j) が入るか
fn relation(row: &Row, mut s: Scene, name: &str, args: &[super::Arg]) -> Result<Shaped, String> {
    let set = opened(name).ok_or_else(|| format!("集合 {name} がありません"))?;
    let inside = "入る";
    let (values, m, n, left, right): (Vec<f64>, usize, usize, Vec<String>, Vec<String>);
    let mut done = true;
    match args {
        [_] => {
            let not_finite = || format!("{name} は有限集合の関係でないので、table({name}, m, n) のように行の数と列の数を書いてください");
            let (pairs, lists) = match &set {
                SetE::Builder { point, cond } => {
                    let found = finite::members(point, cond, row.params).ok_or_else(not_finite)?;
                    if found.checked < found.total {
                        note_unfinished(&format!("{name} の組 {} 個まで", found.checked));
                    }
                    if found.edges > 0 {
                        s.note(format!("境目で決められない組 {} 個は「入らない」の色", found.edges));
                    }
                    (found.inside, found.lists)
                }
                other => {
                    let pairs = finite::enumerate(other, row.params).ok_or_else(not_finite)?;
                    // 組だけを書いた関係: 出てくる数の全部を、行と列の両方に
                    let mut all: Vec<f64> = pairs.iter().flatten().copied().collect();
                    all.sort_by(f64::total_cmp);
                    all.dedup();
                    (pairs, vec![all.clone(), all])
                }
            };
            let [a, b] = lists.as_slice() else { return Err(format!("{name} は 2 つの数の組の集合でないので、表にできません")) };
            if pairs.iter().any(|p| p.len() != 2) {
                return Err(format!("{name} は 2 つの数の組の集合でないので、表にできません"));
            }
            (m, n) = (a.len(), b.len());
            let mut v = vec![0.0; m * n];
            let find = |l: &[f64], x: f64| l.iter().position(|y| *y == x);
            for p in &pairs {
                if let (Some(i), Some(j)) = (find(a, p[0]), find(b, p[1])) {
                    v[i * n + j] = 1.0;
                }
            }
            values = v;
            (left, right) = (a.iter().map(|v| number_text(*v)).collect(), b.iter().map(|v| number_text(*v)).collect());
            s.kind = format!("関係 {name} の表（{m} × {n}、入る組 {} 個）", pairs.len());
        }
        [_, a, b] => {
            (m, n) = (count(row, &a.text, "行の数", &mut s)?, count(row, &b.text, "列の数", &mut s)?);
            let start = first_index(row);
            let vars = ["x".to_string(), "y".to_string()];
            let cond = crate::logic::member(&Expr::Tuple(vec![Expr::Var("x".into()), Expr::Var("y".into())]), &set, &crate::expand::set_def)?;
            let judge = Judge::new(row, &cond, &vars)?;
            let total = m.checked_mul(n).ok_or("マスが多すぎます（行と列の数を減らしてください）")?;
            let (v, finished) = run(&row.key("relation"), Vec::<f64>::new, |v| {
                let (from, to) = (v.len(), total.min(v.len() + CHUNK));
                let cols = [(from..to).map(|k| (start + (k / n) as i64) as f64).collect::<Vec<f64>>(), (from..to).map(|k| (start + (k % n) as i64) as f64).collect()];
                v.extend(judge.cells(&[&cols[0], &cols[1]]).into_iter().map(|t| f64::from(t.inside)));
                Ok(to == total)
            })?;
            done = finished;
            (values, left, right) = (v, Vec::new(), Vec::new());
            s.kind = format!("集合 {name} に入る番号の組の表（{m} × {n}）");
        }
        _ => return Err(format!("集合 {name} は、table({name}) か table({name}, m, n) と書いてください")),
    }
    let kind = s.kind.clone();
    let numbers = Column { values, big: Vec::new() };
    let Shaped::Scene(mut s) = grid(row, s, numbers, done, (m, n), Color::Class)? else { return Ok(Shaped::No) };
    s.kind = kind;
    if let Some(c) = s.cells.as_mut() {
        c.numbers = false;
        c.texts = Vec::new();
        if c.raster.kind == RasterKind::Class {
            c.raster.labels = c.raster.labels.iter().map(|l| if l == "1" { inside.into() } else { "入らない".into() }).collect();
        }
        if !left.is_empty() {
            // 見出しは要素の値。番号でない見出しなので、カーソルの番号は出さない
            c.index = None;
            s.labels.clear();
            heads(&mut s, m, n, first_index(row), row.settings.on("up", false), |k| left[k].clone(), |k| right[k].clone());
        }
    }
    Ok(Shaped::Scene(s))
}

// ---------------------------------------------------------------------------
// 整数の点の条件
// ---------------------------------------------------------------------------

/// 原子 1 つの調べ方
struct Atom {
    op: Op,
    sides: [Program; 2],
    exact: Option<Sides>,
}

enum Sides {
    /// 左辺と右辺を整数・分数で比べる
    Compare(Node, Node),
    /// 値が整数か（$p \in \mathbb{Z}$ は $\sin \pi p = 0$ の形で届く）
    Whole(Node),
}

/// 整数の点での条件の真偽。整数・分数で計算できる式は正確に、ほかは f64 で比べる
struct Judge {
    quick: Option<finite::Exact>,
    atoms: Vec<Atom>,
    clauses: Vec<Vec<usize>>,
}

/// 1 点の答え
#[derive(Clone, Copy, Default)]
struct Found {
    inside: bool,
    /// f64 で「等しい」とした原子を使ったか
    near: bool,
}

impl Judge {
    fn new(row: &Row, cond: &Formula, vars: &[String]) -> Result<Judge, String> {
        // 使ったスライダーを数えてから、値を入れる
        let mut names = Vec::new();
        cond.collect_vars(&mut names);
        names.retain(|n| row.params.contains_key(n) && !vars.contains(n));
        crate::expand::note_params(&names);
        let open = crate::expand::expand_big(cond, row.params)?;
        let list = crate::logic::clauses(&open, vars, &crate::expand::set_def)?;
        let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
        let (mut atoms, mut clauses) = (Vec::new(), Vec::new());
        for clause in list {
            let mut of = Vec::new();
            for lit in clause {
                let l = crate::expand::expand(&lit.l, row.params)?;
                let r = crate::expand::expand(&lit.r, row.params)?;
                let sides = [row.compile(&l, &refs)?, row.compile(&r, &refs)?];
                let (l, r) = (fixed(row, &l, &refs), fixed(row, &r, &refs));
                let exact = match whole_of(&l, &r).filter(|_| lit.op == Op::Eq) {
                    Some(p) => Node::of(p, &refs).map(Sides::Whole),
                    None => Node::of(&l, &refs).zip(Node::of(&r, &refs)).map(|(a, b)| Sides::Compare(a, b)),
                };
                of.push(atoms.len());
                atoms.push(Atom { op: lit.op, sides, exact });
            }
            clauses.push(of);
        }
        let quick = names.is_empty().then(|| finite::Exact::new(cond, vars, row.params)).flatten();
        Ok(Judge { quick, atoms, clauses })
    }

    /// 点ごとの答え。`cols` は座標ごとの列（値は整数）
    fn cells(&self, cols: &[&[f64]]) -> Vec<Found> {
        let n = cols[0].len();
        let quick = self.quick.as_ref().map_or_else(|| vec![None; n], |e| e.cells(cols, n));
        if quick.iter().all(Option::is_some) {
            return quick.into_iter().map(|t| Found { inside: t == Some(crate::relation::judge::Tri::In), near: false }).collect();
        }
        let truths: Vec<Vec<Found>> = self.atoms.iter().map(|a| a.cells(cols)).collect();
        (0..n)
            .map(|k| {
                let hit = self.clauses.iter().find(|c| c.iter().all(|&a| truths[a][k].inside));
                Found { inside: hit.is_some(), near: hit.is_some_and(|c| c.iter().any(|&a| truths[a][k].near)) }
            })
            .collect()
    }
}

/// 原子が「p は整数」（$\sin(\pi p) = 0$）なら p
fn whole_of<'a>(l: &'a Expr, r: &Expr) -> Option<&'a Expr> {
    match (l, r) {
        (Expr::Call(Func::Sin, a), Expr::Num(z)) if *z == 0.0 => match a.as_slice() {
            [Expr::Bin(BinOp::Mul, pi, p)] if **pi == Expr::Const(Constant::Pi) => Some(p),
            _ => None,
        },
        _ => None,
    }
}

impl Atom {
    fn cells(&self, cols: &[&[f64]]) -> Vec<Found> {
        let n = cols[0].len();
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        self.sides[0].eval_batch_real(cols, &mut a);
        self.sides[1].eval_batch_real(cols, &mut b);
        let mut at = vec![Int::ZERO; cols.len()];
        let holds = |o: std::cmp::Ordering| match self.op {
            Op::Lt => o.is_lt(),
            Op::Le => o.is_le(),
            Op::Eq => o.is_eq(),
            Op::Ne => o.is_ne(),
        };
        (0..n)
            .map(|k| {
                if let Some(e) = &self.exact {
                    for (v, c) in at.iter_mut().zip(cols) {
                        *v = Int::from(c[k] as i64);
                    }
                    let sure = match e {
                        Sides::Compare(l, r) => l.eval(&at).zip(r.eval(&at)).map(|(l, r)| holds(l.cmp(&r))),
                        Sides::Whole(p) => p.eval(&at).map(|p| as_int(&p).is_some()),
                    };
                    if let Some(inside) = sure {
                        return Found { inside, near: false };
                    }
                }
                let (l, r) = (a[k], b[k]);
                if l.is_nan() || r.is_nan() {
                    return Found::default();
                }
                // 丸めの分の差は「等しい」とする
                let near = l == r || (l - r).abs() <= (1e-12 * (1.0 + l.abs() + r.abs())).min(0.25);
                Found { inside: holds(if near { std::cmp::Ordering::Equal } else { l.total_cmp(&r) }), near }
            })
            .collect()
    }
}

/// 条件のどこかに等式（合同・約数・素数の条件も等式の形で届く）があるか
fn has_equation(f: &Formula) -> bool {
    match f {
        Formula::Chain(c) => c.rels.contains(&Rel::Eq),
        // $\frac{x+y}{2} \in \mathbb{Z}$（合同と同じ）
        Formula::In(_, SetE::Numbers('ℤ' | 'ℕ')) => true,
        Formula::Not(a) => has_equation(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(has_equation),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => has_equation(a) || has_equation(b),
        Formula::Big { cond, body, .. } => has_equation(cond) || has_equation(body),
        _ => false,
    }
}

/// 変数の両側が不等式で挟まれているか（`1 ≤ x ≤ 5`）。全部の変数がそうなら、今までの道が描ける
fn bounded(v: &str, parts: &[Formula]) -> bool {
    parts.iter().any(|f| {
        let Formula::Chain(c) = f else { return false };
        c.exprs.windows(3).zip(c.rels.windows(2)).any(|(e, r)| {
            let same = matches!(r, [Rel::Lt | Rel::Le, Rel::Lt | Rel::Le] | [Rel::Gt | Rel::Ge, Rel::Gt | Rel::Ge]);
            same && matches!(&e[1], Expr::Var(n) if n == v) && !e[0].uses_var(v) && !e[2].uses_var(v)
        })
    })
}

/// 整数の点の集合（この機能が描くもの）
struct Lattice {
    vars: Vec<String>,
    /// 自然数（1 以上）の座標
    natural: Vec<bool>,
    cond: Formula,
}

/// 集合が「座標が全部 ℤ か ℕ で、等式の条件がある」なら、その読み。不等式だけのもの・範囲を全部書いたものは今までの道
fn lattice(set: &SetE) -> Option<Lattice> {
    let SetE::Builder { point, cond } = set else { return None };
    // 要素の名前が i の集合 {i ∣ i ∈ ℤ, i² < 5} も、ほかの名前と同じ
    let letters = crate::bound::imaginary_element(point, cond);
    let (point, cond) = letters.as_ref().map_or((point, &**cond), |(p, c)| (p, c));
    let single = |e: &Expr| if let Expr::Var(v) = e { Some(v.clone()) } else { None };
    let vars: Vec<String> = match point {
        Expr::Tuple(items) => items.iter().map(single).collect::<Option<_>>()?,
        e => vec![single(e)?],
    };
    if vars.len() > 3 || (1..vars.len()).any(|k| vars[..k].contains(&vars[k])) {
        return None;
    }
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let mut kinds: Vec<Option<char>> = vec![None; vars.len()];
    let mut rest = Vec::new();
    for f in parts {
        let mut mine = false;
        if let Formula::In(p, s) = &f {
            let ps: Vec<&Expr> = if let Expr::Tuple(v) = p { v.iter().collect() } else { vec![p] };
            let ss: Vec<&SetE> = if let SetE::Product(v) = s { v.iter().collect() } else { vec![s] };
            let found: Option<Vec<(usize, char)>> = (ps.len() == ss.len())
                .then(|| {
                    ps.iter()
                        .zip(&ss)
                        .map(|(p, s)| match (p, s) {
                            (Expr::Var(v), SetE::Numbers(c @ ('ℤ' | 'ℕ'))) => vars.iter().position(|n| n == v).map(|k| (k, *c)),
                            _ => None,
                        })
                        .collect()
                })
                .flatten();
            for (k, c) in found.into_iter().flatten() {
                mine = true;
                // 両方書いてあれば ℕ
                kinds[k] = Some(if kinds[k] == Some('ℕ') { 'ℕ' } else { c });
            }
        }
        if !mine {
            rest.push(f);
        }
    }
    let natural = kinds.into_iter().map(|k| k.map(|c| c == 'ℕ')).collect::<Option<Vec<bool>>>()?;
    // 数直線の上の集合（{n ∈ ℤ | n > 3}）は、要素がどの文字でも、点と区間として解く道（line_set.rs）が描く
    if vars.len() == 1 || !rest.iter().any(has_equation) || vars.iter().all(|v| bounded(v, &rest)) {
        return None;
    }
    Some(Lattice { vars, natural, cond: Formula::And(rest) })
}

/// 等式・合同などの条件のある、整数の点の集合の行。番号つきの集合の定義の行（`C_(n)=⦃x∣…⦄`）の、中身の確かめも
pub fn lattice_row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if let Some(set) = indexed_set(text) {
        if !row.params.contains_key(&set.name) {
            level_set(&set, 1).and_then(|f| Level::new(row, &f))?;
            let mut s = Scene::new("番号つきの集合");
            s.note(format!("ほかの行に table({}, 段の数) と書くと、番号ごとの段に積んで描きます", set.name));
            s.actions.extend(super::families::buttons(row));
            return Ok(Shaped::Scene(s));
        }
    }
    // `S = ⦃…⦄`・`⦃…⦄`・名前だけの `S`
    let (name, set) = if text.contains(['ℤ', 'ℕ']) {
        let Some(open) = text.find('⦃') else { return Ok(Shaped::No) };
        let head = text[..open].trim();
        let name = match head.strip_suffix('=').map(str::trim) {
            Some(n) if plain_name(n).is_some() => Some(crate::expand::set_def_name(n)),
            None if head.is_empty() => None,
            _ => return Ok(Shaped::No),
        };
        let Ok(set) = crate::parser::parse_set(&text[open..], &crate::expand::names()) else { return Ok(Shaped::No) };
        (name, set)
    } else {
        match plain_name(text).filter(|n| crate::expand::is_set_name(n)).and_then(|n| opened(&n)) {
            Some(set) => (None, set),
            None => return Ok(Shaped::No),
        }
    };
    let Some(l) = lattice(&set) else { return Ok(Shaped::No) };
    if name.as_ref().is_some_and(|n| !crate::expand::is_set_name(n)) {
        return Ok(Shaped::No);
    }
    let judge = Judge::new(row, &l.cond, &l.vars)?;
    let s = if row.draw { lattice_points(row, &l, &judge)? } else { Scene::new("整数の点") };
    if let Some(name) = name {
        crate::expand::mark_def_line(&name, Some(s.kind.clone()));
    }
    Ok(Shaped::Scene(s))
}

/// 調べた所までの状態
#[derive(Clone, Default)]
struct Rings {
    /// 次に調べる輪（中心からの、縦横の差の大きいほう）
    next: i64,
    checked: usize,
    points: Vec<f64>,
    near: usize,
}

/// 表示範囲の中の整数の点を、真ん中から四角い輪の順に全部調べる
fn lattice_points(row: &Row, l: &Lattice, judge: &Judge) -> Result<Scene, String> {
    let dim = l.vars.len();
    let rows = row.space.view_rows();
    let straight = rows.iter().enumerate().all(|(a, (c, k))| *c == 0.0 && k.iter().enumerate().all(|(b, v)| *v == f64::from(u8::from(a == b))));
    // 点の座標の範囲: 軸がそのままなら表示範囲、回していれば表示範囲の角までの半径
    let reach = (0..3).map(|a| row.view[2 * a].abs().max(row.view[2 * a + 1].abs()).powi(2)).sum::<f64>().sqrt() + row.space.center.iter().map(|c| c.abs()).sum::<f64>() * 2.0;
    let ranges: Vec<(i64, i64)> = (0..dim)
        .map(|a| {
            // 2D 表示の空間の点は、切り口の平面の上だけ
            let (lo, hi) = match (straight, a) {
                (true, 2) if row.flat => (row.space.flat_pos, row.space.flat_pos),
                (true, _) => (row.view[2 * a], row.view[2 * a + 1]),
                _ => (-reach, reach),
            };
            let lo = if l.natural[a] { lo.max(1.0) } else { lo };
            (lo.ceil().max(-9e15) as i64, hi.floor().min(9e15) as i64)
        })
        .collect();
    let empty = ranges.iter().any(|(a, b)| a > b);
    let middle: Vec<i64> = ranges.iter().map(|(a, b)| a + (b - a) / 2).collect();
    let last = ranges.iter().zip(&middle).map(|((a, b), m)| (m - a).max(b - m)).max().unwrap_or(0);
    let visible = |p: &P3| (0..if row.flat { 2 } else { 3 }).all(|a| (row.view[2 * a]..=row.view[2 * a + 1]).contains(&p[a]));
    let (found, done) = run(&row.key("lattice"), Rings::default, |s| {
        if empty {
            return Ok(true);
        }
        let mut cols: Vec<Vec<f64>> = vec![Vec::new(); dim];
        while s.next <= last && cols[0].len() < CHUNK {
            ring(&ranges, &middle, s.next, &mut Vec::new(), false, &mut cols);
            s.next += 1;
        }
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        if !cols[0].is_empty() {
            for (k, f) in judge.cells(&refs).into_iter().enumerate() {
                if f.inside {
                    let p = row.place(&cols.iter().map(|c| c[k]).collect::<Vec<_>>());
                    if straight || visible(&p) {
                        s.points.extend(p);
                        s.near += usize::from(f.near);
                    }
                }
            }
        }
        s.checked += cols[0].len();
        Ok(s.next > last)
    })?;
    let n = found.points.len() / 3;
    let mut s = Scene::new(format!("整数の点 {n} 個。表示範囲の格子の点 {} 個を調べた{}", found.checked, if done { "" } else { "所まで" }));
    if !done {
        note_unfinished(&format!("表示範囲の真ん中から {} マスまで", found.next - 1));
    }
    if row.flat && dim == 3 {
        s.note(format!("2D 表示では z = {} の点だけ", number_text(row.space.flat_pos)));
    }
    if n == 0 && done {
        s.note("表示範囲には、条件に合う整数の点がありません");
    }
    if found.near > 0 {
        s.note(format!("{} 個は小数の計算で「等しい」とした点（差が 10⁻¹² ほどまで）", found.near));
    }
    s.point(Layer { points: found.points, ..Layer::new(Role::Main, &[]) });
    Ok(s)
}

/// 真ん中からの差の最大がちょうど r の点を、範囲の中だけ並べる（`at` は初めの座標、`touch` はそこにもう差が r の座標があるか）
fn ring(ranges: &[(i64, i64)], middle: &[i64], r: i64, at: &mut Vec<i64>, touch: bool, out: &mut [Vec<f64>]) {
    let d = at.len();
    let (lo, hi) = (ranges[d].0.max(middle[d] - r), ranges[d].1.min(middle[d] + r));
    let end = d + 1 == ranges.len();
    let mut visit = |v: i64| {
        at.push(v);
        if end {
            for (o, a) in out.iter_mut().zip(at.iter()) {
                o.push(*a as f64);
            }
        } else {
            ring(ranges, middle, r, at, touch || (v - middle[d]).abs() == r, out);
        }
        at.pop();
    };
    if end && !touch {
        // 残りの座標が差 r の両端だけ
        for v in [middle[d] - r, middle[d] + r] {
            if (lo..=hi).contains(&v) && (r > 0 || v == lo) {
                visit(v);
            }
            if r == 0 {
                break;
            }
        }
    } else {
        (lo..=hi).for_each(&mut visit);
    }
}

// ---------------------------------------------------------------------------
// 番号つきの集合を段に積む
// ---------------------------------------------------------------------------

/// 番号つきの集合の定義 `C_(n)=⦃x∣…⦄`
struct IndexedSet {
    name: String,
    index: String,
    set: String,
}

/// 行が番号つきの集合の定義の形か（文字の並びだけで見る）。右辺は `⦃` で始まるか、∪・∩・∖ のある集合
/// （`C_(n)=[0,1/n]` は今までどおり数の組の列）
fn indexed_set(line: &str) -> Option<IndexedSet> {
    let (left, right) = line.split_once('=')?;
    let (left, right) = (left.trim(), right.trim());
    let (base, index) = left.strip_suffix(')')?.rsplit_once("_(")?;
    // 新しく打った行の、集合の印の括弧 ([0,1/n])（文書 26 の SN16）
    let right = super::families::unmarked(right).unwrap_or(right);
    let marked = !left.is_empty() && right.len() != line.split_once('=')?.1.trim().len();
    // [0,1/n)・(0,1/n] は、数の組として読めない区間
    let half = {
        let chars: Vec<char> = right.chars().collect();
        let mixed = matches!((chars.first(), chars.last()), (Some('['), Some(')')) | (Some('('), Some(']')));
        mixed && super::matching(&chars, 0) == Some(chars.len() - 1)
    };
    if !(right.starts_with('⦃') || right.contains(['∪', '∩', '∖']) || half || marked) || right.contains("⦄=") {
        return None;
    }
    // a_n = λ([0,1/n]∪[2,3]) は数の列
    if super::measure::value_row(right) {
        return None;
    }
    let letter = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphabetic());
    let name = unwritten(base);
    (letter(index.trim()) && !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).then(|| IndexedSet { name, index: index.trim().into(), set: right.into() })
}

/// 番号つきの集合の定義の行の、番号の文字と右辺の文
pub(super) fn numbered_set(line: &str) -> Option<(String, String)> {
    indexed_set(line).map(|s| (s.index, s.set))
}

/// 番号つきの集合の定義 `C_n = {x | …}` を引き受けるか
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    let set = indexed_set(line)?;
    (!known.params.contains_key(&set.name)).then(|| Claim::new("番号つきの集合", line, &[&set.name]))
}

/// k 番目の集合に x が入る条件
fn level_set(set: &IndexedSet, k: i64) -> Result<Formula, String> {
    let s = crate::parser::parse_set(&set.set, &crate::expand::names()).map_err(|e| format!("番号つきの集合の右辺が読めません: {e}"))?;
    if !matches!(crate::logic::arity(&s, &crate::expand::set_def), Ok(0 | 1)) {
        let n = &set.name;
        return Err(format!("番号つきの集合に使えるのは、数の集合 {{x | …}} だけです（平面の集合は、{n} = {{(x, y) | … }} の番号をスライダーにしてください）"));
    }
    // 番号を先に入れる（点の文字が x と重ならないように）
    let numbered = crate::logic::substitute(&Formula::Set(s), &|v: &str| (v == set.index).then(|| Expr::Num(k as f64)));
    let Formula::Set(s) = numbered else { return Err("内部エラー: 番号つきの集合の形".into()) };
    crate::logic::member(&Expr::Var("x".into()), &s, &crate::expand::set_def)
}

/// 数列 `C_(n)=[a, b]`（角括弧の 2 つの数）か
fn interval_sequence(row: &Row, name: &str) -> bool {
    crate::expand::current_defs().seq(name).is_some() && (0..=3).any(|k| interval_ends(row, name, k).is_ok_and(|e| e.is_some()))
}

fn interval_ends(row: &Row, name: &str, k: i64) -> Result<Option<[f64; 2]>, String> {
    let defs = crate::expand::current_defs();
    let term = Expr::Index { name: name.into(), index: Box::new(Expr::Num(k as f64)) };
    let Val::S(Expr::List(items, ..)) = Expander::new(&defs, row.params).val(&term)? else { return Ok(None) };
    let v = crate::expand::numbers(&items, row.params);
    Ok(v.and_then(|v| <[f64; 2]>::try_from(v).ok()))
}

fn level_interval(row: &Row, name: &str, k: i64) -> Result<Formula, String> {
    let [a, b] = interval_ends(row, name, k)?.ok_or_else(|| format!("{name} の {k} 番目が、区間 [a, b] になりません"))?;
    let x = || Expr::Var("x".into());
    let set = SetE::Interval { lo: Expr::Num(a), hi: Expr::Num(b), lo_open: false, hi_open: false };
    crate::logic::member(&x(), &set, &crate::expand::set_def)
}

/// 段 1 つの条件（変数 x）。原子は 左 − 右 の符号で調べる
struct Level {
    atoms: Vec<(Op, Program)>,
    clauses: Vec<Vec<usize>>,
}

/// 段 1 つの形: 区間の並びと、離れた点
#[derive(Clone, Default)]
struct Bands {
    spans: Vec<[f64; 2]>,
    dots: Vec<f64>,
    /// 画面より細かくて分けきれなかった所があったか
    fine: bool,
}

/// 境目を探す細かさ（表示範囲を 2 のこの数乗に分ける。画面の 1 画素の 1/30 ほど）
const DEPTH: u32 = 16;

impl Level {
    fn new(row: &Row, f: &Formula) -> Result<Level, String> {
        let mut names = Vec::new();
        f.collect_vars(&mut names);
        names.retain(|n| row.params.contains_key(n));
        crate::expand::note_params(&names);
        let f = crate::expand::expand_big(f, row.params)?;
        let list = crate::logic::clauses(&f, &["x".into()], &crate::expand::set_def)?;
        let (mut atoms, mut clauses) = (Vec::new(), Vec::new());
        for c in list {
            let mut of = Vec::new();
            for lit in c {
                let d = Expr::Bin(BinOp::Sub, Box::new(crate::expand::expand(&lit.l, row.params)?), Box::new(crate::expand::expand(&lit.r, row.params)?));
                of.push(atoms.len());
                atoms.push((lit.op, row.compile(&d, &["x"])?));
            }
            clauses.push(of);
        }
        Ok(Level { atoms, clauses })
    }

    /// 原子ごとの値から、入るか
    fn inside(&self, sign: impl Fn(usize) -> f64) -> bool {
        self.clauses.iter().any(|c| {
            c.iter().all(|&a| {
                let v = sign(a);
                match self.atoms[a].0 {
                    Op::Lt => v < 0.0,
                    Op::Le => v <= 0.0,
                    Op::Eq => v == 0.0,
                    Op::Ne => v != 0.0 && !v.is_nan(),
                }
            })
        })
    }

    /// 範囲 [lo, hi] の中の形
    fn bands(&self, lo: f64, hi: f64) -> Bands {
        let mut out = Bands::default();
        // 範囲の端の点も中と同じに調べるように、少し外まで見て、後で切る
        let (left, right, pad) = (lo, hi, (hi - lo) * 1e-6);
        let (lo, hi) = (lo - pad, hi + pad);
        // 原子ごとの符号の変わり目と、値がちょうど 0 の点
        let mut cuts: Vec<(f64, Option<usize>)> = vec![(lo, None), (hi, None)];
        for (a, (_, p)) in self.atoms.iter().enumerate() {
            roots(p, lo, hi, &mut |x, zero| cuts.push((neat(x), zero.then_some(a))), &mut out.fine);
        }
        cuts.sort_by(fieldnum::sorts::by_first);
        // 同じ所の変わり目をまとめる
        let eps = (hi - lo) * 1e-11;
        let mut places: Vec<(f64, Vec<usize>)> = Vec::new();
        for (x, a) in cuts {
            match places.last_mut() {
                Some(l) if x - l.0 <= eps => l.1.extend(a),
                _ => places.push((x, a.into_iter().collect())),
            }
        }
        let gaps: Vec<bool> = places
            .windows(2)
            .map(|w| {
                let m = 0.5 * (w[0].0 + w[1].0);
                self.inside(|a| value(&self.atoms[a].1, m))
            })
            .collect();
        for (k, inside) in gaps.iter().enumerate() {
            let (a, b) = (places[k].0.max(left), places[k + 1].0.min(right));
            if *inside && b - a > eps {
                match out.spans.last_mut() {
                    Some(l) if l[1] == a => l[1] = b,
                    _ => out.spans.push([a, b]),
                }
            }
        }
        // 両側が外の点（等式の条件）
        for (k, (x, zeros)) in places.iter().enumerate() {
            let beside = (k > 0 && gaps[k - 1]) || gaps.get(k) == Some(&true);
            let shown = (left - eps..=right + eps).contains(x);
            if shown && !beside && !zeros.is_empty() && self.inside(|a| if zeros.contains(&a) { 0.0 } else { value(&self.atoms[a].1, *x) }) {
                out.dots.push(*x);
            }
        }
        // 1 点だけ抜けた区間（x ≠ 1/n）は、絵ではつながって見える
        out
    }
}

fn value(p: &Program, x: f64) -> f64 {
    let mut out = [0.0];
    p.eval_batch_real(&[&[x]], &mut out);
    out[0]
}

/// 丸めの分だけずれた所（2.9999999999999996）を、短い小数（3）にする。`mod`・`floor` の跳びのすぐ手前の値を読まないように
fn neat(x: f64) -> f64 {
    let s = format!("{x:.11e}").parse().unwrap_or(x);
    if (s - x).abs() <= 1e-13 * (1.0 + x.abs()) { s } else { x }
}

/// 符号（値なしは 2）
fn sign(v: f64) -> i8 {
    if v.is_nan() { 2 } else if v > 0.0 { 1 } else if v < 0.0 { -1 } else { 0 }
}

/// 値の符号が変わる所を全部探す（`found(x, 値が 0 になる点か)`）。`fine` は、いちばん細かい区間の中で符号が何度も変わるときに立てる。
/// 区間演算の使える式は、符号が変わらないと分かる区間を飛ばしながら半分ずつに分ける（見落としが無い）。使えない式と、
/// 区間演算ではほとんど決まらない式（場合分けの和など）は、細かい格子でまとめて計算する
fn roots(p: &Program, lo: f64, hi: f64, found: &mut dyn FnMut(f64, bool), fine: &mut bool) {
    for x in [lo, hi] {
        if value(p, x) == 0.0 {
            found(x, true);
        }
    }
    let mut left = LEAVES;
    if p.supports_interval() && split(p, lo, hi, DEPTH, &mut left, found, fine) {
        return;
    }
    let n = 1usize << (DEPTH + 1);
    let xs: Vec<f64> = (0..=n).map(|k| lo + (hi - lo) * k as f64 / n as f64).collect();
    let mut vs = vec![0.0; n + 1];
    p.eval_batch_real(&[&xs], &mut vs);
    *fine |= changes(p, &xs, &vs, found) > n / 8;
    for k in 1..n {
        let size = |i: usize| vs[i].abs();
        if sign(vs[k - 1]) == sign(vs[k + 1]) && size(k) < size(k - 1) && size(k) <= size(k + 1) {
            touch(p, &xs[k - 1..=k + 1], &vs[k - 1..=k + 1], found);
        }
    }
}

/// 区間演算で調べる、いちばん細かい区間の数の目安（超えたら格子のほうが速い）
const LEAVES: usize = 2048;

/// [`roots`] の、区間演算で半分ずつに分ける道。いちばん細かい区間が `left` 個を超えたら、途中でやめて偽を返す
fn split(p: &Program, a: f64, b: f64, depth: u32, left: &mut usize, found: &mut dyn FnMut(f64, bool), fine: &mut bool) -> bool {
    let r = p.eval_interval_dec(&[Interval::new(a, b)]);
    // 空（どこでも値が無い）か、0 をまたがず全部で定義されている
    if r.lo > r.hi || ((r.lo > 0.0 || r.hi < 0.0) && r.dec >= crate::interval::Dec::Def) {
        return true;
    }
    // ずっと 0（等式の成り立つ区間）
    if r.hi - r.lo <= 1e-9 && r.dec >= crate::interval::Dec::Def && [a, 0.5 * (a + b), b].iter().all(|x| value(p, *x) == 0.0) {
        return true;
    }
    if depth > 0 {
        let m = 0.5 * (a + b);
        return split(p, a, m, depth - 1, left, found, fine) && split(p, m, b, depth - 1, left, found, fine);
    }
    if *left == 0 {
        return false;
    }
    *left -= 1;
    const INNER: usize = 9;
    let xs: Vec<f64> = (0..INNER).map(|k| a + (b - a) * k as f64 / (INNER - 1) as f64).collect();
    let mut vs = vec![0.0; INNER];
    p.eval_batch_real(&[&xs], &mut vs);
    match changes(p, &xs, &vs, found) {
        0 => touch(p, &xs, &vs, found),
        n => *fine |= n > 2,
    }
    true
}

/// となり合う標本の符号が違う所を、二分法で狭める。違った数を返す
fn changes(p: &Program, xs: &[f64], vs: &[f64], found: &mut dyn FnMut(f64, bool)) -> usize {
    let mut count = 0;
    for (x, v) in xs.windows(2).zip(vs.windows(2)) {
        let (left, right) = (sign(v[0]), sign(v[1]));
        // 標本がちょうど 0 の点は、離れた点（等式）かもしれない
        if right == 0 {
            found(x[1], true);
        }
        if left == right {
            continue;
        }
        count += 1;
        let (mut l, mut r) = (x[0], x[1]);
        let zero = loop {
            let m = 0.5 * (l + r);
            if m <= l || m >= r {
                // 跳びでなく、値が 0 に近づいて通るなら根
                break value(p, l).abs().max(value(p, r).abs()) <= 1e-9 * (1.0 + v[0].abs().min(v[1].abs()));
            }
            match sign(value(p, m)) {
                s if s == left => l = m,
                s if s == right => r = m,
                s => {
                    (l, r) = (m, m);
                    break s == 0;
                }
            }
        };
        found(0.5 * (l + r), zero);
    }
    count
}

/// 符号の変わらない標本の間で、値が 0 に触れるだけの所: 跳びの所でだけ 0（mod(x, 3) = 0 は x = 3 で 3 から 0 へ跳ぶ）か、接する所（(x − 1)² = 0）
fn touch(p: &Program, xs: &[f64], vs: &[f64], found: &mut dyn FnMut(f64, bool)) {
    let last = xs.len() - 1;
    // 値の無い所・もう見つけた 0・ずっと同じ値
    if vs.iter().any(|v| v.is_nan() || *v == 0.0) || vs.iter().all(|v| *v == vs[0]) {
        return;
    }
    // 差のいちばん大きい所を二分法で
    let gap = |i: &usize| (vs[*i] - vs[i + 1]).abs();
    if let Some(j) = (0..last).max_by(|i, j| gap(i).total_cmp(&gap(j))) {
        let (mut l, mut r) = ((xs[j], vs[j]), (xs[j + 1], vs[j + 1]));
        loop {
            let m = 0.5 * (l.0 + r.0);
            if m <= l.0 || m >= r.0 {
                break;
            }
            let v = value(p, m);
            if (v - l.1).abs() > (v - r.1).abs() { r = (m, v) } else { l = (m, v) }
        }
        if let Some(x) = [neat(l.0), neat(r.0)].into_iter().find(|x| value(p, *x) == 0.0) {
            return found(x, true);
        }
    }
    let k = (0..=last).min_by(|i, j| vs[*i].abs().total_cmp(&vs[*j].abs())).unwrap_or(0);
    if k == 0 || k == last {
        return;
    }
    let (mut l, mut r) = (xs[k - 1], xs[k + 1]);
    for _ in 0..80 {
        let (m, n) = (l + (r - l) / 3.0, r - (r - l) / 3.0);
        if value(p, m).abs() < value(p, n).abs() { r = n } else { l = m }
    }
    let x = neat(0.5 * (l + r));
    if value(p, x).abs() <= 1e-12 * vs[0].abs().max(vs[last].abs()).min(1.0) {
        found(x, true);
    }
}

/// 段の帯の、縦の半分の幅
const HALF: f64 = 0.35;

impl Bands {
    /// 条件の成り立つ所（見えている範囲）
    fn read(row: &Row, f: &Formula) -> Result<Bands, String> {
        Ok(Level::new(row, f)?.bands(row.view[0], row.view[1]))
    }

    /// 区間の並びの、見えている所
    fn of(v: &[super::setmath::shape::Seg], lo: f64, hi: f64) -> Bands {
        let mut out = Bands::default();
        for s in v {
            if let Some(p) = s.as_point() {
                out.dots.extend(Some(p.v).filter(|x| (lo..=hi).contains(x)));
                continue;
            }
            let (a, b) = (s.lo.as_ref().map_or(lo, |e| e.0.v.max(lo)), s.hi.as_ref().map_or(hi, |e| e.0.v.min(hi)));
            if a < b {
                out.spans.push([a, b]);
            }
        }
        out
    }
}

fn stacked(row: &Row, mut s: Scene, n: usize, name: &str, start: i64, level: impl Fn(i64) -> Result<Bands, String>) -> Result<Shaped, String> {
    let (lo, hi) = (row.view[0], row.view[1]);
    let (levels, done) = run(&row.key("stack"), Vec::<Bands>::new, |v| {
        v.push(level(start + v.len() as i64)?);
        Ok(v.len() == n)
    })?;
    if !done {
        note_unfinished(&format!("{} 段まで", levels.len()));
    }
    let (mut fills, mut guides, mut dots) = (Vec::new(), Vec::new(), Vec::new());
    let (mut pieces, mut tags, mut ends) = (Vec::new(), Vec::new(), Vec::new());
    for (k, b) in levels.iter().enumerate() {
        let i = start + k as i64;
        let y = -(i as f64);
        let at = |x: f64, y: f64| row.place(&[x, y]);
        guides.extend([at(lo, y), at(hi, y), BREAK]);
        for [a, b] in &b.spans {
            pieces.push(fills.len() as u32);
            tags.push(format!("{name} の {i} 段目: {} から {}（長さ {}）", number_text(*a), number_text(*b), number_text(b - a)));
            let (d, u) = (y - HALF, y + HALF);
            fills.extend([at(*a, d), at(*b, d), at(*b, u), at(*a, d), at(*b, u), at(*a, u)]);
        }
        dots.extend(b.dots.iter().map(|x| at(*x, y)));
        ends.push([fills.len() as f64, dots.len() as f64]);
    }
    let bands: usize = levels.iter().map(|b| b.spans.len()).sum();
    s.kind = format!("番号つきの集合 {name} の {n} 段（帯 {bands} 本{}）", if dots.is_empty() { String::new() } else { format!("・点 {} 個", dots.len()) });
    s.note("上から番号の順。横の位置が x（表示範囲の中だけ）");
    if levels.iter().any(|b| b.fine) {
        s.note("画面の 1 画素より細かい所は、まとめて描いています（拡大すると見えます）");
    }
    s.line(Layer::new(Role::Faint, &guides));
    let mut layer = Layer::new(Role::Main, &fills);
    (layer.pieces, layer.tags) = (pieces, tags);
    let fill = s.fill(layer);
    let dot = s.point(Layer::new(Role::Main, &dots));
    s.labels.extend((0..levels.len()).step_by(levels.len().div_ceil(40).max(1)).map(|k| {
        let i = start + k as i64;
        Label { at: row.place(&[lo, -(i as f64)]), text: format!("{i}"), role: Role::Aux }
    }));
    if row.settings.text("play").is_some_and(|p| p != "none") {
        let stops = stops(levels.len(), 1);
        let shown = |c: usize| stops.iter().flat_map(|&t| [0.0, ends[t][c]]).collect::<Vec<f64>>();
        let tracks = vec![Track { target: Target::Fills(fill), part: Part::Shown, data: shown(0) }, Track { target: Target::Points(dot), part: Part::Shown, data: shown(1) }];
        s.frames = Some(frames_of(&stops, start, "n", tracks));
    }
    Ok(Shaped::Scene(s))
}
