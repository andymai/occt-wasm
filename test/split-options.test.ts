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

    it("forwards fuzzyValue so a nearly coincident tool merges", () => {
        const box = kernel.makeBox(10, 10, 10);
        // The tool overlaps the box by only 1e-5, just outside OCCT's default
        // tolerance; without fuzzy it leaves a thin sliver, with 1e-4 it does
        // not split the box at all.
        const nearlyCoincident = kernel.translate(kernel.makeBox(5, 20, 20), 10 - 1e-5, -5, -5);
        const plain = kernel.split(box, [nearlyCoincident]);
        const merged = kernel.split(box, [nearlyCoincident], { fuzzyValue: 1e-4 });
        expect(splitSolids(plain)).toBe(2);
        expect(splitSolids(merged)).toBe(1);
        expect(kernel.getSubShapes(merged, "face").length).toBe(6);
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
        const a = kernel.makeBox(10, 10, 10);
        const b = kernel.translate(kernel.makeBox(10, 10, 10), 0, 10, 0);
        const fused = kernel.fuse(a, b);
        const tool = kernel.translate(kernel.makeBox(5, 5, 20), 8, 5, -5);
        const plain = kernel.split(fused, [tool]);
        const simplified = kernel.split(fused, [tool], {
            simplify: true,
            simplifyAngularTolerance: 1e-3,
        });
        const disabled = kernel.split(fused, [tool], {
            simplify: true,
            simplifyEdges: false,
            simplifyFaces: false,
        });
        expect(kernel.getVolume(simplified)).toBeCloseTo(kernel.getVolume(plain), 6);
        expect(kernel.getSubShapes(plain, "face").length).toBe(16);
        expect(kernel.getSubShapes(simplified, "face").length).toBe(13);
        expect(kernel.getSubShapes(disabled, "face").length).toBe(16);
        // SimplifyResult must not mutate the stored argument shape.
        expect(kernel.getSubShapes(fused, "face").length).toBe(10);
    });

    it("rejects an unknown glue value", () => {
        const box = kernel.makeBox(10, 10, 10);
        const knife = kernel.makeBox(5, 20, 20);
        expect(() => kernel.split(box, [knife], { glue: 99 })).toThrow(/glue/);
    });
});