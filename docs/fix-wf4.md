あなたは Graphploter（Rust の計算エンジン core/ を wasm にし、Svelte の画面 web/ で描く数学のグラフソフト）の実装の担当です。

# 仕事
文書 39（docs/plan-differential-forms.md）の **WF4**。挿入・リー微分・計量・ホッジの星・余微分・ラプラスを、座標と計量を選んで計算する。
触るのは core/src/forms/metric.rs と core/src/forms/lie.rs（新）・core/src/forms/operate.rs の足りない所・web/src/lib/latex.ts の記号の読み・そのテスト・README・キー・サンプル。
同時に動いているほかの担当: wf3 が WF3（鎖と境界。core/src/forms/integral.rs と、範囲から写像を作る所）、wf6 が WF6（複素の形式。係数の実部・虚部と dz の読み）。別の計画では、ig1 が測度、dv1 が微分の種類（core/src/derivatives.rs）、lm1 が値の状態と近づけ方、dq1 がとびとびの計算、xa1 が外積代数（core/src/exterior.rs）、ln2・ln5 が行列と線型写像。その受け持ちは変えない。latex.ts と core/src/forms/read.rs は何人も触るので、変える所を小さくまとめ、前からある関数の並べ替え・整形をしない。

# 始め方
`git fetch origin && git checkout -b claude/wf4 origin/claude/wf4`（この指示のファイルだけを足した枝。最後に docs/fix-wf4.md を消してから終わる）
まず docs/cloud-notes.md を全部読み、「共通の決まり」に従ってください。次に docs/plan-differential-forms.md（文書 39）の全部（特に 2 章の D1〜D10 と 5.1 の記録）、docs/plan-exterior-algebra.md の D1、README のベクトル解析・座標系の節、core/src/coords.rs の頭（極座標などの計量）、core/src/claim/vectors.rs（ベクトルの等式の真偽）、docs/ui-layout.md、core/src/forms.rs と core/src/forms/ の頭の説明を読む。

# 進め方
1. 下の「下調べ」は、少し前の版で試した結果。行の番号はずれているので、名前で探す。答えの値は手計算で確かめ直してから使う。
2. 1 件ごとに、テストを先に書く。名前・数・向き・開閉を変えた例を入れ、真の例と同じ数だけ偽の例を入れる。文字列を 1 つずつ見分けて答えを返す直し方はしない。
3. 途中までの調べで「真」「偽」と言わない。
4. **スイッチを押した前後・スライダーを動かしている間に、ほかの物の位置が変わらない**こと（docs/ui-layout.md）。Chrome で前後の位置を測って比べる。
5. 図は、開いてすぐ何の図か分かり、つかんで・スライダーで・▶ で動かせるものに。文字や線の重なりが無いか、絵を撮って自分で見る。幅 390 の画面でも見る。
6. 1 件終わるごとにコミットし、3 件ごとに一度 push する。始めから落ちているテストは直さず、名前だけ報告に書く。

# 下調べ（今の版の様子。例は自分で選び直し、最初に自分でも流して確かめる）
1. 通っているもの（変えない）: $\iota_X\alpha$・$F^*\alpha$・$d$・$\wedge$・$\otimes$・点での値。$\nabla f$・$\operatorname{rot}$・$\operatorname{div}$・$\Delta$ と、そのベクトルの等式の真偽
2. $\star\alpha$・$*\alpha$・余微分 $\delta\alpha$ は「まだ計算できません」と断る。$X\lrcorner\alpha$・$i_X\alpha$ は読めない
3. $\mathcal L_X\omega=d(\iota_X\omega)+\iota_X(d\omega)$ は「決められない」。$\mathcal L$ は、右に形式が無ければラプラス変換
4. 計量の行 $g=dr\otimes dr+r^2\,d\theta\otimes d\theta$・$ds^2=dr^2+r^2d\theta^2$ は、形式の行としては読むが、計量として使えない
5. 引き戻しの相手が 0 次の関数だけの行 $F^*f$ は、まだ読めない
# 作るもの（この順に。1 件ごとにコミット）
1. $i_X\alpha$・$X\lrcorner\alpha$、関数の引き戻し $F^*f=f\circ F$
2. リー微分 $\mathcal L_X\alpha$・$\mathcal L_Xf$・$\mathcal L_XY=[X,Y]$（交換子の行 $[X,Y]$ も）。カルタンの式で計算し、テストでは流れで引き戻して時刻で微分した値と比べる。$\mathcal L_X(\alpha\wedge\beta)$ の積の規則・$\mathcal L_Xd=d\mathcal L_X$ が、記号のまま真になる
3. 計量（D7）: $g$ の行（行列でも、$dx\otimes dx$ の和でも、$ds^2=\dots$ でも）。無ければ標準の計量。極・円柱・球の座標の標準の計量は、座標の文字から。斜めの計量・符号が正でない計量（ミンコフスキー）。退化したら断る
4. $\star$（D6 の規約）・$\langle\alpha,\beta\rangle$・$\mathrm{vol}_g$・$X^\flat$・$\alpha^\sharp$。定義の式 $\alpha\wedge\star\beta=\langle\alpha,\beta\rangle\,\mathrm{vol}$ が、次元 2・3・4 と全部の次数で真になる。$\star\star=(-1)^{k(n-k)}$（符号が正でない計量では、もう 1 つ符号）
5. 余微分 $\delta$・$\Delta_H=d\delta+\delta d$。$\nabla f=(df)^\sharp$・$\operatorname{rot}X=(\star dX^\flat)^\sharp$・$\operatorname{div}X=\star d\star X^\flat$ が、今ある演算と同じ（極座標の $\Delta f=\frac1r\partial_r(r\,\partial_rf)+\frac1{r^2}\partial_\theta^2f$ も）
6. マクスウェルの方程式を形式で書いた行 $dF=0$・$d\star F=\star J$ と、成分で書いた式が同じ
7. サンプル 3 個（流れに沿って形式が動く・同じ関数の勾配が計量で変わる・星で矢印と面が入れ替わる）

# 気を付けること
- **指示書や計画の例の行だけを見分けて答えを返さない**。式・次元・座標の文字・名前を変えた例を同じ数だけ試す。真の例と同じ数だけ偽の例（符号を 1 つ変えたもの）を置く
- 答えの照らし合わせは別の道で（手計算・定義どおりの行・数値の積分）。左右のうち片方からもう片方を作って「真」と言わない。近い数だから「真」とも言わない
- $\wedge$・縮約・引き戻し・小行列式・星の符号の計算は、芯 `core/fieldnum` の `exterior` を呼ぶ。ほかの場所に符号の計算を書かない
- 短い書き方を足したら、教科書の定義のまま書いた行でも同じ答えになる対のテストを、演算ごとに置く（D10）
- 前に正しい答え・絵が出ていた行を変えない。サンプルの行と対の表のテストを流して見る。同じ字（$*$・$\delta$・$\partial$・$i$・$z$）を前から使っている読みは、相手の種類・自分で決めた行があるかで見分ける（D5）
- 計算できないものは、何が足りないかを言って断る。ほかの意味で計算した値を黙って出さない
- 計量の要らない演算では計量に触れない。計量・向き・符号の約束は、使ったときだけ行の下に書く
- $\delta$ はディラックのデルタ・クロネッカーのデルタ・変分にも使われる。右に形式があるときだけ余微分
- 値は 1 行 1 秒以内を目安に。間に合わない計算は、止めて「計算が大きすぎる」と言う
- 1 つのまとまりに 60 分より長くかかる見込みなら、分かったことと残りを記録に書いて次へ進む
- サンプルの題は、習い始めた人が押してみたくなる文に。説明のテキスト行（web/src/lib/samples/notes/）も。図は今ある部品で（新しい図は WF5）。キーは今ある微分形式の長押しへ（「f(x)」のタブの頁は 16 で上限。頁を増やさない。web/src/lib/keyboardCoverage.test.ts が見張る）

push するのは claude/wf4 だけ。記録は 文書 39 の表の自分の行を「済み」（残りがあればそれも）にし、「5. 記録」に節を足して、作ったもの・計画との違い・残したもの・確かめ方を書く。README の該当する節・サンプル・キーボードの入れ口も足す。core の全体のテスト・`npm run check`・`npm test` を最後に流し、結果を見るまで返事を終えず、最後に、作ったもの・テストの数・残したものと理由・流していないものを短く報告してください。
