<script lang="ts">
	import { fly } from "svelte/transition";
	import { flip } from "svelte/animate";

	import ServerCard from "$components/ServerCard.svelte";
	import { servers, updateServer, type Server } from "$scripts/servers.svelte.js";
	import * as Sheet from "$ui/sheet/index.js";
	import * as Empty from "$ui/empty/index.js";

	import ServerAdd from "$components/ServerAdd.svelte";
	import ServerForm from "$components/ServerForm.svelte";

	let editingServer = $state<Server | null>(null);
	let isOpen = $state<boolean>(false);
	let label = $state<string>("");
	let url = $state<string>("");
	let notes = $state<string>("");
	let order = $state<number>(0);
	let error = $state<string>("");

	function openEditSheet(server: Server) {
		editingServer = server;
		label = server.label;
		url = server.url;
		notes = server.notes || "";
		order = server.order ?? 0;
		error = "";
		isOpen = true;
	}

	function handleUpdateServer() {
		if (!editingServer) return;

		const result = updateServer({
			id: editingServer.id,
			label,
			url,
			notes,
			order
		});

		if ("error" in result) {
			error = result.error as string;
		} else {
			error = "";
			isOpen = false;
		}
	}
</script>

<div class="mb-4 flex items-center justify-between">
	<h2 class="text-foreground text-base font-semibold">Servers</h2>
	<ServerAdd />
</div>

<div class="relative grid gap-3">
	{#if servers.current.length}
		{#each servers.current as server (server.id)}
			<div
				transition:fly
				animate:flip={{ duration: 250 }}>
				<ServerCard
					{server}
					onEdit={openEditSheet} />
			</div>
		{/each}
	{:else}
		<Empty.Root class="glass">
			<Empty.Header>
				<img
					src="/logo.png"
					alt=""
					class="mb-2 size-32" />
				<Empty.Title>No servers yet</Empty.Title>
				<Empty.Description>
					Add the address your GM gave you, or your own server's, to join it from here.
				</Empty.Description>
			</Empty.Header>
		</Empty.Root>
	{/if}
</div>

<Sheet.Root bind:open={isOpen}>
	<Sheet.Content
		side="right"
		class="overflow-y-auto px-5 py-5">
		<Sheet.Title class="text-lg font-semibold">Edit server</Sheet.Title>
		<ServerForm
			mode="edit"
			bind:label
			bind:url
			bind:notes
			bind:order
			bind:error
			onSubmit={handleUpdateServer} />
	</Sheet.Content>
</Sheet.Root>
