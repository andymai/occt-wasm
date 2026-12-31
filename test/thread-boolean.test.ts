/**
 * Booleans with a screw thread. The kernel checks the result with rays, and
 * OCCT needs up to 0.2 s for one ray through a helical face, so one boolean
 * took 20 to 220 s.
 */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { OcctKernel, type OcctModuleFactory, type ShapeHandle } from "../ts/src/index.ts";

const __dirname = dirname(fileURLToPath(import.meta.url));
const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");

let kernel: OcctKernel;

beforeAll(async () => {
    const createModule = ((await import(jsPath)) as { default: OcctModuleFactory }).default;
    kernel = await OcctKernel.init({ createModule, wasm: wasmPath });
}, 30_000);
afterEach(() => kernel.releaseAll());
afterAll(() => kernel?.[Symbol.dispose]());

describe("booleans with a screw thread", () => {
    const up = { x: 0, y: 0, z: 1 };
    const thread = (circle: ShapeHandle, start: number, height: number): ShapeHandle => {
        const path = kernel.makeHelixWire({ x: 0, y: 0, z: start }, up, 1.5, height, 3);
        return kernel.sweep(kernel.makeWire([circle]), path);
    };
    const fits = (): ShapeHandle =>
        thread(kernel.makeCircleEdge({ x: 3, y: 0, z: 1 }, { x: 0, y: 1, z: 0 }, 0.5), 1, 18);
    const timeOf = (action: () => void): number => {
        const start = performance.now();
        action();
        return performance.now() - start;
    };
    /** The time of a boolean, in units of a cut that needs no rays. A slow machine slows both. */
    const costOf = (boolean: () => void): number => {
        const [shaft, tool] = [kernel.makeCylinder(3, 20), fits()];
        return timeOf(boolean) / timeOf(() => kernel.cut(shaft, tool));
    };

    it("common of a shaft and its thread", () => {
        const [shaft, tool] = [kernel.makeCylinder(3, 20), fits()];
        const cost = costOf(() => {
            expect(kernel.getVolume(kernel.common(shaft, tool))).toBeCloseTo(82.544, 2);
        });
        expect(cost).toBeLessThan(6);
    }, 120_000);

    it("fuse with a thread whose profile lies along its path", () => {
        const shaft = kernel.makeCylinder(3, 8);
        const tool = thread(kernel.makeCircleEdge({ x: 0, y: 0, z: 0 }, up, 0.75), 0, 6);
        const cost = costOf(() => {
            expect(() => kernel.fuse(shaft, tool)).toThrow(/only a part of their intersection/);
        });
        expect(cost).toBeLessThan(6);
    }, 120_000);
});
