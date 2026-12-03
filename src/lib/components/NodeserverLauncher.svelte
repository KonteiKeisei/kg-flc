<script lang="ts">
	import { ScrollArea } from "$ui/scroll-area/index.js";
	import { nodeStatus } from "$scripts/nodelauncher.svelte.js";

	const { launched, status, stdoutData, stderrData } = $derived(nodeStatus.value);
</script>

{#if status}
	<section
		aria-label="Server output"
		class="glass overflow-hidden font-mono text-xs">
		<p class="text-foreground border-b px-4 py-2.5">{status}</p>
		{#if launched && stdoutData}
			<ScrollArea
				class="h-48"
				orientation="both">
				<pre class="text-muted-foreground p-4">{stdoutData}</pre>
			</ScrollArea>
		{/if}
		{#if stderrData}
			<ScrollArea
				class="h-48 border-t"
				orientation="both">
				<pre class="text-destructive p-4">{stderrData}</pre>
			</ScrollArea>
		{/if}
	</section>
{/if}
