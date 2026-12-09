/**
 * A cut that simplifies its result joins the two B-spline edges of a hole's
 * rim where the wall's seam splits it. The wall's arc runs from -150 to 150
 * degrees, so its face keeps the seam (U = 2π) inside its U range, and the
 * joined rim has to stay in that range.
 */
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { BooleanOp, OcctKernel, type OcctModuleFactory, type ShapeHandle } from "../ts/src/index.ts";

const __dirname = dirname(fileURLToPath(import.meta.url));
const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");

let kernel: OcctKernel;

beforeAll(async () => {
    const createModule = ((await import(jsPath)) as { default: OcctModuleFactory }).default;
    kernel = await OcctKernel.init({ createModule, wasm: wasmPath });
}, 30_000);

afterEach(() => kernel.releaseAll());

afterAll(() => {
    kernel?.[Symbol.dispose]();
});

const rad = (deg: number): number => (deg * Math.PI) / 180;

/** 300 degrees of a radius 2 circle, closed out to x = -5 and 3 high. */
function wall(): ShapeHandle {
    const at = (deg: number) => ({ x: 2 * Math.cos(rad(deg)), y: 2 * Math.sin(rad(deg)), z: 0 });
    const [start, end] = [at(-150), at(150)];
    const outline = kernel.makeWire([
        kernel.makeCircleArc({ x: 0, y: 0, z: 0 }, { x: 0, y: 0, z: 1 }, 2, rad(-150), rad(150)),
        kernel.makeLineEdge(end, { x: -5, y: end.y, z: 0 }),
        kernel.makeLineEdge({ x: -5, y: end.y, z: 0 }, { x: -5, y: start.y, z: 0 }),
        kernel.makeLineEdge({ x: -5, y: start.y, z: 0 }, start),
    ]);
    return kernel.extrude(kernel.makeFace(outline), 0, 0, 3);
}

/** A radius 0.375 rod along x at z = 1.5, through the wall at its seam. */
function drill(): ShapeHandle {
    return kernel.transform(kernel.makeCylinder(0.375, 20), [0, 0, 1, -10, 0, 1, 0, 0, -1, 0, 0, 1.5]);
}

describe("a hole through the seam of an arc wall", () => {
    it.each([1e-12, 1e-6])("is valid when the cut simplifies within %s", (simplifyAngularTolerance) => {
        const plain = kernel.booleanOp(BooleanOp.Cut, [wall()], [drill()]).result;
        const simplified = kernel.booleanOp(BooleanOp.Cut, [wall()], [drill()], {
            simplifyAngularTolerance,
        }).result;

        expect(kernel.isValid(plain)).toBe(true);
        expect(kernel.isValid(simplified)).toBe(true);
        const volume = kernel.getVolume(plain);
        expect(Math.abs(kernel.getVolume(simplified) - volume)).toBeLessThan(1e-6 * volume);
    });
});
