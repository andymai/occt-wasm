/**
 * offsetFaces: selected faces of a solid move along their normals, and the
 * faces around them extend or trim to meet them (BRepOffset_MakeOffset with
 * SetOffsetOnFace and the Intersection join).
 *
 * The block is 20 x 30 x 10 at the origin: 6000 mm³.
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

const TOL = 1e-6;
const HASH_BOUND = 2147483647;

type Axis = "x" | "y" | "z";

function block(): number {
    return kernel.makeBox(20, 30, 10);
}

/** The planar face whose bounds are flat at `value` along `axis`. */
function planeAt(shape: number, axis: Axis, value: number): number {
    const found = kernel.getSubShapes(shape, "face").filter((face: number) => {
        if (kernel.surfaceType(face) !== "plane") return false;
        const b = kernel.getBoundingBox(face);
        return Math.abs(b[`${axis}min`] - value) < 1e-6 && Math.abs(b[`${axis}max`] - value) < 1e-6;
    });
    expect(found).toHaveLength(1);
    return found[0];
}

function cylinderFaces(shape: number): number[] {
    return kernel.getSubShapes(shape, "face").filter((face: number) => kernel.getFaceCylinderData(face) !== null);
}

function expectBox(shape: number, min: [number, number, number], max: [number, number, number]): void {
    const b = kernel.getBoundingBox(shape);
    // `+ 0` turns -0 into 0.
    expect([b.xmin, b.ymin, b.zmin].map((v: number) => +v.toFixed(6) + 0)).toEqual(min);
    expect([b.xmax, b.ymax, b.zmax].map((v: number) => +v.toFixed(6) + 0)).toEqual(max);
}

function expectValidSolid(shape: number): void {
    expect(kernel.getShapeType(shape)).toBe("solid");
    expect(kernel.isValid(shape)).toBe(true);
}

/** The block with a 4 mm radius bore through it along Z, as the cut returns it. */
function boredBlock(): number {
    const tool = kernel.translate(kernel.makeCylinder(4, 12), 10, 15, -1);
    return kernel.cut(block(), tool);
}

/** The block with its four vertical edges filleted at 2 mm, so its sides form one tangent chain. */
function roundedBlock(): number {
    const solid = block();
    const vertical = kernel.getSubShapes(solid, "edge").filter((edge: number) => {
        const b = kernel.getBoundingBox(edge);
        return Math.abs(b.xmax - b.xmin) < 1e-9 && Math.abs(b.ymax - b.ymin) < 1e-9;
    });
    expect(vertical).toHaveLength(4);
    return kernel.fillet(solid, vertical, 2);
}

describe("offsetFaces", () => {
    it("moves one face into the material", () => {
        const solid = block();
        const result = kernel.offsetFaces(solid, planeAt(solid, "z", 10), -1, TOL);
        expectValidSolid(result);
        expect(kernel.getVolume(result)).toBeCloseTo(5400, 6);
        expectBox(result, [0, 0, 0], [20, 30, 9]);
    });

    it("moves two faces by one shared distance, in either direction", () => {
        const solid = block();
        const faces = [planeAt(solid, "z", 10), planeAt(solid, "x", 20)];
        const inward = kernel.offsetFaces(solid, faces, -1, TOL);
        expectValidSolid(inward);
        expect(kernel.getVolume(inward)).toBeCloseTo(19 * 30 * 9, 6);
        const outward = kernel.offsetFaces(solid, faces, 1, TOL);
        expectValidSolid(outward);
        expect(kernel.getVolume(outward)).toBeCloseTo(21 * 30 * 11, 6);
        // The Intersection join keeps the edge between the two moved faces sharp.
        expect(kernel.getSubShapes(outward, "face")).toHaveLength(6);
    });

    it("moves each face by its own distance, with mixed signs", () => {
        const solid = block();
        const result = kernel.offsetFaces(solid, [planeAt(solid, "z", 10), planeAt(solid, "x", 20)], [-1, 2], TOL);
        expectValidSolid(result);
        expect(kernel.getVolume(result)).toBeCloseTo(22 * 30 * 9, 6);
        expectBox(result, [0, 0, 0], [22, 30, 9]);
    });

    it("moves every other face by `others`", () => {
        const solid = block();
        const result = kernel.offsetFaces(solid, planeAt(solid, "z", 10), 0, TOL, { others: 1 });
        expectValidSolid(result);
        expect(kernel.getVolume(result)).toBeCloseTo(22 * 32 * 11, 6);
        expectBox(result, [-1, -1, -1], [21, 31, 10]);
    });

    it("opens a bore on a cut result that is a compound around one solid", () => {
        const bored = boredBlock();
        expect(kernel.getShapeType(bored)).toBe("compound");
        const [bore] = cylinderFaces(bored);
        const result = kernel.offsetFaces(bored, bore, -0.2, TOL);
        expectValidSolid(result);
        const radii = cylinderFaces(result).map((face: number) => kernel.getFaceCylinderData(face).radius);
        expect(radii).toHaveLength(1);
        expect(radii[0]).toBeCloseTo(4.2, 9);
        expectBox(result, [0, 0, 0], [20, 30, 10]);
        expect(kernel.getVolume(result)).toBeCloseTo(6000 - Math.PI * 4.2 * 4.2 * 10, 6);
    });

    it("moves the faces tangent to a selected face with it", () => {
        const rounded = roundedBlock();
        const before = kernel.getVolume(rounded);
        const result = kernel.offsetFaces(rounded, planeAt(rounded, "x", 20), -1, TOL);
        expectValidSolid(result);
        // The four sides and the four fillets form one chain, so all of them move in.
        expectBox(result, [1, 1, 0], [19, 29, 10]);
        expect(kernel.getVolume(result)).toBeLessThan(before);
    });

    it("does not spread a distance across a sharp edge", () => {
        const rounded = roundedBlock();
        const top = planeAt(rounded, "z", 10);
        const area = 20 * 30 - (4 - Math.PI) * 4;
        const result = kernel.offsetFaces(rounded, top, -1, TOL);
        expectValidSolid(result);
        expectBox(result, [0, 0, 0], [20, 30, 9]);
        expect(kernel.getVolume(result)).toBeCloseTo(kernel.getVolume(rounded) - area, 4);
    });

    it("refuses two faces of one tangent chain with different distances", () => {
        const rounded = roundedBlock();
        const faces = [planeAt(rounded, "x", 20), planeAt(rounded, "x", 0)];
        expect(() => kernel.offsetFaces(rounded, faces, [-1, -2], TOL)).toThrow(/one tangent chain/);
        expect(() => kernel.offsetFaces(rounded, faces.reverse(), [-1, -2], TOL)).toThrow(/one tangent chain/);
        // One shared distance across the chain is fine.
        expectValidSolid(kernel.offsetFaces(rounded, faces, -1, TOL));
    });

    it("refuses one face given twice with different distances", () => {
        const solid = block();
        const top = planeAt(solid, "z", 10);
        expect(() => kernel.offsetFaces(solid, [top, top], [-1, -2], TOL)).toThrow(/given twice/);
    });

    it("returns the solid as it is when no face moves", () => {
        const solid = block();
        const result = kernel.offsetFaces(solid, planeAt(solid, "z", 10), 0, TOL);
        expect(result).not.toBe(solid);
        expectValidSolid(result);
        expect(kernel.getVolume(result)).toBeCloseTo(6000, 9);
    });

    it("refuses a face that is not on the solid", () => {
        const solid = block();
        const other = kernel.translate(block(), 100, 0, 0);
        expect(() => kernel.offsetFaces(solid, planeAt(other, "z", 10), -1, TOL)).toThrow(/is not a face of the solid/);
    });

    it("refuses a shape that is not a solid", () => {
        const solid = block();
        const top = planeAt(solid, "z", 10);
        expect(() => kernel.offsetFaces(top, top, -1, TOL)).toThrow(/is not a solid/);
    });

    it("refuses a distance list that does not match the faces", () => {
        const solid = block();
        const faces = [planeAt(solid, "z", 10), planeAt(solid, "x", 20)];
        expect(() => kernel.offsetFaces(solid, faces, [-1], TOL)).toThrow(/one entry per face/);
        expect(() => kernel.offsetFaces(solid, [], [], TOL)).toThrow(/no faces given/);
    });

    it("refuses distances that are not finite and a tolerance that is not positive", () => {
        const solid = block();
        const top = planeAt(solid, "z", 10);
        expect(() => kernel.offsetFaces(solid, top, Number.NaN, TOL)).toThrow(/not finite/);
        expect(() => kernel.offsetFaces(solid, top, -1, TOL, { others: Infinity })).toThrow(/not finite/);
        expect(() => kernel.offsetFaces(solid, top, -1, 0)).toThrow(/positive number/);
    });

    it("throws for a face moved through the whole solid, and the kernel stays usable", () => {
        const solid = block();
        const top = planeAt(solid, "z", 10);
        expect(() => kernel.offsetFaces(solid, top, -11, TOL)).toThrow(/nothing is left of the solid/);
        expect(() => kernel.offsetFaces(solid, [top, planeAt(solid, "z", 0)], -6, TOL)).toThrow(/nothing is left of the solid/);
        const after = block();
        expect(kernel.getVolume(kernel.offsetFaces(after, planeAt(after, "z", 10), -1, TOL))).toBeCloseTo(5400, 6);
    });
});

describe("offsetFacesWithHistory", () => {
    /** The input hashes that a flat [hash, count, ...images] list names. */
    function sources(flat: ArrayLike<number>): Map<number, number> {
        const found = new Map<number, number>();
        for (let i = 0; i < flat.length; i += 2 + (flat[i + 1] as number)) {
            found.set(flat[i] as number, flat[i + 1] as number);
        }
        return found;
    }

    it("reports each face of the solid as generating one face of the result", () => {
        const solid = block();
        const faces = kernel.getSubShapes(solid, "face");
        const hashes = faces.map((face: number) => kernel.hashCode(face, HASH_BOUND));
        const evo = kernel.offsetFacesWithHistory(solid, planeAt(solid, "z", 10), -1, TOL, hashes, HASH_BOUND);
        expect(kernel.getVolume(evo.result)).toBeCloseTo(5400, 6);
        // BRepOffset_MakeOffset reports offset faces as generated, as offsetWithHistory does.
        const generated = sources(evo.generated);
        for (const hash of hashes) {
            expect(generated.get(hash)).toBe(1);
        }
        expect(evo.modified).toHaveLength(0);
        expect(evo.deleted).toHaveLength(0);
    });

    it("matches offsetFaces with per-face distances and `others`", () => {
        const solid = block();
        const faces = [planeAt(solid, "z", 10), planeAt(solid, "x", 20)];
        const hashes = kernel.getSubShapes(solid, "face").map((face: number) => kernel.hashCode(face, HASH_BOUND));
        const evo = kernel.offsetFacesWithHistory(solid, faces, [-1, 2], TOL, hashes, HASH_BOUND, { others: 0.5 });
        const plain = kernel.offsetFaces(solid, faces, [-1, 2], TOL, { others: 0.5 });
        expect(kernel.getVolume(evo.result)).toBeCloseTo(kernel.getVolume(plain), 9);
        expectBox(evo.result, [-0.5, -0.5, -0.5], [22, 30.5, 9]);
    });

    it("has an empty history when no face moves", () => {
        const solid = block();
        const hashes = kernel.getSubShapes(solid, "face").map((face: number) => kernel.hashCode(face, HASH_BOUND));
        const evo = kernel.offsetFacesWithHistory(solid, planeAt(solid, "z", 10), 0, TOL, hashes, HASH_BOUND);
        expect(kernel.getVolume(evo.result)).toBeCloseTo(6000, 9);
        expect(evo.modified).toHaveLength(0);
        expect(evo.generated).toHaveLength(0);
        expect(evo.deleted).toHaveLength(0);
    });
});
