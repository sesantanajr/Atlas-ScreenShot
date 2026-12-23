// Plays the releases of GitHub for the tests of the installation:
//   node server.mjs <folder with the files> <version> <certificate.pfx> <password> [port]
// Answers only to this computer. The address for the policy CustomUpdateUrl is https://localhost:<port>/atlas.
import { createServer } from "node:https";
import { createReadStream, readFileSync, statSync } from "node:fs";
import { basename, join } from "node:path";

const [folder, version, pfx, passphrase, port = "8443"] = process.argv.slice(2);
const releases = "/atlas/releases";

createServer({ pfx: readFileSync(pfx), passphrase }, (request, answer) => {
  const path = decodeURIComponent(new URL(request.url, "https://localhost").pathname);
  const end = (code, headers = {}) => {
    console.log(`${request.method} ${path} ${code}`);
    answer.writeHead(code, headers).end();
  };
  if (path === `${releases}/latest`) {
    return end(302, { location: `https://localhost:${port}${releases}/tag/v${version}` });
  }
  if (path === `${releases}/tag/v${version}`) return end(200, { "content-length": 0 });
  if (!path.startsWith(`${releases}/download/v${version}/`)) return end(404);
  const file = join(folder, basename(path));
  let size;
  try {
    size = statSync(file).size;
  } catch {
    return end(404);
  }
  const headers = { "content-length": size, "content-type": "application/octet-stream" };
  if (request.method === "HEAD") return end(200, headers);
  console.log(`GET ${path} 200`);
  answer.writeHead(200, headers);
  createReadStream(file).pipe(answer);
}).listen(Number(port), "localhost", () => console.log("ready"));
