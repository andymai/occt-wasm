/**
 * Fillets of a solid that has flat edges, as the triangles of a mesh or of a
 * convex hull have. OCCT stopped with a WASM trap, or built an invalid solid,
 * where a flat edge ends at a corner of the fillet.
 */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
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
        locateFile: (p: string) => (p.endsWith(".wasm") ? wasmPath : p),
    });
    const mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    kernel = new (mod.OcctKernel as any)(Module);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

type Point = { x: number; y: number; z: number };

const HEIGHT = 19;
const face = (points: Point[]): number =>
    kernel.makeFace(kernel.makeWire(points.map((p, i) => kernel.makeLineEdge(p, points[(i + 1) % points.length]))));
const edgesOf = (solid: number): number[] => kernel.getSubShapes(solid, "edge");
const facesOf = (solid: number): number[] => kernel.getSubShapes(solid, "face");

/** A prism with `sides` sides, from whole faces and the same one from triangles. */
function prisms(sides: number): { whole: number; triangles: number } {
    const at = (i: number, z: number): Point => {
        const angle = (2 * Math.PI * i) / sides;
        return { x: 5 * Math.cos(angle), y: 5 * Math.sin(angle), z };
    };
    const triangles: Point[][] = [];
    for (let i = 1; i < sides - 1; i++) {
        triangles.push([at(0, 0), at(i + 1, 0), at(i, 0)], [at(0, HEIGHT), at(i, HEIGHT), at(i + 1, HEIGHT)]);
    }
    for (let i = 0; i < sides; i++) {
        triangles.push([at(i, 0), at(i + 1, 0), at(i, HEIGHT)], [at(i + 1, 0), at(i + 1, HEIGHT), at(i, HEIGHT)]);
    }
    const base = face(Array.from({ length: sides }, (_, i) => at(i, 0)));
    return {
        whole: kernel.extrude(base, 0, 0, HEIGHT),
        triangles: kernel.sewAndSolidify(triangles.map(face)),
    };
}

describe("fillet of a prism made of triangles", () => {
    it.each([3, 6, 8, 12])("%d sides, all edges", (sides) => {
        const { whole, triangles: atOrigin } = prisms(sides);
        const triangles = kernel.translate(atOrigin, 3, -2, 7);
        const before = kernel.toBREP(triangles);
        const radius = 0.5;
        const wanted = kernel.getVolume(kernel.fillet(whole, edgesOf(whole), radius));
        const edges = edgesOf(triangles);
        const radii = edges.map(() => radius);
        const hashes = facesOf(triangles).map((id) => kernel.hashCode(id, 1 << 30));
        const evolution = kernel.filletWithHistory(triangles, edges, radius, hashes, 1 << 30);
        const results = [
            kernel.fillet(triangles, edges, radius),
            kernel.fillet(triangles, edges, radii),
            ...kernel.filletBatch([{ solid: triangles, edges, radius }]),
            evolution.result,
            kernel.filletWithHistory(triangles, edges, radii, hashes, 1 << 30).result,
        ];
        for (const result of results) {
            expect(kernel.isValid(result)).toBe(true);
            expect(kernel.getVolume(result)).toBeCloseTo(wanted, 3);
        }
        expect(kernel.toBREP(triangles)).toBe(before);

        // The history names a result face for each triangle.
        const { modifiedIndexed: records, deletedIndexed } = evolution;
        const kept = new Set<number>();
        for (let i = 0; i < records.length; i += 3 + 2 * records[i + 2]) kept.add(records[i + 1]);
        expect(kept.size).toBe(hashes.length);
        expect(deletedIndexed).toEqual([]);
    });

    it("keeps a flat edge that ends at no corner", () => {
        const pair = kernel.fuse(kernel.makeBox(10, 10, 10), kernel.translate(kernel.makeBox(10, 10, 10), 10, 0, 0));
        const [boxes] = kernel.getSubShapes(pair, "solid");
        expect(facesOf(boxes).length).toBe(10);
        const top = edgesOf(boxes).filter((edge) => {
            const { ymin, ymax, zmin } = kernel.getBoundingBox(edge);
            return ymax < 0.1 && zmin > 9.9 && ymin > -0.1;
        });
        const rounded = kernel.fillet(boxes, top, 1);
        expect(kernel.isValid(rounded)).toBe(true);
        expect(facesOf(rounded).length).toBe(12);
    });
});
