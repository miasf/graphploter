// linearKeys.ts の部品の出し入れと説明の文（文書 14 の LX3: 既定で出さない固有ベクトル・特異値の軸）のテスト。実行: npm test
import { LINEAR_GROUPS, LINEAR_OPTIONAL, ROLE, linearGroupShown, linearHiddenBits, linearInfoTexts, linearToggled, swapLinearInfo } from './linearKeys.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}

const eigen = 1 << ROLE.eigen
const singular = 1 << ROLE.singular
const mark = 1 << ROLE.mark // F の字（LX2。既定で出さない）
const grid = LINEAR_GROUPS[0].bits
// 3D の座標平面の格子（LX6・D8）も既定で出さない
const planes = 1 << ROLE.planes

// 既定: 固有ベクトルと特異値の軸・F の字（LX2）・3D の座標平面の格子（LX6）だけを出さない（D3）
check('既定で出さない', linearHiddenBits(undefined), eigen | singular | mark | planes)
check('既定で出さない（空）', linearHiddenBits({}), eigen | singular | mark | planes)
check('チェックの既定', [...LINEAR_GROUPS, ...LINEAR_OPTIONAL].map((g) => linearGroupShown(undefined, g.bits)), [true, true, true, true, false, false, false])

// 入れる・外す: 既定で出さない部品は show、既定で出す部品は hide
const on = linearToggled(undefined, eigen, true)
check('固有ベクトルを入れる', on, { show: eigen })
check('入れると出す', linearHiddenBits(on), singular | mark | planes)
check('格子を外す（固有ベクトルは入れたまま）', linearToggled(on, grid, false), { hide: grid, show: eigen })
check('格子を外したときの出さない役', linearHiddenBits(linearToggled(on, grid, false)), grid | singular | mark | planes)
check('固有ベクトルを外す', linearToggled({ show: eigen | singular }, eigen, false), { show: singular })
check('全部戻すと空', linearToggled({ show: eigen }, eigen, false), { hide: undefined, show: undefined })
check('チェックの状態', [linearGroupShown({ show: eigen }, eigen), linearGroupShown({ show: eigen }, singular)], [true, false])

// 説明の文: 種類・行列式と階数は いつも、固有値・特異値はチェックが入っているときだけ
const texts = ['対称（…）', 'det A = 3 · 階数 2（単射・全射）', '固有値 1: (1, −1) の向き ／ 固有値 3: (1, 1) の向き', '特異値 3, 1（単位円 → 半軸 3 と 1 の楕円）']
check('文 既定', linearInfoTexts(texts, undefined), texts.slice(0, 2))
check('文 固有ベクトル', linearInfoTexts(texts, { show: eigen }), texts.slice(0, 3))
check('文 特異値', linearInfoTexts(texts, { show: singular }), [texts[0], texts[1], texts[3]])
check('文 両方', linearInfoTexts(texts, { show: eigen | singular }), texts)
check('文 種類が空', linearInfoTexts(['', texts[1], texts[2], texts[3]], { show: eigen }), [texts[1], texts[2]])

// チェックを変えたとき、説明の中の文だけを入れ替える（計算し直さない）
const info = ['線形写像 x ↦ A x（2×2）', ...linearInfoTexts(texts, undefined), '3 ms'].join(' · ')
const withEigen = swapLinearInfo(info, texts, undefined, { show: eigen })
check('入れ替え 足す', withEigen, ['線形写像 x ↦ A x（2×2）', texts[0], texts[1], texts[2], '3 ms'].join(' · '))
check('入れ替え 戻す', swapLinearInfo(withEigen, texts, { show: eigen }, undefined), info)
check('入れ替え 格子だけ（変わらない）', swapLinearInfo(info, texts, undefined, { hide: grid }), info)
check('入れ替え 見つからない', swapLinearInfo('別の説明', texts, undefined, { show: eigen }), '別の説明')

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('linearShow: すべて成功')
