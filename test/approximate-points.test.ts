/**
 * approximatePoints with a degree range and with smoothing weights.
 */
import { describe, it, expect, beforeAll, afterAll, afterEach } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import {
    OcctKernel,
    type ApproximatePointsOptions,
    type OcctModuleFactory,
    type ShapeHandle,
    type Vec3,
} from "../ts/src/index.ts";

const __dirname = dirname(fileURLToPath(import.meta.url));

let kernel: OcctKernel;

beforeAll(async () => {
    const { default: createModule } = (await import(resolve(__dirname, "../dist/occt-wasm.js"))) as {
        default: OcctModuleFactory;
    };
    kernel = await OcctKernel.init({
        createModule,
        wasm: resolve(__dirname, "../dist/occt-wasm.wasm"),
    });
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const wave = (count: number): Vec3[] =>
    Array.from({ length: count }, (_, i) => ({ x: i, y: 3 * Math.sin(i * 0.7), z: Math.cos(i * 0.3) }));

const largestDistance = (points: Vec3[], edge: ShapeHandle): number => {
    const { first, last } = kernel.curveData(edge);
    const samples = Array.from({ length: 2001 }, (_, i) =>
        kernel.curvePointAtParam(edge, first + ((last - first) * i) / 2000),
    );
    return Math.max(
        ...points.map((a) => Math.min(...samples.map((b) => Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z)))),
    );
};

describe("approximatePoints", () => {
    it("reads a number and a tolerance alone as the same request", () => {
        const byNumber = kernel.getNurbsCurveData(kernel.approximatePoints(wave(12), 0.1));
        const byOption = kernel.getNurbsCurveData(kernel.approximatePoints(wave(12), { tolerance: 0.1 }));
        expect(byOption).toEqual(byNumber);
    });

    it.each([1, 2, 3, 5])("keeps the curve at degree %i", (degree) => {
        const points = wave(12);
        const edge = kernel.approximatePoints(points, {
            tolerance: 0.1,
            minDegree: degree,
            maxDegree: degree,
        });
        expect(kernel.getNurbsCurveData(edge).degree).toBe(degree);
        expect(largestDistance(points, edge)).toBeLessThan(0.11);
    });

    it("gives the default degree range when only one end is set", () => {
        const points = wave(12);
        const plain = kernel.getNurbsCurveData(kernel.approximatePoints(points, 0.1));
        const range = kernel.getNurbsCurveData(kernel.approximatePoints(points, { tolerance: 0.1, maxDegree: 8 }));
        expect(range).toEqual(plain);
    });

    it.each<[ApproximatePointsOptions, number]>([
        [{ maxDegree: 2 }, 2],
        [{ minDegree: 10 }, 10],
    ])("moves the default of the other end for %o", (options, degree) => {
        const edge = kernel.approximatePoints(wave(12), { tolerance: 0.1, ...options });
        expect(kernel.getNurbsCurveData(edge).degree).toBe(degree);
    });

    it("does not use a minimum degree with smoothing", () => {
        const options: ApproximatePointsOptions = { tolerance: 0.1, smoothing: [1, 1, 1] };
        const plain = kernel.getNurbsCurveData(kernel.approximatePoints(wave(12), options));
        for (const minDegree of [0, 9, 20, 3.9, NaN, 2 ** 32 + 3]) {
            const edge = kernel.approximatePoints(wave(12), { ...options, minDegree });
            expect(kernel.getNurbsCurveData(edge)).toEqual(plain);
        }
    });

    it("smooths a curve with weights and stays near the points", () => {
        const points = wave(12);
        const plain = kernel.approximatePoints(points, { tolerance: 0.1, maxDegree: 6 });
        const smooth = kernel.approximatePoints(points, { tolerance: 0.1, maxDegree: 6, smoothing: [1, 1, 1] });
        const data = kernel.getNurbsCurveData(smooth);
        expect(data.degree).toBeLessThanOrEqual(6);
        expect(data.poles).not.toEqual(kernel.getNurbsCurveData(plain).poles);
        expect(largestDistance(points, smooth)).toBeLessThan(0.11);
    });

    it.each<[string, number, ApproximatePointsOptions, RegExp]>([
        ["a minimum degree above the maximum degree", 12, { minDegree: 6, maxDegree: 4 }, /minDegree <= maxDegree/],
        ["a minimum degree of 0", 12, { minDegree: 0 }, /1 <= minDegree/],
        ["a maximum degree of 26", 12, { maxDegree: 26 }, /maxDegree <= 25/],
        ["a range that is above 25", 12, { minDegree: 26 }, /maxDegree <= 25/],
        ["degrees with a fraction", 12, { minDegree: 3.9, maxDegree: 3.1 }, /must be integers, got 3.9/],
        ["a maximum degree with a fraction", 12, { maxDegree: 25.5 }, /must be integers, got 25.5/],
        ["a minimum degree that is not a number", 12, { minDegree: NaN }, /must be integers, got NaN/],
        ["a maximum degree that is not finite", 12, { maxDegree: Infinity }, /must be integers, got Infinity/],
        ["degrees that are 3 as an int32", 12, { minDegree: 2 ** 32 + 3, maxDegree: 2 ** 32 + 3 }, /maxDegree <= 25/],
        ["a minimum degree that is 3 as an int32", 12, { minDegree: 2 ** 32 + 3, maxDegree: 8 }, /minDegree <= maxDegree/],
        ["a negative degree that is 3 as an int32", 12, { minDegree: 3 - 2 ** 32 }, /1 <= minDegree/],
        ["a maximum degree that is 6 as an int32 with smoothing", 12, { maxDegree: 2 ** 32 + 6, smoothing: [1, 1, 1] }, /from 6 to 14/],
        ["a tolerance of 0", 12, { tolerance: 0, maxDegree: 6 }, /tolerance must be positive/],
        ["a tolerance that is not a number", 12, { tolerance: NaN, maxDegree: 6 }, /tolerance must be positive/],
        ["one point", 1, { maxDegree: 6 }, /at least 2 points/],
        ["two points with smoothing", 2, { smoothing: [1, 1, 1] }, /3 with smoothing/],
        ["weights of 0", 12, { smoothing: [0, 0, 0] }, /sum above 0/],
        ["a negative weight", 12, { smoothing: [-1, 1, 1] }, /not negative/],
        ["a weight that is not finite", 12, { smoothing: [Infinity, 1, 1] }, /must be finite/],
        ["a maximum degree of 5 with smoothing", 12, { maxDegree: 5, smoothing: [1, 1, 1] }, /from 6 to 14/],
        ["a maximum degree of 15 with smoothing", 12, { maxDegree: 15, smoothing: [1, 1, 1] }, /from 6 to 14/],
    ])("refuses %s", (_name, count, options, message) => {
        expect(() => kernel.approximatePoints(wave(count), options)).toThrow(message);
    });

    it("refuses a point that is not finite", () => {
        const points = [...wave(4), { x: NaN, y: 0, z: 0 }];
        expect(() => kernel.approximatePoints(points, { maxDegree: 6 })).toThrow(/every point must be finite/);
    });
});
