/**
 * castRays: many rays at a shape with one face intersector. Each hit is the
 * nearest crossing along its ray, names its face by position among the
 * shape's faces, and a ray that crosses nothing within its length is null.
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

/** A box of 10 × 20 × 30 with a bore of Ø 4 along z at (5, 10). */
function plate(): number {
    const box = kernel.makeBox(10, 20, 30);
    const bore = kernel.translate(kernel.makeCylinder(2, 30), 5, 10, 0);
    return kernel.cut(box, bore);
}

describe("castRays", () => {
    it("finds the nearest face along each ray and names it", () => {
        const shape = plate();
        const hits = kernel.castRays(shape, [
            { origin: { x: 5, y: 10, z: 15 }, direction: { x: 10, y: 0, z: 0 } },
            { origin: { x: -5, y: 5, z: 5 }, direction: { x: 10, y: 0, z: 0 } },
        ]);
        expect(hits).toHaveLength(2);

        // from the bore's axis to its wall, 2 away
        expect(hits[0].distance).toBeCloseTo(2, 6);
        expect(hits[0].point.x).toBeCloseTo(7, 6);
        const faces = kernel.getSubShapes(shape, "face");
        expect(kernel.surfaceType(faces[hits[0].face])).toBe("cylinder");

        // from outside to the face at x = 0, 5 away
        expect(hits[1].distance).toBeCloseTo(5, 6);
        expect(kernel.surfaceType(faces[hits[1].face])).toBe("plane");
    });

    it("finds the face that a ray starts on, at distance 0", () => {
        const box = kernel.makeBox(10, 20, 30);
        const faces = kernel.getSubShapes(box, "face");
        const starts = [
            { axis: "x", origin: { x: 0, y: 10, z: 15 }, direction: { x: 4, y: 0, z: 0 } },
            { axis: "x", origin: { x: 10, y: 10, z: 15 }, direction: { x: -4, y: 0, z: 0 } },
            { axis: "y", origin: { x: 5, y: 0, z: 15 }, direction: { x: 0, y: 4, z: 0 } },
            { axis: "y", origin: { x: 5, y: 20, z: 15 }, direction: { x: 0, y: -4, z: 0 } },
            { axis: "z", origin: { x: 5, y: 10, z: 0 }, direction: { x: 0, y: 0, z: 4 } },
            { axis: "z", origin: { x: 5, y: 10, z: 30 }, direction: { x: 0, y: 0, z: -4 } },
        ] as const;
        for (const { axis, origin, direction } of starts) {
            // one call for each ray, so that it is the first ray of its intersector
            const [hit] = kernel.castRays(box, [{ origin, direction }]);
            expect(hit, `the ray from ${JSON.stringify(origin)}`).not.toBeNull();
            expect(hit.distance).toBeCloseTo(0, 9);
            const bounds = kernel.getBoundingBox(faces[hit.face]);
            expect(bounds[`${axis}min`]).toBeCloseTo(origin[axis], 6);
            expect(bounds[`${axis}max`]).toBeCloseTo(origin[axis], 6);
        }
    });

    it("finds faces that rays start on among other rays of one call", () => {
        const hits = kernel.castRays(kernel.makeBox(10, 20, 30), [
            { origin: { x: 5, y: 10, z: 0 }, direction: { x: 0, y: 0, z: 4 } },
            { origin: { x: -5, y: 10, z: 15 }, direction: { x: 10, y: 0, z: 0 } },
            { origin: { x: 10, y: 10, z: 15 }, direction: { x: -4, y: 0, z: 0 } },
            { origin: { x: 5, y: -5, z: 15 }, direction: { x: 0, y: 10, z: 0 } },
        ]);
        expect(hits.map((h: { distance: number } | null) => h?.distance)).toEqual([
            expect.closeTo(0, 9),
            expect.closeTo(5, 9),
            expect.closeTo(0, 9),
            expect.closeTo(5, 9),
        ]);
    });

    it("is null where a ray crosses nothing within its length", () => {
        const shape = plate();
        const hits = kernel.castRays(shape, [
            { origin: { x: 5, y: 10, z: 15 }, direction: { x: 0, y: 0, z: 10 } },
            { origin: { x: -5, y: 5, z: 5 }, direction: { x: 2, y: 0, z: 0 } },
        ]);
        expect(hits).toEqual([null, null]);
    });

    it("answers an empty list with an empty list", () => {
        expect(kernel.castRays(plate(), [])).toEqual([]);
    });
});
