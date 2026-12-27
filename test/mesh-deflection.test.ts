/**
 * A shape keeps the mesh of its last tessellation. Each method that needs a
 * mesh must make a new one when that mesh is coarser than its deflections, and
 * must refuse a deflection that is not finite.
 */
import { describe, it, expect, beforeAll, afterAll, afterEach } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { OcctKernel, type OcctModuleFactory, type ShapeHandle } from "../ts/src/index.ts";

const __dirname = dirname(fileURLToPath(import.meta.url));

let kernel: OcctKernel;

beforeAll(async () => {
    const { default: createModule } = (await import(resolve(__dirname, "../dist/occt-wasm.js"))) as {
        default: OcctModuleFactory;
    };
    kernel = await OcctKernel.init({
        createModule,
        wasm: resolve(__dirname, "../dist/occt-wasm.wasm"),
    });
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const LINEAR = 1;
const cylinder = (): ShapeHandle => kernel.makeCylinder(10, 20);

const triangles = (shape: ShapeHandle, angularDeflection: number): number =>
    kernel.tessellate(shape, { linearDeflection: LINEAR, angularDeflection }).indices.length / 3;

const batchTriangles = (shapes: ShapeHandle[], angularDeflection: number): number =>
    kernel.meshBatch(shapes, { linearDeflection: LINEAR, angularDeflection }).indices.length / 3;

const stlTriangles = (shape: ShapeHandle): number => {
    const stl = kernel.exportStl(shape, LINEAR);
    return new DataView(stl.buffer, stl.byteOffset).getUint32(80, true);
};

function glbTriangles(shape: ShapeHandle, angularDeflection: number): number {
    const doc = kernel.createXCAFDocument();
    try {
        doc.addShape(shape);
        const glb = doc.exportGLTF({ linearDeflection: LINEAR, angularDeflection });
        const view = new DataView(glb.buffer, glb.byteOffset);
        const json = JSON.parse(
            new TextDecoder().decode(glb.subarray(20, 20 + view.getUint32(12, true))),
        ) as { meshes: { primitives: { indices: number }[] }[]; accessors: { count: number }[] };
        const indices = json.meshes.flatMap((mesh) => mesh.primitives.map((part) => part.indices));
        return indices.reduce((sum, at) => sum + json.accessors[at]!.count, 0) / 3;
    } finally {
        doc.close();
    }
}

describe("a stored mesh with a coarser angle", () => {
    it("is made again by tessellate", () => {
        const shape = cylinder();
        const coarse = triangles(shape, 0.5);
        const fine = triangles(shape, 0.05);
        expect(fine).toBeGreaterThan(coarse);
        expect(fine).toBe(triangles(cylinder(), 0.05));
    });

    it("is made again by meshBatch, also for a face that two of its shapes share", () => {
        const shape = cylinder();
        const placed = kernel.located(shape, [1, 0, 0, 50, 0, 1, 0, 0, 0, 0, 1, 0]);
        triangles(shape, 0.5);
        expect(batchTriangles([shape, placed], 0.05)).toBe(2 * triangles(cylinder(), 0.05));
    });

    it("is made again by exportStl", () => {
        const shape = cylinder();
        triangles(shape, 1.5);
        expect(stlTriangles(shape)).toBe(stlTriangles(cylinder()));
    });

    it("is made again by exportGLTF", () => {
        const shape = cylinder();
        triangles(shape, 0.5);
        expect(glbTriangles(shape, 0.05)).toBe(glbTriangles(cylinder(), 0.05));
    });

    it("is made again when a face that the shape shares already has the finer one", () => {
        const shape = cylinder();
        const lower = kernel.cut(shape, kernel.translate(kernel.makeBox(40, 40, 40), -20, -20, 10));
        triangles(shape, 0.05);
        triangles(lower, 0.5);
        expect(triangles(lower, 0.05)).toBe(triangles(kernel.copy(lower), 0.05));
    });
});

describe("a stored mesh that stays", () => {
    it("answers a request for a coarser angle", () => {
        const shape = cylinder();
        const fine = triangles(shape, 0.05);
        expect(triangles(shape, 0.5)).toBe(fine);
    });

    it("comes from a BREP file, which does not tell its angle", () => {
        const shape = cylinder();
        const coarse = triangles(shape, 0.5);
        expect(triangles(kernel.fromBREP(kernel.toBREP(shape)), 0.05)).toBe(coarse);
        expect(triangles(kernel.fromBREPBinary(kernel.toBREPBinary(shape)), 0.05)).toBe(coarse);
    });

    it("is not lost to a call with a deflection that is refused", () => {
        const shape = cylinder();
        triangles(shape, 0.5);
        expect(() => triangles(shape, 0)).toThrow(/deflections/);
        expect(kernel.hasTriangulation(shape)).toBe(true);
    });
});

// On a curved shape a NaN linear deflection can keep BRepMesh running forever, so a box stands in.
describe("a deflection that is not finite, or not above zero", () => {
    const box = (): ShapeHandle => kernel.makeBox(1, 2, 3);
    const refusal = /the deflections must be finite/;

    it.each([NaN, Infinity, 0, -1])("%d is refused", (deflection) => {
        const linear = { linearDeflection: deflection };
        const angular = { angularDeflection: deflection };
        for (const options of [linear, angular, { ...linear, relative: true }]) {
            expect(() => kernel.tessellate(box(), options)).toThrow(refusal);
            expect(() => kernel.meshBatch([], options)).toThrow(refusal);
        }
        expect(() => kernel.meshBatch([box()], linear)).toThrow(refusal);
        expect(() => kernel.exportStl(box(), deflection)).toThrow(refusal);
        const doc = kernel.createXCAFDocument();
        expect(() => doc.exportGLTF(linear)).toThrow(refusal);
        doc.addShape(box());
        expect(() => doc.exportGLTF(linear)).toThrow(refusal);
        doc.close();
    });
});
