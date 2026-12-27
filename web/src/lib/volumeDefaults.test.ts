// 3 変数の関数の伝達関数の既定（文書 22 の RC9・D9）: 範囲の外の値も端の色で描く（uClamp）・符号がどこでも同じなら不透明度の形は |値| が大きいほど濃い。
// ⚙ で選んだもの・保存した行（hidden がある）は今のまま勝つ
import * as THREE from 'three'
import { applyVolumeStyle, createVolumeUniforms, volumeTexture } from './volumeMaterial.ts'
import { blendOf, DEFAULT_HIDDEN, hiddenOf, type HiddenStyle } from './types.ts'

let failures = 0
function check(name: string, ok: boolean, detail = '') {
  if (!ok) {
    failures++
    console.error(`✗ ${name} ${detail}`)
  }
}

const SHAPES = ['flat', 'high', 'low', 'bands', 'zero', 'abs']
const uniforms = () => createVolumeUniforms(volumeTexture(new Float32Array(8), 2))
const color = new THREE.Color(0.2, 0.4, 0.8)

// 形の既定
check('符号が混じる・伝達関数でない: 一様', hiddenOf(undefined, undefined) === DEFAULT_HIDDEN && hiddenOf(undefined, 0).opacity === 'flat')
check('すべて負: |値| が大きいほど濃い', hiddenOf(undefined, -1).opacity === 'abs')
check('すべて正: |値| が大きいほど濃い', hiddenOf(undefined, 1).opacity === 'abs')
check('既定の形のほかは今までの既定のまま', JSON.stringify({ ...hiddenOf(undefined, 1), opacity: 'flat' }) === JSON.stringify(DEFAULT_HIDDEN))
check('DEFAULT_HIDDEN を書き換えない', DEFAULT_HIDDEN.opacity === 'flat')
// ⚙ で選んだもの（保存した行）は勝つ
const chosen: HiddenStyle = { ...DEFAULT_HIDDEN, opacity: 'flat', density: 0.3 }
check('⚙ で選んだ一様が勝つ', hiddenOf(chosen, -1) === chosen)
const high: HiddenStyle = { ...DEFAULT_HIDDEN, opacity: 'high' }
check('⚙ で選んだ形が勝つ', hiddenOf(high, 1).opacity === 'high')

// 材質: 3 変数の関数（paint）は範囲の外も端の色・形は abs
{
  const u = uniforms()
  applyVolumeStyle(u, hiddenOf(undefined, -1), color, 1, true)
  check('3 変数の関数: 範囲の外も描く', u.uClamp.value === 1)
  check('3 変数の関数: 形 5', u.uShape.value === SHAPES.indexOf('abs') && u.uShape.value === 5)
}
{
  const u = uniforms()
  applyVolumeStyle(u, hiddenOf(chosen, -1), color, 1, true)
  check('⚙ の一様のまま範囲の外も描く', u.uClamp.value === 1 && u.uShape.value === 0 && u.uDensity.value === 0.3)
}
// w = f の伝達関数（見せ方 3。paint でない）は今までどおり範囲の外を描かない
{
  const u = uniforms()
  applyVolumeStyle(u, { ...DEFAULT_HIDDEN, mode: 'volume' }, color, 1)
  check('w = f の伝達関数: 範囲の外は描かない', u.uClamp.value === 0 && u.uShape.value === 0)
}
// 重ね方の既定: 奥の強い値を隠さない。決まった値の面を見せる形では手前から。選んだものは勝つ
{
  const blend = (h: Partial<HiddenStyle>, complex = 0) => {
    const u = uniforms()
    u.uComplex.value = complex
    applyVolumeStyle(u, { ...DEFAULT_HIDDEN, ...h }, color, 1)
    return u.uBlend.value
  }
  check('重ね方の既定', blendOf(undefined) === 'lift' && blend({}) === 4 && blend({ opacity: 'low' }) === 4)
  check('値 0 の面・何枚かの値は手前から', blend({ opacity: 'zero' }) === 0 && blend({ opacity: 'bands' }) === 0)
  check('範囲の外を描かない w = f は手前から（複素数は端の色で描くので既定のまま）', blend({ mode: 'volume' }) === 0 && blend({ mode: 'volume' }, 1) === 4 && blend({ mode: 'field' }) === 4)
  check('選んだ重ね方が勝つ', blend({ blend: 'over' }) === 0 && blend({ blend: 'max' }) === 1)
}
// 陰関数の F の値は今までどおり端の色
{
  const u = uniforms()
  applyVolumeStyle(u, { ...DEFAULT_HIDDEN, mode: 'field', opacity: 'zero' }, color, 1)
  check('陰関数の F の値: 端の色', u.uClamp.value === 1 && u.uShape.value === 4)
}

if (failures > 0) throw new Error(`volumeDefaults: ${failures} 件失敗`)
console.log('volumeDefaults: 成功')
