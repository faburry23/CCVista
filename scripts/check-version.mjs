// Checks that the three files that carry the version agree: Cargo.toml
// ([workspace.package]; every crate takes its version from there), app/src-tauri/
// tauri.conf.json and app/package.json. With a tag as its argument, it also checks that
// the tag is that version: `v0.2.0`, or `v0.2.0-rc.1` (the part from the first `-` on
// marks a pre-release and is not compared).
//   node scripts/check-version.mjs              the three files agree (make lint)
//   node scripts/check-version.mjs v0.2.0-rc.1  and the tag matches (release.yml)
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// CCBOARD_VERSION_ROOT: another folder to read the three files from, for trying the
// check on copies with a wrong version
const ROOT =
  process.env.CCBOARD_VERSION_ROOT ??
  resolve(dirname(fileURLToPath(import.meta.url)), "..");

function fail(message) {
  console.error(`check-version: ${message}`);
  process.exit(1);
}

function read(file) {
  try {
    return readFileSync(join(ROOT, file), "utf8");
  } catch (error) {
    fail(`cannot read ${file}: ${error.message}`);
  }
}

// The `version = "…"` line of the [workspace.package] table, and of no other table.
function cargoVersion(text) {
  let inTable = false;
  for (const line of text.split("\n")) {
    const header = line.match(/^\s*\[([^\]]+)\]\s*(#.*)?$/);
    if (header) {
      inTable = header[1].trim() === "workspace.package";
      continue;
    }
    const version = inTable && line.match(/^\s*version\s*=\s*"([^"]*)"/);
    if (version) return version[1];
  }
  return undefined;
}

function jsonVersion(file) {
  try {
    return JSON.parse(read(file)).version;
  } catch (error) {
    fail(`${file} is not JSON: ${error.message}`);
  }
}

const versions = [
  ["Cargo.toml", cargoVersion(read("Cargo.toml"))],
  [
    "app/src-tauri/tauri.conf.json",
    jsonVersion("app/src-tauri/tauri.conf.json"),
  ],
  ["app/package.json", jsonVersion("app/package.json")],
];
const listed = versions
  .map(([file, version]) => `  ${file}: ${version ?? "(none)"}`)
  .join("\n");

for (const [file, version] of versions) {
  if (typeof version !== "string" || !/^\d+\.\d+\.\d+$/.test(version)) {
    fail(`${file} has no version of the form 1.2.3\n${listed}`);
  }
}
const version = versions[0][1];
if (versions.some(([, other]) => other !== version)) {
  fail(`the version files disagree\n${listed}`);
}

if (process.argv.length > 3) fail("one argument at most: the tag");
const tag = process.argv[2];
if (tag === undefined) {
  console.log(`check-version: ${version} in all three files`);
} else {
  const parts = tag.match(/^v(\d+\.\d+\.\d+)(-[0-9A-Za-z][0-9A-Za-z.-]*)?$/);
  if (!parts) {
    fail(`the tag "${tag}" is not of the form v1.2.3 or v1.2.3-rc.1`);
  }
  if (parts[1] !== version) {
    fail(
      `the tag ${tag} is version ${parts[1]}, the files say ${version}\n${listed}`,
    );
  }
  console.log(
    `check-version: the tag ${tag} matches ${version} in all three files`,
  );
}
