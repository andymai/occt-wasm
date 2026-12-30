/**
 * A boolean leaves its operands as they were. OCCT writes wider tolerances
 * into the operands by default, and a later call on the same shape reads them.
 */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { BooleanOp } from "../ts/src/types.js";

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

/** An ellipsoid with a slot, and the ellipsoid it was cut from. */
function slottedEllipsoid(): { body: number; part: number } {
    const body = kernel.makeEllipsoid(4, 9, 8);
    const slot = kernel.translate(kernel.makeBox(4, 40, 20), -2, -20, 0);
    return { body, part: kernel.cut(body, slot) };
}

const HASH_BOUND = 1_000_000;

// The tool lies 1e-4 to the side, so its edges merge with the edges of the part.
const calls: Record<string, (part: number, tool: number) => unknown> = {
    fuse: (part, tool) => kernel.fuse(part, tool),
    cut: (part, tool) => kernel.cut(part, tool),
    common: (part, tool) => kernel.common(part, tool),
    section: (part, tool) => kernel.section(part, tool),
    fuseAll: (part, tool) => kernel.fuseAll([part, tool]),
    cutAll: (part, tool) => kernel.cutAll(part, [tool]),
    intersectionCells: (part, tool) => kernel.intersectionCells([part, tool]),
    booleanPipeline: (part, tool) => kernel.booleanPipeline(part, [BooleanOp.Cut], [tool]),
    booleanOp: (part, tool) => kernel.booleanOp(BooleanOp.Cut, [part], [tool]),
    cutWithHistory: (part, tool) => kernel.cutWithHistory(part, tool, [], HASH_BOUND),
};

describe("a boolean and its operands", () => {
    for (const [name, call] of Object.entries(calls)) {
        it(`${name} does not change them`, () => {
            const { body, part } = slottedEllipsoid();
            const tool = kernel.translate(body, 1e-4, 0, 0);
            const before = [part, body, tool].map((shape) => kernel.toBREP(shape));
            call(part, tool);
            expect([part, body, tool].map((shape) => kernel.toBREP(shape))).toEqual(before);
        });
    }

    // An outward shell around a concave edge is built from booleans.
    it("shell does not change its solid", () => {
        const corners = [[0, 0], [20, 0], [20, 10], [10, 10], [10, 20], [0, 20]].map(([x, y]) => ({ x, y, z: 0 }));
        const edges = corners.map((corner, i) => kernel.makeLineEdge(corner, corners[(i + 1) % corners.length]));
        const solid = kernel.extrude(kernel.makeFace(kernel.makeWire(edges)), 0, 0, 10);
        const top = kernel.getSubShapes(solid, "face").find((f: number) => kernel.getSurfaceCenterOfMass(f).z > 9.99);
        // The flags of a shape say, for example, if it was ever put in a compound.
        const withoutFlags = () => kernel.toBREP(solid).replace(/^[01]{7}$/gm, "");
        const before = withoutFlags();
        expect(kernel.isValid(kernel.shell(solid, [top], -2, 1e-6))).toBe(true);
        expect(withoutFlags()).toBe(before);
    });

    it("gives the same result before and after another boolean on the same shape", () => {
        const { body, part } = slottedEllipsoid();
        const slice = () => kernel.getVolume(kernel.cut(part, kernel.translate(body, 0.3, 0, 0)));
        const before = slice();
        kernel.cut(part, kernel.translate(body, 1e-4, 0, 0));
        expect(before).toBeCloseTo(58.02, 1);
        expect(slice()).toBeCloseTo(before, 6);
    });
});
