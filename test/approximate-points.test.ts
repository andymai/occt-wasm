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

const dense = Array.from({ length: 45 }, (_, i) => {
    const x = i / 4;
    return { x, y: 3 * Math.sin(x * 0.7), z: Math.cos(x * 0.3) };
});

const largestDistance = (points: Vec3[], edge: ShapeHandle): number => {
    const { first, last } = kernel.curveData(edge);
    const samples = Array.from({ length: 2001 }, (_, i) =>
        kernel.curvePointAtParam(edge, first + ((last - first) * i) / 2000),
    );
    return Math.max(
        ...points.map((a) => Math.min(...samples.map((b) => Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z)))),
    );
};

const farthest = (points: Vec3[], edge: ShapeHandle): number =>
    Math.max(
        ...points.map((a) => {
            const { point: b } = kernel.projectPointOnEdge(edge, a);
            return Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);
        }),
    );

/** The length of a curve, as a multiple of the line from point to point. */
const stretch = (points: Vec3[], edge: ShapeHandle): number =>
    kernel.curveLength(edge) /
    points.slice(1).reduce((sum, b, i) => {
        const a = points[i]!;
        return sum + Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);
    }, 0);

const scan = Array.from({ length: 100 }, (_, i) => ({ x: i, y: 0.01 * Math.sin(i * i), z: 0 }));

const uneven: Vec3[] = [];
for (let i = 0, x = 0; i < 60; i++) {
    x += 0.02 + 2 * ((i * 0.7548777) % 1) ** 3;
    uneven.push({ x, y: 3 * Math.sin(x), z: 0 });
}

describe("approximatePoints", () => {
    it("reads a number and a tolerance alone as the same request", () => {
        const byNumber = kernel.getNurbsCurveData(kernel.approximatePoints(wave(12), 0.1));
        const byOption = kernel.getNurbsCurveData(kernel.approximatePoints(wave(12), { tolerance: 0.1 }));
        expect(byOption).toEqual(byNumber);
    });

    it.each([1, 2, 3, 5])("keeps the curve at degree %i", (degree) => {
        const points = dense;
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
        const edge = kernel.approximatePoints(dense, { tolerance: 0.1, ...options });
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
        ["a maximum degree of 15", 12, { maxDegree: 15 }, /maxDegree <= 14/],
        ["a range that is above 14", 12, { minDegree: 15 }, /maxDegree <= 14/],
        ["degrees with a fraction", 12, { minDegree: 3.9, maxDegree: 3.1 }, /must be integers, got 3.9/],
        ["a maximum degree with a fraction", 12, { maxDegree: 25.5 }, /must be integers, got 25.5/],
        ["a minimum degree that is not a number", 12, { minDegree: NaN }, /must be integers, got NaN/],
        ["a maximum degree that is not finite", 12, { maxDegree: Infinity }, /must be integers, got Infinity/],
        ["degrees that are 3 as an int32", 12, { minDegree: 2 ** 32 + 3, maxDegree: 2 ** 32 + 3 }, /maxDegree <= 14/],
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

    it.each([60, 100])("follows %i points with each maximum degree from 3 to 14", (count) => {
        const points = wave(count);
        for (let maxDegree = 3; maxDegree <= 14; maxDegree++) {
            const edge = kernel.approximatePoints(points, { maxDegree });
            expect(farthest(points, edge), `distance for ${maxDegree}`).toBeLessThan(1e-3);
            expect(stretch(points, edge), `length for ${maxDegree}`).toBeLessThan(1.1);
        }
    });

    it.each<[string, Vec3[], ApproximatePointsOptions]>([
        ["60 points, 3 to 3", wave(60), { minDegree: 3, maxDegree: 3 }],
        ["100 points, 3 to 3", wave(100), { minDegree: 3, maxDegree: 3 }],
        ["a straight scan with noise", scan, { maxDegree: 3 }],
        ["uneven points, with 59 poles for 60 points", uneven, { maxDegree: 6 }],
    ])("does not swing between the points of %s", (_name, points, options) => {
        const edge = kernel.approximatePoints(points, options);
        expect(farthest(points, edge)).toBeLessThan(1e-3);
        expect(stretch(points, edge)).toBeLessThan(1.1);
    });

    it("takes degree 14 and refuses a higher one, which OCCT evaluates wrongly", () => {
        const points = Array.from({ length: 100 }, (_, i) => ({ x: i, y: 10 * Math.sin(0.1 * i), z: 0 }));
        const edge = kernel.approximatePoints(points, { tolerance: 0.01, minDegree: 14, maxDegree: 14 });
        expect(kernel.getNurbsCurveData(edge).degree).toBe(14);
        expect(farthest(points, edge)).toBeLessThan(0.01);
        for (const degree of [15, 20, 25]) {
            const options = { tolerance: 0.01, minDegree: degree, maxDegree: degree };
            expect(() => kernel.approximatePoints(points, options)).toThrow(/maxDegree <= 14/);
        }
    });

    it.each<[unknown, number]>([
        ["0.1", 0.1],
        [null, 0],
    ])("reads %o from untyped code as the tolerance %f", (value, tolerance) => {
        const poles = (options: number): number[] =>
            kernel.getNurbsCurveData(kernel.approximatePoints(wave(12), options)).poles;
        expect(poles(value as number)).toEqual(poles(tolerance));
    });

    it.each<[string, Vec3[], ApproximatePointsOptions, RegExp]>([
        ["equal points", Array<Vec3>(5).fill({ x: 1, y: 2, z: 3 }), { maxDegree: 6 }, /at least 2 points in different places/],
        [
            "six points in two places with smoothing",
            [0, 0, 0, 1, 1, 1].map((x) => ({ x, y: 0, z: 0 })),
            { tolerance: 5, maxDegree: 14, smoothing: [1, 0, 0] },
            /3 with smoothing/,
        ],
        [
            "points near 1e160 with smoothing",
            wave(12).map(({ x, y, z }) => ({ x: x * 1e160, y: y * 1e160, z: z * 1e160 })),
            { smoothing: [1, 1, 1] },
            /a pole of the curve is not finite/,
        ],
    ])("makes no curve from %s", (_name, points, options, message) => {
        expect(() => kernel.approximatePoints(points, options)).toThrow(message);
    });

    it.each<ApproximatePointsOptions>([{}, { maxDegree: 3 }, { maxDegree: 6 }])(
        "uses a repeated point once with %o",
        (options) => {
            const twice = wave(60).flatMap((point, i) => (i === 13 ? [point, point] : [point]));
            const poles = [wave(60), twice].map(
                (points) => kernel.getNurbsCurveData(kernel.approximatePoints(points, options)).poles,
            );
            expect(poles[1]).toEqual(poles[0]);
        },
    );

    // Close points in each corner, and no point on the long edges between them.
    const outline = (width: number, height: number, radius: number, perCorner: number, start: number): Vec3[] => {
        const points = [0, 1, 2, 3].flatMap((corner) =>
            Array.from({ length: perCorner }, (_, i) => {
                const angle = ((corner + i / (perCorner - 1)) * Math.PI) / 2;
                const [right, top] = [corner === 0 || corner === 3, corner < 2];
                return {
                    x: (right ? 1 : -1) * (width / 2 - radius) + radius * Math.cos(angle),
                    y: (top ? 1 : -1) * (height / 2 - radius) + radius * Math.sin(angle),
                    z: 0,
                };
            }),
        );
        const turned = [...points.slice(start), ...points.slice(0, start)];
        return [...turned, turned[0]!];
    };

    it.each(
        [0, 3, 7, 12].flatMap((start) => [
            { width: 200, height: 20, radius: 2, perCorner: 5, start },
            { width: 100, height: 40, radius: 5, perCorner: 7, start },
        ]),
    )("follows the outline %o", ({ width, height, radius, perCorner, start }) => {
        const points = outline(width, height, radius, perCorner, start);
        const ranges: ApproximatePointsOptions[] = [{}, { maxDegree: 3 }, { minDegree: 1, maxDegree: 1 }];
        for (const range of ranges) {
            const edge = kernel.approximatePoints(points, { tolerance: 0.01, ...range });
            expect(farthest(points, edge)).toBeLessThan(0.0101);
            expect(stretch(points, edge)).toBeLessThan(1.25);
        }
        let smooth: ShapeHandle;
        try {
            smooth = kernel.approximatePoints(points, { tolerance: 0.01, smoothing: [1, 1, 1] });
        } catch (e) {
            expect((e as Error).message).toMatch(/swings between the points|approximation failed/);
            return;
        }
        expect(stretch(points, smooth)).toBeLessThan(1.25);
    });

    it("refuses a point that is not finite", () => {
        const points = [...wave(4), { x: NaN, y: 0, z: 0 }];
        expect(() => kernel.approximatePoints(points, { maxDegree: 6 })).toThrow(/every point must be finite/);
    });
});
