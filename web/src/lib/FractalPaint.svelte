<script lang="ts">
  // フラクタルの行の ⚙ の「色」（文書 3 の F8）。塗り方・配色（色見本の帯と自分で作る配色）・写し方・内側・領域ごとの配色・塗り方ごとの項目。
  // 並びは「選ぶ項目 → 共通の項目 → 選んだ塗り方の項目（いちばん下）」。塗り方を切り替えても、上の項目と選択欄の位置は動かない（docs/ui-layout.md）
  // 数の欄には a などのパラメータの式も書ける（文書 20 の PF3。鍵は fieldExprs.ts の paint.*。値は App が今の on… と同じ道で入れる）
  import EditableValue from './EditableValue.svelte'
  import PaletteStrip from './PaletteStrip.svelte'
  import type { ItemFieldHost } from './fieldExprs'
  import { ESCAPE_PALETTE, PAINT_DEFAULTS, paintLook } from './fractalColor'
  import type { FractalOptions, PaletteSpec } from './types'

  let {
    kind,
    conv = false,
    fractal,
    onFractal,
    cpu = false,
    deep = false,
    motion = false,
    fields,
  }: {
    /** 脱出時間（escape）か、ニュートン法・収束（newton） */
    kind: 'escape' | 'newton'
    /** 収束の図（文の言い方だけ変える） */
    conv?: boolean
    fractal: FractalOptions | undefined
    onFractal: (patch: FractalOptions) => void
    /** GLSL に移せない式（予備の画像で塗る）。罠・縞・内側・周期・領域は使えない */
    cpu?: boolean
    /** GLSL はあるが CPU の画像で塗っている（深い拡大など）。cpu と同じく回数・根の色・RGB の周期だけ */
    deep?: boolean
    /** 点の群を動かす見せ方（配色と向きだけ） */
    motion?: boolean
    /** 数の欄の式（式の ⚙ の欄の持ち主。文書 20 の PF3） */
    fields?: ItemFieldHost
  } = $props()

  /** 欄 key の EditableValue の props（持ち主が無ければ決まりの表だけ） */
  const fp = (key: string) => fields?.props(key) ?? { field: key, fieldScope: 'item' as const }

  const look = $derived(paintLook(fractal))
  // 配色を指定していないときの配色: 2D の脱出時間の図は紺と橙（2026-12-11 に利用者が決めた）、点の群・ニュートン法の図は色相の環
  const main0 = $derived<PaletteSpec>(kind === 'escape' && !motion ? ESCAPE_PALETTE : 'hue')
  const main = $derived<PaletteSpec>(fractal?.palette ?? main0)
  const outer = $derived(fractal?.outer ?? 'count')
  const inner = $derived(fractal?.inner ?? 'solid')
  const mode = $derived(fractal?.speed ? 'speed' : 'root')

  /** 画像で塗るときに使えない塗り方を選んでいるか（罠・縞・2 色・内側・周期・領域・収束の回数） */
  const limited = $derived((outer !== 'count' && outer !== 'rgb') || inner !== 'solid' || fractal?.regions === true || fractal?.speed === true)
</script>

<div class="paint">
  {#if !motion}
    <div class="complex-mode">
      <span class="label">塗り方</span>
      {#if kind === 'escape'}
        <select
          value={outer}
          aria-label="外側の塗り方"
          onchange={(e) => {
            const v = e.currentTarget.value
            onFractal({ outer: v === 'count' ? undefined : (v as FractalOptions['outer']) })
          }}
        >
          <option value="count">飛んでいくまでの回数</option>
          <option value="rgb">RGB の周期（3 色に別の周期）</option>
          <option value="trap">軌道の罠（近づいた距離）</option>
          <option value="stripe">縞の平均</option>
          <option value="binary">偏角で 2 色（外の角度の網目）</option>
        </select>
      {:else}
        <select
          value={mode}
          aria-label="塗り方"
          onchange={(e) => onFractal({ speed: e.currentTarget.value === 'speed' ? true : undefined })}
        >
          <option value="root">{conv ? '収束先ごとの色 × 回数の明るさ' : '根ごとの色 × 回数の明るさ'}</option>
          <option value="speed">収束の回数だけ（収束先を分けない）</option>
        </select>
      {/if}
    </div>
    {#if cpu || deep}
      <!-- 画像で塗る間は、塗り方の選択のすぐ下に、塗り方にかかわらず場所を取る（どの塗り方に切り替えても、この一言と下の項目は動かない。見えるのは使えない塗り方のときだけ） -->
      <p class="hint warn" class:off={!limited} aria-hidden={!limited}>
        {cpu
          ? 'この式は GPU で描けない（予備の画像で塗る）ので、回数と根の色だけで塗ります'
          : '深い拡大の間は、回数の塗り方（と根の色・RGB の周期）で描きます。罠・縞・内側などは、拡大を戻すと描きます'}
      </p>
    {/if}
  {/if}
  {#if kind === 'newton' && !motion}
    <!-- 回数の写し方の周期（収束の回数だけ・発散した回数の塗りで使う。脱出時間の行は上の「色の周期」） -->
    <div class="grid2">
      <label>
        <span>色の周期</span>
        <EditableValue chars={5} value={look.period} label="色の周期（何回で配色を 1 周するか）" onChange={(v) => v > 0 && onFractal({ period: v })} {...fp('paint.period')} />
        <span>回</span>
      </label>
    </div>
  {/if}
  <div class="label">配色{kind === 'newton' && !motion ? (mode === 'speed' ? '（回数）' : conv ? '（収束先）' : '（根）') : ''}</div>
  <PaletteStrip value={main} label="配色" onChange={(s) => onFractal({ palette: s === main0 ? undefined : s })} {fields} fieldPrefix="palette" />
  <label class="check">
    <input type="checkbox" checked={fractal?.reverse === true} onchange={(e) => onFractal({ reverse: e.currentTarget.checked ? true : undefined })} />
    向きを逆に
  </label>
  {#if !motion}
    <div class="checks">
      <label class="check">
        <input type="checkbox" checked={fractal?.clamp === true} onchange={(e) => onFractal({ clamp: e.currentTarget.checked ? true : undefined })} />
        端で止める（繰り返さない）
      </label>
      <label class="check">
        <input type="checkbox" checked={fractal?.log === true} onchange={(e) => onFractal({ log: e.currentTarget.checked ? true : undefined })} />
        対数の目盛り
      </label>
    </div>
    <div class="grid2">
      <label>
        <span>段の数</span>
        <EditableValue chars={5} value={look.steps} label="段の数（0 でなめらか）" onChange={(v) => onFractal({ steps: v >= 1 ? v : undefined })} {...fp('paint.steps')} />
      </label>
      <label>
        <span>段の輪郭</span>
        <input
          type="range"
          min="0"
          max="1"
          step="0.05"
          value={look.outline}
          aria-label="段の輪郭の濃さ（回数の整数の所を暗くする）"
          oninput={(e) => onFractal({ outline: e.currentTarget.valueAsNumber > 0 ? e.currentTarget.valueAsNumber : undefined })}
        />
      </label>
    </div>
    {#if kind === 'escape'}
      <div class="complex-mode">
        <span class="label">内側</span>
        <select
          value={inner}
          aria-label="内側の塗り方"
          onchange={(e) => {
            const v = e.currentTarget.value
            onFractal({ inner: v === 'solid' ? undefined : (v as FractalOptions['inner']) })
          }}
        >
          <option value="solid">単色（内側の色）</option>
          <option value="modulus">最後の |z_N|</option>
          <option value="arg">偏角 arg z_N</option>
          <option value="period">吸い込まれる周期軌道の周期</option>
        </select>
      </div>
      {#if inner !== 'solid'}
        <PaletteStrip value={fractal?.insidePalette ?? main} label="内側の配色" onChange={(s) => onFractal({ insidePalette: s })} {fields} fieldPrefix="insidePalette" />
      {/if}
    {:else}
      <label class="check">
        <input type="checkbox" checked={fractal?.regions === true} onchange={(e) => onFractal({ regions: e.currentTarget.checked ? true : undefined })} />
        領域の種類で塗り分ける（発散・ほかの軌道・決まらない点）
      </label>
      {#if fractal?.regions}
        <div class="label">発散した点（回数）</div>
        <PaletteStrip value={fractal?.divergePalette ?? 'rainbow'} label="発散した点の配色" onChange={(s) => onFractal({ divergePalette: s })} {fields} fieldPrefix="divergePalette" />
        <div class="label">ほかの吸引的な軌道（周期で色）</div>
        <PaletteStrip value={fractal?.insidePalette ?? 'gray'} label="ほかの軌道の配色" onChange={(s) => onFractal({ insidePalette: s })} {fields} fieldPrefix="insidePalette" />
      {/if}
    {/if}
    <!-- 選んだ塗り方の項目（いちばん下。切り替えても上の項目は動かない） -->
    {#if kind === 'escape' && outer === 'rgb'}
      <div class="grid3" role="group" aria-label="RGB の周期の倍率">
        {#each ['R', 'G', 'B'] as c, k (c)}
          <label>
            <span>{c} の倍率</span>
            <EditableValue
              chars={5}
              value={look.rgb[k]}
              label="{c} の周期の倍率"
              onChange={(v) => v > 0 && onFractal({ rgb: look.rgb.map((x, j) => (j === k ? v : x)) as [number, number, number] })}
              {...fp(`paint.rgb.${k}`)}
            />
          </label>
        {/each}
      </div>
      <p class="hint">成分ごとに、色の周期をその倍率で割った回数で 1 周します（既定 1・2・3 は記事の cr(k)・cr(2k)・cr(3k)）。配色の帯は使いません</p>
    {:else if kind === 'escape' && outer === 'trap'}
      <div class="complex-mode">
        <span class="label">罠の形</span>
        <select
          value={fractal?.trap ?? 'point'}
          aria-label="罠の形"
          onchange={(e) => {
            const v = e.currentTarget.value
            onFractal({ trap: v === 'point' ? undefined : (v as FractalOptions['trap']) })
          }}
        >
          <option value="point">点 d</option>
          <option value="real">実軸</option>
          <option value="imag">虚軸</option>
          <option value="cross">十字（実軸と虚軸）</option>
        </select>
      </div>
      <div class="grid3">
        {#each [['d の Re', 0], ['d の Im', 1]] as [n, k] (k)}
          <label>
            <span>{n}</span>
            <EditableValue
              chars={5}
              value={Number(look.trapPoint[k as number].toPrecision(6))}
              disabled={(fractal?.trap ?? 'point') !== 'point'}
              label="罠の点 {n}"
              onChange={(v) => {
                const p = [...look.trapPoint] as [number, number]
                p[k as number] = v
                onFractal({ trapPoint: p })
              }}
              {...fp(`paint.trap.${k}`)}
            />
          </label>
        {/each}
        <label>
          <span>帯の数</span>
          <EditableValue
            chars={5}
            value={look.bands}
            label="罠の帯の数（距離 1 あたり）"
            onChange={(v) => v > 0 && onFractal({ bands: v === PAINT_DEFAULTS.bands ? undefined : v })}
            {...fp('paint.bands')}
          />
        </label>
      </div>
      <p class="hint">
        軌道 z₁, z₂, … が罠に最も近づいた距離で塗ります（距離 1 あたり「帯の数」回、配色を 1 周）。罠の点 d の既定は、ジュリア集合の形なら z = 0 から十分回した点、
        マンデルブロ集合の形なら 0。<span class:off={!!fractal?.trapPoint}>（今は既定）</span>
      </p>
      <!-- 罠の点を決めても（欄に数・式を書く・a が動く）下の項目が動かないよう、一言とボタンは場所を取ったまま（既定の間は押せない。docs/ui-layout.md。
           文書 20 の PF3: 式の「a のスライダーを追加」で罠の点が決まると、前はボタンが出て、下まで送った ⚙ の中身が 30 px 上へずれた）。
           既定に戻すと、罠の点の欄の式も外す（⟲ と同じ） -->
      <button
        type="button"
        class="small"
        disabled={!fractal?.trapPoint}
        onclick={() => {
          fields?.move({ 'paint.trap.0': null, 'paint.trap.1': null })
          onFractal({ trapPoint: undefined })
        }}>罠の点を既定に戻す</button
      >
    {:else if kind === 'escape' && outer === 'stripe'}
      <div class="grid3">
        <label>
          <span>縞の密度 s</span>
          <EditableValue chars={5} value={look.stripe} label="縞の密度 s" onChange={(v) => onFractal({ stripe: v === PAINT_DEFAULTS.stripe ? undefined : v })} {...fp('paint.stripe')} />
        </label>
      </div>
      <p class="hint">脱出までの点の偏角から ½(1 + sin(s·arg z_k)) の平均を取り、配色に写します（外側に縞が出ます）</p>
    {:else if kind === 'escape' && outer === 'binary'}
      <p class="hint">脱出した z_n の虚部の符号で 2 色（配色の 1/4 と 3/4 の色）に分けます。外の角度の網目が見えます</p>
    {:else if kind === 'newton' && mode === 'speed'}
      <p class="hint">
        |z_{'{'}n+1{'}'} − z_n| が小さくなった回数を、1 次の収束でも段にならないようになめらかにして配色に写します（境目の近くほど回数が多い）。
        段の輪郭を上げると、回数の境が線で見えます
      </p>
    {/if}
  {/if}
</div>

<style>
  .off {
    visibility: hidden;
  }
  .paint {
    display: grid;
    gap: 6px;
  }
  .label {
    color: var(--muted);
  }
  .complex-mode {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
  }
  .complex-mode .label {
    white-space: nowrap;
  }
  .complex-mode select {
    min-width: 0;
    max-width: 100%;
    font: inherit;
    padding: 2px 4px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg);
    color: var(--text);
  }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text);
    cursor: pointer;
  }
  .checks {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
  }
  .grid2,
  .grid3 {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
  }
  .grid2 label,
  .grid3 label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .grid2 span,
  .grid3 span {
    color: var(--muted);
  }
  .hint {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
  }
  .warn {
    color: var(--danger, #b03030);
  }
  .small {
    justify-self: start;
    font-size: 12px;
  }
</style>
