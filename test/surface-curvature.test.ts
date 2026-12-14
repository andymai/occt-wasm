/**
 * surfaceCurvature on surfaces whose curvature is known. The signs follow the
 * surface normal, which points away from the axis or the centre, so a convex
 * direction has a negative curvature.
 */
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, it, expect, beforeAll, afterAll, afterEach } from "vitest";
import { OcctError, OcctKernel, type OcctModuleFactory, type ShapeHandle } from "../ts/src/index.ts";

const __dirname = dirname(fileURLToPath(import.meta.url));

let kernel: OcctKernel;

beforeAll(async () => {
    const createModule = ((await import(resolve(__dirname, "../dist/occt-wasm.js"))) as { default: OcctModuleFactory }).default;
    kernel = await OcctKernel.init({ createModule, wasm: resolve(__dirname, "../dist/occt-wasm.wasm") });
}, 30_000);

afterEach(() => kernel.releaseAll());

afterAll(() => kernel?.[Symbol.dispose]());

function faceOfType(shape: ShapeHandle, type: string): ShapeHandle {
    const face = kernel.getSubShapes(shape, "face").find((f) => kernel.surfaceType(f) === type);
    expect(face).toBeDefined();
    return face as ShapeHandle;
}

describe("surfaceCurvature", () => {
    it("gives each field its own value on a torus", () => {
        // On the outer equator (u = 0, v = 0) of a torus with radii 10 and 2,
        // the tube bends by 1/2 and the ring by 1/(10 + 2).
        const face = faceOfType(kernel.makeTorus(10, 2), "torus");
        const curvature = kernel.surfaceCurvature(face, 0, 0);
        expect(curvature.min).toBeCloseTo(-1 / 2, 9);
        expect(curvature.max).toBeCloseTo(-1 / 12, 9);
        expect(curvature.gaussian).toBeCloseTo(1 / 24, 9);
        expect(curvature.mean).toBeCloseTo(-7 / 24, 9);
    });

    it("bends a cylinder only around its axis", () => {
        const face = faceOfType(kernel.makeCylinder(2, 10), "cylinder");
        const { uMin, uMax, vMin, vMax } = kernel.uvBounds(face);
        const curvature = kernel.surfaceCurvature(face, (uMin + uMax) / 2, (vMin + vMax) / 2);
        expect(curvature.min).toBeCloseTo(-1 / 2, 9);
        expect(curvature.max).toBeCloseTo(0, 9);
        expect(curvature.gaussian).toBeCloseTo(0, 9);
        expect(curvature.mean).toBeCloseTo(-1 / 4, 9);
    });

    it("bends a sphere the same in every direction", () => {
        const face = faceOfType(kernel.makeSphere(3), "sphere");
        const curvature = kernel.surfaceCurvature(face, 1, 0.5);
        expect(curvature.min).toBeCloseTo(-1 / 3, 9);
        expect(curvature.max).toBeCloseTo(-1 / 3, 9);
        expect(curvature.gaussian).toBeCloseTo(1 / 9, 9);
        expect(curvature.mean).toBeCloseTo(-1 / 3, 9);
    });

    it("throws at a sphere's pole, where the surface has no normal", () => {
        const face = faceOfType(kernel.makeSphere(3), "sphere");
        expect(() => kernel.surfaceCurvature(face, 0, Math.PI / 2)).toThrow(OcctError);
    });
});
