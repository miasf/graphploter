// 公開の WASM から関数の名前の表を外す（scripts/wasmNames.mjs）: 外しても同じ関数が動き、ほかの区画は残る
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { readFileSync } from 'node:fs'
import { withoutNames } from '../../scripts/wasmNames.mjs'

const bytes = readFileSync(new URL('../wasm-core/graph_core_bg.wasm', import.meta.url))
const slim = withoutNames(bytes) as Uint8Array<ArrayBuffer>
const [before, after] = [new WebAssembly.Module(bytes), new WebAssembly.Module(slim)]
const list = (m: WebAssembly.Module) => JSON.stringify([WebAssembly.Module.exports(m), WebAssembly.Module.imports(m)])
const has = (m: WebAssembly.Module, name: string) => WebAssembly.Module.customSections(m, name).length
let failures = 0
const check = (what: string, ok: boolean) => {
  if (!ok) failures++
  console.log(`${ok ? 'OK' : 'NG'}  ${what}`)
}
check('出す関数・受け取る関数が同じ', list(before) === list(after))
check('名前の表が無い', has(after, 'name') === 0)
check('ほかの区画（target_features・producers）は残る', ['target_features', 'producers'].every((n) => has(after, n) === has(before, n)))
check('もう一度外しても同じ', withoutNames(slim).length === slim.length)
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('wasmNames: すべて成功')
