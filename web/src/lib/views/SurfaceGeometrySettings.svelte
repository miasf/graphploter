<script lang="ts">
  // 曲面の法線・主方向・平行移動の ⚙（文書 30 の DF6）。値は計算エンジンの core/src/views/surface_geometry.rs が読む。
  // 3 つのチェックを上にまとめ、中身の欄はその下に出す（入れても、チェックの位置は動かない。docs/ui-layout.md）。
  // 式の欄は、計算エンジンの文（curve など）と、欄に出す LaTeX（画面だけの鍵 panel.…）の両方を覚える
  import EditableValue from '../EditableValue.svelte'
  import MathInput from '../MathInput.svelte'
  import { latexToText } from '../latex.ts'
  import { prettyName } from '../params'
  import { CARRY, NORMALS, PRINCIPAL } from './sphere'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  const on = (key: string) => item.view?.[key] === true
  const names = $derived(item.geodesicVars ?? [])
  const spot = $derived(item.scene?.surface)
  const polygon = $derived(item.view?.path === 'polygon')
  const implicit = $derived(names.length === 3)
  const point = $derived(`\\left(${names.join(',')}\\right)`)

  const number = (key: string, initial: number) => {
    const v = Number(item.view?.[key] ?? initial)
    return Number.isFinite(v) ? v : initial
  }

  /** 打っている途中で読めない式の欄（前の式のまま描いておく） */
  let unread = $state<Record<string, boolean>>({})
  const shownKey = (key: string) => `panel.${key}Latex`
  function putExpr(key: string, latex: string) {
    if (latex.trim() === '') {
      unread[key] = false
      return onView({ [key]: undefined, [shownKey(key)]: undefined })
    }
    try {
      const text = latexToText(latex)
      unread[key] = false
      onView({ [key]: text, [shownKey(key)]: latex })
    } catch {
      unread[key] = true
    }
  }
  const latexOf = (key: string) => String(item.view?.[shownKey(key)] ?? item.view?.[key] ?? '')
</script>

{#snippet check(key: string, text: string)}
  <label class="check">
    <input type="checkbox" checked={on(key)} onchange={(e) => onView({ [key]: e.currentTarget.checked || undefined })} />
    {text}
  </label>
{/snippet}

{#snippet slider(key: string, label: string, name: string, min: number, max: number, step: number, initial: number)}
  {@const value = number(key, initial)}
  {@const put = (v: number) => onView({ [key]: /^(spot|patch)/.test(key) || v !== initial ? v : undefined })}
  <div class="sliders">
    <span class="label">{label}</span>
    <input type="range" {min} {max} {step} {value} aria-label={name} disabled={field(`view.${key}`).expr !== undefined} oninput={(e) => put(e.currentTarget.valueAsNumber)} />
    <span class="value"><EditableValue chars={5} value={Number(value.toPrecision(5))} label={name} onChange={put} {...field(`view.${key}`)} /></span>
  </div>
{/snippet}

{#snippet expr(key: string, label: string, placeholder: string, name: string)}
  <div class="expr" class:unread={unread[key]} title={unread[key] ? '式がまだ読めません（前の式のまま描いています）' : undefined}>
    <span class="label">{label}</span>
    <MathInput small value={latexOf(key)} {placeholder} label={name} onInput={(v) => putExpr(key, v)} />
  </div>
{/snippet}

<div class="surface-geometry">
  {@render check(NORMALS, '法線の写す先（小窓の単位球に、選んだ範囲の法線の像）')}
  {@render check(PRINCIPAL, '主方向の線（いちばん曲がる向きと、それに直交する向き）')}
  {@render check(CARRY, '曲線に沿って矢印を運ぶ（一周の角度のずれ）')}

  {#if on(NORMALS) || on(PRINCIPAL)}
    {#each names as name, k (k)}
      {@const [lo, hi] = spot?.ranges[k] ?? [-1, 1]}
      {@render slider(`spot${k}`, `点の ${prettyName(name)}`, `選んだ点の ${prettyName(name)}`, Math.min(lo, hi), Math.max(lo, hi), Math.abs(hi - lo) / 400 || 0.01, spot?.at[k] ?? (lo + hi) / 2)}
    {/each}
    {#if on(NORMALS)}
      {@render slider('patch', '範囲の大きさ', '法線を写す範囲の大きさ（面の広がりとの割合）', 0.01, 0.5, 0.01, Number((spot?.patch || 0.12).toFixed(3)))}
    {/if}
    {#if on(PRINCIPAL)}
      {@render slider('gap', '線の間', '主方向の線の間（面の広がりとの割合）', 0.02, 0.3, 0.01, 0.06)}
    {/if}
    {@render check('flip', '法線を反対側に向ける（主曲率の符号も変わる。K は同じ）')}
    <p class="hint">点は、図の上でもつまんで動かせます。塗りと点 1 → 2 → 3 の回る向きが、面と球で逆なら、像は裏返っています（K が負）。</p>
  {/if}

  {#if on(CARRY)}
    <div class="sliders">
      <span class="label">運ぶ曲線</span>
      <select value={polygon ? 'polygon' : 'curve'} aria-label="運ぶ曲線の決め方" onchange={(e) => onView({ path: e.currentTarget.value === 'polygon' ? 'polygon' : undefined })}>
        <option value="curve">t の式で書く</option>
        <option value="polygon">角をまっすぐ（測地線で）結ぶ</option>
      </select>
    </div>
    <!-- 決め方を替えても下の欄が動かないように、どちらも 2 行にする -->
    <div class="ways">
      {#if polygon}
        {@render expr('corners', '角', '選んだ点のまわり', `測地線の多角形の角（${names.join(', ')} の組をカンマで並べる）`)}
        <p class="hint">例 {implicit ? '(1,0,0),(0,1,0),(0,0,1)' : '(1,0),(2,0),(1.5,1)'}</p>
      {:else}
        {@render expr('curve', `${implicit ? '(x, y, z)' : `(${names.map(prettyName).join(', ')})`} =`, '自動（閉じた曲線）', `運ぶ曲線の式（${point} を t で）`)}
        <div class="range">
          {@render expr('from', 't は', '0', 't の始まり')}
          {@render expr('to', 'から', '2\\pi', 't の終わり')}
        </div>
      {/if}
    </div>
    {@render slider('dir', '初めの向き', '矢印の初めの向き（進む向きから反時計回りの度）', -180, 180, 1, 0)}
    <p class="hint">
      {implicit
        ? '面の近くを通る曲線を x, y, z で書くと、面の上へ寄せて運びます。'
        : `曲線は、面の媒介変数 ${names.map(prettyName).join(', ')} の平面で書きます。`}
      閉じた曲線なら、式の下に一周のずれと、囲んだ所の曲率の積分を並べます。初めの向きは、進む向きからの角度（度）。
    </p>
  {/if}
</div>

<style>
  .surface-geometry {
    display: grid;
    gap: 8px;
  }
  .surface-geometry > :global(*) {
    min-width: 0;
  }
  .ways {
    display: grid;
    grid-template-rows: minmax(48px, auto) minmax(48px, auto);
    align-items: center;
    gap: 6px;
  }
  .expr {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: 6px;
  }
  .expr.unread {
    opacity: 0.6;
  }
  .range {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
</style>
