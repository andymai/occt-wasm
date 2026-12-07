/**
 * stretch and stretchFace: the part of a shape past a plane moves along the
 * plane's normal, and the faces that cross the plane get longer or shorter
 * (a BRepTools_Modification, so the topology does not change).
 *
 * The rounded box is 20 x 18 x 4 at the origin with its four vertical edges
 * rounded at 3 mm. Its section across X, between the rounds, is 18 x 4 = 72 mm².
 */
import { describe, it, expect, beforeAll, afterAll, afterEach } from "vitest";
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
        locateFile: (path: string) => (path.endsWith(".wasm") ? wasmPath : path),
    });
    const mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    kernel = new (mod.OcctKernel as any)(Module);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const HASH_BOUND = 2147483647;
const X = { x: 1, y: 0, z: 0 };
const SECTION = 72;

type Axis = "x" | "y" | "z";

function near(a: number, b: number, tol = 1e-6): boolean {
    return Math.abs(a - b) < tol;
}

function roundedBox(): number {
    const box = kernel.makeBox(20, 18, 4);
    const vertical = kernel.getSubShapes(box, "edge").filter((edge: number) => {
        const b = kernel.getBoundingBox(edge);
        return near(b.xmin, b.xmax, 1e-9) && near(b.ymin, b.ymax, 1e-9);
    });
    return kernel.fillet(box, vertical, 3);
}

/** The rounded box with its top edges rounded at 1 mm and a pocket in its wall at X = 0. */
function enclosure(): number {
    let solid = roundedBox();
    const top = kernel.getSubShapes(solid, "edge").filter((edge: number) => {
        const b = kernel.getBoundingBox(edge);
        return near(b.zmin, 4) && near(b.zmax, 4);
    });
    solid = kernel.fillet(solid, top, 1);
    return kernel.cut(solid, kernel.translate(kernel.makeBox(1, 4, 2), -0.5, 7, 1));
}

/** The planar face whose bounds are flat at `value` along `axis`. */
function planeAt(shape: number, axis: Axis, value: number): number {
    const found = kernel.getSubShapes(shape, "face").filter((face: number) => {
        if (kernel.surfaceType(face) !== "plane") return false;
        const b = kernel.getBoundingBox(face);
        return near(b[`${axis}min`], value) && near(b[`${axis}max`], value);
    });
    expect(found).toHaveLength(1);
    return found[0];
}

/** The radius and the X and Y of the axis of each cylinder face, sorted. */
function rounds(shape: number): string[] {
    return kernel
        .getSubShapes(shape, "face")
        .filter((face: number) => kernel.surfaceType(face) === "cylinder")
        .map((face: number) => {
            const data = kernel.surfaceData(face);
            return `r${+data.radius.toFixed(6)} at ${+data.location.x.toFixed(6) + 0},${+data.location.y.toFixed(6) + 0}`;
        })
        .sort();
}

function bounds(shape: number): number[] {
    const b = kernel.getBoundingBox(shape);
    // `+ 0` turns -0 into 0.
    return [b.xmin, b.xmax, b.ymin, b.ymax, b.zmin, b.zmax].map((v: number) => +v.toFixed(6) + 0);
}

function counts(shape: number): number[] {
    return ["face", "edge", "vertex"].map((type) => kernel.getSubShapes(shape, type).length);
}

function expectStretched(input: number, result: number, volumeChange: number): void {
    expect(kernel.isValid(result)).toBe(true);
    expect(counts(result)).toEqual(counts(input));
    expect(kernel.getVolume(result) - kernel.getVolume(input)).toBeCloseTo(volumeChange, 6);
}

describe("stretch", () => {
    it("shortens a rounded box at a plane, and the rounds keep their radius", () => {
        const solid = roundedBox();
        const result = kernel.stretch(solid, { x: 10, y: 0, z: 0 }, X, -0.15);
        expectStretched(solid, result, -0.15 * SECTION);
        expect(bounds(result)).toEqual([0, 19.85, 0, 18, 0, 4]);
        expect(rounds(result)).toEqual(["r3 at 16.85,15", "r3 at 16.85,3", "r3 at 3,15", "r3 at 3,3"]);
    });

    it("lengthens it with a positive distance", () => {
        const solid = roundedBox();
        const result = kernel.stretch(solid, { x: 10, y: 0, z: 0 }, { x: 5, y: 0, z: 0 }, 0.15);
        expectStretched(solid, result, 0.15 * SECTION);
        expect(bounds(result)).toEqual([0, 20.15, 0, 18, 0, 4]);
    });

    it("gives the same shape for any plane in the prism section", () => {
        const solid = roundedBox();
        const atRounds = kernel.stretch(solid, { x: 17, y: 0, z: 0 }, X, -0.15);
        expectStretched(solid, atRounds, -0.15 * SECTION);
        expect(rounds(atRounds)).toEqual(rounds(kernel.stretch(solid, { x: 5, y: 0, z: 0 }, X, -0.15)));
    });

    it("moves the part on the normal side of the plane", () => {
        const solid = roundedBox();
        const result = kernel.stretch(solid, { x: 10, y: 0, z: 0 }, { x: -1, y: 0, z: 0 }, -0.15);
        expectStretched(solid, result, -0.15 * SECTION);
        expect(bounds(result)).toEqual([0.15, 20, 0, 18, 0, 4]);
    });

    it("keeps a pocket on the side that does not move where it is", () => {
        const solid = enclosure();
        // The top rounds take 1 - pi/4 off each top corner of the section.
        const section = SECTION - 2 * (1 - Math.PI / 4);
        for (const distance of [-0.15, 0.15, -5]) {
            const result = kernel.stretch(solid, { x: 10, y: 0, z: 0 }, X, distance);
            expectStretched(solid, result, distance * section);
            planeAt(result, "x", 0.5);
            expect(kernel.getBoundingBox(result).xmax).toBeCloseTo(20 + distance, 6);
        }
    });

    it("stretches a rotated shape along its own axis", () => {
        const axis = { point: { x: 0, y: 0, z: 0 }, direction: { x: 0, y: 0, z: 1 } };
        const solid = kernel.rotate(roundedBox(), axis, Math.PI / 6);
        const c = Math.cos(Math.PI / 6);
        const s = Math.sin(Math.PI / 6);
        const result = kernel.stretch(solid, { x: 10 * c, y: 10 * s, z: 0 }, { x: c, y: s, z: 0 }, -0.15);
        expectStretched(solid, result, -0.15 * SECTION);
    });

    it("stretches a bore that runs along the normal", () => {
        const bar = kernel.cut(
            kernel.makeBox(30, 10, 10),
            kernel.rotate(
                kernel.translate(kernel.makeCylinder(2, 32), 5, 5, -1),
                { point: { x: 5, y: 5, z: 5 }, direction: { x: 0, y: 1, z: 0 } },
                Math.PI / 2,
            ),
        );
        expect(bounds(kernel.cut(kernel.makeBox(30, 10, 10), bar))).toEqual([0, 30, 3, 7, 3, 7]);
        const section = 100 - Math.PI * 4;
        for (const distance of [2, -2]) {
            const result = kernel.stretch(bar, { x: 15, y: 0, z: 0 }, X, distance);
            expectStretched(bar, result, distance * section);
        }
    });

    it("stretches a curved profile that is extruded along the normal", () => {
        const arch = kernel.makeBezierEdge([
            { x: 0, y: 0, z: 0 },
            { x: 0, y: 5, z: 8 },
            { x: 0, y: 10, z: 0 },
        ]);
        const base = kernel.makeLineEdge({ x: 0, y: 10, z: 0 }, { x: 0, y: 0, z: 0 });
        const solid = kernel.extrude(kernel.makeFace(kernel.makeWire([arch, base])), 20, 0, 0);
        expect(kernel.getSubShapes(solid, "face").map((face: number) => kernel.surfaceType(face))).toContain("extrusion");
        const result = kernel.stretch(solid, { x: 10, y: 0, z: 0 }, X, -2);
        expectStretched(solid, result, -kernel.getVolume(solid) / 10);
    });

    it("refuses a plane where the faces that cross it are not prisms along the normal", () => {
        const solid = roundedBox();
        expect(() => kernel.stretch(solid, { x: 18, y: 0, z: 0 }, X, -0.15)).toThrow(
            /stretch: face \d+ crosses the plane, and the shape is not a prism there/,
        );
        const pocket = enclosure();
        expect(() => kernel.stretch(pocket, { x: 0.4, y: 0, z: 0 }, X, -0.15)).toThrow(/not a prism there/);
    });

    it("refuses a vertex in the slab that a negative distance takes out", () => {
        const solid = roundedBox();
        expect(() => kernel.stretch(solid, { x: 17.1, y: 0, z: 0 }, X, -0.15)).toThrow(
            /stretch: vertex \d+ lies between the plane and its moved copy/,
        );
    });

    it("refuses a plane through a vertex for a positive distance", () => {
        const solid = roundedBox();
        expect(() => kernel.stretch(solid, { x: 17, y: 0, z: 0 }, X, 0.15)).toThrow(
            /stretch: the plane passes through vertex \d+/,
        );
    });

    it("refuses a distance that takes out a whole edge", () => {
        const solid = roundedBox();
        expect(() => kernel.stretch(solid, { x: 17, y: 0, z: 0 }, X, -14)).toThrow(
            /stretch: the move takes out all of edge \d+/,
        );
    });

    it("returns the shape as it is when the distance is 0", () => {
        const solid = roundedBox();
        const result = kernel.stretch(solid, { x: 18, y: 0, z: 0 }, X, 0);
        expect(result).not.toBe(solid);
        expect(kernel.getVolume(result)).toBeCloseTo(kernel.getVolume(solid), 9);
    });

    it("refuses a normal with no length and values that are not finite", () => {
        const solid = roundedBox();
        const origin = { x: 10, y: 0, z: 0 };
        expect(() => kernel.stretch(solid, origin, { x: 0, y: 0, z: 0 }, 1)).toThrow(/the normal has no length/);
        expect(() => kernel.stretch(solid, { x: NaN, y: 0, z: 0 }, X, 1)).toThrow(/the plane is not finite/);
        expect(() => kernel.stretch(solid, origin, X, Infinity)).toThrow(/the distance is not finite/);
    });

    it("leaves the kernel usable after a refusal", () => {
        const solid = roundedBox();
        for (let i = 0; i < 50; i++) {
            expect(() => kernel.stretch(solid, { x: 18, y: 0, z: 0 }, X, -0.15)).toThrow();
        }
        expectStretched(solid, kernel.stretch(solid, { x: 10, y: 0, z: 0 }, X, -0.15), -0.15 * SECTION);
    });
});

describe("stretchFace", () => {
    it("moves the end wall of a rounded box in, and the rounds keep their radius", () => {
        const solid = roundedBox();
        const result = kernel.stretchFace(solid, planeAt(solid, "x", 20), -0.15);
        expectStretched(solid, result, -0.15 * SECTION);
        expect(bounds(result)).toEqual([0, 19.85, 0, 18, 0, 4]);
        expect(rounds(result)).toEqual(["r3 at 16.85,15", "r3 at 16.85,3", "r3 at 3,15", "r3 at 3,3"]);
    });

    it("moves it out with a positive distance", () => {
        const solid = roundedBox();
        const result = kernel.stretchFace(solid, planeAt(solid, "x", 0), 1);
        expectStretched(solid, result, SECTION);
        expect(bounds(result)).toEqual([-1, 20, 0, 18, 0, 4]);
        expect(rounds(result)).toEqual(["r3 at 17,15", "r3 at 17,3", "r3 at 2,15", "r3 at 2,3"]);
    });

    it("moves only what is between the face and the nearest prism section", () => {
        // A 40 mm bar with a vertical hole at X = 37: the section from 0 to 35 and the one from
        // 39 to 40 are prisms along X.
        const bar = kernel.cut(kernel.makeBox(40, 10, 10), kernel.translate(kernel.makeCylinder(2, 12), 37, 5, -1));
        const end = planeAt(bar, "x", 40);
        const hole = (shape: number): number =>
            +kernel
                .getSubShapes(shape, "face")
                .map((face: number) => kernel.surfaceData(face))
                .find((data: { kind: string }) => data.kind === "cylinder")
                .location.x.toFixed(6);
        const short = kernel.stretchFace(bar, end, -0.5);
        expectStretched(bar, short, -0.5 * 100);
        expect(hole(short)).toBe(37);
        // The section from 39 to 40 is too short for 2 mm, so the cut moves behind the hole.
        const long = kernel.stretchFace(bar, end, -2);
        expectStretched(bar, long, -2 * 100);
        expect(hole(long)).toBe(35);
    });

    it("finds the section between a hole and the face when the hole's seam is not at its extreme", () => {
        // The hole's seam is at +Y, so no vertex marks where the hole ends at X = 39.
        const tool = kernel.translate(
            kernel.rotate(kernel.makeCylinder(2, 12), { point: { x: 0, y: 0, z: 0 }, direction: { x: 0, y: 0, z: 1 } }, Math.PI / 2),
            37,
            5,
            -1,
        );
        const bar = kernel.cut(kernel.makeBox(40, 10, 10), tool);
        const hole = (shape: number): number =>
            +kernel
                .getSubShapes(shape, "face")
                .map((face: number) => kernel.surfaceData(face))
                .find((data: { kind: string }) => data.kind === "cylinder")
                .location.x.toFixed(6);
        for (const distance of [1, -0.5]) {
            const result = kernel.stretchFace(bar, planeAt(bar, "x", 40), distance);
            expectStretched(bar, result, distance * 100);
            expect(hole(result)).toBe(37);
        }
    });

    it("refuses a face that is not planar", () => {
        const solid = roundedBox();
        const round = kernel.getSubShapes(solid, "face").find((face: number) => kernel.surfaceType(face) === "cylinder");
        expect(() => kernel.stretchFace(solid, round, 1)).toThrow(/stretchFace: face \d+ is not planar/);
    });

    it("refuses a face that is not on the shape", () => {
        const solid = roundedBox();
        const other = planeAt(kernel.makeBox(1, 1, 1), "x", 1);
        expect(() => kernel.stretchFace(solid, other, 1)).toThrow(/stretchFace: face \d+ is not a face of the shape/);
    });

    it("refuses a shape with no prism section behind the face", () => {
        const cone = kernel.makeCone(5, 2, 10);
        expect(() => kernel.stretchFace(cone, planeAt(cone, "z", 10), 1)).toThrow(
            /stretchFace: no section behind face \d+ is a prism along its normal/,
        );
    });

    it("refuses a negative distance longer than the prism section", () => {
        const solid = roundedBox();
        expect(() => kernel.stretchFace(solid, planeAt(solid, "x", 20), -15)).toThrow(
            /stretchFace: the distance is longer than the prism section behind face \d+, which is 14 long/,
        );
    });

    it("returns the shape as it is when the distance is 0", () => {
        const solid = roundedBox();
        const result = kernel.stretchFace(solid, planeAt(solid, "x", 20), 0);
        expect(kernel.getVolume(result)).toBeCloseTo(kernel.getVolume(solid), 9);
    });
});

describe("stretchWithHistory and stretchFaceWithHistory", () => {
    /** The input hashes that a flat [hash, count, ...images] list names. */
    function sources(flat: ArrayLike<number>): Map<number, number> {
        const found = new Map<number, number>();
        for (let i = 0; i < flat.length; i += 2 + (flat[i + 1] as number)) {
            found.set(flat[i] as number, flat[i + 1] as number);
        }
        return found;
    }

    function hashes(shape: number): number[] {
        return kernel.getSubShapes(shape, "face").map((face: number) => kernel.hashCode(face, HASH_BOUND));
    }

    it("reports each face of the shape as modified into one face of the result", () => {
        const solid = roundedBox();
        const evo = kernel.stretchWithHistory(solid, { x: 10, y: 0, z: 0 }, X, -0.15, hashes(solid), HASH_BOUND);
        expectStretched(solid, evo.result, -0.15 * SECTION);
        const modified = sources(evo.modified);
        for (const hash of hashes(solid)) {
            expect(modified.get(hash)).toBe(1);
        }
        expect(evo.generated).toHaveLength(0);
        expect(evo.deleted).toHaveLength(0);
    });

    it("gives stretchFace's result with the face form", () => {
        const solid = roundedBox();
        const wall = planeAt(solid, "x", 20);
        const evo = kernel.stretchFaceWithHistory(solid, wall, -0.15, hashes(solid), HASH_BOUND);
        expect(bounds(evo.result)).toEqual(bounds(kernel.stretchFace(solid, wall, -0.15)));
        expect(sources(evo.modified).size).toBe(10);
    });

    it("has an empty history when the distance is 0", () => {
        const solid = roundedBox();
        const evo = kernel.stretchWithHistory(solid, { x: 10, y: 0, z: 0 }, X, 0, hashes(solid), HASH_BOUND);
        expect(evo.modified).toHaveLength(0);
        expect(evo.generated).toHaveLength(0);
        expect(evo.deleted).toHaveLength(0);
    });
});
