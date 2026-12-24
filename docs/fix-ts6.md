あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 33 の **TS6 独自の関数と、定義だけで書いた行の対の一覧** と、**TS7「定義を開く」**（短い名前の行を、押すと定義の行に書き替える）。対の表 `web/src/lib/views/definitionPairs.ts` を 1 つ作り、サンプル・README の表・TS7・テストの 4 つがそれを読む。
触るのは web/src/lib/views/definitionPairs.ts（新）・そのテスト・samples・`App.svelte` と式の下の欄のボタン・core/tests/textbook_input.rs。エンジンは、対の片方が誤った値を出すときだけ、小さく直す（core/src/judge・logic・claim・belongs.rs・views/evidence*・views/set_of_sets は、ほかの担当が直しているので変えない。そこが原因なら、対の表に「まだ」と書いて報告する）。

# 始め方
`git fetch origin && git checkout -b claude/ts6 origin/claude/ts6`（この指示のファイルだけを足した枝。最後に docs/fix-ts6.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に docs/plan-textbook-input.md（文書 33）の 0〜2 章と TS1〜TS7 の章、docs/plan-foundation.md（文書 31）の LF4・LF5 の章、docs/ui-layout.md、触る所のコードと、その頭の説明を読む。

# 進め方
1. 下の「下調べ」は、少し前の版で試した結果。行の番号はずれているので、名前で探す。答えの値は手計算で確かめ直してから使う。
2. 1 件ごとに、テストを先に書く。名前・数・向き・開閉を変えた例を入れ、真の例と同じ数だけ偽の例を入れる。文字列を 1 つずつ見分けて答えを返す直し方はしない。
3. 途中までの調べで「真」「偽」と言わない。
4. **スイッチを押した前後・スライダーを動かしている間に、ほかの物の位置が変わらない**こと（docs/ui-layout.md）。Chrome で前後の位置を測って比べる。
5. 図は、開いてすぐ何の図か分かり、つかんで・スライダーで・▶ で動かせるものに。文字や線の重なりが無いか、絵を撮って自分で見る。幅 390 の画面でも見る。
6. 1 件終わるごとにコミットし、3 件ごとに一度 push する。始めから落ちているテストは直さず、名前だけ報告に書く。

# 大事なこと
- **独自の名前と、本来の定義どおりに書いた行が、同じ答えになる**のが目的。片方しか動かない対は、隠さずに「まだ」と理由を表に書く
- 下の表の「まだ対を試していない命令」を、全部試して台帳に入れる（値・図のどちらで比べるか、何を条件にするかも）。文書 32 のブール代数の対は core/tests/data/boolean.tsv にあるので、写さずに、そこにあるとだけ書く
- TS7 で書き替えた後の行が読めて、答えが前と同じであることを、対の表の全部で自動で調べる。条件つき（列が 1 次独立など）の定義は、条件を添える
- 前の版で誤っていた、閉包の定義の集合（$\lvert s-p\rvert<r$ の形）と $\nabla f(p)$ の値は、直してあるはず。まず確かめ、対に入れる

# 下調べ
## 4. TS6: 独自の関数と定義の対

**触る所**: 新しい表 `web/src/lib/views/definitionPairs.ts`（名前・引数・短い行・定義の行・条件・比べ方）。これを TS6 のサンプル、README の表、TS7、テストの 4 つが読む。テストは `web/src/lib/definitionPairs.test.ts`（`views.test.ts` の WASM の読み込みを手本に、両方の値を比べる）と `core/tests/textbook_input.rs`（今ある 35 個の関数に足す）。サンプルは `samples/views/definitionPairs.ts`。

**対の台帳**: 2 つとも試して、同じ答えになったもの（手計算でも確かめた）

| 命令 | 定義の行 | 例の答え |
|---|---|---|
| $A^+b$ | $\operatorname{argmin}_{v\in\mathbb R^2}\lVert Av-b\rVert$ | $(\frac56,\frac32)$ |
| $\operatorname{pinv}(A)$ | $(A^{T}A)^{-1}A^{T}$ | どちらも行列。成分は比べていない。$A^{\mathsf T}$ は変換した文では読めなかった（`{sf_T}`） |
| $\operatorname{cond}(A)$ | $\max_{\lVert v\rVert=1}\lVert Av\rVert\big/\min_{\lVert v\rVert=1}\lVert Av\rVert$ | $\begin{pmatrix}2&1\\0&1\end{pmatrix}$ で $2.618034$ |
| $\sigma_{\min}(A)$ | $\min_{\lVert v\rVert=1}\lVert Av\rVert$ | 1 |
| $\operatorname{fit}(P,ax+b)$ | $\operatorname{argmin}_{(a,b)\in\mathbb R^2}\sum(aX_i+b-Y_i)^2$ | $a=\frac32$, $b=\frac56$（命令の側は $f(0)=\frac56$ を見た） |
| $\operatorname{interp}(P)$ | $\sum_iY_i\prod_{j\ne i}\frac{x-X_j}{X_i-X_j}$ | $f(0.5)=2.125$ |
| $\operatorname{std}(L)$ | $\sqrt{\frac1n\sum(L_i-\bar L)^2}$ | $\sqrt{5.25}=2.291288$ |
| $\operatorname{ecdf}(L,2)$ | $\frac14\sum\mathbf1_{(-\infty,2]}(L_i)$ | 0.5 |
| $\operatorname{mesh}(\Delta)$ | $\max_{1\le k\le2}(x_k-x_{k-1})$ | 0.7 |
| $\operatorname{stationary}(P)$ | $\lim_n(1,0)P^n$ | $(\frac56,\frac16)$ |
| $\operatorname{centroid}$・$\operatorname{mid}$ | $\frac{A+B+C}3$・$\frac{A+B}2$ | $(\frac43,1)$・$(2,0)$ |
| $\operatorname{foot}$・$\operatorname{reflect}$ | $A+\frac{(P-A)\cdot(B-A)}{(B-A)\cdot(B-A)}(B-A)$・$2F-P$ | $(1,0)$・$(1,-3)$ |
| $\operatorname{incenter}$ | 辺の長さを重みにした平均 | $(1,1)$ |
| $\operatorname{dist}(A,B)$ | $\lVert A-B\rVert$ | 4 |
| $\operatorname{totient}(12)$ | $\lvert\{k\in\{1,\dots,12\}\mid\gcd(k,12)=1\}\rvert$・条件つきの $\sum1$ | 4 |
| $\operatorname{modinv}(3,7)$ | $\min\{k\in\mathbb N\mid3k\bmod7=1\}$ | 5 |
| $\operatorname{stirling}(4,2)$ | $\frac1{2!}\sum_j(-1)^j\binom2j(2-j)^4$ | 7 |
| $\operatorname{area}$ | $\iint_D1\,dA$ | $\pi$ |
| $\operatorname{length}$ | $\int_0^1\lVert\gamma'\rVert dt$ | 1.478943 |
| $\operatorname{ub}(S)$・$S^\circ$・$\partial S$ | 量化で書いた集合 | 種類の文（開閉・長さ）が合う |

**合わない・片側しか動かないもの**

| 命令 | 定義の行 | 様子 |
|---|---|---|
| 閉包 $\overline S$ | $\forall r>0\,\exists s\in S\,\lvert s-p\rvert<r$ | **P0-1** |
| $\operatorname{descent}(f,p,h,n)$ | $p_{n+1}=p_n-h\nabla f(p_n)$ | **P0-2**。$g=\nabla f$ をはさめば合う |
| $\operatorname{cond}(A)$ | $\sup\lVert Av\rVert\cdot\sup\lVert A^{-1}v\rVert$ | 2 つの $\sup$ を括弧で囲めば 2 で合う。囲まないと「3 成分のベクトル」の誤り |
| $\operatorname{quantile}(L,\frac12)$ | $\min\{t\mid F(t)\ge\frac12\}$ | 書いた形は読めない。読めても、$[1,2,4,7]$ で命令は 3（間を取る）、定義は 2。**対にするなら、分位の決め方の違いを書く** |
| $\operatorname{circumcenter}$ | 3 点から等距離の点の集合 | 図は「像集合（近似）」。値の点にならない |
| $\operatorname{hull}(P)$ | $\{\sum t_ip_i\mid t_i\ge0,\sum t_i=1\}$ | 「近似」と付く |
| $\operatorname{bezier}(P)$ | $(1-t)^2A+2t(1-t)B+t^2C,\ 0\le t\le1$ | そのままの行は誤り。$P(t)=\dots$ と名前を付ければ点の値は出る（$P(0.5)=(1.25,1)$） |
| $\operatorname{tr}(A)$ | $\sum_iA_{ii}$ | 定義の側が読めない |

- TI10 の台帳（`plan-textbook-input.md`）の対（`gramschmidt`・`orbit`・`escape`・`bifurcation`・`fourier`・`epicycles`・`newton`）は、ここでは試していない。対のテストは `textbook_input.rs` にある（`orbits_and_series_of_matrices`・`escape_sets_by_definition`・`bifurcation_by_definition` など）
- **まだ対を試していない命令**: `spline`・`voronoi`（定義の側は領域として読めた）・`delaunay`・`act`・`frame`・`cells`・`spectrum`・`table`・`absorb`・`absorbtime`・`iqr`・`median`・`rotate`・`meet`・`divide`・`orthocenter`・`eig`・`rank`・`taylor`・`crit`・`cobweb`・`locus`・`envelope`・`converge`・`ifs`・`lsystem`・`apollonius`・`tiling`・`weierstrass`・`tube`・`lk`、双曲幾何の `hline` など。名前の全部は `parser.rs` 545〜640、`views/mod.rs` 105〜260（`VIEWS`・`CALLS`・`SIGNS`）、`viewNames.ts`
- `\operatorname{catalan}(5)` はカタラン**定数** × 5 = 4.5798 と読む（$C_5=42$ ではない）

**画面の案**: サンプル 1 つに 2 行（短い名前の行は青、定義の行は赤の点線）とつかめる点。どちらかを動かして重なることを見る。

**テストの例 10 個**: 上の表の上から、$A^+b$・`cond`・`fit`・`interp`・`std`・`mesh`・`stationary`・`foot`・`totient`・`length`。直した後に `closure`（$[0,1)$ の長さ 1）と `descent`（$(0.0461169,0.0115292)$）を足す。

**落とし穴**: 線の対は点の数が違う。値は決めた $x$ の所で比べる。小数の誤差は $10^{-9}$ の割合で。近似と注の付く側は、注も台帳に書く。

## 5. TS7: 「定義を開く」

**作り**: 画面だけで済む。エンジンの木から LaTeX を作る口は無く、利用者の書いた引数の LaTeX は画面が持っている。
- `definitionPairs.ts` の各項目に `open(args, taken) → { replace: string; rows: string[] } | null`。命令と引数を LaTeX から読み、足りない名前（$e_1$・$w$）は、使われていない名前を選ぶ（`App.svelte` 1447 の `taken` と同じ集め方）
- 引数を分ける部品は見当たらない。`complexEval.ts` 28 の `topLevelComma` を見本に、括弧の深さを見る関数を `definitionPairs.ts` に作る
- 書き換えは `App.svelte` 5901 `setLatex` と `schedule`、行を足すのは 1403〜1410 の `rows` の枝と同じ。`Act` は 1 つで「置き換え」と「足す」の両方はできないので、画面のコールバック `onOpenDefinition(item)` を新しく作る

**画面の案**: 指示の「⋯ のメニュー」は、式の行には無い（あるのは LaTeX・キーボード・⚙・▤・⧉・☆・×）。新しい印を並べると右の操作の幅が変わるので、式の下の説明の欄のボタンにする。

```
 式 4  A⁺b                              ⚙ ▤ ⧉ ☆ ×
       点 (5/6, 3/2)
       [定義を開く]      ← 押すと、式が argmin ‖Av−b‖ に変わり、同じ所・同じ幅で [元に戻す] に
```

- 「元に戻す」を同じ所に残す仕組みは、`item.zoomed` とその `back`（`ViewNotes.svelte` 25 行〜、`App.svelte` 1455）が手本。利用者が式を書き換えたら忘れる
- 押す時に入力欄からフォーカスを外さない（`onmousedown` の `preventDefault`。`ExpressionItem.svelte` 2903 と同じ）
- 式の行の高さは変わりうる（分数・和）。ボタンは式より下なので、式が高くなるとボタンが動く。1 回の押下の後なので `noteLayoutShift()` を呼ぶ
- 引数が 1 つでも読めない・条件（列が 1 次独立など）が確かめられない行には、ボタンを出さないのではなく、押した後の注に条件を書く

**テストの例 10 個**（押す前と後の行の LaTeX。その後の答えは 4 章の表）
1. `A^{+}b` → $\operatorname{argmin}_{v\in\mathbb R^2}\lVert Av-b\rVert$（$\mathbb R^2$ は $A$ の列の数から）
2. `cond(A)` → $\max/\min$ の分数
3. `mid(A,B)` → $\frac{A+B}2$
4. `mid((0,0),(4,2))` → $\frac{(0,0)+(4,2)}2$（引数の中のカンマで分けない）。答え $(2,1)$
5. `foot(P,A,B)` → 射影の式
6. `dist(A,B)` → $\lVert A-B\rVert$
7. `y=interp(P)`、`P` が点の並びの行 → $X$・$Y$ の 2 行を足して和の式
8. `fit(P,ax+b)` で $a$ がもうスライダー → 別の文字を使う
9. `totient(n)`、$n$ がスライダー → $\{1,\dots,n\}$ の個数の形
10. `2 mid(A,B)+C` → $2\frac{A+B}2+C$（式の一部だけを替え、括弧が要るときは付ける）

**落とし穴**: `y=interp(P)+1` のような部分の置き換え、名前の無い点の並び、同じ命令が 2 つある行（初めは 1 つ目だけ、と決める）。

push するのは claude/ts6 だけ。記録は 文書 33 の「TS6」「TS7」の行と、記録の節に書く。README の該当する節・サンプル・キーボードの入れ口も足す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、作ったもの・テストの数・残したものと理由・流していないものを短く報告してください。
