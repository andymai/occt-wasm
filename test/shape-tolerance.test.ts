/**
 * shapeTolerance: the tolerance stored on a single vertex, edge or face,
 * rejected for every other shape type.
 */
import { describe, it, expect, beforeAll, afterAll, afterEach } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import type { OcctKernel, ShapeHandle } from "../ts/src/index.js";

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

describe("shapeTolerance", () => {
    it("reads a finite tolerance of 1e-7 or more from every vertex, edge and face of a box", () => {
        const box = kernel.makeBox(10, 20, 30);
        for (const type of ["vertex", "edge", "face"] as const) {
            const shapes = kernel.getSubShapes(box, type);
            expect(shapes.length).toBeGreaterThan(0);
            for (const shape of shapes) {
                const tolerance = kernel.shapeTolerance(shape);
                expect(Number.isFinite(tolerance)).toBe(true);
                expect(tolerance).toBeGreaterThanOrEqual(1e-7);
                expect(tolerance).toBeLessThanOrEqual(1e-3);
            }
        }
    });

    it("reads the tolerances of curved shapes too", () => {
        const shapes = [kernel.makeCylinder(5, 10), kernel.makeSphere(3), kernel.makeTorus(5, 1)];
        for (const shape of shapes) {
            for (const type of ["vertex", "edge", "face"] as const) {
                for (const sub of kernel.getSubShapes(shape, type)) {
                    const tolerance = kernel.shapeTolerance(sub);
                    expect(Number.isFinite(tolerance)).toBe(true);
                    expect(tolerance).toBeGreaterThanOrEqual(1e-7);
                    expect(tolerance).toBeLessThanOrEqual(1e-3);
                }
            }
        }
    });

    it("reads a raised tolerance, and never less than 1e-7", () => {
        const sheet = kernel.makeRectangle(10, 10);
        const sewn = kernel.sew([sheet, kernel.translate(kernel.makeRectangle(10, 10), 10.0005, 0, 0)], 1e-2);
        const raised = kernel.getSubShapes(sewn, "edge").map((edge) => kernel.shapeTolerance(edge));
        expect(Math.max(...raised)).toBeGreaterThan(1e-4);

        // The faces of a fillet store a tolerance of 0.
        const box = kernel.makeBox(10, 20, 30);
        const filleted = kernel.fillet(box, kernel.getSubShapes(box, "edge"), 2);
        for (const face of kernel.getSubShapes(filleted, "face")) expect(kernel.shapeTolerance(face)).toBe(1e-7);
    });

    it("does not add arena handles to the call", () => {
        const box = kernel.makeBox(10, 20, 30);
        const face = kernel.getSubShapes(box, "face")[0]!;
        const before = kernel.shapeCount;
        kernel.shapeTolerance(face);
        expect(kernel.shapeCount).toBe(before);
    });

    it("rejects wire, shell, solid and compound shapes", () => {
        const box = kernel.makeBox(10, 20, 30);
        const wire = kernel.getSubShapes(box, "wire")[0]!;
        const shell = kernel.getSubShapes(box, "shell")[0]!;
        const compound = kernel.makeCompound([box]);
        const before = kernel.shapeCount;
        for (const shape of [wire, shell, box, compound]) {
            expect(() => kernel.shapeTolerance(shape)).toThrow(/expected vertex, edge or face/);
        }
        expect(kernel.shapeCount).toBe(before);
    });

    it("reports its rejections as OcctError with the method as operation", () => {
        const box = kernel.makeBox(1, 2, 3);
        let error: unknown;
        try {
            kernel.shapeTolerance(box);
        } catch (e) {
            error = e;
        }
        expect(error).toBeInstanceOf(mod.OcctError);
        const occtError = error as InstanceType<typeof mod.OcctError>;
        expect(occtError.operation).toBe("shapeTolerance");
        expect(occtError.message).toBe("shapeTolerance: expected vertex, edge or face");
    });

    it("rejects an unknown shape id as InvalidShapeId", () => {
        let error: unknown;
        try {
            kernel.shapeTolerance(0xffffffff as ShapeHandle);
        } catch (e) {
            error = e;
        }
        expect(error).toBeInstanceOf(mod.OcctError);
        expect((error as InstanceType<typeof mod.OcctError>).code).toBe(mod.OcctErrorCode.InvalidShapeId);
    });

    it("agrees with the raw kernel and rejects non-supporting types there", () => {
        const box = kernel.makeBox(1, 2, 3);
        const face = kernel.getSubShapes(box, "face")[0]!;
        const edge = kernel.getSubShapes(box, "edge")[0]!;
        const vertex = kernel.getSubShapes(box, "vertex")[0]!;
        const raw = kernel.getRawKernel();
        for (const shape of [vertex, edge, face]) {
            expect(raw.shapeTolerance(shape)).toBe(kernel.shapeTolerance(shape));
        }
        expect(() => raw.shapeTolerance(box)).toThrow(/expected vertex, edge or face/);
    });
});
