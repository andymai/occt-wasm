/**
 * classifyPoint: BRepClass3d_SolidClassifier wrapped for solids/compounds:
 * points strictly inside are "in", boundary points within the tolerance are
 * "on", everything else is "out".
 *
 * Unlike containsPoint (which collapses IN and ON into a single boolean),
 * classifyPoint keeps the three states distinct so callers can tell a real
 * interior overlap from mere boundary contact.
 */
import { describe, it, expect, beforeAll, afterAll, afterEach } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import type { PointClassification, ShapeHandle, Vec3 } from "../ts/src/index.ts";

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
    kernel = new mod.OcctKernel(Module);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel.releaseAll());

describe("classifyPointOnFace", () => {
    it("takes a tolerance for the boundary", () => {
        const [face] = kernel.getSubShapes(kernel.makeBox(10, 10, 10), "face");
        const { uMin, vMin, vMax } = kernel.uvBounds(face);
        const v = (vMin + vMax) / 2;
        expect(kernel.classifyPointOnFace(face, uMin - 1e-3, v)).toBe("out");
        expect(kernel.classifyPointOnFace(face, uMin - 1e-3, v, 1e-2)).toBe("on");
        expect(kernel.classifyPointOnFace(face, uMin, v, 0)).toBe("on");
    });

    const p = (x: number, y: number, z = 0): Vec3 => ({ x, y, z });
    const classifyAt = (face: ShapeHandle, point: Vec3, tolerance: number): PointClassification => {
        const { u, v } = kernel.uvFromPoint(face, point);
        return kernel.classifyPointOnFace(face, u, v, tolerance);
    };

    it("measures to an arc and not to its circle past the ends", () => {
        const disc = kernel.makeFace(
            kernel.makeWire([
                kernel.makeArcEdge(p(100, 0), p(0, 100), p(-100, 0)),
                kernel.makeLineEdge(p(-100, 0), p(100, 0)),
            ]),
        );
        expect(classifyAt(disc, p(99.62, -8.72), 0.1)).toBe("out");
        expect(classifyAt(disc, p(86.6, -50), 1)).toBe("out");
        expect(classifyAt(disc, p(86.6, -50), 51)).toBe("on");
        expect(classifyAt(disc, p(102, 0), 1)).toBe("out");
        expect(classifyAt(disc, p(100.5, 0), 1)).toBe("on");
        expect(classifyAt(disc, p(0, -0.9), 1)).toBe("on");
    });

    it("reads a point inside a plate with round corners as in", () => {
        const [near, far] = [20 - 10 * Math.SQRT2, 10 * Math.SQRT2 - 20];
        const plate = kernel.makeFace(
            kernel.makeWire([
                kernel.makeLineEdge(p(20, 0), p(80, 0)),
                kernel.makeArcEdge(p(80, 0), p(100 + far, near), p(100, 20)),
                kernel.makeLineEdge(p(100, 20), p(100, 40)),
                kernel.makeArcEdge(p(100, 40), p(100 + far, 60 + far), p(80, 60)),
                kernel.makeLineEdge(p(80, 60), p(20, 60)),
                kernel.makeArcEdge(p(20, 60), p(near, 60 + far), p(0, 40)),
                kernel.makeLineEdge(p(0, 40), p(0, 20)),
                kernel.makeArcEdge(p(0, 20), p(near, near), p(20, 0)),
            ]),
        );
        expect(classifyAt(plate, p(36.1, 9.5), 1)).toBe("in");
        expect(classifyAt(plate, p(36.1, 9.5), 10)).toBe("on");
        expect(classifyAt(plate, p(near + 0.5, near + 0.5), 1)).toBe("on");
    });

    it("measures a length on a cylinder with a slanted cut", () => {
        const slope = { point: p(0, 0, 50), direction: p(0, 1, 0) };
        const tool = kernel.rotate(
            kernel.makeBoxFromCorners(p(-200, -200, 50), p(200, 200, 400)),
            slope,
            -Math.PI / 4,
        );
        const faces = kernel.getSubShapes(kernel.cut(kernel.makeCylinder(20, 100), tool), "face");
        const side = faces.find((face: ShapeHandle) => kernel.surfaceType(face) === "cylinder");
        expect(classifyAt(side, p(-20, 0, 30 - 0.035), 0.5)).toBe("on");
        expect(classifyAt(side, p(-20, 0, 30.3), 0.5)).toBe("on");
        expect(classifyAt(side, p(-20, 0, 29), 0.5)).toBe("in");
        expect(classifyAt(side, p(-20, 0, 31), 0.5)).toBe("out");
    });

    it("counts the seam of a closed surface as an edge", () => {
        for (const [shape, v] of [
            [kernel.makeCylinder(100, 50), 25],
            [kernel.makeSphere(100), 0],
        ]) {
            const faces = kernel.getSubShapes(shape, "face");
            const closed = faces.find((face: ShapeHandle) => kernel.surfaceType(face) !== "plane");
            expect(kernel.classifyPointOnFace(closed, 0, v)).toBe("on");
            expect(kernel.classifyPointOnFace(closed, 0.005, v, 0.1)).toBe("in");
            expect(kernel.classifyPointOnFace(closed, 0.005, v, 1)).toBe("on");
            expect(kernel.classifyPointOnFace(closed, 0.05, v, 1)).toBe("in");
        }
    });

    it("measures a length on a B-spline surface with a range from 0 to 1", () => {
        const patch = kernel.nurbsSurface({
            degreeU: 1,
            degreeV: 1,
            poles: [
                [p(0, 0), p(0, 100)],
                [p(100, 0), p(100, 100)],
            ],
            knotsU: [0, 1],
            knotsV: [0, 1],
            multiplicitiesU: [2, 2],
            multiplicitiesV: [2, 2],
        });
        expect(kernel.classifyPointOnFace(patch, 0.05, 0.5, 1)).toBe("in");
        expect(kernel.classifyPointOnFace(patch, 0.05, 0.5, 5.1)).toBe("on");
        expect(kernel.classifyPointOnFace(patch, 0.005, 0.5, 1)).toBe("on");
    });
});

describe("classifyPoint", () => {
    it("classifies interior, face, edge, vertex and exterior points of a box", () => {
        const box = kernel.makeBox(10, 10, 10);
        const tol = 1e-7;
        // Strictly interior.
        expect(kernel.classifyPoint(box, { x: 5, y: 5, z: 5 }, tol)).toBe("in");
        // Face interior.
        expect(kernel.classifyPoint(box, { x: 0, y: 5, z: 5 }, tol)).toBe("on");
        expect(kernel.classifyPoint(box, { x: 10, y: 5, z: 5 }, tol)).toBe("on");
        // Edge interior.
        expect(kernel.classifyPoint(box, { x: 5, y: 0, z: 5 }, tol)).toBe("on");
        // Vertex.
        expect(kernel.classifyPoint(box, { x: 0, y: 0, z: 0 }, tol)).toBe("on");
        expect(kernel.classifyPoint(box, { x: 10, y: 10, z: 10 }, tol)).toBe("on");
        // Strictly outside.
        expect(kernel.classifyPoint(box, { x: -1, y: 5, z: 5 }, tol)).toBe("out");
        expect(kernel.classifyPoint(box, { x: 5, y: 5, z: 11 }, tol)).toBe("out");
    });

    it("classifies axis, curved wall and exterior points of a cylinder", () => {
        const cyl = kernel.makeCylinder(5, 20);
        const tol = 1e-7;
        expect(kernel.classifyPoint(cyl, { x: 0, y: 0, z: 10 }, tol)).toBe("in");
        // Curved lateral surface and top cap are boundary points.
        expect(kernel.classifyPoint(cyl, { x: 5, y: 0, z: 10 }, tol)).toBe("on");
        expect(kernel.classifyPoint(cyl, { x: 0, y: 0, z: 20 }, tol)).toBe("on");
        // Outside the lateral wall and beyond the caps.
        expect(kernel.classifyPoint(cyl, { x: 6, y: 0, z: 10 }, tol)).toBe("out");
        expect(kernel.classifyPoint(cyl, { x: 0, y: 0, z: 21 }, tol)).toBe("out");
    });

    it("reports points within the supplied tolerance of a boundary as on", () => {
        const box = kernel.makeBox(10, 10, 10);
        const nearOutside = { x: -1e-3, y: 5, z: 5 };
        const nearInside = { x: 1e-3, y: 5, z: 5 };
        // Tight tolerance: outside stays out, inside stays in.
        expect(kernel.classifyPoint(box, nearOutside, 1e-7)).toBe("out");
        expect(kernel.classifyPoint(box, nearInside, 1e-7)).toBe("in");
        // Wide tolerance: both fall inside the boundary band -> on.
        expect(kernel.classifyPoint(box, nearOutside, 1e-2)).toBe("on");
        expect(kernel.classifyPoint(box, nearInside, 1e-2)).toBe("on");
        // A point far inside is still in, and a far point is still out,
        // even with a wide tolerance.
        expect(kernel.classifyPoint(box, { x: 5, y: 5, z: 5 }, 1e-2)).toBe("in");
        expect(kernel.classifyPoint(box, { x: -1, y: 5, z: 5 }, 1e-2)).toBe("out");
        // Zero tolerance falls back to the shape's own tolerances.
        expect(kernel.classifyPoint(box, { x: 5, y: 5, z: 5 }, 0)).toBe("in");
        // A point barely outside a face within tolerance is on.
        expect(kernel.classifyPoint(box, { x: 10 + 1e-8, y: 5, z: 5 }, 1e-7)).toBe("on");
    });

    it("classifies points in and between the two boxes of a compound", () => {
        // Compound is classified as a whole: a point inside a solid of the
        // compound is "in", a point in the gap between them is "out".
        const a = kernel.makeBox(4, 4, 4);
        const b = kernel.translate(a, 10, 0, 0);
        const compound = kernel.makeCompound([a, b]);
        expect(kernel.classifyPoint(compound, { x: 2, y: 2, z: 2 }, 1e-7)).toBe("in");
        expect(kernel.classifyPoint(compound, { x: 12, y: 2, z: 2 }, 1e-7)).toBe("in");
        expect(kernel.classifyPoint(compound, { x: 7, y: 2, z: 2 }, 1e-7)).toBe("out");
    });

    it("is consistent with containsPoint: non-out is exactly contained", () => {
        const box = kernel.makeBox(10, 10, 10);
        const tol = 1e-7;
        const coords = [-1e-3, 0, 1e-3, 5, 10 - 1e-3, 10, 10 + 1e-3];
        for (const x of coords) {
            for (const y of coords) {
                for (const z of coords) {
                    const p = { x, y, z };
                    const contained = kernel.containsPoint(box, p, tol);
                    const state = kernel.classifyPoint(box, p, tol);
                    expect(state !== "out", `containsPoint and classifyPoint disagree at ${JSON.stringify(p)}`).toBe(
                        contained,
                    );
                }
            }
        }
    });

    it("rejects an invalid shape id with an OcctError naming classifyPoint", () => {
        expect(() => kernel.classifyPoint(999_999, { x: 0, y: 0, z: 0 }, 1e-7)).toThrow(
            /classifyPoint: Invalid shape ID/,
        );
    });
});