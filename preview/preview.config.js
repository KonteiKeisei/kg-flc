// Design preview: the real KLC interface in a browser, with sample data in place of the native half.
// Development only, never part of a build.
//   node node_modules/vite/bin/vite.js dev --config preview/preview.config.js
// Then open http://localhost:1425/__preview
import { readFileSync } from "node:fs";
import { defineConfig } from "vite";
import base from "../vite.config.js";

const page = new URL("./preview.html", import.meta.url);

const mockTauri = {
	name: "klc-mock-tauri",
	enforce: "post",
	configureServer(server) {
		server.middlewares.use((req, res, next) => {
			if (req.url?.split("?")[0] !== "/__preview") return next();
			res.setHeader("Content-Type", "text/html; charset=utf-8");
			res.end(readFileSync(page));
		});
	},
	// The sample native half has to exist before any of the interface's own code runs.
	transform(code, id, options) {
		if (options?.ssr || !/\/src\/(routes|lib)\/[^?]*\.(svelte|ts)$/.test(id)) return;
		return { code: `import "/preview/mock-tauri.js";${code}`, map: null };
	}
};

export default defineConfig(async (env) => {
	const config = await base(env);
	return {
		...config,
		plugins: [...config.plugins, mockTauri],
		server: { ...config.server, port: 1425 }
	};
});
