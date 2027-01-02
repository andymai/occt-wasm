/**
 * Guards scripts/bench-check.js, the CI performance gate.
 *
 * The gate normalizes results by a runner speed factor before comparing, because
 * back to back CI runs of identical code differ by 23-42% per benchmark on shared
 * runners. Getting that normalization wrong is invisible in CI: too aggressive and
 * real regressions are absorbed, too weak and every slow runner turns the build
 * red until someone stops reading the gate. Neither failure mode announces itself,
 * so the arithmetic is pinned here rather than left to the next slow runner.
 *
 * Needs no WASM build; it drives the script over fixture JSON via the
 * BENCH_BASELINE_PATH / BENCH_RESULTS_PATH overrides.
 */
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";

const ROOT = join(import.meta.dirname, "..");
const SCRIPT = join(ROOT, "scripts", "bench-check.js");

const BASELINE: Record<string, number> = {
    "makeBox ×100": 3.5,
    "fuse ×10": 62.1,
    "translate ×1000": 55.6,
    "mesh sphere (tol=0.01)": 0.47,
    "exportSTEP ×10": 27.1,
    "translateBatch ×1000": 55.0,
    "booleanPipeline ×3": 13.4,
    "gridfinity plate cutAll 3×3": 116.9,
    "gridfinity bin fuseAll 5": 58.3,
    "meshBatch ×10 spheres": 0.86,
    "interpolatePoints ×50 push_back": 6.43,
    "interpolatePoints ×50 bulk": 3.7,
};

let dir: string;

const scale = (factor: number): Record<string, number> =>
    Object.fromEntries(Object.entries(BASELINE).map(([name, ms]) => [name, ms * factor]));

type Rounds = Record<string, number> | Record<string, number>[];

function check(
    results: Rounds,
    baseline: Rounds = BASELINE,
    required?: { head: Record<string, number>; base: Record<string, number> }
): { status: number; stdout: string } {
    const write = (name: string, rounds: Rounds) =>
        [rounds].flat().map((round, index) => {
            const path = join(dir, `${name}-${index}.json`);
            writeFileSync(path, JSON.stringify(round));
            return path;
        }).join(":");
    const proc = spawnSync("node", [SCRIPT], {
        encoding: "utf8",
        env: {
            ...process.env,
            BENCH_BASELINE_PATH: write("baseline", baseline),
            BENCH_RESULTS_PATH: write("results", results),
            ...(required && {
                BENCH_REQUIRED_PATH: write("required", required.head),
                BENCH_BASE_REQUIRED_PATH: write("base-required", required.base),
            }),
        },
    });
    return { status: proc.status ?? -1, stdout: proc.stdout + proc.stderr };
}

beforeAll(() => {
    dir = mkdtempSync(join(tmpdir(), "bench-check-"));
});

afterAll(() => {
    rmSync(dir, { recursive: true, force: true });
});

describe("bench-check", () => {
    it("passes a run that matches the baseline exactly", () => {
        const { status, stdout } = check(scale(1));
        expect(status).toBe(0);
        expect(stdout).toContain("No performance regressions detected");
    });

    it("passes a uniformly slow runner and reports the factor", () => {
        const { status, stdout } = check(scale(1.3));
        expect(status).toBe(0);
        expect(stdout).toContain("Runner speed factor: 1.30×");
        expect(stdout).toContain("No performance regressions detected");
    });

    it("passes a uniformly fast runner", () => {
        const { status, stdout } = check(scale(0.75));
        expect(status).toBe(0);
        expect(stdout).toContain("Runner speed factor: 0.75×");
        expect(stdout).toContain("No performance regressions detected");
    });

    it("fails one benchmark that moves against the trend", () => {
        const results = scale(1);
        results["gridfinity plate cutAll 3×3"] *= 1.25;
        const { status, stdout } = check(results);
        expect(status).toBe(1);
        expect(stdout).toContain("REGRESSION: gridfinity plate cutAll 3×3");
        expect(stdout).toContain("1 benchmark(s) regressed");
    });

    it("still fails that benchmark when the whole runner is slow", () => {
        const results = scale(1.3);
        results["gridfinity plate cutAll 3×3"] *= 1.25;
        const { status, stdout } = check(results);
        expect(status).toBe(1);
        expect(stdout).toContain("REGRESSION: gridfinity plate cutAll 3×3");
    });

    it("fails a change that slows half of the benchmarks at once", () => {
        const results = scale(1);
        const booleans = Object.keys(BASELINE).filter((name) => /fuse|cut|boolean|translate/i.test(name));
        expect(booleans).toHaveLength(6);
        for (const name of booleans) results[name] *= 1.2;
        const { status, stdout } = check(results);
        expect(status).toBe(1);
        for (const name of booleans) expect(stdout).toContain(`REGRESSION: ${name}`);
    });

    it("ignores a large relative move that is under the sub-millisecond floor", () => {
        const results = scale(1);
        results["mesh sphere (tol=0.01)"] *= 1.5; // 0.47ms -> 0.71ms, +50% but +0.24ms
        const { status, stdout } = check(results);
        expect(status).toBe(0);
        expect(stdout).toContain("OK (sub-1ms noise): mesh sphere");
    });

    it("ignores a sub-ms benchmark swing that clears the old 0.5ms floor but not 1ms", () => {
        // meshBatch 0.86ms -> 1.46ms: +0.6ms of jitter, which failed the build
        // under the old 0.5ms floor even though a 0.6ms swing on a 0.86ms benchmark
        // is not separable from scheduling noise on a shared runner.
        const results = scale(1);
        results["meshBatch ×10 spheres"] += 0.6;
        const { status, stdout } = check(results);
        expect(status).toBe(0);
        expect(stdout).toContain("OK (sub-1ms noise): meshBatch ×10 spheres");
    });

    it("does not flag a benchmark that ran faster than baseline but normalized above it", () => {
        // Fast runner (0.72x) on which exportSTEP only reaches 0.86x because its
        // fixed STEP-schema cost does not scale with runner speed. Dividing its raw
        // 0.86x by the pack's 0.72x factor lands it ~19% "over" the baseline, but
        // it ran faster than baseline in raw terms, so it is a normalization
        // artifact, not a regression.
        const results = scale(0.72);
        results["exportSTEP ×10"] = BASELINE["exportSTEP ×10"] * 0.86;
        const { status, stdout } = check(results);
        expect(status).toBe(0);
        expect(stdout).toContain("OK (normalization artifact, raw <= baseline): exportSTEP");
        expect(stdout).toContain("No performance regressions detected");
    });

    it("fails when the results are missing a baseline benchmark", () => {
        const results = scale(1);
        delete results["fuse ×10"];
        const { status, stdout } = check(results);
        expect(status).toBe(1);
        expect(stdout).toContain("baseline benchmark(s) missing from results");
    });

    it("reports a benchmark with no baseline entry as NEW", () => {
        const results = { ...scale(1), "brand new benchmark": 12.0 };
        const { status, stdout } = check(results);
        expect(status).toBe(0);
        expect(stdout).toContain("brand new benchmark: NEW (no baseline)");
    });

    it("takes the fastest round of each benchmark on both sides", () => {
        const slowed = { ...scale(1.2), "booleanPipeline ×3": BASELINE["booleanPipeline ×3"]! * 2 };
        const fast = check([slowed, scale(1)], [scale(1), scale(1.4)]);
        expect(fast.status).toBe(0);

        const regressed = { ...scale(1), "booleanPipeline ×3": BASELINE["booleanPipeline ×3"]! * 1.2 };
        const slow = check([slowed, regressed], [scale(1), scale(1.4)]);
        expect(slow.status).toBe(1);
        expect(slow.stdout).toContain("REGRESSION: booleanPipeline ×3");
        expect(slow.stdout).toContain("1 benchmark(s) regressed");
    });

    it("fails when one round of the results lacks a benchmark, also a new one", () => {
        const withNew = { ...scale(1), "brand new ×1": 9 };
        for (const rounds of [[withNew, scale(1)], [scale(1), withNew]]) {
            const { status, stdout } = check(rounds);
            expect(status).toBe(1);
            expect(stdout).toContain("brand new ×1");
        }
    });

    it("accepts a baseline round that lacks a benchmark, and fails when all of them do", () => {
        const partial = scale(1);
        delete partial["fuse ×10"];
        const required = { head: BASELINE, base: BASELINE };
        expect(check(scale(1), [partial, scale(1)], required).status).toBe(0);

        const { status, stdout } = check(scale(1), [partial, partial], required);
        expect(status).toBe(1);
        expect(stdout).toContain("fuse ×10");
    });

    it("fails when the measured baseline was not written", () => {
        const resultsPath = join(dir, "only-results.json");
        writeFileSync(resultsPath, JSON.stringify(scale(1)));
        const proc = spawnSync("node", [SCRIPT], {
            encoding: "utf8",
            env: { ...process.env, BENCH_BASELINE_PATH: join(dir, "absent.json"), BENCH_RESULTS_PATH: resultsPath },
        });
        expect(proc.status).toBe(1);
        expect(proc.stderr).toContain("absent.json");
    });

    it("accepts a new benchmark that the base branch cannot run", () => {
        const withNew = { ...scale(1), "brand new ×1": 9 };
        const { status, stdout } = check(withNew, BASELINE, { head: withNew, base: BASELINE });
        expect(status).toBe(0);
        expect(stdout).toContain("brand new ×1: NEW (no baseline)");
    });

    it("fails when a required benchmark is absent from both sides", () => {
        const fewer = scale(1);
        delete fewer["fuse ×10"];
        const { status, stdout } = check(fewer, fewer, { head: BASELINE, base: BASELINE });
        expect(status).toBe(1);
        expect(stdout).toContain("fuse ×10");
    });

    it("skips normalization when too few benchmarks are shared to trust the median", () => {
        const few = Object.fromEntries(Object.entries(BASELINE).slice(0, 3));
        const { status, stdout } = check(
            Object.fromEntries(Object.entries(few).map(([n, ms]) => [n, ms * 1.3])),
            few
        );
        expect(stdout).toContain("comparing raw medians");
        expect(status).toBe(1); // 1.3x is a real regression when nothing cancels it
    });
});
