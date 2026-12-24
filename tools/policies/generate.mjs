// Writes the policy templates and their reference from policies.mjs, so that nothing differs between them:
//   node tools/policies/generate.mjs             writes the files
//   node tools/policies/generate.mjs --check     only says which ones are out of date
//   node tools/policies/generate.mjs --examples  every policy with an example, in JSON, for the tests
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { policies } from "./policies.mjs";
import { examples, reference } from "./reference.mjs";
import { admx, adml, twins } from "./templates.mjs";

const root = fileURLToPath(new URL("../..", import.meta.url));
const read = (path) => (existsSync(path) ? readFileSync(path, "utf8").replaceAll("\r\n", "\n") : "");

if (process.argv.includes("--examples")) {
  console.log(JSON.stringify(examples()));
  process.exit(0);
}

const files = new Map([["packaging/admx/AtlasScreenShot.admx", admx()]]);
["pt-BR", "es-ES", "en-US"].forEach((name, l) => files.set(`packaging/admx/${name}/AtlasScreenShot.adml`, adml(l)));

// The rest of these pages is written by hand.
const pages = [
  ["docs/wiki/Referencia-de-Politicas.md", 0],
  ["docs/wiki/Referencia-de-Directivas.md", 1],
  ["docs/wiki/Policy-Reference.md", 2],
  ["docs/GROUP-POLICY-ADMX.md", 2],
];
for (const [name, l] of pages) {
  const [begin, end] = ["<!-- policies -->\n", "<!-- /policies -->"];
  const [before, rest] = read(join(root, name)).split(begin);
  const after = rest?.split(end)[1];
  if (after === undefined) throw new Error(`${name} does not say where the policies go`);
  files.set(name, `${before}${begin}\n${reference(l)}\n${end}${after}`);
}

let wrong = 0;
for (const [name, text] of files) {
  if (read(join(root, name)) === text) continue;
  wrong++;
  if (process.argv.includes("--check")) console.error(`${name} is out of date: node tools/policies/generate.mjs`);
  else writeFileSync(join(root, name), text);
}
console.log(`${policies.length} policies, ${twins.length} of them also as a default; ${files.size} files, ${wrong} changed`);
process.exit(wrong && process.argv.includes("--check") ? 1 : 0);
