/**
 * A browser refuses WebAssembly.Memory.grow when the tab cannot get more
 * memory. OCCT does not check its allocations, so the module aborts when its
 * memory cannot grow, and the call throws. A malloc that returns 0 lets OCCT
 * write through the null pointer or loop forever.
 *
 * Each test refuses every growth on a new kernel, whose state is undefined
 * after the abort.
 */
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, it, expect, beforeAll, afterAll } from "vitest";
import { OcctError, OcctErrorCode, OcctKernel, type OcctModuleFactory } from "../ts/src/index.ts";

const __dirname = dirname(fileURLToPath(import.meta.url));
const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");

let createModule: OcctModuleFactory;
let refuse = false;
const grow = WebAssembly.Memory.prototype.grow;

beforeAll(async () => {
    createModule = ((await import(jsPath)) as { default: OcctModuleFactory }).default;
    // What a browser throws when the tab cannot get more memory.
    WebAssembly.Memory.prototype.grow = function (this: WebAssembly.Memory, delta: number): number {
        if (refuse) throw new RangeError("WebAssembly.Memory.grow(): Maximum memory size exceeded");
        return grow.call(this, delta);
    };
});

afterAll(() => {
    WebAssembly.Memory.prototype.grow = grow;
});

/** What `fn` throws on a new kernel whose memory cannot grow. */
async function thrownWithoutGrowth(fn: (kernel: OcctKernel) => unknown): Promise<unknown> {
    const kernel = await OcctKernel.init({ createModule, wasm: wasmPath });
    refuse = true;
    try {
        fn(kernel);
    } catch (e) {
        return e;
    } finally {
        refuse = false;
    }
    return undefined;
}

describe("a refused memory growth", () => {
    it("makes meshShape throw OutOfMemory", async () => {
        const error = await thrownWithoutGrowth((kernel) =>
            kernel.meshShape(kernel.makeSphere(100), { linearDeflection: 0.001, angularDeflection: 0.05 }),
        );
        expect(error).toBeInstanceOf(OcctError);
        expect((error as OcctError).code).toBe(OcctErrorCode.OutOfMemory);
        expect((error as OcctError).message).toMatch(/^meshShape: out of memory/);
        // A caller that replaces the kernel after a trap finds one in the causes.
        expect((error as OcctError).cause).toBeInstanceOf(WebAssembly.RuntimeError);
    });

    it("gives a raw call a RuntimeError that names the cause", async () => {
        const error = await thrownWithoutGrowth((kernel) => kernel.getRawKernel().allocBytes(256 << 20));
        expect(error).toBeInstanceOf(WebAssembly.RuntimeError);
        expect((error as Error).message).toMatch(/^out of memory/);
        expect((error as Error).cause).toBeInstanceOf(WebAssembly.RuntimeError);
    });
});
