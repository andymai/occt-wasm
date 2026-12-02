/**
 * XCAFDocument.exportGLTF's writer options: the unit the GLB is written in,
 * how nodes and meshes are named, and forced UV export. Without them the GLB
 * is what the writer's defaults produce.
 */
/* eslint-disable @typescript-eslint/no-explicit-any */
import { describe, it, expect, beforeAll, beforeEach, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

let kernel: any;
let OcctErrorCode: any;

beforeAll(async () => {
    const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
    const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");
    const createModule = (await import(jsPath)).default;
    const Module = await createModule({
        locateFile: (p: string) => (p.endsWith(".wasm") ? wasmPath : p),
    });
    const mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    kernel = new (mod.OcctKernel as any)(Module);
    OcctErrorCode = mod.OcctErrorCode;
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

/**
 * A housing with one gear placed in it. The gear's product is "gear" and its
 * instance, the component that places it, "gear-1".
 */
function gearAssembly() {
    const doc = kernel.createXCAFDocument();
    doc.setLengthUnit("mm");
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
    let doc: any;
    beforeEach(() => {
        doc = gearAssembly();
    });
    afterEach(() => doc.close());

    it("writes the same GLB as before when the options name the writer's defaults", () => {
        const plain = doc.exportGLTF();
        const explicit = doc.exportGLTF({
            unit: "m",
            nodeNameFormat: "instanceOrProduct",
            meshNameFormat: "product",
            forceUVExport: false,
        });
        expect(explicit).toEqual(plain);
    });

    it.each([
        ["mm", 2000],
        ["m", 2],
        ["inch", 2000 / 25.4],
    ])("writes the GLB in %s", (unit, reach) => {
        expect(glbReach(doc.exportGLTF({ unit: unit as any }))).toBeCloseTo(reach, 3);
    });

    it("names nodes after their instance and meshes after their product by default", () => {
        const plain = doc.exportGLTF();
        expect(nodeNames(plain)).toEqual(["housing", "housing", "gear-1"]);
        expect(meshNames(plain)).toEqual(["housing", "gear"]);
    });

    it.each([
        ["product", ["housing", "housing", "gear"], ["housing", "gear"]],
        ["instance", ["housing", "housing", "gear-1"], ["housing", "gear-1"]],
        ["instanceOrProduct", ["housing", "housing", "gear-1"], ["housing", "gear-1"]],
        ["productOrInstance", ["housing", "housing", "gear"], ["housing", "gear"]],
        ["productAndInstance", ["housing", "housing", "gear [gear-1]"], ["housing", "gear [gear-1]"]],
    ])("names nodes and meshes as %s", (format, nodes, meshes) => {
        const glb = doc.exportGLTF({ nodeNameFormat: format as any, meshNameFormat: format as any });
        expect(nodeNames(glb)).toEqual(nodes);
        expect(meshNames(glb)).toEqual(meshes);
    });

    it.each([
        ["product", ["", "washer"]],
        ["instance", ["bolt-1", ""]],
        ["instanceOrProduct", ["bolt-1", "washer"]],
        ["productOrInstance", ["bolt-1", "washer"]],
    ])("falls back between an empty instance and product name as %s does", (format, names) => {
        const parts = kernel.createXCAFDocument();
        parts.setLengthUnit("mm");
        const root = parts.addShape(kernel.makeBox(1000, 1000, 1000), { name: "housing" });
        const bolt = parts.addChild(root, kernel.makeBox(10, 10, 10), { name: "bolt-1" });
        parts.setName(parts.getReferredLabel(bolt), "");
        const washer = parts.addChild(root, kernel.makeBox(20, 20, 2));
        parts.setName(washer, "");
        parts.setName(parts.getReferredLabel(washer), "washer");
        const glb = parts.exportGLTF({ nodeNameFormat: format as any });
        expect(nodeNames(glb).slice(2).map((name) => name ?? "")).toEqual(names);
        parts.close();
    });

    it("writes no names with empty", () => {
        const glb = doc.exportGLTF({ nodeNameFormat: "empty", meshNameFormat: "empty" });
        expect(nodeNames(glb)).toHaveLength(3);
        expect(meshNames(glb)).toHaveLength(2);
        expect([...nodeNames(glb), ...meshNames(glb)].every((name) => !name)).toBe(true);
    });

    it("adds the OCAF entry of the label with productAndInstanceAndOcaf", () => {
        const glb = doc.exportGLTF({ nodeNameFormat: "productAndInstanceAndOcaf" });
        expect(nodeNames(glb)).toEqual([
            expect.stringMatching(/^housing \[[\d:]+\]$/),
            expect.stringMatching(/^housing \[[\d:]+\]$/),
            expect.stringMatching(/^gear \[gear-1\] \[[\d:]+\]$/),
        ]);
    });

    it("matches option names in any case", () => {
        const glb = doc.exportGLTF({ unit: "MM", nodeNameFormat: "PRODUCTANDINSTANCE" } as any);
        expect(nodeNames(glb)).toContain("gear [gear-1]");
        expect(glbReach(glb)).toBeCloseTo(2000, 3);
    });

    it("leaves the options that are not set at their defaults", () => {
        const plain = doc.exportGLTF();
        const others = (glb: Uint8Array) => ({
            nodes: nodeNames(glb),
            meshes: meshNames(glb),
            reach: glbReach(glb),
            uvs: hasUVs(glb),
        });
        const expected = others(plain);
        expect(others(doc.exportGLTF({ forceUVExport: true }))).toEqual({ ...expected, uvs: true });
        expect(others(doc.exportGLTF({ unit: "mm" }))).toEqual({ ...expected, reach: 2000 });
        expect(others(doc.exportGLTF({ meshNameFormat: "instance" }))).toEqual({
            ...expected,
            meshes: ["housing", "gear-1"],
        });
    });

    it("leaves later exports without options unchanged", () => {
        const before = doc.exportGLTF();
        doc.exportGLTF({ unit: "mm", nodeNameFormat: "empty", meshNameFormat: "empty", forceUVExport: true });
        expect(doc.exportGLTF()).toEqual(before);
    });

    it("takes the options after the legacy fs argument", () => {
        const fs = { readFile: () => undefined, unlink: () => undefined } as any;
        expect(doc.exportGLTF(fs, { unit: "mm" })).toEqual(doc.exportGLTF({ unit: "mm" }));
    });

    it("writes a document that declares no unit as it is, whatever unit is asked for", () => {
        const bare = kernel.createXCAFDocument();
        bare.addShape(kernel.makeBox(1000, 1000, 1000), { name: "housing" });
        const plain = bare.exportGLTF();
        expect(glbReach(plain)).toBeCloseTo(1000, 3);
        expect(bare.exportGLTF({ unit: "inch" })).toEqual(plain);
        expect(bare.exportGLTF({ unit: "mm" })).toEqual(plain);
        bare.close();
    });

    it("writes texture coordinates for untextured parts only when asked to", () => {
        expect(hasUVs(doc.exportGLTF())).toBe(false);
        expect(hasUVs(doc.exportGLTF({ forceUVExport: true }))).toBe(true);
    });

    it.each([
        [{ nodeNameFormat: "productAndOcaf" }, /unknown glTF name format 'productAndOcaf'/],
        [{ meshNameFormat: "part" }, /unknown glTF name format 'part'/],
        [{ unit: "furlong" }, /unknown length unit 'furlong'/],
    ])("rejects an unknown option value: %o", (options, message) => {
        let error: any;
        try {
            doc.exportGLTF(options as any);
        } catch (e) {
            error = e;
        }
        expect(error?.message).toMatch(message);
        expect(error?.operation).toBe("xcafExportGLBWithOptions");
        expect(error?.code).toBe(OcctErrorCode.ImportExportFailed);
        expect(error?.message).not.toMatch(/xcafExportGLBWithOptions: xcafExportGLBWithOptions/);
    });
});
