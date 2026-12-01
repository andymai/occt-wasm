/**
 * XCAFDocument.setLengthUnit declares the unit a document's numbers are in. The
 * STEP and glTF writers read it; no shape is scaled in the document.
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

/** A document with one cube of side `side`, placed 10 of its units along X. */
function cubeDocument(side: number, unit?: string) {
    const doc = kernel.createXCAFDocument();
    if (unit !== undefined) doc.setLengthUnit(unit);
    const root = doc.addShape(kernel.makeCompound([]), { assembly: true });
    doc.addChild(root, kernel.makeBox(side, side, side), { location: { tx: 10 } });
    return doc;
}

const fileUnit = (step: string) => {
    if (/CONVERSION_BASED_UNIT\s*\(\s*'INCH'/i.test(step)) return "inch";
    if (/SI_UNIT\s*\(\s*\.MILLI\.\s*,\s*\.METRE\./.test(step)) return "mm";
    if (/SI_UNIT\s*\(\s*\$\s*,\s*\.METRE\./.test(step)) return "m";
    return "other";
};
/** The largest coordinate written in the file, in the file's own unit. */
const largestPoint = (step: string) =>
    Math.max(
        ...[...step.matchAll(/CARTESIAN_POINT\('[^']*',\(([^)]*)\)\)/g)].flatMap((m) =>
            m[1]!.split(",").map((v) => Math.abs(Number(v))),
        ),
    );
/** The extent of an imported file along X. The kernel reads every file into millimeters. */
const importedWidth = (step: string) => kernel.getBoundingBox(kernel.importStep(step)).xmax;
/** The largest vertex coordinate in a GLB, node translations applied (the cube is only moved). */
function glbReach(bytes: Uint8Array): number {
    const view = new DataView(bytes.buffer, bytes.byteOffset);
    const json = JSON.parse(new TextDecoder().decode(bytes.subarray(20, 20 + view.getUint32(12, true))));
    const reach = json.accessors.filter((a: any) => a.max?.length === 3).flatMap((a: any) => a.max);
    const shifts = (json.nodes ?? []).flatMap((n: any) => n.translation ?? n.matrix?.slice(12, 15) ?? [0]);
    return Math.max(...reach) + Math.max(0, ...shifts);
}

describe("XCAFDocument.setLengthUnit", () => {
    it("writes STEP in the declared unit without scaling a number", () => {
        const doc = cubeDocument(1, "inch");
        const step = doc.exportSTEP();
        expect(fileUnit(step)).toBe("inch");
        expect(largestPoint(step)).toBeCloseTo(10, 9);
        expect(importedWidth(step)).toBeCloseTo(11 * 25.4, 6);
        expect(kernel.getVolume(kernel.importStep(step))).toBeCloseTo(25.4 ** 3, 4);
        doc.close();
    });

    it("converts from the declared unit when an export names another", () => {
        const doc = cubeDocument(1, "inch");
        const step = doc.exportSTEP({ unit: "mm" });
        expect(fileUnit(step)).toBe("mm");
        expect(largestPoint(step)).toBeCloseTo(254, 9);
        expect(importedWidth(step)).toBeCloseTo(11 * 25.4, 6);
        doc.close();
    });

    it("keeps the declared unit when an export names only a schema", () => {
        const doc = cubeDocument(1, "inch");
        const step = doc.exportSTEP({ schema: "AP242" });
        expect(fileUnit(step)).toBe("inch");
        expect(largestPoint(step)).toBeCloseTo(10, 9);
        doc.close();
    });

    it("takes the unit declared last, also after shapes are added", () => {
        const doc = cubeDocument(1);
        doc.setLengthUnit("inch");
        doc.setLengthUnit("m");
        const step = doc.exportSTEP();
        expect(fileUnit(step)).toBe("m");
        expect(importedWidth(step)).toBeCloseTo(11_000, 4);
        doc.close();
    });

    it("writes millimeters, unscaled, for a document that declares nothing", () => {
        const doc = cubeDocument(1000);
        const step = doc.exportSTEP();
        expect(fileUnit(step)).toBe("mm");
        expect(importedWidth(step)).toBeCloseTo(1010, 6);
        // The glTF writer converts nothing without a declared unit.
        expect(glbReach(doc.exportGLTF())).toBeCloseTo(1010, 3);
        doc.close();
    });

    it.each([
        ["mm", 1000, 1.01],
        ["inch", 1, 11 * 0.0254],
        ["m", 1, 11],
    ])("writes a GLB in meters from a document declared in %s", (unit, side, meters) => {
        const doc = cubeDocument(side, unit);
        expect(glbReach(doc.exportGLTF())).toBeCloseTo(meters, 5);
        doc.close();
    });

    // The STEP writer keeps settings for the whole process.
    it("leaves later exports and imports in their own units", () => {
        const inches = cubeDocument(1, "inch");
        inches.exportSTEP();
        inches.exportGLTF();

        const plain = kernel.exportStep(kernel.makeBox(10, 10, 10));
        expect(fileUnit(plain)).toBe("mm");
        expect(importedWidth(plain)).toBeCloseTo(10, 6);
        const other = cubeDocument(5);
        const step = other.exportSTEP();
        expect(fileUnit(step)).toBe("mm");
        expect(importedWidth(step)).toBeCloseTo(15, 6);
        expect(fileUnit(inches.exportSTEP())).toBe("inch");
        inches.close();
        other.close();
    });

    it("exports an imported document at its true size", () => {
        const source = cubeDocument(1, "inch");
        const imported = kernel.importXCAFFromSTEP(source.exportSTEP());
        const step = imported.exportSTEP();
        expect(fileUnit(step)).toBe("mm");
        expect(importedWidth(step)).toBeCloseTo(11 * 25.4, 6);
        expect(glbReach(imported.exportGLTF())).toBeCloseTo(11 * 0.0254, 5);
        source.close();
        imported.close();
    });

    it("refuses a unit it does not know, and keeps the one it had", () => {
        const doc = cubeDocument(1, "inch");
        expect(() => doc.setLengthUnit("furlong")).toThrow(/unknown length unit|expected mm/i);
        expect(fileUnit(doc.exportSTEP())).toBe("inch");
        doc.close();
    });
});
