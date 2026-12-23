// Checks every link and picture of the documentation, without the internet: node tools/check_docs.mjs
// Relative links, links between pages of the wiki, their anchors, and links to files of this repository on GitHub.
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { basename, dirname, join, normalize, relative } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const wiki = join(root, "docs", "wiki");
const mine = /^https:\/\/(?:github\.com\/sesantanajr\/Atlas-ScreenShot|raw\.githubusercontent\.com\/sesantanajr\/Atlas-ScreenShot)\/(.*)$/i;

function markdown(folder) {
  return readdirSync(folder, { withFileTypes: true }).flatMap((e) => {
    if (e.name === "target" || e.name === "node_modules" || e.name === ".git") return [];
    const p = join(folder, e.name);
    return e.isDirectory() ? markdown(p) : e.name.endsWith(".md") ? [p] : [];
  });
}

const cache = new Map();
/// The anchors GitHub gives to the headings of a file.
function anchors(file) {
  if (!cache.has(file)) {
    const seen = new Map();
    const text = readFileSync(file, "utf8").replace(/^(```|~~~)[\s\S]*?^\1/gm, "");
    const all = new Set([...text.matchAll(/(?:id|name)="([^"]+)"/g)].map((m) => m[1]));
    for (const [, title] of text.matchAll(/^#{1,6}\s+(.+?)\s*#*$/gm)) {
      const plain = title.replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/<[^>]+>/g, "").replace(/[`*]/g, "");
      const slug = plain.trim().toLowerCase().replace(/[^\p{L}\p{N}\p{M}\s_-]/gu, "").replace(/\s/g, "-");
      const n = seen.get(slug) ?? 0;
      seen.set(slug, n + 1);
      all.add(n ? `${slug}-${n}` : slug);
    }
    cache.set(file, all);
  }
  return cache.get(file);
}

const problems = [];
let checked = 0;
for (const file of markdown(root)) {
  const text = readFileSync(file, "utf8").replace(/^(```|~~~)[\s\S]*?^\1/gm, "").replace(/`[^`\n]*`/g, "");
  const links = [
    ...[...text.matchAll(/\]\(<?([^)\s>]+)>?(?:\s+"[^"]*")?\)/g)].map((m) => m[1]),
    ...[...text.matchAll(/(?:href|src)="([^"]+)"/g)].map((m) => m[1]),
  ];
  for (const link of links) {
    checked++;
    const wrong = (why) => problems.push(`${relative(root, file)}: ${link}: ${why}`);
    const [address, anchor] = link.split("#");
    let target;
    const own = address.match(mine);
    if (own) {
      const path = decodeURIComponent(own[1]);
      const file = path.match(/^(?:blob\/main|tree\/main|main)\/(.+)$/);
      const page = path.match(/^wiki(?:\/(.+))?$/);
      if (file) target = join(root, file[1]);
      else if (page) target = join(wiki, `${page[1] ?? "Home"}.md`);
      else continue;
    } else if (/^[a-z][a-z0-9+.-]*:/i.test(address)) {
      continue;
    } else if (address === "") {
      target = file;
    } else if (dirname(file) === wiki) {
      target = join(wiki, `${decodeURIComponent(address)}.md`);
    } else {
      target = normalize(join(dirname(file), decodeURIComponent(address)));
    }
    if (!existsSync(target)) wrong("does not exist");
    else if (anchor && target.endsWith(".md") && !anchors(target).has(decodeURIComponent(anchor))) wrong(`no such heading in ${basename(target)}`);
  }
}

// Every policy of the template is described in the reference.
const admx = readFileSync(join(root, "packaging", "admx", "AtlasScreenShot.admx"), "utf8");
const reference = readFileSync(join(root, "docs", "GROUP-POLICY-ADMX.md"), "utf8");
for (const name of new Set([...admx.matchAll(/valueName="([^"]+)"/g)].map((m) => m[1]))) {
  if (!reference.includes(`\`${name}\``)) problems.push(`docs/GROUP-POLICY-ADMX.md: ${name} is not described`);
}

for (const p of problems) console.error(p);
console.log(`${checked} links checked, ${problems.length} wrong`);
process.exit(problems.length ? 1 : 0);
