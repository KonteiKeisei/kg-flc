<script lang="ts">
	import { LogInIcon, PlayIcon, SquareIcon } from "@lucide/svelte";

	import { Button } from "$ui/button/index.js";

	import ServerMenu from "$components/ServerMenu.svelte";
	import ServerPlate from "$components/ServerPlate.svelte";

	import { deleteServer, type Nodeserver } from "$scripts/nodeservers.svelte.js";
	import {
		launchNodeserver,
		nodeLauncher,
		nodeStatus,
		stopNodeserver
	} from "$scripts/nodelauncher.svelte.js";
	import { openWebview } from "$scripts/webview.svelte.js";

	let { server, onEdit } = $props<{
		server: Nodeserver;
		onEdit: (server: Nodeserver) => void;
	}>();

	const running = $derived(nodeStatus.value.launched && nodeLauncher.value.id === server.id);

	async function launch() {
		nodeLauncher.value = { ...server };
		await launchNodeserver();
	}

	async function remove() {
		// Its Stop button goes away with it, so never leave it running.
		if (running) await stopNodeserver();
		deleteServer(server.id);
	}
</script>

<article class={["glass flex items-center gap-4 p-4", running && "glass-lit"]}>
	<ServerPlate
		label={server.label}
		lit={running} />

	<div class="min-w-0 flex-1">
		<h3 class="text-card-foreground truncate text-lg leading-tight font-semibold">
			{server.label}
		</h3>
		<p
			class="text-muted-foreground truncate text-sm"
			title={server.foundryPath}>
			{server.foundryPath}
		</p>
		<p class="text-muted-foreground mt-1.5 flex items-center gap-x-4 text-sm">
			<span class={["flex items-center gap-1.5 font-medium", running && "text-foreground"]}>
				<span
					class={[
						"size-2 rounded-full",
						running ? "bg-online shadow-[0_0_8px_var(--online)]" : "bg-muted-foreground"
					]}></span>
				{running ? "Running" : "Stopped"}
			</span>
			<span>Port {server.port}</span>
		</p>
	</div>

	<ServerMenu
		label={server.label}
		onEdit={() => onEdit(server)}
		onDelete={remove} />

	{#if running}
		<Button
			variant="outline"
			onclick={stopNodeserver}
			class="h-11 gap-2 px-4 text-base"><SquareIcon class="size-4" />Stop</Button>
		<Button
			onclick={() => openWebview(`http://localhost:${server.port}`, server.id, server.label)}
			class="h-11 gap-2 px-5 text-base"><LogInIcon class="size-5" />Join</Button>
	{:else}
		<Button
			onclick={launch}
			disabled={nodeStatus.value.launched}
			title={nodeStatus.value.launched ? "Stop the running server first" : undefined}
			class="h-11 gap-2 px-5 text-base"><PlayIcon class="size-5" />Launch</Button>
	{/if}
</article>
