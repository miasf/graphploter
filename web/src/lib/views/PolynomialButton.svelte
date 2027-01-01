<script lang="ts">
  // 多項式の項と根を見るボタン 1 つ（項を矢印でつなぐ・重根をもつ所・最大の項の線）。どの行に出すかは polynomialRow.ts。
  // 出るかは式の形で決まり、押す前後で同じ所・同じ幅（docs/ui-layout.md）
  import PictureToggle from './PictureToggle.svelte'
  import type { PlotItem } from '../types'
  import { POLYNOMIAL_NAMES, polynomialOn, polynomialToggled, type PolynomialPicture } from './polynomialRow'
  import type { ViewValue } from './panels'

  let { item, picture, onView }: { item: PlotItem; picture: PolynomialPicture; onView: (patch: Record<string, ViewValue | undefined>) => void } = $props()
  const on = $derived(polynomialOn(item, picture))
  const names = $derived(POLYNOMIAL_NAMES[picture])
</script>

<PictureToggle {on} label={names.on} title={names.title} back={names.back} onclick={() => onView(polynomialToggled(item, picture))} />
