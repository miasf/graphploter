// テスト用: GLSL の小さな部分集合を、そのまま JS の数で計算する（文書 10 の SL3。valueColor.test.ts で、GLSL と JS の色が同じかを
// GPU なしで確かめる）。画面の描画には使わない。
//
// 扱えるもの: 関数の定義（引数は値渡し。out は無し）、float・int・bool・vec2〜4 の宣言（const・1 行に複数・初期値なし）、
// 代入（= += -= *= /=。名前と、名前.成分への代入）、if・else・for・return、三項演算子、|| && ! == != < > <= >=、+ − * /、
// 成分の取り出し（.x .yz .rgb など）、組み込み関数（vecN・float・int・abs・sign・floor・fract・min・max・clamp・mix・step・
// smoothstep・pow・sqrt・exp・log・sin・cos・atan・dot・length・any・all・lessThan・greaterThan・lessThanEqual・greaterThanEqual）。
// ベクトルとスカラーの演算は、スカラーを各成分に広げる。数は JS の倍精度（GPU の 32 ビットではない）

type Val = number | number[]

type Expr =
  | { k: 'num'; v: number }
  | { k: 'var'; name: string }
  | { k: 'call'; name: string; args: Expr[] }
  | { k: 'member'; obj: Expr; sw: string }
  | { k: 'un'; op: string; a: Expr }
  | { k: 'bin'; op: string; a: Expr; b: Expr }
  | { k: 'cond'; c: Expr; a: Expr; b: Expr }
  | { k: 'assign'; op: string; target: Expr; v: Expr }
  | { k: 'post'; op: string; target: Expr }

type Stmt =
  | { k: 'decl'; items: { name: string; init?: Expr; type: string }[] }
  | { k: 'expr'; e: Expr }
  | { k: 'if'; c: Expr; a: Stmt; b?: Stmt }
  | { k: 'for'; init?: Stmt; c?: Expr; step?: Expr; body: Stmt }
  | { k: 'return'; e?: Expr }
  | { k: 'block'; body: Stmt[] }

type Fn = { params: string[]; body: Stmt }

const TYPES = new Set(['float', 'int', 'bool', 'vec2', 'vec3', 'vec4', 'void'])

function tokenize(src: string): string[] {
  const out: string[] = []
  const re = /\s+|\/\/[^\n]*|\/\*[\s\S]*?\*\/|(\d+\.?\d*(?:[eE][+-]?\d+)?|\.\d+(?:[eE][+-]?\d+)?)|([A-Za-z_]\w*)|(\+\+|--|\+=|-=|\*=|\/=|==|!=|<=|>=|&&|\|\||[-+*/<>=!?:;,(){}.\[\]])/y
  let i = 0
  while (i < src.length) {
    re.lastIndex = i
    const m = re.exec(src)
    if (!m) throw new Error(`GLSL の字句が読めない: ${src.slice(i, i + 20)}`)
    i = re.lastIndex
    const t = m[1] ?? m[2] ?? m[3]
    if (t !== undefined) out.push(t)
  }
  return out
}

class Parser {
  private i = 0
  private t: string[]
  constructor(t: string[]) {
    this.t = t
  }
  peek(o = 0) {
    return this.t[this.i + o]
  }
  next() {
    return this.t[this.i++]
  }
  eat(s: string) {
    if (this.t[this.i] !== s) throw new Error(`GLSL: ${s} が要る所に ${this.t[this.i]}`)
    this.i++
  }
  done() {
    return this.i >= this.t.length
  }

  program(): Map<string, Fn> {
    const fns = new Map<string, Fn>()
    while (!this.done()) {
      this.next() // 返す型
      const name = this.next()
      this.eat('(')
      const params: string[] = []
      while (this.peek() !== ')') {
        if (this.peek() === 'in' || this.peek() === 'const') this.next()
        this.next() // 型
        params.push(this.next())
        if (this.peek() === ',') this.next()
      }
      this.eat(')')
      fns.set(name, { params, body: this.block() })
    }
    return fns
  }

  block(): Stmt {
    this.eat('{')
    const body: Stmt[] = []
    while (this.peek() !== '}') body.push(this.stmt())
    this.eat('}')
    return { k: 'block', body }
  }

  stmt(): Stmt {
    const t = this.peek()
    if (t === '{') return this.block()
    if (t === 'if') {
      this.next()
      this.eat('(')
      const c = this.expr()
      this.eat(')')
      const a = this.stmt()
      if (this.peek() === 'else') {
        this.next()
        return { k: 'if', c, a, b: this.stmt() }
      }
      return { k: 'if', c, a }
    }
    if (t === 'for') {
      this.next()
      this.eat('(')
      const init = this.peek() === ';' ? undefined : this.simple()
      this.eat(';')
      const c = this.peek() === ';' ? undefined : this.expr()
      this.eat(';')
      const step = this.peek() === ')' ? undefined : this.expr()
      this.eat(')')
      return { k: 'for', init, c, step, body: this.stmt() }
    }
    if (t === 'return') {
      this.next()
      const e = this.peek() === ';' ? undefined : this.expr()
      this.eat(';')
      return { k: 'return', e }
    }
    const s = this.simple()
    this.eat(';')
    return s
  }

  /** 宣言か式（; は含まない） */
  simple(): Stmt {
    if (this.peek() === 'const') this.next()
    if (TYPES.has(this.peek()) && /^[A-Za-z_]/.test(this.peek(1) ?? '')) {
      const type = this.next()
      const items: { name: string; init?: Expr; type: string }[] = []
      for (;;) {
        const name = this.next()
        let init: Expr | undefined
        if (this.peek() === '=') {
          this.next()
          init = this.cond()
        }
        items.push({ name, init, type })
        if (this.peek() !== ',') break
        this.next()
      }
      return { k: 'decl', items }
    }
    return { k: 'expr', e: this.expr() }
  }

  expr(): Expr {
    const left = this.cond()
    const op = this.peek()
    if (op === '=' || op === '+=' || op === '-=' || op === '*=' || op === '/=') {
      this.next()
      return { k: 'assign', op, target: left, v: this.expr() }
    }
    return left
  }

  cond(): Expr {
    const c = this.binary(0)
    if (this.peek() !== '?') return c
    this.next()
    const a = this.expr()
    this.eat(':')
    return { k: 'cond', c, a, b: this.cond() }
  }

  private static LEVELS = [['||'], ['&&'], ['==', '!='], ['<', '>', '<=', '>='], ['+', '-'], ['*', '/']]

  binary(level: number): Expr {
    if (level >= Parser.LEVELS.length) return this.unary()
    let a = this.binary(level + 1)
    while (Parser.LEVELS[level].includes(this.peek())) {
      const op = this.next()
      a = { k: 'bin', op, a, b: this.binary(level + 1) }
    }
    return a
  }

  unary(): Expr {
    const t = this.peek()
    if (t === '-' || t === '+' || t === '!') {
      this.next()
      return { k: 'un', op: t, a: this.unary() }
    }
    if (t === '++' || t === '--') {
      this.next()
      return { k: 'assign', op: t === '++' ? '+=' : '-=', target: this.unary(), v: { k: 'num', v: 1 } }
    }
    return this.postfix()
  }

  postfix(): Expr {
    let e = this.primary()
    for (;;) {
      const t = this.peek()
      if (t === '.') {
        this.next()
        e = { k: 'member', obj: e, sw: this.next() }
      } else if (t === '++' || t === '--') {
        this.next()
        e = { k: 'post', op: t, target: e }
      } else return e
    }
  }

  primary(): Expr {
    const t = this.next()
    if (t === '(') {
      const e = this.expr()
      this.eat(')')
      return e
    }
    if (/^[\d.]/.test(t)) return { k: 'num', v: Number(t) }
    if (t === 'true' || t === 'false') return { k: 'num', v: t === 'true' ? 1 : 0 }
    if (this.peek() === '(') {
      this.next()
      const args: Expr[] = []
      while (this.peek() !== ')') {
        args.push(this.expr())
        if (this.peek() === ',') this.next()
      }
      this.eat(')')
      return { k: 'call', name: t, args }
    }
    return { k: 'var', name: t }
  }
}

const SWIZ: Record<string, number> = { x: 0, y: 1, z: 2, w: 3, r: 0, g: 1, b: 2, a: 3, s: 0, t: 1, p: 2, q: 3 }

/** 成分ごとの計算（スカラーは広げる） */
function zip(a: Val, b: Val, f: (x: number, y: number) => number): Val {
  if (typeof a === 'number' && typeof b === 'number') return f(a, b)
  const n = typeof a === 'number' ? (b as number[]).length : a.length
  const at = (v: Val, i: number) => (typeof v === 'number' ? v : v[i])
  return Array.from({ length: n }, (_, i) => f(at(a, i), at(b, i)))
}
const map1 = (a: Val, f: (x: number) => number): Val => (typeof a === 'number' ? f(a) : a.map(f))
const map3 = (a: Val, b: Val, c: Val, f: (x: number, y: number, z: number) => number): Val => {
  const n = [a, b, c].map((v) => (typeof v === 'number' ? 0 : v.length)).reduce((p, q) => Math.max(p, q), 0)
  const at = (v: Val, i: number) => (typeof v === 'number' ? v : v[i])
  return n === 0 ? f(a as number, b as number, c as number) : Array.from({ length: n }, (_, i) => f(at(a, i), at(b, i), at(c, i)))
}
const flat = (args: Val[]): number[] => args.flatMap((v) => (typeof v === 'number' ? [v] : v))
const vec = (n: number) => (args: Val[]) => {
  const f = flat(args)
  return f.length === 1 ? Array(n).fill(f[0]) : f.slice(0, n)
}
const num = (v: Val) => (typeof v === 'number' ? v : v[0])

const BUILTINS: Record<string, (a: Val[]) => Val> = {
  vec2: vec(2),
  vec3: vec(3),
  vec4: vec(4),
  float: (a) => num(a[0]),
  int: (a) => Math.trunc(num(a[0])),
  bool: (a) => (num(a[0]) ? 1 : 0),
  abs: (a) => map1(a[0], Math.abs),
  sign: (a) => map1(a[0], Math.sign),
  floor: (a) => map1(a[0], Math.floor),
  fract: (a) => map1(a[0], (x) => x - Math.floor(x)),
  sqrt: (a) => map1(a[0], Math.sqrt),
  exp: (a) => map1(a[0], Math.exp),
  log: (a) => map1(a[0], Math.log),
  sin: (a) => map1(a[0], Math.sin),
  cos: (a) => map1(a[0], Math.cos),
  atan: (a) => (a.length === 2 ? zip(a[0], a[1], Math.atan2) : map1(a[0], Math.atan)),
  min: (a) => zip(a[0], a[1], Math.min),
  max: (a) => zip(a[0], a[1], Math.max),
  pow: (a) => zip(a[0], a[1], Math.pow),
  step: (a) => zip(a[0], a[1], (e, x) => (x < e ? 0 : 1)),
  clamp: (a) => map3(a[0], a[1], a[2], (x, lo, hi) => Math.min(Math.max(x, lo), hi)),
  mix: (a) => map3(a[0], a[1], a[2], (x, y, t) => x * (1 - t) + y * t),
  smoothstep: (a) =>
    map3(a[0], a[1], a[2], (e0, e1, x) => {
      const t = Math.min(Math.max((x - e0) / (e1 - e0), 0), 1)
      return t * t * (3 - 2 * t)
    }),
  dot: (a) => flat([zip(a[0], a[1], (x, y) => x * y)]).reduce((p, q) => p + q, 0),
  length: (a) => Math.sqrt(flat([a[0]]).reduce((p, q) => p + q * q, 0)),
  any: (a) => (flat([a[0]]).some((v) => v !== 0) ? 1 : 0),
  all: (a) => (flat([a[0]]).every((v) => v !== 0) ? 1 : 0),
  lessThan: (a) => zip(a[0], a[1], (x, y) => (x < y ? 1 : 0)),
  greaterThan: (a) => zip(a[0], a[1], (x, y) => (x > y ? 1 : 0)),
  lessThanEqual: (a) => zip(a[0], a[1], (x, y) => (x <= y ? 1 : 0)),
  greaterThanEqual: (a) => zip(a[0], a[1], (x, y) => (x >= y ? 1 : 0)),
}

class Return {
  v: Val | undefined
  constructor(v: Val | undefined) {
    this.v = v
  }
}

/** GLSL の関数を計算する（`call(名前, 引数)`）。src は関数の定義だけを並べたもの（uniform・varying・#define は無いこと） */
export function glslProgram(src: string): { call: (name: string, ...args: Val[]) => Val } {
  const fns = new Parser(tokenize(src)).program()
  const copy = (v: Val): Val => (typeof v === 'number' ? v : [...v])

  function run(name: string, args: Val[]): Val {
    const b = BUILTINS[name]
    const f = fns.get(name)
    if (f) {
      const scope = new Map<string, Val>(f.params.map((p, i) => [p, copy(args[i])]))
      try {
        exec(f.body, [scope])
      } catch (r) {
        if (r instanceof Return) return r.v ?? 0
        throw r
      }
      return 0
    }
    if (b) return b(args)
    throw new Error(`GLSL: 関数 ${name} が無い`)
  }

  function lookup(scopes: Map<string, Val>[], name: string): Map<string, Val> {
    for (let i = scopes.length - 1; i >= 0; i--) if (scopes[i].has(name)) return scopes[i]
    throw new Error(`GLSL: 名前 ${name} が無い`)
  }

  function store(scopes: Map<string, Val>[], target: Expr, v: Val) {
    if (target.k === 'var') {
      lookup(scopes, target.name).set(target.name, copy(v))
      return
    }
    if (target.k === 'member' && target.obj.k === 'var') {
      const s = lookup(scopes, target.obj.name)
      const cur = s.get(target.obj.name) as number[]
      const next = [...cur]
      const vs = flat([v])
      ;[...target.sw].forEach((c, i) => (next[SWIZ[c]] = vs.length === 1 ? vs[0] : vs[i]))
      s.set(target.obj.name, next)
      return
    }
    throw new Error('GLSL: 代入できない所')
  }

  function ev(e: Expr, scopes: Map<string, Val>[]): Val {
    switch (e.k) {
      case 'num':
        return e.v
      case 'var':
        return lookup(scopes, e.name).get(e.name) as Val
      case 'call':
        return run(
          e.name,
          e.args.map((a) => ev(a, scopes)),
        )
      case 'member': {
        const o = ev(e.obj, scopes) as number[]
        const idx = [...e.sw].map((c) => o[SWIZ[c]])
        return idx.length === 1 ? idx[0] : idx
      }
      case 'un': {
        const a = ev(e.a, scopes)
        return e.op === '-' ? map1(a, (x) => -x) : e.op === '!' ? (num(a) ? 0 : 1) : a
      }
      case 'bin': {
        if (e.op === '&&') return num(ev(e.a, scopes)) && num(ev(e.b, scopes)) ? 1 : 0
        if (e.op === '||') return num(ev(e.a, scopes)) || num(ev(e.b, scopes)) ? 1 : 0
        const a = ev(e.a, scopes)
        const b = ev(e.b, scopes)
        switch (e.op) {
          case '+':
            return zip(a, b, (x, y) => x + y)
          case '-':
            return zip(a, b, (x, y) => x - y)
          case '*':
            return zip(a, b, (x, y) => x * y)
          case '/':
            return zip(a, b, (x, y) => x / y)
          case '<':
            return num(a) < num(b) ? 1 : 0
          case '>':
            return num(a) > num(b) ? 1 : 0
          case '<=':
            return num(a) <= num(b) ? 1 : 0
          case '>=':
            return num(a) >= num(b) ? 1 : 0
          case '==':
            return flat([a]).every((v, i) => v === flat([b])[i]) ? 1 : 0
          case '!=':
            return flat([a]).every((v, i) => v === flat([b])[i]) ? 0 : 1
        }
        throw new Error(`GLSL: 演算子 ${e.op}`)
      }
      case 'cond':
        return num(ev(e.c, scopes)) ? ev(e.a, scopes) : ev(e.b, scopes)
      case 'assign': {
        const v = ev(e.v, scopes)
        const cur = e.op === '=' ? v : ev(e.target, scopes)
        const next =
          e.op === '=' ? v : zip(cur, v, (x, y) => (e.op === '+=' ? x + y : e.op === '-=' ? x - y : e.op === '*=' ? x * y : x / y))
        store(scopes, e.target, next)
        return next
      }
      case 'post': {
        const cur = ev(e.target, scopes)
        store(scopes, e.target, map1(cur, (x) => (e.op === '++' ? x + 1 : x - 1)))
        return cur
      }
    }
  }

  function exec(s: Stmt, scopes: Map<string, Val>[]): void {
    switch (s.k) {
      case 'block': {
        const inner = [...scopes, new Map<string, Val>()]
        for (const t of s.body) exec(t, inner)
        return
      }
      case 'decl':
        for (const it of s.items) {
          const zero = it.type.startsWith('vec') ? Array(Number(it.type[3])).fill(0) : 0
          scopes[scopes.length - 1].set(it.name, it.init ? copy(ev(it.init, scopes)) : zero)
        }
        return
      case 'expr':
        ev(s.e, scopes)
        return
      case 'if':
        if (num(ev(s.c, scopes))) exec(s.a, scopes)
        else if (s.b) exec(s.b, scopes)
        return
      case 'for': {
        const inner = [...scopes, new Map<string, Val>()]
        if (s.init) exec(s.init, inner)
        for (let guard = 0; !s.c || num(ev(s.c, inner)); guard++) {
          if (guard > 1e6) throw new Error('GLSL: 繰り返しが終わらない')
          exec(s.body, inner)
          if (s.step) ev(s.step, inner)
        }
        return
      }
      case 'return':
        throw new Return(s.e ? ev(s.e, scopes) : undefined)
    }
  }

  return { call: (name, ...args) => run(name, args) }
}
