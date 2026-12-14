/**
 * A sphere cut from a sphere at its equator leaves a dimple. The tool's seam
 * splits the dimple into two faces and its rim into two arcs. A cut that
 * simplifies its result joins the faces, and joins the arcs into one closed
 * circle, whose pcurves have to start where the circle starts.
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

/** A radius 0.5 sphere centred on the equator of a radius 2 sphere. */
function dimpleCut(options: { simplifyAngularTolerance?: number }): ShapeHandle {
    const ball = kernel.makeSphere(2);
    const dimple = kernel.translate(kernel.makeSphere(0.5), -2, 0, 0);
    return kernel.booleanOp(BooleanOp.Cut, [ball], [dimple], options).result;
}

describe("a dimple cut into a sphere", () => {
    it.each([1e-12, 1e-6])("is valid when the cut simplifies within %s", (simplifyAngularTolerance) => {
        const plain = dimpleCut({});
        const simplified = dimpleCut({ simplifyAngularTolerance });

        expect(kernel.isValid(plain)).toBe(true);
        expect(kernel.isValid(simplified)).toBe(true);
        // The ball and the dimple, each as one face.
        expect(kernel.getSubShapes(simplified, "face")).toHaveLength(2);
        const volume = kernel.getVolume(plain);
        expect(Math.abs(kernel.getVolume(simplified) - volume)).toBeLessThan(1e-6 * volume);
    });
});
