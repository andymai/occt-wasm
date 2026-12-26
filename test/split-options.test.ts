/**
 * split: the TS facade keeps its two-argument form and dispatches an options
 * object to the BRepAlgoAPI_Splitter setters that change geometry. Each
 * option has a direct behavioral test, including the default values OCCT uses.
 */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

// eslint-disable-next-line @typescript-eslint/no-explicit-any
let kernel: any;
// eslint-disable-next-line @typescript-eslint/no-explicit-any
let mod: any;
const BOUND = 1_000_000;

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

function subShapeHashes(shape: number, type: string): number[] {
    return kernel.subShapeHashes(shape, type, BOUND);
}

function sharedSubShapeCount(a: number, b: number, type: string): number {
    const hashes = new Set(subShapeHashes(b, type));
    return subShapeHashes(a, type).filter((h: number) => hashes.has(h)).length;
}

function freshSplit(options?: Record<string, unknown>) {
    const box = kernel.makeBox(10, 10, 10);
    const knife = kernel.makeBox(5, 20, 20);
    const result = kernel.split(box, [knife], options);
    return { box, result };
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

    // Gluing is for operands that only touch: Shift where the faces overlap in
    // part, Full where they coincide. The result is then that of Off.
    for (const [mode, shift, faces] of [["Shift", 5, 7], ["Full", 0, 6]] as const) {
        it(`gives the result of Off with glue ${mode} where the shapes only touch`, () => {
            const box = kernel.makeBox(10, 10, 10);
            const tool = kernel.translate(kernel.makeBox(10, 10, 10), 10, shift, 0);
            for (const glue of [mod.BooleanGlue.Off, mod.BooleanGlue[mode]]) {
                const result = kernel.split(box, [tool], { glue });
                expect(kernel.isValid(result)).toBe(true);
                expect(splitSolids(result)).toBe(1);
                expect(kernel.getSubShapes(result, "face").length).toBe(faces);
                expect(kernel.getVolume(result)).toBeCloseTo(1000, 6);
            }
        });
    }

    it("forwards glue, which skips the intersection of faces that cross", () => {
        expect(splitSolids(freshSplit({ glue: mod.BooleanGlue.Off }).result)).toBe(2);
        expect(splitSolids(freshSplit({ glue: mod.BooleanGlue.Full }).result)).toBe(1);
    });

    it("reads options from getters on a class instance", () => {
        class Options {
            get glue() {
                return 99;
            }
        }
        expect(() => freshSplit(new Options() as unknown as Record<string, unknown>)).toThrow(/glue/);
    });

    it("accepts all supported options in one call", () => {
        const box = kernel.makeBox(10, 10, 10);
        const knife = kernel.makeBox(5, 20, 20);
        const result = kernel.split(box, [knife], {
            fuzzyValue: 1e-4,
            glue: mod.BooleanGlue.Off,
            nonDestructive: true,
            checkInverted: false,
        });
        expect(splitSolids(result)).toBe(2);
        expect(kernel.getVolume(result)).toBeCloseTo(1000, 6);
    });

    it("reuses argument subshapes by default and copies them in non-destructive mode", () => {
        const destructive = freshSplit();
        const explicitDestructive = freshSplit({ nonDestructive: false });
        const nonDestructive = freshSplit({ nonDestructive: true });

        for (const { box, result } of [destructive, explicitDestructive, nonDestructive]) {
            expect(splitSolids(result)).toBe(2);
            expect(kernel.getVolume(result)).toBeCloseTo(1000, 6);
            expect(kernel.isValid(result)).toBe(true);
            expect(kernel.isValid(box)).toBe(true);
            expect(kernel.getSubShapes(box, "face").length).toBe(6);
        }

        // Destructive mode updates and reuses the argument's subshapes; the
        // non-destructive mode leaves them alone and puts copies in the result.
        const destructiveVertices = sharedSubShapeCount(destructive.result, destructive.box, "vertex");
        const destructiveEdges = sharedSubShapeCount(destructive.result, destructive.box, "edge");
        expect(sharedSubShapeCount(explicitDestructive.result, explicitDestructive.box, "vertex"))
            .toBe(destructiveVertices);
        expect(sharedSubShapeCount(explicitDestructive.result, explicitDestructive.box, "edge"))
            .toBe(destructiveEdges);
        expect(sharedSubShapeCount(nonDestructive.result, nonDestructive.box, "vertex"))
            .toBeLessThan(destructiveVertices);
        expect(sharedSubShapeCount(nonDestructive.result, nonDestructive.box, "edge"))
            .toBeLessThan(destructiveEdges);
    });

    it("checks input solids for inverted status by default and can skip the check", () => {
        const invertedBox = () => kernel.reverseShape(kernel.makeBox(10, 10, 10));
        const knife = kernel.makeBox(5, 20, 20);

        const defaultInverted = invertedBox();
        const defaultResult = kernel.split(defaultInverted, [knife]);
        const checkedInverted = invertedBox();
        const checkedResult = kernel.split(checkedInverted, [knife], { checkInverted: true });
        const uncheckedInverted = invertedBox();
        const uncheckedResult = kernel.split(uncheckedInverted, [knife], { checkInverted: false });

        expect(kernel.getVolume(defaultInverted)).toBeCloseTo(-1000, 6);
        expect(splitSolids(defaultResult)).toBe(2);
        expect(splitSolids(checkedResult)).toBe(2);
        expect(splitSolids(uncheckedResult)).toBe(1);
        for (const result of [defaultResult, checkedResult, uncheckedResult]) {
            expect(kernel.isValid(result)).toBe(true);
            expect(kernel.getVolume(result)).toBeCloseTo(-1000, 6);
        }
    });

    it("rejects an unknown glue value", () => {
        expect(() => freshSplit({ glue: 99 })).toThrow(/glue/);
    });
});
