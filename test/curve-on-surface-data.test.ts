/**
 * curveOnSurfaceData: the pcurve of an edge on a face, decoded to CurveData in
 * the 2D z=0 encoding (x/y hold the 2D values, z is 0, a frame's handedness
 * sits in axis.z and bspline poles are [u, v, 0]).
 */
import { describe, it, expect, beforeAll, afterAll, afterEach } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import type { OcctKernel, CurveData, ShapeHandle, Vec3 } from "../ts/src/index.js";

const __dirname = dirname(fileURLToPath(import.meta.url));

let kernel: OcctKernel;
let mod: typeof import("../ts/src/index.js");

beforeAll(async () => {
    const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
    const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");
    const createModule = (await import(jsPath)).default;
    const Module = await createModule({
        locateFile: (path: string) => (path.endsWith(".wasm") ? wasmPath : path),
    });
    mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    kernel = new (mod.OcctKernel as any)(Module);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const p = (x: number, y: number, z: number): Vec3 => ({ x, y, z });

function expectVec(actual: Vec3, expected: Vec3, digits = 9): void {
    expect(actual.x).toBeCloseTo(expected.x, digits);
    expect(actual.y).toBeCloseTo(expected.y, digits);
    expect(actual.z).toBeCloseTo(expected.z, digits);
}

/** The first face whose surface is of the given kind. */
function faceOfKind(shape: ShapeHandle, kind: string): ShapeHandle {
    const face = kernel.getSubShapes(shape, "face").find((f) => kernel.surfaceType(f) === kind);
    if (face === undefined) throw new Error(`no ${kind} face`);
    return face;
}

/** The 2D point of a line or circle pcurve at `param`. */
function pcurvePoint(data: CurveData, param: number): { u: number; v: number } {
    if (data.kind === "line") {
        return {
            u: data.point.x + data.direction.x * param,
            v: data.point.y + data.direction.y * param,
        };
    }
    if (data.kind === "circle") {
        // A right-handed frame: axis = xDirection x yDirection, so yDirection = axis x xDirection.
        const yDir = {
            x: data.axis.y * data.xDirection.z - data.axis.z * data.xDirection.y,
            y: data.axis.z * data.xDirection.x - data.axis.x * data.xDirection.z,
        };
        const c = Math.cos(param);
        const s = Math.sin(param);
        return {
            u: data.center.x + data.radius * (c * data.xDirection.x + s * yDir.x),
            v: data.center.y + data.radius * (c * data.xDirection.y + s * yDir.y),
        };
    }
    throw new Error(`no point form for ${data.kind}`);
}

function expectPlanarPoles(poles: number[]): void {
    expect(poles.length % 3).toBe(0);
    for (let i = 2; i < poles.length; i += 3) {
        expect(poles[i]).toBe(0);
    }
}

/** Every 3D field of the decoded CurveData keeps its z = 0 2D encoding. */
function expectPlanarCurveData(data: CurveData): void {
    switch (data.kind) {
        case "line":
            expect(data.point.z).toBe(0);
            expect(data.direction.z).toBe(0);
            break;
        case "circle":
            expect(data.center.z).toBe(0);
            expect(data.xDirection.z).toBe(0);
            expect(data.axis.x).toBe(0);
            expect(data.axis.y).toBe(0);
            expect(Math.abs(Math.abs(data.axis.z) - 1)).toBeLessThan(1e-9);
            break;
        case "ellipse":
        case "hyperbola":
            expect(data.center.z).toBe(0);
            expect(data.majorDirection.z).toBe(0);
            expect(data.axis.x).toBe(0);
            expect(data.axis.y).toBe(0);
            expect(Math.abs(Math.abs(data.axis.z) - 1)).toBeLessThan(1e-9);
            break;
        case "parabola":
            expect(data.vertex.z).toBe(0);
            expect(data.xDirection.z).toBe(0);
            expect(data.axis.x).toBe(0);
            expect(data.axis.y).toBe(0);
            expect(Math.abs(Math.abs(data.axis.z) - 1)).toBeLessThan(1e-9);
            break;
        case "bspline":
            expectPlanarPoles(data.bspline.poles);
            break;
        default:
            if (data.bspline !== undefined) expectPlanarPoles(data.bspline.poles);
            break;
    }
}

describe("curveOnSurfaceData", () => {
    it("reads a planar face's straight edge as a 2D line, matching the face's UV", () => {
        const box = kernel.makeBox(10, 20, 30);
        let checked = 0;
        for (const face of kernel.getSubShapes(box, "face")) {
            if (kernel.surfaceType(face) !== "plane") continue;
            for (const edge of kernel.getSubShapes(face, "edge")) {
                const data = kernel.curveOnSurfaceData(edge, face);
                expect(data.kind).toBe("line");
                if (data.kind !== "line") throw new Error(data.kind);
                expect(data.point.z).toBe(0);
                expect(data.direction.z).toBe(0);
                expect(data.first).toBeLessThan(data.last);
                const mid = (data.first + data.last) / 2;
                const uv = pcurvePoint(data, mid);
                expectVec(kernel.pointOnSurface(face, uv.u, uv.v), kernel.curvePointAtParam(edge, mid));
                checked++;
            }
        }
        expect(checked).toBe(24);
    });

    it("reads a planar face's circular edge as a 2D circle with axis.z = ±1", () => {
        const cylinder = kernel.makeCylinder(5, 10);
        const planes = kernel.getSubShapes(cylinder, "face").filter((f) => kernel.surfaceType(f) === "plane");
        expect(planes.length).toBe(2);
        for (const face of planes) {
            for (const edge of kernel.getSubShapes(face, "edge")) {
                if (kernel.curveType(edge) !== "circle") continue;
                const data = kernel.curveOnSurfaceData(edge, face);
                expect(data.kind).toBe("circle");
                if (data.kind !== "circle") throw new Error(data.kind);
                expect(data.radius).toBeCloseTo(5, 9);
                expectPlanarCurveData(data);
                const mid = (data.first + data.last) / 2;
                const uv = pcurvePoint(data, mid);
                expectVec(kernel.pointOnSurface(face, uv.u, uv.v), kernel.curvePointAtParam(edge, mid));
            }
        }
    });

    it("reports the frame handedness in axis.z on both planar caps", () => {
        const cylinder = kernel.makeCylinder(5, 10);
        const planes = kernel.getSubShapes(cylinder, "face").filter((f) => kernel.surfaceType(f) === "plane");
        expect(planes.length).toBe(2);
        for (const face of planes) {
            const edge = kernel.getSubShapes(face, "edge").find((e) => kernel.curveType(e) === "circle");
            if (edge === undefined) throw new Error("no circle edge");
            const data = kernel.curveOnSurfaceData(edge, face);
            if (data.kind !== "circle") throw new Error(data.kind);
            expect(Math.abs(data.axis.z)).toBeCloseTo(1, 12);
            // pcurvePoint builds yDirection from axis.z, so the 3D match checks
            // that the reported handedness sign is the right one.
            const mid = (data.first + data.last) / 2;
            const uv = pcurvePoint(data, mid);
            expectVec(kernel.pointOnSurface(face, uv.u, uv.v), kernel.curvePointAtParam(edge, mid));
        }
    });

    it("reads the planar faces of a transformed or imported solid, which store no pcurve", () => {
        const source = kernel.cut(kernel.makeBox(10, 20, 30), kernel.makeCylinder(5, 40));
        const solids = [
            kernel.translate(source, 1, 2, 3),
            kernel.rotate(source, { point: p(1, 0, 0), direction: p(1, 1, 0) }, 0.7),
            kernel.mirror(source, p(0, 0, 0), p(1, 0, 0)),
            kernel.scale(source, p(0, 0, 0), 2),
            kernel.importStep(kernel.exportStep(source)),
        ];
        let checked = 0;
        for (const solid of solids) {
            for (const face of kernel.getSubShapes(solid, "face")) {
                if (kernel.surfaceType(face) !== "plane") continue;
                for (const edge of kernel.getSubShapes(face, "edge")) {
                    const data = kernel.curveOnSurfaceData(edge, face);
                    expectPlanarCurveData(data);
                    for (const fraction of [0, 0.3, 1]) {
                        const param = data.first + (data.last - data.first) * fraction;
                        const uv = pcurvePoint(data, param);
                        expectVec(kernel.pointOnSurface(face, uv.u, uv.v), kernel.curvePointAtParam(edge, param), 6);
                    }
                    checked++;
                }
            }
        }
        expect(checked).toBe(5 * 26);
    });

    it("reads the lateral face of a cylinder: lines for the seam and both rims", () => {
        const cylinder = kernel.makeCylinder(5, 10);
        const face = faceOfKind(cylinder, "cylinder");
        const edges = kernel.getSubShapes(face, "edge");
        expect(edges.length).toBeGreaterThanOrEqual(3);
        for (const edge of edges) {
            const data = kernel.curveOnSurfaceData(edge, face);
            expect(data.kind).toBe("line");
            if (data.kind !== "line") throw new Error(data.kind);
            expectPlanarCurveData(data);
            const mid = (data.first + data.last) / 2;
            const uv = pcurvePoint(data, mid);
            expectVec(kernel.pointOnSurface(face, uv.u, uv.v), kernel.curvePointAtParam(edge, mid));
        }
    });

    it("reads a sphere's seam edge as the u = const line of the meridians", () => {
        const sphere = kernel.makeSphere(3);
        const face = faceOfKind(sphere, "sphere");
        const seam = kernel.getSubShapes(face, "edge").find((e) => kernel.curveType(e) === "circle");
        if (seam === undefined) throw new Error("no seam edge");
        const data = kernel.curveOnSurfaceData(seam, face);
        expect(data.kind).toBe("line");
        if (data.kind !== "line") throw new Error(data.kind);
        expect(Math.abs(data.direction.x)).toBeLessThan(1e-9);
        expectPlanarCurveData(data);
        const mid = (data.first + data.last) / 2;
        const uv = pcurvePoint(data, mid);
        expectVec(kernel.pointOnSurface(face, uv.u, uv.v), kernel.curvePointAtParam(seam, mid), 6);
    });

    it("keeps every pcurve of box, cylinder and torus in the 2D encoding", () => {
        const shapes = [kernel.makeBox(3, 4, 5), kernel.makeCylinder(4, 6), kernel.makeTorus(5, 1)];
        let checked = 0;
        for (const shape of shapes) {
            for (const face of kernel.getSubShapes(shape, "face")) {
                for (const edge of kernel.getSubShapes(face, "edge")) {
                    const data = kernel.curveOnSurfaceData(edge, face);
                    expect(data.first).toBeLessThanOrEqual(data.last);
                    expectPlanarCurveData(data);
                    checked++;
                }
            }
        }
        expect(checked).toBeGreaterThan(10);
    });

    it("reads a B-spline pcurve with its poles in the z=0 plane", () => {
        const box = kernel.makeBox(10, 20, 30);
        // The z = 0 planar face. An extrusion face's surface is unbounded along
        // v, which makes GeomProjLib::Curve2d fail in edgeOnSurface.
        const face = kernel.getSubShapes(box, "face").find((f) => {
            const bounds = kernel.getBoundingBox(f);
            return Math.abs(bounds.zmin) < 1e-6 && Math.abs(bounds.zmax) < 1e-6;
        });
        if (face === undefined) throw new Error("no z=0 face");
        const edge = kernel.edgeOnSurface(face, [p(1, 1.5, 0), p(2, 2.6, 0), p(3, 1.5, 0)]);
        const data = kernel.curveOnSurfaceData(edge, face);
        expect(data.first).toBeLessThan(data.last);
        const bspline = "bspline" in data ? data.bspline : undefined;
        expect(bspline).toBeDefined();
        if (bspline === undefined) throw new Error(data.kind);
        expect(bspline.rational || bspline.weights.length === 0).toBe(true);
        expectPlanarPoles(bspline.poles);
        expect(bspline.knots.length).toBe(bspline.multiplicities.length);
        const totalMultiplicity = bspline.multiplicities.reduce((sum, value) => sum + value, 0);
        if (!bspline.periodic) {
            expect(totalMultiplicity).toBe(bspline.poles.length / 3 + bspline.degree + 1);
        }
    });

    it("ignores the face's orientation: a reversed face gives the same pcurve data", () => {
        const cylinder = kernel.makeCylinder(5, 10);
        const face = faceOfKind(cylinder, "plane");
        const edge = kernel.getSubShapes(face, "edge").find((e) => kernel.curveType(e) === "circle");
        if (edge === undefined) throw new Error("no circle edge");
        const forward = kernel.curveOnSurfaceData(edge, face);
        const reversed = kernel.curveOnSurfaceData(edge, kernel.reverseShape(face));
        expect(reversed).toEqual(forward);
    });

    it("gives each use of a seam edge its own side, so the flat boundary closes", () => {
        const shapes = [kernel.makeCylinder(5, 10), kernel.makeCone(5, 2, 8), kernel.makeSphere(3), kernel.makeTorus(8, 2)];
        let seams = 0;
        for (const shape of shapes) {
            for (const solid of [shape, kernel.reverseShape(shape)]) {
                for (const face of kernel.getSubShapes(solid, "face")) {
                    const wire = kernel.getSubShapes(face, "wire")[0]!;
                    const uses = kernel.wireEdgesOnFace(wire, face);
                    seams += uses.length - kernel.getSubShapes(wire, "edge").length;
                    const ends = uses.map((edge) => {
                        const data = kernel.curveOnSurfaceData(edge, face);
                        const range = [pcurvePoint(data, data.first), pcurvePoint(data, data.last)] as const;
                        return kernel.shapeOrientation(edge) === "reversed" ? [range[1], range[0]] as const : range;
                    });
                    ends.forEach(([, end], i) => {
                        const [start] = ends[(i + 1) % ends.length]!;
                        expect(Math.hypot(end.u - start.u, end.v - start.v)).toBeLessThan(1e-9);
                    });
                }
            }
        }
        expect(seams).toBe(10);
    });

    it("rejects shapes that are not an edge or a face", () => {
        const box = kernel.makeBox(1, 1, 1);
        const face = kernel.getSubShapes(box, "face")[0]!;
        const edge = kernel.getSubShapes(box, "edge")[0]!;
        expect(() => kernel.curveOnSurfaceData(face, face)).toThrow(/expected \(edge, face\)/);
        expect(() => kernel.curveOnSurfaceData(edge, edge)).toThrow(/expected \(edge, face\)/);
        expect(() => kernel.curveOnSurfaceData(edge, box)).toThrow(/expected \(edge, face\)/);
    });

    it("rejects an edge that has no stored pcurve on the face", () => {
        const a = kernel.makeBox(10, 10, 10);
        const b = kernel.translate(kernel.makeBox(1, 1, 1), 50, 0, 0);
        const face = kernel.getSubShapes(a, "face")[0]!;
        const edge = kernel.getSubShapes(b, "edge")[0]!;
        expect(() => kernel.curveOnSurfaceData(edge, face)).toThrow(/no stored native pcurve/);
    });

    it("does not add arena handles to the call", () => {
        const box = kernel.makeBox(10, 20, 30);
        const face = kernel.getSubShapes(box, "face")[0]!;
        const edge = kernel.getSubShapes(face, "edge")[0]!;
        const before = kernel.shapeCount;
        kernel.curveOnSurfaceData(edge, face);
        expect(kernel.shapeCount).toBe(before);
    });

    it("matches the edge's 3D curve along the whole parameter range", () => {
        const box = kernel.makeBox(10, 20, 30);
        let checked = 0;
        for (const face of kernel.getSubShapes(box, "face")) {
            for (const edge of kernel.getSubShapes(face, "edge")) {
                const data = kernel.curveOnSurfaceData(edge, face);
                if (data.kind !== "line") throw new Error(data.kind);
                for (const fraction of [0, 0.25, 0.5, 0.75, 1]) {
                    const param = data.first + (data.last - data.first) * fraction;
                    const uv = pcurvePoint(data, param);
                    expectVec(
                        kernel.pointOnSurface(face, uv.u, uv.v),
                        kernel.curvePointAtParam(edge, param),
                    );
                    checked++;
                }
            }
        }
        expect(checked).toBe(24 * 5);
    });

    it("gives a full circle edge a pcurve that spans one full turn", () => {
        const cylinder = kernel.makeCylinder(5, 10);
        const face = faceOfKind(cylinder, "plane");
        const edge = kernel.getSubShapes(face, "edge").find((e) => kernel.curveType(e) === "circle");
        if (edge === undefined) throw new Error("no circle edge");
        const data = kernel.curveOnSurfaceData(edge, face);
        if (data.kind !== "circle") throw new Error(data.kind);
        expect(data.last - data.first).toBeCloseTo(2 * Math.PI, 9);
        for (const fraction of [0, 0.125, 0.25, 0.5, 0.75]) {
            const param = data.first + (data.last - data.first) * fraction;
            const uv = pcurvePoint(data, param);
            expectVec(kernel.pointOnSurface(face, uv.u, uv.v), kernel.curvePointAtParam(edge, param));
        }
    });

    it("rejects an edge of another face that has no pcurve on the given face", () => {
        const box = kernel.makeBox(10, 20, 30);
        const face = kernel.getSubShapes(box, "face")[0]!;
        const onFace = kernel.getSubShapes(face, "edge");
        const foreign = kernel
            .getSubShapes(box, "edge")
            .find((candidate) => !onFace.some((own) => kernel.isSame(candidate, own)));
        if (foreign === undefined) throw new Error("no edge outside the face");
        const before = kernel.shapeCount;
        expect(() => kernel.curveOnSurfaceData(foreign, face)).toThrow(/no stored native pcurve/);
        expect(kernel.shapeCount).toBe(before);
    });

    it("reads a stored pcurve of an edge that does not bound the face", () => {
        const side = faceOfKind(kernel.makeCylinder(5, 10), "cylinder");
        const points = Array.from({ length: 8 }, (_, k) => {
            const angle = (-2 * Math.PI * k) / 8;
            return { u: 2 + 0.3 * Math.cos(angle), v: 5 + 0.3 * Math.sin(angle) };
        });
        const ring = kernel.interpolateUVCurveOnSurface(side, points, { periodic: true });
        const holed = kernel.addHolesInFace(side, [kernel.makeWire([ring])]);
        const filled = kernel.removeHolesFromFace(holed, [0]);
        const hole = kernel
            .getSubShapes(holed, "edge")
            .find((edge) => kernel.curveOnSurfaceData(edge, holed).kind === "bspline")!;
        const bounds = (face: ShapeHandle): boolean => kernel.getSubShapes(face, "edge").some((edge) => kernel.isSame(edge, hole));
        expect([bounds(side), bounds(holed), bounds(filled)]).toEqual([false, true, false]);

        const built = kernel.curveOnSurfaceData(ring, side);
        expect(built.kind).toBe("bspline");
        expect(kernel.curveOnSurfaceData(hole, holed)).toEqual(built);
        expect(kernel.curveOnSurfaceData(hole, filled)).toEqual(built);
    });

    it("reports failures as OcctError with the method as operation", () => {
        const box = kernel.makeBox(1, 1, 1);
        const face = kernel.getSubShapes(box, "face")[0]!;
        const edge = kernel.getSubShapes(face, "edge")[0]!;
        let error: unknown;
        try {
            kernel.curveOnSurfaceData(face, face);
        } catch (e) {
            error = e;
        }
        expect(error).toBeInstanceOf(mod.OcctError);
        const occtError = error as InstanceType<typeof mod.OcctError>;
        expect(occtError.operation).toBe("curveOnSurfaceData");
        expect(occtError.message).toBe("curveOnSurfaceData: expected (edge, face)");

        let badId: unknown;
        try {
            kernel.curveOnSurfaceData(edge, 0xffffffff as ShapeHandle);
        } catch (e) {
            badId = e;
        }
        expect(badId).toBeInstanceOf(mod.OcctError);
        expect((badId as InstanceType<typeof mod.OcctError>).code).toBe(mod.OcctErrorCode.InvalidShapeId);
    });
});
