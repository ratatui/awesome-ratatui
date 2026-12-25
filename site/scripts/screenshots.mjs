// Copies the screenshots in data/screenshots into site/.screenshots for the build.
//
// The screenshots are stored with Git LFS. Where a file is the image itself (a Git checkout with
// git-lfs), it's copied. Where it's still an LFS pointer, the image is downloaded from GitHub's
// LFS store, which needs no git-lfs and no token for a public repository. Images already in the
// cache with the right hash are kept, so repeat builds download nothing.

import { createHash } from "node:crypto";
import { mkdir, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";

const SOURCE = new URL("../../data/screenshots/", import.meta.url);
const CACHE = new URL("../.screenshots/", import.meta.url);
const LFS_BATCH = "https://github.com/ratatui/awesome-ratatui.git/info/lfs/objects/batch";
const LFS_HEADERS = {
  Accept: "application/vnd.git-lfs+json",
  "Content-Type": "application/vnd.git-lfs+json",
};
const BATCH_SIZE = 100;
const PARALLEL = 16;

const POINTER = /^version https:\/\/git-lfs\.github\.com\/spec\/v1\noid sha256:([0-9a-f]{64})\nsize (\d+)\n/;

const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");

async function cachedHash(path) {
  try {
    return sha256(await readFile(path));
  } catch {
    return null;
  }
}

/** Sorts each screenshot into copied (an image), cached, or missing (a pointer to download). */
async function plan(names) {
  const missing = [];
  let copied = 0;
  for (const name of names) {
    const bytes = await readFile(new URL(name, SOURCE));
    const target = new URL(name, CACHE);
    const pointer = POINTER.exec(bytes.toString("latin1", 0, 200));
    if (!pointer) {
      await writeFile(target, bytes);
      copied++;
      continue;
    }
    const [, oid, size] = pointer;
    if ((await cachedHash(target)) !== oid) {
      missing.push({ name, oid, size: Number(size) });
    }
  }
  return { missing, copied };
}

async function downloadBatch(objects) {
  const response = await fetch(LFS_BATCH, {
    method: "POST",
    headers: LFS_HEADERS,
    body: JSON.stringify({
      operation: "download",
      transfers: ["basic"],
      objects: objects.map(({ oid, size }) => ({ oid, size })),
    }),
  });
  if (!response.ok) {
    throw new Error(`LFS batch request failed: ${response.status} ${await response.text()}`);
  }
  const { objects: results } = await response.json();
  const byOid = new Map(results.map((result) => [result.oid, result]));
  const queue = [...objects];
  const worker = async () => {
    for (let object = queue.shift(); object; object = queue.shift()) {
      await downloadObject(object, byOid.get(object.oid));
    }
  };
  await Promise.all(Array.from({ length: PARALLEL }, worker));
}

async function downloadObject({ name, oid }, result) {
  const action = result?.actions?.download;
  if (!action) {
    throw new Error(`${name}: LFS has no download for ${oid}: ${JSON.stringify(result?.error)}`);
  }
  const response = await fetch(action.href, { headers: action.header ?? {} });
  if (!response.ok) {
    throw new Error(`${name}: download failed: ${response.status}`);
  }
  const bytes = Buffer.from(await response.arrayBuffer());
  if (sha256(bytes) !== oid) {
    throw new Error(`${name}: downloaded image doesn't match its pointer`);
  }
  await writeFile(new URL(name, CACHE), bytes);
}

/** Removes cached images whose screenshot was deleted. */
async function prune(names) {
  const keep = new Set(names);
  for (const name of await readdir(CACHE)) {
    if (!keep.has(name)) await rm(new URL(name, CACHE));
  }
}

await mkdir(CACHE, { recursive: true });
const names = (await readdir(SOURCE)).filter((name) => name.endsWith(".webp"));
const { missing, copied } = await plan(names);
for (let start = 0; start < missing.length; start += BATCH_SIZE) {
  await downloadBatch(missing.slice(start, start + BATCH_SIZE));
}
await prune(names);
console.log(
  `screenshots: ${names.length} total, ${copied} copied, ${missing.length} downloaded from LFS`,
);
