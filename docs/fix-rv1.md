あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
**たくさんの独立な乱数と、次元が文字 n の積分を、教科書の書き方のまま読む**（分布の行・web/src/lib/latex.ts の `\overset`・core/src/expand/many.rs）。
同時に動いているほかの担当（触らない）: 添字と範囲つきの族 $T_{ijk}=\cdots$（core/src/expand.rs の sequence_*）、影と断面（core/src/shadow.rs・section_*.rs・sweep.rs、web の Shadow*）、ベクトルを渡す関数と $(1,\ldots,1)$・$\mathbf 1_n$（core/src/ellipsis.rs・expand.rs の関数の適用）、集合の内包（core/src/discrete/・relation/）。

# 始め方
`git fetch origin && git checkout -b claude/rv1 origin/claude/rv1`（この指示のファイルだけを足した枝。最後に docs/fix-rv1.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従う。

# 直すもの（まず今の答えを自分で確かめてから。1 件ごとにコミット、2 件ごとに push）
| 行（; は別の行） | 今 | 正しくは |
|---|---|---|
| $X,Z\overset{\mathrm{iid}}{\sim}U(0,1)$（`\stackrel{iid}{\sim}`・`\overset{\text{i.i.d.}}{\sim}`・ただの $X,Z\sim U(0,1)$ も） | 「\overset はまだ使えません」 | 独立な 2 つの乱数の行 |
| $n=3$ ; $X_1,\ldots,X_n\overset{\mathrm{iid}}{\sim}U(0,1)$ ; $M=\max_{1\le i\le n}X_i$ ; $F(a)=P(M\le a)$（`\mathbb P` も） | 読めない | $F(a)=a^n$（標本でなく分布関数の積から）。$\min$ は $1-(1-a)^n$。$\sum_{i=1}^nX_i$・平均は今の道か標本で、近似なら近似と書く |
| $B\sim\mathrm{Bernoulli}(1/3)$ ; $B\perp(X,Z)$ | 「行列・ベクトルを書いてください」 | 独立の仮定の行。別々に引いた乱数なら「独立です」、作った式どうし（$X\perp X+Z$）なら成り立たないと言う。決められなければ断る |
| $Y=BX+(1-B)Z$ ; $D_n=P(\lfloor nX\rfloor=\lfloor nY\rfloor)$ | 乱数の行が無いと誤る | $\frac13+\frac23\cdot\frac1n$。標本の近似なら、標本の数と誤差を書く |
| $f(x)=\prod_{i=1}^n(1+x_i)$ ; $I_n=\int_{[0,1]^n}f(x)\,dx$ | 「積分する領域は…」 | $(3/2)^n$。1 変数ずつの積に分かれる式は分けて求める（n = 100 でも）。和 $\int_{[0,1]^n}\sum x_i^2\,dx=n/3$ も |
| $\int_{[0,1]^2}\prod_{i=1}^2(1+x_i)\,dx$ | 確かめる | $9/4$ |

# 守ること
- 1 件ごとにテストを先に。名前・式・n を変えた例と、当てはまらない例（独立でない・分かれない）を同じ数だけ入れる。文字列を 1 つずつ見分けて答えを返さない。
- 標本からの近似を、ちょうどの値と書かない。決められなければ、何が足りないかを書いて断る。n に上限は付けず、時間の守りだけにする。
- 今読めている分布の行・積分の行の答えは変えない。
- 新しい記法（`\overset{iid}{\sim}`）は、分布の候補（キーボード・入力の候補）からも入れられるようにする。
- 始めから落ちているテストは直さず、名前だけ報告に書く。core の組み立ては 1 つずつ（先に `cargo build --profile fasttest --lib`）。
- push してよいのは claude/rv1 だけ。マージしない。
- README を直す。最後のコミットの本文に、できたこと・テストの結果・残りを書く。
