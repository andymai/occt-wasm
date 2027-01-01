/**
 * interpolateUVCurveOnSurface: an edge on a face built from a 2D B-spline
 * interpolating (u, v) points through given parameters, with the pcurve kept
 * on the face and the 3D curve built from it.
 */
import { describe, it, expect, beforeAll, afterAll, afterEach } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import type { OcctKernel, ShapeHandle, Vec3 } from "../ts/src/index.js";

const __dirname = dirname(fileURLToPath(import.meta.url));

let kernel: OcctKernel;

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

const p = (x: number, y: number, z: number): Vec3 => ({ x, y, z });

function expectVec(actual: Vec3, expected: Vec3, digits = 6): void {
    expect(actual.x).toBeCloseTo(expected.x, digits);
    expect(actual.y).toBeCloseTo(expected.y, digits);
    expect(actual.z).toBeCloseTo(expected.z, digits);
}

function faceOfKind(shape: ShapeHandle, kind: string): ShapeHandle {
    const face = kernel.getSubShapes(shape, "face").find((f) => kernel.surfaceType(f) === kind);
    if (face === undefined) throw new Error(`no ${kind} face`);
    return face;
}

describe("interpolateUVCurveOnSurface", () => {
    it("interpolates a planar face through explicit parameters", () => {
        const face = kernel.makeRectangle(10, 8);
        const targets = [p(1, 1, 0), p(5, 4, 0), p(9, 7, 0)];
        const points2d = targets.map((pt) => kernel.uvFromPoint(face, pt));
        const params = [0, 1, 2];
        const before = kernel.shapeCount;
        const edge = kernel.interpolateUVCurveOnSurface(
            face,
            points2d.map((uv) => ({ x: uv.u, y: uv.v })),
            { params },
        );
        expect(kernel.shapeCount).toBe(before + 1);
        for (let i = 0; i < params.length; i++) {
            const uv = points2d[i]!;
            const onSurface = kernel.pointOnSurface(face, uv.u, uv.v);
            expectVec(onSurface, targets[i]!);
            expectVec(kernel.curvePointAtParam(edge, params[i]!), onSurface);
        }
        kernel.release(edge);
        expect(kernel.shapeCount).toBe(before);
    });

    it("uses uniform parameters when none are given", () => {
        const face = kernel.makeRectangle(10, 8);
        const points2d = [
            { x: -3, y: -2 },
            { x: 0, y: 1 },
            { x: 2, y: -1 },
        ];
        const edge = kernel.interpolateUVCurveOnSurface(face, points2d);
        const range = kernel.curveParameters(edge);
        expect(range.first).toBeCloseTo(0, 6);
        expect(range.last).toBeCloseTo(1, 6);
        for (let i = 0; i < points2d.length; i++) {
            const uv = points2d[i]!;
            const param = range.first + (i / (points2d.length - 1)) * (range.last - range.first);
            expectVec(
                kernel.curvePointAtParam(edge, param),
                kernel.pointOnSurface(face, uv.x, uv.y),
            );
        }
    });

    it("closes a periodic UV circle on a cylinder within 1e-6 of the face", () => {
        const cylinder = kernel.makeCylinder(5, 10);
        const face = faceOfKind(cylinder, "cylinder");
        const bounds = kernel.uvBounds(face);
        const centerU = (bounds.uMin + bounds.uMax) / 2;
        const centerV = (bounds.vMin + bounds.vMax) / 2;
        const radiusU = (bounds.uMax - bounds.uMin) / 2;
        const radiusV = (bounds.vMax - bounds.vMin) / 2;
        const n = 8;
        const points2d = Array.from({ length: n }, (_, k) => {
            const angle = (2 * Math.PI * k) / n;
            return { x: centerU + radiusU * Math.cos(angle), y: centerV + radiusV * Math.sin(angle) };
        });
        const edge = kernel.interpolateUVCurveOnSurface(face, points2d, { periodic: true, tolerance: 1e-6 });
        expect(kernel.curveIsClosed(edge)).toBe(true);
        const range = kernel.curveParameters(edge);
        for (let k = 0; k <= 20; k++) {
            const param = range.first + ((range.last - range.first) * k) / 20;
            const pt = kernel.curvePointAtParam(edge, param);
            const proj = kernel.projectPointOnFace(face, pt);
            expectVec(pt, proj, 6);
        }
    });

    it("keeps the pcurve on a face that has a location, so the edge can cut a hole in it", () => {
        const cylinder = kernel.makeCylinder(5, 10);
        const moved = kernel.located(cylinder, [0, -1, 0, 5, 1, 0, 0, 6, 0, 0, 1, 7]);
        const areas = [cylinder, moved].map((solid) => {
            const face = faceOfKind(solid, "cylinder");
            const points2d = Array.from({ length: 16 }, (_, k) => {
                const angle = (-2 * Math.PI * k) / 16;
                return { x: 2 + 0.3 * Math.cos(angle), y: 5 + 0.3 * Math.sin(angle) };
            });
            const edge = kernel.interpolateUVCurveOnSurface(face, points2d, { periodic: true });
            expect(kernel.curveOnSurfaceData(edge, face).kind).toBe("bspline");
            points2d.forEach((uv, k) => {
                expectVec(kernel.curvePointAtParam(edge, k / 16), kernel.pointOnSurface(face, uv.x, uv.y));
            });
            const holed = kernel.addHolesInFace(face, [kernel.makeWire([edge])]);
            expect(kernel.isValid(holed)).toBe(true);
            return kernel.getSurfaceArea(face) - kernel.getSurfaceArea(holed);
        });
        expect(areas[0]).toBeCloseTo(5 * Math.PI * 0.3 * 0.3, 3);
        expect(areas[1]).toBeCloseTo(areas[0]!, 9);
    });

    it("rejects invalid points, parameters and tolerance before calling the kernel", () => {
        const face = kernel.makeRectangle(10, 8);
        const before = kernel.shapeCount;
        const two = [{ x: 0, y: 0 }, { x: 1, y: 1 }];
        expect(() => kernel.interpolateUVCurveOnSurface(face, [{ x: 0, y: 0 }])).toThrow(/at least 2 points/);
        expect(() => kernel.interpolateUVCurveOnSurface(face, two, { periodic: true })).toThrow(/at least 3 points/);
        expect(() => kernel.interpolateUVCurveOnSurface(face, two, { params: [0] })).toThrow(/params must have 2 values/);
        expect(() => kernel.interpolateUVCurveOnSurface(face, two, { params: [0, 0] })).toThrow(/strictly increasing/);
        expect(() => kernel.interpolateUVCurveOnSurface(face, two, { params: [1, 0.5] })).toThrow(/strictly increasing/);
        expect(() => kernel.interpolateUVCurveOnSurface(face, two, { params: [0, NaN] })).toThrow(/params must be finite/);
        expect(() => kernel.interpolateUVCurveOnSurface(face, two, { tolerance: 0 })).toThrow(/tolerance must be a positive finite number/);
        expect(() => kernel.interpolateUVCurveOnSurface(face, two, { tolerance: NaN })).toThrow(/tolerance must be a positive finite number/);
        expect(() => kernel.interpolateUVCurveOnSurface(face, [{ x: 0, y: NaN }, { x: 1, y: 1 }])).toThrow(/finite x and y/);
        expect(() => kernel.interpolateUVCurveOnSurface(face, [{ x: 0, y: 0 }, { x: Infinity, y: 1 }])).toThrow(/finite x and y/);
        expect(() => kernel.interpolateUVCurveOnSurface(
            face,
            two,
            { periodic: "yes" as unknown as boolean },
        )).toThrow(/periodic must be a boolean/);
        expect(() => kernel.interpolateUVCurveOnSurface(
            face,
            "nope" as unknown as Array<{ x: number; y: number }>,
        )).toThrow(/points2d must be an array/);
        expect(() => kernel.interpolateUVCurveOnSurface(
            face,
            two,
            { params: "nope" as unknown as number[] },
        )).toThrow(/params must be an array/);
        expect(kernel.shapeCount).toBe(before);
    });

    it("accepts dense points, and names the points that are too close", () => {
        const face = faceOfKind(kernel.makeCylinder(5, 10), "cylinder");
        const ring = (n: number) => Array.from({ length: n }, (_, k) => {
            const angle = (2 * Math.PI * k) / n;
            return { x: 2 + 0.1 * Math.cos(angle), y: 5 + 0.1 * Math.sin(angle) };
        });
        const length = kernel.getLength(kernel.interpolateUVCurveOnSurface(face, ring(64), { periodic: true }));
        expect(kernel.getLength(kernel.interpolateUVCurveOnSurface(face, ring(2000), { periodic: true }))).toBeCloseTo(length, 5);

        const before = kernel.shapeCount;
        const equal = [{ x: 0, y: 0 }, { x: 1, y: 1 }, { x: 1, y: 1 }, { x: 2, y: 0 }];
        expect(() => kernel.interpolateUVCurveOnSurface(face, equal)).toThrow(/points 1 and 2 are closer than the tolerance/);
        const repeated = [...ring(8), ring(8)[0]!];
        expect(() => kernel.interpolateUVCurveOnSurface(face, repeated, { periodic: true })).toThrow(
            /points 8 and 0 are closer than the tolerance/,
        );
        expect(kernel.shapeCount).toBe(before);
    });

    it("rejects a shape that is not a face", () => {
        const box = kernel.makeBox(1, 1, 1);
        const before = kernel.shapeCount;
        expect(() => kernel.interpolateUVCurveOnSurface(box, [{ x: 0, y: 0 }, { x: 1, y: 1 }])).toThrow(/expected face/);
        expect(kernel.shapeCount).toBe(before);
    });

    it("rejects a NaN UV component at the raw layer", () => {
        const face = kernel.makeRectangle(4, 2);
        const raw = kernel.getRawKernel();
        const mod = kernel.getRawModule();
        const uv = new mod.VectorDouble();
        uv.push_back(0);
        uv.push_back(Number.NaN);
        uv.push_back(1);
        uv.push_back(0);
        const par = new mod.VectorDouble();
        par.push_back(0);
        par.push_back(1);
        try {
            expect(() => raw.interpolateUVCurveOnSurface(face, uv, par, false, 1e-3)).toThrow(/must be finite/);
        } finally {
            uv.delete();
            par.delete();
        }
    });

    it("adds one edge handle through the raw kernel and releases back to the baseline", () => {
        const face = kernel.makeRectangle(10, 8);
        const raw = kernel.getRawKernel();
        const mod = kernel.getRawModule();
        const uv = new mod.VectorDouble();
        for (const value of [0, 0, 1, 1, 2, 0]) uv.push_back(value);
        const par = new mod.VectorDouble();
        for (const value of [0, 1, 2]) par.push_back(value);
        const before = kernel.shapeCount;
        try {
            const id = raw.interpolateUVCurveOnSurface(face, uv, par, false, 1e-3);
            expect(kernel.shapeCount).toBe(before + 1);
            raw.release(id);
            expect(kernel.shapeCount).toBe(before);
        } finally {
            uv.delete();
            par.delete();
        }
    });

    it("interpolates a periodic loop through explicit parameters and closes on the first point", () => {
        const face = kernel.makeRectangle(10, 8);
        const loop = [
            { x: -2, y: -1 },
            { x: 0, y: 2 },
            { x: 2, y: -1 },
        ];
        const params = [0, 1, 2, 3];
        const before = kernel.shapeCount;
        const edge = kernel.interpolateUVCurveOnSurface(face, loop, { periodic: true, params });
        expect(kernel.shapeCount).toBe(before + 1);
        expect(kernel.curveIsClosed(edge)).toBe(true);
        for (let i = 0; i < loop.length; i++) {
            const uv = loop[i]!;
            expectVec(kernel.curvePointAtParam(edge, params[i]!), kernel.pointOnSurface(face, uv.x, uv.y));
        }
        const last = kernel.curvePointAtParam(edge, params[params.length - 1]!);
        expectVec(last, kernel.pointOnSurface(face, loop[0]!.x, loop[0]!.y));
    });

    it("validates periodic parameters and reports kernel failures as OcctError", () => {
        const face = kernel.makeRectangle(10, 8);
        const loop = [
            { x: 0, y: 0 },
            { x: 1, y: 2 },
            { x: 2, y: 0 },
        ];
        const before = kernel.shapeCount;
        expect(() => kernel.interpolateUVCurveOnSurface(face, loop, { periodic: true, params: [0, 1, 2] }))
            .toThrow(/params must have 4 values/);
        expect(() => kernel.interpolateUVCurveOnSurface(face, loop, { periodic: true, params: [0, 1, 1, 2] }))
            .toThrow(/strictly increasing/);
        expect(kernel.shapeCount).toBe(before);

        let error: unknown;
        try {
            kernel.interpolateUVCurveOnSurface(kernel.makeBox(1, 1, 1), loop.slice(0, 2));
        } catch (e) {
            error = e;
        }
        expect(error).toBeInstanceOf(Error);
        expect((error as Error).message).toBe("interpolateUVCurveOnSurface: expected face");
        expect((error as { operation?: string }).operation).toBe("interpolateUVCurveOnSurface");
        expect((error as { code?: string }).code).toBe("KERNEL_ERROR");
    });

    it("rejects invalid raw inputs in the C++ facade without touching the arena", () => {
        const face = kernel.makeRectangle(4, 2);
        const box = kernel.makeBox(1, 1, 1);
        const raw = kernel.getRawKernel();
        const mod = kernel.getRawModule();
        const uv = new mod.VectorDouble();
        for (const value of [0, 0, 1, 1]) uv.push_back(value);
        const twoParams = new mod.VectorDouble();
        twoParams.push_back(0);
        twoParams.push_back(1);
        const oneParam = new mod.VectorDouble();
        oneParam.push_back(0);
        const twoPoints = new mod.VectorDouble();
        twoPoints.push_back(0);
        twoPoints.push_back(0);
        const oddUv = new mod.VectorDouble();
        for (const value of [0, 0, 1]) oddUv.push_back(value);
        const before = kernel.shapeCount;
        try {
            expect(() => raw.interpolateUVCurveOnSurface(face, uv, twoParams, false, 0)).toThrow(
                /tolerance must be positive/,
            );
            expect(() => raw.interpolateUVCurveOnSurface(face, uv, oneParam, false, 1e-3)).toThrow(
                /params length mismatch/,
            );
            expect(() => raw.interpolateUVCurveOnSurface(face, oddUv, twoParams, false, 1e-3)).toThrow(
                /uvFlat must be/,
            );
            expect(() => raw.interpolateUVCurveOnSurface(face, uv, twoParams, true, 1e-3)).toThrow(
                /params length mismatch/,
            );
            expect(() => raw.interpolateUVCurveOnSurface(face, twoPoints, oneParam, false, 1e-3)).toThrow(
                /uvFlat must be/,
            );
            expect(() => raw.interpolateUVCurveOnSurface(box, uv, twoParams, false, 1e-3)).toThrow(/expected face/);
            expect(kernel.shapeCount).toBe(before);
        } finally {
            uv.delete();
            twoParams.delete();
            oneParam.delete();
            twoPoints.delete();
            oddUv.delete();
        }
    });
});
