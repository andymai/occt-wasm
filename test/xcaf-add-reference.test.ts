/**
 * XCAFDocument.addReference places a part or assembly label the document already
 * holds, at a 3x4 matrix, without looking it up by shape.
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

const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0];
/** A quarter turn about Y, where Euler angles lose a degree of freedom, then a shift. */
const QUARTER_Y = [0, 0, 1, 100, 0, 1, 0, 20, -1, 0, 0, 3];

const brick = () => kernel.makeBox(1, 2, 3);
const emptyAssembly = (doc: any, options?: object) =>
    doc.addShape(kernel.makeCompound([]), { ...options, assembly: true });
const bounds = (shape: number) => {
    const b = kernel.getBoundingBox(shape);
    return [b.xmin, b.ymin, b.zmin, b.xmax, b.ymax, b.zmax].map((v: number) => Math.round(v * 1e6) / 1e6 || 0);
};
const nauo = (step: string) => step.match(/NEXT_ASSEMBLY_USAGE_OCCURRENCE\(/g)?.length ?? 0;
const expectMatrix = (actual: number[], expected: number[]) => {
    expect(actual).toHaveLength(12);
    actual.forEach((value, i) => expect(value).toBeCloseTo(expected[i]!, 9));
};

describe("XCAFDocument.addReference", () => {
    it("places a part at a matrix, keeps it through STEP, and returns it from getLocation", () => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc, { name: "root" });
        const part = doc.addShape(brick(), { name: "brick" });
        const placed = doc.addReference(root, part, { matrix: QUARTER_Y, name: "turned", color: [0, 0, 1] });

        expect(doc.getReferredLabel(placed)).toBe(part);
        expectMatrix(doc.getLocation(placed), QUARTER_Y);
        const info = doc.getLabelInfo(placed);
        expect([info.name, info.isComponent, info.hasColor]).toEqual(["turned", true, true]);
        // (x, y, z) goes to (z + 100, y + 20, -x + 3).
        const expected = [100, 20, 2, 103, 22, 3];
        expect(bounds(doc.getLabelInfo(root).shapeHandle)).toEqual(expected);
        expect(bounds(kernel.importStep(doc.exportSTEP()))).toEqual(expected);
        doc.close();
    });

    it("places at the identity without a matrix", () => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const placed = doc.addReference(root, doc.addShape(brick()));
        expectMatrix(doc.getLocation(placed), IDENTITY);
        doc.close();
    });

    it("writes back a matrix that getLocation returned", () => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const part = doc.addShape(brick());
        const first = doc.addChild(root, brick(), { location: { tx: 4, rx: 0.3, ry: 1.2, rz: -0.7 } });
        const copy = doc.addReference(root, part, { matrix: doc.getLocation(first) });
        expectMatrix(doc.getLocation(copy), doc.getLocation(first));
        expect(bounds(doc.getLabelInfo(copy).shapeHandle)).toEqual(bounds(doc.getLabelInfo(first).shapeHandle));
        doc.close();
    });

    it("accepts a rotation that passed through single precision", () => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const c = Math.cos(0.7);
        const s = Math.sin(0.7);
        const matrix = [...Float32Array.from([c, -s, 0, 5, s, c, 0, 0, 0, 0, 1, 0])];
        const placed = doc.addReference(root, doc.addShape(brick()), { matrix });
        expect(doc.getLocation(placed)[3]).toBeCloseTo(5, 6);
        expect(kernel.getVolume(kernel.importStep(doc.exportSTEP()))).toBeCloseTo(6, 6);
        doc.close();
    });

    it("places a sub-assembly by label, which later parts of it follow", () => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const sub = emptyAssembly(doc, { name: "sub" });
        doc.addReference(root, sub, { matrix: [1, 0, 0, 10, 0, 1, 0, 0, 0, 0, 1, 0] });
        doc.addReference(root, sub, { matrix: [1, 0, 0, 30, 0, 1, 0, 0, 0, 0, 1, 0] });
        doc.addReference(sub, doc.addShape(brick()));
        doc.addChild(sub, kernel.makeBox(1, 1, 1), { location: { ty: 5 } });

        expect(kernel.getVolume(doc.getLabelInfo(root).shapeHandle)).toBeCloseTo(2 * 7, 6);
        const step = doc.exportSTEP();
        expect(kernel.getVolume(kernel.importStep(step))).toBeCloseTo(2 * 7, 6);
        expect(nauo(step)).toBe(4);
        expect(doc.getChildren(root).map((c: number) => doc.getReferredLabel(c))).toEqual([sub, sub]);
        doc.close();
    });

    // addShape gives a located shape a root of its own that refers to the part.
    it("places the root that addShape made for a located shape", () => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const located = doc.addShape(kernel.located(brick(), [1, 0, 0, 10, 0, 1, 0, 0, 0, 0, 1, 0]));
        const matrix = [1, 0, 0, 0, 0, 1, 0, 5, 0, 0, 1, 0];
        const placed = doc.addReference(root, located, { matrix });

        expect(doc.getRoots()).toEqual([root]);
        expectMatrix(doc.getLocation(placed), matrix);
        const expected = [10, 5, 0, 11, 7, 3];
        expect(bounds(doc.getLabelInfo(root).shapeHandle)).toEqual(expected);
        expect(bounds(kernel.importStep(doc.exportSTEP()))).toEqual(expected);
        expect(() => doc.addReference(located, doc.addShape(brick()))).toThrow(/located root/);
        doc.close();
    });

    it("stops listing a prototype as a root once something places it", () => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const part = doc.addShape(brick());
        expect(doc.getRoots()).toEqual([root, part]);
        doc.addReference(root, part);
        expect(doc.getRoots()).toEqual([root]);
        doc.close();
    });

    it("turns a part that takes it into an assembly that keeps its own geometry", () => {
        const doc = kernel.createXCAFDocument();
        const housing = doc.addShape(kernel.makeBox(20, 20, 20), { name: "housing", color: [1, 0, 0] });
        const pin = doc.addShape(brick(), { name: "pin" });
        doc.addReference(housing, pin, { matrix: [1, 0, 0, 40, 0, 1, 0, 0, 0, 0, 1, 0] });

        const [own, added] = doc.getChildren(housing);
        const moved = doc.getLabelInfo(doc.getReferredLabel(own));
        expect([moved.name, moved.hasColor]).toEqual(["housing", true]);
        expect(doc.getReferredLabel(added)).toBe(pin);
        expect(kernel.getVolume(kernel.importStep(doc.exportSTEP()))).toBeCloseTo(8000 + 6, 4);
        doc.close();
    });

    type Case = { parent: number; prototype: number; matrix?: number[] };
    const refusals: [string, RegExp, (doc: any, parts: Parts) => Case][] = [
        ["a component as prototype", /not a component/, (_d, p) => ({ parent: p.root, prototype: p.component })],
        ["a component as parent", /not a component/, (_d, p) => ({ parent: p.component, prototype: p.loose })],
        ["a sub-shape as prototype", /not a sub-shape/, (_d, p) => ({ parent: p.root, prototype: p.face })],
        ["a sub-shape as parent", /not a sub-shape/, (_d, p) => ({ parent: p.face, prototype: p.loose })],
        ["an assembly inside itself", /contain itself/, (_d, p) => ({ parent: p.sub, prototype: p.sub })],
        ["a part inside itself", /contain itself/, (_d, p) => ({ parent: p.loose, prototype: p.loose })],
        ["an assembly inside its sub-assembly", /contain itself/, (_d, p) => ({ parent: p.sub, prototype: p.root })],
        [
            "a part inside an assembly it holds",
            /contain itself/,
            (d, p) => ({ parent: d.getReferredLabel(p.component), prototype: p.root }),
        ],
        ["a scale", /no scale or shear/, matrixCase([2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 2, 0])],
        ["a scale along one axis", /no scale or shear/, matrixCase([1, 0, 0, 0, 0, 1.001, 0, 0, 0, 0, 1, 0])],
        ["a shear", /no scale or shear/, matrixCase([1, 0.2, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0])],
        ["a mirror", /no mirror/, matrixCase([-1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0])],
        ["a value that is not a number", /finite/, matrixCase([1, 0, 0, Number.NaN, 0, 1, 0, 0, 0, 0, 1, 0])],
        ["a short matrix", /12 elements/, matrixCase([1, 0, 0, 0, 1, 0, 0, 0, 1])],
    ];

    type Parts = { root: number; sub: number; component: number; loose: number; face: number };
    function matrixCase(matrix: number[]) {
        return (_doc: any, p: Parts): Case => ({ parent: p.root, prototype: p.loose, matrix });
    }

    it.each(refusals)("refuses %s, and leaves the document as it was", (_name, message, build) => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const sub = emptyAssembly(doc);
        const component = doc.addChild(sub, brick());
        doc.addReference(root, sub);
        const part = brick();
        const loose = doc.addShape(part);
        const face = doc.addSubShape(loose, kernel.getSubShapes(part, "face")[0]);
        const { parent, prototype, matrix } = build(doc, { root, sub, component, loose, face });
        const state = () => ({
            roots: doc.getRoots(),
            tree: [root, sub, loose].map((l) => [doc.getLabelInfo(l).isAssembly, doc.getChildren(l)]),
        });
        const before = state();

        expect(() => doc.addReference(parent, prototype, { matrix })).toThrow(message);
        expect(state()).toEqual(before);
        doc.close();
    });

    // Placing by label reads no shape, so nothing is rebuilt until the export.
    it("builds a deep assembly by label in linear time", () => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const part = doc.addShape(brick());
        const start = performance.now();
        for (let i = 0; i < 6400; i++) {
            const sub = emptyAssembly(doc);
            doc.addReference(root, sub);
            doc.addReference(sub, part);
        }
        expect((performance.now() - start) / 1000).toBeLessThan(3);
        doc.close();
    });
});
