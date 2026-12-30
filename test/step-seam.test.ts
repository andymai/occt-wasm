/**
 * A STEP round trip keeps the faces that a cut left on a closed surface. The
 * reader could exchange the two sides of the seam of such a face, and then take
 * the face for the part that was cut away.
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
        locateFile: (path: string) => (path.endsWith(".wasm") ? wasmPath : path),
    });
    const mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    kernel = new (mod.OcctKernel as any)(Module);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const twice = (solid: number, dx: number, dy: number, dz: number) =>
    kernel.fuse(solid, kernel.translate(solid, dx, dy, dz));

const solids: Record<string, () => number> = {
    "an ellipsoid and a box": () => kernel.fuse(kernel.makeEllipsoid(4, 11, 10), kernel.makeBox(20, 4, 4)),
    "two ellipsoids": () => twice(kernel.makeEllipsoid(4, 11, 10), 5, 0, 0),
    "two spheres": () => twice(kernel.makeSphere(5), -4, 1, 2),
    // The repair of the seam alone makes one of these faces cover its sphere twice.
    "two spheres in line with x": () => twice(kernel.makeSphere(5), 5, 0, 0),
};

describe("a trimmed closed face in a STEP file", () => {
    for (const [name, make] of Object.entries(solids)) {
        it(`keeps the volume of ${name}`, () => {
            const solid = make();
            const volume = kernel.getVolume(solid);
            const step = kernel.exportStep(solid);

            const imported = kernel.importStep(step);
            expect(kernel.isValid(imported)).toBe(true);
            expect(kernel.getVolume(imported)).toBeCloseTo(volume, 1);

            const drawing = kernel.createXCAFDocument();
            drawing.addShape(solid, { name: "part", color: [1, 0, 0] });
            const doc = kernel.importXCAFFromSTEP(drawing.exportSTEP());
            const labels = doc.getRoots().map((label: number) => doc.getLabelInfo(label));
            expect(labels).toMatchObject([{ name: "part", hasColor: true }]);
            expect(kernel.getVolume(labels[0].shapeHandle)).toBeCloseTo(volume, 1);
            doc.close();
            drawing.close();
        });
    }
});
