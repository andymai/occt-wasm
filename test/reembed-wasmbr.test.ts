import { execFileSync, spawnSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { brotliCompressSync, constants } from "node:zlib";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

const SCRIPT = resolve(import.meta.dirname, "../scripts/reembed-wasmbr.sh");
const BLOB = "crate/src/occt-wasm.wasm.br";

let root: string;
let repo: string;

// In a git hook, GIT_DIR and its siblings point at the real repository and win over `cwd`.
const env = Object.fromEntries(Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_")));

const git = (...args: string[]) => execFileSync("git", args, { cwd: repo, encoding: "utf8", env }).trim();

const executable = (path: string, body: string) => {
    writeFileSync(path, `#!/usr/bin/env bash\n${body}\n`);
    chmodSync(path, 0o755);
};

const reembed = () =>
    spawnSync("bash", [SCRIPT], {
        cwd: repo,
        encoding: "utf8",
        env: { ...env, PATH: `${join(root, "bin")}:${process.env["PATH"]}` },
    });

beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "reembed-"));
    repo = join(root, "repo");
    mkdirSync(join(repo, "crate/src"), { recursive: true });
    mkdirSync(join(root, "bin"));

    // Random bytes do not compress, so the blob passes the script's check for a small placeholder.
    const wasm = Buffer.concat([Buffer.from("0061736d", "hex"), randomBytes(1_100_000)]);
    const fast = { params: { [constants.BROTLI_PARAM_QUALITY]: 1 } };
    writeFileSync(join(root, "fresh.br"), brotliCompressSync(wasm, fast));
    executable(join(root, "bin/brotli"), `[[ $1 == -t ]] || node -e 'process.stdout.write(require("zlib").brotliDecompressSync(require("fs").readFileSync(process.argv[1])))' "$2"`);
    executable(
        join(root, "bin/gh"),
        `if [[ $2 == list ]]; then
    [[ "$*" == *"$(git rev-parse HEAD)"* ]] && echo "7 completed failure"
else
    cp "${join(root, "fresh.br")}" "$7/occt-wasm.wasm.br"
fi`,
    );

    git("init", "-q", "-b", "main");
    git("config", "user.name", "Test");
    git("config", "user.email", "test@example.com");
    git("config", "commit.gpgsign", "false");
    git("config", "core.hooksPath", "/dev/null");
});

afterEach(() => rmSync(root, { recursive: true, force: true }));

const commitAll = () => {
    git("add", "-A");
    git("commit", "-q", "-m", "init");
};

describe("reembed-wasmbr.sh", () => {
    it("commits the blob that CI built", () => {
        writeFileSync(join(repo, BLOB), "stale");
        commitAll();
        const { status, stderr } = reembed();
        expect(stderr).toBe("");
        expect(status).toBe(0);
        expect(readFileSync(join(repo, BLOB))).toEqual(readFileSync(join(root, "fresh.br")));
        expect(git("show", "--name-only", "--format=", "HEAD")).toBe(BLOB);
    });

    it("puts back a blob that the branch deleted", () => {
        writeFileSync(join(repo, "crate/src/lib.rs"), "");
        commitAll();
        const { status, stderr } = reembed();
        expect(stderr).toBe("");
        expect(status).toBe(0);
        expect(readFileSync(join(repo, BLOB))).toEqual(readFileSync(join(root, "fresh.br")));
    });

    it.each([
        ["a symlink in place of the blob", BLOB, "symlink"],
        ["a symlink in place of its folder", "crate/src", "crate/src is a symlink"],
        ["a folder that holds a symlink", `${BLOB}/occt-wasm.wasm.br`, "is a folder"],
    ])("refuses %s", (_, link, message) => {
        const outside = join(root, "outside");
        const victim = join(outside, "occt-wasm.wasm.br");
        mkdirSync(outside);
        writeFileSync(victim, "untouched");
        rmSync(join(repo, link), { recursive: true, force: true });
        mkdirSync(dirname(join(repo, link)), { recursive: true });
        symlinkSync(link === "crate/src" ? outside : victim, join(repo, link));
        commitAll();
        const { status, stderr } = reembed();
        expect(readFileSync(victim, "utf8")).toBe("untouched");
        expect(stderr).toContain(message);
        expect(status).toBe(1);
    });
});
