// 古い誤りの返事の見分け（staleReply.ts）: node --experimental-strip-types src/lib/staleReply.test.ts
import { columnLetter, staleError, writesName } from './staleReply.ts'

let bad = 0
const check = (name: string, got: unknown, want: unknown) => {
  if (got !== want) {
    bad++
    console.log(`✗ ${name}: ${String(got)}（正しくは ${String(want)}）`)
  }
}
const no = "変数 'c' はここでは使えません（使える変数: x, z）"
const c = { re: 1 }
check('頼んだ後にスライダーができた', staleError(no, { params: {}, definitions: '' }, { params: { c }, definitions: '' }), true)
check('まだ無い', staleError(no, { params: {}, definitions: '' }, { params: {}, definitions: '' }), false)
check('別のスライダーができた', staleError(no, { params: {}, definitions: '' }, { params: { d: c }, definitions: '' }), false)
check('渡したのに使えない（座標の名前など）', staleError(no, { params: { c }, definitions: '' }, { params: { c }, definitions: '' }), false)
const two = '前の 2 項を使う漸化式には、初項が 2 つ要ります（s_0 と s_1 を定義してください）'
check('頼んだ後に定義ができた', staleError(two, { params: {}, definitions: 's_0=x+i*y' }, { params: {}, definitions: 's_0=x+i*y\ns_1=x' }), true)
check('定義が同じ', staleError(two, { params: {}, definitions: 's_0=x' }, { params: {}, definitions: 's_0=x' }), false)
const size = '対称群 S_n の n の値が決まっていません（スライダー n = 3 を足すか、S_3 のように数で書いてください）'
check('名前を決まった形で言わない誤りも、スライダーができたら古い', staleError(size, { params: {}, definitions: '' }, { params: { n: c }, definitions: '' }), true)
check('スライダーが消えた', staleError('n は 1 以上にしてください', { params: { n: c }, definitions: '' }, { params: {}, definitions: '' }), true)
check('スライダーの値だけ変わった', staleError(size, { params: { n: c }, definitions: '' }, { params: { n: { re: 2 } }, definitions: '' }), false)
// 決める行ができたら計算し直す行（座標と同じ字の名前・どの値でもよい文字）
check('続けて書いた積の中の z', writesName('zw=6-2i', 'z'), true)
check('命令の名前の中の z は数えない', writesName('\\zeta(s)+\\frac{1}{x}=2', 'z'), false)
check('番号つきの名前', writesName('b_{2}+1=0', 'b2') && writesName('b_2+1=0', 'b2'), true)
check('番号の無い同じ字', writesName('b+2=0', 'b2'), false)
check('ギリシャ文字', writesName('\\Omega^2=4', 'Omega'), true)
check('書いていない名前', writesName('x+y=1', 'w'), false)
// 座標と同じ文字の列ベクトルの名前だけを戻す
check('列ベクトル x', ['vecx', 'vec_x', 'vecw', 'x'].map(columnLetter).join(), 'x,vec_x,vecw,x')
if (bad) throw new Error(`${bad} 件失敗`)
console.log('ok')
