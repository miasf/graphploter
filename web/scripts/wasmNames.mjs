// WASM から、関数の名前の表（custom の区画 "name"）だけを外す（scripts/wasm.mjs が公開の版で使う）。
// 名前は開発者ツールの表示にだけ使われ、動きは変わらない。Cargo.toml の strip = true は target_features の区画も消して
// wasm-bindgen が使える機能を判定できなくなるので、wasm-bindgen が終わった後にここで外す

/**
 * LEB128 の符号なし整数: [値, 次の位置]
 * @param {Uint8Array} bytes
 * @param {number} at
 */
function leb(bytes, at) {
  let value = 0
  let scale = 1
  for (;;) {
    const c = bytes[at++]
    value += (c & 127) * scale
    if (c < 128) return [value, at]
    scale *= 128
  }
}

/** @param {Uint8Array} bytes @returns {Uint8Array} */
export function withoutNames(bytes) {
  if (bytes[0] !== 0 || bytes[1] !== 0x61 || bytes[2] !== 0x73 || bytes[3] !== 0x6d) throw new Error('WASM のファイルではありません')
  const parts = [bytes.subarray(0, 8)]
  let at = 8
  while (at < bytes.length) {
    const start = at
    const id = bytes[at]
    const [size, body] = leb(bytes, at + 1)
    at = body + size
    if (at > bytes.length) throw new Error('区画の長さがファイルより長い')
    if (id === 0) {
      const [n, name] = leb(bytes, body)
      if (new TextDecoder().decode(bytes.subarray(name, name + n)) === 'name') continue
    }
    parts.push(bytes.subarray(start, at))
  }
  const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0))
  let to = 0
  for (const p of parts) {
    out.set(p, to)
    to += p.length
  }
  return out
}
