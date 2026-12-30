/**
 * Booleans where OCCT loses faces and gives a wrong volume with no error. It stops
 * the curve of the intersection early where shapes touch while they cross. And it
 * does not split a curve that starts at a point where the edges of both shapes meet.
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

// OCCT stops a curve early here too, but its first result is right. With a wider tolerance it
// loses the curves, and the common part is then empty or a complete operand.
describe("shapes that almost touch, with a right first result", () => {
    const pairs: Record<string, [() => [number, number], number]> = {
        "two ellipsoids": [
            () => [kernel.makeEllipsoid(5, 3.5, 6.5), kernel.translate(kernel.makeEllipsoid(4, 4.5, 5), -1, 0, 0)],
            319.15,
        ],
        "two cones that share an edge": [
            () => [kernel.makeCone(7.3, 3.65, 14.6), kernel.rotate(kernel.makeCone(7.3, 3.65, 14.6), about(1, 0, 0), 0.3)],
            1114.11,
        ],
        "a ball that fits a tube": [
            () => [kernel.makeTorus(1, 0.3), kernel.translate(kernel.makeSphere(0.3), 0, -1, 0)],
            0.1131,
        ],
    };
    for (const [name, [make, common]] of Object.entries(pairs)) {
        it(name, () => {
            const shared = expectPartition(...make());
            expect(Math.abs(shared - common)).toBeLessThan(1e-3 * common);
        });
    }

    it("two ellipsoids that are inside out", () => {
        const [a, b] = pairs["two ellipsoids"][0]().map((solid) => kernel.reverseShape(solid));
        expect(kernel.getVolume(kernel.fuse(a, b))).toBeCloseTo(-319.15, 1);
    });
});

/** From a rectangle to a circle. */
function loft(x = 7.5, y = 9.5, height = 4, radius = 6): number {
    const corners = [[-x, -y], [x, -y], [x, y], [-x, y]].map(([x, y]) => ({ x, y, z: 0 }));
    const rectangle = kernel.makeWire(corners.map((p, i) => kernel.makeLineEdge(p, corners[(i + 1) % 4])));
    const circle = kernel.makeWire([kernel.makeCircleEdge({ x: 0, y: 0, z: height }, { x: 0, y: 0, z: 1 }, radius)]);
    return kernel.loft([rectangle, circle], true, true);
}

const turned = (solid: number, degrees: number): number => kernel.rotate(solid, about(0, 0, 1), (degrees * Math.PI) / 180);

describe("two lofts that cross from a point where their edges meet", () => {
    const message = /cross from a point where their edges meet/;

    // At 30 degrees, `cut` gave all of the loft and `common` nothing, so their volumes agreed.
    it.each([30, 45])("common throws for a loft and a copy at %d degrees", (degrees) => {
        const solid = loft();
        expect(() => kernel.common(solid, turned(solid, degrees))).toThrow(message);
    }, 60_000);

    it("each method throws for a loft and a copy at 120 degrees", () => {
        const solid = loft();
        const copy = turned(solid, 120);
        const apart = kernel.translate(kernel.makeBox(1, 1, 1), 50, 0, 0);
        const calls = [
            () => kernel.fuse(solid, copy),
            () => kernel.cut(solid, copy),
            () => kernel.fuseAll([apart, solid, copy]),
            () => kernel.cutAll(solid, [copy]),
            () => kernel.booleanOp(1, [apart, solid], [copy]),
        ];
        const failure = expect.objectContaining({ code: "BOOLEAN_FAILED", message: expect.stringMatching(message) });
        calls.forEach((call) => expect(call).toThrow(failure));
    }, 120_000);

    it("throws for two lofts that share a part of a straight edge", () => {
        const solid = loft(8, 5, 7, 3);
        const other = kernel.translate(loft(7, 6, 6, 4), -3, 1, 0);
        ["fuse", "cut", "common"].forEach((op) => expect(() => kernel[op](solid, other)).toThrow(message));
        expectPartition(solid, kernel.translate(other, 0, 0, 0.5));
    });

    it("gives the volumes at 180 degrees, where the walls are the same", () => {
        const solid = loft();
        const copy = turned(solid, 180);
        ["fuse", "common"].forEach((op) => expect(kernel.getVolume(kernel[op](solid, copy))).toBeCloseTo(774.25, 1));
        expect(kernel.getVolume(kernel.cut(solid, copy))).toBeCloseTo(0, 1);
    });
});
