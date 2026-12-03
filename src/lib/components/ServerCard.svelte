<script lang="ts">
	import { onMount } from "svelte";
	import { CopyIcon, LogInIcon, RefreshCwIcon } from "@lucide/svelte";

	import * as DropdownMenu from "$ui/dropdown-menu/index.js";
	import { Button } from "$ui/button/index.js";

	import ServerMenu from "$components/ServerMenu.svelte";
	import ServerPlate from "$components/ServerPlate.svelte";

	import type { ServerStatus, Server } from "$scripts/servers.svelte.js";
	import { deleteServer, getServerStatus } from "$scripts/servers.svelte.js";
	import { openWebview } from "$scripts/webview.svelte.js";

	/** How often a shown server's status is looked up again. */
	const REFRESH_EVERY = 60 * 1000;

	let { server, onEdit } = $props<{ server: Server; onEdit: (server: Server) => void }>();

	let status = $state<ServerStatus>();
	let checked = $state(false);
	let refreshing = $state(false);
	let joinError = $state("");

	const online = $derived(!!(status?.partner || status?.version));
	const host = $derived.by(() => {
		try {
			return new URL(server.url).host;
		} catch {
			return server.url;
		}
	});
	const details = $derived.by(() => {
		if (!status?.version) return [];
		const users = status.users;
		return [
			`Foundry ${status.version}`,
			status.system?.toUpperCase(),
			users === undefined ? undefined : `${users} ${users === 1 ? "player" : "players"} online`
		].filter((detail) => !!detail);
	});
	const statusText = $derived(
		status?.partner ?? (online ? "Online" : checked ? "Offline" : "Checking")
	);

	async function refresh() {
		if (refreshing) return;
		refreshing = true;
		try {
			status = await getServerStatus(server.url);
		} catch {
			status = undefined;
		} finally {
			checked = true;
			refreshing = false;
		}
	}

	async function join() {
		joinError = "";
		try {
			await openWebview(server.url, server.id, server.label);
		} catch (error) {
			joinError = `Could not open this server: ${error}`;
		}
	}

	onMount(() => {
		void refresh();
		const timer = setInterval(() => {
			if (document.visibilityState === "visible") void refresh();
		}, REFRESH_EVERY);
		return () => clearInterval(timer);
	});
</script>

<article class={["glass flex items-center gap-4 p-4", online && "glass-lit"]}>
	<ServerPlate
		label={server.label}
		lit={online} />

	<div class="min-w-0 flex-1">
		<h3 class="text-card-foreground truncate text-lg leading-tight font-semibold">
			{server.label}
		</h3>
		<p class="text-muted-foreground truncate text-sm">{host}</p>
		<p class="text-muted-foreground mt-1.5 flex flex-wrap items-center gap-x-4 gap-y-0.5 text-sm">
			<span
				class={["flex items-center gap-1.5 font-medium", online && "text-foreground"]}
				role="status">
				<span
					class={[
						"size-2 rounded-full",
						online
							? "bg-online shadow-[0_0_8px_var(--online)]"
							: checked
								? "bg-destructive"
								: "bg-muted-foreground"
					]}></span>
				{statusText}
			</span>
			{#each details as detail (detail)}
				<span>{detail}</span>
			{/each}
		</p>
		{#if joinError}
			<p class="text-destructive mt-1 text-sm">{joinError}</p>
		{/if}
	</div>

	<ServerMenu
		label={server.label}
		onEdit={() => onEdit(server)}
		onDelete={() => deleteServer(server.id)}>
		<DropdownMenu.Item onSelect={refresh}><RefreshCwIcon />Check status</DropdownMenu.Item>
		<DropdownMenu.Item onSelect={() => navigator.clipboard.writeText(server.url)}>
			<CopyIcon />Copy address
		</DropdownMenu.Item>
	</ServerMenu>

	<Button
		onclick={join}
		class="h-11 gap-2 px-5 text-base">
		<LogInIcon class="size-5" />Join
	</Button>
</article>
