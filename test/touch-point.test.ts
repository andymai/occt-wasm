/**
 * Booleans of a tube and a ball that touches the wall of its bore in one
 * point. Rounding could leave a curve with almost no length at that point, and
 * OCCT then gave a wrong volume or stopped with a WASM trap.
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
        locateFile: (p: string) => (p.endsWith(".wasm") ? wasmPath : p),
    });
    const mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    kernel = new (mod.OcctKernel as any)(Module);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

describe("a ball that touches the wall of a bore", () => {
    it.each([
        { bore: 5, ball: 2, angle: 0, height: 16 },
        { bore: 5, ball: 2, angle: Math.PI / 12, height: 16 },
        { bore: 7.414, ball: 5.457, angle: 2.315, height: 16.121 },
        { bore: 5.701, ball: 3.572, angle: 2.564, height: 15.52 },
        { bore: 5, ball: 3, angle: (195 * Math.PI) / 180, height: 16 },
        { bore: 637.05, ball: 531.1, angle: 3.8124, height: 1911.16 },
    ])("bore $bore, ball $ball, angle $angle", ({ bore, ball, angle, height }) => {
        const hole = kernel.translate(kernel.makeCylinder(bore, height + 2), 0, 0, -1);
        const tube = kernel.cut(kernel.makeCylinder(bore * 1.4, height), hole);
        const reach = bore - ball;
        const sphere = kernel.translate(
            kernel.makeSphere(ball),
            reach * Math.cos(angle),
            reach * Math.sin(angle),
            height / 2,
        );
        const [inTube, inBall] = [kernel.getVolume(tube), kernel.getVolume(sphere)];
        for (const [op, volume] of Object.entries({ fuse: inTube + inBall, cut: inTube, common: 0 })) {
            expect(Math.abs(kernel.getVolume(kernel[op](tube, sphere)) - volume), op).toBeLessThan(1e-6 * inTube);
        }
    });
});

it("a very thin drill makes a hole", () => {
    const box = kernel.translate(kernel.makeBox(1, 1, 1), -0.5, -0.5, -0.5);
    const drill = kernel.translate(kernel.makeCylinder(1.5e-5, 4), 0, 0, -2);
    expect(kernel.getSubShapes(kernel.cut(box, drill), "face")).toHaveLength(7);
});

/** A box with its top at z = 0, and a ball of radius 1000 that goes into it by `depth`. */
function boxAndBall(depth: number): [number, number] {
    const box = kernel.translate(kernel.makeBox(3000, 3000, 100), -1500, -1500, -100);
    return [box, kernel.translate(kernel.makeSphere(1000), 0, 0, 1000 - depth)];
}

it("a shallow dent stays", () => {
    expect(kernel.getSubShapes(kernel.cut(...boxAndBall(4e-4)), "face")).toHaveLength(7);
});

it("a section keeps the curve at a point where the shapes only touch", () => {
    expect(kernel.getSubShapes(kernel.section(...boxAndBall(5e-8)), "edge")).not.toHaveLength(0);
});
