<script lang="ts">
  // 2D の断面の平面のボタンと、位置のスライダー・▶（往復）・速さ・⟲（文書 10 の SL2。2.4・D7・D14）。
  // 平面のボタンは、今の軸の名前で「xy」「yz」「zx」。投影のときは平面のボタンだけ出す。
  // スライダーは刻みを付けない（step="any"。表示する数だけ丸める）。数は押して書き換えられる（範囲の外の値も入れられる）。
  // 切り口では、面の傾き θ・φ のスライダーと ▶（θ の往復）・⟲、面の式の欄（文書 10 の SL10・D17）も出す。
  // 切り口では、平面のボタンの左に座標系を選ぶ欄（文書 10 の SL12）: 座標系を選ぶと、平面のボタンは「r 一定」など固定する座標になり、
  // 横と奥の入れ替え ⇄ を出す。傾き・面の式の欄は出さない（D20）。
  // 座標面では、位置のスライダーの下にゆがみの 1 行（どの量が正しいか）、長さを保って開ける面（円柱）では ⇄ の横に「長さで開く」（文書 10 の SL13・D24）
  import EditableValue from './EditableValue.svelte'
  import FieldExprLine from './FieldExprLine.svelte'
  import type { FieldHost } from './fieldExprs'
  import { FLAT_PLAY_SECONDS, FLAT_SPEEDS, planeName, type FlatPlane } from './flatSlice'

  interface Props {
    /** 設定の（横, 奥, 縦）の座標の名前（表示用に整えたもの） */
    names: [string, string, string]
    plane: FlatPlane
    /** 今の平面の位置と、その範囲（垂直な座標の設定の箱の範囲） */
    pos: number
    range: [number, number]
    /** 切り口か（投影なら平面のボタンだけ） */
    slice: boolean
    playing: boolean
    speed: number
    onPlane: (p: FlatPlane) => void
    onPos: (c: number) => void
    onPlay: () => void
    onSpeed: (s: number) => void
    onReset: () => void
    /** 傾きと面の式の欄を出すか（切り口のときだけ。投影は縦の向きに押しつぶすので傾けない） */
    tiltShown: boolean
    /** 面の傾き [θ, φ]（度。SL10）と、その ▶（θ を 0〜90° で往復） */
    tilt: [number, number]
    tiltPlaying: boolean
    onTilt: (t: [number, number]) => void
    onTiltPlay: () => void
    onTiltReset: () => void
    /** 面の式の欄に出す文字（書いた式、無ければ今の面の式）と、それが書いた式か（違えば灰色） */
    planeText: string
    planeTextUser: boolean
    /** 面の式の誤り（欄の下に出す。無ければ空） */
    planeError: string
    onPlaneText: (text: string) => void
    /** 座標面で切る座標系の候補（SL12。無ければ欄を出さない） */
    coordOptions?: { id: number; name: string }[]
    /** 選んだ座標系（null なら直交座標 = 平面で切る） */
    coordId?: number | null
    /** 座標系を選んだ（'new' は「曲面を書く…」） */
    onCoord?: (id: number | null | 'new') => void
    /** 座標面のとき: 座標系の座標の名前（座標系の順。表示用）。平面のボタンは「名前 一定」 */
    coordNames?: [string, string, string] | null
    /** 横と奥を入れ替えているか（⇄）と、入れ替える */
    swapped?: boolean
    onSwap?: () => void
    /** 位置の欄の下に出す説明（「この曲面は a によりません」など。無ければ空） */
    note?: string
    /** ⟲ で戻す位置（座標面なら範囲の中ほど。無ければ 0） */
    resetTo?: number
    /** 座標面のゆがみの 1 行（SL13。無ければ空） */
    distortion?: string
    /** 「長さで開く」を出すか（長さを保って開ける面のとき）と、入か・切り替える */
    unrollShown?: boolean
    unrolled?: boolean
    onUnroll?: () => void
    /** 狭い画面（スマホ）か。傾き・面の式の 2 行を畳み、位置の行の ∠ で開く（グラフを覆わないように） */
    compact?: boolean
    /**
     * 位置の欄に書いた式（文書 20 の PF1。鍵は 'pos'。App が今の平面・座標面の鍵に直す）。式の間は、位置のスライダーと ▶ を使えなくする
     * （つまみは値に付いていく）。⟲・欄に数を書くと式が外れる
     */
    fields?: FieldHost
  }
  let {
    names, plane, pos, range, slice, playing, speed, onPlane, onPos, onPlay, onSpeed, onReset,
    tiltShown, tilt, tiltPlaying, onTilt, onTiltPlay, onTiltReset, planeText, planeTextUser, planeError, onPlaneText,
    coordOptions = [], coordId = null, onCoord, coordNames = null, swapped = false, onSwap, note = '', resetTo = 0,
    distortion = '', unrollShown = false, unrolled = false, onUnroll, compact = false, fields,
  }: Props = $props()
  const posField = $derived(fields?.of('pos'))
  const posByExpr = $derived(posField?.expr !== undefined)
  /** 狭い画面で、傾き・面の式の 2 行を開いているか（広い画面では常に出す） */
  let tiltOpen = $state(false)
  const tiltRows = $derived(tiltShown && (!compact || tiltOpen || planeError !== ''))
  const tilted = $derived(tilt[0] !== 0 || tilt[1] !== 0)

  const PLANES: FlatPlane[] = [2, 0, 1]
  /** 垂直な座標の名前（「z = 0.50」の z。座標面なら固定した座標の名前「r = 1.50」） */
  const normal = $derived(coordNames ? coordNames[plane] : names[plane])
  /** 座標面の平面のボタンの順（座標系の順） */
  const COORD_PLANES: FlatPlane[] = [0, 1, 2]
  /** 表示する数の桁: 範囲の 1/1000 ほど（数だけ丸める。位置そのものは丸めない） */
  const digits = $derived(Math.max(0, Math.min(6, Math.ceil(-Math.log10(Math.max(1e-9, (range[1] - range[0]) / 1000))))))
  const show = (v: number) => (Math.abs(v) < 1e-12 ? 0 : v).toFixed(digits)
  const deg = (v: number) => `${(Math.abs(v) < 0.05 ? 0 : v).toFixed(1)}°`
  /** 面の式の欄を書いている間の文字（書いていなければ null。出す文字は planeText） */
  let editing = $state<string | null>(null)
  const nextSpeed = $derived(FLAT_SPEEDS[(FLAT_SPEEDS.indexOf(speed as (typeof FLAT_SPEEDS)[number]) + 1) % FLAT_SPEEDS.length])
</script>

<div class="flat-slice" class:compact role="group" aria-label="2D の断面">
  <div class="plane-row">
    {#if slice && onCoord && (coordOptions.length > 0 || coordId !== null)}
      <select class="coord" aria-label="切る面の座標系" title="平面（直交座標）で切るか、座標系の座標面（r = 一定 など）で切るか"
        value={coordId === null ? '' : String(coordId)}
        onchange={(e) => {
          const v = e.currentTarget.value
          onCoord(v === '' ? null : v === 'new' ? 'new' : Number(v))
        }}>
        <option value="">直交座標</option>
        {#each coordOptions as c (c.id)}
          <option value={String(c.id)}>{c.name}</option>
        {/each}
        <option value="new">曲面を書く…</option>
      </select>
    {/if}
    <div class="planes" role="radiogroup" aria-label="断面の平面">
      {#if coordNames}
        {#each COORD_PLANES as p (p)}
          <button role="radio" aria-checked={plane === p} class:selected={plane === p}
            title="座標面 {coordNames[p]} = 一定で切る"
            onclick={() => onPlane(p)}>{coordNames[p]} 一定</button>
        {/each}
      {:else}
        {#each PLANES as p (p)}
          <button role="radio" aria-checked={plane === p} class:selected={plane === p}
            title="{planeName(names, p)} 平面（{names[p]} = 一定）で{slice ? '切る' : '見る'}"
            onclick={() => onPlane(p)}>{planeName(names, p)}</button>
        {/each}
      {/if}
    </div>
    {#if coordNames && onSwap}
      <button class="mini swap" class:on={swapped} onclick={onSwap} aria-label="横と奥を入れ替える"
        title="横と奥の座標を入れ替える">⇄</button>
    {/if}
    {#if coordNames && unrollShown && onUnroll}
      <button class="mini unroll" class:on={unrolled} onclick={onUnroll} aria-pressed={unrolled}
        title="横・奥を長さの倍率で伸ばして、面を長さを保ったまま平らに開く（目盛りが長さになる）">長さで開く</button>
    {/if}
  </div>
  {#if slice}
    <div class="pos">
      <span class="value">
        <EditableValue value={pos} prefix="{normal} = " chars={Math.max(4, show(range[0]).length, show(range[1]).length)} format={show} label="断面の位置 {normal}" onChange={onPos}
          expr={posField?.expr} onExpr={posField?.onExpr} exprState={posField?.state} />
      </span>
      <input
        type="range"
        min={range[0]}
        max={range[1]}
        step="any"
        value={pos}
        disabled={posByExpr}
        title={posByExpr ? '欄の式で決めています（欄に数を書くと式が外れます）' : undefined}
        aria-label="断面の位置 {normal}"
        oninput={(e) => onPos(e.currentTarget.valueAsNumber)}
      />
      <button class="mini" class:on={playing} disabled={posByExpr} onclick={onPlay}
        aria-label="断面の位置を{playing ? '止める' : '自動で動かす'}"
        title={posByExpr ? '欄の式で決めています（欄に数を書くと式が外れます）' : playing ? '止める' : `位置を自動で動かす（最小 → 最大 → 最小の往復。片道 ${FLAT_PLAY_SECONDS / speed} 秒）`}>{playing ? '❚❚' : '▶'}</button>
      <button class="mini speed" onclick={() => onSpeed(nextSpeed)}
        aria-label="再生の速さ（今 {speed} 倍）" title="再生の速さ（押すと {nextSpeed} 倍）">{speed}×</button>
      <button class="mini" disabled={pos === resetTo && !playing && !posByExpr} onclick={onReset}
        aria-label="断面の位置を {show(resetTo)} に戻す" title={posByExpr ? `式を外して ${show(resetTo)} に戻す` : `${show(resetTo)} に戻す（再生も止める）`}>⟲</button>
      {#if compact && tiltShown}
        <!-- 狭い画面: 傾き・面の式の 2 行を開く・畳む（この行の右端に置き、押しても位置が変わらない）。傾けているときは色で知らせる -->
        <button class="mini tilt-toggle" class:on={tiltOpen} class:tilted={tilted && !tiltOpen} aria-expanded={tiltOpen}
          aria-label="面の傾きと面の式を{tiltOpen ? '畳む' : '出す'}"
          title={tiltOpen ? '傾き・面の式を畳む' : `傾き・面の式を出す${tilted ? `（今 θ ${deg(tilt[0])}・φ ${deg(tilt[1])}）` : ''}`}
          onclick={() => (tiltOpen = !tiltOpen)}>∠</button>
      {/if}
    </div>
    {#if tiltRows}
    <div class="pos tilt">
      <span class="label" title="面の傾き（{normal} の軸から倒す角度）">θ</span>
      <input type="range" min="0" max="90" step="any" value={tilt[0]} aria-label="面の傾き θ"
        oninput={(e) => onTilt([e.currentTarget.valueAsNumber, tilt[1]])} />
      <span class="deg">{deg(tilt[0])}</span>
      <span class="label" title="倒す向き（横の軸から測る）">φ</span>
      <input type="range" min="-180" max="180" step="any" value={tilt[1]} aria-label="面の傾きの向き φ"
        oninput={(e) => onTilt([tilt[0], e.currentTarget.valueAsNumber])} />
      <span class="deg">{deg(tilt[1])}</span>
      <button class="mini" class:on={tiltPlaying} onclick={onTiltPlay}
        aria-label="面の傾きを{tiltPlaying ? '止める' : '自動で動かす'}"
        title={tiltPlaying ? '止める' : `傾き θ を自動で動かす（0° → 90° → 0° の往復。片道 ${FLAT_PLAY_SECONDS / speed} 秒）`}>{tiltPlaying ? '❚❚' : '▶'}</button>
      <button class="mini" disabled={tilt[0] === 0 && tilt[1] === 0 && !tiltPlaying} onclick={onTiltReset}
        aria-label="面の傾きを 0 に戻す" title="傾きを 0 に戻す（{planeName(names, plane)} 平面に平行。再生も止める）">⟲</button>
    </div>
    <div class="pos plane-text">
      <span class="label">面</span>
      <input
        type="text"
        class:auto={!planeTextUser && editing === null}
        value={editing ?? planeText}
        spellcheck="false"
        aria-label="面の式（1 次式。例: x+y+z=0）"
        title="面を 1 次式で書いて Enter（例: x+y+z=0、2x-z=1、x=y）"
        onfocus={(e) => (editing = planeTextUser ? planeText : e.currentTarget.value)}
        oninput={(e) => (editing = e.currentTarget.value)}
        onblur={() => (editing = null)}
        onkeydown={(e) => {
          if (e.key === 'Enter') {
            onPlaneText(e.currentTarget.value)
            editing = null
            e.currentTarget.blur()
          } else if (e.key === 'Escape') {
            editing = null
            e.currentTarget.blur()
          }
        }}
      />
    </div>
    {#if planeError}
      <div class="plane-error" role="alert">{planeError}</div>
    {/if}
    {/if}
    <!-- 位置を式で決めているときの値と誤り（文書 20 の D4・D5）。操作の行より下なので、出入りしても位置・傾き・面の式の欄は動かない -->
    {#if fields && posField && posByExpr}
      <div class="field-row"><FieldExprLine label="{normal} の位置" latex={posField.expr ?? ''} state={posField.state} onAddSlider={fields.onAddSlider} /></div>
    {/if}
    {#if note}
      <div class="note">{note}</div>
    {/if}
    {#if distortion}
      <div class="note distortion" title="2D の図の長さ・角度・面積が、曲面の上の本当の値と同じか（地図の図法と同じ考え方）">{distortion}</div>
    {/if}
  {/if}
</div>

<style>
  .plane-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  select.coord {
    font: inherit;
    font-size: 12px;
    padding: 3px 4px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
    color: inherit;
  }
  .note {
    font-size: 12px;
    color: var(--muted, #888);
    background: var(--panel);
    padding: 2px 6px;
    border-radius: 6px;
  }
  .flat-slice {
    position: fixed;
    top: 100px;
    right: 12px;
    z-index: 5;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 6px;
  }
  .planes {
    display: flex;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    overflow: hidden;
    background: var(--panel);
  }
  .planes button {
    padding: 6px 10px;
    border: none;
    background: none;
    color: var(--muted);
    font-size: 13px;
    font-weight: 600;
    font-style: italic;
    cursor: pointer;
  }
  .planes button.selected {
    background: var(--hover);
    color: var(--text);
  }
  .pos {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel);
  }
  .pos input[type='range'] {
    width: 180px;
  }
  .tilt input[type='range'] {
    width: 84px;
  }
  .label {
    font: italic 600 12px 'Times New Roman', serif;
    color: var(--muted);
  }
  .deg {
    font: 11px var(--mono);
    color: var(--text);
    min-width: 42px;
    text-align: right;
  }
  .plane-text input {
    width: 230px;
    padding: 2px 6px;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    background: var(--bg);
    color: var(--text);
    font: 12px var(--mono);
  }
  .plane-text input.auto {
    color: var(--muted);
  }
  .field-row {
    max-width: 300px;
    padding: 0 8px 2px;
    border-radius: 6px;
    background: var(--panel);
  }
  .plane-error {
    max-width: 300px;
    padding: 3px 8px;
    border-radius: 6px;
    background: var(--panel);
    color: #c0392b;
    font-size: 12px;
  }
  .value {
    font: 12px var(--mono);
    color: var(--text);
  }
  .mini {
    min-width: 24px;
    height: 22px;
    padding: 0 3px;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    background: var(--bg);
    color: var(--muted);
    font-size: 10px;
    cursor: pointer;
  }
  .mini.tilt-toggle {
    font-size: 13px;
  }
  .mini.tilt-toggle.tilted {
    border-color: #2d70b3;
    color: #2d70b3;
  }
  /* 狭い画面: スライダーと面の式の欄を短くして、グラフを覆う幅を減らす */
  .flat-slice.compact {
    right: 8px;
    gap: 4px;
  }
  .compact .pos {
    padding: 2px 6px;
    gap: 4px;
  }
  .compact .pos input[type='range'] {
    width: 110px;
  }
  .compact .tilt input[type='range'] {
    width: 64px;
  }
  .compact .plane-text input {
    width: 170px;
  }
  .mini.speed {
    min-width: 30px;
  }
  .mini.unroll {
    padding: 0 6px;
    font-size: 11px;
  }
  .mini.on {
    background: #2d70b3;
    border-color: #2d70b3;
    color: #fff;
  }
  .mini:disabled {
    opacity: 0.35;
    cursor: default;
  }
</style>
