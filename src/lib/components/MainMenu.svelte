<script lang="ts">
	import { mode, toggleMode } from "mode-watcher";
	import { open } from "@tauri-apps/plugin-shell";
	import {
		FileCodeCornerIcon,
		MenuIcon,
		MoonIcon,
		RefreshCwIcon,
		ScrollTextIcon,
		SunIcon
	} from "@lucide/svelte";

	import * as DropdownMenu from "$ui/dropdown-menu/index.js";
	import { buttonVariants } from "$ui/button/index.js";

	import ServerImportExport from "$components/ServerImportExport.svelte";
	import { RELEASES_URL, updater } from "$scripts/updater.svelte.js";

	let importExportOpen = $state(false);
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class={buttonVariants({ variant: "ghost", size: "icon-lg" })}
		aria-label="Menu"
		title="Menu">
		<MenuIcon class="size-5" />
	</DropdownMenu.Trigger>
	<DropdownMenu.Content
		align="end"
		class="w-56">
		<DropdownMenu.Item onSelect={() => (importExportOpen = true)}>
			<FileCodeCornerIcon />Import or export servers
		</DropdownMenu.Item>
		<DropdownMenu.Item onSelect={toggleMode}>
			{#if mode.current === "dark"}
				<SunIcon />Use light theme
			{:else}
				<MoonIcon />Use dark theme
			{/if}
		</DropdownMenu.Item>
		<DropdownMenu.Separator />
		<DropdownMenu.Item onSelect={() => updater.check(true)}>
			<RefreshCwIcon />Check for updates
		</DropdownMenu.Item>
		<DropdownMenu.Item onSelect={() => open(RELEASES_URL)}>
			<ScrollTextIcon />What's new
		</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>

<ServerImportExport bind:open={importExportOpen} />
