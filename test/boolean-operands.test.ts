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

type Point = [x: number, y: number, z?: number];
const at = ([x, y, z = 0]: Point) => ({ x, y, z });
const line = (from: Point, to: Point): number => kernel.makeLineEdge(at(from), at(to));

/** A solid from a rectangle at z = 0 to a circle at the height `h`. */
function rectangleToCircle(x: number, y: number, h: number, radius: number): number {
    const corners: Point[] = [[-x, -y], [x, -y], [x, y], [-x, y]];
    const base = kernel.makeWire(corners.map((corner, i) => line(corner, corners[(i + 1) % 4]!)));
    const top = kernel.makeWire([kernel.makeCircleEdge(at([0, 0, h]), at([0, 0, 1]), radius)]);
    return kernel.loft([base, top], true, true);
}

// OCCT needs what it writes into the operands to give the right result for these shapes.
describe("a boolean that needs wider tolerances in its operands", () => {
    it("splits a rounded box and a loft with a fuzzy value", () => {
        const box = kernel.translate(kernel.makeBox(10, 6, 3), -3, 0, 0);
        const rounded = kernel.fillet(box, kernel.getSubShapes(box, "edge"), 1.1288337612524628);
        const loft = kernel.translate(rectangleToCircle(5, 7, 3, 5), -1.01343, 6.00326, 0.01317);
        const volumes = [BooleanOp.Fuse, BooleanOp.Cut, BooleanOp.Common].map((op) =>
            kernel.getVolume(kernel.booleanOp(op, [rounded], [loft], { fuzzyValue: 0.03 }).result),
        );
        [383.26, 57.98, 103.11].forEach((volume, op) => expect(volumes[op], BooleanOp[op]).toBeCloseTo(volume, 1));
    });

    it("fuses two prisms with curved sides to a valid solid", () => {
        const spline = (...points: Point[]): number => kernel.interpolatePoints(points.map(at));
        const prism = (edges: number[]): number => kernel.extrude(kernel.makeFace(kernel.makeWire(edges)), 0, 0, 3);
        const a = prism([
            line([0, 0], [8, 0]),
            line([8, 0], [8, 14]),
            spline([8, 14], [6, 14], [4, 14.26], [2, 13.79], [0, 14]),
            spline([0, 14], [2, 12], [-0.58, 10], [0.3, 8], [0, 0]),
        ]);
        const top: Point[] = [[9, 13], [6, 14], [3, 14], [0, 13]];
        const b = prism([
            line([0, 0], [9, 0]),
            line([9, 0], [9, 13]),
            kernel.makeBezierEdge(top.map(at)),
            line([0, 13], [0, 0]),
        ]);
        const both = kernel.fuse(kernel.translate(a, 3, 1, 0), kernel.translate(b, 6, 2, 0));
        expect(kernel.isValid(both)).toBe(true);
        expect(kernel.getVolume(both)).toBeCloseTo(444.83, 1);
    });

    it("fuses a loft with the same loft after a half turn, and leaves both as they were", () => {
        const loft = rectangleToCircle(7.5, 9.5, 4, 6);
        const turned = kernel.rotate(loft, { point: at([0, 0]), direction: at([0, 0, 1]) }, Math.PI);
        const before = [loft, turned].map((shape) => kernel.toBREP(shape));
        const both = kernel.fuse(loft, turned);
        expect(kernel.isValid(both)).toBe(true);
        expect(kernel.getVolume(both)).toBeCloseTo(774.25, 1);
        expect([loft, turned].map((shape) => kernel.toBREP(shape))).toEqual(before);
    });
});
