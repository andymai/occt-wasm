/**
 * OCCT's pipe sweeps do not check what they are given, and a Release build has
 * none of OCCT's own guards. These inputs used to be WASM traps, and the two
 * limits corrupted memory so that every later kernel call failed.
 */
/* eslint-disable @typescript-eslint/no-explicit-any */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

let kernel: any;
let SweepMode: any;
let SweepLaw: any;

beforeAll(async () => {
    const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
    const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");
    const createModule = (await import(jsPath)).default;
    const Module = await createModule({
        locateFile: (p: string) => (p.endsWith(".wasm") ? wasmPath : p),
    });
    const mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    kernel = new (mod.OcctKernel as any)(Module);
    ({ SweepMode, SweepLaw } = mod);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const point = (x: number, y: number, z: number) => ({ x, y, z });
const circle = (radius = 2) => kernel.makeWire([kernel.makeCircleEdge(point(0, 0, 0), point(0, 0, 1), radius)]);
const line = (height = 20) => kernel.makeWire([kernel.makeLineEdge(point(0, 0, 0), point(0, 0, height))]);
const emptyWire = () => kernel.makeWire([]);
/** A sphere face's wire, whose edges at the poles are degenerate. */
const poleWire = () => kernel.getSubShapes(kernel.getSubShapes(kernel.makeSphere(5), "face")[0], "wire")[0];

type Inputs = { profile: number; spine: number; aux?: number };
const methods: [string, boolean, (inputs: Inputs) => unknown][] = [
    ["pipe", false, ({ profile, spine }) => kernel.pipe(profile, spine)],
    ["pipeWithHistory", false, ({ profile, spine }) => kernel.pipeWithHistory(profile, spine, [], 1000)],
    ["sweep", false, ({ profile, spine }) => kernel.sweep(profile, spine)],
    ["sweepPipeShell", false, ({ profile, spine }) => kernel.sweepPipeShell(profile, spine)],
    [
        "sweepOriented",
        true,
        ({ profile, spine, aux }) =>
            kernel.sweepOriented(profile, spine, aux === undefined ? SweepMode.Fixed : SweepMode.Auxiliary, undefined, aux),
    ],
    [
        "sweepAdvanced",
        true,
        ({ profile, spine, aux }) =>
            kernel.sweepAdvanced(profile, spine, aux === undefined ? {} : { mode: SweepMode.Auxiliary, auxSpine: aux }),
    ],
    [
        "sweepFull",
        true,
        ({ profile, spine, aux }) =>
            kernel.sweepFull(profile, spine, aux === undefined ? {} : { mode: SweepMode.Auxiliary, auxSpine: aux }),
    ],
    [
        "sweepWithHistory",
        true,
        ({ profile, spine, aux }) =>
            kernel.sweepWithHistory(
                profile,
                spine,
                [],
                1000,
                aux === undefined ? {} : { mode: SweepMode.Auxiliary, auxSpine: aux },
            ),
    ],
];

const badInputs: [string, RegExp, () => Inputs][] = [
    ["an empty wire as spine", /spine has no edge/, () => ({ profile: circle(), spine: emptyWire() })],
    // OCCT marks an edge this short as degenerate.
    ["a spine a nanometre long", /spine has (a degenerate edge|no length)/, () => ({ profile: circle(), spine: line(1e-9) })],
    ["a degenerate edge in the spine", /spine has a degenerate edge/, () => ({ profile: circle(), spine: poleWire() })],
    [
        "an edge as spine",
        /spine must be a wire/,
        () => ({ profile: circle(), spine: kernel.makeLineEdge(point(0, 0, 0), point(0, 0, 20)) }),
    ],
    ["a null spine", /spine must be a wire/, () => ({ profile: circle(), spine: kernel.makeNullShape() })],
    ["an empty wire as profile", /profile has no edge/, () => ({ profile: emptyWire(), spine: line() })],
    ["a degenerate edge in the profile", /profile has a degenerate edge/, () => ({ profile: poleWire(), spine: line() })],
    ["a null profile", /profile is null/, () => ({ profile: kernel.makeNullShape(), spine: line() })],
    [
        "a bare degenerate edge as profile",
        /profile has a degenerate edge/,
        () => ({ profile: kernel.getSubShapes(kernel.makeSphere(5), "edge")[0], spine: line() }),
    ],
    ["a profile too small to have a length", /profile has no length/, () => ({ profile: circle(1e-9), spine: line() })],
];
const badGuides: [string, RegExp, () => Inputs][] = [
    ["an empty wire as guide", /auxiliary spine has no edge/, () => ({ profile: circle(), spine: line(), aux: emptyWire() })],
    [
        "an edge as guide",
        /auxiliary spine must be a wire/,
        () => ({ profile: circle(), spine: line(), aux: kernel.makeLineEdge(point(5, 0, 0), point(5, 0, 20)) }),
    ],
];

const stillWorks = () => expect(kernel.getVolume(kernel.sweepFull(circle(1), line(4)))).toBeCloseTo(4 * Math.PI, 6);

describe.each(methods)("%s refuses what OCCT would crash on", (_method, takesGuide, call) => {
    it.each(takesGuide ? [...badInputs, ...badGuides] : badInputs)("%s", (_name, message, inputs) => {
        const given = inputs();
        expect(() => call(given)).toThrow(message);
        stillWorks();
    });

    it("still sweeps a circle along a line", () => {
        expect(() => call({ profile: circle(), spine: line() })).not.toThrow();
    });
});

describe("approximation limits that corrupted memory", () => {
    const square = () =>
        [
            [[-5, -5], [5, -5]],
            [[5, -5], [5, 5]],
            [[5, 5], [-5, 5]],
            [[-5, 5], [-5, -5]],
        ].map(([a, b]) => kernel.makeLineEdge(point(a![0]!, a![1]!, 0), point(b![0]!, b![1]!, 0)));
    /** A closed spline profile with about `poles` poles. */
    const wavy = (poles: number) =>
        kernel.makeWire([
            kernel.interpolatePoints(
                Array.from({ length: poles }, (_, i) => {
                    const angle = (2 * Math.PI * i) / poles;
                    const radius = 12 + 0.3 * Math.sin(9 * angle);
                    return point(radius * Math.cos(angle), radius * Math.sin(angle), 0);
                }),
                true,
            ),
        ]);
    const scaled = (profile: number, maxSegments?: number, maxDegree?: number) =>
        kernel.sweepFull(profile, line(100), {
            law: SweepLaw.Linear,
            lawLength: 1,
            lawEndFactor: 0.5,
            maxSegments,
            maxDegree,
        });

    // maxSegments is a ceiling: one too high for OCCT's buffer is lowered, not refused.
    it.each([10_001, 100_000, 1e9, 2_147_483_647])("takes maxSegments of %s and builds the same sweep", (count) => {
        const usual = kernel.getVolume(scaled(circle(12)));
        expect(kernel.getVolume(scaled(circle(12), count))).toBeCloseTo(usual, 6);
        stillWorks();
    });

    it("keeps memory intact for a high maxSegments on a profile with many poles", () => {
        expect(kernel.getVolume(scaled(wavy(1192), 10_000, 14))).toBeGreaterThan(0);
        stillWorks();
    }, 60_000);

    it("lowers maxSegments for the history sweep too", () => {
        const options = { law: SweepLaw.Linear, lawLength: 1, lawEndFactor: 0.5, maxSegments: 1e9 };
        expect(() => kernel.sweepWithHistory(circle(12), line(100), [], 1000, options)).not.toThrow();
        stillWorks();
    });

    it.each([Number.NaN, 1e30, Number.POSITIVE_INFINITY])("fillSurface refuses a count of %s", (count) => {
        for (const field of ["degree", "pointsOnCurve", "iterations", "maxDegree", "maxSegments"]) {
            expect(() => kernel.fillSurface(square(), { [field]: count }), field).toThrow(/finite integers/);
        }
        stillWorks();
    });

    it("fillSurface keeps the degrees it accepted, and refuses ones that corrupt memory", () => {
        const fill = (maxDegree: number) => kernel.fillSurface(square(), { points: [point(0, 0, 3)], maxDegree });
        expect(kernel.getSurfaceArea(fill(35))).toBeCloseTo(116.7707, 3);
        expect(() => fill(1000)).toThrow();
        expect(() => fill(1001)).toThrow(/maxDegree must be at most 1000/);
        expect(() => fill(1e9)).toThrow(/maxDegree must be at most 1000/);
        stillWorks();
    });

    it("fillSurface refuses an initSurface that is no face", () => {
        for (const initSurface of [kernel.makeNullShape(), circle()]) {
            expect(() => kernel.fillSurface(square(), { initSurface })).toThrow(/initSurface must be a face/);
        }
        stillWorks();
    });
});

// pipe also sweeps faces and compounds, which reach the same edges.
describe.each([
    ["pipe", (profile: number) => kernel.pipe(profile, line())],
    ["simplePipe", (profile: number) => kernel.simplePipe(profile, line())],
    ["pipeWithHistory", (profile: number) => kernel.pipeWithHistory(profile, line(), [], 1000)],
])("%s looks inside a profile", (_method, call) => {
    it.each([
        ["a face with degenerate edges", /degenerate edge/, () => kernel.getSubShapes(kernel.makeSphere(5), "face")[0]],
        ["a compound of such a wire", /degenerate edge/, () => kernel.makeCompound([poleWire()])],
        ["a compound with an empty wire", /wire with no edge/, () => kernel.makeCompound([emptyWire()])],
    ])("refuses %s", (_name, message, profile) => {
        const given = profile();
        expect(() => call(given)).toThrow(message);
        stillWorks();
    });

    it("still sweeps a face into a solid", () => {
        expect(() => call(kernel.makeFace(circle()))).not.toThrow();
    });
});
