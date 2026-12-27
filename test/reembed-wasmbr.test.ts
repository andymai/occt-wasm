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
// The user's git configuration can rewrite a URL, and only the file protocol keeps a push off the network.
const env = {
    ...Object.fromEntries(Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_"))),
    GIT_CONFIG_GLOBAL: "/dev/null",
    GIT_CONFIG_SYSTEM: "/dev/null",
    GIT_ALLOW_PROTOCOL: "file",
};

const git = (...args: string[]) => execFileSync("git", args, { cwd: repo, encoding: "utf8", env }).trim();

const executable = (path: string, body: string) => {
    writeFileSync(path, `#!/usr/bin/env bash\n${body}\n`);
    chmodSync(path, 0o755);
};

const reembed = (...args: string[]) =>
    spawnSync("bash", [SCRIPT, ...args], {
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
        `case "$1 $2" in
"run list")
    if [[ "$*" == *"--commit $(git rev-parse HEAD) "* ]]; then echo "7 completed failure"; fi ;;
"run download") cp "${join(root, "fresh.br")}" "$7/occt-wasm.wasm.br" ;;
"pr checkout")
    git checkout -q -b contributor/main
    for key in remote pushRemote; do
        git config branch.contributor/main.$key https://github.com/contributor/occt-wasm.git
    done
    git config branch.contributor/main.merge refs/heads/main ;;
"pr view") echo "contributor/occt-wasm main" ;;
"config get") echo https ;;
esac`,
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

    it("pushes to the branch of the pull request in its fork", () => {
        writeFileSync(join(repo, BLOB), "stale");
        commitAll();
        const bare = (owner: string) => {
            const path = join(root, "github", owner, "occt-wasm.git");
            git("clone", "-q", "--bare", repo, path);
            return path;
        };
        const [base, fork] = [bare("andymai"), bare("contributor")];
        const before = git("rev-parse", "HEAD");
        git("config", `url.${join(root, "github")}/.insteadOf`, "https://github.com/");
        git("remote", "add", "origin", "https://github.com/andymai/occt-wasm.git");

        const { status, stderr } = reembed("12", "--push");
        expect(stderr).not.toMatch(/error|fatal/);
        expect(status).toBe(0);
        expect(git("rev-parse", "HEAD")).not.toBe(before);
        expect(git("-C", fork, "rev-parse", "main")).toBe(git("rev-parse", "HEAD"));
        expect(git("-C", base, "rev-parse", "main")).toBe(before);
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
