/**
 * OCCT raises some failures with no text. The facade names the operation, so the error
 * does not read "shell: " and the code still says what failed.
 */
/* eslint-disable @typescript-eslint/no-explicit-any */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

let kernel: any;
let OcctError: any;
let OcctErrorCode: any;

beforeAll(async () => {
    const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
    const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");
    const createModule = (await import(jsPath)).default;
    const Module = await createModule({
        locateFile: (p: string) => (p.endsWith(".wasm") ? wasmPath : p),
    });
    const mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    kernel = new (mod.OcctKernel as any)(Module);
    ({ OcctError, OcctErrorCode } = mod);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const topOf = (solid: number, z: number) =>
    kernel.getSubShapes(solid, "face").filter((f: number) => {
        const bounds = kernel.getBoundingBox(f);
        return Math.abs(bounds.zmin - z) < 1e-6 && Math.abs(bounds.zmax - z) < 1e-6;
    });

describe("an OCCT failure with no text", () => {
    it("names the operation when a shell fills the whole solid", () => {
        // The walls meet in the middle of a cylinder with radius 5, so no cavity is left.
        const cylinder = kernel.makeCylinder(5, 20);
        let error: any;
        try {
            kernel.shell(cylinder, topOf(cylinder, 20), 5, 1e-6);
        } catch (e) {
            error = e;
        }

        expect(error).toBeInstanceOf(OcctError);
        expect(error.operation).toBe("shell");
        expect(error.message).toMatch(/shell: operation failed/);
        expect(error.message).not.toMatch(/: $/);
        expect(error.code).toBe(OcctErrorCode.ConstructionFailed);
    });

    it.each([
        ["makeBox", () => kernel.makeBox(0, 1, 1)],
        ["makeCylinder", () => kernel.makeCylinder(-1, 5)],
        ["makeSphere", () => kernel.makeSphere(-2)],
    ])("names %s when the arguments are not valid", (operation, call) => {
        expect(call).toThrow(new RegExp(`^${operation}: operation failed$`));
    });

    it("leaves a text that OCCT gives as it is", () => {
        expect(() => kernel.makeCone(0, 0, 5)).toThrow("makeCone: cone with two identic radii");
    });
});
