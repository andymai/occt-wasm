/**
 * shell with `faceThicknesses`: some walls of a shell have their own thickness
 * (BRepOffset_MakeOffset::MakeThickSolid with SetOffsetOnFace).
 *
 * The block is 20 x 30 x 10 at the origin: 6000 mm³. Every case removes its
 * top face (z = 10), so the cavity is a box and each volume is analytic.
 */
import { describe, it, expect, beforeAll, afterAll, afterEach } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

// eslint-disable-next-line @typescript-eslint/no-explicit-any
let kernel: any;
// eslint-disable-next-line @typescript-eslint/no-explicit-any
let JoinType: any;

beforeAll(async () => {
    const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
    const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");
    const createModule = (await import(jsPath)).default;
    const Module = await createModule({
        locateFile: (path: string) => (path.endsWith(".wasm") ? wasmPath : path),
    });
    const mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    JoinType = mod.JoinType;
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    kernel = new (mod.OcctKernel as any)(Module);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const TOL = 1e-6;
const BLOCK = 20 * 30 * 10;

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

/** The block less a cavity open at the top whose walls are x0, x1, y0, y1 and floor thick. */
function hollowVolume(x0: number, x1: number, y0: number, y1: number, floor: number): number {
    return BLOCK - (20 - x0 - x1) * (30 - y0 - y1) * (10 - floor);
}

describe("shell with faceThicknesses", () => {
    for (const join of ["Arc", "Intersection"] as const) {
        it(`makes one wall thicker than the others (${join} join)`, () => {
            const solid = block();
            const result = kernel.shell(solid, [planeAt(solid, "z", 10)], 1, TOL, JoinType[join], {
                faceThicknesses: [{ face: planeAt(solid, "x", 0), thickness: 3 }],
            });
            expectValidSolid(result);
            expect(kernel.getVolume(result)).toBeCloseTo(hollowVolume(3, 1, 1, 1, 1), 6);
            expectBox(result, [0, 0, 0], [20, 30, 10]);
        });
    }

    it("gives each listed wall its own thickness, thicker or thinner", () => {
        const solid = block();
        const result = kernel.shell(solid, [planeAt(solid, "z", 10)], 1, TOL, JoinType.Arc, {
            faceThicknesses: [
                { face: planeAt(solid, "x", 20), thickness: 0.5 },
                { face: planeAt(solid, "y", 0), thickness: 2 },
                { face: planeAt(solid, "z", 0), thickness: 2.5 },
            ],
        });
        expectValidSolid(result);
        expect(kernel.getVolume(result)).toBeCloseTo(hollowVolume(1, 0.5, 2, 1, 2.5), 6);
        expectBox(result, [0, 0, 0], [20, 30, 10]);
    });

    it("grows the walls outward when every thickness is negative", () => {
        const solid = block();
        const result = kernel.shell(solid, [planeAt(solid, "z", 10)], -1, TOL, JoinType.Intersection, {
            faceThicknesses: [{ face: planeAt(solid, "x", 0), thickness: -3 }],
        });
        expectValidSolid(result);
        expect(kernel.getVolume(result)).toBeCloseTo(24 * 32 * 11 - BLOCK, 6);
        expectBox(result, [-3, -1, -1], [21, 31, 10]);
    });

    it("is the plain shell when no wall has its own thickness", () => {
        const solid = block();
        const result = kernel.shell(solid, [planeAt(solid, "z", 10)], 1, TOL, JoinType.Arc, { faceThicknesses: [] });
        expectValidSolid(result);
        expect(kernel.getVolume(result)).toBeCloseTo(hollowVolume(1, 1, 1, 1, 1), 6);
    });

    it("refuses a removed face as a wall", () => {
        const solid = block();
        const top = planeAt(solid, "z", 10);
        expect(() => kernel.shell(solid, [top], 1, TOL, JoinType.Arc, {
            faceThicknesses: [{ face: top, thickness: 2 }],
        })).toThrow(/is a face to remove/);
    });

    it("refuses a face that is not a face of the solid", () => {
        const solid = block();
        const other = kernel.makeBox(5, 5, 5);
        expect(() => kernel.shell(solid, [planeAt(solid, "z", 10)], 1, TOL, JoinType.Arc, {
            faceThicknesses: [{ face: planeAt(other, "x", 0), thickness: 2 }],
        })).toThrow(/is not a face of the solid/);
    });

    it("refuses a wall thickness of 0 or of the other sign", () => {
        const solid = block();
        const top = planeAt(solid, "z", 10);
        const side = planeAt(solid, "x", 0);
        expect(() => kernel.shell(solid, [top], 1, TOL, JoinType.Arc, {
            faceThicknesses: [{ face: side, thickness: 0 }],
        })).toThrow(/other than 0/);
        expect(() => kernel.shell(solid, [top], 1, TOL, JoinType.Arc, {
            faceThicknesses: [{ face: side, thickness: -2 }],
        })).toThrow(/must have the sign/);
    });

    it("refuses two walls of one tangent chain with different thicknesses", () => {
        const solid = block();
        const vertical = kernel.getSubShapes(solid, "edge").filter((edge: number) => {
            const b = kernel.getBoundingBox(edge);
            return Math.abs(b.xmax - b.xmin) < 1e-9 && Math.abs(b.ymax - b.ymin) < 1e-9;
        });
        expect(vertical).toHaveLength(4);
        // Rounding the vertical edges joins the four sides into one tangent chain.
        const rounded = kernel.fillet(solid, vertical, 2);
        expect(() => kernel.shell(rounded, [planeAt(rounded, "z", 10)], 1, TOL, JoinType.Arc, {
            faceThicknesses: [
                { face: planeAt(rounded, "x", 0), thickness: 2 },
                { face: planeAt(rounded, "y", 0), thickness: 3 },
            ],
        })).toThrow(/are in one tangent chain and need the same thickness/);
    });
});
