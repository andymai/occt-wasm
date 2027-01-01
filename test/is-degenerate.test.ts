/**
 * isDegenerate: whether an edge carries OCCT's degenerated flag (its 3D
 * curve collapses to a point, as on the poles of a sphere), and rejection of
 * every non-edge shape.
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

describe("isDegenerate", () => {
    it("flags the pole edges of a sphere as degenerated", () => {
        const sphere = kernel.makeSphere(5);
        const edges = kernel.getSubShapes(sphere, "edge");
        expect(edges.length).toBeGreaterThan(0);
        const flags = edges.map((edge) => kernel.isDegenerate(edge));
        expect(flags).toContain(true);
        // The sphere's non-pole boundary is its seam meridian, which is a real curve.
        expect(flags).toContain(false);
    });

    it("does not flag an ordinary circular edge", () => {
        const circle = kernel.makeCircleEdge({ x: 0, y: 0, z: 0 }, { x: 0, y: 0, z: 1 }, 5);
        expect(kernel.isDegenerate(circle)).toBe(false);
        const box = kernel.makeBox(1, 2, 3);
        for (const edge of kernel.getSubShapes(box, "edge")) {
            expect(kernel.isDegenerate(edge)).toBe(false);
        }
    });

    it("does not add arena handles to the call", () => {
        const box = kernel.makeBox(1, 2, 3);
        const edge = kernel.getSubShapes(box, "edge")[0]!;
        const before = kernel.shapeCount;
        kernel.isDegenerate(edge);
        expect(kernel.shapeCount).toBe(before);
    });

    it("rejects vertices, faces and solids", () => {
        const box = kernel.makeBox(1, 2, 3);
        const vertex = kernel.getSubShapes(box, "vertex")[0]!;
        const face = kernel.getSubShapes(box, "face")[0]!;
        const before = kernel.shapeCount;
        expect(() => kernel.isDegenerate(vertex)).toThrow(/expected edge/);
        expect(() => kernel.isDegenerate(face)).toThrow(/expected edge/);
        expect(() => kernel.isDegenerate(box)).toThrow(/expected edge/);
        expect(kernel.shapeCount).toBe(before);
    });

    it("flags the apex edge of a cone as degenerated", () => {
        const cone = kernel.makeCone(4, 0, 10);
        const flags = kernel.getSubShapes(cone, "edge").map((edge) => kernel.isDegenerate(edge));
        expect(flags).toContain(true);
        expect(flags).toContain(false);
    });

    it("reports its rejections as OcctError with the method as operation", () => {
        const box = kernel.makeBox(1, 2, 3);
        const face = kernel.getSubShapes(box, "face")[0]!;
        let error: unknown;
        try {
            kernel.isDegenerate(face);
        } catch (e) {
            error = e;
        }
        expect(error).toBeInstanceOf(mod.OcctError);
        const occtError = error as InstanceType<typeof mod.OcctError>;
        expect(occtError.operation).toBe("isDegenerate");
        expect(occtError.message).toBe("isDegenerate: expected edge");
    });

    it("rejects an unknown shape id as InvalidShapeId", () => {
        let error: unknown;
        try {
            kernel.isDegenerate(0xffffffff as ShapeHandle);
        } catch (e) {
            error = e;
        }
        expect(error).toBeInstanceOf(mod.OcctError);
        expect((error as InstanceType<typeof mod.OcctError>).code).toBe(mod.OcctErrorCode.InvalidShapeId);
    });

    it("agrees with the raw kernel and rejects non-edges there", () => {
        const sphere = kernel.makeSphere(5);
        const edges = kernel.getSubShapes(sphere, "edge");
        const raw = kernel.getRawKernel();
        for (const edge of edges) {
            expect(raw.isDegenerate(edge)).toBe(kernel.isDegenerate(edge));
        }
        expect(edges.some((edge) => raw.isDegenerate(edge))).toBe(true);
        expect(() => raw.isDegenerate(sphere)).toThrow(/expected edge/);
    });
});
