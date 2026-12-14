/**
 * An arc join offset of a filleted body whose fillet faces are B-splines. The
 * offset of such a face can have a degenerated edge of its own, which OCCT took
 * for the offset of a cone's apex once the offset spread it past 1e-5.
 *
 * The body is convex, so the offset at distance d has the volume of the
 * Steiner formula, V + S d + M d² + 4/3 π d³. M comes from the offset at 0.5.
 * The volumes come from meshes with a fine angular deflection: the exact
 * volume of an offset of B-spline faces takes seconds.
 */
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { OcctKernel, type OcctModuleFactory, type ShapeHandle } from "../ts/src/index.ts";

const __dirname = dirname(fileURLToPath(import.meta.url));
const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");

let kernel: OcctKernel;

beforeAll(async () => {
    const createModule = ((await import(jsPath)) as { default: OcctModuleFactory }).default;
    kernel = await OcctKernel.init({ createModule, wasm: wasmPath });
}, 30_000);

afterEach(() => kernel.releaseAll());

afterAll(() => {
    kernel?.[Symbol.dispose]();
});

/**
 * A frustum (radius 20 to 6, height 20) cut by a plane that tilts by `tilt`
 * along x, with its curved edges filleted by 1. A tilt of 1.5 makes the
 * section with the cone a hyperbola, and 0.5 an ellipse.
 */
function filletedFrustum(tilt: number): ShapeHandle {
    const length = Math.hypot(tilt, 1);
    const cut = kernel.cut(
        kernel.makeCone(20, 6, 20),
        kernel.halfSpace({ x: 0, y: 0, z: 15 }, { x: tilt / length, y: 0, z: 1 / length }),
    );
    const solid = kernel.getSubShapes(cut, "solid")[0] as ShapeHandle;
    const curved = kernel.getSubShapes(solid, "edge").filter((e) => kernel.curveType(e) !== "line");
    return kernel.getSubShapes(kernel.fillet(solid, curved, 1), "solid")[0] as ShapeHandle;
}

function meshVolume(shape: ShapeHandle): number {
    const { positions: p, indices } = kernel.meshShape(shape, { angularDeflection: 0.05 });
    let sum = 0;
    for (let i = 0; i < indices.length; i += 3) {
        const [a, b, c] = [indices[i]! * 3, indices[i + 1]! * 3, indices[i + 2]! * 3];
        sum += p[a]! * (p[b + 1]! * p[c + 2]! - p[b + 2]! * p[c + 1]!)
            - p[a + 1]! * (p[b]! * p[c + 2]! - p[b + 2]! * p[c]!)
            + p[a + 2]! * (p[b]! * p[c + 1]! - p[b + 1]! * p[c]!);
    }
    return sum / 6;
}

describe("an arc join offset of a filleted frustum", () => {
    it.each([
        [1.5, 0.6],
        [1.5, 1.0],
        [1.5, 1.8],
        [0.5, 1.8],
    ])("with a tilt of %s has the volume of the Steiner formula at %s", (tilt, distance) => {
        const body = filletedFrustum(tilt);
        const volume = meshVolume(body);
        const area = kernel.getSurfaceArea(body);
        const cubic = (d: number) => (4 / 3) * Math.PI * d ** 3;
        const half = 0.5;
        const meanTerm = (meshVolume(kernel.offset(body, half, 1e-3)) - volume - area * half - cubic(half)) / half ** 2;

        const offset = kernel.offset(body, distance, 1e-3);
        expect(kernel.isValid(offset)).toBe(true);
        const expected = volume + area * distance + meanTerm * distance ** 2 + cubic(distance);
        expect(Math.abs(meshVolume(offset) - expected)).toBeLessThan(1e-3 * expected);
    });
});
