//! 欠測 $\mathrm{NA}$。値の無い所を 0 や除外にせず、「欠測のため決まらない」と言うための記号。
//!
//! - `latex.ts` は `\mathrm{NA}`・`\text{NA}` を `{NA}` にする（`NA` と続けて打った文字は、今までどおり N·A）
//! - 式の中では、決まっていない文字と同じに運ぶ。0·NA・NA − NA・平均・合計は、どれも値にならない
//! - 組・リスト・場合分けの一部が欠測でも、ほかの成分・要素・選ばれた場合だけを使う計算は、そのまま値になる
//! - 値が要る所まで残れば「変数 'NA' は…使えません」の誤りになるので、行の入口で [`explained`] がわけの文に替える（スライダーは作らない）
//! - 表では、範囲の外（空欄）と区別して「NA」と書く（[`crate::views::index_rows`]）

use crate::functions::Func;
use crate::parser::Expr;

/// 欠測の記号の名前
pub(crate) const NAME: &str = "NA";
const WHY: &str = "欠測（NA）を使うので、値は決まりません";

/// 式そのものが欠測か
pub(crate) fn is(e: &Expr) -> bool {
    matches!(e, Expr::Var(v) if v == NAME)
}

/// 式のどこかに欠測があるか
pub(crate) fn inside(e: &Expr) -> bool {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    names.iter().any(|v| v == NAME)
}

/// 欠測のある場合分けのうち、条件（余裕の値 `number`）が全部決まるものを、選ばれた場合の式だけにした式
pub(crate) fn chosen(e: &Expr, number: &dyn Fn(&Expr) -> Option<f64>) -> Expr {
    e.rewrite(&|e| {
        let Expr::Call(Func::Piece, args) = e else { return None };
        if !inside(e) {
            return None;
        }
        let mut heads = vec![f64::NAN; args.len()];
        let mut at = 0;
        while at + 2 < args.len() {
            let (Expr::Num(count), Expr::Num(_)) = (&args[at], &args[at + 1]) else { return None };
            let value = at + 2 + *count as usize;
            for k in at..value.min(args.len()) {
                heads[k] = number(&args[k])?;
            }
            at = value + 1;
        }
        Some(crate::functions::piece_index(args.len(), |k| heads[k]).map_or(Expr::Num(f64::NAN), |k| chosen(&args[k], number)))
    })
}

/// 同じ記号で決めた行・スライダーがあれば、欠測ではなくその値
fn own() -> bool {
    crate::expand::is_defined(NAME) || crate::expand::sliders().contains_key(NAME)
}

/// 行の誤りが、欠測の記号に値が無いという誤りなら、わけの文に
pub(crate) fn explained(err: String) -> String {
    if err.starts_with(&format!("変数 '{NAME}' は")) && !own() { WHY.into() } else { err }
}

/// 欠測そのものを比べる・決める行 `{NA}=3`・`{NA}∈A`・`¬({NA}>0)` なら、そのわけ
pub(crate) fn row(source: &str) -> Option<String> {
    let rest = source.trim_start_matches(['(', '¬', ' ']).strip_prefix("{NA}")?;
    let compared = rest.trim_start().starts_with(['=', '<', '>', '≠', '∈', '∉', '!', '~', '≈']);
    (compared && !crate::expand::sliders().contains_key(NAME)).then(|| "NA は欠測の記号なので、値を決めたり比べたりできません".into())
}
