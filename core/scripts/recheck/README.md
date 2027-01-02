# 値・解・式を答える行を、別の方法で確かめ直す

真偽でなく、**値・解・式**を答える行（積分・極限・級数・微分・方程式・行列・確率・整数・定数）を、計算エンジンの段を 1 つも呼ばずに計算し直し、食い違いを出す。
検算の側は mpmath と分数（`Fraction`）で、定義に近い計算だけをする: 積分は区切り方と方法の違う 2 通りの求積、級数は部分和と残りの見積り、極限は近づけた点の列、
微分は差分、方程式は代入と細かい格子での探し直し、行列は掛け直し、確率は確率の表の和と密度の積分、整数は書き出し、定数は 50 桁。

```sh
pip install mpmath sympy
cd core && cargo build --profile fasttest --example answer_probe

python3 scripts/recheck/made.py --small                 # 種類ごとに 12 行（4 個の CPU で 1 分ほど）。違う値・異常終了が 1 つでもあれば終了コード 1（時間切れは見せるだけ）
python3 scripts/recheck/made.py --seed 7 --n 200 --only 方程式,求積 --out 結果.tsv
python3 scripts/check_calculus.py --seed 7              # 微積分・微分方程式の行（前からある台本。5,400 行で 10 分ほど）

# サンプルと答えの表（tests/data）の行の値
(cd ../web && node --experimental-strip-types --no-warnings scripts/sample-rows.mjs /tmp/S.tsv --all)
node --experimental-strip-types --no-warnings scripts/rows/tables.mjs /tmp/T.tsv
python3 scripts/recheck/corpus.py /tmp/S.tsv /tmp/T.tsv --known --mine /tmp/mine.json --out /tmp/corpus.tsv
```

| ファイル | すること |
|---|---|
| `expr.py` | 計算エンジンの文を読んで数にする。読めない書き方は `Unread`、値を決められないときは `Unsure`（どちらも「検算できた」に数えない） |
| `corpus.py` | サンプルと表の行を、等号で左右に分けて流し、`expr.py` の値と比べる。文字の残る式は、文字に数を入れて比べる（不定積分は答えを微分） |
| `made.py` | 種を決めた乱数で、答えの分かる行を作って比べる。種類は `@family(…)` を 1 つ足せば増える |

- 厳密値・LaTeX・近似値のほかに、**画面に出る値**（`SCREEN=1`。`plot` の `values()`）も比べる。厳密値が正しくても、近似値や画面の値だけが違うことがある
- 結果の印: 合・違・止（時間切れ・止まった）・未（計算エンジンが答えない）・読（検算の側が読めない・決められない）・無（検算では値が無い）・答（値を出さない行）
- 「違」は、検算の側の間違いのこともある。手で確かめてから直す（$\left(\frac ap\right)$ はルジャンドルの記号、$n\ge10^{22}$ の桁落ち、狭い山の見落としなど）
- `corpus.py` が今のサンプルと表で「違」と出す 70 行のうち、63 行は手で見て検算の側の読み違い、7 行は本当の間違いの残り（上の行で $z$ が複素数と分かるのに $|z|^2$ を $z^2$ と答える。2027-01-02。読み違いは、上のほか、置換・行列を `pi` と名付けた行・微分方程式の解 `y(3)`・10 進の桁落ち）
- 間違いの見つかりやすい種類は、`遠い所`（番号 4,096 より先で変わる数列・大きな項の打ち消し）・`割る数`（f64 では 0 に見えない 0）・`求積`（標本の間に入る狭い帯）
