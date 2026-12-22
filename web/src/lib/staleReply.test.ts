// 古い誤りの返事の見分け（staleReply.ts）: node --experimental-strip-types src/lib/staleReply.test.ts
import { staleError } from './staleReply.ts'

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
if (bad) throw new Error(`${bad} 件失敗`)
console.log('ok')
