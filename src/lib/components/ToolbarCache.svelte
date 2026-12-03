<script lang="ts">
	// Maps kept on this PC, so they load from here instead of the server: KG Realms and KG Cities.
	import * as Popover from "$ui/popover/index.js";
	import { Button } from "$ui/button/index.js";

	import { mapCache } from "$scripts/map-cache.svelte.js";

	/** What is being cleared: "realms", or a server's address for its city maps. */
	let clearing = $state("");
	let message = $state("");

	const size = (n: number) =>
		n >= 1073741824 ? `${(n / 1073741824).toFixed(2)} GB` : `${(n / 1048576).toFixed(1)} MB`;

	$effect(() => mapCache.start());

	async function clear(what: string, name: string, job: () => Promise<void>) {
		clearing = what;
		message = "";
		try {
			await job();
			message = `${name} cleared.`;
		} catch (e) {
			message = String(e);
		} finally {
			clearing = "";
		}
	}
</script>

{#snippet row(
	label: string,
	bytes: number,
	what: string,
	name: string,
	enabled: boolean,
	job: () => Promise<void>
)}
	<div class="flex items-center gap-3">
		<span
			class="min-w-0 flex-1 truncate"
			title={label}>{label}</span>
		<span class="font-mono">{size(bytes)}</span>
		<Button
			variant="outline"
			size="sm"
			aria-label={`Clear ${name}`}
			disabled={!enabled || clearing !== "" || bytes === 0}
			onclick={() => clear(what, name, job)}>{clearing === what ? "Clearing" : "Clear"}</Button>
	</div>
{/snippet}

<Popover.Root
	onOpenChange={(open) => {
		if (!open) return;
		message = "";
		void mapCache.refresh();
	}}>
	<Popover.Trigger class="status-button">Map cache {size(mapCache.total)}</Popover.Trigger>
	<Popover.Content
		class="w-88"
		align="end">
		<div class="grid gap-4 text-sm">
			<p class="text-muted-foreground">
				Maps are kept on this PC as you play, so they load from here instead of the server.
			</p>

			<section class="grid gap-1">
				<h3 class="font-semibold">KG Realms</h3>
				{@render row("Realm maps", mapCache.realms.bytes, "realms", "KG Realms maps", true, () =>
					mapCache.clearRealms()
				)}
				<p class="text-muted-foreground text-xs">
					Up to 2 GB. Maps unused for 60 days are removed.
				</p>
			</section>

			<section class="grid gap-1">
				<h3 class="font-semibold">KG Cities</h3>
				{#each mapCache.cities as city (city.origin)}
					{@render row(
						city.host,
						city.bytes,
						city.origin,
						`KG Cities maps for ${city.host}`,
						city.open,
						() => mapCache.clearCities(city.origin)
					)}
				{:else}
					<p>No city maps kept yet</p>
				{/each}
				<p class="text-muted-foreground text-xs">
					Up to 400 MB per server.
					{#if mapCache.cities.some((c) => !c.open)}
						Join a server to update or clear its city maps.
					{/if}
				</p>
			</section>

			{#if message}<p
					class="text-muted-foreground"
					role="status">
					{message}
				</p>{/if}
		</div>
	</Popover.Content>
</Popover.Root>
