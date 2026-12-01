/**
 * Most boolean results are a compound around one solid. addChild places such a
 * compound as its member, so it adds a part and not a sub-assembly with one
 * component in it.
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

const COLOR = [0.2, 0.4, 0.6];
const OTHER = [0.9, 0.6, 0.1];

const cube = (side: number) => kernel.makeBox(side, side, side);
const shifted = (shape: number, x: number) => kernel.located(shape, [1, 0, 0, x, 0, 1, 0, 0, 0, 0, 1, 0]);
const compound = (...members: number[]) => kernel.makeCompound(members);
const emptyAssembly = (doc: any) => doc.addShape(compound(), { assembly: true });
const count = (step: string, entity: string) => step.match(new RegExp(`${entity}\\(`, "g"))?.length ?? 0;
const subShape = (type: string) => kernel.getSubShapes(cube(3), type)[0];

const bounds = (shape: number) => Object.values(kernel.getBoundingBox(shape) as Record<string, number>);
const expectSameBounds = (got: number, want: number) => {
    const wanted = bounds(want);
    bounds(got).forEach((value, i) => expect(value).toBeCloseTo(wanted[i]!, 5));
};

/** The components of a STEP file's one root, as an importing tool reads them. */
function stepComponents(step: string): { colored: boolean; color: number[]; isAssembly: boolean }[] {
    const doc = kernel.importXCAFFromSTEP(step);
    const components = doc.getChildren(doc.getRoots()[0]).map((label: number) => {
        const { hasColor, color } = doc.getLabelInfo(label);
        return { colored: hasColor, color, isAssembly: doc.getLabelInfo(doc.getReferredLabel(label)).isAssembly };
    });
    doc.close();
    return components;
}

const expectColor = (got: number[], want: number[]) => want.forEach((value, i) => expect(got[i]).toBeCloseTo(value, 2));

const wrappers: [string, () => number][] = [
    ["one solid", () => compound(cube(2))],
    ["one located solid", () => compound(shifted(cube(2), 3))],
    ["a located compound of one solid", () => shifted(compound(cube(2)), 3)],
    ["a cut", () => kernel.cut(cube(10), kernel.makeCylinder(2, 10))],
    ["a cut of a located solid", () => kernel.cut(shifted(cube(10), 5), kernel.makeCylinder(1, 10))],
    ["a fuse of located solids", () => kernel.fuse(shifted(cube(2), 3), shifted(cube(2), 4))],
    ["one face", () => compound(subShape("face"))],
    ["one shell", () => compound(subShape("shell"))],
];

describe("XCAFDocument.addChild with a compound around one shape", () => {
    it.each(wrappers)("places %s as a part, in place and with its color in STEP", (_name, make) => {
        const shape = make();
        const members = kernel.iterShapes(shape);
        expect(kernel.getShapeType(shape)).toBe("compound");
        expect(members).toHaveLength(1);
        expect(["compound", "compsolid"]).not.toContain(kernel.getShapeType(members[0]));

        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const component = doc.addChild(root, shape, { color: COLOR });
        const part = doc.getReferredLabel(component);

        expect(doc.getLabelInfo(part).isAssembly).toBe(false);
        expect(doc.getReferredLabel(part)).toBeNull();
        expectSameBounds(doc.getLabelInfo(root).shapeHandle, shape);

        const step = doc.exportSTEP();
        doc.close();
        expect(count(step, "NEXT_ASSEMBLY_USAGE_OCCURRENCE")).toBe(1);
        const [written] = stepComponents(step);
        expect(written).toMatchObject({ colored: true, isAssembly: false });
        expectColor(written!.color, COLOR);
        expectSameBounds(kernel.importStep(step), shape);
    });

    it("places one wrapper twice as two instances of one part, each with its own color", () => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const drilled = kernel.cut(shifted(cube(10), 5), kernel.makeCylinder(1, 10));
        const first = doc.addChild(root, drilled, { color: COLOR });
        const second = doc.addChild(root, drilled, { color: OTHER, location: { ty: 40 } });

        expect(doc.getReferredLabel(second)).toBe(doc.getReferredLabel(first));
        const written = stepComponents(doc.exportSTEP());
        expect(written).toHaveLength(2);
        expectColor(written[0]!.color, COLOR);
        expectColor(written[1]!.color, OTHER);
        doc.close();
    });

    // A nest still splits, which is OCCT's own placement of the same geometry.
    it("applies the member's location inside the given placement", () => {
        const location = { tx: 100, ty: 20, rz: 90, rx: 30 };
        const rootBounds = (shape: number) => {
            const doc = kernel.createXCAFDocument();
            const root = emptyAssembly(doc);
            doc.addChild(root, shape, { location });
            const result = doc.getLabelInfo(root).shapeHandle;
            doc.close();
            return result;
        };
        const moved = shifted(kernel.makeBox(1, 2, 3), 7);

        expectSameBounds(rootBounds(compound(moved)), rootBounds(compound(compound(moved))));
    });

    it("includes the member's location in the component's location", () => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const component = doc.addChild(root, compound(shifted(cube(2), 7)), { location: { tz: 4 } });

        const location = doc.getLocation(component);
        [location[3], location[7], location[11]].forEach((value, i) => expect(value).toBeCloseTo([7, 0, 4][i]!, 9));
        doc.close();
    });

    it("places a member the document holds as an instance of that part", () => {
        const doc = kernel.createXCAFDocument();
        const solid = cube(2);
        const held = doc.addShape(solid);
        const root = emptyAssembly(doc);
        const component = doc.addChild(root, compound(shifted(solid, 7)));

        expect(doc.getReferredLabel(component)).toBe(held);
        doc.close();
    });

    it("keeps a compound the document holds as a part as that part", () => {
        const doc = kernel.createXCAFDocument();
        const wrapper = compound(cube(2));
        const held = doc.addShape(wrapper);
        const root = emptyAssembly(doc);

        expect(doc.getReferredLabel(doc.addChild(root, wrapper))).toBe(held);
        doc.close();
    });

    it("keeps a one-component sub-assembly's shape as that sub-assembly", () => {
        const doc = kernel.createXCAFDocument();
        const sub = doc.addShape(compound(cube(2)), { assembly: true });
        const root = emptyAssembly(doc);
        const component = doc.addChild(root, doc.getLabelInfo(sub).shapeHandle);

        expect(doc.getReferredLabel(component)).toBe(sub);
        doc.close();
    });

    it("makes a second instance when a part takes a compound around its own solid", () => {
        const doc = kernel.createXCAFDocument();
        const solid = cube(2);
        const part = doc.addShape(solid);
        doc.addChild(part, compound(shifted(solid, 5)));

        const children = doc.getChildren(part);
        expect(children).toHaveLength(2);
        const [own, added] = children.map((label: number) => doc.getReferredLabel(label));
        expect(added).toBe(own);
        expect(kernel.getVolume(doc.getLabelInfo(part).shapeHandle)).toBeCloseTo(16, 6);
        doc.close();
    });
});

/** A compound of two solids, rewritten as the compsolid BREP can describe. */
const compsolid = () => {
    const brep: string = kernel.toBREP(compound(cube(1), shifted(cube(1), 1)));
    return kernel.fromBREP(brep.replace(/^Co$/m, "CS"));
};

describe("XCAFDocument.addChild still splits", () => {
    const split: [string, () => number, number][] = [
        ["two solids", () => compound(cube(1), shifted(cube(2), 10)), 2],
        ["a nest of one solid", () => compound(compound(cube(1))), 1],
        ["a compound of one compsolid", () => compound(compsolid()), 1],
        ["an empty compound", () => compound(), 0],
    ];

    it.each(split)("%s into a sub-assembly", (_name, make, components) => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const sub = doc.getReferredLabel(doc.addChild(root, make()));

        expect(doc.getLabelInfo(sub).isAssembly).toBe(true);
        expect(doc.getChildren(sub)).toHaveLength(components);
        doc.close();
    });

    it("has a real compsolid to test with", () => {
        expect(kernel.getShapeType(compsolid())).toBe("compsolid");
    });
});
