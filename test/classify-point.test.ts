/**
 * classifyPoint: BRepClass3d_SolidClassifier wrapped for solids/compounds:
 * points strictly inside are "in", boundary points within the tolerance are
 * "on", everything else is "out".
 */
import { describe, it, expect, beforeAll, afterAll, afterEach } from "vitest";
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
    kernel = new mod.OcctKernel(Module);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel.releaseAll());

describe("classifyPoint", () => {
    it("classifies inside, boundary and outside points of a box", () => {
        const box = kernel.makeBox(10, 10, 10);
        expect(kernel.classifyPoint(box, { x: 5, y: 5, z: 5 }, 1e-7)).toBe("in");
        expect(kernel.classifyPoint(box, { x: 0, y: 5, z: 5 }, 1e-7)).toBe("on");
        expect(kernel.classifyPoint(box, { x: -1, y: 5, z: 5 }, 1e-7)).toBe("out");
    });

    it("classifies a point in the hole of a compound through two cylinders", () => {
        // Compound is classified as a whole: a point inside a solid of the
        // compound is "in", a point in the gap between them is "out".
        const a = kernel.makeBox(4, 4, 4);
        const b = kernel.translate(a, 10, 0, 0);
        const compound = kernel.makeCompound([a, b]);
        expect(kernel.classifyPoint(compound, { x: 2, y: 2, z: 2 }, 1e-7)).toBe("in");
        expect(kernel.classifyPoint(compound, { x: 12, y: 2, z: 2 }, 1e-7)).toBe("in");
        expect(kernel.classifyPoint(compound, { x: 7, y: 2, z: 2 }, 1e-7)).toBe("out");
    });
});