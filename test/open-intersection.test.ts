/**
 * Booleans of tori that touch while they cross. OCCT stopped the curve of the
 * intersection early at the point of contact, did not split the faces there,
 * and gave a wrong volume with no error.
 */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

// eslint-disable-next-line @typescript-eslint/no-explicit-any
let kernel: any;

beforeAll(async () => {
    const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
    const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");
    const createModule = (await import(jsPath)).default;
    const Module = await createModule({
        locateFile: (p: string) => (p.endsWith(".wasm") ? wasmPath : p),
    });
    const mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    kernel = new (mod.OcctKernel as any)(Module);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const about = (x: number, y: number, z: number) => ({ point: { x: 0, y: 0, z: 0 }, direction: { x, y, z } });

/** The volumes of fuse, cut and common agree with the volumes of the operands. */
function expectPartition(a: number, b: number): number {
    const [fused, rest, shared] = ["fuse", "cut", "common"].map((op) => {
        const result = kernel[op](a, b);
        expect(kernel.isValid(result)).toBe(true);
        return kernel.getVolume(result);
    });
    const [volumeA, volumeB] = [kernel.getVolume(a), kernel.getVolume(b)];
    expect(shared).toBeGreaterThan(0);
    expect(Math.abs(rest + shared - volumeA)).toBeLessThan(1e-3 * volumeA);
    expect(Math.abs(fused + shared - volumeA - volumeB)).toBeLessThan(1e-3 * volumeA);
    return shared;
}

describe("tori that touch while they cross", () => {
    const ring = (radius: number, turn: number) =>
        kernel.rotate(kernel.rotate(kernel.makeTorus(radius, 4), about(1, 0, 0), Math.PI / 2), about(0, 0, 1), turn);

    // The common volumes come from a grid of points, and are correct to about 1%.
    it.each([
        [7, 1110],
        [7.5, 1114],
        [7.9, 1114.5],
        [8.1, 1109.8],
    ])("two rings of radius %d on one centre", (radius, common) => {
        const shared = expectPartition(ring(radius, 0), ring(radius, Math.PI / 4));
        expect(Math.abs(shared - common)).toBeLessThan(0.01 * common);
    });

    const slotted = () =>
        kernel.cut(kernel.makeTorus(10, 3), kernel.translate(kernel.makeBox(4, 40, 20), -2, -20, 0));

    it("a torus with a slot, and the torus moved by 0.5", () => {
        const moved = kernel.translate(kernel.makeTorus(10, 3), 0.5, 0, 0);
        expectPartition(slotted(), moved);
        expect(kernel.getVolume(kernel.cut(slotted(), moved))).toBeCloseTo(118.7, 0);
    });

    it.each(["fuse", "cut", "common"])("%s refuses the torus moved by 0.1", (op) => {
        const moved = kernel.translate(kernel.makeTorus(10, 3), 0.1, 0, 0);
        expect(() => kernel[op](slotted(), moved)).toThrow(/found only a part of their intersection/);
    });

    it("booleanOp gives BOOLEAN_FAILED, as cut does", () => {
        const moved = kernel.translate(kernel.makeTorus(10, 3), 0.1, 0, 0);
        expect(() => kernel.booleanOp(1, [slotted()], [moved])).toThrow(
            expect.objectContaining({
                code: "BOOLEAN_FAILED",
                message: expect.stringContaining("found only a part of their intersection"),
            }),
        );
    });
});
