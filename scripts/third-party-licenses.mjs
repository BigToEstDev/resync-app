// The libraries a release ships and their licenses - one text file attached to the release
// (resync-<version>-THIRD_PARTY_LICENSES.txt, the link of "About": src/features/about/domain/AppInfo.ts):
// - the npm packages bundled into the UI - Vite's `build.license` of a build into a temporary folder (not `dist`:
//   the file is not shipped inside the app); dev dependencies are not bundled, so they are not listed;
// - the crates of the Rust side - `cargo about generate` (about.toml, about.hbs).
// Both are checked against one list of accepted licenses - `accepted` of about.toml: a license not in it fails the
// run, so a library under a license that does not go with GPL-3.0 is seen before a release.
//
// Usage: node scripts/third-party-licenses.mjs <output file>
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import process from "node:process";
import { build } from "vite";

const RULE = "=".repeat(80);

const output = process.argv[2];
if (!output) {
  fail("Usage: node scripts/third-party-licenses.mjs <output file>");
}

const accepted = acceptedLicenses(readFileSync("about.toml", "utf8"));
const npm = await npmPackages();
const rejected = npm.filter((pkg) => !isAccepted(pkg.identifier, accepted));
if (rejected.length > 0) {
  fail(
    "npm packages under licenses not accepted in about.toml:\n" +
      rejected
        .map((pkg) => `  ${pkg.name} ${pkg.version} - ${pkg.identifier ?? "no license"}`)
        .join("\n"),
  );
}

mkdirSync(path.dirname(path.resolve(output)), { recursive: true });
writeFileSync(output, `${npmText(npm)}\n\n${cratesText()}`);
console.log(`${output}: ${npm.length} npm packages and the crates`);

/** The `accepted = [ ... ]` list of about.toml - one list for both parts. */
function acceptedLicenses(toml) {
  const list = toml.match(/^accepted\s*=\s*\[([\s\S]*?)\]/m);
  if (!list) {
    fail("about.toml has no accepted = [ ... ]");
  }
  return new Set([...list[1].matchAll(/"([^"]+)"/g)].map((match) => match[1]));
}

/** An SPDX expression is accepted when one of its OR choices has every AND part accepted. */
function isAccepted(identifier, licenses) {
  if (!identifier) {
    return false;
  }
  return identifier
    .replace(/[()]/g, "")
    .split(/\s+OR\s+/)
    .some((choice) => choice.split(/\s+AND\s+/).every((id) => licenses.has(id.trim())));
}

/** The npm packages of the built UI with their license texts: [{ name, version, identifier, text }]. */
async function npmPackages() {
  const outDir = mkdtempSync(path.join(tmpdir(), "resync-licenses-"));
  try {
    await build({
      logLevel: "warn",
      build: { outDir, emptyOutDir: true, license: { fileName: "licenses.json" } },
    });
    return JSON.parse(readFileSync(path.join(outDir, "licenses.json"), "utf8"));
  } finally {
    rmSync(outDir, { recursive: true, force: true });
  }
}

function npmText(packages) {
  const lines = [
    "ReSync - the npm packages of the UI and their licenses",
    RULE,
    ...packages.map((pkg) => `${pkg.name} ${pkg.version} - ${pkg.identifier}`),
  ];
  for (const pkg of packages) {
    lines.push(
      "",
      RULE,
      `${pkg.name} ${pkg.version} - ${pkg.identifier}`,
      RULE,
      (pkg.text ?? "").trim(),
    );
  }
  return lines.join("\n");
}

/**
 * The crates part - cargo about fails by itself on a license not accepted (`--fail`). Into a file (`-o`), not
 * stdout: on Windows cargo about refuses a redirected output.
 */
function cratesText() {
  const dir = mkdtempSync(path.join(tmpdir(), "resync-crates-"));
  const file = path.join(dir, "crates.txt");
  try {
    const about = spawnSync(
      "cargo",
      ["about", "generate", "--locked", "--fail", "-o", file, "about.hbs"],
      {
        stdio: "inherit",
      },
    );
    if (about.status !== 0) {
      fail(`cargo about failed (${about.error?.message ?? `exit ${about.status}`})`);
    }
    return readFileSync(file, "utf8");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function fail(message) {
  console.error(message);
  process.exit(1);
}
