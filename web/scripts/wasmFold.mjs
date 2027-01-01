// 組み立てた WASM を、動きを変えずに縮める（docs/perf/wasm-size.md の「組み立ての後の詰め直し」）。wasm.mjs が公開の版に掛ける。
//
// 1. 中身が全く同じ関数を 1 つにまとめる。違う型・違う閉包から作られた関数でも、機械語が同じなら 1 つでよい。
//    呼び先もまとめた後の番号で比べるので、「同じ関数を呼ぶ、同じ形の関数」もまとまる。
//    表（関数へのポインタ）の並びと番号は変えない。ポインタの比べ・間接の呼び出しは、前と同じ答えになる
// 2. 関数を並べ替える。よく呼ばれる関数を若い番号にし（番号を書くバイト数が減る）、残りは似た中身が隣り合うように並べる
//    （gzip は 32 KB より前の同じ並びを使えない）
//
// 命令・定数・データには触らない。計算の順も同じなので、結果はビットまで同じ。
// 知らない命令があれば誤りにする（WASM の新しい機能を使い始めたとき。呼ぶ側の wasm.mjs は、元のまま使う）。

const MAGIC = 8
const ID = { custom: 0, import: 2, func: 3, table: 4, global: 6, export: 7, start: 8, element: 9, code: 10 }

/** 読む位置を持つ入れ物 */
class Reader {
  constructor(bytes, at = 0) {
    this.b = bytes
    this.at = at
  }
  /** 符号なしの LEB128 */
  u() {
    let v = 0
    let s = 1
    for (;;) {
      const c = this.b[this.at++]
      v += (c & 127) * s
      if (c < 128) return v
      s *= 128
    }
  }
  /** LEB128 を 1 つ読み飛ばす（符号つき・64 ビットも） */
  skip() {
    while (this.b[this.at++] >= 128);
  }
  bytes(n) {
    const from = this.at
    this.at += n
    return this.b.subarray(from, this.at)
  }
}

/** 伸びるバイト列 */
class Writer {
  constructor(size = 1024) {
    this.b = new Uint8Array(size)
    this.n = 0
  }
  room(k) {
    if (this.n + k <= this.b.length) return
    const next = new Uint8Array(Math.max(this.b.length * 2, this.n + k))
    next.set(this.b.subarray(0, this.n))
    this.b = next
  }
  u(v) {
    this.room(10)
    while (v >= 128) {
      this.b[this.n++] = (v % 128) | 128
      v = Math.floor(v / 128)
    }
    this.b[this.n++] = v
  }
  byte(v) {
    this.room(1)
    this.b[this.n++] = v
  }
  put(bytes) {
    this.room(bytes.length)
    this.b.set(bytes, this.n)
    this.n += bytes.length
  }
  done() {
    return this.b.subarray(0, this.n)
  }
}

/** 命令を 1 つ読み飛ばす。関数の番号を持つ命令（call・return_call・ref.func）なら、番号の位置を onFunc に渡す */
function step(r, onFunc) {
  const op = r.b[r.at++]
  if (op === 0x10 || op === 0x12 || op === 0xd2) return onFunc(), op
  if (op === 0x41 || op === 0x42 || op === 0x0c || op === 0x0d || op === 0xd0 || (op >= 0x20 && op <= 0x26)) return r.skip(), op
  if (op >= 0x45 && op <= 0xc4) return op
  if (op >= 0x28 && op <= 0x3e) return memarg(r), op
  // block・loop・if（ブロックの型は、1 バイトの型か、型の番号。どちらも LEB128 として読める）
  if (op === 0x02 || op === 0x03 || op === 0x04) return r.skip(), op
  switch (op) {
    case 0x00: case 0x01: case 0x05: case 0x0b: case 0x0f: case 0x1a: case 0x1b: case 0xd1:
      return op
    case 0x0e:
      for (let k = r.u(); k >= 0; k--) r.skip()
      return op
    case 0x11: case 0x13:
      r.skip()
      r.skip()
      return op
    case 0x1c:
      for (let k = r.u(); k > 0; k--) r.at++
      return op
    case 0x3f: case 0x40:
      r.at++
      return op
    case 0x43:
      r.at += 4
      return op
    case 0x44:
      r.at += 8
      return op
    case 0xfc: {
      const sub = r.u()
      if (sub <= 7) return op
      if (sub === 8 || sub === 10 || sub === 12 || sub === 14) r.skip()
      else if (!(sub === 9 || sub === 11 || sub === 13 || (sub >= 15 && sub <= 17))) break
      r.skip()
      return op
    }
    case 0xfd: {
      const sub = r.u()
      if (sub <= 11 || sub === 92 || sub === 93) memarg(r)
      else if (sub === 12 || sub === 13) r.at += 16
      else if (sub >= 21 && sub <= 34) r.at++
      else if (sub >= 84 && sub <= 91) memarg(r), r.at++
      else if (sub > 275) break
      return op
    }
  }
  throw new Error(`知らない WASM の命令 0x${op.toString(16)}（位置 ${r.at}）`)
}

function memarg(r) {
  // 2 つ目以降のメモリを使うとき（揃えの 6 ビット目）は、メモリの番号が付く
  if (r.u() & 64) r.skip()
  r.skip()
}

/** 定数の式（グローバル・表の中身の初めの値）を、関数の番号を直しながら写す */
function copyExpr(r, w, map) {
  for (;;) {
    const from = r.at
    let called = -1
    const op = step(r, () => (called = r.u()))
    if (called >= 0) w.byte(op), w.u(map(called))
    else w.put(r.b.subarray(from, r.at))
    if (op === 0x0b) return
  }
}

function copyLimits(r, w) {
  const from = r.at
  const flag = r.u()
  r.skip()
  if (flag & 1) r.skip()
  w.put(r.b.subarray(from, r.at))
}

function readSections(bytes) {
  const r = new Reader(bytes, MAGIC)
  const out = []
  while (r.at < bytes.length) {
    const id = r.b[r.at++]
    const size = r.u()
    out.push({ id, body: r.bytes(size) })
  }
  return out
}

function importedFuncs(sections) {
  const s = sections.find((x) => x.id === ID.import)
  if (!s) return 0
  const r = new Reader(s.body)
  let funcs = 0
  for (let k = r.u(); k > 0; k--) {
    r.bytes(r.u())
    r.bytes(r.u())
    const kind = r.b[r.at++]
    if (kind === 0) funcs++, r.skip()
    else if (kind === 1) r.at++, copyLimits(r, new Writer(16))
    else if (kind === 2) copyLimits(r, new Writer(16))
    else if (kind === 3) r.at += 2
    else throw new Error(`知らない種類の import（${kind}）`)
  }
  return funcs
}

/** 関数の中身を、関数の番号の前後で切る: cuts は番号の [始まり, 終わり, …]、refs は番号 */
function readBody(body) {
  const r = new Reader(body)
  for (let k = r.u(); k > 0; k--) r.skip(), r.at++
  const cuts = []
  const refs = []
  while (r.at < body.length) {
    step(r, () => {
      cuts.push(r.at)
      refs.push(r.u())
      cuts.push(r.at)
    })
  }
  return { body, cuts, refs }
}

/** 番号を除いた中身の文字列（初めの組分け）。長い文字列を作らないように、2 つの指紋と長さにして、後で本当に同じかを見る */
function shapeHash(f) {
  let a = 0x811c9dc5
  let c = 0x9e3779b9
  let n = 0
  const eat = (from, to) => {
    for (let i = from; i < to; i++) {
      a = Math.imul(a ^ f.body[i], 0x01000193)
      c = Math.imul(c ^ f.body[i] ^ (a >>> 15), 0x5bd1e995)
    }
    n += to - from
  }
  let at = 0
  for (let k = 0; k < f.cuts.length; k += 2) {
    eat(at, f.cuts[k])
    a = Math.imul(a ^ 0x1ff, 0x01000193)
    at = f.cuts[k + 1]
  }
  eat(at, f.body.length)
  return `${f.type}:${n}:${f.refs.length}:${a >>> 0}:${c >>> 0}`
}

function sameShape(f, g) {
  if (f.type !== g.type || f.refs.length !== g.refs.length) return false
  let i = 0
  let j = 0
  for (let k = 0; k <= f.cuts.length; k += 2) {
    const fi = f.cuts[k] ?? f.body.length
    const gj = g.cuts[k] ?? g.body.length
    if (fi - i !== gj - j) return false
    while (i < fi) if (f.body[i++] !== g.body[j++]) return false
    i = f.cuts[k + 1]
    j = g.cuts[k + 1]
  }
  return true
}

/**
 * 同じ関数の組の番号（関数ごと）。番号を除いた中身が同じ組から始めて、呼び先の組が違うものを分けていく。分かれなくなったら終わり。
 * （同じものから足していくのと違い、互いに呼び合う関数の組どうしもまとまる）
 */
function classes(funcs, imports) {
  const groups = new Map()
  for (const [k, f] of funcs.entries()) {
    let key = shapeHash(f)
    for (;;) {
      const g = groups.get(key)
      if (!g) {
        groups.set(key, [k])
        break
      }
      if (sameShape(funcs[g[0]], f)) {
        g.push(k)
        break
      }
      key += '+'
    }
  }
  const cls = new Int32Array(funcs.length)
  let many = []
  let next = 0
  for (const g of groups.values()) {
    for (const k of g) cls[k] = next
    next++
    if (g.length > 1) many.push(g)
  }
  for (let moved = true; moved; ) {
    moved = false
    const left = []
    for (const g of many) {
      const parts = new Map()
      for (const k of g) {
        const key = funcs[k].refs.map((t) => (t < imports ? -1 - t : cls[t - imports])).join()
        const p = parts.get(key)
        if (p) p.push(k)
        else parts.set(key, [k])
      }
      const [first, ...rest] = [...parts.values()]
      if (first.length > 1) left.push(first)
      for (const p of rest) {
        for (const k of p) cls[k] = next
        next++
        if (p.length > 1) left.push(p)
        moved = true
      }
    }
    many = left
  }
  return cls
}

/** 中身の似た関数が隣り合う並び。中身の 8 バイトごとの指紋の小さいものをいくつか取り（MinHash）、その順に並べる */
function sketch(f) {
  const best = [0xffffffff, 0xffffffff, 0xffffffff]
  const b = f.body
  for (let i = 0; i + 8 <= b.length; i++) {
    const x = (b[i] | (b[i + 1] << 8) | (b[i + 2] << 16) | (b[i + 3] << 24)) ^ Math.imul(b[i + 4] | (b[i + 5] << 8) | (b[i + 6] << 16) | (b[i + 7] << 24), 0x9e3779b1)
    for (let s = 0; s < 3; s++) {
      const h = Math.imul(x ^ (x >>> 15) ^ (s * 0x5bd1e995), 0x85ebca6b + 2 * s) >>> 0
      if (h < best[s]) best[s] = h
    }
  }
  return best
}

/**
 * @param {Uint8Array} bytes
 * @param {{ fold?: boolean, order?: boolean }} [how] 切り分けて測るとき用
 * @returns {{ bytes: Uint8Array, folded: number, funcs: number }}
 */
export function foldWasm(bytes, { fold = true, order = true } = {}) {
  const sections = readSections(bytes)
  const imports = importedFuncs(sections)
  const types = new Reader(sections.find((s) => s.id === ID.func).body)
  const code = new Reader(sections.find((s) => s.id === ID.code).body)
  const count = types.u()
  if (code.u() !== count) throw new Error('関数の数が合わない')
  const funcs = Array.from({ length: count }, () => ({ type: types.u(), ...readBody(code.bytes(code.u())) }))

  const cls = fold ? classes(funcs, imports) : Int32Array.from(funcs.keys())
  /** 組 → 残す関数（初めのもの） */
  const kept = new Map()
  for (let k = 0; k < count; k++) if (!kept.has(cls[k])) kept.set(cls[k], k)
  const keep = (t) => kept.get(cls[t - imports])

  let list = [...kept.values()]
  if (order) {
    const calls = new Float64Array(count)
    for (const k of list) for (const t of funcs[k].refs) if (t >= imports) calls[keep(t)]++
    const hot = [...list].sort((a, b) => calls[b] - calls[a] || a - b).slice(0, Math.max(0, 16384 - imports))
    const top = new Set(hot)
    const near = list.filter((k) => !top.has(k)).map((k) => [k, sketch(funcs[k])])
    near.sort(([a, p], [b, q]) => p[0] - q[0] || p[1] - q[1] || p[2] - q[2] || a - b)
    list = [...hot, ...near.map(([k]) => k)]
  }
  const place = new Int32Array(count)
  list.forEach((k, i) => (place[k] = i + imports))
  const map = (t) => (t < imports ? t : place[keep(t)])

  const out = new Writer(bytes.length)
  out.put(bytes.subarray(0, MAGIC))
  for (const { id, body } of sections) {
    const r = new Reader(body)
    const w = new Writer(id === ID.code ? body.length : 1024)
    if (id === ID.func) {
      w.u(list.length)
      for (const k of list) w.u(funcs[k].type)
    } else if (id === ID.code) {
      w.u(list.length)
      const one = new Writer(1 << 16)
      for (const k of list) {
        const f = funcs[k]
        one.n = 0
        let at = 0
        f.refs.forEach((t, i) => {
          one.put(f.body.subarray(at, f.cuts[2 * i]))
          one.u(map(t))
          at = f.cuts[2 * i + 1]
        })
        one.put(f.body.subarray(at))
        w.u(one.n)
        w.put(one.done())
      }
    } else if (id === ID.start) w.u(map(r.u()))
    else if (id === ID.export) {
      const n = r.u()
      w.u(n)
      for (let k = 0; k < n; k++) {
        const len = r.u()
        w.u(len)
        w.put(r.bytes(len))
        const kind = r.b[r.at++]
        w.byte(kind)
        const t = r.u()
        w.u(kind === 0 ? map(t) : t)
      }
    } else if (id === ID.global) {
      const n = r.u()
      w.u(n)
      for (let k = 0; k < n; k++) {
        w.put(r.bytes(2))
        copyExpr(r, w, map)
      }
    } else if (id === ID.element) copyElements(r, w, map)
    else if (id === ID.custom) copyCustom(r, w, map, list, imports)
    else w.put(body)
    if (id !== ID.custom && r.at !== body.length && (id === ID.element || id === ID.export || id === ID.global)) throw new Error(`区画 ${id} を読み切れない`)
    out.byte(id)
    out.u(w.n)
    out.put(w.done())
  }
  return { bytes: out.done().slice(), folded: count - list.length, funcs: count }
}

function copyElements(r, w, map) {
  const n = r.u()
  w.u(n)
  for (let k = 0; k < n; k++) {
    const flag = r.u()
    w.u(flag)
    if (!(flag & 1)) {
      if (flag & 2) w.u(r.u())
      copyExpr(r, w, map)
    }
    if (flag & 3) w.byte(r.b[r.at++])
    const len = r.u()
    w.u(len)
    for (let i = 0; i < len; i++) {
      if (flag & 4) copyExpr(r, w, map)
      else w.u(map(r.u()))
    }
  }
}

/** 名前の表（name）は関数の名前だけを新しい番号で残す。ほかの区画はそのまま */
function copyCustom(r, w, map, list, imports) {
  const all = r.b
  const label = new TextDecoder().decode(r.bytes(r.u()))
  if (label !== 'name') return w.put(all)
  w.put(all.subarray(0, r.at))
  while (r.at < all.length) {
    const sub = r.b[r.at++]
    const end = r.u() + r.at
    if (sub === 1) {
      const names = new Map()
      for (let k = r.u(); k > 0; k--) {
        const t = r.u()
        const text = r.bytes(r.u())
        if (!names.has(map(t))) names.set(map(t), text)
      }
      const one = new Writer(1 << 20)
      const sorted = [...names].filter(([t]) => t < imports + list.length).sort((a, b) => a[0] - b[0])
      one.u(sorted.length)
      for (const [t, text] of sorted) {
        one.u(t)
        one.u(text.length)
        one.put(text)
      }
      w.byte(1)
      w.u(one.n)
      w.put(one.done())
    }
    r.at = end
  }
}
