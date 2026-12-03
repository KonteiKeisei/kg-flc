<script lang="ts">
	import ServerGrid from "$components/ServerGrid.svelte";
	import NodeserverGrid from "$components/NodeserverGrid.svelte";
	import NodeserverLauncher from "$components/NodeserverLauncher.svelte";
	import * as Tabs from "$ui/tabs/index.js";
</script>

<main class="mx-auto w-full max-w-3xl px-5 py-6">
	<Tabs.Content value="join">
		<ServerGrid />
	</Tabs.Content>
	<Tabs.Content
		value="launch"
		class="space-y-4">
		<NodeserverGrid />
		<NodeserverLauncher />
	</Tabs.Content>
</main>
