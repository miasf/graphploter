// JIT の試作（docs/plan-performance.md の Q5）。計算エンジン（core/src/eval/jit.rs）が作ったバイト列から WASM のモジュールを組み立てて呼ぶ。
//
// 計算エンジンの WASM が import する `graph_jit` の 2 つの関数を作る。`host()` は計算エンジンの Instance（memory と書き出した関数）を返す。
// 作ったモジュールは、計算エンジンの memory と、書き出した libm の関数（jit_sin など。解釈と同じ Rust の関数）を import する
// （JavaScript の Math.sin は使わない。結果がビットまで同じになるように）。
// 試作なので、作ったモジュールは捨てない（tools/wasm-bench の 1 回の実行の中だけで使う）

export function jitImports(host) {
  const runs = []
  return {
    graph_jit_compile(ptr, len) {
      const inst = host()
      const bytes = new Uint8Array(inst.exports.memory.buffer, ptr, len).slice()
      try {
        const mod = new WebAssembly.Module(bytes)
        const m = {}
        for (const imp of WebAssembly.Module.imports(mod)) {
          if (imp.module === 'm') m[imp.name] = inst.exports[imp.name]
        }
        const jit = new WebAssembly.Instance(mod, { env: { memory: inst.exports.memory }, m })
        runs.push(jit.exports.run)
        return runs.length - 1
      } catch (e) {
        console.error('JIT のモジュールを作れない:', e.message)
        return -1
      }
    },
    graph_jit_run(id, ins, n, outs, fails) {
      return runs[id](ins, n, outs, fails)
    },
  }
}
