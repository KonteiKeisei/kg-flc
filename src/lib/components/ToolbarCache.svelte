<script lang="ts">
	// KG Realms map cache (since 8.1.0): realm map tiles kept on disk by KLC itself, so the map
	// loads from this PC instead of the server after the first time. See src-tauri/src/asset_cache.rs.
	import { invoke } from "@tauri-apps/api/core";
	import * as Popover from "$ui/popover/index.js";
	import { Button } from "$ui/button/index.js";

	let files = $state(0);
	let bytes = $state(0);
	let busy = $state(false);
	let message = $state("");

	const size = (n: number) =>
		n >= 1073741824 ? `${(n / 1073741824).toFixed(2)} GB` : `${(n / 1048576).toFixed(1)} MB`;

	async function refresh() {
		try {
			[files, bytes] = await invoke<[number, number]>("asset_cache_stats");
		} catch {
			files = 0;
			bytes = 0;
		}
	}

	// The cache fills while a map loads in a Foundry window, so keep the size here current.
	$effect(() => {
		refresh();
		const timer = setInterval(() => document.hidden || refresh(), 5000);
		window.addEventListener("focus", refresh);
		return () => {
			clearInterval(timer);
			window.removeEventListener("focus", refresh);
		};
	});

	async function clear() {
		busy = true;
		try {
			const removed = await invoke<number>("asset_cache_clear");
			message = `Removed ${removed} file${removed === 1 ? "" : "s"}.`;
		} catch (e) {
			message = `Could not clear the cache: ${e}`;
		} finally {
			busy = false;
			await refresh();
		}
	}
</script>

<Popover.Root onOpenChange={(open) => open && ((message = ""), refresh())}>
	<Popover.Trigger class="status-button">Map cache {size(bytes)}</Popover.Trigger>
	<Popover.Content
		class="w-80"
		align="end">
		<div class="grid gap-3 text-sm">
			<div class="font-semibold">Map cache</div>
			<p class="text-muted-foreground">
				KG Realms map tiles are kept on this PC as you play, so the realm map loads from here
				instead of the server. Tiles unused for 60 days are removed, and the cache stays under 2 GB.
			</p>
			<div class="flex items-center justify-between">
				<span>{files} file{files === 1 ? "" : "s"}</span>
				<span class="font-mono">{size(bytes)}</span>
			</div>
			<Button
				variant="outline"
				disabled={busy || files === 0}
				onclick={clear}>Clear cache</Button>
			{#if message}<p class="text-muted-foreground">{message}</p>{/if}
		</div>
	</Popover.Content>
</Popover.Root>
