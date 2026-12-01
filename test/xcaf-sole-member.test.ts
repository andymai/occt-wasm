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
    ["a cut", () => kernel.cut(cube(10), kernel.makeCylinder(2, 10))],
    ["a cut of a located solid", () => kernel.cut(shifted(cube(10), 5), shifted(kernel.makeCylinder(2, 10), 5))],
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
        const drilled = kernel.cut(cube(10), kernel.makeCylinder(2, 10));
        const first = doc.addChild(root, drilled, { color: COLOR });
        const second = doc.addChild(root, drilled, { color: OTHER, location: { ty: 40 } });

        expect(doc.getReferredLabel(second)).toBe(doc.getReferredLabel(first));
        const written = stepComponents(doc.exportSTEP());
        expect(written).toHaveLength(2);
        expectColor(written[0]!.color, COLOR);
        expectColor(written[1]!.color, OTHER);
        doc.close();
    });

    it("places a member the document holds as an instance of that part", () => {
        const doc = kernel.createXCAFDocument();
        const solid = cube(2);
        const held = doc.addShape(solid);
        const root = emptyAssembly(doc);
        const component = doc.addChild(root, compound(solid));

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
        doc.addChild(part, compound(solid), { location: { tx: 5 } });

        const children = doc.getChildren(part);
        expect(children).toHaveLength(2);
        const [own, added] = children.map((label: number) => doc.getReferredLabel(label));
        expect(added).toBe(own);
        expect(kernel.getVolume(doc.getLabelInfo(part).shapeHandle)).toBeCloseTo(16, 6);
        doc.close();
    });
});

// The document holds no label for the compound, so addShape would store its solid again.
describe("XCAFDocument.addShape with a compound that addChild placed", () => {
    const solids = (doc: any) => count(doc.exportSTEP(), "MANIFOLD_SOLID_BREP");
    const placedThen = (shape: number) => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const part = doc.getReferredLabel(doc.addChild(root, shape, { location: { ty: 40 } }));
        return { doc, root, part };
    };

    it.each([{}, { assembly: true }])("gives the part back, with options %o", (options) => {
        const drilled = kernel.cut(cube(10), kernel.makeCylinder(2, 10));
        const { doc, root, part } = placedThen(drilled);

        expect(doc.addShape(drilled, options)).toBe(part);
        expect(doc.getRoots()).toEqual([root]);
        expect(solids(doc)).toBe(1);
        doc.close();
    });

    it("adds a located root that shares the part when the compound is moved afterwards", () => {
        const drilled = kernel.cut(cube(10), kernel.makeCylinder(2, 10));
        const moved = shifted(drilled, 30);
        const { doc, part } = placedThen(drilled);
        const label = doc.addShape(moved);

        expect(doc.getReferredLabel(label)).toBe(part);
        expectSameBounds(doc.getLabelInfo(label).shapeHandle, moved);
        expect(solids(doc)).toBe(1);
        doc.close();
    });

    it("still finds the solid after its part gains a child", () => {
        const drilled = kernel.cut(cube(10), kernel.makeCylinder(2, 10));
        const { doc, root, part } = placedThen(drilled);
        doc.addChild(part, cube(1), { location: { tx: 50 } });
        const label = doc.addShape(drilled);

        expect(doc.getRoots()).toEqual([root]);
        expect(kernel.getVolume(doc.getLabelInfo(label).shapeHandle)).toBeCloseTo(kernel.getVolume(drilled), 6);
        expect(solids(doc)).toBe(2);
        doc.close();
    });

    it("gives the sub-assembly back for a compound that split because its member is located", () => {
        const wrapper = compound(shifted(cube(2), 3));
        const { doc, root, part } = placedThen(wrapper);

        expect(doc.addShape(wrapper)).toBe(part);
        expect(doc.getRoots()).toEqual([root]);
        doc.close();
    });

    // OCCT's split writes into the compound it is given, so another document that splits a
    // compound around this one changes it too.
    const splitElsewhere = (shape: number) => {
        const other = kernel.createXCAFDocument();
        other.addShape(compound(shape, cube(1)), { assembly: true });
        other.close();
    };

    it("finds the part after another document split a compound around it", () => {
        const drilled = kernel.cut(cube(10), kernel.makeCylinder(2, 10));
        const { doc, root, part } = placedThen(drilled);
        splitElsewhere(drilled);

        expect(doc.addShape(drilled)).toBe(part);
        expect(doc.getRoots()).toEqual([root]);
        doc.close();
    });

    it("places a part for a compound that another document split before", () => {
        const drilled = kernel.cut(cube(10), kernel.makeCylinder(2, 10));
        splitElsewhere(drilled);
        const { doc, part } = placedThen(drilled);

        expect(doc.getLabelInfo(part).isAssembly).toBe(false);
        doc.close();
    });

    it("treats a compound taken out of a split compound as unmoved", () => {
        const outer = compound(kernel.cut(cube(10), kernel.makeCylinder(2, 10)), cube(1));
        const other = kernel.createXCAFDocument();
        other.addShape(outer, { assembly: true });
        other.close();
        const [inner] = kernel.iterShapes(outer);
        const { doc, root, part } = placedThen(inner);

        expect(doc.getLabelInfo(part).isAssembly).toBe(false);
        expect(doc.addShape(inner)).toBe(part);
        expect(doc.getRoots()).toEqual([root]);
        doc.close();
    });

    // The two moves cancel, so only each location on its own shows them.
    it("keeps the split when the compound's move undoes its member's", () => {
        const wrapper = shifted(compound(shifted(cube(2), -10)), 10);
        const { doc } = placedThen(wrapper);

        expectSameBounds(doc.getLabelInfo(doc.addShape(wrapper)).shapeHandle, wrapper);
        doc.close();
    });

    it("keeps one document's compounds out of another", () => {
        const wrapper = compound(cube(2));
        placedThen(wrapper).doc.close();
        const doc = kernel.createXCAFDocument();

        expect(kernel.getShapeType(doc.getLabelInfo(doc.addShape(wrapper)).shapeHandle)).toBe("compound");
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
        ["a compound of one located solid", () => compound(shifted(cube(2), 3)), 1],
        ["a cut that misses a located solid", () => kernel.cut(shifted(cube(10), 5), kernel.makeCylinder(1, 10)), 1],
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

    // OCCT puts a located reference label between the component and the sub-assembly.
    it("a moved compound of one solid into a sub-assembly", () => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        const moved = doc.getReferredLabel(doc.addChild(root, shifted(compound(cube(2)), 3)));
        const sub = doc.getReferredLabel(moved);

        expect(doc.getLabelInfo(sub).isAssembly).toBe(true);
        expect(doc.getChildren(sub)).toHaveLength(1);
        doc.close();
    });

    it("has a real compsolid to test with", () => {
        expect(kernel.getShapeType(compsolid())).toBe("compsolid");
    });
});
