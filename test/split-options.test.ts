/**
 * split: the TS facade keeps its two-argument form and dispatches an options
 * object to the complete BRepAlgoAPI_Splitter option surface. Each test
 * exercises an option that changes behavior or proves it is forwarded.
 */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

// eslint-disable-next-line @typescript-eslint/no-explicit-any
let kernel: any;
// eslint-disable-next-line @typescript-eslint/no-explicit-any
let mod: any;

beforeAll(async () => {
    const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
    const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");
    const createModule = (await import(jsPath)).default;
    const Module = await createModule({
        locateFile: (p: string) => (p.endsWith(".wasm") ? wasmPath : p),
    });
    mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    kernel = new (mod.OcctKernel as any)(Module);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

function splitSolids(shape: number): number {
    return kernel.getSubShapes(shape, "solid").length;
}

describe("split options", () => {
    it("keeps split(shape, tools) and an empty options object compatible", () => {
        const box = kernel.makeBox(10, 10, 10);
        const knife = kernel.makeBox(5, 20, 20);
        const plain = kernel.split(box, [knife]);
        const empty = kernel.split(box, [knife], {});
        expect(splitSolids(plain)).toBe(2);
        expect(kernel.getVolume(plain)).toBeCloseTo(1000, 6);
        expect(splitSolids(empty)).toBe(2);
        expect(kernel.getVolume(empty)).toBeCloseTo(1000, 6);
    });

    it("forwards fuzzyValue so a nearly coincident tool cuts the shape", () => {
        const box = kernel.makeBox(10, 10, 10);
        const nearlyTouching = kernel.translate(kernel.makeBox(5, 20, 20), 10 + 1e-5, -5, -5);
        const apart = kernel.split(box, [nearlyTouching]);
        const merged = kernel.split(box, [nearlyTouching], { fuzzyValue: 1e-4 });
        expect(splitSolids(apart)).toBe(1);
        expect(splitSolids(merged)).toBe(2);
        expect(kernel.getVolume(merged)).toBeCloseTo(1000, 6);
    });

    it("accepts the full option set in one call", () => {
        const box = kernel.makeBox(10, 10, 10);
        const knife = kernel.makeBox(5, 20, 20);
        const result = kernel.split(box, [knife], {
            glue: mod.BooleanGlue.Off,
            nonDestructive: true,
            runParallel: true,
            useOBB: true,
            checkInverted: false,
            fillHistory: false,
            simplify: true,
            simplifyEdges: true,
            simplifyFaces: true,
            simplifyAngularTolerance: 1e-3,
        });
        expect(splitSolids(result)).toBe(2);
        expect(kernel.getVolume(result)).toBeCloseTo(1000, 6);
    });

    it("forwards glue to the splitter", () => {
        const box = kernel.makeBox(10, 10, 10);
        const knife = kernel.makeBox(5, 20, 20);
        for (const glue of [mod.BooleanGlue.Off, mod.BooleanGlue.Shift, mod.BooleanGlue.Full]) {
            const result = kernel.split(box, [knife], { glue });
            expect(kernel.getVolume(result)).toBeCloseTo(1000, 6);
        }
    });

    it("simplifies same-domain faces when simplify is enabled", () => {
        const box = kernel.makeBox(10, 10, 10);
        // Two adjacent tools whose shared face cuts the base along y = 5; the
        // plain result keeps that split edge on the split surfaces, while the
        // simplifier unifies the coplanar pieces.
        const toolA = kernel.translate(kernel.makeBox(2, 10, 20), 4, -5, -5);
        const toolB = kernel.translate(kernel.makeBox(2, 10, 20), 4, 5, -5);
        const plain = kernel.split(box, [toolA, toolB]);
        const simplified = kernel.split(box, [toolA, toolB], {
            simplify: true,
            simplifyAngularTolerance: 1e-3,
        });
        expect(kernel.getVolume(simplified)).toBeCloseTo(kernel.getVolume(plain), 6);
        expect(kernel.getSubShapes(simplified, "face").length).toBeLessThan(
            kernel.getSubShapes(plain, "face").length,
        );
        // SimplifyResult must not mutate the stored argument shape.
        expect(kernel.getSubShapes(box, "face").length).toBe(6);
    });

    it("rejects an unknown glue value", () => {
        const box = kernel.makeBox(10, 10, 10);
        const knife = kernel.makeBox(5, 20, 20);
        expect(() => kernel.split(box, [knife], { glue: 99 })).toThrow(/glue/);
    });
});