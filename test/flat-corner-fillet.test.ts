/**
 * Fillets of a solid that has flat edges, as the triangles of a mesh or of a
 * convex hull have, and a fuse of two solids with one floor. OCCT stopped with a
 * WASM trap, or built a wrong solid, where such an edge is next to the fillet.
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

describe("fillet of a fuse with flat edges in the floor", () => {
    const box = (x: number, y: number, w: number, d: number): number =>
        kernel.translate(kernel.makeBox(w, d, 5), x, y, 0);
    const solidOf = (compound: number): number => kernel.getSubShapes(compound, "solid")[0];
    const floorOf = (solid: number): number[] =>
        edgesOf(solid).filter((edge) => kernel.getBoundingBox(edge, false).zmax < 0.1);
    const floorAt = (solid: number, y: number): number[] =>
        floorOf(solid).filter((edge) => {
            const { ymin, ymax } = kernel.getBoundingBox(edge, false);
            return Math.abs(ymin - y) < 1e-3 && Math.abs(ymax - y) < 1e-3;
        });

    /** Each fillet call, with one radius and with a radius for each edge. */
    const fillets = (solid: number, edges: number[], radius: number): number[] => {
        const radii = edges.map(() => radius);
        const hashes = facesOf(solid).map((id) => kernel.hashCode(id, 1 << 30));
        return [
            kernel.fillet(solid, edges, radius),
            kernel.fillet(solid, edges, radii),
            ...kernel.filletBatch([{ solid, edges, radius }]),
            kernel.filletWithHistory(solid, edges, radius, hashes, 1 << 30).result,
            kernel.filletWithHistory(solid, edges, radii, hashes, 1 << 30).result,
        ];
    };
    const expectVolume = (results: number[], volume: number): void => {
        for (const result of results) {
            expect(kernel.isValid(result)).toBe(true);
            expect(kernel.getVolume(result)).toBeCloseTo(volume, 2);
        }
    };

    // An integral of the outline over the height, made without the kernel.
    it.each([
        [2.3, 1748.359], [1.725, 1785.766], [1.15, 1812.963], [0.575, 1829.565], [0.5, 1830.929],
    ])("a box and a cylinder, radius %d", (radius, volume) => {
        const cylinder = kernel.translate(kernel.makeCylinder(8, 5), 26, 18, 0);
        const solid = solidOf(kernel.fuse(box(5, 12, 20, 12), cylinder));
        expectVolume(fillets(solid, floorOf(solid), radius), volume);
    });

    // The second box goes on for 10 mm or for 1 mm. A piece of 1 mm is shorter than most radii.
    it.each([
        [2.3, 26], [1.15, 26], [0.5, 26], [2.3, 17], [1.15, 17], [0.5, 17],
    ])("two boxes in line, radius %d, length %d", (r, length) => {
        const solid = solidOf(kernel.fuse(box(5, 12, 16, 12), box(15, 12, length - 10, 12)));
        const corners = 4 * (5 / 3 - Math.PI / 2) * r ** 3;
        const volume = length * 60 - 2 * (length + 12) * (1 - Math.PI / 4) * r ** 2 + corners;
        expectVolume(fillets(solid, floorOf(solid), r), volume);
    });

    it.each([0.5, 1, 1.5, 3])("a flat edge 1 mm from the edge, radius %d", (r) => {
        const solid = solidOf(kernel.fuse(box(0, 0, 10, 10), box(0, 10, 10, 1)));
        expectVolume(fillets(solid, floorAt(solid, 11), r), 550 - 10 * (1 - Math.PI / 4) * r ** 2);
    });

    it("a cylinder with its seam next to the corner", () => {
        const cylinder = kernel.translate(kernel.makeCylinder(2.4, 5), 6, -0.2, 0);
        const solid = solidOf(kernel.fuse(box(0, 0, 9, 5), cylinder));
        const merged = kernel.unifySameDomain(solid);
        const rounded = kernel.fillet(merged, floorOf(merged), 1);
        expectVolume(fillets(solid, floorOf(solid), 1), kernel.getVolume(rounded));
    });

    it.each([[0.5, 1], [3, 0]])("keeps each flat edge out of reach, radius %d", (radius, nearOnes) => {
        const fused = kernel.fuse(kernel.fuse(box(0, 0, 10, 10), box(0, 10, 10, 10)), box(0, 20, 10, 1));
        const result = kernel.fillet(solidOf(fused), floorAt(solidOf(fused), 21), radius);
        expect(floorAt(result, 20).length).toBe(nearOnes);
        expect(floorAt(result, 10).length).toBe(1);
    });

    it("says when each edge is flat", () => {
        const solid = solidOf(kernel.fuse(box(0, 0, 10, 10), box(0, 10, 10, 1)));
        const flat = floorAt(solid, 10);
        expect(() => kernel.fillet(solid, flat, 1)).toThrow(/nothing to round/);
        expect(() => kernel.filletBatch([{ solid, edges: flat, radius: 1 }])).toThrow(/solid 0: nothing to round/);
    });
});
