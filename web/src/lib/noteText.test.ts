// メモの行の字の分け方と、サンプルの題からの説明。実行: npm test
import { isEmptyState } from './library.ts'
import { mathPieces, sampleNote, scriptPieces } from './noteText.ts'

function same(got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${JSON.stringify(got)} ≠ ${JSON.stringify(want)}`)
}

const shown = (s: string) => mathPieces(s).map((p) => (p.math ? `[${p.text}]` : p.text)).join('')
const scripts = (s: string) => scriptPieces(s).map((p) => (p.at === 'sub' ? `<${p.text}>` : p.at === 'sup' ? `«${p.text}»` : p.text)).join('')
same(scripts('ただの文'), 'ただの文')
same(scripts('T_{ijk} の定義'), 'T<ijk> の定義')
same(scripts('R^k_{lij} = ∂ᵢΓ^k_{jl}'), 'R«k»<lij> = ∂ᵢΓ«k»<jl>')
same(scripts('π_1 の定義（z = π_1(x, y)）'), 'π<1> の定義（z = π<1>(x, y)）')
// 数の指数・名前の中の _・閉じていない括弧は、そのまま
same(scripts('2^10 と a_max と x_{n'), '2^10 と a_max と x_{n')
same(shown('ただの文'), 'ただの文')
same(shown('$x^2$ は 0 以上'), '[x^2] は 0 以上')
same(shown('傾き $a$ と切片 $b$'), '傾き [a] と切片 [b]')
// 閉じていない $ は字のまま。改行も残す
same(shown('値段は 5$'), '値段は 5$')
same(shown('$a$ は 5$\n次の行'), '[a] は 5$\n次の行')
same(mathPieces(''), [])
same(shown('$$'), '')

same(sampleNote('円と直線 — 交わる点の数が 0・1・2 と変わる（a を ▶）'), '円と直線\n交わる点の数が 0・1・2 と変わる（a を ▶）')
same(sampleNote('三次曲線 y² = x²(x+c)（c の符号で、原点が交点か孤立点かが変わる）'), '三次曲線 y² = x²(x+c)\nc の符号で、原点が交点か孤立点かが変わる')
// 括弧の中の括弧は、外側の組で分ける。短い括弧・説明の無い題は、メモを作らない
same(sampleNote('円（中心は原点（0, 0）で、半径は a）'), '円\n中心は原点（0, 0）で、半径は a')
same(sampleNote('球面（3 変数）'), '')
same(sampleNote('放物線 y = x²'), '')
same(sampleNote('（全部が括弧に入っている題です。長くても）'), '')
// 文章だけのグラフも、空ではない（保存する）
const state = (note?: string) => ({ items: [{ latex: '', note }] }) as unknown as Parameters<typeof isEmptyState>[0]
same([isEmptyState(state()), isEmptyState(state('')), isEmptyState(state('予定'))], [true, true, false])
console.log('noteText: OK')
