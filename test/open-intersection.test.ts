/**
 * Booleans where OCCT loses faces and gives a wrong volume with no error. It stops
 * the curve of the intersection early where shapes touch while they cross. And it
 * does not split a curve that starts at a point where the edges of both shapes meet.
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

    it("a ring around a ball that is 0.00001 larger than its tube", () => {
        const ring = kernel.makeTorus(8, 2.0345838498324156);
        const ball = kernel.translate(kernel.makeSphere(2.034595986905371), 8, 0, 0);
        const volume = 2 * Math.PI ** 2 * 8 * 2.0345838498324156 ** 2;
        const shared = (4 / 3) * Math.PI * 2.0345838498324156 ** 3;
        for (const [op, want] of [["fuse", volume], ["cut", volume - shared], ["common", shared]] as const) {
            expect(Math.abs(kernel.getVolume(kernel[op](ring, ball)) - want), op).toBeLessThan(1e-2);
        }
    });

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

    it("common throws for two lofts that share a part of a straight edge, and the others are right", () => {
        const solid = loft(8, 5, 7, 3);
        const other = kernel.translate(loft(7, 6, 6, 4), -3, 1, 0);
        expect(() => kernel.common(solid, other)).toThrow(message);
        // A grid of 160 x 160 rays through a mesh of the lofts gives 827.79 and 204.60.
        expect(kernel.getVolume(kernel.fuse(solid, other))).toBeCloseTo(827.95, 1);
        expect(kernel.getVolume(kernel.cut(solid, other))).toBeCloseTo(204.62, 1);
        expectPartition(solid, kernel.translate(other, 0, 0, 0.5));
    });

    it("gives the volumes at 180 degrees, where the walls are the same", () => {
        const solid = loft();
        const copy = turned(solid, 180);
        ["fuse", "common"].forEach((op) => expect(kernel.getVolume(kernel[op](solid, copy))).toBeCloseTo(774.25, 1));
        expect(kernel.getVolume(kernel.cut(solid, copy))).toBeCloseTo(0, 1);
    });
});

// #693. A box that ends on the top of a solid crosses its curved wall from a point where the edges
// of both meet. OCCT gets this right.
describe("a box that ends on the top of a solid with a Bezier wall", () => {
    const p = (x: number, y: number, z = 0) => ({ x, y, z });
    const bezier = [p(0, 0), p(3, 4), p(7, 4), p(10, 0)];
    const prism = () =>
        kernel.extrude(kernel.makeFace(kernel.makeWire([kernel.makeBezierEdge(bezier), kernel.makeLineEdge(p(10, 0), p(0, 0))])), 0, 0, 6);

    /** The area below the curve, from `from` to its end. */
    const areaFrom = (from: number): number => {
        const x = (t: number) => 9 * t * (1 - t) ** 2 + 21 * t * t * (1 - t) + 10 * t ** 3;
        const steps = 20_000;
        let area = 0;
        for (let i = 0; i < steps; i++) {
            const t = (i + 0.5) / steps;
            if (x(t) >= from) area += 12 * t * (1 - t) * (x((i + 1) / steps) - x(i / steps));
        }
        return area;
    };
    const [solid, common] = [6 * areaFrom(0), 4 * areaFrom(4)];

    it.each([
        ["fuse", 1600 + solid - common],
        ["cut", solid - common],
        ["common", common],
    ])("%s gives the exact volume", (op, volume) => {
        const box = kernel.translate(kernel.makeBox(20, 20, 4), 4, -10, 2);
        const result = kernel[op](prism(), box);
        expect(kernel.isValid(result)).toBe(true);
        expect(Math.abs(kernel.getVolume(result) - volume)).toBeLessThan(2e-3);
    });

    it("fuse closes a gap that is smaller than the fuzzy value", () => {
        const fused = (gap: number, fuzzyValue: number) => {
            const boxes = [4, 5].map((x) => kernel.translate(kernel.makeBox(3, 9, 4), x, 1, 2));
            const plate = kernel.translate(kernel.makeBox(14, 5, 10), -2, -5 - gap, -2);
            return kernel.booleanOp(BooleanOp.Fuse, [prism()], [...boxes, plate], { fuzzyValue }).result;
        };
        const closed = fused(0.005, 0.01);
        expect(kernel.subShapeCount(closed, "solid")).toBe(1);
        expect(Math.abs(kernel.getVolume(closed) - kernel.getVolume(fused(0, 0)))).toBeLessThan(1);
    });
});

// OCCT finds no curve, or only a part of it, between faces that are almost parallel.
describe("curved faces that are almost parallel", () => {
    /** Checks each boolean. The kernel can refuse it, but it must not give a wrong volume. */
    const expectRightOrRefused = (a: number, b: number, common: number, within: number): void => {
        const [inA, inB] = [kernel.getVolume(a), kernel.getVolume(b)];
        const right = { fuse: inA + inB - common, cut: inA - common, common };
        for (const [op, volume] of Object.entries(right)) {
            let found = volume;
            try {
                found = kernel.getVolume(kernel[op](a, b));
            } catch (error) {
                expect((error as Error).message).toMatch(/found only a part of their intersection/);
            }
            expect(Math.abs(found - volume), op).toBeLessThan(within);
        }
    };

    it.each([
        [8, 2, 2], [8, 2, 2.00003], [8, 2, 2.00001], [8, 3, 2.999999], [10, 2, 2],
    ])("a torus of %d / %d and a ball of %d in its tube", (ring, tube, radius) => {
        const ball = kernel.translate(kernel.makeSphere(radius), ring, 0, 0);
        expectRightOrRefused(kernel.makeTorus(ring, tube), ball, kernel.getVolume(ball), 0.01);
    });

    // The common volumes come from 200,000 random points.
    it.each([
        [5, 4, 3, 241.6], [5, 4.5, 3, 277.9], [4, 5, 3, 241.1], [10, 8, 6, 1932.5], [5, 3, 4, 227],
    ])("an ellipsoid of %d, %d, %d and a turned copy", (x, y, z, common) => {
        const solid = kernel.makeEllipsoid(x, y, z);
        const axis = { point: { x: 0, y: 0, z: 0 }, direction: { x: 0, y: 0, z: 1 } };
        expectRightOrRefused(solid, kernel.rotate(solid, axis, 0.3), common, 0.005 * common);
    });

    it.each(["fuse", "cut", "common"])("%s is still right for a torus of 8 / 3 and a ball of 3", (op) => {
        const ball = kernel.translate(kernel.makeSphere(3), 8, 0, 0);
        const [ring, inBall] = [48 * Math.PI * Math.PI * 3, 36 * Math.PI];
        const right = { fuse: ring, cut: ring - inBall, common: inBall }[op];
        expect(kernel.getVolume(kernel[op](kernel.makeTorus(8, 3), ball))).toBeCloseTo(right!, 2);
    });
});
