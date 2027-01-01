// 組み立てた WASM の詰め直し（scripts/wasmFold.mjs）: 同じ関数をまとめ、並べ替えても、動きが変わらない
// @ts-expect-error node の組み込み（このリポジトリは node の型の定義を入れていない）
import { readFileSync } from 'node:fs'
import { foldWasm } from '../../scripts/wasmFold.mjs'

let failures = 0
const check = (what: string, ok: boolean) => {
  if (!ok) failures++
  console.log(`${ok ? 'OK' : 'NG'}  ${what}`)
}

/** 手で書いた小さなモジュール。中身は関数ごとの命令（終わりの 0x0b は付ける） */
function build(bodies: number[][], exported: number[], table: number[]): Uint8Array<ArrayBuffer> {
  const section = (id: number, body: number[]) => [id, body.length, ...body]
  return new Uint8Array([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0,
    // 型 0: (i32) → i32
    ...section(1, [1, 0x60, 1, 0x7f, 1, 0x7f]),
    ...section(3, [bodies.length, ...bodies.map(() => 0)]),
    ...section(4, [1, 0x70, 0, table.length]),
    ...section(7, [exported.length, ...exported.flatMap((f, k) => [1, 97 + k, 0, f])]),
    ...section(9, [1, 0, 0x41, 0, 0x0b, table.length, ...table]),
    ...section(10, [bodies.length, ...bodies.flatMap((b) => [b.length + 2, 0, ...b, 0x0b])]),
  ])
}
type Fn = (x: number) => number
const run = (bytes: Uint8Array<ArrayBuffer>) => new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports as Record<string, Fn>

const X = [0x20, 0]
const add = (n: number) => [...X, 0x41, n, 0x6a]
const call = (f: number) => [...X, 0x10, f]
{
  // 0・1 は同じ。2 は 0 を、3 は 1 を呼ぶので、やはり同じ。4 は 5 を呼び（5 は 0 と中身が違う）、2 とは違う
  const small = build([add(1), add(1), call(0), call(1), call(5), add(2)], [0, 1, 2, 3, 4, 5], [1, 3, 4, 0])
  const got = foldWasm(small)
  check('同じ関数と、それを呼ぶ同じ形の関数をまとめる', got.folded === 2 && got.funcs === 6)
  const [a, b] = [run(small), run(got.bytes)]
  check('出した関数の答えが同じ', 'abcdef'.split('').every((k) => [0, 7, -3].every((x) => a[k](x) === b[k](x))))
  check('番号が違っても、呼び先の中身が違えばまとめない', b.e(10) === 12 && b.c(10) === 11)
}
{
  // 互いに呼び合う 2 組（x = 0 なら 0、でなければ相手に x − 1 を渡す）: (0, 1) と (2, 3)。1・3 だけは戻りに 1 を足す
  const down = (f: number, extra: number[]) => [...X, 0x04, 0x7f, ...X, 0x41, 1, 0x6b, 0x10, f, ...extra, 0x05, 0x41, 0, 0x0b]
  const plus = [0x41, 1, 0x6a]
  const pairs = build([down(1, []), down(0, plus), down(3, []), down(2, plus)], [0, 1, 2, 3], [0])
  const got = foldWasm(pairs)
  const [a, b] = [run(pairs), run(got.bytes)]
  check('互いに呼び合う組どうしもまとめる', got.folded === 2)
  check('互いに呼び合う組の答えが同じ', 'abcd'.split('').every((k) => [0, 1, 6, 7].every((x) => a[k](x) === b[k](x))))
}
{
  let told = ''
  try {
    foldWasm(build([[...X, 0xfe, 0x00]], [0], [0]))
  } catch (e) {
    told = String(e)
  }
  check('知らない命令は、黙って壊さずに誤りにする', told.includes('知らない WASM の命令'))
}

const bytes = readFileSync(new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)) as Uint8Array<ArrayBuffer>
const first = foldWasm(bytes)
const packed = first.bytes as Uint8Array<ArrayBuffer>
const [before, after] = [new WebAssembly.Module(bytes), new WebAssembly.Module(packed)]
const list = (m: WebAssembly.Module) => JSON.stringify([WebAssembly.Module.exports(m), WebAssembly.Module.imports(m)])
check('計算エンジン: 出す関数・受け取る関数が同じ', list(before) === list(after))
check('計算エンジン: 大きくならない', packed.length <= bytes.length)
check('計算エンジン: もう一度掛けても、まとめる関数が残っていない', foldWasm(packed).folded === 0)
if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('wasmFold: すべて成功')
