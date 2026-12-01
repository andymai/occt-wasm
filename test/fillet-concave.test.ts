/**
 * filletConcave scoops a quarter-round out of an edge, where fillet rounds it off. Each
 * case has an exact volume: the body less what a circle of the radius cuts along the edges.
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

const point = (x: number, y: number, z: number) => ({ x, y, z });
const quarter = (r: number) => (Math.PI * r * r) / 4;
/** How far the middle of a quarter disc is from its corner. */
const centroid = (r: number) => (4 * r) / (3 * Math.PI);
const box = (x: number, y: number, z: number) => kernel.makeBox(x, y, z);
const solidOf = (shape: number) => kernel.getSubShapes(shape, "solid")[0];

/** The edge of `body` that passes through `middle` at the middle of its range. */
function edgeAt(body: number, middle: [number, number, number]) {
    const found = kernel.getSubShapes(body, "edge").filter((edge: number) => {
        const { first, last } = kernel.curveParameters(edge);
        const at = kernel.curvePointAtParam(edge, (first + last) / 2);
        return Math.hypot(at.x - middle[0], at.y - middle[1], at.z - middle[2]) < 1e-4;
    });
    expect(found).toHaveLength(1);
    return found[0];
}

/** The edges of `body` that lie in the plane z = `height` and satisfy `keep`. */
const edgesAtHeight = (body: number, height: number, keep: (box: any) => boolean = () => true) =>
    kernel.getSubShapes(body, "edge").filter((edge: number) => {
        const bounds = kernel.getBoundingBox(edge);
        return (
            Math.abs(bounds.zmin - height) < 1e-6 &&
            Math.abs(bounds.zmax - height) < 1e-6 &&
            keep(bounds)
        );
    });

const expectScooped = (result: number, volume: number) => {
    expect(kernel.getShapeType(result)).toBe("solid");
    expect(kernel.isValid(result)).toBe(true);
    expect(kernel.getVolume(result)).toBeCloseTo(volume, 2);
};

interface Case {
    name: string;
    /** The body, the edges to scoop, the radius and the volume that is left. */
    make: () => { body: number; edges: number[]; radius: number; volume: number };
}

const cases: Case[] = [
    {
        name: "a straight edge of a box",
        make: () => {
            const body = box(20, 20, 20);
            return {
                body,
                edges: [edgeAt(body, [0, 0, 10])],
                radius: 4,
                volume: 8000 - quarter(4) * 20,
            };
        },
    },
    {
        name: "the rim of a cylinder",
        make: () => {
            const body = kernel.makeCylinder(10, 20);
            const rim = edgesAtHeight(body, 20, (b) => b.xmax - b.xmin > 19);
            return {
                body,
                edges: rim,
                radius: 3,
                volume: Math.PI * 100 * 20 - 2 * Math.PI * (10 - centroid(3)) * quarter(3),
            };
        },
    },
    {
        name: "the rim of a hole",
        make: () => {
            const body = solidOf(
                kernel.cut(
                    box(30, 30, 10),
                    kernel.translate(kernel.makeCylinder(5, 10), 15, 15, 0),
                ),
            );
            const rim = edgesAtHeight(body, 10).filter(
                (edge: number) => kernel.curveType(edge) === "circle",
            );
            return {
                body,
                edges: rim,
                radius: 2,
                volume: 9000 - Math.PI * 250 - 2 * Math.PI * (5 + centroid(2)) * quarter(2),
            };
        },
    },
    {
        name: "three edges that meet at a corner",
        make: () => {
            const body = box(20, 20, 20);
            const r = 4;
            // Three quarter cylinders, less the parts that two share, plus the part that all three do.
            const removed = 3 * quarter(r) * 20 - 3 * (2 / 3) * r ** 3 + (2 - Math.SQRT2) * r ** 3;
            return {
                body,
                edges: [
                    edgeAt(body, [10, 0, 0]),
                    edgeAt(body, [0, 10, 0]),
                    edgeAt(body, [0, 0, 10]),
                ],
                radius: r,
                volume: 8000 - removed,
            };
        },
    },
    {
        name: "an edge that ends against a wall",
        make: () => {
            const body = kernel.unifySameDomain(
                solidOf(kernel.fuse(box(40, 20, 5), kernel.translate(box(10, 20, 20), 30, 0, 5))),
            );
            return {
                body,
                edges: [edgeAt(body, [15, 0, 5])],
                radius: 2,
                volume: kernel.getVolume(body) - quarter(2) * 30,
            };
        },
    },
    {
        name: "the rim of a pocket, with inner corners",
        make: () => {
            const body = solidOf(
                kernel.cut(box(40, 40, 10), kernel.translate(box(20, 20, 5), 10, 10, 5)),
            );
            const r = 2;
            const rim = [
                [20, 10],
                [30, 20],
                [20, 30],
                [10, 20],
            ].map(([x, y]) => edgeAt(body, [x!, y!, 10]));
            return {
                body,
                edges: rim,
                radius: r,
                volume: kernel.getVolume(body) - quarter(r) * 4 * (20 + 2 * centroid(r)),
            };
        },
    },
    {
        name: "the rim of a slot, a smooth chain",
        make: () => {
            const outline = [
                kernel.makeLineEdge(point(10, 10, 0), point(30, 10, 0)),
                kernel.makeArcEdge(point(30, 10, 0), point(40, 20, 0), point(30, 30, 0)),
                kernel.makeLineEdge(point(30, 30, 0), point(10, 30, 0)),
                kernel.makeArcEdge(point(10, 30, 0), point(0, 20, 0), point(10, 10, 0)),
            ];
            const body = kernel.extrude(kernel.makeFace(kernel.makeWire(outline)), 0, 0, 8);
            const r = 2;
            return {
                body,
                edges: edgesAtHeight(body, 8),
                radius: r,
                volume:
                    kernel.getVolume(body) -
                    quarter(r) * 40 -
                    2 * Math.PI * (10 - centroid(r)) * quarter(r),
            };
        },
    },
    {
        name: "an edge that ends against a face that leans back",
        make: () => {
            const body = wedge([
                [0, 0],
                [30, 0],
                [20, 10],
                [0, 10],
            ]);
            const r = 3;
            return {
                body,
                edges: [edgeAt(body, [15, 0, 0])],
                radius: r,
                volume: kernel.getVolume(body) - (quarter(r) * 30 - quarter(r) * centroid(r)),
            };
        },
    },
    {
        name: "an edge that ends against a face that leans out",
        make: () => {
            const body = wedge([
                [0, 0],
                [30, 0],
                [40, 10],
                [0, 10],
            ]);
            const r = 3;
            return {
                body,
                edges: [edgeAt(body, [15, 0, 0])],
                radius: r,
                volume: kernel.getVolume(body) - (quarter(r) * 30 + quarter(r) * centroid(r)),
            };
        },
    },
    {
        name: "an inside corner, scooped on three quarters of the round",
        make: () => {
            const outline = [
                [0, 0],
                [30, 0],
                [30, 10],
                [10, 10],
                [10, 30],
                [0, 30],
            ];
            const prism = kernel.extrude(
                kernel.makeFace(
                    kernel.makeWire(
                        outline.map(([x, y], i) => {
                            const [nx, ny] = outline[(i + 1) % outline.length]!;
                            return kernel.makeLineEdge(point(x!, y!, 0), point(nx!, ny!, 0));
                        }),
                    ),
                ),
                0,
                0,
                10,
            );
            return {
                body: prism,
                edges: [edgeAt(prism, [10, 10, 5])],
                radius: 2,
                volume: kernel.getVolume(prism) - 3 * quarter(2) * 10,
            };
        },
    },
    {
        name: "a radius as large as the thickness",
        make: () => {
            const body = box(20, 4, 4);
            return {
                body,
                edges: [edgeAt(body, [10, 0, 4])],
                radius: 4,
                volume: 320 - quarter(4) * 20,
            };
        },
    },
];

/** A prism of a polygon in the xz plane, 20 deep. */
function wedge(corners: number[][]) {
    const edges = corners.map(([x, z], i) => {
        const [nx, nz] = corners[(i + 1) % corners.length]!;
        return kernel.makeLineEdge(point(x!, 0, z!), point(nx!, 0, nz!));
    });
    return kernel.extrude(kernel.makeFace(kernel.makeWire(edges)), 0, 20, 0);
}

describe("filletConcave", () => {
    it.each(cases)("scoops $name", ({ make }) => {
        const { body, edges, radius, volume } = make();

        expectScooped(kernel.filletConcave(body, edges, radius), volume);
    });

    it("takes a compound around one solid, as a cut returns it", () => {
        const wrapped = kernel.cut(box(20, 20, 20), kernel.translate(box(2, 2, 2), 18, 18, 18));
        expect(kernel.getShapeType(wrapped)).toBe("compound");
        const edge = edgeAt(solidOf(wrapped), [0, 0, 10]);

        expectScooped(kernel.filletConcave(wrapped, [edge], 2), 8000 - 8 - quarter(2) * 20);
    });

    it("leaves the solid it is given as it was", () => {
        const body = kernel.unifySameDomain(
            solidOf(kernel.cut(box(40, 40, 10), kernel.translate(box(20, 20, 5), 10, 10, 5))),
        );
        const before = kernel.toBREP(body);
        const rim = [
            [20, 10],
            [30, 20],
            [20, 30],
            [10, 20],
        ].map(([x, y]) => edgeAt(body, [x!, y!, 10]));

        kernel.filletConcave(body, rim, 2);

        expect(kernel.toBREP(body)).toBe(before);
        expectScooped(
            kernel.filletConcave(body, rim, 2),
            kernel.getVolume(body) - quarter(2) * 4 * (20 + 2 * centroid(2)),
        );
    });

    it("scoops an edge once, however often it is given", () => {
        const body = box(20, 20, 20);
        const edge = edgeAt(body, [0, 0, 10]);

        expectScooped(kernel.filletConcave(body, [edge, edge, edge], 4), 8000 - quarter(4) * 20);
    });

    // The same cases, turned and moved, so no result depends on how the body sits in space.
    it.each(cases.filter(({ name }) => /leans out|pocket|corner|slot|hole/.test(name)))(
        "scoops $name after the body is turned",
        ({ make }) => {
            const { body, edges, radius, volume } = make();
            const turn = (shape: number) =>
                kernel.translate(
                    kernel.rotate(shape, { point: point(1, 2, 3), direction: point(1, 2, 3) }, 1.1),
                    5,
                    -7,
                    9,
                );
            const turned = turn(body);
            // Find each edge again, by the middle of the edge it was.
            const middles = edges.map((edge: number) => {
                const { first, last } = kernel.curveParameters(edge);
                const at = kernel.curvePointAtParam(edge, (first + last) / 2);
                const moved = turn(kernel.makeVertex(at.x, at.y, at.z));
                return kernel.vertexPosition(moved);
            });
            const found = middles.map((at: any) => edgeAt(turned, [at.x, at.y, at.z]));

            expectScooped(kernel.filletConcave(turned, found, radius), volume);
        },
    );
});

describe("filletConcave refuses what it cannot scoop", () => {
    const stillWorks = () => {
        const body = box(20, 20, 20);
        expectScooped(
            kernel.filletConcave(body, [edgeAt(body, [0, 0, 10])], 4),
            8000 - quarter(4) * 20,
        );
    };

    it.each([0, -1, Number.NaN, Number.POSITIVE_INFINITY])("a radius of %s", (radius) => {
        const body = box(20, 20, 20);

        expect(() => kernel.filletConcave(body, [edgeAt(body, [0, 0, 10])], radius)).toThrow(
            /radius must be a positive number/,
        );
        stillWorks();
    });

    it("a radius too large to measure", () => {
        const body = box(20, 20, 20);

        expect(() => kernel.filletConcave(body, [edgeAt(body, [0, 0, 10])], 1e308)).toThrow(
            /radius is too large/,
        );
        stillWorks();
    });

    it("a radius below the modeling tolerance", () => {
        const body = box(20, 20, 20);

        expect(() => kernel.filletConcave(body, [edgeAt(body, [0, 0, 10])], 1e-9)).toThrow(
            /radius is too small/,
        );
        stillWorks();
    });

    it("no edges", () => {
        expect(() => kernel.filletConcave(box(20, 20, 20), [], 2)).toThrow(/no edges/);
        stillWorks();
    });

    it("an edge of another solid", () => {
        const other = edgeAt(box(20, 20, 20), [0, 0, 10]);

        expect(() => kernel.filletConcave(box(20, 20, 20), [other], 2)).toThrow(
            /edge 0 is not an edge of the solid/,
        );
        stillWorks();
    });

    it("a face in place of an edge, and a null shape", () => {
        const body = box(20, 20, 20);
        const face = kernel.getSubShapes(body, "face")[0];

        expect(() => kernel.filletConcave(body, [face], 2)).toThrow(/edge 0 is not an edge/);
        expect(() => kernel.filletConcave(body, [kernel.makeNullShape()], 2)).toThrow(
            /edge 0 is not an edge/,
        );
        stillWorks();
    });

    it("the seam of a cylinder, which lies in one face", () => {
        const cylinder = kernel.makeCylinder(5, 10);
        const seam = kernel
            .getSubShapes(cylinder, "edge")
            .find((edge: number) => kernel.curveType(edge) === "line");

        expect(() => kernel.filletConcave(cylinder, [seam], 1)).toThrow(
            /does not lie between two faces/,
        );
        stillWorks();
    });

    it.each([
        ["a face", () => kernel.getSubShapes(box(20, 20, 20), "face")[0]],
        ["a null shape", () => kernel.makeNullShape()],
        [
            "a compound of two solids",
            () => kernel.makeCompound([box(5, 5, 5), kernel.translate(box(5, 5, 5), 20, 0, 0)]),
        ],
    ])("%s in place of the solid", (_name, make) => {
        expect(() => kernel.filletConcave(make(), [], 2)).toThrow(/must be a solid/);
        stillWorks();
    });

    it("a radius that leaves nothing", () => {
        const body = box(20, 20, 20);
        const edges = kernel.getSubShapes(body, "edge");

        expect(() => kernel.filletConcave(body, edges, 100)).toThrow(
            /produced an invalid solid|cross itself|removed nothing/,
        );
        stillWorks();
    });

    it.each([10, 12, 15])(
        "a radius of %s around the rim of a cylinder of radius 10, where the scoop crosses itself",
        (radius) => {
            const cylinder = kernel.makeCylinder(10, 20);
            const rim = edgesAtHeight(cylinder, 20, (b) => b.xmax - b.xmin > 19);

            expect(() => kernel.filletConcave(cylinder, rim, radius)).toThrow(/cross itself/);
            stillWorks();
        },
    );

    it("a radius wider than half the pocket, where the scoops of opposite sides cross", () => {
        const body = solidOf(
            kernel.cut(box(40, 40, 10), kernel.translate(box(4, 4, 5), 18, 18, 5)),
        );
        const rim = [
            [20, 18],
            [22, 20],
            [20, 22],
            [18, 20],
        ].map(([x, y]) => edgeAt(body, [x!, y!, 10]));

        expect(() => kernel.filletConcave(body, rim, 3)).toThrow(/cross itself/);
        expectScooped(
            kernel.filletConcave(body, rim, 1),
            kernel.getVolume(body) - quarter(1) * 4 * (4 + 2 * centroid(1)),
        );
    });
});

/** The volume of `shape` inside the box with these x, y and z ranges. */
const volumeIn = (shape: number, [x0, x1]: number[], [y0, y1]: number[], [z0, z1]: number[]) =>
    kernel.getVolume(
        kernel.common(shape, kernel.translate(box(x1! - x0!, y1! - y0!, z1! - z0!), x0!, y0!, z0!)),
    );

/** What the scoop took out of `body` inside a box, which no other edge reaches. */
const removedIn = (body: number, result: number, ...ranges: [number[], number[], number[]]) =>
    volumeIn(body, ...ranges) - volumeIn(result, ...ranges);

describe("filletConcave scoops the whole of every edge", () => {
    it.each([
        [50, 1],
        [100, 1],
        [100, 2],
        [200, 4],
    ])("a straight edge %s long with a radius of %s", (length, radius) => {
        const body = box(length!, 10, 10);

        expectScooped(
            kernel.filletConcave(body, [edgeAt(body, [length! / 2, 0, 0])], radius!),
            100 * length! - quarter(radius!) * length!,
        );
    });

    it("a loop of edges with one more edge that starts at a corner of it", () => {
        const body = box(20, 20, 20);
        const rim = edgesAtHeight(body, 20);
        const result = kernel.filletConcave(body, [...rim, edgeAt(body, [0, 0, 10])], 2);

        expect(kernel.isValid(result)).toBe(true);
        expect(removedIn(body, result, [8, 12], [18, 20], [18, 20])).toBeCloseTo(quarter(2) * 4, 3);
        expect(removedIn(body, result, [0, 2], [0, 2], [8, 12])).toBeCloseTo(quarter(2) * 4, 3);
    });

    it("a chain that ends at an inside corner, with the first edge scooped to its start", () => {
        const outline = [
            [0, 0],
            [30, 0],
            [30, 10],
            [10, 10],
            [10, 30],
            [0, 30],
        ];
        const prism = kernel.extrude(
            kernel.makeFace(
                kernel.makeWire(
                    outline.map(([x, y], i) => {
                        const [nx, ny] = outline[(i + 1) % outline.length]!;
                        return kernel.makeLineEdge(point(x!, y!, 0), point(nx!, ny!, 0));
                    }),
                ),
            ),
            0,
            0,
            10,
        );
        const chain = [
            edgeAt(prism, [15, 0, 10]),
            edgeAt(prism, [30, 5, 10]),
            edgeAt(prism, [20, 10, 10]),
        ];
        const result = kernel.filletConcave(prism, chain, 2);

        expect(kernel.isValid(result)).toBe(true);
        expect(removedIn(prism, result, [3, 7], [0, 2], [8, 10])).toBeCloseTo(quarter(2) * 4, 3);
        expect(removedIn(prism, result, [11, 15], [8, 10], [8, 10])).toBeCloseTo(quarter(2) * 4, 3);
        expect(removedIn(prism, result, [6, 10], [8, 10], [8, 10])).toBeCloseTo(0, 3);
    });

    it("an edge that ends at a short face, which the scoop does not follow past its end", () => {
        const body = wedge([
            [0, 0],
            [30, 0],
            [29, 1],
            [40, 1],
            [40, 10],
            [0, 10],
        ]);
        const result = kernel.filletConcave(body, [edgeAt(body, [15, 0, 0])], 3);

        expect(kernel.isValid(result)).toBe(true);
        expect(removedIn(body, result, [26, 28], [0, 3], [0, 3])).toBeCloseTo(quarter(3) * 2, 3);
        expect(removedIn(body, result, [10, 12], [0, 3], [0, 3])).toBeCloseTo(quarter(3) * 2, 3);
    });
});

describe("filletConcave takes a radius up to the curve it follows", () => {
    it.each([3, 9, 9.9])("the rim of a cylinder of radius 10 with a radius of %s", (radius) => {
        const cylinder = kernel.makeCylinder(10, 20);
        const rim = edgesAtHeight(cylinder, 20, (b) => b.xmax - b.xmin > 19);

        expectScooped(
            kernel.filletConcave(cylinder, rim, radius),
            Math.PI * 100 * 20 - 2 * Math.PI * (10 - centroid(radius)) * quarter(radius),
        );
    });
});

describe("filletConcave at the end of a chain", () => {
    it.each([
        [
            "a roof that leans over the edge",
            [
                [0, 0],
                [80, 0],
                [80, 12],
                [5.419, 12],
                [5.419, 9.556],
                [30, 5],
                [0, 5],
            ],
        ],
        [
            "a wall that leans away from the edge",
            [
                [0, 0],
                [50, 0],
                [50, 25],
                [40, 25],
                [30, 5],
                [0, 5],
            ],
        ],
    ])("stops square at a wall that rises from the end: %s", (_name, corners) => {
        const body = wedge(corners as number[][]);
        const result = kernel.filletConcave(body, [edgeAt(body, [15, 0, 5])], 2);

        expect(kernel.isValid(result)).toBe(true);
        expect(removedIn(body, result, [5, 25], [0, 2], [3, 5])).toBeCloseTo(quarter(2) * 20, 3);
        expect(removedIn(body, result, [30.01, 45], [0, 3], [2, 5])).toBeCloseTo(0, 3);
    });

    it.each([6, 10, 16.6])(
        "runs on to a face that leans out by %s to 1, as far as the angle needs",
        (lean) => {
            const body = wedge([
                [0, 0],
                [30, 0],
                [30 + lean! * 10, 10],
                [0, 10],
            ]);
            const r = 2;
            const result = kernel.filletConcave(body, [edgeAt(body, [15, 0, 0])], r);

            expectScooped(
                result,
                kernel.getVolume(body) - (quarter(r) * 30 + lean! * quarter(r) * centroid(r)),
            );
        },
    );

    it("stops square at a face within 3 degrees of the edge", () => {
        const body = wedge([
            [0, 0],
            [30, 0],
            [30 + 33.3 * 10, 10],
            [0, 10],
        ]);
        const result = kernel.filletConcave(body, [edgeAt(body, [15, 0, 0])], 2);

        expectScooped(result, kernel.getVolume(body) - quarter(2) * 30);
    });

    it("scoops a radius of 1e-5 of the body, in a box a thousand long", () => {
        const body = box(1000, 1000, 1000);
        const result = kernel.filletConcave(body, [edgeAt(body, [0, 0, 500])], 0.01);

        expect(kernel.isValid(result)).toBe(true);
        expect(removedIn(body, result, [0, 0.02], [0, 0.02], [100, 900])).toBeCloseTo(
            quarter(0.01) * 800,
            6,
        );
    });

    it("runs on only as far as a short face that leans out, not past it", () => {
        const body = wedge([
            [0, 0],
            [30, 0],
            [31, 1],
            [32, 0],
            [60, 0],
            [60, 10],
            [0, 10],
        ]);
        const result = kernel.filletConcave(body, [edgeAt(body, [15, 0, 0])], 3);

        expect(kernel.isValid(result)).toBe(true);
        expect(removedIn(body, result, [30, 40], [0, 3], [0, 3])).toBeCloseTo(
            (27 - 8 ** 1.5) / 3,
            3,
        );
    });
});

describe("filletConcave refuses edges that a round scoop cannot follow", () => {
    it("an edge with a corner inside it", () => {
        const kinked = kernel.makeBSplineEdge(
            [0, 0, 0, 20, 0, 0, 30, 10, 0],
            [1, 1, 1],
            [0, 1, 2],
            [2, 1, 2],
            1,
        );
        const outline = [
            kinked,
            kernel.makeLineEdge(point(30, 10, 0), point(30, 30, 0)),
            kernel.makeLineEdge(point(30, 30, 0), point(0, 30, 0)),
            kernel.makeLineEdge(point(0, 30, 0), point(0, 0, 0)),
        ];
        const body = kernel.extrude(kernel.makeFace(kernel.makeWire(outline)), 0, 0, 10);
        const edge = edgesAtHeight(body, 10, (b) => b.ymin < 1e-6 && b.xmax > 29);

        expect(edge).toHaveLength(1);
        expect(() => kernel.filletConcave(body, edge, 2)).toThrow(/has a corner inside it/);
    });

    it("a closed edge that has a corner where it closes", () => {
        const teardrop = kernel.makeBezierEdge([
            point(0, 0, 0),
            point(40, -30, 0),
            point(40, 30, 0),
            point(0, 0, 0),
        ]);
        const body = kernel.extrude(kernel.makeFace(kernel.makeWire([teardrop])), 0, 0, 10);

        expect(() => kernel.filletConcave(body, edgesAtHeight(body, 10), 1)).toThrow(
            /has a corner inside it/,
        );
    });

    it("a rim of short edges between corners, where the miters cross", () => {
        const cube = box(20, 20, 20);
        const body = kernel.chamfer(
            cube,
            kernel.getSubShapes(cube, "edge").filter((edge: number) => {
                const b = kernel.getBoundingBox(edge);
                return b.zmax - b.zmin > 19;
            }),
            0.5,
        );

        expect(edgesAtHeight(body, 20)).toHaveLength(8);
        expect(() => kernel.filletConcave(body, edgesAtHeight(body, 20), 1)).toThrow(
            /cross itself/,
        );
    });

    it("a radius as wide as the hole whose rim it follows", () => {
        const plate = solidOf(
            kernel.cut(box(30, 30, 10), kernel.translate(kernel.makeCylinder(5, 10), 15, 15, 0)),
        );
        const rim = edgesAtHeight(plate, 10).filter(
            (edge: number) => kernel.curveType(edge) === "circle",
        );

        expect(() => kernel.filletConcave(plate, rim, 5)).toThrow(/cross itself/);
    });
});
