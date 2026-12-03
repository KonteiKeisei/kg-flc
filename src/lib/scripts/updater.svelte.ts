// KLC checks its own GitHub releases for a newer version. It never installs by itself: installing
// closes every Foundry window, so that is always the user's choice.
import { check, type Update } from "@tauri-apps/plugin-updater";

import { nodeStatus, stopNodeserver } from "$scripts/nodelauncher.svelte.js";

export const RELEASES_URL = "https://github.com/KonteiKeisei/kg-flc/releases";

const CHECK_EVERY = 6 * 60 * 60 * 1000;

type UpdaterState =
	"idle" | "checking" | "current" | "available" | "downloading" | "installing" | "failed";

function toMessage(error: unknown) {
	return error instanceof Error ? error.message : String(error);
}

class Updater {
	state = $state<UpdaterState>("idle");
	version = $state("");
	/** Percent downloaded, or null when the size is not known. */
	progress = $state<number | null>(null);
	error = $state("");

	#update: Update | null = null;

	/** Look for a newer release. Only a check the user asked for reports a failure. */
	async check(manual = false) {
		if (["checking", "downloading", "installing"].includes(this.state)) return;
		const before = this.state;
		this.state = "checking";
		this.error = "";

		try {
			const found = await check({ timeout: 20000 });
			await this.#update?.close();
			this.#update = found;
			this.version = found?.version ?? "";
			this.state = found ? "available" : "current";
		} catch (error) {
			console.warn("Update check failed:", error);
			if (manual) {
				this.error = `Could not check for updates: ${toMessage(error)}`;
				this.state = "failed";
			} else {
				this.state = before === "failed" ? "idle" : before;
			}
		}
	}

	/** Download the update and start its installer, which closes KLC and opens it again. */
	async install() {
		if (!this.#update || this.state === "downloading" || this.state === "installing") return;
		this.state = "downloading";
		this.progress = null;
		this.error = "";
		let total = 0;
		let received = 0;

		try {
			await this.#update.download((event) => {
				if (event.event === "Started") {
					total = event.data.contentLength ?? 0;
				} else if (event.event === "Progress") {
					received += event.data.chunkLength;
					this.progress = total ? Math.min(100, Math.round((received / total) * 100)) : null;
				}
			});
			this.state = "installing";
			// Installing ends KLC at once, which would leave a server it started running on its own.
			if (nodeStatus.value.launched) await stopNodeserver();
			await this.#update.install();
		} catch (error) {
			console.error("Update failed:", error);
			this.error = `The update was not installed: ${toMessage(error)}`;
			this.state = "available";
		}
	}

	/** Check now, and again every few hours while KLC stays open. Returns a function that stops it. */
	start() {
		void this.check();
		const timer = setInterval(() => void this.check(), CHECK_EVERY);
		return () => clearInterval(timer);
	}
}

export const updater = new Updater();
