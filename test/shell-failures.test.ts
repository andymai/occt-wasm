/**
 * A shell that OCCT cannot build is an error that says why, or a shell built another way. An
 * inward shell deeper than the solid allows says the depth is too large, or the solid too thin. An
 * outward shell around a concave edge, which OCCT returns as the input with a result that is not
 * valid, is the offset of the solid less the solid, cut at the plane of each open face.
 */
/* eslint-disable @typescript-eslint/no-explicit-any */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

let kernel: any;
let JoinType: any;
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
    ({ JoinType, OcctErrorCode } = mod);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const TOLERANCE = 1e-6;
const point = (x: number, y: number, z = 0) => ({ x, y, z });

const flatFacesAt = (solid: number, z: number) =>
    kernel.getSubShapes(solid, "face").filter((f: number) => {
        const bounds = kernel.getBoundingBox(f);
        return Math.abs(bounds.zmin - z) < 1e-6 && Math.abs(bounds.zmax - z) < 1e-6;
    });

/** A prism of a polygon in the xy plane, `height` tall. */
const prism = (corners: number[][], height: number) => {
    const edges = corners.map(([x, y], i) => {
        const [nx, ny] = corners[(i + 1) % corners.length]!;
        return kernel.makeLineEdge(point(x!, y!), point(nx!, ny!));
    });
    return kernel.extrude(kernel.makeFace(kernel.makeWire(edges)), 0, 0, height);
};

// Two arms 10 wide: area 500, perimeter 120, five convex corners and one concave corner.
const L_CORNERS = [
    [0, 0],
    [30, 0],
    [30, 10],
    [10, 10],
    [10, 30],
    [0, 30],
];
const L_AREA = 500;
const L_PERIMETER = 120;
const L_HEIGHT = 10;
const lPrism = () => prism(L_CORNERS, L_HEIGHT);

/**
 * The shell grows outward by `t` and ends at the plane of the top face. Per slice of height: below
 * the base it is the whole outline offset by sqrt(t^2 - z^2), beside the walls it is the ring
 * around the outline. A rounded corner adds a quarter of a circle, a square one adds t^2, and
 * the concave corner takes t^2 back, where two arms' rings overlap.
 */
const outwardShellVolume = (t: number, join: "arc" | "intersection") => {
    const area = L_AREA;
    const perimeter = L_PERIMETER;
    if (join === "arc") {
        const corners = (5 * Math.PI) / 4 - 1;
        return (
            t * area +
            (Math.PI / 4) * perimeter * t * t +
            ((2 / 3) * corners * t ** 3) +
            L_HEIGHT * (perimeter * t + corners * t * t)
        );
    }
    return t * (area + perimeter * t + 4 * t * t) + L_HEIGHT * (perimeter * t + 4 * t * t);
};

describe("an inward shell deeper than the solid allows", () => {
    // The walls of a cylinder with radius 5 meet in the middle at thickness 5.
    const cylinder = () => kernel.makeCylinder(5, 20);

    it.each([
        [
            "shell",
            "the depth is too large for this solid",
            (solid: number, open: number[]) => kernel.shell(solid, open, 5, TOLERANCE),
        ],
        // OCCT reports success for this join, with a result that is no smaller than the solid.
        [
            "shellWithJoin",
            "the solid is too thin for this depth",
            (solid: number, open: number[]) => kernel.shell(solid, open, 5, TOLERANCE, JoinType.Intersection),
        ],
        [
            "shellWithHistory",
            "the depth is too large for this solid",
            (solid: number, open: number[]) => kernel.shellWithHistory(solid, open, 5, TOLERANCE, [], 1000),
        ],
    ])("%s says that %s", (operation, cause, call) => {
        const solid = cylinder();
        const open = flatFacesAt(solid, 20);
        expect(open).toHaveLength(1);

        let error: any;
        try {
            call(solid, open);
        } catch (e) {
            error = e;
        }
        expect(error?.operation).toBe(operation === "shellWithJoin" ? "shell" : operation);
        expect(error.message).toContain(`${operation}: operation failed, ${cause}`);
        expect(error.code).toBe(OcctErrorCode.ConstructionFailed);
    });

    it("shells the same solid at a thickness that leaves a cavity", () => {
        const solid = cylinder();
        const shell = kernel.shell(solid, flatFacesAt(solid, 20), 4.9, TOLERANCE);
        const cavity = Math.PI * (5 - 4.9) ** 2 * (20 - 4.9);
        expect(kernel.isValid(shell)).toBe(true);
        expect(kernel.getVolume(shell)).toBeCloseTo(Math.PI * 25 * 20 - cavity, 4);
    });
});

describe("an outward shell around a concave edge", () => {
    const thicknesses = [0.5, 1, 2, 4, 8];

    it.each(thicknesses)("rounds the corners at thickness %s, as the offset less the solid", (t) => {
        const solid = lPrism();
        const shell = kernel.shell(solid, flatFacesAt(solid, L_HEIGHT), -t, TOLERANCE);

        expect(kernel.isValid(shell)).toBe(true);
        expect(kernel.getShapeType(shell)).toBe("solid");
        expect(kernel.getVolume(shell)).toBeCloseTo(outwardShellVolume(t, "arc"), 4);
        const bounds = kernel.getBoundingBox(shell);
        expect(bounds.xmin).toBeCloseTo(-t, 6);
        expect(bounds.ymin).toBeCloseTo(-t, 6);
        expect(bounds.xmax).toBeCloseTo(30 + t, 6);
        expect(bounds.ymax).toBeCloseTo(30 + t, 6);
        expect(bounds.zmin).toBeCloseTo(-t, 6);
        expect(bounds.zmax).toBeCloseTo(L_HEIGHT, 6);
    });

    it.each(thicknesses)("keeps the corners sharp at thickness %s with an intersection join", (t) => {
        const solid = lPrism();
        const shell = kernel.shell(solid, flatFacesAt(solid, L_HEIGHT), -t, TOLERANCE, JoinType.Intersection);

        expect(kernel.isValid(shell)).toBe(true);
        expect(kernel.getVolume(shell)).toBeCloseTo(outwardShellVolume(t, "intersection"), 4);
    });

    it("leaves the input as it was", () => {
        const solid = lPrism();
        kernel.shell(solid, flatFacesAt(solid, L_HEIGHT), -2, TOLERANCE);

        expect(kernel.getVolume(solid)).toBeCloseTo(L_AREA * L_HEIGHT, 6);
        expect(kernel.isValid(solid)).toBe(true);
    });

    it("opens the bottom of the shell when the open face is the base", () => {
        const solid = lPrism();
        const shell = kernel.shell(solid, flatFacesAt(solid, 0), -2, TOLERANCE);

        expect(kernel.isValid(shell)).toBe(true);
        expect(kernel.getVolume(shell)).toBeCloseTo(outwardShellVolume(2, "arc"), 4);
        const bounds = kernel.getBoundingBox(shell);
        expect(bounds.zmin).toBeCloseTo(0, 6);
        expect(bounds.zmax).toBeCloseTo(L_HEIGHT + 2, 6);
    });

    it("still returns the OCCT shell where OCCT builds one", () => {
        const box = kernel.makeBox(30, 30, 10);
        const shell = kernel.shell(box, flatFacesAt(box, 10), -1, TOLERANCE);
        const expected = 900 + (Math.PI / 4) * 120 + (2 / 3) * Math.PI + 10 * (120 + Math.PI);

        expect(kernel.isValid(shell)).toBe(true);
        expect(kernel.getVolume(shell)).toBeCloseTo(expected, 4);
    });

    it("is an error when part of the solid reaches past the plane of the open face", () => {
        // The tall arm is 10 high, the short arm 5, and the open face is the top of the short arm.
        // OCCT builds this shell differently from one heap state to the next, so only the error
        // is certain.
        const solid = kernel.getSubShapes(
            kernel.fuse(kernel.makeBox(30, 10, 10), kernel.makeBox(10, 30, 5)),
            "solid",
        )[0];
        expect(() => kernel.shell(solid, flatFacesAt(solid, 5), -1, TOLERANCE)).toThrow(/^shell: (operation failed|Standard_\w+)/);
    });

    it("is not built when another face lies on the plane of the open face", () => {
        // Splitting the top in two leaves a face on the plane of the open face. Cutting away all
        // that lies past the plane would take the cap of the other arm with it.
        const split = kernel.split(lPrism(), [kernel.makeLineEdge(point(10, 0, L_HEIGHT), point(10, 10, L_HEIGHT))]);
        const solid = kernel.getSubShapes(split, "solid")[0];
        const open = flatFacesAt(solid, L_HEIGHT).filter((f: number) => kernel.getBoundingBox(f).xmax <= 10 + 1e-6);
        expect(open).toHaveLength(1);

        let shell: number | undefined;
        try {
            shell = kernel.shell(solid, open, -1, TOLERANCE);
        } catch (e: any) {
            expect(e.message).toMatch(/^shell: (operation failed|Standard_\w+)/);
        }
        if (shell !== undefined) {
            // OCCT built it. The arm that stays closed keeps its cap.
            const cap = kernel.common(shell, kernel.makeBoxFromCorners(point(10, -2, L_HEIGHT), point(32, 10, L_HEIGHT + 2)));
            expect(kernel.getVolume(cap)).toBeGreaterThan(100);
        }
    });

    it("is an error for the history variant, which has no history to give", () => {
        const solid = lPrism();
        expect(() =>
            kernel.shellWithHistory(solid, flatFacesAt(solid, L_HEIGHT), -1, TOLERANCE, [], 1000),
        ).toThrow(/shellWithHistory: operation failed, the result is not a valid solid/);
    });
});
