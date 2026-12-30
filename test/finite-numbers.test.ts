/**
 * A call refuses NaN and infinite numbers. OCCT does not check them: some calls
 * never return, and others give a shape that is not valid.
 */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { BooleanOp } from "../ts/src/types.js";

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

const ORIGIN = { x: 0, y: 0, z: 0 };
const UP = { x: 0, y: 0, z: 1 };
const box = () => kernel.makeBox(10, 10, 10);
const faceOf = (solid: number) => kernel.getSubShapes(solid, "face")[0];
const edgeOf = (solid: number) => kernel.getSubShapes(solid, "edge")[0];

const calls: Record<string, (n: number) => unknown> = {
    makeBox: (n) => kernel.makeBox(n, 1, 1),
    makeSphere: (n) => kernel.makeSphere(n),
    makeCircleEdge: (n) => kernel.makeCircleEdge(ORIGIN, UP, n),
    translate: (n) => kernel.translate(box(), n, 0, 0),
    fillet: (n) => { const solid = box(); return kernel.fillet(solid, [edgeOf(solid)], n); },
    "interpolatePoints, in a list": (n) => kernel.interpolatePoints([ORIGIN, { x: n, y: 1, z: 0 }, UP]),
    "approximatePoints, in a list": (n) => kernel.approximatePoints([ORIGIN, { x: n, y: 1, z: 0 }, UP]),
    "approximatePoints, the tolerance": (n) => kernel.approximatePoints([ORIGIN, { x: 1, y: 1, z: 0 }, UP], n),
    "booleanOp, in an option": (n) => kernel.booleanOp(BooleanOp.Cut, [box()], [box()], { fuzzyValue: n }),
    "fillSurface, in an option": (n) => kernel.fillSurface(kernel.getSubShapes(faceOf(box()), "edge"), { tolerance3d: n }),
    "sweepWithHistory, in an option": (n) => {
        const profile = kernel.makeWire(kernel.getSubShapes(kernel.makeRectangle(1, 1), "edge"));
        const spine = kernel.makeWire([kernel.makeLineEdge(ORIGIN, { x: 0, y: 0, z: 10 })]);
        return kernel.sweepWithHistory(profile, spine, [], 100, { tol3d: n });
    },
    // On these, OCCT did not return.
    shell: (n) => { const solid = box(); return kernel.shell(solid, [faceOf(solid)], n, 1e-3); },
    offset: (n) => kernel.offset(box(), n, 1e-3),
    extrude: (n) => kernel.extrude(faceOf(box()), 0, 0, n),
    scale: (n) => kernel.scale(box(), ORIGIN, n),
    rotate: (n) => kernel.rotate(box(), { point: ORIGIN, direction: UP }, n),
    revolve: (n) => kernel.revolve(kernel.translate(faceOf(box()), 20, 0, 0), { point: ORIGIN, direction: UP }, n),
};

describe("numbers that are not finite", () => {
    for (const [name, call] of Object.entries(calls)) {
        it(name, () => {
            for (const n of [Number.NaN, Infinity, -Infinity]) {
                expect(() => call(n)).toThrow(/must be finite/);
            }
        });
    }

    it("names the call and the parameter", () => {
        expect(() => kernel.makeBox(1, Number.NaN, 1)).toThrow("makeBox: dy must be finite");
        expect(kernel.getVolume(kernel.makeBox(1, 2, 3))).toBeCloseTo(6, 9);
    });

    // brepjs drills through all of a part with such a cylinder.
    it("lets a cylinder have no end", () => {
        const drill = kernel.translate(kernel.makeCylinder(1, Infinity), 5, 5, -1);
        const drilled = kernel.cut(box(), drill);
        expect(kernel.isValid(drilled)).toBe(true);
        expect(kernel.getVolume(drilled)).toBeCloseTo(1000 - 10 * Math.PI, 6);
        expect(() => kernel.makeCylinder(1, Number.NaN)).toThrow("makeCylinder: height must be a number");
    });
});
