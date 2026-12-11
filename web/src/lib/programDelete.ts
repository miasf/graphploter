// 組み立て中の WebGL のプログラムを消さない（#277）。
//
// KHR_parallel_shader_compile を有効にした WebGL2 の Chrome は、linkProgram のたびに「組み立て（リンク）が終わったか」の問い合わせを
// GPU のプロセスの中に作り、終わるまで glGetProgramiv(COMPLETION_STATUS_KHR) で見続ける。組み立てが終わる前に deleteProgram すると、
// 消えたプログラムを見続けて `GL_INVALID_VALUE: glGetProgramiv: Program object expected.` の警告を console に出す（手元の Chrome では
// 1 本あたり 12 回。誤りではなく、描いた絵も変わらない。JS からの呼び出しではないので、three.js の isReady・このアプリの問い合わせを直しても消えない）。
// three.js は材質を捨てる（dispose）とすぐ deleteProgram するので、式を入れた直後に描き方を替える（組み立て中の画素ごとの平面を捨てる）・
// サンプルを続けて開くと出ていた。
//
// ここでは文脈の deleteProgram を包み、組み立て中のプログラムは、終わってから消す。終わったかは COMPLETION_STATUS_KHR で
// 待たずに問い合わせる（LINK_STATUS を聞くと、終わるまで画面のスレッドが止まる）。消すのを待つ間も、three.js はもうそのプログラムを使わない
// （捨てた材質の記録から外したので）。描く物・シェーダーを待つ動きは変わらない。
// 検査: programDelete.test.ts（待ち方）、tools/gpu-277/check.mjs（npm run test:gpu。手元の Chrome で警告が 0 か）

const COMPLETION_STATUS_KHR = 0x91b1

/** 組み立ての終わりを見に行く間隔（ms） */
export const DELETE_POLL_MS = 50

type ProgramGl = Pick<WebGL2RenderingContext, 'deleteProgram' | 'getProgramParameter' | 'getExtension' | 'isContextLost'>

const installed = new WeakMap<object, () => number>()

/**
 * gl の deleteProgram を、組み立て中のプログラムは終わってから消すものに替える（同じ文脈に 2 回付けても 1 回分）。
 * 返す関数は、消すのを待っているプログラムの数（テスト用）。schedule は待ち方（テストで差し替える）
 */
export function deferLinkingProgramDeletes(gl: ProgramGl, schedule: (f: () => void, ms: number) => void = (f, ms) => void setTimeout(f, ms)): () => number {
  const known = installed.get(gl)
  if (known) return known
  const waiting = new Set<WebGLProgram>()
  const count = () => waiting.size
  installed.set(gl, count)
  const del = gl.deleteProgram.bind(gl)
  let timer = false
  const linking = (p: WebGLProgram) =>
    // 拡張が無ければ、Chrome は問い合わせを作らない（組み立ては linkProgram の中で終わる）。失った文脈では消しても何も起きない
    !gl.isContextLost() && gl.getExtension('KHR_parallel_shader_compile') !== null && gl.getProgramParameter(p, COMPLETION_STATUS_KHR) === false
  const sweep = () => {
    timer = false
    for (const p of waiting) {
      if (linking(p)) continue
      waiting.delete(p)
      del(p)
    }
    if (waiting.size > 0) later()
  }
  const later = () => {
    if (timer) return
    timer = true
    schedule(sweep, DELETE_POLL_MS)
  }
  gl.deleteProgram = (p: WebGLProgram | null) => {
    if (p && linking(p)) {
      waiting.add(p)
      later()
      return
    }
    del(p)
  }
  return count
}
