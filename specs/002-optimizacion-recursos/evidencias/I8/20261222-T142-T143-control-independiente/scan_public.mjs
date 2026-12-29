import { readdir, readFile } from "node:fs/promises";
import { extname, relative, join } from "node:path";
const dist = process.argv[2];
const fixture = process.argv[3];
const witnesses = JSON.parse(await readFile(fixture, "utf8"));
const markers = Object.entries(witnesses).filter(([, value]) => typeof value === "string" && value.length >= 6);
async function walk(path) {
  const entries = await readdir(path, { withFileTypes: true });
  const files = [];
  for (const entry of entries) {
    const full = join(path, entry.name);
    if (entry.isDirectory()) files.push(...await walk(full));
    else if (entry.isFile()) files.push(full);
  }
  return files;
}
const files = await walk(dist);
const matches = [];
for (const file of files) {
  const content = await readFile(file);
  for (const [key, value] of markers) {
    if (content.includes(Buffer.from(value, "utf8"))) matches.push({ witness: key, file: relative(dist, file).replaceAll("\\", "/") });
  }
}
const extensions = [...new Set(files.map((file) => extname(file).toLowerCase() || "<none>"))].sort();
const forbidden = files.filter((file) => /\.(?:sqlite|sqlite3|db|csv|tsv|md)$/i.test(file)).map((file) => relative(dist, file).replaceAll("\\", "/"));
console.log(JSON.stringify({ files: files.length, witnessCount: markers.length, witnessMatches: matches, extensions, forbiddenDataFiles: forbidden }, null, 2));
if (matches.length || forbidden.length) process.exitCode = 1;
