import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { OcctKernel, type OcctModuleFactory, type ShapeHandle, type Vec3 } from "../ts/src/index.ts";

const __dirname = dirname(fileURLToPath(import.meta.url));
const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");

let kernel: OcctKernel;

beforeAll(async () => {
    const createModule = ((await import(jsPath)) as { default: OcctModuleFactory }).default;
    kernel = await OcctKernel.init({ createModule, wasm: wasmPath });
}, 30_000);
afterEach(() => kernel.releaseAll());
afterAll(() => kernel?.[Symbol.dispose]());

const apart = (a: Vec3, b: Vec3): number => Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);

describe("closestPoints", () => {
    it.each([
        [11.00771, 10], [11.00771, 92.145], [12, 10], [30, 10], [30, 200],
    ])("cylinders of radius 5 and 6 at a distance of %d and an angle of %d", (distance, degrees) => {
        const angle = (degrees * Math.PI) / 180;
        const [x, y] = [Math.cos(angle), Math.sin(angle)];
        const other = kernel.translate(kernel.makeCylinder(6, 10), distance * x, distance * y, 0);
        const found = kernel.closestPoints(kernel.makeCylinder(5, 10), other);

        expect(found.distance).toBeCloseTo(distance - 11, 6);
        expect(apart(found.pointOnA, found.pointOnB)).toBeCloseTo(found.distance, 6);
        expect(found.pointOnA.x).toBeCloseTo(5 * x, 4);
        expect(found.pointOnA.y).toBeCloseTo(5 * y, 4);
        expect(found.pointOnB.x).toBeCloseTo((distance - 6) * x, 4);
        expect(found.pointOnB.y).toBeCloseTo((distance - 6) * y, 4);
    });

    // The distance to the center of a ball, minus its radius, is the right distance to the ball.
    const expectRightDistance = (shape: ShapeHandle, radius: number, x: number, y: number, z: number): void => {
        const ball = kernel.translate(kernel.makeSphere(radius), x, y, z);
        const expected = kernel.distanceBetween(shape, kernel.makeVertex(x, y, z)) - radius;
        for (const [a, b] of [[shape, ball], [ball, shape]] as const) {
            const found = kernel.closestPoints(a, b);
            expect(kernel.distanceBetween(a, b)).toBeCloseTo(expected, 6);
            expect(found.distance).toBeCloseTo(expected, 6);
            expect(apart(found.pointOnA, found.pointOnB)).toBeCloseTo(expected, 6);
            for (const [{ x, y, z }, surface] of [[found.pointOnA, a], [found.pointOnB, b]] as const) {
                expect(kernel.distanceBetween(kernel.makeCompound([surface]), kernel.makeVertex(x, y, z))).toBeCloseTo(0, 6);
            }
        }
    };

    it.each([3.5, 4, 4.5, 5])("loft through a circle of radius %d and a ball next to its seam", (radius) => {
        const circle = (r: number, z: number): ShapeHandle =>
            kernel.makeWire([kernel.makeCircleEdge({ x: 0, y: 0, z }, { x: 0, y: 0, z: 1 }, r)]);
        const loft = kernel.loft([circle(3, 0), circle(radius, 2.5), circle(6, 5)], true, false);
        expectRightDistance(loft, 4, 8.2, 1.5, -0.1);
    });

    it.each([0.5, 1, 2])("cone and a ball of radius %d with its seam next to the cone", (radius) => {
        expectRightDistance(kernel.makeCone(5, 1, 6), radius, -9, 0, 9);
    });

    it.each([25, 35])("torus at %d degrees and a ball", (degrees) => {
        const axis = { point: { x: 0, y: 0, z: 0 }, direction: { x: 1, y: 0, z: 0 } };
        const torus = kernel.rotate(kernel.makeTorus(4, 3), axis, (degrees * Math.PI) / 180);
        expectRightDistance(torus, 3, 1, 3, 9);
    });

    describe("a solid of revolution with a spline", () => {
        const origin = { x: 0, y: 0, z: 0 };
        const turned = (): ShapeHandle => {
            const points = [6, 3, 5, 5, 6].map((x, i) => ({ x, y: 0, z: 1.5 * i }));
            const top = { x: 0, y: 0, z: 6 };
            const outline = kernel.makeWire([
                kernel.interpolatePoints(points),
                kernel.makeLineEdge(points[4]!, top),
                kernel.makeLineEdge(top, origin),
                kernel.makeLineEdge(origin, points[0]!),
            ]);
            const solid = kernel.revolve(kernel.makeFace(outline), { point: origin, direction: { x: 0, y: 0, z: 1 } }, 2 * Math.PI);
            return kernel.rotate(solid, { point: origin, direction: { x: 0, y: 1, z: 0 } }, Math.PI / 12);
        };

        // A ray of OCCT misses the nearest hit on this solid, so its classifier says that the box is inside.
        it("is apart from a box next to it", () => {
            const solid = turned();
            const corner = { x: 1, y: -8, z: 11 };
            const box = kernel.translate(kernel.makeBox(1, 1, 1), corner.x, corner.y, corner.z);
            const surfaces = kernel.distanceBetween(kernel.makeCompound([solid]), kernel.makeCompound([box]));

            expect(surfaces).toBeGreaterThan(5);
            for (const [a, b] of [[solid, box], [box, solid]] as const) {
                const found = kernel.closestPoints(a, b);
                expect(kernel.distanceBetween(a, b)).toBeCloseTo(surfaces, 6);
                expect(apart(found.pointOnA, found.pointOnB)).toBeCloseTo(surfaces, 6);
            }
            for (const shape of [solid, kernel.makeCompound([solid])]) {
                expect(kernel.classifyPoint(shape, corner, 1e-3)).toBe("out");
                expect(kernel.containsPoint(shape, corner, 1e-3)).toBe(false);
            }
        });

        it("has a distance of 0 to a ball inside it, and more to a ball in its cavity", () => {
            const solid = turned();
            const ball = (radius: number): ShapeHandle => kernel.translate(kernel.makeSphere(radius), 0.8, 0, 3);
            expect(kernel.distanceBetween(solid, ball(0.5))).toBe(0);
            expect(kernel.distanceBetween(ball(0.5), solid)).toBe(0);
            expect(kernel.classifyPoint(solid, { x: 0.8, y: 0, z: 3 }, 1e-3)).toBe("in");

            const hollow = kernel.getSubShapes(kernel.cut(solid, ball(2)), "solid")[0]!;
            expect(kernel.distanceBetween(hollow, ball(0.5))).toBeCloseTo(1.5, 6);
            expect(kernel.classifyPoint(hollow, { x: 0.8, y: 0, z: 3 }, 1e-3)).toBe("out");
        });
    });

    it("gives the points in the order of the shapes", () => {
        const box = kernel.makeBox(10, 10, 10);
        const ball = kernel.translate(kernel.makeSphere(2), 5, 5, 20);
        const [there, back] = [kernel.closestPoints(box, ball), kernel.closestPoints(ball, box)];
        for (const [onBox, onBall] of [[there.pointOnA, there.pointOnB], [back.pointOnB, back.pointOnA]]) {
            expect(apart(onBox!, { x: 5, y: 5, z: 10 })).toBeLessThan(1e-6);
            expect(apart(onBall!, { x: 5, y: 5, z: 18 })).toBeLessThan(1e-6);
        }
    });

    it("gives one point for both shapes where they touch or overlap", () => {
        const box = kernel.makeBox(10, 10, 10);
        const others: ShapeHandle[] = [
            kernel.makeVertex(5, 5, 5),
            kernel.translate(kernel.makeBox(10, 10, 10), 10, 0, 0),
            kernel.translate(kernel.makeCylinder(3, 20), 5, 5, -5),
        ];
        for (const other of others) {
            const found = kernel.closestPoints(box, other);
            expect(found.distance).toBe(0);
            expect(apart(found.pointOnA, found.pointOnB)).toBeLessThan(1e-6);
        }
    });

    it("throws for a shape without geometry", () => {
        const nothing = kernel.makeCompound([]);
        expect(() => kernel.closestPoints(kernel.makeBox(1, 1, 1), nothing)).toThrow(/closestPoints/);
    });
});
