/**
 * The worker proxy is a hand-written list. `npm run typecheck:tests` compares the
 * signature of each method here with the kernel, and fails when the proxy lacks it.
 */
import { describe, it, expect } from "vitest";
import { OcctKernel } from "../ts/src/index.js";
import type { OcctWorkerProxy } from "../ts/src/worker.js";

type Promised<K extends keyof OcctKernel> = OcctKernel[K] extends (...args: infer A) => infer R
    ? (...args: A) => Promise<R>
    : never;

const SHARED = ["curveOnSurfaceData", "interpolateUVCurveOnSurface", "wireEdgesOnFace", "shapeTolerance", "degeneratedShape"] as const;
type Shared = (typeof SHARED)[number];

const proxyMatchesKernel = (proxy: OcctWorkerProxy): { [K in Shared]: Promised<K> } => proxy;

describe("OcctWorkerProxy", () => {
    it("declares methods that the kernel has", () => {
        expect(proxyMatchesKernel).toBeTypeOf("function");
        for (const name of SHARED) expect(OcctKernel.prototype[name]).toBeTypeOf("function");
    });
});
