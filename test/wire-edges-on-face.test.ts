/**
 * wireEdgesOnFace: the edges of a wire in the boundary traversal order a face
 * sees, one handle per edge use, oriented along the input wire.
 */
import { describe, it, expect, beforeAll, afterAll, afterEach } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import type { OcctKernel, ShapeHandle, ShapeOrientation, Vec3 } from "../ts/src/index.js";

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

function faceOfKind(shape: ShapeHandle, kind: string): ShapeHandle {
    const face = kernel.getSubShapes(shape, "face").find((f) => kernel.surfaceType(f) === kind);
    if (face === undefined) throw new Error(`no ${kind} face`);
    return face;
}

function flip(orientation: ShapeOrientation): ShapeOrientation {
    if (orientation === "forward") return "reversed";
    if (orientation === "reversed") return "forward";
    return orientation;
}

describe("wireEdgesOnFace", () => {
    it("returns the four edge uses of a box face in one pass", () => {
        const box = kernel.makeBox(10, 20, 30);
        const face = kernel.getSubShapes(box, "face")[0]!;
        const wire = kernel.getSubShapes(face, "wire")[0]!;
        const unique = kernel.getSubShapes(wire, "edge");
        const before = kernel.shapeCount;
        const edges = kernel.wireEdgesOnFace(wire, face);
        expect(edges.length).toBe(4);
        expect(unique.length).toBe(4);
        expect(kernel.shapeCount).toBe(before + 4);
        for (let i = 0; i < edges.length; i++) {
            const edge = edges[i]!;
            expect(unique.some((candidate) => kernel.isSame(edge, candidate))).toBe(true);
            for (let j = i + 1; j < edges.length; j++) {
                expect(kernel.isSame(edge, edges[j]!)).toBe(false);
            }
        }
        for (const edge of edges) kernel.release(edge);
        expect(kernel.shapeCount).toBe(before);
    });

    it("reports the seam edge of a cylinder twice, once in each direction", () => {
        const cylinder = kernel.makeCylinder(5, 10);
        const face = faceOfKind(cylinder, "cylinder");
        const wire = kernel.getSubShapes(face, "wire")[0]!;
        const unique = kernel.getSubShapes(wire, "edge");
        const edges = kernel.wireEdgesOnFace(wire, face);
        expect(unique.length).toBe(3);
        expect(edges.length).toBe(unique.length + 1);

        let seams = 0;
        for (let i = 0; i < edges.length; i++) {
            for (let j = i + 1; j < edges.length; j++) {
                if (kernel.isSame(edges[i]!, edges[j]!)) {
                    seams++;
                    const first = kernel.shapeOrientation(edges[i]!);
                    const second = kernel.shapeOrientation(edges[j]!);
                    expect([first, second].sort()).toEqual(["forward", "reversed"]);
                }
            }
        }
        expect(seams).toBe(1);
        for (const edge of edges) {
            expect(unique.some((candidate) => kernel.isSame(edge, candidate))).toBe(true);
        }
    });

    it("composes the input wire's orientation and ignores the face's", () => {
        const box = kernel.makeBox(10, 20, 30);
        const face = kernel.getSubShapes(box, "face")[0]!;
        const reversedFace = kernel.reverseShape(face);
        const wire = kernel.getSubShapes(face, "wire")[0]!;

        const withFaceEdges = kernel.wireEdgesOnFace(wire, face);
        const withFace = withFaceEdges.map((edge) => kernel.shapeOrientation(edge));
        const withReversedFace = kernel
            .wireEdgesOnFace(wire, reversedFace)
            .map((edge) => kernel.shapeOrientation(edge));
        // GOTCHA: BRepTools_WireExplorer assigns myReverse from the face orientation
        // but never reads it, and Current() returns the edge with only the wire's
        // orientation composed in. Passing the reversed face therefore yields the
        // same orientations in the same order.
        expect(withReversedFace).toEqual(withFace);

        const reversedWire = kernel.reverseShape(wire);
        const withReversedWireEdges = kernel.wireEdgesOnFace(reversedWire, face);
        expect(withReversedWireEdges.length).toBe(withFaceEdges.length);
        // Reversing the wire reverses the traversal cycle and can move the start
        // edge, so compare orientation per edge rather than by position.
        for (const edge of withFaceEdges) {
            const match = withReversedWireEdges.find((candidate) => kernel.isSame(edge, candidate));
            expect(match).toBeDefined();
            expect(kernel.shapeOrientation(match!)).toBe(flip(kernel.shapeOrientation(edge)));
        }
    });

    it("carries the face's orientation once it is composed into the wire handle", () => {
        const box = kernel.makeBox(10, 20, 30);
        const face = kernel.getSubShapes(box, "face")[0]!;
        const reversedFace = kernel.reverseShape(face);
        const forwardWire = kernel.getSubShapes(face, "wire")[0]!;
        const reversedWire = kernel.getSubShapes(reversedFace, "wire")[0]!;
        const forwardEdges = kernel.wireEdgesOnFace(forwardWire, face);
        const reversedEdges = kernel.wireEdgesOnFace(reversedWire, reversedFace);
        expect(reversedEdges.length).toBe(forwardEdges.length);
        // Reversing the wire reverses the traversal cycle and can move the start
        // edge, so compare orientation per edge rather than by position.
        for (const edge of forwardEdges) {
            const match = reversedEdges.find((candidate) => kernel.isSame(edge, candidate));
            expect(match).toBeDefined();
            expect(kernel.shapeOrientation(match!)).toBe(flip(kernel.shapeOrientation(edge)));
        }
    });

    it("starts each edge where the last one ends, unlike the order the wire stores", () => {
        const ends = (edge: ShapeHandle): [Vec3, Vec3] => {
            const { first, last } = kernel.curveParameters(edge);
            const points: [Vec3, Vec3] = [kernel.curvePointAtParam(edge, first), kernel.curvePointAtParam(edge, last)];
            return kernel.shapeOrientation(edge) === "reversed" ? [points[1], points[0]] : points;
        };
        const gaps = (edges: ShapeHandle[]): number => {
            const spans = edges.map(ends);
            return spans.filter(([, end], i) => {
                const [start] = spans[(i + 1) % spans.length]!;
                return Math.hypot(end.x - start.x, end.y - start.y, end.z - start.z) > 1e-6;
            }).length;
        };
        const box = kernel.makeBox(10, 20, 30);
        const solids = [box, kernel.fillet(box, kernel.getSubShapes(box, "edge"), 2)];
        let storedGaps = 0;
        for (const solid of solids) {
            for (const face of kernel.getSubShapes(solid, "face")) {
                if (kernel.surfaceType(face) === "sphere") continue;
                const wire = kernel.outerWire(face);
                expect(gaps(kernel.wireEdgesOnFace(wire, face))).toBe(0);
                storedGaps += gaps(kernel.iterShapes(wire));
            }
        }
        expect(storedGaps).toBeGreaterThan(0);
    });

    it("rejects a wire that the face does not bound, instead of a partial list", () => {
        const side = (radius: number) => faceOfKind(kernel.makeCylinder(radius, 10), "cylinder");
        const wire = kernel.outerWire(side(5));
        const other = side(3);
        const before = kernel.shapeCount;
        expect(() => kernel.wireEdgesOnFace(wire, other)).toThrow(/do not form one chain on the face/);
        expect(kernel.shapeCount).toBe(before);
    });

    it("rejects a shape that is not a wire or a face", () => {
        const box = kernel.makeBox(1, 1, 1);
        const face = kernel.getSubShapes(box, "face")[0]!;
        const wire = kernel.getSubShapes(face, "wire")[0]!;
        const edge = kernel.getSubShapes(box, "edge")[0]!;
        const vertex = kernel.getSubShapes(box, "vertex")[0]!;
        const before = kernel.shapeCount;
        expect(() => kernel.wireEdgesOnFace(vertex, face)).toThrow(/wireId is not a wire/);
        expect(() => kernel.wireEdgesOnFace(edge, face)).toThrow(/wireId is not a wire/);
        expect(() => kernel.wireEdgesOnFace(wire, edge)).toThrow(/faceId is not a face/);
        expect(() => kernel.wireEdgesOnFace(wire, box)).toThrow(/faceId is not a face/);
        expect(kernel.shapeCount).toBe(before);
    });

    it("reports failures as OcctError with the method as operation", () => {
        const box = kernel.makeBox(1, 1, 1);
        const face = kernel.getSubShapes(box, "face")[0]!;
        const edge = kernel.getSubShapes(box, "edge")[0]!;
        let error: unknown;
        try {
            kernel.wireEdgesOnFace(edge, face);
        } catch (e) {
            error = e;
        }
        expect(error).toBeInstanceOf(mod.OcctError);
        const occtError = error as InstanceType<typeof mod.OcctError>;
        expect(occtError.operation).toBe("wireEdgesOnFace");
        expect(occtError.message).toBe("wireEdgesOnFace: wireId is not a wire");
    });

    it("adds one handle per edge use through the raw kernel and releases back to the baseline", () => {
        const box = kernel.makeBox(10, 20, 30);
        const face = kernel.getSubShapes(box, "face")[0]!;
        const wire = kernel.getSubShapes(face, "wire")[0]!;
        const raw = kernel.getRawKernel();
        const before = kernel.shapeCount;
        const ids = raw.wireEdgesOnFace(wire, face);
        try {
            expect(ids.size()).toBe(4);
            expect(kernel.shapeCount).toBe(before + 4);
            for (let i = 0; i < ids.size(); i++) {
                const id = ids.get(i) as ShapeHandle;
                expect(kernel.getShapeType(id)).toBe("edge");
                raw.release(id);
            }
        } finally {
            ids.delete();
        }
        expect(kernel.shapeCount).toBe(before);
    });
});
