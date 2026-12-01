/**
 * generalTransform handed every line back as a spline. A fillet of a herringbone
 * gear's flank edges then took far too much away and passed isValid (#552).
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

/** Ruled lofts between helices up to half the height, mirrored above it and sewn. */
function herringboneGear() {
    const pitch = (2 * Math.PI) / TEETH;
    const climb = Math.PI / 16;
    const corners = Array.from({ length: TEETH }, (_, i) =>
        [[12.5, 0.05], [15, 0.23], [15, 0.77], [12.5, 0.95]].map(([r, f]) => ({ r: r!, a: -(i + f!) * pitch })),
    ).flat();
    const rails = corners.map(({ r, a }) =>
        kernel.rotate(
            kernel.makeHelixWireHanded(ORIGIN, UP, (2 * Math.PI * RISE) / climb, RISE, r, true),
            { point: ORIGIN, direction: UP },
            a,
        ),
    );
    const sides = rails.flatMap((rail: number, i: number) =>
        kernel.getSubShapes(kernel.loft([rail, rails[(i + 1) % rails.length]], false, true), "face"),
    );
    const foot = corners.map(({ r, a }) => ({ x: r * Math.cos(a), y: r * Math.sin(a), z: 0 }));
    const base = kernel.makeFace(kernel.makeWire(foot.map((p, i) => kernel.makeLineEdge(p, foot[(i + 1) % foot.length]!))));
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
    it.each([
        ["the identity", IDENTITY, RISE],
        ["a stretch of 0.005% along x", stretched(0, 1.0000487), RISE],
        ["a stretch of 3% along y", stretched(1, 1.03), RISE],
        ["a stretch of 50% along z", stretched(2, 1.5), RISE * 1.5],
    ])("matches the fillet of the gear as built, after %s", (_name, matrix, height) => {
        const gear = herringboneGear();
        const moved = kernel.generalTransform(gear, matrix);

        expect(kernel.isValid(moved)).toBe(true);
        expect(flankEdges(moved, height).map((edge: number) => kernel.curveType(edge))).toEqual(
            Array(2 * TEETH).fill("line"),
        );
        const result = filletFlanks(moved, height);
        expect(result.edges).toBe(2 * TEETH);
        expect(result.newFaces).toBe(filletFlanks(gear, RISE).newFaces);
        expect(Math.abs(result.change)).toBeLessThan(1e-5);
    });

    it("keeps a sheared box's edges straight and its volume", () => {
        const sheared = kernel.generalTransform(kernel.makeBox(10, 10, 10), [1, 0.5, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0]);
        const types = new Set(kernel.getSubShapes(sheared, "edge").map((edge: number) => kernel.curveType(edge)));

        expect([...types]).toEqual(["line"]);
        expect(kernel.isValid(sheared)).toBe(true);
        expect(kernel.getVolume(sheared)).toBeCloseTo(1000, 6);
    });
});
