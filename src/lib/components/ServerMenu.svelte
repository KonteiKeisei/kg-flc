<script lang="ts">
	// The "more" menu of a server card, with a confirmation before deleting.
	import type { Snippet } from "svelte";
	import { EllipsisVerticalIcon, PencilIcon, Trash2Icon } from "@lucide/svelte";

	import * as Dialog from "$ui/dialog/index.js";
	import * as DropdownMenu from "$ui/dropdown-menu/index.js";
	import { Button, buttonVariants } from "$ui/button/index.js";

	let { label, onEdit, onDelete, children } = $props<{
		label: string;
		onEdit: () => void;
		onDelete: () => void;
		children?: Snippet;
	}>();

	let confirming = $state(false);
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger
		class={buttonVariants({ variant: "ghost", size: "icon-lg" })}
		aria-label={`More for ${label}`}
		title="More">
		<EllipsisVerticalIcon class="size-5" />
	</DropdownMenu.Trigger>
	<DropdownMenu.Content
		align="end"
		class="w-48">
		{@render children?.()}
		<DropdownMenu.Item onSelect={onEdit}><PencilIcon />Edit</DropdownMenu.Item>
		<DropdownMenu.Separator />
		<DropdownMenu.Item
			variant="destructive"
			onSelect={() => (confirming = true)}><Trash2Icon />Delete</DropdownMenu.Item>
	</DropdownMenu.Content>
</DropdownMenu.Root>

<Dialog.Root bind:open={confirming}>
	<Dialog.Content class="sm:max-w-sm">
		<Dialog.Header>
			<Dialog.Title>Delete {label}?</Dialog.Title>
			<Dialog.Description>
				This removes it from your list in KLC, with its notes. The server itself is not changed.
			</Dialog.Description>
		</Dialog.Header>
		<div class="flex justify-end gap-2">
			<Button
				variant="ghost"
				onclick={() => (confirming = false)}>Cancel</Button>
			<Button
				variant="destructive"
				onclick={() => {
					confirming = false;
					onDelete();
				}}>Delete</Button>
		</div>
	</Dialog.Content>
</Dialog.Root>
