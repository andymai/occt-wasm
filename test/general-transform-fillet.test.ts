/**
 * generalTransform wraps every edge curve in a Geom_TrimmedCurve, and OCCT's
 * fillet does not look inside one. A fillet of a herringbone gear's flank edges
 * then took far too much away and passed isValid (#552).
 */
/* eslint-disable @typescript-eslint/no-explicit-any */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

let kernel: any;

beforeAll(async () => {
    const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
    const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");
    const createModule = (await import(jsPath)).default;
    const Module = await createModule({
        locateFile: (p: string) => (p.endsWith(".wasm") ? wasmPath : p),
    });
    const mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    kernel = new (mod.OcctKernel as any)(Module);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const ORIGIN = { x: 0, y: 0, z: 0 };
const UP = { x: 0, y: 0, z: 1 };
const TEETH = 9;
const RISE = 3;
const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0];
const stretched = (axis: number, factor: number) => IDENTITY.map((v, i) => (i === axis * 5 ? factor : v));

/**
 * Lofts between helices up to half the height, mirrored above it and sewn. The
 * faces are ruled. With `bulge`, each tip and root face passes through a third
 * helix, which makes its edges at half height curved.
 */
function herringboneGear(bulge = 0) {
    const pitch = (2 * Math.PI) / TEETH;
    const climb = Math.PI / 16;
    const corners = Array.from({ length: TEETH }, (_, i) =>
        [[12.5, 0.05], [15, 0.23], [15, 0.77], [12.5, 0.95]].map(([r, f]) => ({ r: r!, a: -(i + f!) * pitch })),
    ).flat();
    const helix = (r: number, a: number) =>
        kernel.rotate(
            kernel.makeHelixWireHanded(ORIGIN, UP, (2 * Math.PI * RISE) / climb, RISE, r, true),
            { point: ORIGIN, direction: UP },
            a,
        );
    const rails = corners.map(({ r, a }) => helix(r, a));
    const sides = corners.flatMap(({ r, a }, i) => {
        const next = corners[(i + 1) % corners.length]!;
        const ends = [rails[i], rails[(i + 1) % rails.length]];
        if (bulge === 0 || r !== next.r) {
            return kernel.getSubShapes(kernel.loft(ends, false, true), "face");
        }
        // The angle runs downwards, so the last corner wraps round to the first.
        const nextAngle = next.a > a ? next.a - 2 * Math.PI : next.a;
        const middle = helix(r + (r > 14 ? bulge : -bulge), (a + nextAngle) / 2);
        return kernel.getSubShapes(kernel.loft([ends[0], middle, ends[1]], false, false), "face");
    });
    const foot = sides.map(
        (face: number) =>
            kernel.getSubShapes(face, "edge").find((edge: number) => {
                const box = kernel.getBoundingBox(edge);
                return Math.abs(box.zmin) < 1e-6 && Math.abs(box.zmax) < 1e-6;
            })!,
    );
    const base = kernel.makeFace(kernel.makeWire(foot));
    const lower = [...sides, base];
    const upper = lower.map((face: number) => kernel.mirror(face, { x: 0, y: 0, z: RISE }, UP));
    const shell = kernel.getSubShapes(kernel.sew([...lower, ...upper], 15e-6), "shell")[0];
    const solid = kernel.makeSolid(shell);
    return kernel.getVolume(solid) > 0 ? solid : kernel.makeSolid(kernel.reverseShape(shell));
}

/** The straight edges at half height on the flanks of the teeth. */
const flankEdges = (solid: number, height: number) =>
    kernel.getSubShapes(solid, "edge").filter((edge: number) => {
        const box = kernel.getBoundingBox(edge);
        if (box.zmax - box.zmin > 1e-6 || Math.abs(box.zmin - height) > 1e-6) return false;
        const [inner, outer] = kernel.getSubShapes(edge, "vertex").map((v: number) => {
            const p = kernel.vertexPosition(v);
            return Math.hypot(p.x, p.y);
        });
        return Math.abs(inner - outer) > 0.5;
    });

const filletFlanks = (solid: number, height: number) => {
    const edges = flankEdges(solid, height);
    const out = kernel.fillet(solid, edges, 0.3);
    return {
        edges: edges.length,
        newFaces: kernel.getSubShapes(out, "face").length - kernel.getSubShapes(solid, "face").length,
        change: (kernel.getVolume(out) - kernel.getVolume(solid)) / kernel.getVolume(solid),
    };
};

describe("a fillet after generalTransform", () => {
    describe.each([
        ["ruled faces", 0],
        ["curved tip and root faces", 0.05],
    ])("on a gear with %s", (_gear, bulge) => {
        it.each([
            ["the identity", IDENTITY, RISE],
            ["a stretch of 0.005% along x", stretched(0, 1.0000487), RISE],
            ["a stretch of 3% along y", stretched(1, 1.03), RISE],
            ["a stretch of 50% along z", stretched(2, 1.5), RISE * 1.5],
        ])("matches the fillet of the gear as built, after %s", (_name, matrix, height) => {
            const gear = herringboneGear(bulge);
            const moved = kernel.generalTransform(gear, matrix);
            const built = filletFlanks(gear, RISE);
            const result = filletFlanks(moved, height);

            expect(kernel.isValid(moved)).toBe(true);
            expect(built.edges).toBe(2 * TEETH);
            expect(result.edges).toBe(2 * TEETH);
            expect(result.newFaces).toBe(built.newFaces);
            // The share of the volume the fillet takes or adds, which is near zero as built.
            expect(Math.abs(result.change - built.change)).toBeLessThan(1e-5);
        });
    });

    it("keeps a sheared box valid, with its volume and straight edges", () => {
        const sheared = kernel.generalTransform(kernel.makeBox(10, 10, 10), [1, 0.5, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0]);

        expect(kernel.isValid(sheared)).toBe(true);
        expect(kernel.getVolume(sheared)).toBeCloseTo(1000, 6);
        for (const edge of kernel.getSubShapes(sheared, "edge")) {
            const { first, last } = kernel.curveParameters(edge);
            const [a, middle, b] = [first, (first + last) / 2, last].map((u) => kernel.curvePointAtParam(edge, u));
            expect(Math.hypot(middle.x - (a.x + b.x) / 2, middle.y - (a.y + b.y) / 2, middle.z - (a.z + b.z) / 2)).toBeLessThan(1e-9);
        }
    });

    it("leaves a closed spline edge of two poles as it was", () => {
        // It runs out and back, so its length is twice the distance between its poles.
        const edge = kernel.makeBSplineEdge([0, 0, 0, 10, 0, 0], [1, 1], [0, 1, 2], [1, 1, 1], 1, true);
        const moved = kernel.generalTransform(edge, IDENTITY);

        expect(kernel.isValid(moved)).toBe(true);
        expect(kernel.getLength(moved)).toBeCloseTo(20, 6);
    });
});
