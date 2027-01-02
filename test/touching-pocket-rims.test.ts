/**
 * Two pockets have a round entry edge, and the gap between them is equal to its
 * radius, so the arcs of the two rims touch at their ends. OCCT finds a touch as
 * a double root, whose error is the square root of the rounding noise. With noise
 * of 1e-14 to 1e-13 in the tool, the point of contact came to lie about 1e-6 away
 * from the vertex there, and the second cut removed nothing (#731).
 *
 * No single shape shows this on each build, so the tests cut with many tools.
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

const WIDTH = 16;
const DEPTH = 20;
const HEIGHT = 10;
const TRIES = 25;

type Noise = (value: number) => number;

/** The same numbers in each run, up to `size` away from the value. */
function noiseOf(size: number, seed: number): Noise {
    let state = seed;
    return (value) => {
        state = (state * 48271) % 2147483647;
        return value + ((2 * state) / 2147483647 - 1) * size;
    };
}

/** A rectangle, grown by `r` with round corners. */
function outline(r: number, z: number, noise: Noise): number {
    const [a, b, s] = [WIDTH / 2, DEPTH / 2, r * Math.SQRT1_2];
    const line = (x0: number, y0: number, x1: number, y1: number) =>
        kernel.makeLineEdge({ x: x0, y: y0, z }, { x: x1, y: y1, z });
    const noisy = (x: number, y: number) => ({ x: noise(x), y: noise(y), z });
    const arc = (x0: number, y0: number, x1: number, y1: number, x2: number, y2: number) =>
        kernel.makeArcEdge(noisy(x0, y0), noisy(x1, y1), noisy(x2, y2));
    if (r === 0) {
        return kernel.makeWire([line(-a, -b, a, -b), line(a, -b, a, b), line(a, b, -a, b), line(-a, b, -a, -b)]);
    }
    return kernel.makeWire([
        line(-a, -b - r, a, -b - r),
        arc(a, -b - r, a + s, -b - s, a + r, -b),
        line(a + r, -b, a + r, b),
        arc(a + r, b, a + s, b + s, a, b + r),
        line(a, b + r, -a, b + r),
        arc(-a, b + r, -a - s, b + s, -a - r, b),
        line(-a - r, b, -a - r, -b),
        arc(-a - r, -b, -a - s, -b - s, -a, -b - r),
    ]);
}

function pocketTool(noise: Noise): number {
    const rim = [1, 2, 3, 4, 5, 6].map((i) => {
        const angle = (i * Math.PI) / 12;
        return outline(1 - Math.cos(angle), HEIGHT - 1 + Math.sin(angle), noise);
    });
    return kernel.loft([outline(0, 0, noise), outline(0, HEIGHT - 1, noise), ...rim], true, true);
}

describe("a second cut whose tool touches the first hole", () => {
    it.each([
        [1e-14, 1],
        [1e-13, 1],
        [1e-13, 7],
        [1e-13, 99],
    ])("removes the pocket with a noise of %d and seed %i", (size, seed) => {
        const noise = noiseOf(size, seed);
        const block = kernel.makeBoxFromCorners({ x: -41, y: -41, z: 0 }, { x: 41, y: 41, z: 30 });
        const wrong: string[] = [];
        for (let i = 1; i <= TRIES; i++) {
            const tool = pocketTool(noise);
            const shift = (WIDTH + 1) / 2;
            const first = kernel.cut(block, kernel.translate(tool, -shift, 0, 30 - HEIGHT));
            const second = kernel.cut(first, kernel.translate(tool, shift, 0, 30 - HEIGHT));
            const removed = kernel.getVolume(first) - kernel.getVolume(second);
            // The rims overlap a little, so the second cut removes less than the complete tool.
            if (Math.abs(removed - kernel.getVolume(tool)) > 20 || !kernel.isValid(second)) {
                wrong.push(`try ${i} removes ${removed.toFixed(1)} mm3`);
            }
        }
        expect(wrong).toEqual([]);
    });
});
