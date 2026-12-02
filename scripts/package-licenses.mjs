#!/usr/bin/env node
// Gives each published package the license texts and SOURCE.txt.
//
//   --npm    copy them into ts/ (run by the `prepack` script; gitignored there)
//   --write  refresh the committed copies in crate/ (`cargo publish` needs them committed)
//   --check  fail if a crate/ copy is stale or a package would ship without a file
//
// The npm publish job has no submodule checkout, so --npm takes the OCCT texts
// from crate/, and --check holds those to the pinned OCCT commit.
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

const OWN_TEXTS = ["LICENSE-MIT", "LICENSE-APACHE"];
const OCCT_TEXTS = ["LICENSE_LGPL_21.txt", "OCCT_LGPL_EXCEPTION.txt"];
const THIRD_PARTY_TEXTS = ["LICENSE_RAPIDJSON.txt"];
const SHIPPED = [...OWN_TEXTS, ...OCCT_TEXTS, ...THIRD_PARTY_TEXTS, "SOURCE.txt"];

const read = (...path) => readFileSync(join(root, ...path), "utf8");
// A fetch that stops to ask for credentials must fail, not hang the job.
const run = (command, args, cwd = root) =>
    execFileSync(command, args, {
        cwd,
        encoding: "utf8",
        stdio: ["ignore", "pipe", "pipe"],
        env: { ...process.env, GIT_TERMINAL_PROMPT: "0" },
        timeout: 300_000,
    });

function occtCommit() {
    const entry = run("git", ["ls-files", "--stage", "--", "occt"]).match(/^160000 ([0-9a-f]{40}) /);
    if (!entry) throw new Error("the index holds no occt submodule");
    return entry[1];
}

function occtUrl() {
    return run("git", ["config", "--file", ".gitmodules", "submodule.occt.url"]).trim();
}

function sourceNote(tagLine) {
    return `Source of the WebAssembly in this package

The WebAssembly includes Open CASCADE Technology (OCCT) and the occt-wasm C++
facade, compiled with Emscripten. This software uses facilities of the Open CASCADE
Technology software.

occt-wasm:   https://github.com/andymai/occt-wasm
${tagLine}
OCCT:        ${occtUrl().replace(/\.git$/, "")}
OCCT commit: ${occtCommit()}

The release tag pins that OCCT commit as its \`occt\` submodule.

To build it with a changed OCCT, install Rust, emsdk 5.0.3, CMake and Ninja, then:

    git clone https://github.com/andymai/occt-wasm
    cd occt-wasm
    git checkout <release tag>
    git submodule update --init
    # change the files in occt/
    bash scripts/fetch-rapidjson.sh
    cargo xtask build-occt
    cargo xtask build --release         # the npm package
    cargo xtask build-wasi --release    # the Rust crate

Licenses

    OCCT:           LGPL-2.1-only WITH OCCT-exception-1.0
                    (LICENSE_LGPL_21.txt, OCCT_LGPL_EXCEPTION.txt)
    RapidJSON:      MIT
                    (LICENSE_RAPIDJSON.txt)
    occt-wasm code: MIT OR Apache-2.0
                    (LICENSE-MIT, LICENSE-APACHE)
`;
}

function npmSourceNote() {
    const { version } = JSON.parse(read("ts", "package.json"));
    return sourceNote(`Release tag: v${version}`);
}

function crateSourceNote() {
    const version = read("crate", "Cargo.toml").match(/^version\s*=\s*"([^"]+)"/m)?.[1];
    if (!version) throw new Error("crate/Cargo.toml has no version");
    // release-please rewrites the version on the marked line in its release PR.
    return sourceNote(`Release tag: crate-v${version}  # x-release-please-version`);
}

function writeNpm() {
    for (const name of [...OWN_TEXTS, ...THIRD_PARTY_TEXTS]) {
        copyFileSync(join(root, name), join(root, "ts", name));
    }
    for (const name of OCCT_TEXTS) copyFileSync(join(root, "crate", name), join(root, "ts", name));
    writeFileSync(join(root, "ts", "SOURCE.txt"), npmSourceNote());
}

/** Reads files at the pinned OCCT commit, from the checkout or by a fetch of that commit. */
function withPinnedOcct(use) {
    const commit = occtCommit();
    const checkout = join(root, "occt");
    if (existsSync(join(checkout, ".git")) && run("git", ["rev-parse", "HEAD"], checkout).trim() === commit) {
        return use((name) => run("git", ["show", `${commit}:${name}`], checkout));
    }
    const scratch = mkdtempSync(join(tmpdir(), "occt-licenses-"));
    try {
        run("git", ["init", "--quiet"], scratch);
        run("git", ["remote", "add", "origin", occtUrl()], scratch);
        run("git", ["fetch", "--quiet", "--depth=1", "--filter=blob:none", "origin", commit], scratch);
        return use((name) => run("git", ["show", `${commit}:${name}`], scratch));
    } finally {
        rmSync(scratch, { recursive: true, force: true });
    }
}

function expectedCrateFiles(readOcct) {
    return new Map([
        ...[...OWN_TEXTS, ...THIRD_PARTY_TEXTS].map((name) => [name, read(name)]),
        ...OCCT_TEXTS.map((name) => [name, readOcct(name)]),
        ["SOURCE.txt", crateSourceNote()],
    ]);
}

function writeCrate() {
    withPinnedOcct((readOcct) => {
        for (const [name, text] of expectedCrateFiles(readOcct)) {
            writeFileSync(join(root, "crate", name), text);
        }
    });
}

function check() {
    const problems = [];

    withPinnedOcct((readOcct) => {
        for (const [name, text] of expectedCrateFiles(readOcct)) {
            const path = join(root, "crate", name);
            if (!existsSync(path) || readFileSync(path, "utf8") !== text) {
                problems.push(`crate/${name} is missing or stale. Run: node scripts/package-licenses.mjs --write`);
            }
        }
    });

    // The dry run runs `prepack`, so this also proves that npm creates the files.
    for (const name of SHIPPED) rmSync(join(root, "ts", name), { force: true });
    const packOutput = run("npm", ["pack", "--dry-run", "--json"], join(root, "ts"));
    const [pack] = JSON.parse(packOutput.slice(packOutput.search(/^\[/m)));
    const npmFiles = new Set(pack.files.map((file) => file.path));
    for (const name of SHIPPED) {
        if (!npmFiles.has(name)) problems.push(`the npm package would ship without ${name}`);
    }

    const crateFiles = new Set(
        run("cargo", ["package", "--list", "--allow-dirty", "--package", "occt-wasm"]).split("\n"),
    );
    for (const name of SHIPPED) {
        if (!crateFiles.has(name)) problems.push(`the crate would ship without ${name}`);
    }

    if (problems.length > 0) {
        console.error(problems.join("\n"));
        process.exit(1);
    }
    console.log(`Both packages ship ${SHIPPED.join(", ")}.`);
}

const modes = { "--npm": writeNpm, "--write": writeCrate, "--check": check };
const mode = modes[process.argv[2]];
if (!mode) {
    console.error(`usage: node scripts/package-licenses.mjs ${Object.keys(modes).join(" | ")}`);
    process.exit(2);
}
mode();
