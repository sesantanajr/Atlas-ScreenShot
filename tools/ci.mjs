// Runs one command of the pipeline: node tools/ci.mjs cargo test --workspace
// When it fails, what it said also goes to the page of the run, which everybody can read. The logs ask for an account.
import { spawn } from "node:child_process";

const NOISE =
  /^\s*$|^\s*(Compiling|Checking|Download(ed|ing)|Updating|Locking|Adding|Finished|Fresh|Running|Doc-tests)\b|^running \d+ tests?$|^test .* \.\.\. (ok|ignored)|^test result: ok/;
// GitHub cuts longer messages.
const [LENGTH, MESSAGES] = [4000, 5];

const [command, ...args] = process.argv.slice(2);
const said = [];
const child = spawn(command, args, { stdio: ["ignore", "pipe", "pipe"] });
for (const [from, to] of [[child.stdout, process.stdout], [child.stderr, process.stderr]]) {
  let rest = "";
  from.setEncoding("utf8");
  from.on("data", (text) => {
    to.write(text);
    const lines = (rest + text).split(/\r?\n/);
    rest = lines.pop();
    said.push(...lines);
  });
  from.on("end", () => said.push(rest));
}
child.on("error", (e) => said.push(String(e)));
child.on("close", (code) => {
  if (code !== 0 && process.env.GITHUB_ACTIONS) {
    explain(code);
  }
  process.exitCode = code || (code === 0 ? 0 : 1);
});

function explain(code) {
  const parts = [""];
  // From the end, where the reason usually is.
  for (const line of said.map((l) => l.replace(/\x1b\[[0-9;]*m/g, "")).filter((l) => !NOISE.test(l)).reverse()) {
    if (parts.at(-1).length + line.length > LENGTH) {
      parts.push("");
    }
    parts.push(`${line.slice(0, LENGTH)}\n${parts.pop()}`);
  }
  const escape = (s) => s.replace(/%/g, "%25").replace(/\r/g, "%0D").replace(/\n/g, "%0A");
  const title = escape(`${[command, ...args].join(" ").slice(0, 120)} ended with code ${code}`).replace(/:/g, "%3A").replace(/,/g, "%2C");
  for (const part of parts.slice(0, MESSAGES).reverse()) {
    console.log(`::error title=${title}::${escape(part.trimEnd())}`);
  }
}
