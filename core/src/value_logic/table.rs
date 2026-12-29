//! ブール関数の真理値の表（文書 32 の BA3・BA4・BA8 が一緒に使う）。
//!
//! - 式の中の命令（`views::CALLS`）からは [`of`]、行の機能（`views::Row`）からは [`named`]
//! - **値が 0・1 でない組が 1 つでもあれば誤り**（$f(x,y)=x+y$ を、黙ってブール関数と読まない）
//! - 組の番号は、先頭の変数が最上位のビット（`fieldnum::cube` と同じ。$f(x,y,z)$ の番号 6 は $f(1,1,0)$）

use crate::eval::{Params, Program};
use crate::expand::{arg_name, Expander, Val};
use crate::parser::Expr;

/// 変数の数の上限。表は 2ⁿ 個なので、これより多いと覚えておけない
const LARGEST: usize = 24;
/// 1 度に計算する組の数
const CHUNK: usize = 1 << 12;

/// 真理値の表
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Table {
    /// 変数の名前（定義の左辺の引数の順。名前の無い関数なら x, y, z, w, …）
    pub vars: Vec<String>,
    /// 組の番号の順の値（2ⁿ 個）
    pub values: Vec<bool>,
}

impl Table {
    /// 変数の数
    pub fn n(&self) -> usize {
        self.vars.len()
    }
}

/// 関数の式 `f`（名前か、値が関数になる式）の表。命令の引数に使う
pub(crate) fn of(x: &mut Expander, f: &Expr) -> Result<Table, String> {
    let (name, vars, body) = body_of(x, f)?;
    tabulate(&name, vars, &body, x.params)
}

/// 関数の式 `f` の、画面に出す名前・変数・引数を `#0, #1, …` にした本体
pub(crate) fn body_of(x: &mut Expander, f: &Expr) -> Result<(String, Vec<String>, Expr), String> {
    let name = if let Expr::Var(n) = f { crate::expand::screen_name(n) } else { "この式".into() };
    let (arity, body) = match x.val(f)? {
        Val::Fn { arity, body } => (arity, body),
        Val::S(Expr::Var(v)) if matches!(f, Expr::Var(n) if *n == v) => return Err(format!("{name} は定義されていません（{name}(x, y) = x ∧ y のように、関数の行を足してください）")),
        // 値の演算の式 x∧y をそのまま渡したとき（文書 32 の BA4）
        Val::S(e) => match of_expression(&e, x.params) {
            Some((vars, body)) => return Ok((name, vars, body)),
            None => return Err(format!("{name} は関数ではありません。引数を書かずに、0・1 の関数の名前を入れてください")),
        },
    };
    let vars = match (f, x.defs.get(if let Expr::Var(n) = f { n } else { "" })) {
        (Expr::Var(_), Some(crate::expand::Def::Function { args, .. })) if args.len() == arity => args.clone(),
        _ => (0..arity).map(crate::equation::coord_name).collect(),
    };
    Ok((name, vars, body))
}

/// 値の演算を使う式 `x∧y` の変数（座標は x, y, z, … の順、ほかは出てきた順。スライダーは除く）と、変数を `#0, #1, …` にした本体
pub(crate) fn of_expression(e: &Expr, params: &Params) -> Option<(Vec<String>, Expr)> {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.retain(|v| !params.contains_key(v));
    if vars.is_empty() || !super::uses(e) {
        return None;
    }
    vars.sort_by_key(|v| crate::equation::coord_index(v).unwrap_or(usize::MAX));
    let body = e.substitute(&|v| vars.iter().position(|n| n == v).map(|k| Expr::Var(arg_name(k))));
    Some((vars, body))
}

/// 式の一覧で定義した関数 `name` の表。`views::Row` を受ける機能が使う
#[allow(dead_code)] // BA4・BA8 の絵が使う
pub(crate) fn named(name: &str, params: &Params) -> Result<Table, String> {
    let defs = crate::expand::current_defs();
    of(&mut Expander::new(&defs, params), &Expr::Var(name.into()))
}

/// 仮引数が `#0, #1, …` の本体を、全部の組で計算する
pub(crate) fn tabulate(name: &str, vars: Vec<String>, body: &Expr, params: &Params) -> Result<Table, String> {
    let values = scan(name, vars.len(), body, params, false)?.into_iter().flatten().collect();
    Ok(Table { vars, values })
}

/// 決めていない行（値の無い組。場合分けの、どの条件にも入らない所）を `None` にした表。0・1 でない値は、[`tabulate`] と同じ誤り
pub(crate) fn tabulate_open(name: &str, n: usize, body: &Expr, params: &Params) -> Result<Vec<Option<bool>>, String> {
    scan(name, n, body, params, true)
}

fn scan(name: &str, n: usize, body: &Expr, params: &Params, open: bool) -> Result<Vec<Option<bool>>, String> {
    if n > LARGEST {
        return Err(format!("{name} は {n} 変数です。0・1 の全部の組を調べられるのは {LARGEST} 変数までです"));
    }
    let args: Vec<String> = (0..n).map(arg_name).collect();
    let prog = Program::compile_with(body, &args.iter().map(String::as_str).collect::<Vec<_>>(), params)?;
    crate::expand::note_params(prog.used_params());
    let bit = |code: usize, k: usize| code >> (n - 1 - k) & 1;
    let mut values = Vec::with_capacity(1 << n);
    let mut out = vec![0.0; CHUNK];
    while values.len() < 1 << n {
        let from = values.len();
        let len = CHUNK.min((1 << n) - from);
        let cols: Vec<Vec<f64>> = (0..n).map(|k| (from..from + len).map(|c| bit(c, k) as f64).collect()).collect();
        prog.eval_batch_real(&cols.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out[..len]);
        for (i, v) in out[..len].iter().enumerate() {
            // 計算の丸め（三角関数など）だけは 0・1 とみなす
            let near = v.round();
            if (v - near).abs() <= 1e-12 && (near == 0.0 || near == 1.0) {
                values.push(Some(near == 1.0));
                continue;
            }
            if open && v.is_nan() {
                values.push(None);
                continue;
            }
            let at = (0..n).map(|k| bit(from + i, k).to_string()).collect::<Vec<_>>().join(", ");
            let got = if v.is_finite() { format!("は {}", crate::equation::format_number(*v)) } else { "には値がありません".into() };
            return Err(format!("{name} は 0・1 の関数ではありません（{name}({at}) {got}）。0 と 1 の組での値が、いつも 0 か 1 になる関数を入れてください"));
        }
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(rows: &str, name: &str, params: &Params) -> Result<Table, String> {
        let _defs = crate::expand::install(crate::expand::Defs::parse(rows, params));
        named(name, params)
    }

    fn bits(rows: &str) -> String {
        table(rows, "f", &Params::new()).unwrap().values.iter().map(|b| if *b { '1' } else { '0' }).collect()
    }

    #[test]
    fn values_in_order() {
        assert_eq!(bits("f(x,y,z)=(x∧¬y)∨z"), "01011101");
        assert_eq!(bits("f(p,q)=p⇒q"), "1101");
        assert_eq!(bits("f(x)=¬x"), "10");
        // 演算の記号の無い式でも、値が 0・1 なら
        assert_eq!(bits("f(x,y)=max(x,y)"), "0111");
        assert_eq!(bits("f(x,y)=mod(x+y,2)"), "0110");
        assert_eq!(bits("g(x,y)=x∧y\nf(x,y)=g(y,x)⊕x"), "0010");
        assert_eq!(table("f(b,a)=a∧b", "f", &Params::new()).unwrap().vars, ["b", "a"]);
        // 13 変数の偶奇（1 度に計算する数より多い）
        let names: Vec<String> = ["a", "b", "c", "d", "g", "h", "k", "l", "m", "p", "q", "s", "o"].map(String::from).to_vec();
        let parity = table(&format!("f({})={}", names.join(","), names.join("⊕")), "f", &Params::new()).unwrap();
        assert!(parity.n() == 13 && parity.values.iter().enumerate().all(|(c, v)| *v == (c.count_ones() % 2 == 1)));
    }

    #[test]
    fn other_values_are_errors() {
        for (rows, part) in [
            ("f(x,y)=x+y", "f(1, 1) は 2"),
            ("f(x,y)=x-y", "f(0, 1) は −1"),
            ("f(x,y)=x/y", "f(0, 0) には値がありません"),
            ("f(x,y)=(x+y)/2", "f(0, 1) は 0.5"),
            ("f=(1,2)", "関数ではありません"),
            ("g(x)=x", "f は定義されていません"),
        ] {
            let e = table(rows, "f", &Params::new()).unwrap_err();
            assert!(e.contains(part), "{rows}: {e}");
        }
    }

    #[test]
    fn slider_values() {
        let at = |a: f64| table("f(x,y)=(x∧a)∨y", "f", &Params::from([("a".into(), a.into())]));
        assert_eq!(at(1.0).unwrap().values, [false, true, true, true]);
        assert_eq!(at(0.0).unwrap().values, [false, true, false, true]);
        assert!(at(0.5).unwrap_err().contains("0・1 の関数ではありません"));
    }
}
