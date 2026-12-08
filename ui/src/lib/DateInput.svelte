<!-- A date typed as YYYY-MM-DD, as the design asks for dates in inputs. -->
<script lang="ts">
  let { value = $bindable(), label, id }: { value: string; label?: string; id?: string } = $props();
  const valid = $derived(/^\d{4}-\d{2}-\d{2}$/.test(value) && !Number.isNaN(Date.parse(`${value}T00:00:00Z`)));
</script>

<input
  class="cfp-input date"
  class:invalid={!valid}
  {id}
  aria-label={label}
  aria-invalid={!valid}
  inputmode="numeric"
  placeholder="YYYY-MM-DD"
  maxlength="10"
  required
  pattern={'\\d{4}-\\d{2}-\\d{2}'}
  bind:value
/>

<style>
  .date {
    font-family: var(--font-mono);
    width: 100%;
  }
  .invalid {
    border-color: var(--debit);
  }
</style>
