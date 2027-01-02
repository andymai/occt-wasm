/**
 * A fillet wider than the corner radius closes each corner with a patch that
 * collapses to a point at one end. OCCT looks for a change of direction along
 * the borders of the patch, and at the collapsed end the sign that it reads is
 * rounding noise. Equal corners then got patches of two different shapes (#730).
 */
/* eslint-disable @typescript-eslint/no-explicit-any */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve } from "node:path";

let kernel: any;

beforeAll(async () => {
    const dist = resolve(import.meta.dirname, "../dist");
    const createModule = (await import(resolve(dist, "occt-wasm.js"))).default;
    const Module = await createModule({
        locateFile: (p: string) => (p.endsWith(".wasm") ? resolve(dist, "occt-wasm.wasm") : p),
    });
    const mod = await import(resolve(import.meta.dirname, "../ts/src/index.ts"));
    kernel = new (mod.OcctKernel as any)(Module);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

interface Prism {
    width: number;
    depth: number;
    corner: number;
    fillet: number;
    /** Which of the eight sides of the outline is made first. */
    first?: number;
    offset?: [number, number];
}

const HEIGHT = 12;

function filletFloor({ width, depth, corner, fillet, first = 0, offset = [0, 0] }: Prism) {
    const [x, y] = [width / 2, depth / 2];
    const at = (px: number, py: number) => ({ x: px + offset[0], y: py + offset[1], z: 0 });
    const ring = [
        [-x + corner, -y], [x - corner, -y], [x, -y + corner], [x, y - corner],
        [x - corner, y], [-x + corner, y], [-x, y - corner], [-x, -y + corner],
    ] as const;
    const bulge = corner * (1 - Math.SQRT1_2);
    const middles = [
        [x - bulge, -y + bulge], [x - bulge, y - bulge],
        [-x + bulge, y - bulge], [-x + bulge, -y + bulge],
    ] as const;
    const sides = ring.map((_, n) => {
        const i = (n + first) % 8;
        const [from, to] = [at(...ring[i]!), at(...ring[(i + 1) % 8]!)];
        return i % 2 === 0
            ? kernel.makeLineEdge(from, to)
            : kernel.makeArcEdge(from, at(...middles[(i - 1) / 2]!), to);
    });
    const prism = kernel.extrude(kernel.makeFace(kernel.makeWire(sides)), 0, 0, HEIGHT);
    const floor = kernel.getSubShapes(prism, "edge").filter((e: number) => kernel.getBoundingBox(e).zmax < 1e-4);
    expect(floor).toHaveLength(8);
    const solid = kernel.fillet(prism, floor, fillet);
    const patches = kernel
        .getSubShapes(solid, "face")
        .filter((face: number) => /spline/i.test(kernel.surfaceType(face)))
        .map((face: number) => kernel.getSurfaceArea(face));
    return { solid, patches };
}

function expectEvenPatches(patches: number[]) {
    expect(patches).toHaveLength(4);
    expect(Math.max(...patches) - Math.min(...patches)).toBeLessThan(1e-3);
}

describe("fillet with a radius larger than the corner radius", () => {
    it.each([0, 1, 2, 3, 4, 5, 6, 7])("gives four equal corner patches when side %i is first", (first) => {
        const { solid, patches } = filletFloor({ width: 30, depth: 40, corner: 2, fillet: 5, first });
        expectEvenPatches(patches);
        expect(patches[0]).toBeCloseTo(22.4875, 3);
        expect(kernel.isValid(solid)).toBe(true);
    });

    it.each<Prism>([
        { width: 29.3, depth: 14.07, corner: 1.74, fillet: 3.14 },
        { width: 14.54, depth: 21.63, corner: 2.66, fillet: 4.29 },
        { width: 27.95, depth: 17.41, corner: 2.75, fillet: 3.78 },
        { width: 14.79, depth: 24.48, corner: 1.45, fillet: 4.35 },
        { width: 23.16, depth: 25.42, corner: 1.92, fillet: 2.31 },
        { width: 30, depth: 40, corner: 2, fillet: 5, offset: [15, 20] },
        { width: 30, depth: 40, corner: 2, fillet: 5, offset: [4000, -7000] },
    ])("gives four equal corner patches on $width x $depth, corner $corner, fillet $fillet, offset $offset", (prism) => {
        expectEvenPatches(filletFloor(prism).patches);
    });
});
