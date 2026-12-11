// 平衡点の種類の文の行の高さを先に取る写し（文書 18 の区切りの決めごと 2。kindReserve.ts）のテスト。実行: npm test
import { LONGEST_KIND_TEXTS, kindGhosts, kindText } from './kindReserve.ts'

let failed = 0
function check(name: string, got: unknown, want: unknown) {
  const ok = JSON.stringify(got) === JSON.stringify(want)
  if (!ok) {
    failed++
    console.error(`✗ ${name}: ${JSON.stringify(got)}（期待 ${JSON.stringify(want)}）`)
  }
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

if (failed) {
  console.error(`kindReserve: ${failed} 個 失敗`)
  process.exit(1)
}
console.log('kindReserve: 全部通った')
