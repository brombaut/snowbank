<!-- Renders an Observable Plot chart at the container's width. -->
<script lang="ts">
  import * as Plot from '@observablehq/plot';

  let { plot, height = 200, label }: { plot: (width: number) => Plot.PlotOptions; height?: number; label: string } = $props();

  let el: HTMLDivElement;
  let width = $state(0);

  $effect(() => {
    if (!width) return;
    const chart = Plot.plot({ width, height, ...plot(width) });
    chart.setAttribute('aria-label', label);
    el.replaceChildren(chart);
    return () => chart.remove();
  });
</script>

<div class="chart" bind:this={el} bind:clientWidth={width}></div>

<style>
  .chart {
    width: 100%;
    min-height: 1px;
  }
  .chart :global(svg) {
    overflow: visible;
  }
</style>
