<script lang="ts">
  // 配色の色見本の帯（文書 3 の F8 の 7）。用意した配色と、ブラウザに保存した自分の配色を帯で並べ、押して選ぶ（名前の一覧にしない）。
  // 「✎ 作る・変える」で、今の配色から始める色の止まりの編集を、帯のすぐ下に開く（押しても帯とこのボタンの位置は動かない）
  // 止まりの位置の欄には a などのパラメータの式も書ける（文書 20 の PF3。鍵は `${fieldPrefix}.stop.${番号}`。並べ直すと式も同じ止まりに付いていく）
  import ColorPicker from './ColorPicker.svelte'
  import EditableValue from './EditableValue.svelte'
  import { sortStops, stopKey, type ItemFieldHost } from './fieldExprs'
  import {
    PALETTE_KINDS,
    PALETTE_PRESETS,
    loadPalettes,
    onPalettesChange,
    removePalette,
    sameSpec,
    savePalette,
    specGradient,
    specName,
    specStops,
    stopsColor,
    type SavedPalette,
  } from './fractalColor'
  import type { PaletteSpec, PaletteStop } from './types'

  let {
    value,
    label,
    onChange,
    fields,
    fieldPrefix,
    grouped = false,
  }: {
    /** 今の配色（用意した名前か、自分で作った止まり） */
    value: PaletteSpec
    /** 読み上げの名前（「外側の配色」など） */
    label: string
    onChange: (spec: PaletteSpec) => void
    /** 止まりの位置の欄の式（式の ⚙ の欄の持ち主。文書 20 の PF3） */
    fields?: ItemFieldHost
    /** 止まりの欄の鍵の頭（FractalOptions の配色の名前: 'palette'・'insidePalette'・'divergePalette'）。無ければ式は書けない */
    fieldPrefix?: string
    /** 種類（大きさ・正負・一周・多色）ごとに分けて並べる */
    grouped?: boolean
  } = $props()

  let saved = $state<SavedPalette[]>(loadPalettes())
  $effect(() => onPalettesChange(() => (saved = loadPalettes())))

  let editing = $state(false)
  let name = $state('')
  let message = $state('')

  const stops = $derived(specStops(value))
  const savedName = $derived(typeof value === 'object' ? saved.find((s) => sameSpec(value, s))?.name : undefined)

  const hex2 = (v: number) => Math.round(Math.min(1, Math.max(0, v)) * 255).toString(16).padStart(2, '0')

  /**
   * 止まりを変えて、自分の配色にする（名前は残す）。from[i] は next[i] が前の何番目の止まりか（足した止まりは −1。無ければ同じ番号）。
   * 並べ直して番号が変わった・消えた止まりの欄の式は、鍵を付け替える・外す（式が別の止まりを動かさないように）
   */
  function setStops(next: PaletteStop[], from: number[] = next.map((_, i) => i)) {
    const clamped = next.map(([p, c]) => [Math.min(1, Math.max(0, p)), c] as PaletteStop)
    const { stops: sorted, moves } = sortStops(fieldPrefix ?? '', clamped, from, stops.length)
    if (fields && fieldPrefix && Object.keys(moves).length > 0) fields.move(moves)
    message = ''
    onChange(typeof value === 'object' && value.name ? { name: value.name, stops: sorted } : { stops: sorted })
  }

  /** 別の配色を選んだ: 止まりの欄の式は全部外す（前の配色の止まりの式で、選んだ配色を変えない） */
  function choose(spec: PaletteSpec) {
    if (fields && fieldPrefix) fields.move(Object.fromEntries(stops.map((_, k) => [stopKey(fieldPrefix, k), null])))
    onChange(spec)
  }

  /**
   * 止まり k の位置の欄の props。式を書いたときは、先に今の配色をこの式の配色として書く（用意した名前・既定・ほかの配色を借りている
   * 内側の配色なら、今の止まりで自分の配色にする。App は式の値を、この式の FractalOptions に書いた配色の止まりに入れる）
   */
  function stopField(k: number) {
    if (!fields || !fieldPrefix) return {}
    const p = fields.props(stopKey(fieldPrefix, k))
    return {
      ...p,
      onExpr: p.onExpr
        ? (l: string | null) => {
            if (l !== null) onChange(typeof value === 'object' ? value : { stops: stops.map(([q, c]) => [q, c] as PaletteStop) })
            p.onExpr?.(l)
          }
        : undefined,
    }
  }
  const stopBound = (k: number) => !!fields && !!fieldPrefix && fields.props(stopKey(fieldPrefix, k)).expr !== undefined

  /** いちばん広い間の真ん中に、そこの色で止まりを足す（数の上限は置かない） */
  function addStop() {
    let k = 0
    for (let i = 1; i < stops.length - 1; i++) if (stops[i + 1][0] - stops[i][0] > stops[k + 1][0] - stops[k][0]) k = i
    const p = (stops[k][0] + stops[k + 1][0]) / 2
    const c = stopsColor(stops, p)
    setStops([...stops, [p, `#${c.map(hex2).join('')}`]], [...stops.map((_, i) => i), -1])
  }

  function save() {
    const n = name.trim() || (typeof value === 'object' && value.name) || `自分の配色 ${saved.length + 1}`
    const err = savePalette({ name: n, stops })
    message = err ?? `「${n}」をブラウザに保存しました（どのグラフの ⚙ でも選べます）`
    if (!err) onChange({ name: n, stops })
  }

  function openEditor() {
    editing = !editing
    name = typeof value === 'object' ? (value.name ?? '') : ''
    message = ''
  }
</script>

<div class="strip" role="group" aria-label={label}>
  {#each grouped ? PALETTE_KINDS : [null] as g (g?.kind ?? '')}
  {#if g}<span class="kind" title={g.hint}>{g.name}</span>{/if}
  {#each PALETTE_PRESETS.filter((p) => !g || (p.kind ?? 'many') === g.kind) as p (p.id)}
    <button
      type="button"
      class="swatch"
      class:on={sameSpec(value, p.id)}
      style:background={specGradient(p.id)}
      title={p.name}
      aria-label="{label}: {p.name}"
      aria-pressed={sameSpec(value, p.id)}
      onclick={() => choose(p.id)}
    ></button>
  {/each}
  {/each}
  {#if grouped && saved.length > 0}<span class="kind">自分の</span>{/if}
  {#each saved as p (p.name)}
    <button
      type="button"
      class="swatch mine"
      class:on={sameSpec(value, p)}
      style:background={specGradient(p)}
      title="{p.name}（自分の配色）"
      aria-label="{label}: {p.name}（自分の配色）"
      aria-pressed={sameSpec(value, p)}
      onclick={() => choose({ name: p.name, stops: p.stops })}
    ></button>
  {/each}
  <button type="button" class="edit" class:on={editing} aria-expanded={editing} onclick={openEditor}>✎ 作る・変える</button>
</div>
<p class="now">{value === '' ? 'この図のはじめの色' : specName(value)}{typeof value === 'object' && !savedName ? '（この式だけ）' : ''}</p>
{#if editing}
  <div class="editor">
    <div class="bar" style:background={specGradient(value === 'hue' ? { stops } : value)}></div>
    {#each stops as s, k (k)}
      <div class="stop">
        <input
          type="range"
          min="0"
          max="1"
          step="0.001"
          value={s[0]}
          disabled={stopBound(k)}
          title={stopBound(k) ? '欄に式を書いています（欄に数を書くと式が外れます）' : undefined}
          aria-label="止まり {k + 1} の位置"
          oninput={(e) => setStops(stops.map((t, j) => (j === k ? [e.currentTarget.valueAsNumber, t[1]] : t)))}
        />
        <!-- 位置の欄（文書 20 の PF3。もとは端末の数字キーボードの欄。0〜1 にそろえる） -->
        <EditableValue
          chars={4}
          value={Number(s[0].toFixed(3))}
          label="止まり {k + 1} の位置（0〜1）"
          min={0}
          max={1}
          onChange={(v) => setStops(stops.map((t, j) => (j === k ? [v, t[1]] : t)))}
          {...stopField(k)}
        />
        <ColorPicker value={s[1]} onChange={(c) => setStops(stops.map((t, j) => (j === k ? [t[0], c] : t)))} />
        <button
          type="button"
          class="del"
          disabled={stops.length <= 2}
          aria-label="止まり {k + 1} を消す"
          onclick={() => setStops(stops.filter((_, j) => j !== k), stops.map((_, j) => j).filter((j) => j !== k))}>✕</button
        >
      </div>
    {/each}
    <div class="row">
      <button type="button" onclick={addStop}>＋ 止まりを足す</button>
      <span class="count">{stops.length} 個</span>
    </div>
    <div class="row">
      <input class="name" type="text" placeholder="名前（例: 私の青）" bind:value={name} aria-label="自分の配色の名前" />
      <button type="button" onclick={save}>ブラウザに保存</button>
      {#if savedName}
        <button type="button" onclick={() => { removePalette(savedName); message = `「${savedName}」を棚から消しました（この式の色はそのまま）` }}>棚から消す</button>
      {/if}
    </div>
    <p class="hint">
      {message ||
        '色の止まりを足す・消す・動かす・色を選ぶと、この式の配色になります（グラフの保存・共有リンクには配色の中身が入ります）。保存すると、どのグラフの ⚙ でも帯から選べます'}
    </p>
  </div>
{/if}

<style>
  .strip {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    align-items: center;
  }
  .kind {
    flex: 1 0 100%;
    margin-top: 2px;
    font-size: 11px;
    color: var(--muted);
  }
  .swatch {
    width: 44px;
    height: 16px;
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 3px;
    cursor: pointer;
  }
  .swatch.on {
    outline: 2px solid var(--accent, #2d70b3);
    outline-offset: 1px;
  }
  .swatch.mine {
    border-style: dashed;
  }
  .edit {
    font: inherit;
    font-size: 12px;
    padding: 1px 6px;
  }
  .edit.on {
    background: var(--hover, #eef);
  }
  .now {
    margin: 2px 0 0;
    font-size: 11px;
    color: var(--muted);
  }
  .editor {
    display: grid;
    gap: 4px;
    margin: 4px 0;
    padding: 6px;
    border: 1px solid var(--border);
    border-radius: 4px;
  }
  .bar {
    height: 14px;
    border-radius: 3px;
    border: 1px solid var(--border-strong);
  }
  .stop {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 4.2em auto auto;
    align-items: center;
    gap: 6px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .name {
    min-width: 0;
    flex: 1 1 8em;
  }
  .count {
    font-size: 11px;
    color: var(--muted);
  }
  .del {
    padding: 0 6px;
  }
  .hint {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
  }
</style>
