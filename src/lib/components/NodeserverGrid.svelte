<script lang="ts">
	import { fly } from "svelte/transition";
	import { flip } from "svelte/animate";

	import NodeserverCard from "$components/NodeserverCard.svelte";
	import { nodeservers, updateServer, type Nodeserver } from "$scripts/nodeservers.svelte.js";
	import * as Sheet from "$ui/sheet/index.js";
	import * as Empty from "$ui/empty/index.js";
	import NodeserverAdd from "$components/NodeserverAdd.svelte";
	import NodeServerForm from "$components/NodeServerForm.svelte";

	let editingServer = $state<Nodeserver | null>(null);
	let isOpen = $state<boolean>(false);
	let label = $state<string>("");
	let notes = $state<string>("");
	let foundryPath = $state<string>("");
	let dataPath = $state<string>("");
	let port = $state<number>(30000);
	let args = $state<string>("");
	let order = $state<number>(0);
	let error = $state<string>("");

	function openEditSheet(server: Nodeserver) {
		editingServer = server;
		label = server.label;
		notes = server.notes || "";
		foundryPath = server.foundryPath;
		dataPath = server.dataPath || "";
		port = server.port;
		args = server.args || "";
		order = server.order ?? 0;
		error = "";
		isOpen = true;
	}

	function handleUpdateServer() {
		if (!editingServer) return;

		const result = updateServer({
			id: editingServer.id,
			label,
			foundryPath,
			dataPath,
			port,
			args,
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

<div class="mb-4 flex items-center justify-between gap-4">
	<div>
		<h2 class="text-foreground text-base font-semibold">Servers on this PC</h2>
		<p class="text-muted-foreground text-sm">Needs Node.js 24 or newer, from nodejs.org.</p>
	</div>
	<NodeserverAdd />
</div>

<div class="relative grid gap-3">
	{#if nodeservers.current.length}
		{#each nodeservers.current as server (server.id)}
			<div
				transition:fly
				animate:flip={{ duration: 250 }}>
				<NodeserverCard
					{server}
					onEdit={openEditSheet} />
			</div>
		{/each}
	{:else}
		<Empty.Root class="glass">
			<Empty.Header>
				<Empty.Title>No local servers yet</Empty.Title>
				<Empty.Description>
					Add your Foundry installation to run its server from here, without the Foundry app.
				</Empty.Description>
			</Empty.Header>
		</Empty.Root>
	{/if}
</div>

<Sheet.Root bind:open={isOpen}>
	<Sheet.Content
		side="right"
		class="overflow-y-auto px-5 py-5">
		<Sheet.Title class="text-lg font-semibold">Edit local server</Sheet.Title>
		<NodeServerForm
			mode="edit"
			bind:label
			bind:notes
			bind:foundryPath
			bind:dataPath
			bind:port
			bind:args
			bind:order
			bind:error
			onSubmit={handleUpdateServer} />
	</Sheet.Content>
</Sheet.Root>
