/**
 * XCAFDocument.exportGLTF's writer options: the unit the GLB is written in,
 * how nodes and meshes are named, and forced UV export. Without them the GLB
 * is what the writer's defaults produce.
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

/**
 * A housing with one gear placed in it. The gear's product is "gear" and its
 * instance, the component that places it, "gear-1".
 */
function gearAssembly(unit?: string) {
    const doc = kernel.createXCAFDocument();
    if (unit !== undefined) doc.setLengthUnit(unit);
    const root = doc.addShape(kernel.makeBox(1000, 1000, 1000), { name: "housing" });
    const component = doc.addChild(root, kernel.makeCylinder(100, 200), {
        name: "gear-1",
        location: { tx: 1000 },
    });
    doc.setName(doc.getReferredLabel(component), "gear");
    return doc;
}

/** The JSON chunk of a GLB. */
function glbJson(bytes: Uint8Array): any {
    const view = new DataView(bytes.buffer, bytes.byteOffset);
    return JSON.parse(new TextDecoder().decode(bytes.subarray(20, 20 + view.getUint32(12, true))));
}

/**
 * The largest local vertex coordinate plus the largest node translation. It
 * is not the true bounding extent, but it scales with the output unit, which
 * is all these tests compare.
 */
function glbReach(bytes: Uint8Array): number {
    const json = glbJson(bytes);
    const reach = json.accessors.filter((a: any) => a.max?.length === 3).flatMap((a: any) => a.max);
    const shifts = (json.nodes ?? []).flatMap((n: any) => n.translation ?? n.matrix?.slice(12, 15) ?? [0]);
    return Math.max(...reach) + Math.max(0, ...shifts);
}

const nodeNames = (bytes: Uint8Array): string[] => (glbJson(bytes).nodes ?? []).map((n: any) => n.name);
const meshNames = (bytes: Uint8Array): string[] => (glbJson(bytes).meshes ?? []).map((m: any) => m.name);
const hasUVs = (bytes: Uint8Array): boolean =>
    (glbJson(bytes).meshes ?? []).some((m: any) =>
        m.primitives.some((p: any) => p.attributes.TEXCOORD_0 !== undefined),
    );

describe("XCAFDocument.exportGLTF options", () => {
    it("writes the same GLB as before when the options name the writer's defaults", () => {
        const doc = gearAssembly("mm");
        const plain = doc.exportGLTF();
        const explicit = doc.exportGLTF({
            unit: "m",
            nodeNameFormat: "instanceOrProduct",
            meshNameFormat: "product",
            forceUVExport: false,
        });
        expect(explicit).toEqual(plain);
        doc.close();
    });

    it.each([
        ["mm", 2000],
        ["m", 2],
        ["inch", 2000 / 25.4],
    ])("writes the GLB in %s", (unit, reach) => {
        const doc = gearAssembly("mm");
        expect(glbReach(doc.exportGLTF({ unit: unit as any }))).toBeCloseTo(reach, 3);
        doc.close();
    });

    it("names nodes and meshes in the formats asked for", () => {
        const doc = gearAssembly("mm");
        const plain = doc.exportGLTF();
        expect(nodeNames(plain)).toContain("gear-1");
        expect(nodeNames(plain)).not.toContain("gear [gear-1]");
        expect(meshNames(plain)).toContain("gear");

        const named = doc.exportGLTF({ nodeNameFormat: "productAndInstance", meshNameFormat: "empty" });
        expect(nodeNames(named)).toContain("gear [gear-1]");
        expect(meshNames(named)).toHaveLength(meshNames(plain).length);
        expect(meshNames(named).length).toBeGreaterThan(0);
        expect(meshNames(named).every((name) => !name)).toBe(true);
        doc.close();
    });

    it("writes texture coordinates for untextured parts only when asked to", () => {
        const doc = gearAssembly("mm");
        expect(hasUVs(doc.exportGLTF())).toBe(false);
        expect(hasUVs(doc.exportGLTF({ forceUVExport: true }))).toBe(true);
        doc.close();
    });

    it.each([
        [{ nodeNameFormat: "productAndOcaf" }, /unknown glTF name format 'productAndOcaf'/],
        [{ meshNameFormat: "part" }, /unknown glTF name format 'part'/],
        [{ unit: "furlong" }, /unknown length unit 'furlong'/],
    ])("rejects an unknown option value: %o", (options, message) => {
        const doc = gearAssembly("mm");
        let error: any;
        try {
            doc.exportGLTF(options as any);
        } catch (e) {
            error = e;
        }
        expect(error?.message).toMatch(message);
        expect(error?.operation).toBe("xcafExportGLBWithOptions");
        expect(error?.message).not.toMatch(/xcafExportGLBWithOptions: xcafExportGLBWithOptions/);
        doc.close();
    });
});
