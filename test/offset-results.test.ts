/**
 * OCCT's offset builders can report success and hold no shape, and they give a
 * shell back for a compound around a solid, as a boolean returns it (#553).
 */
/* eslint-disable @typescript-eslint/no-explicit-any */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

let kernel: any;
let JoinType: any;

beforeAll(async () => {
    const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
    const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");
    const createModule = (await import(jsPath)).default;
    const Module = await createModule({
        locateFile: (p: string) => (p.endsWith(".wasm") ? wasmPath : p),
    });
    const mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    kernel = new (mod.OcctKernel as any)(Module);
    ({ JoinType } = mod);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const box = () => kernel.makeBox(30, 30, 10);
/** An L-shaped block the way a cut returns it: a compound around one solid. */
const cutL = () => kernel.cut(box(), kernel.translate(kernel.makeBox(20, 20, 10), 10, 10, 0));
const solidOf = (shape: number) => kernel.getSubShapes(shape, "solid")[0];
const face = () => kernel.getSubShapes(box(), "face")[0];
const hashes = (shape: number) => kernel.getSubShapes(shape, "face").map((f: number) => kernel.hashCode(f, 1_000_000));

const expectSameSolid = (got: number, want: number) => {
    expect(kernel.getShapeType(got)).toBe("solid");
    expect(kernel.getVolume(got)).toBeGreaterThan(0);
    expect(kernel.getVolume(got)).toBeCloseTo(kernel.getVolume(want), 6);
};

describe("an offset that holds no shape is an error", () => {
    const empty: [string, () => unknown][] = [
        ["offset", () => kernel.offset(box(), -6, 1e-6)],
        ["offsetWithJoin", () => kernel.offset(box(), -6, 1e-6, JoinType.Intersection)],
        ["offsetWithHistory", () => kernel.offsetWithHistory(box(), -6, 1e-6, [], 1000)],
        ["offsetWithHistoryAndJoin", () => kernel.offsetWithHistory(box(), -6, 1e-6, [], 1000, JoinType.Intersection)],
        // The two arms of the L are not merged, so the inward offset fails.
        [
            "offset of an unmerged L",
            () => kernel.offset(solidOf(kernel.fuse(kernel.makeBox(30, 10, 10), kernel.makeBox(10, 30, 10))), -2, 1e-6),
        ],
    ];

    it.each(empty)("%s throws", (_method, call) => {
        expect(call).toThrow(/operation failed/);
        expect(kernel.getVolume(kernel.offset(box(), 1, 1e-6))).toBeGreaterThan(9000);
    });
});

describe("an inward shell or offset that reaches past the middle of a solid is an error", () => {
    const failsInward = /operation failed, (nothing is left of the solid|the solid is too thin for this depth|the result is not a valid solid)/;
    const slab = () => kernel.makeBox(10, 20, 30);
    const topOf = (solid: number) =>
        kernel.getSubShapes(solid, "face").filter((f: number) => {
            const bounds = kernel.getBoundingBox(f);
            return Math.abs(bounds.zmin - 30) < 1e-6 && Math.abs(bounds.zmax - 30) < 1e-6;
        });

    // Walls 5 thick close the 10 wide cavity to nothing. Past that, OCCT gave the input back.
    const opened = (hollow: (solid: number, faces: number[]) => unknown) => () => {
        const solid = slab();
        return hollow(solid, topOf(solid));
    };
    const shells: [string, (depth: number) => unknown][] = [
        ["shell", (depth) => opened((solid, faces) => kernel.shell(solid, faces, depth, 1e-6))()],
        [
            "shellWithJoin",
            (depth) => opened((solid, faces) => kernel.shell(solid, faces, depth, 1e-6, JoinType.Intersection))(),
        ],
        [
            "shellWithHistory",
            (depth) => opened((solid, faces) => kernel.shellWithHistory(solid, faces, depth, 1e-6, [], 1000))(),
        ],
        [
            "shellWithHistoryAndJoin",
            (depth) =>
                opened((solid, faces) =>
                    kernel.shellWithHistory(solid, faces, depth, 1e-6, [], 1000, JoinType.Intersection),
                )(),
        ],
    ];

    it.each(shells)("%s refuses walls as thick as half the width, or thicker", (_name, call) => {
        for (const depth of [5, 6, 50]) {
            expect(() => call(depth)).toThrow(failsInward);
        }
        expect(kernel.getVolume(kernel.offset(box(), 1, 1e-6))).toBeGreaterThan(9000);
    });

    it.each(shells)("%s still hollows a solid with walls that leave a cavity", (_name, call) => {
        const result: any = call(4);
        const id = typeof result === "number" ? result : result.result;

        expect(kernel.isValid(id)).toBe(true);
        expect(kernel.getVolume(id)).toBeCloseTo(6000 - 2 * 12 * 26, 4);
    });

    const offsets: [string, (distance: number, shape?: number) => unknown][] = [
        ["offset", (distance, shape = slab()) => kernel.offset(shape, distance, 1e-6)],
        [
            "offsetWithJoin",
            (distance, shape = slab()) => kernel.offset(shape, distance, 1e-6, JoinType.Intersection),
        ],
        [
            "offsetWithHistory",
            (distance, shape = slab()) => kernel.offsetWithHistory(shape, distance, 1e-6, [], 1000),
        ],
        [
            "offsetWithHistoryAndJoin",
            (distance, shape = slab()) =>
                kernel.offsetWithHistory(shape, distance, 1e-6, [], 1000, JoinType.Intersection),
        ],
    ];

    it.each(offsets)("%s refuses a distance of half the width, which has no volume", (_name, call) => {
        expect(() => call(-5)).toThrow(failsInward);
        expect(() => call(-6)).toThrow(/operation failed/);
    });

    it.each(offsets)("%s refuses a distance that leaves a cone with an invalid solid", (_name, call) => {
        expect(() => call(-5, kernel.makeCone(5, 2, 10))).toThrow(/operation failed/);
    });

    it.each(offsets)("%s still offsets a solid inward by just under half the width", (_name, call) => {
        const result: any = call(-4.99);
        const id = typeof result === "number" ? result : result.result;

        expect(kernel.isValid(id)).toBe(true);
        expect(kernel.getVolume(id)).toBeCloseTo(0.02 * 10.02 * 20.02, 4);
    });

    // Next to the solid the cavity is small, but the walls moved the whole depth.
    it.each([
        [10, 4.99, 0.02 * 0.02 * 5.01],
        [1000, 499, 2 * 2 * 501],
    ])("a shell of a cube of %s with walls of %s still leaves its small cavity", (side, depth, cavity) => {
        const solid = kernel.makeBox(side, side, side);
        const top = kernel.getSubShapes(solid, "face").filter((f: number) => {
            const bounds = kernel.getBoundingBox(f);
            return Math.abs(bounds.zmin - side) < 1e-6 && Math.abs(bounds.zmax - side) < 1e-6;
        });
        const result = kernel.shell(solid, top, depth, 1e-6);

        expect(kernel.isValid(result)).toBe(true);
        expect(side ** 3 - kernel.getVolume(result)).toBeCloseTo(cavity, 3);
    });

    it("offsets a solid with freeform faces by a small distance", () => {
        const ring = Array.from({ length: 120 }, (_, i) => {
            const t = (2 * Math.PI * i) / 120;
            const r = 20 + 2 * Math.cos(12 * t);
            return { x: r * Math.cos(t), y: r * Math.sin(t), z: 0 };
        });
        const prism = kernel.extrude(
            kernel.makeFace(kernel.makeWire([kernel.interpolatePoints(ring, true)])),
            0,
            0,
            10,
        );
        const area = kernel.getVolume(prism) / 10;

        for (const distance of [-0.001, -0.1, -0.5]) {
            const inner = kernel.offset(prism, distance, 1e-6);

            expect(kernel.isValid(inner)).toBe(true);
            expect(kernel.getVolume(inner)).toBeGreaterThan(0.5 * area * 10);
            expect(kernel.getVolume(inner)).toBeLessThan(area * 10);
        }
    });

    it("leaves an inside-out solid to the caller, as an offset that grows it", () => {
        const inside = kernel.reverseShape(slab());

        expect(kernel.isValid(kernel.offset(inside, -1, 1e-6))).toBe(true);
        expect(kernel.isValid(kernel.thicken(inside, -1, 1e-6))).toBe(true);
    });

    it.each([
        ["thicken", (shape: number) => kernel.thicken(shape, -5, 1e-6)],
        ["thickenWithHistory", (shape: number) => kernel.thickenWithHistory(shape, -5, 1e-6, [], 1000)],
    ])("%s refuses to thicken a solid inward past its middle: %s", (_name, call) => {
        expect(() => call(slab())).toThrow(failsInward);
    });
});

describe("a wire offset inward past the contour", () => {
    it("is an empty compound, and a smaller offset still gives a wire", () => {
        const point = (x: number, y: number) => ({ x, y, z: 0 });
        const corners = [point(0, 0), point(10, 0), point(10, 20), point(0, 20)];
        const wire = kernel.makeWire(
            corners.map((at, i) => kernel.makeLineEdge(at, corners[(i + 1) % corners.length])),
        );

        const gone = kernel.offsetWire2D(wire, -6);
        expect(kernel.getShapeType(gone)).toBe("compound");
        expect(kernel.getSubShapes(gone, "edge")).toHaveLength(0);

        const kept = kernel.offsetWire2D(wire, -4);
        expect(kernel.getShapeType(kept)).toBe("wire");
        expect(kernel.getSubShapes(kept, "edge")).toHaveLength(4);
    });
});

describe("a compound around one shape offsets as that shape", () => {
    it.each([
        ["offset", (s: number) => kernel.offset(s, -2, 1e-6)],
        ["offsetWithJoin", (s: number) => kernel.offset(s, 2, 1e-6, JoinType.Intersection)],
        ["offsetWithHistory", (s: number) => kernel.offsetWithHistory(s, -2, 1e-6, hashes(s), 1_000_000).result],
        ["thicken", (s: number) => kernel.thicken(s, 1, 1e-6)],
        ["thickenWithHistory", (s: number) => kernel.thickenWithHistory(s, 1, 1e-6, [], 1000).result],
        ["shell with no face removed", (s: number) => kernel.shell(s, [], 1, 1e-6)],
    ])("%s", (_name, call) => {
        const wrapped = cutL();
        expectSameSolid(call(wrapped), call(solidOf(wrapped)));
        expectSameSolid(call(kernel.makeCompound([wrapped])), call(solidOf(wrapped)));
    });

    it.each(["offsetWithHistory", "shellWithHistory"])("%s reports the compound it was given", (method) => {
        const wrapped = cutL();
        const evolution =
            method === "offsetWithHistory"
                ? kernel.offsetWithHistory(wrapped, -2, 1e-6, hashes(wrapped), 1_000_000)
                : kernel.shellWithHistory(wrapped, [kernel.getSubShapes(wrapped, "face")[0]], 1, 1e-6, hashes(wrapped), 1_000_000);

        expect(evolution.inputShapes[0]).toBe(kernel.hashCode(wrapped, 1_000_000));
        expect(evolution.generated.length + evolution.modified.length).toBeGreaterThan(0);
    });

    it.each(["thicken", "thickenWithHistory"])("%s thickens a compound around one face into a solid", (method) => {
        const wrapped = kernel.makeCompound([face()]);
        const result =
            method === "thicken" ? kernel.thicken(wrapped, 2, 1e-6) : kernel.thickenWithHistory(wrapped, 2, 1e-6, [], 1000).result;

        expect(kernel.getShapeType(result)).toBe("solid");
        expect(kernel.getVolume(result)).toBeCloseTo(600, 6);
    });

    // Built outward with no face removed, the solid used to come back inside out.
    it.each([
        ["thicken by 1", (s: number) => kernel.thicken(s, 1, 1e-6)],
        ["shell by -1", (s: number) => kernel.shell(s, [], -1, 1e-6)],
    ])("returns a solid that is not inside out: %s", (_name, call) => {
        const grown = call(kernel.makeBox(10, 10, 10));
        const outside = kernel.translate(kernel.makeBox(5, 5, 5), 100, 0, 0);

        expect(kernel.getVolume(grown)).toBeGreaterThan(1000);
        expect(kernel.getVolume(kernel.intersect(grown, outside))).toBeCloseTo(0, 6);
    });

    it.each(["offsetWithHistory", "thickenWithHistory"])("%s keeps no result when it refuses the call", (method) => {
        const input = box();
        const before = kernel.shapeCount;

        expect(() => kernel[method](input, 1, 1e-6, [], 0)).toThrow(/hashUpperBound/);
        expect(kernel.shapeCount).toBe(before);
    });

    it("still refuses a compound of two solids", () => {
        const two = kernel.makeCompound([box(), kernel.translate(box(), 100, 0, 0)]);

        expect(() => kernel.offset(two, 2, 1e-6)).toThrow(/offset: operation failed/);
        expect(kernel.getShapeType(kernel.offset(box(), 2, 1e-6))).toBe("solid");
    });
});

describe("a join type the method does not take", () => {
    // A caller without the types can pass these. The 3D offsets have no
    // Tangent join, and a value outside the enum would cross as Arc.
    const square = () => {
        const corners = [[0, 0], [10, 0], [10, 10], [0, 10]].map(([x, y]) => ({ x, y, z: 0 }));
        return kernel.makeWire(corners.map((start, i) => kernel.makeLineEdge(start, corners[(i + 1) % 4])));
    };
    const tangent: [string, () => unknown][] = [
        ["offset", () => kernel.offset(box(), 1, 1e-6, JoinType.Tangent)],
        ["shell", () => kernel.shell(box(), [face()], 1, 1e-6, JoinType.Tangent)],
        ["offsetWithHistory", () => kernel.offsetWithHistory(box(), 1, 1e-6, [], 1000, JoinType.Tangent)],
        ["shellWithHistory", () => kernel.shellWithHistory(box(), [face()], 1, 1e-6, [], 1000, JoinType.Tangent)],
    ];

    it.each(tangent)("%s throws for Tangent, in the enum's terms", (_method, call) => {
        expect(call).toThrow("joinType must be JoinType.Arc or JoinType.Intersection");
    });

    it.each([7, "Arc", null])("offset and offsetWire2D throw for %s", (joinType) => {
        expect(() => kernel.offset(box(), 1, 1e-6, joinType)).toThrow("joinType must be a JoinType");
        expect(() => kernel.offsetWire2D(square(), 1, joinType)).toThrow("joinType must be a JoinType");
    });
});
