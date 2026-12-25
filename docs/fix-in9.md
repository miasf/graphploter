あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 42（docs/plan-structures.md。集合・位相・代数の構造）の **ST9 無限の側**。段で決めた集合の無限の共通部分・$p$ 進の絶対値・可算個の直積・濃度・順序数・逆極限を、教科書の書き方のまま。有限の図で全体を表したことにしない（D6）。
触るのは core/src/ の新しいファイル（例: padic.rs・ordinals.rs・cardinals.rs）と、番号つきの集合の段（`C_{n+1}=` を読む所。`段を並べるだけでは決まりません` を grep）、README・キー・サンプル。
同時に動いているほかの担当: ed1 が文書 42 の ST1・ST10 の残り（写像の表・決めてある名前の 2 行目・短い作用素の書き方）、tp6 が文書 42 の ST6（有限の位相）、rg8 が ST8（環・有限体・加群。core/src/textbook/residue_sets.rs と新しいファイル）、qt7 が ST7（同値関係と商。core/src/textbook/quotients.rs・classes.rs・class_sums.rs・core/src/views/quotient/）、gr5 が ST5（部分群・剰余類・置換。permutations.rs と新しいファイル）。その受け持ちは変えない。latex.ts・core/src/textbook.rs・core/src/views/mod.rs・core/src/exact/mod.rs・viewNames.ts・samples/placement.ts は何人も触るので、自分の口をつなぐ数行だけ足し、前からある関数の並べ替え・整形をしない。本体（取り込みと公開の担当）は実装をしない。

# 始め方
`git fetch origin && git checkout -b claude/in9 origin/claude/in9`（この指示のファイルだけを足した枝。最後に docs/fix-in9.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に 文書 42 の全部（とくに D2・D6・D7）、core/src/textbook.rs の頭（書き直しの段）と endless.rs・index_sets.rs、docs の中で「漸化式で決めた集合の列」を扱う文書 26・34（docs/plan-roadmap.md の表から探す）、docs/ui-layout.md を読む。

# 進め方
1. 下の「下調べ」は、枝の始まりの版で試した結果。行の番号はずれることがあるので、名前で探す。答えの値は手計算で確かめ直してから使う。
2. 1 件ごとに、テストを先に書く。名前・数・向き・開閉を変えた例を入れ、真の例と同じ数だけ偽の例を入れる。文字列を 1 つずつ見分けて答えを返す直し方はしない。
3. 途中までの調べで「真」「偽」と言わない。
4. **スイッチを押した前後・スライダーを動かしている間に、ほかの物の位置が変わらない**こと（docs/ui-layout.md）。Chrome で前後の位置を測って比べる。
5. 図は、開いてすぐ何の図か分かり、つかんで・スライダーで・▶ で動かせるものに。文字や線の重なりが無いか、絵を撮って自分で見る。幅 390 の画面でも見る。
6. 1 件終わるごとにコミットし、2 件ごとに一度 push する。始めから落ちているテストは直さず、名前だけ報告に書く（サンプルを足したら `FRAMED_WRITE=1 npm test -- sampleMarks`、README の個数は `node --experimental-strip-types --no-warnings scripts/sample-counts.mjs --write`）。
7. core の組み立ては 1 つで 10 GB 使う。先に `cargo build --profile fasttest --lib` を終えてからテストを流す。2 つ同時に流さない。

# 下調べ（枝の始まりの版で流した結果）
| 行 | 今の答え |
|---|---|
| $C_0=[0,1]$、$C_{n+1}=\frac{C_n}3\cup(\frac23+\frac{C_n}3)$ の後の $\frac14\in\bigcap_{n=0}^{\infty}C_n$ | 4 秒かけて「決められません（$C_{13}$ までは入っています…）」。正しくは真 |
| 同じ段と $C=\bigcap_{n=0}^{\infty}C_n$ の後の $\frac14\in C$・$\frac12\in C$・$\frac1{\sqrt2}\in C$ | 「集合 C は定義されていません」（真・偽・偽のはず。$\frac1{\sqrt2}$ は 3 進の桁を厳密に出して確かめること） |
| 同じ $C$ の $\mu(C)$・$C^{\circ}=\varnothing$・$C+C=[0,2]$ | 「この式の中ではまだ使えません」・「集合 C の定義がありません」 |
| $U_n=(-\frac1n,\frac1n)$ の後の $\bigcap_{n=1}^{\infty}U_n=\{0\}$ | 読めない（右の $\{0\}$ が小数部分になる）。$=\varnothing$ の行（$U_n=(0,\frac1n)$・$[n,\infty)$）は真で正しい |
| $\forall N\in\mathbb N,\ \bigcap_{n=1}^{N}U_n\ne\varnothing$ | 「添字 n の範囲を…書いてください」 |
| $\lvert12\rvert_2$・$\lvert x+y\rvert_2\le\max(\lvert x\rvert_2,\lvert y\rvert_2)$・$d(x,y)=\lvert x-y\rvert_2$ | 入力の段で「添字は文字の後ろに付けてください」 |
| $v_2(12)$ | 「変数 'v2' は使えません」 |
| $\{0,1\}^{\mathbb N}$・$\mathbb R^{\mathbb N}$ だけの行 | 「数列の全部の集まり。図にはできません」（正しい） |
| $\prod_{n=1}^{\infty}\{0,1\}$・$\prod_{n=1}^{\infty}[0,1]$ | 「番号の範囲を数で、3 つまで」 |
| $\lvert\mathbb N\rvert=\lvert\mathbb Q\rvert$・$\lvert\mathbb N\rvert=\lvert\mathbb R\rvert$・$\aleph_0<2^{\aleph_0}$・$\lvert\{0,1\}^{\mathbb N}\rvert$ | どれも読めない（$\aleph_0$ は分割の端と読まれる） |
| $1+\omega=\omega$・$\omega+1\ne\omega$・$\omega\cdot2$ | 「変数 'omega' は使えません」 |
| $\varprojlim\mathbb Z/2^n\mathbb Z$ | 「\varprojlim はまだ使えません」 |

# 作るもの（この順に。1 件ごとにコミット）
1. **段で決めた集合の無限の共通部分**: 段の式が、縮める 1 次の写像の有限個の合併 $C_{n+1}=\bigcup_i f_i(C_n)$（係数は有理数）のとき、有理数の所属を**厳密に**決める（逆の写像でたどった点の集まりは分母が増えないので有限個 → くり返しに入れば真、全部外れれば偽。逆の像が 2 つ重なる場合も枝分かれで）。無理数は、外れた段が見つかれば偽、見つからなければ「決められません」。名前 $C$ を付けた行・じかに書いた $\bigcap$ の両方で。写像の数と縮める比を変えた例（$\frac14$ にする・3 つに分ける）でも
2. 同じ $C$ の長さ $\mu(C)$（段の長さの厳密な式の極限。区間が重ならないことを確かめてから）、内部が空であること（長さ 0 から）、完全・コンパクト（閉集合の共通部分）、$C+C=[0,2]$・$C-C=[-1,1]$（根拠のある場合だけ。無いときは「決められません」）
3. $\bigcap U_n=\{0\}$ のように、集合の式の相手の $\{\,\cdot\,\}$ は 1 要素の集合（D2。見分けを増やさず、今ある 1 か所を使う）。$\forall N$ の中の $\bigcap_{n=1}^{N}$・$\bigcup_{n=1}^{N}$（単調な族は端の 1 つに）。縮む閉区間の共通部分が空でないことと、閉でない・有界でない反例の対
4. **$p$ 進**: $\lvert x\rvert_p$・$v_p(x)$（$v_p(0)=\infty$、$\lvert0\rvert_p=0$。$p$ は素数の数か、素数の値のスライダー。素数でなければ断る）。値は厳密に。自分で書いた $\lvert x\rvert_p=p^{-v_p(x)}$ の行、$v_p(x)=\max\{k\mid p^k\mid x\}$ の定義と対に。積の形・強い三角不等式（$\forall x,y\in\mathbb Z$、$\mathbb Q$ でも。標準の事実として示すときは根拠を行に書く）・球 $\{x\in\mathbb Z\mid\lvert x-a\rvert_p\le p^{-k}\}$ = 剰余類・$\lim_{n\to\infty}\lvert p^n\rvert_p=0$・$\sum2^n=-1$（2 進の収束と、ふつうの発散を区別して書く）。下付きの $\lvert x\rvert_p$ は、ノルム $\lVert x\rVert_p$ とも、数の絶対値に添字を付けた打ちまちがいとも見分け、どう読んだかを行に出す。図: 整数を $p$ 分木に並べ、2 点の距離が「どの段まで同じ枝か」で決まるのが見えるもの（段はスライダー、点はつかめる）
5. **可算個の直積**: $\prod_{n=1}^{\infty}X_n$・$X^{\mathbb N}$。所属（式で決めた数列）、基本の開集合（有限個の番号だけ制限）、積の位相と箱の位相の違い（$\prod(-\frac1n,\frac1n)$ は箱では開・積では開でない。$x\mapsto(x,x,\dots)$ の連続性の違い）。図は選んだ 2・3 個の座標の影と明記し、残りの座標が自由か制限つきかを棒で並べる
6. **濃度**: $\lvert A\rvert=\lvert B\rvert$・$\le$・$<$・$\aleph_0$・$2^{\aleph_0}$・$\mathfrak c$。$\mathbb N,\mathbb Z,\mathbb Q$、その有限個の直積・無限の部分集合、$\mathbb R$・区間・$\mathcal P(\mathbb N)$・$\{0,1\}^{\mathbb N}$・$\mathbb R^{\mathbb N}$。根拠の全単射（番号の付け方）を 1 行で言い、$\mathbb N\to\mathbb Q$・$\mathbb N\to\mathbb Z^2$ の番号の道すじは図にする。$\aleph_1=2^{\aleph_0}$ は「この公理からは決まりません」。全単射があるという定義の文 $\exists f:\mathbb N\to\mathbb Q$ と対に
7. **順序数**: $\omega$ の和・積・べき・大小を、カントールの標準形で厳密に（$\varepsilon_0$ 未満）。$1+\omega=\omega$、$\omega+1\ne\omega$、$2\cdot\omega=\omega$、$\omega\cdot2=\omega+\omega$。**$\omega$ は角速度の文字としてよく使う**ので、$\omega$ の行・スライダーがあればその値。無いときも、$\sin\omega t$・$x,y$ を含む式・実数の関数に入った行は今のまま（「ω のスライダーを追加」も残す）で、順序数と読むのは整数と $\omega$ の和・積・べき・比較・$\sup$・$\{0,1,2,\dots\}$ との等式だけ。どう読んだかを行に出す。図: 点の列を並べた絵（$\omega+3$・$\omega\cdot2$・$\omega^2$）
8. **逆極限**: $\varprojlim\mathbb Z/p^n\mathbb Z$ の元を、つじつまの合う列 $(a_1,a_2,\dots)$ として。有限の段の木を図に（段の数を行に書く）。$\mathbb Z_p$ との関係を注に。$\mathbb Z_2$ を $\mathbb Z/2\mathbb Z$ の意味で書く本もあるので、名前だけの行はどちらかを聞く案内
9. サンプル 4 つまで（段で決めた集合の所属・$p$ 進の木・積の位相と箱の位相・順序数の並び）

# 気を付けること
- **指示書や計画の例の行だけを見分けて答えを返さない**。式・台・名前・数を変えた例を同じ数だけ試す
- 答えの照らし合わせは別の道で（手計算・定義どおりの行・数値）。左右のうち片方からもう片方を作って「真」と言わない
- 短い書き方を足したら、教科書の定義のまま書いた行でも同じ答えになる対のテストを置く。独自の名前を足すときも同じ
- 前に正しい答え・絵が出ていた行を変えない。サンプルの行と対の表のテストを流して見る。同じ字を前から使っている読みは、相手の種類・自分で決めた行があるかで見分ける
- 計算できないものは、何が足りないかを言って断る。ほかの意味で計算した値を黙って出さない
- 長押しの候補は 1 つのキーに 8 個まで。候補に置くのは入力の部品だけで、例の全文はサンプルに置く
- 値は 1 行 1 秒以内を目安に。間に合わない計算は、止めて「計算が大きすぎる」と言う
