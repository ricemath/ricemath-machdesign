// Given the packed archive, installing it outside the checkout needs no build step.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = fileURLToPath(new URL("../../", import.meta.url));
const pkg = JSON.parse(readFileSync(join(root, "wasm/js/package.json"), "utf8"));

test("Given an npm archive, when installed offline outside the repository, then load() works", { timeout: 55000 }, () => {
  const temp = mkdtempSync(join(tmpdir(), "machdesign-package-"));
  const run = (command, args, cwd = temp) => execFileSync(command, args, {
    cwd, encoding: "utf8", timeout: 20000,
    env: { ...process.env, npm_config_cache: join(temp, "cache"), npm_config_update_notifier: "false" },
  });
  try {
    assert.equal(pkg.name, "@ricemath/machdesign");
    const version = /^version = "(.+)"$/m.exec(readFileSync(join(root, "Cargo.toml"), "utf8"))[1];
    assert.equal(pkg.version, version);
    assert.equal(pkg.private, undefined);
    assert.equal(pkg.publishConfig.access, "public");
    assert.equal(pkg.engines.node, ">=22");
    assert.equal(pkg.repository.directory, "wasm/js");
    assert.equal(pkg.repository.url, "git+https://github.com/ricemath/ricemath-machdesign.git");
    const [packed] = JSON.parse(run("npm", ["pack", "--offline", "--json", "--ignore-scripts", "--pack-destination", temp], join(root, "wasm/js")));
    const archive = join(temp, packed.filename);
    const allowed = [...pkg.files, "package.json"].sort();
    assert.deepEqual(packed.files.map((f) => f.path).sort(), allowed);
    const members = run("tar", ["-tzf", archive]).trim().split("\n").map((p) => p.replace(/^package\//, "")).sort();
    assert.deepEqual(members, allowed);
    assert.ok(members.includes("machdesign.wasm"));
    run("npm", ["install", "--offline", "--no-audit", "--no-fund", "--ignore-scripts", archive]);
    for (const name of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
      assert.equal(readFileSync(join(temp, "node_modules/@ricemath/machdesign", name), "utf8"), readFileSync(join(root, name), "utf8"));
    }
    const rows = readFileSync(join(root, "tests/data/stress.tsv"), "utf8").split("\n");
    const fields = rows.find((row) => row.startsWith("von_mises_stress")).split("\t");
    const bitsPath = process.env.RICEMATH_MACHDESIGN_RESULTS;
    assert.ok(bitsPath, "set RICEMATH_MACHDESIGN_RESULTS to the generated Rust bits file");
    const expected = new Map(readFileSync(resolve(bitsPath), "utf8").trim().split("\n").map((r) => r.split("\t"))).get(fields[0]);
    assert.ok(expected);
    // The child resolves the installed package from a fresh directory, never a source-tree import.
    const script = `
      import assert from "node:assert/strict";
      import { readFile } from "node:fs/promises";
      import { load, init, initSync, vonMisesStress, Settings } from "@ricemath/machdesign";
      const args = JSON.parse(process.argv[1]);
      const check = () => {
        const value = vonMisesStress(...args.inputs);
        const bits = new BigUint64Array(new Float64Array([value]).buffer)[0].toString(16).padStart(16, "0");
        assert.equal(bits, args.expected);
      };
      await load(); check();
      await init(); check();
      const bytes = await readFile(new URL(import.meta.resolve("@ricemath/machdesign/machdesign.wasm")));
      await load(bytes); check();
      await init(Promise.resolve(bytes)); check();
      const module = await WebAssembly.compile(bytes);
      await load(module); check();
      initSync(bytes); check();
      await load(new Response(bytes, { headers: { "Content-Type": "application/wasm" } })); check();
      await assert.rejects(load(new Uint8Array()), WebAssembly.CompileError);
      await load(); check();
      // A browser context has no Node process and uses the adjacent URL with fetch.
      const { SourceTextModule, createContext } = await import("node:vm");
      let fetches = 0;
      let status = 200;
      const context = createContext({ WebAssembly, TextEncoder, TextDecoder, Response,
        URL, fetch: async (url) => {
          assert.equal(url.href, "https://example.test/package/machdesign.wasm");
          fetches++;
          return new Response(status === 200 ? bytes : null, { status });
        } });
      const runtimeUrl = new URL("./runtime.js", import.meta.resolve("@ricemath/machdesign"));
      const callsUrl = new URL("./calls.js", runtimeUrl);
      const calls = new SourceTextModule(await readFile(callsUrl, "utf8"), { context });
      const browser = new SourceTextModule(await readFile(runtimeUrl, "utf8"), {
        context, initializeImportMeta(meta) { meta.url = "https://example.test/package/runtime.js"; },
      });
      await browser.link((specifier) => { assert.equal(specifier, "./calls.js"); return calls; });
      await browser.evaluate();
      await browser.namespace.load();
      assert.equal(fetches, 1);
      assert.equal(new browser.namespace.Settings().fingerprint(), new Settings().fingerprint());
      await browser.namespace.load(bytes);
      assert.equal(fetches, 1);
      status = 404;
      await assert.rejects(browser.namespace.load(), /wasm fetch failed: 404/);
      status = 200;
      await browser.namespace.load();
      assert.equal(fetches, 3);
      console.log("installed archive: default load, bytes, module, response, browser fetch and recovery passed");
    `;
    const output = run(process.execPath, ["--experimental-vm-modules", "--input-type=module", "-e", script, JSON.stringify({ inputs: fields[1].split(",").map(Number), expected })]);
    assert.match(output, /installed archive:/);
    console.log(output.trim());
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
});
