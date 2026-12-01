/**
 * OCCT's blend builder can report success for a closed solid whose surfaces and
 * curves do not fit. A topology-only check passed those; some had a negative
 * volume or more volume than the body, and took minutes to mesh (#551).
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

const point = (x: number, y: number, z: number) => ({ x, y, z });

/** Overlapping discs of height 4, fused into one solid, and the edges of its top rim. */
const discs = (specs: [radius: number, x: number, y: number][]) => {
    const [first, ...rest] = specs.map(([r, x, y]) => kernel.translate(kernel.makeCylinder(r, 4), x, y, 0));
    const fused = rest.reduce((a: number, b: number) => kernel.fuse(a, b), first);
    const body = kernel.unifySameDomain(kernel.getSubShapes(fused, "solid")[0]);
    const rim = kernel.getSubShapes(body, "edge").filter((edge: number) => {
        const box = kernel.getBoundingBox(edge);
        return Math.abs(box.zmin - 4) < 1e-6 && Math.abs(box.zmax - 4) < 1e-6;
    });
    return { body, rim };
};

const cases: [string, number, [number, number, number][]][] = [
    [
        "with a volume that looks right",
        1.2287352464627475,
        [
            [6.301020569168031, 10.391416979022324, 0.17982280813157558],
            [3.2263446617871523, 6.712063246406615, 3.9080406446009874],
        ],
    ],
    // ShapeFix turns this one into a solid that passes the full check, so it must not repair it.
    [
        "with more volume than the body",
        1.4218621669802816,
        [
            [9.353920489083976, 3.9942707559093833, 2.362795740365982],
            [5.379154669586569, 5.407831395976245, 9.38720303401351],
            [3.3761476180516183, 8.70663324650377, 11.53745236247778],
            [8.051343836355954, 1.3138511655852199, 0.9442114122211933],
        ],
    ],
];

describe("fillet refuses a result whose geometry does not fit", () => {
    it.each(cases)("%s", (_name, radius, specs) => {
        const { body, rim } = discs(specs);

        expect(kernel.isValid(body)).toBe(true);
        expect(() => kernel.fillet(body, rim, radius)).toThrow(/fillet: produced an invalid solid/);
        expect(() => kernel.filletWithHistory(body, rim, radius, [], 1000)).toThrow(/produced an invalid solid/);
        const box = kernel.makeBox(10, 10, 10);
        const rounded = kernel.fillet(box, [kernel.getSubShapes(box, "edge")[0]], 1);
        expect(kernel.getVolume(rounded)).toBeCloseTo(1000 - (1 - Math.PI / 4) * 10, 6);
    });

    // OCCT's check cannot tell a defect the fillet made from one it was given.
    it("still fillets a solid that already fails the check", () => {
        // The outline crosses itself, so both end faces are invalid.
        const corners = [[0, 0], [20, 0], [20, 10], [10, 10], [18, -2], [0, 10]];
        const outline = kernel.makeWire(
            corners.map(([x, y], i) => {
                const [nextX, nextY] = corners[(i + 1) % corners.length]!;
                return kernel.makeLineEdge(point(x!, y!, 0), point(nextX!, nextY!, 0));
            }),
        );
        const body = kernel.extrude(kernel.makeFace(outline), 0, 0, 10);
        const upright = kernel.getSubShapes(body, "edge").find((edge: number) => {
            const box = kernel.getBoundingBox(edge);
            return box.xmax < 1e-6 && box.ymax < 1e-6;
        });

        expect(kernel.isValid(body)).toBe(false);
        expect(kernel.getShapeType(kernel.fillet(body, [upright], 1))).toBe("solid");
    });
});
