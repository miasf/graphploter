// 平衡点の種類の文の行の高さを先に取る写し（文書 18 の区切りの決めごと 2。kindReserve.ts）のテスト。実行: npm test
import { LONGEST_KIND_TEXTS, chainGhosts, conditionGhosts, edgeNoteGhost, edgeValueGhosts, kindGhosts, kindText, spaceGhosts, truthGhosts } from './kindReserve.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) {
    failed++
    console.error(`✗ ${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
  }
}

// 積分・級数・極限の等式（文書 41 の CG3）: 真でも偽でも同じ写しになり、下の行が動かない
{
  const cases = '（p > 1 のとき 1/(p − 1)、p ≤ 1 のとき +∞）'
  const yes = truthGhosts(`成り立つ（真）（どちらも +∞）（p = 0.75 のとき）${cases} · 1 ms`, ['p'])
  const no = truthGhosts(`成り立たない（偽）（左 0.5、右 +∞）（p = 3 のとき）${cases} · 1 ms`, ['p'])
  check('条件つきの答えの写し', yes, [`成り立たない（偽）（左 −1.234…、右 −1.234…）（p = −1.25 のとき）${cases} · 1 ms`])
  check('真と偽で同じ高さ', no, yes)
  check('スライダーの無い行は写しを置かない', truthGhosts('成り立つ（真）（どちらも +∞） · 1 ms', []), undefined)
}

// 性質を言葉で書いた行: 真でも偽でも同じ写しになり、下の行が動かない
for (const [name, yes, no] of [
  ['一次独立', '成り立つ（真）（a = 2 のとき）', '成り立たない（偽）（a = 1 のとき）。反例: c_1 = 1、c_2 = -1'],
  ['直線の平行', '成り立つ（真）（a = 2 のとき）', '成り立たない（偽）（a = 1 のとき）。反例: p = (0, 1)、q = (1, 3)、r = (0, -1)'],
  ['対角化可能', '成り立つ（真）（a = 2 のとき）（固有値がすべて実数で、固有ベクトルが一次独立に次数の数だけあります）', '成り立たない（偽）（a = 1 のとき）（固有空間の次元が、固有値の重複度より小さいものがあります）'],
]) {
  const tail = name === '直線の平行' ? '（定義 一方の 2 点の差だけ、もう一方の点をずらしても、もう一方の上にある で答えます） · 3 ms' : name === '一次独立' ? '（定義 ∀c_1, c_2 (c_1 p + c_2 q = 0 ⇒ c_1 = c_2 = 0) で答えます） · 3 ms' : '（定義 正則な行列 P で、P^(−1) A P が対角行列になるものがある で答えます） · 3 ms'
  const [a, b] = [yes, no].map((t) => truthGhosts(t + tail, ['a']))
  check(`${name}の写しは、真と偽で同じ`, a, b)
  check(`${name}の写しは、どちらの文よりも長い`, (a?.[0].length ?? 0) >= Math.max(yes.length, no.length) + tail.length, true)
}

// 計算エンジンの本当の文（core/src/linear_kind.rs のテストと、例 A の画面で出たもの）
const REAL = [
  '原点: 安定な渦状点（τ = −2、Δ = 5、固有値 −1 ± 2i）',
  '原点: 鞍点（τ = 0、Δ = −1、固有値 1, −1）',
  '原点: 鞍点（τ = −3.95、Δ = −2.85、固有値 0.623196, −4.573196）',
  '原点: 不安定な渦状点（τ = 1.35、Δ = 2.7、固有値 0.675 ± 1.498124i）',
  '原点: 安定な結節点（τ = −3、Δ = 1、固有値 −0.381966, −2.618034）',
  '原点: 渦心点（中心。τ = 0 の境目。τ = 0、Δ = 2.7、固有値 ±1.643168i）',
  '原点: 安定な退化した結節点（τ² = 4Δ の境目。τ = −2、Δ = 1、固有値 −1（重解））',
  '原点: 平衡点が原点を通る直線に並ぶ（Δ = 0 の境目。τ = 1.35、Δ = 0、固有値 1.35, 0）',
  '平衡点: すべての点（行列が 0）',
]
for (const k of REAL) {
  check(`文だけ: ${k}`, kindText(k), k)
  check(`前後に説明: ${k}`, kindText(`ベクトル場 · 36 本の矢印 · ${k} · 144 個の三角形 · 1 ms`), k)
  check(`後ろに説明が無い: ${k}`, kindText(`常微分方程式の解曲線（25 本） · ${k}`), k)
}
check('種類の文が無い', kindText('ベクトル場 · 36 本の矢印 · 144 個の三角形 · 1 ms'), undefined)
check('説明が無い', kindText(undefined), undefined)
// 「（25 本）」の閉じ括弧で切れない（「原点:」より前は取らない）
check('前の括弧', kindText('常微分方程式の解曲線（25 本）（25 本のうち 16 本を厳密解で描いています） · 原点: 鞍点（τ = 0、Δ = −1、固有値 1, −1） · 17,461 個の点 · 22 ms'), '原点: 鞍点（τ = 0、Δ = −1、固有値 1, −1）')

// 一番長い文は、本当の文のどれよりも短くない（全角を 2、ほかを 1 と数えた幅で）
const width = (s: string) => [...s].reduce((w, c) => w + (c.codePointAt(0)! >= 0x2e80 ? 2 : 1), 0)
const longest = Math.max(...LONGEST_KIND_TEXTS.map(width))
for (const k of REAL) check(`一番長い文以下: ${k}`, width(k) <= longest, true)

// 写し: 種類の文を一番長い文に替え、前後の説明はそのまま（点の数は 7 文字までのばす）
const info = 'ベクトル場 · 36 本の矢印 · 原点: 鞍点（τ = 0、Δ = −1、固有値 1, −1） · 144 個の三角形 · 1 ms'
const g = kindGhosts(info, false)!
check('写しの数', g.length, LONGEST_KIND_TEXTS.length)
check('写し', g[0], `ベクトル場 · 36 本の矢印 · ${LONGEST_KIND_TEXTS[0]} · 0000144 個の三角形 · 1 ms`)
check('写しは ms を変えない', g.every((s) => s.endsWith(' · 1 ms')), true)
check('大きい数はそのまま', kindGhosts('原点: 鞍点（τ = 0、Δ = −1、固有値 1, −1） · 12,345,678 個の点 · 3 ms', false)![0], `${LONGEST_KIND_TEXTS[0]} · 12,345,678 個の点 · 3 ms`)
check('種類の文が無い行は写しなし', kindGhosts('y = f(x) · 401 個の点 · 20 ms', false), undefined)
check('説明が無い', kindGhosts(undefined, true), undefined)
// 前に種類の文が出た式（1 次式でなくなった）は、ms の前に足した写しで高さを保つ
check('前に出た式', kindGhosts('ベクトル場 · 36 本の矢印 · 144 個の三角形 · 1 ms', true)![1], `ベクトル場 · 36 本の矢印 · 0000144 個の三角形 · ${LONGEST_KIND_TEXTS[1]} · 1 ms`)
check('前に出た式（ms なし）', kindGhosts('ベクトル場 · 36 本の矢印', true)![1], `ベクトル場 · 36 本の矢印 · ${LONGEST_KIND_TEXTS[1]}`)

// 真偽の行（文書 31 の LF8）: 本当の説明のどれよりも短くない。スライダーを使わない行・ほかの行には置かない
for (const t of ['成り立つ（真）（a = 1 のとき） · 8 ms', '成り立たない（偽）（a = 0 のとき）。反例: ε = 1 · 8 ms', '真か偽か、この方法では決められません（a = 0.5 のとき） · 8 ms', '調べた 16 個の値では成り立つ（すべてで成り立つかは決められません） · 8 ms']) {
  const ghost = truthGhosts(t, ['a'])
  check(`真偽の行の写し: ${t}`, [ghost?.length, ghost?.[0].endsWith(' · 8 ms'), width(ghost?.[0] ?? '') >= width(t) || t.startsWith('調べた')], [1, true, true])
  check(`スライダーを使わない: ${t}`, truthGhosts(t, []), undefined)
}
// 上限・極限の入った文は、値によって「決められません」と長い理由になるので、その高さも取る。真でも同じ写し
{
  const latex = '\\sup_{x\\in\\mathbb{R}}f(x)=a'
  const yes = truthGhosts('成り立つ（真）（a = 1 のとき） · 8 ms', ['a'], latex)
  const open = truthGhosts('真か偽か、最大・最小が、点を並べて探した近似の値なので決められません（a = 2 のとき） · 8 ms', ['a'], latex)
  check('近似のある文の写し', [yes?.length, JSON.stringify(yes) === JSON.stringify(open)], [2, true])
  check('理由の長さ', width(yes?.[1] ?? '') >= width('真か偽か、最大・最小が、点を並べて探した近似の値なので決められません（a = 2 のとき） · 8 ms'), true)
  check('値の付く所', yes?.[1].endsWith('決められません（a = −1.25 のとき） · 8 ms'), true)
  const inside = truthGhosts('見えている範囲では成り立つ（範囲の外は決められません） · 8 ms', ['a'], 'A\\subseteq B')
  check('包含の写し', inside?.length, 2)
}
// 行列を動く文: 真（文字の数）でも偽（行列の反例）でも、同じ高さの写し
const matrix = [
  '成り立つ（真）（n = 3 のとき）（成分の文字 18 個の式の計算で決まった） · 12 ms',
  '成り立たない（偽）（n = 2 のとき）。反例: A = [[1, 0], [0, 1]]、B = [[1, 0], [0, 0]] · 1 ms',
].map((t) => truthGhosts(t, ['n'])?.map((g) => g.replace(/ · .*$/, '')))
check('行列の文の写しは 2 つ', matrix.map((g) => g?.length), [2, 2])
check('真と偽で同じ', matrix[0], matrix[1])
// 空間の行（文書 37 の LN5）: 次元が変わっても、写しは同じ
const meets = ['U∩W = span{(1, 0, 1)}（1 次元、ℝ³ の中） · 6 ms', 'U∩W = span{(1, 0, 1), (0, 1, 1)}（2 次元、ℝ³ の中） · 6 ms', 'U∩W = {0}（0 次元、ℝ³ の中） · 6 ms'].map((t) => spaceGhosts(t, ['k'])?.[0])
check('空間の写し', meets[0], 'U∩W = span{(−1/2, −1/2, −1/2), (−1/2, −1/2, −1/2)}（2 次元、ℝ³ の中） · 6 ms')
check('次元 1 と 2', meets[1], meets[0])
check('次元 0', meets[2], meets[0])
check('空間でもスライダー無し', spaceGhosts('U = span{(1, 0)}（1 次元、ℝ² の中）', []), undefined)
check('空間でない', spaceGhosts('y = f(x) · 401 個の点 · 20 ms', ['k']), undefined)
check('ほかの行', truthGhosts('y = f(x) · 401 個の点 · 20 ms', ['a']), undefined)
check('説明が無い真偽の行', truthGhosts(undefined, ['a']), undefined)

// p(A) = O（文書 37 の LN4）: 真でも偽でも同じ写し
{
  const note = '（p に行列を入れました（定数項は単位行列の倍））'
  const yes = truthGhosts(`成り立つ（真）${note} · 4 ms`, ['a'])
  const no = truthGhosts(`成り立たない（偽）（(1, 2) 成分の差が 3）${note} · 4 ms`, ['a'])
  if (JSON.stringify(yes) !== JSON.stringify(no) || !yes?.[0].includes(note)) {
    failed++
    console.log('NG  p(A) = O の写し', yes, no)
  }
}
// 条件で決める写像の行（文書 36 の RG5）: 前に出た長い説明の高さを保つ。スライダーを使う行は、初めから長い例の高さ
const MANY = 'k は 1 つに決まりません（y が 2 つ以上ある x がある。x = 4 のとき y は −2、2） · 8 ms'
const ONE = 'k の定義: どの x にも、y がちょうど 1 つに決まる · 8 ms'
check('初めの説明', conditionGhosts(1, MANY, []), undefined)
check('短くなった説明', conditionGhosts(1, ONE, []), [MANY])
check('ほかの行', conditionGhosts(2, ONE, []), undefined)
check('スライダーを使う行', conditionGhosts(3, ONE, ['a'])?.length, 1)
check('グラフの行', conditionGhosts(5, '1 つに決まりません（候補の枝をすべて表示） · 2 ms', ['a']), undefined)
check('使うだけの行', conditionGhosts(4, '1 つに決まりません（k(4) の候補 2 個） · 8 ms', ['a']), undefined)

// 鎖の行（文書 39）: ひねる回数 k で「付いています ⇄ 付きません」が替わっても、同じ写し
{
  const row = (t: string) => `K の定義（鎖: 向きのついた 2 次元の片 2 個。∫ の下・∂ の後ろで使えます${t}） · 5 ms`
  const yes = chainGhosts(row('。貼った辺 2 本は、どれも逆向きに重なって打ち消し合います。貼って作った面に、向きが付いています'), ['k'])!
  const no = chainGhosts(row('。貼った辺をたどると、片の向きをどう選んでも打ち消し合わない辺が残るので、貼って作った面には向きが付きません（メビウスの帯など）'), ['k'])
  check('鎖の写しは、向きの答えに依らない', no, yes)
  check('貼った辺の無い k でも同じ', chainGhosts(row(''), ['k']), yes)
  check('鎖の写しは ms を残す', yes.every((t) => t.endsWith('） · 5 ms')), true)
  check('片が 1 個なら無し', chainGhosts(row('').replace('2 個', '1 個'), ['k']), undefined)
  check('スライダーの無い鎖は無し', chainGhosts(row(''), []), undefined)
  check('曲線の鎖は無し', chainGhosts(row('').replace('2 次元', '1 次元'), ['k']), undefined)
}

// 縁の上の積分の値の行（文書 39）: 2 つの円の重なりが、離れる・ちょうど重なる間も、寄与の並びの高さを保つ
{
  const share = (c: string, v: string) => `数の値（縁の片ごとの寄与: x² + y² = 1 → ${v}、(x − ${c})² + y² = 1 → ${v}（合計 ${v}））（向き: 座標の順 (x, y) が正） · 7 ms`
  const none = '数の値（集合に内部（面積のある所）が見つかりません。（値は 0）） · 96 ms'
  check('寄与の並びが出る前は、写しなし', edgeValueGhosts(901, 'A', none, ['c']), undefined)
  const wide = edgeValueGhosts(901, 'A', share('1/2', '1.560178…'), ['c'])!
  check('値と中心の数が変わっても同じ', edgeValueGhosts(901, 'A', share('0.1', 'π'), ['c']), wide)
  check('中身が無くなっても保つ', edgeValueGhosts(901, 'A', none, ['c']), wide)
  check('曲線の本数の文でも保つ', edgeValueGhosts(901, 'A', '数の値（境界は 1 本の曲線: 反時計回り（領域を左に見る向き）） · 119 ms', ['c']), wide)
  check('式を書き換えたら忘れる', edgeValueGhosts(901, 'B', none, ['c']), undefined)
  check('スライダーの無い行', edgeValueGhosts(902, 'A', share('1', 'π'), []), undefined)
  check('ふつうの値の行', edgeValueGhosts(902, 'A', '数の値 · 1 ms', ['c']), undefined)
  // 輪の内の縁がつぶれたとき（a = 0）と、同じ長さ
  const note = (a: string, v: string, gone = '') => `縁の片ごとの寄与: r = 2 → 2πi、r = ${a} → ${v}${gone}（合計 ${gone ? '2πi' : '0'}）。逆向きに 2 度通る辺 1 組は、打ち消し合います`
  check('つぶれた縁の断り書き', edgeNoteGhost(note('7/5', '−2πi')), edgeNoteGhost(note('0', '0', '（1 点に縮んだ縁）')))
  check('半径の √ の有る無し', edgeNoteGhost('縁の片ごとの寄与: r = 1 → π（合計 π）'), edgeNoteGhost('縁の片ごとの寄与: r = 20√39/117 → 20√39π/117（合計 20√39π/117）'))
}

if (failed > 0) throw new Error(`kindReserve: ${failed} 個が違う`)
console.log('kindReserve: 全部通った')
