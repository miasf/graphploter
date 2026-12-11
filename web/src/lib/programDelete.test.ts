// #277: 組み立て中のプログラムは、終わってから消す（programDelete.ts）。GPU を使う検査は tools/gpu-277/check.mjs（npm run test:gpu）
import { deferLinkingProgramDeletes, DELETE_POLL_MS } from './programDelete.ts'

function check(actual: unknown, expected: unknown, what: string) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${what}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

type Prog = { name: string; done: boolean }
function fakeGl(opts: { ext?: boolean } = {}) {
  const deleted: string[] = []
  const queries: string[] = []
  const gl = {
    lost: false,
    deleted,
    queries,
    isContextLost() {
      return this.lost
    },
    getExtension(name: string) {
      return name === 'KHR_parallel_shader_compile' && opts.ext !== false ? {} : null
    },
    getProgramParameter(p: Prog, pname: number) {
      queries.push(`${p.name}:${pname.toString(16)}`)
      // LINK_STATUS（0x8b82）を聞くと終わるまで止まるので、聞かない
      if (pname !== 0x91b1) throw new Error('COMPLETION_STATUS_KHR 以外を聞いた: ' + pname.toString(16))
      return this.lost ? true : p.done
    },
    deleteProgram(p: Prog | null) {
      deleted.push(p ? p.name : 'null')
    },
  }
  return gl
}
function timers() {
  const q: { f: () => void; ms: number }[] = []
  return {
    q,
    schedule: (f: () => void, ms: number) => void q.push({ f, ms }),
    run() {
      const now = q.splice(0)
      for (const t of now) t.f()
    },
  }
}
const prog = (name: string, done: boolean): Prog => ({ name, done })
type AnyGl = Parameters<typeof deferLinkingProgramDeletes>[0]

// 1. 組み立て終わったプログラムは、すぐ消す（待たない）
{
  const gl = fakeGl()
  const t = timers()
  const waiting = deferLinkingProgramDeletes(gl as unknown as AnyGl, t.schedule)
  gl.deleteProgram(prog('a', true) as never)
  check(gl.deleted, ['a'], '終わったものはすぐ')
  check(waiting(), 0, '待つ数')
  check(t.q.length, 0, '見に行く予定なし')
  gl.deleteProgram(null)
  check(gl.deleted, ['a', 'null'], 'null はそのまま渡す')
}

// 2. 組み立て中のプログラムは、終わるまで消さない。見に行くのは 1 つの予定にまとめる
{
  const gl = fakeGl()
  const t = timers()
  const waiting = deferLinkingProgramDeletes(gl as unknown as AnyGl, t.schedule)
  const b = prog('b', false)
  const c = prog('c', false)
  gl.deleteProgram(b as never)
  gl.deleteProgram(c as never)
  check(gl.deleted, [], '組み立て中は消さない')
  check(waiting(), 2, '待つ数')
  check(t.q.length, 1, '予定は 1 つ')
  check(t.q[0].ms, DELETE_POLL_MS, '間隔')
  t.run()
  check(gl.deleted, [], 'まだ組み立て中')
  check(t.q.length, 1, 'もう一度見に行く')
  b.done = true
  t.run()
  check(gl.deleted, ['b'], '終わった b だけ消す')
  check(waiting(), 1, '残りは c')
  c.done = true
  t.run()
  check(gl.deleted, ['b', 'c'], 'c も消す')
  check(waiting(), 0, '待つ数 0')
  check(t.q.length, 0, '予定を止める')
  check(gl.queries.every((q) => q.endsWith(':91b1')), true, 'COMPLETION_STATUS_KHR だけを聞く')
}

// 3. 文脈を失ったら、待たずに消す（何も起きない）。待っていたものも次に見たときに消す
{
  const gl = fakeGl()
  const t = timers()
  const waiting = deferLinkingProgramDeletes(gl as unknown as AnyGl, t.schedule)
  gl.deleteProgram(prog('d', false) as never)
  check(waiting(), 1, '待つ')
  gl.lost = true
  gl.deleteProgram(prog('e', false) as never)
  check(gl.deleted, ['e'], '失った文脈ではすぐ')
  t.run()
  check(gl.deleted, ['e', 'd'], '待っていた d も')
  check(waiting(), 0, '待つ数 0')
}

// 4. 拡張が無い環境（組み立ては linkProgram の中で終わる）では、問い合わせずにすぐ消す
{
  const gl = fakeGl({ ext: false })
  const t = timers()
  deferLinkingProgramDeletes(gl as unknown as AnyGl, t.schedule)
  gl.deleteProgram(prog('f', false) as never)
  check(gl.deleted, ['f'], '拡張なし')
  check(gl.queries, [], '問い合わせない')
}

// 5. 同じ文脈に 2 回付けても、包むのは 1 回（待つ数も同じものを返す）
{
  const gl = fakeGl()
  const t = timers()
  const w1 = deferLinkingProgramDeletes(gl as unknown as AnyGl, t.schedule)
  const wrapped = gl.deleteProgram
  const w2 = deferLinkingProgramDeletes(gl as unknown as AnyGl, t.schedule)
  check(gl.deleteProgram === wrapped, true, '包み直さない')
  gl.deleteProgram(prog('g', false) as never)
  check([w1(), w2()], [1, 1], '同じ数')
}

console.log('programDelete: ok')
