/**
 * An XCAF assembly stores a compound of its components. The kernel rebuilds
 * those compounds when something reads them, not after every added component,
 * and rebuilds only the ones that changed. A missed rebuild shows here as a
 * missing component; a needless one as a sub-assembly that got copied.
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

const cube = (side: number) => kernel.makeBox(side, side, side);
const volumeOf = (doc: any, label: number) => kernel.getVolume(doc.getLabelInfo(label).shapeHandle);
const emptyAssembly = (doc: any) => doc.addShape(kernel.makeCompound([]), { assembly: true });

/** A root assembly that places a sub-assembly holding one cube of volume 1. */
function nested() {
    const doc = kernel.createXCAFDocument();
    const compound = kernel.makeCompound([cube(1)]);
    const sub = doc.addShape(compound, { assembly: true });
    const root = emptyAssembly(doc);
    doc.addChild(root, doc.getLabelInfo(sub).shapeHandle, { location: { tx: 10 } });
    return { doc, compound, sub, root };
}

describe("XCAF assemblies after components are added", () => {
    it("reads a parent with every component, also after an earlier read", () => {
        const doc = kernel.createXCAFDocument();
        const root = emptyAssembly(doc);
        doc.addChild(root, cube(1));
        expect(volumeOf(doc, root)).toBeCloseTo(1, 6);
        doc.addChild(root, cube(2), { location: { tx: 10 } });
        doc.addChild(root, cube(3), { location: { tx: 20 } });
        expect(volumeOf(doc, root)).toBeCloseTo(36, 6);
        doc.close();
    });

    it("carries a change in a sub-assembly up to every assembly above it", () => {
        const { doc, sub, root } = nested();
        doc.addChild(sub, cube(2), { location: { tx: 5 } });
        expect(volumeOf(doc, root)).toBeCloseTo(9, 6);
        expect(volumeOf(doc, doc.getChildren(root)[0])).toBeCloseTo(9, 6);
        doc.close();
    });

    it("writes every component to STEP and GLB with no read in between", () => {
        const { doc, sub } = nested();
        const before = doc.exportGLTF({ linearDeflection: 0.5 }).length;
        doc.addChild(sub, cube(2), { location: { tx: 5 } });

        const imported = kernel.importStep(doc.exportSTEP());
        expect(kernel.getVolume(imported)).toBeCloseTo(9, 6);
        expect(doc.exportGLTF({ linearDeflection: 0.5 }).length).toBeGreaterThan(before);
        doc.close();
    });

    it("places a changed sub-assembly by its current shape as the same label", () => {
        const { doc, sub, root } = nested();
        doc.addChild(sub, cube(2), { location: { tx: 5 } });
        const again = doc.addChild(root, doc.getLabelInfo(sub).shapeHandle, { location: { tx: 30 } });
        expect(doc.getReferredLabel(again)).toBe(sub);
        expect(volumeOf(doc, root)).toBeCloseTo(18, 6);
        doc.close();
    });

    // A located shape is placed through a reference to a reference, which OCCT's own
    // UpdateAssemblies does not walk past: the export silently lost later components.
    it("keeps a sub-assembly current when a located shape placed it", () => {
        const doc = kernel.createXCAFDocument();
        const sub = doc.addShape(kernel.makeCompound([cube(1)]), { assembly: true });
        const root = emptyAssembly(doc);
        const moved = kernel.located(doc.getLabelInfo(sub).shapeHandle, [1, 0, 0, 10, 0, 1, 0, 0, 0, 0, 1, 0]);
        doc.addChild(root, moved);
        doc.addChild(sub, cube(2), { location: { tx: 5 } });

        expect(kernel.getVolume(kernel.importStep(doc.exportSTEP()))).toBeCloseTo(9, 6);
        expect(volumeOf(doc, sub)).toBeCloseTo(9, 6);
        expect(volumeOf(doc, root)).toBeCloseTo(9, 6);
        doc.close();
    });

    // Placing a shape rewrites its empty locations in place, which OCCT's own update
    // read as a change. It then replaced the sub-assembly's compound, so the same
    // handle placed again no longer matched and became a detached copy.
    it("places one handle of a sub-assembly several times as that sub-assembly", () => {
        const doc = kernel.createXCAFDocument();
        // A part that gains a child keeps its geometry as a component with an empty location.
        const sub = doc.addShape(cube(1));
        doc.addChild(sub, cube(2), { location: { tx: 5 } });
        const root = emptyAssembly(doc);
        const handle = doc.getLabelInfo(sub).shapeHandle;
        const placed = [10, 20, 30].map((tx) => doc.addChild(root, handle, { location: { ty: tx } }));

        expect(placed.map((label) => doc.getReferredLabel(label))).toEqual([sub, sub, sub]);
        doc.addChild(sub, cube(3), { location: { tx: 20 } });
        expect(volumeOf(doc, root)).toBeCloseTo(3 * 36, 6);
        doc.close();
    });

    // The compound a sub-assembly was made from no longer describes it once it
    // gains a component, so placing that compound again makes a separate copy.
    it("does not reuse a changed sub-assembly for the compound it was made from", () => {
        const { doc, compound, sub, root } = nested();
        doc.addChild(sub, cube(2), { location: { tx: 5 } });
        const copy = doc.addChild(root, compound, { location: { tx: 30 } });
        expect(doc.getReferredLabel(copy)).not.toBe(sub);
        expect(volumeOf(doc, copy)).toBeCloseTo(1, 6);
        doc.close();
    });

    // The new compound is unknown, so AddShape goes on to look its member up.
    it("does not reuse a changed sub-assembly inside a new compound around its old one", () => {
        const { doc, compound, sub, root } = nested();
        doc.addChild(sub, cube(2), { location: { tx: 5 } });
        const wrapper = doc.addChild(root, kernel.makeCompound([compound]), { location: { ty: 30 } });
        const [member] = doc.getChildren(doc.getReferredLabel(wrapper));
        expect(doc.getReferredLabel(member)).not.toBe(sub);
        expect(volumeOf(doc, wrapper)).toBeCloseTo(1, 6);
        doc.close();
    });

    it("reads one sub-assembly, then the assemblies above it, with every component", () => {
        const { doc, sub, root } = nested();
        const top = emptyAssembly(doc);
        doc.addChild(top, doc.getLabelInfo(root).shapeHandle, { location: { tz: 40 } });
        doc.addChild(sub, cube(2), { location: { tx: 5 } });

        expect(volumeOf(doc, sub)).toBeCloseTo(9, 6);
        expect(volumeOf(doc, top)).toBeCloseTo(9, 6);
        doc.addChild(sub, cube(3), { location: { tx: 20 } });
        expect(volumeOf(doc, sub)).toBeCloseTo(36, 6);
        expect(kernel.getVolume(kernel.importStep(doc.exportSTEP()))).toBeCloseTo(36, 6);
        expect(volumeOf(doc, top)).toBeCloseTo(36, 6);
        doc.close();
    });

    it("does not hand a changed assembly back from addShape for its old compound", () => {
        const { doc, compound, sub } = nested();
        doc.addChild(sub, cube(2), { location: { tx: 5 } });
        const label = doc.addShape(compound);
        expect(label).not.toBe(sub);
        expect(volumeOf(doc, label)).toBeCloseTo(1, 6);
        doc.close();
    });

});

// A rebuild after every add makes N adds cost N squared: four times the
// components then take about sixteen times as long, against about four when
// the adds are linear. The bound sits between, clear of timer noise.
describe("XCAF component adds stay linear", () => {
    const at = (tx: number) => ({ location: { tx } });
    /** Reads a label's shape, as a caller that wants its name would, and drops the handle. */
    const read = (doc: any, label: number) => kernel.release(doc.getLabelInfo(label).shapeHandle);

    type Step = (doc: any, root: number, i: number) => void;
    const loops: [string, () => Step][] = [
        [
            "one part placed many times",
            () => {
                const part = cube(1);
                return (doc, root, i) => doc.addChild(root, part, at(2 * i));
            },
        ],
        [
            "a one-solid compound placed many times",
            () => {
                const part = kernel.makeCompound([cube(1)]);
                return (doc, root, i) => doc.addChild(root, part, at(2 * i));
            },
        ],
        [
            "a read of each new component",
            () => {
                const part = cube(1);
                return (doc, root, i) => read(doc, doc.addChild(root, part, at(2 * i)));
            },
        ],
        [
            "a sub-assembly filled, read and placed each time",
            () => {
                const part = cube(1);
                return (doc, root, i) => {
                    const sub = emptyAssembly(doc);
                    doc.addChild(sub, part);
                    const { shapeHandle } = doc.getLabelInfo(sub);
                    doc.addChild(root, shapeHandle, at(2 * i));
                    kernel.release(shapeHandle);
                };
            },
        ],
    ];

    it.each(loops)("with %s", (_name, setUp) => {
        const step = setUp();
        const seconds = (count: number) => {
            const doc = kernel.createXCAFDocument();
            const root = emptyAssembly(doc);
            const start = performance.now();
            for (let i = 0; i < count; i++) {
                step(doc, root, i);
            }
            const elapsed = performance.now() - start;
            doc.close();
            return elapsed;
        };
        const best = (count: number) => Math.min(seconds(count), seconds(count), seconds(count));

        best(500);
        expect(best(4000) / best(1000)).toBeLessThan(9);
    }, 120_000);
});
