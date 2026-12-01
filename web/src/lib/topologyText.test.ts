// topologyText.ts のテスト（文書 1 の U0）。実行: npm test
import { componentText, genus, topologyComponents, topologyText } from './topologyText.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

// [V, E, F, χ, 縁, 向き付け, 非多様体の辺, 箱で切れた]
const sphere = topologyComponents([100, 294, 196, 2, 0, 1, 0, 0])[0]
const torus = topologyComponents([100, 300, 200, 0, 0, 1, 0, 0])[0]
const double = topologyComponents([100, 302, 200, -2, 0, 1, 0, 0])[0]
const moebius = topologyComponents([60, 140, 80, 0, 1, 0, 0, 0])[0]
const klein = topologyComponents([100, 300, 200, 0, 0, 0, 0, 0])[0]
const cut = topologyComponents([50, 140, 91, 1, 1, 1, 0, 1])[0]

check('球の種数', genus(sphere), 0)
check('トーラスの種数', genus(torus), 1)
check('穴 2 つ', genus(double), 2)
check('クラインの壺のクロスキャップ', genus(klein), 2)
check('メビウスの帯', genus(moebius), 1)
check('球の文', componentText(sphere), 'χ = 2 · 穴 0 個 · 向き付け可能 · 縁 0 本')
check('トーラスの文', componentText(torus), 'χ = 0 · 穴 1 個 · 向き付け可能 · 縁 0 本')
check('負の χ', componentText(double), 'χ = −2 · 穴 2 個 · 向き付け可能 · 縁 0 本')
check('クラインの壺の文', componentText(klein), 'χ = 0 · 向き付け不可（クロスキャップ 2 個） · 縁 0 本')
check('箱で切れた', componentText(cut), 'χ = 1 · 穴 0 個 · 向き付け可能 · 縁 1 本（表示範囲の端で切れています。切れた所も縁に数えています）')
check(
  '非多様体',
  componentText({ ...torus, nonmanifold: 4 }),
  'χ = 0 · 向き付け可能 · 縁 0 本（3 枚以上の面が集まる辺が 4 本あるので、穴の数は出せません）',
)
check('空', topologyText([]), ['面がありません'])
check('2 つの部分', topologyText([sphere, sphere]), ['2 つの部分に分かれています', '部分 1: χ = 2 · 穴 0 個 · 向き付け可能 · 縁 0 本', '部分 2: χ = 2 · 穴 0 個 · 向き付け可能 · 縁 0 本'])
check('多すぎる部分', topologyText(Array(7).fill(sphere)).at(-1), 'ほか 2 個')
check('並びの長さが 8 の倍数でない所は捨てる', topologyComponents([1, 2, 3]).length, 0)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('topologyText.ts: すべて成功')
