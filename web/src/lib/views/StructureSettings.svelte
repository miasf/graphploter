<script lang="ts">
  // 構造の行 G=(ℤ/6ℤ,+)・P=(D,∼)・X=(D,d)・A=(G,X,·) の ⚙ の項目（文書 31 の LF6）: 図の種類と、矢印の図の生成元。
  // 欄は、図の種類を切り替えても増えたり減ったりしない（押した欄が動かない）。値は item.view の draw・gens（読む側は core/src/structure/draw.rs）
  import type { ViewPanelProps } from './panels'
  import { structureKind, type StructureKind } from './structureKind'

  let { item, onView }: Pick<ViewPanelProps, 'item' | 'onView'> = $props()

  const kind = $derived(structureKind(item.kind ?? ''))
  /** 図の種類（値, 名前） */
  const PICTURES: Record<StructureKind, [string, string][]> = {
    operation: [['', '演算の表（升を押すと、元の動き）'], ['graph', '矢印の図（▶ で道をたどる）']],
    endless: [['', '等高線（3D は曲面）'], ['line', '足し算に見える数直線（φ）']],
    ring: [['', '壊れた法則の表（なければ和）'], ['plus', '和の表'], ['times', '積の表'], ['graph', '和の矢印の図']],
    relation: [['', '自動（順序なら段の図）'], ['graph', '矢印の図'], ['table', '表']],
    distance: [['', '点と距離（平面の点のとき）'], ['table', '距離の表']],
    family: [['', '点と囲み']],
    action: [['', '矢印の図']],
    axioms: [['', '公理を満たす小さい表（最後の公理の行だけ）']],
    claim: [['', '反例の表（反例があるとき）']],
  }
  const pictures = $derived<[string, string][]>(kind ? [...PICTURES[kind], ['none', '描かない（法則の答えだけ）']] : [])
  /** 生成元の欄 */
  const gens = $derived(kind === 'operation' || kind === 'ring' ? '生成元' : kind === 'action' ? '動かす元' : '')
</script>

{#if pictures.length > 0}
  <label class="row">
    <span class="name">図</span>
    <select value={String(item.view?.draw ?? '')} aria-label="構造の図" onchange={(e) => onView({ draw: e.currentTarget.value || undefined })}>
      {#each pictures as [value, name] (value)}
        <option {value}>{name}</option>
      {/each}
    </select>
  </label>
{/if}
{#if kind === 'axioms' || kind === 'claim'}
  <label class="row">
    <span class="name">この行</span>
    <select value={String(item.view?.law ?? '')} aria-label="この行を公理にするか、公理から出るかを聞くか" onchange={(e) => onView({ law: e.currentTarget.value || undefined })}>
      <option value="">自動（初めの行と、新しい e・⁻¹ の行が公理）</option>
      <option value="axiom">公理にする</option>
      <option value="ask">公理から出るかを聞く</option>
    </select>
  </label>
{/if}
{#if kind === 'axioms'}
  <label class="row">
    <span class="name">台の大きさ</span>
    <select value={String(item.view?.size ?? '')} aria-label="並べる表の、台の大きさ" onchange={(e) => onView({ size: e.currentTarget.value || undefined })}>
      <option value="">元 2 個〜4 個（6 つずつ）</option>
      <option value="2">元 2 個</option>
      <option value="3">元 3 個</option>
      <option value="4">元 4 個</option>
    </select>
  </label>
{/if}
{#if gens}
  <label class="row">
    <span class="name">{gens}</span>
    <input
      type="text"
      value={String(item.view?.gens ?? '')}
      placeholder="自動（例: 1, 3）"
      aria-label="矢印の図の{gens}"
      onchange={(e) => onView({ gens: e.currentTarget.value.trim() || undefined })}
    />
  </label>
  <p class="hint">
    {kind === 'action' ? '矢印 x → g・x を描く元 g。' : '矢印 a → a⋆g を描く元 g（図が「矢印の図」のとき）。'}「,」で並べると、元ごとに色が変わります。スライダーの名前も書けます。
  </p>
{/if}
{#if kind === 'endless'}
  <p class="hint">数直線の図は、演算を足し算か掛け算に移す φ が見つかったときの図です。上の 2 つの点は、つかんで動かせます。</p>
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .name {
    flex: 0 0 auto;
    min-width: 6em;
  }
  .row input,
  .row select {
    flex: 1 1 0;
    min-width: 0;
  }
</style>
